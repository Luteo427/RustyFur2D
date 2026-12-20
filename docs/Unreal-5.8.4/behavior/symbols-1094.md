# Записи 1093001–1094000

[По модулям](README.md) · [Предыдущий том](symbols-1093.md) · [Следующий том](symbols-1095.md)

<a id="sym-1093001"></a>

## FSequencerEdMode::AddSequencer

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 99 · function

```
void FSequencerEdMode::AddSequencer(TWeakPtr<FSequencer> InSequencer)
```

Передаёт управление Sequencers.AddUnique с аргументами InSequencer. Сам вызов записан как отдельная инструкция.

AST · строки 99–99

```
99 Вызывает Sequencers.AddUnique(InSequencer)
```

<a id="sym-1093002"></a>

## FSequencerEdMode::RemoveSequencer

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 100 · function

```
void FSequencerEdMode::RemoveSequencer(TWeakPtr<FSequencer> InSequencer)
```

Передаёт управление Sequencers.Remove с аргументами InSequencer. Сам вызов записан как отдельная инструкция.

AST · строки 100–100

```
100 Вызывает Sequencers.Remove(InSequencer)
```

<a id="sym-1093003"></a>

## FSequencerEdMode::GetSequencerSettings

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 101 · prototype

```
USequencerSettings * FSequencerEdMode::GetSequencerSettings() const
```

[Разбор связанной реализации](symbols-1093.md#sym-1092931)

<a id="sym-1093004"></a>

## FSequencerEdMode::OnSequencerReceivedFocus

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 102 · function

```
void FSequencerEdMode::OnSequencerReceivedFocus(TWeakPtr<FSequencer> InSequencer)
```

AST · строки 102–102

```
102 Вызывает Sequencers.Sort([=](TWeakPtr<FSequencer> A, TWeakPtr<FSequencer> B){ return A == InSequencer; })
```

<a id="sym-1093005"></a>

## FSequencerEdMode::OnSequencerReceivedFocus::__anon83ddd22e0102

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 102 · function

```
FSequencerEdMode::OnSequencerReceivedFocus::__anon83ddd22e0102(TWeakPtr<FSequencer> A, TWeakPtr<FSequencer> B)
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — [=]
102 Возвращает A == InSequencer
```

<a id="sym-1093006"></a>

## FSequencerEdMode::OnKeySelected

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 104 · prototype

```
void FSequencerEdMode::OnKeySelected(FViewport * Viewport,HMovieSceneKeyProxy * KeyProxy)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092948)

<a id="sym-1093007"></a>

## FSequencerEdMode::IsViewportSelectionLimited

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 106 · prototype

```
bool FSequencerEdMode::IsViewportSelectionLimited() const
```

[Разбор связанной реализации](symbols-1093.md#sym-1092954)

<a id="sym-1093008"></a>

## FSequencerEdMode::EnableSelectabilityTool

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 108 · prototype

```
void FSequencerEdMode::EnableSelectabilityTool(const bool bInEnabled)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092955)

<a id="sym-1093009"></a>

## FSequencerEdMode::IsObjectSelectableInViewport

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 110 · prototype

```
bool FSequencerEdMode::IsObjectSelectableInViewport(UObject * const InObject) const
```

[Разбор связанной реализации](symbols-1093.md#sym-1092956)

<a id="sym-1093010"></a>

## FSequencerEdMode::GetFirstActiveSequencer

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 112 · prototype

```
TSharedPtr<ISequencer> FSequencerEdMode::GetFirstActiveSequencer() const
```

[Разбор связанной реализации](symbols-1093.md#sym-1092934)

<a id="sym-1093011"></a>

## FSequencerEdMode::DrawTracks3D

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 115 · prototype

```
void FSequencerEdMode::DrawTracks3D(FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092952)

<a id="sym-1093012"></a>

## FSequencerEdMode::DrawTransformTrack

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 116 · prototype

```
void FSequencerEdMode::DrawTransformTrack(const TSharedPtr<ISequencer> & Sequencer,FPrimitiveDrawInterface * PDI,UMovieScene3DTransformTrack * TransformTrack,TArrayView<const TWeakObjectPtr<>> BoundObjects,const bool bIsSelected)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092949)

<a id="sym-1093013"></a>

## FSequencerEdMode::DrawAudioTracks

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 117 · prototype

```
void FSequencerEdMode::DrawAudioTracks(FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092953)

<a id="sym-1093014"></a>

## FSequencerEdModeTool::FSequencerEdModeTool

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 155 · prototype

```
FSequencerEdModeTool::FSequencerEdModeTool(FSequencerEdMode * InSequencerEdMode)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092957)

<a id="sym-1093015"></a>

## FSequencerEdModeTool::~FSequencerEdModeTool

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 156 · prototype

```
FSequencerEdModeTool::~FSequencerEdModeTool()
```

[Разбор связанной реализации](symbols-1093.md#sym-1092958)

<a id="sym-1093016"></a>

## FSequencerEdModeTool::GetName

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 158 · function

```
FString FSequencerEdModeTool::GetName() const
```

Возвращает результат TEXT с аргументами "Sequencer Edit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает TEXT("Sequencer Edit")
```

<a id="sym-1093017"></a>

## FSequencerEdModeTool::InputKey

Source/Editor/Sequencer/Private/SequencerEdMode.h, строка 163 · prototype

```
bool FSequencerEdModeTool::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-1093.md#sym-1092959)

Комментарий исходника

```
@return		true if the key was handled by this editor mode tool.
```

<a id="sym-1093018"></a>

## BuildDecorationContextMenu

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 36 · function

```
void BuildDecorationContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneSection * Section,const FGuid & ObjectBinding,TWeakPtr<ISequencer> Sequencer)
```

AST · строки 36–65

```
42 Если (!Section)
44   Завершает вызов без значения
47 Объявляет — TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
48 Если (!SequencerPtr)
50   Завершает вызов без значения
53 Перебор — for (TObjectPtr<UObject> DecorationObject : Section->GetDecorations())
55   Если (!DecorationObject)
57     Переходит к следующей итерации — continue;
60   Если (ISequencerDecorationEditor* Editor = SequencerPtr->FindDecorationEditor(DecorationObject->GetClass()))
62     Вызывает Editor->BuildSectionContextMenu(MenuBuilder, *Section, *DecorationObject, ObjectBinding, Sequencer)
```

<a id="sym-1093019"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 72 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FKeyHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1093020"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 73 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FKeyBarHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1093021"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 74 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FSectionEasingAreaHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1093022"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 75 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FSectionEasingHandleHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1093023"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 76 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FSectionHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1093024"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 77 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FSectionHotspotBase)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1093025"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 78 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FSectionResizeHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1093026"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 80 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IMouseHandlerHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1093027"></a>

## UE::Sequencer::FHotspotSelectionManager::FHotspotSelectionManager

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 82 · function

```
UE::Sequencer::FHotspotSelectionManager::FHotspotSelectionManager(const FPointerEvent * InMouseEvent,FSequencer * InSequencer)
```

AST · строки 82–97

```
83 Инициализирует — : MouseEvent(InMouseEvent) , Selection(InSequencer->GetViewModel()->GetSelection()) , Sequencer(InSequencer)
87 Записывает в EventSuppressor значение Selection->SuppressEventsLongRunning()
89 Записывает в bForceSelect значение !MouseEvent->IsControlDown()
90 Записывает в bAddingToSelection значение MouseEvent->IsShiftDown() || MouseEvent->IsControlDown()
92 Если (MouseEvent->GetEffectingButton() != EKeys::RightMouseButton)
95   Вызывает ConditionallyClearSelection()
```

<a id="sym-1093028"></a>

## UE::Sequencer::FHotspotSelectionManager::~FHotspotSelectionManager

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 99 · function

```
UE::Sequencer::FHotspotSelectionManager::~FHotspotSelectionManager()
```

Выполняет присваивание EventSuppressor из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–103

```
102 Записывает в EventSuppressor значение nullptr
```

<a id="sym-1093029"></a>

## UE::Sequencer::FHotspotSelectionManager::ConditionallyClearSelection

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 105 · function

```
void UE::Sequencer::FHotspotSelectionManager::ConditionallyClearSelection()
```

AST · строки 105–115

```
107 Если (!bAddingToSelection)
109   Вызывает Selection->TrackArea.Empty()
110   Вызывает Selection->KeySelection.Empty()
111   Вызывает Selection->MarkedFrames.Empty()
113   Записывает в bAddingToSelection значение true
```

<a id="sym-1093030"></a>

## UE::Sequencer::FHotspotSelectionManager::ToggleKeys

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 117 · function

```
void UE::Sequencer::FHotspotSelectionManager::ToggleKeys(TArrayView<const FSequencerSelectedKey> InKeys)
```

AST · строки 117–136

```
119 Перебор — for (const FSequencerSelectedKey& Key : InKeys)
121   Объявляет — const bool bIsSelected = Selection->KeySelection.IsSelected(Key.KeyHandle);
122   Если (bIsSelected && bForceSelect)
124     Переходит к следующей итерации — continue;
127   Если (!bIsSelected)
129     Вызывает Selection->KeySelection.Select(Key.WeakChannel.Pin(), Key.KeyHandle)
131   Иначе
133     Вызывает Selection->KeySelection.Deselect(Key.KeyHandle)
```

<a id="sym-1093031"></a>

## UE::Sequencer::FHotspotSelectionManager::ToggleModel

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 138 · function

```
void UE::Sequencer::FHotspotSelectionManager::ToggleModel(TSharedPtr<FViewModel> InModel)
```

AST · строки 138–168

```
140 Объявляет — const bool bIsSelected = Selection->TrackArea.IsSelected(InModel);
141 Если (bIsSelected && bForceSelect)
143   Завершает вызов без значения
146 Объявляет — TSharedPtr<ISelectableExtension> Selectable = InModel->CastThisShared<ISelectableExtension>();
147 Если (!Selectable)
149   Завершает вызов без значения
151 Иначе
151   Если (MouseEvent->GetEffectingButton() == EKeys::RightMouseButton && !EnumHasAnyFlags(Selectable->IsSelectable(), ESelectionIntent::ContextMenu))
153     Завершает вызов без значения
155   Иначе
155     Если (MouseEvent->GetEffectingButton() == EKeys::LeftMouseButton && !EnumHasAnyFlags(Selectable->IsSelectable(), ESelectionIntent::PersistentSelection))
157       Завершает вызов без значения
160 Если (!bIsSelected)
162   Вызывает Selection->TrackArea.Select(InModel)
164 Иначе
166   Вызывает Selection->TrackArea.Deselect(InModel)
```

<a id="sym-1093032"></a>

## UE::Sequencer::FHotspotSelectionManager::SelectKeysExclusive

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 170 · function

```
void UE::Sequencer::FHotspotSelectionManager::SelectKeysExclusive(TArrayView<const FSequencerSelectedKey> InKeys)
```

AST · строки 170–180

```
172 Перебор — for (const FSequencerSelectedKey& Key : InKeys)
174   Если (!Selection->KeySelection.IsSelected(Key.KeyHandle))
176     Вызывает ConditionallyClearSelection()
177     Вызывает Selection->KeySelection.Select(Key.WeakChannel.Pin(), Key.KeyHandle)
```

<a id="sym-1093033"></a>

## UE::Sequencer::FHotspotSelectionManager::DefaultModelSelection

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 181 · function

```
void UE::Sequencer::FHotspotSelectionManager::DefaultModelSelection(TSharedPtr<FViewModel> InModel)
```

AST · строки 181–195

```
183 Если (bForceSelect)
185   Вызывает SelectModelExclusive(InModel)
187 Иначе
187   Если (MouseEvent->IsControlDown())
189     Вызывает ToggleModel(InModel)
191   Иначе
191     Если (MouseEvent->IsShiftDown())
193       Вызывает Selection->TrackArea.Select(InModel)
```

<a id="sym-1093034"></a>

## UE::Sequencer::FHotspotSelectionManager::SelectModelExclusive

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 197 · function

```
void UE::Sequencer::FHotspotSelectionManager::SelectModelExclusive(TSharedPtr<FViewModel> InModel)
```

AST · строки 197–204

```
199 Если (!Selection->TrackArea.IsSelected(InModel))
201   Вызывает ConditionallyClearSelection()
202   Вызывает Selection->TrackArea.Select(InModel)
```

<a id="sym-1093035"></a>

## UE::Sequencer::FKeyHotspot::FKeyHotspot

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 206 · function

```
UE::Sequencer::FKeyHotspot::FKeyHotspot(const TArray<FSequencerSelectedKey> & InKeys,TWeakPtr<FSequencer> InWeakSequencer)
```

AST · строки 206–215

```
207 Инициализирует — : Keys(InKeys) , WeakSequencer(InWeakSequencer)
210 Вызывает RawKeys.Reserve(Keys.Num())
211 Перебор — for (const FSequencerSelectedKey& Key : InKeys)
213   Вызывает RawKeys.Add(Key.KeyHandle)
```

<a id="sym-1093036"></a>

## UE::Sequencer::FKeyHotspot::HandleMouseSelection

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 217 · function

```
void UE::Sequencer::FKeyHotspot::HandleMouseSelection(FHotspotSelectionManager & SelectionManager)
```

AST · строки 217–250

```
219 Если (SelectionManager.MouseEvent->GetEffectingButton() == EKeys::RightMouseButton)
221   Вызывает SelectionManager.SelectKeysExclusive(Keys.Array())
223 Иначе
226   Объявляет — TArray<FSequencerSelectedKey> UniqueKeysArray;
227   Перебор — for (const FSequencerSelectedKey& Key : Keys)
229     Если (Key.IsValid())
231       Объявляет — bool bFoundKey = false;
232       Перебор — for (const FSequencerSelectedKey& UniqueKey : UniqueKeysArray)
234         Если (Key.Section == UniqueKey.Section && Key.WeakChannel == UniqueKey.WeakChannel)
236           Записывает в bFoundKey значение true
237           Выходит из ближайшего цикла или switch — break;
241       Если (!bFoundKey)
243         Вызывает UniqueKeysArray.Add(Key)
248   Вызывает SelectionManager.ToggleKeys(UniqueKeysArray)
```

<a id="sym-1093037"></a>

## UE::Sequencer::FKeyHotspot::UpdateOnHover

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 252 · function

```
void UE::Sequencer::FKeyHotspot::UpdateOnHover(FTrackAreaViewModel & InTrackArea) const
```

Передаёт управление InTrackArea.AttemptToActivateTool с аргументами FSequencerEditTool_Movement::Identifier. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает InTrackArea.AttemptToActivateTool(FSequencerEditTool_Movement::Identifier)
```

<a id="sym-1093038"></a>

## UE::Sequencer::FKeyHotspot::GetDomain

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 257 · function

```
TOptional<ETimeDomain> UE::Sequencer::FKeyHotspot::GetDomain() const
```

AST · строки 257–289

```
259 Объявляет — TOptional<ETimeDomain> Domain;
261 Объявляет — TSet<const FChannelModel*> VisitedChannels;
262 Перебор — for (const FSequencerSelectedKey& Key : Keys)
264   Объявляет — TSharedPtr<FChannelModel> Channel = Key.WeakChannel.Pin();
265   Если (!Channel || VisitedChannels.Contains(Channel.Get()))
267     Переходит к следующей итерации — continue;
270   Вызывает VisitedChannels.Add(Channel.Get())
272   Объявляет — TViewModelPtr<ITimeDomainExtension> TimeDomain = Channel->FindAncestorOfType<ITimeDomainExtension>(true);
273   Если (TimeDomain)
275     Если (Domain && Domain != TimeDomain->GetDomain())
277       Возвращает TOptional<ETimeDomain>()
280     Записывает в Domain значение TimeDomain->GetDomain()
284 Если (!Domain)
286   Записывает в Domain значение ETimeDomain::Warped
288 Возвращает Domain
```

<a id="sym-1093039"></a>

## UE::Sequencer::FKeyHotspot::GetTime

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 291 · function

```
TOptional<FFrameNumber> UE::Sequencer::FKeyHotspot::GetTime() const
```

AST · строки 291–304

```
293 Объявляет — FFrameNumber Time = 0;
295 Если (auto It = Keys.CreateConstIterator(); It)
297   Объявляет — const FSequencerSelectedKey& Key = *It;
298   Объявляет — TArrayView<const FSequencerSelectedKey> FirstKey(&Key, 1);
299   Объявляет — TArrayView<FFrameNumber> FirstKeyTime(&Time, 1);
300   Вызывает GetKeyTimes(FirstKey, FirstKeyTime)
303 Возвращает Time
```

<a id="sym-1093040"></a>

## UE::Sequencer::FKeyHotspot::PopulateContextMenu

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 306 · function

```
bool UE::Sequencer::FKeyHotspot::PopulateContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,FFrameTime MouseDownTime)
```

AST · строки 306–310

```
308 Вызывает FKeyContextMenu::BuildMenu(MenuBuilder, MenuExtender, WeakSequencer)
309 Возвращает true
```

<a id="sym-1093041"></a>

## UE::Sequencer::FKeyBarHotspot::UpdateOnHover

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 312 · function

```
void UE::Sequencer::FKeyBarHotspot::UpdateOnHover(FTrackAreaViewModel & InTrackArea) const
```

AST · строки 312–314

```
313 Пустое тело функции.
```

<a id="sym-1093042"></a>

## UE::Sequencer::FKeyBarHotspot::GetTime

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 315 · function

```
TOptional<FFrameNumber> UE::Sequencer::FKeyBarHotspot::GetTime() const
```

AST · строки 315–327

```
317 Объявляет — FFrameNumber Time = 0;
319 Если (LeadingKeys.Num())
321   Объявляет — TArrayView<const FSequencerSelectedKey> FirstKey(&LeadingKeys.Last(), 1);
322   Объявляет — TArrayView<FFrameNumber> FirstKeyTime(&Time, 1);
323   Вызывает GetKeyTimes(FirstKey, FirstKeyTime)
326 Возвращает Time
```

<a id="sym-1093043"></a>

## UE::Sequencer::FKeyBarHotspot::PopulateContextMenu

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 329 · function

```
bool UE::Sequencer::FKeyBarHotspot::PopulateContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,FFrameTime MouseDownTime)
```

AST · строки 329–354

```
331 Объявляет — TArrayView<const FSequencerSelectedKey> FirstKey(&LeadingKeys.Last(), 1);
333 Если (FirstKey.Num() == 0 || !FirstKey[0].Section)
335   Возвращает false
338 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
340 Объявляет — TSharedPtr<FSectionModel> SectionModel = Sequencer->GetNodeTree()->GetSectionModel(FirstKey[0].Section);
341 Если (!SectionModel)
343   Возвращает false
346 Вызывает FSectionContextMenu::BuildMenu(MenuBuilder, MenuExtender, WeakSequencer, MouseDownTime)
348 Объявляет — TSharedPtr<IObjectBindingExtension> ObjectBinding = SectionModel->FindAncestorOfType<IObjectBindingExtension>();
349 Объявляет — FGuid ObjectBindingGuid = ObjectBinding ? ObjectBinding->GetObjectGuid() : FGuid();
350 Вызывает SectionModel->GetSectionInterface()->BuildSectionContextMenu(MenuBuilder, ObjectBindingGuid)
351 Вызывает BuildDecorationContextMenu(MenuBuilder, SectionModel->GetSection(), ObjectBindingGuid, Sequencer)
353 Возвращает true
```

<a id="sym-1093044"></a>

## UE::Sequencer::FKeyBarHotspot::GetCursor

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 356 · function

```
FCursorReply UE::Sequencer::FKeyBarHotspot::GetCursor() const
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::ResizeLeftRight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
```

<a id="sym-1093045"></a>

## UE::Sequencer::FKeyBarHotspot::HandleMouseSelection

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 361 · function

```
void UE::Sequencer::FKeyBarHotspot::HandleMouseSelection(FHotspotSelectionManager & SelectionManager)
```

AST · строки 361–384

```
363 Объявляет — TArrayView<const FSequencerSelectedKey> FirstKey(&LeadingKeys.Last(), 1);
365 Если (FirstKey.Num() == 0 || !FirstKey[0].Section)
367   Завершает вызов без значения
370 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
372 Объявляет — TSharedPtr<FSectionModel> SectionModel = Sequencer->GetNodeTree()->GetSectionModel(FirstKey[0].Section);
373 Если (!SectionModel)
375   Завершает вызов без значения
380 Если (SectionModel && SelectionManager.MouseEvent->GetEffectingButton() == EKeys::RightMouseButton)
382   Вызывает SelectionManager.SelectModelExclusive(SectionModel)
```

<a id="sym-1093046"></a>

## UE::Sequencer::FKeyBarHotspot::InitiateDrag

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 386 · function

```
TSharedPtr<ISequencerEditToolDragOperation> UE::Sequencer::FKeyBarHotspot::InitiateDrag(const FPointerEvent & MouseEvent)
```

AST · строки 386–512

```
388 Операция — struct FKeyBarDrag : ISequencerEditToolDragOperation, UE::Sequencer::ISnapCandidate { FFrameTime RelativeStartTime; TArray<FFrameTime> RelativeStartTimes; TArray<FSequencerSelectedKey> AllLinearKeys; TSet<FSequencerSelectedKey> AllKeys; TSharedPtr<FKeyBarHotspot> Hotspot; TUniquePtr<FScopedTransaction> Transaction; TSet<UObject*> ModifiedObjects; FSequencerSnapField SnapField; FKeyBarDrag(TSharedPtr<FKeyBarHotspot> InHotspot, TSharedPtr<FSequencer> InSequencer) : Hotspot(InHotspot) { AllKeys.Append(Hotspot->LeadingKeys); AllKeys.Append(Hotspot->TrailingKeys); FSequencerSelectedKey::AppendKeySelection(AllKeys, InSequencer->GetViewModel()->GetSelection()->KeySelection); AllLinearKeys = AllKeys.Array(); SnapField = FSequencerSnapField(*InSequencer, *this); SnapField.SetSnapToInterval(InSequencer->GetSequencerSettings()->GetForceWholeFrames()); } void OnBeginDrag(const FPointerEvent& MouseEvent, FVector2D LocalMousePos, const FVirtualTrackArea& VirtualTrackArea) override { RelativeStartTime = VirtualTrackArea.PixelToFrame(LocalMousePos.X); // Cache off the starting times TArray<FFrameNumber> AbsoluteStartTimes; AbsoluteStartTimes.SetNumUninitialized(AllLinearKeys.Num()); RelativeStartTimes.SetNumUninitialized(AllLinearKeys.Num()); // Make the times relative to the initial drag position GetKeyTimes(AllLinearKeys, AbsoluteStartTimes); for (int32 Index = 0; Index < AbsoluteStartTimes.Num() ; ++Index) { RelativeStartTimes[Index] = (AbsoluteStartTimes[Index] - RelativeStartTime); } Transaction = MakeUnique<FScopedTransaction>(LOCTEXT("DragKeyBarTransaction", "Move Keys")); for (const FSequencerSelectedKey& Key : AllLinearKeys) { TSharedPtr<FChannelModel> Channel = Key.WeakChannel.Pin(); UObject* OwningObject = Channel ? Channel->GetOwningObject() : nullptr; if (OwningObject && !ModifiedObjects.Contains(OwningObject)) { ModifiedObjects.Add(OwningObject); } } } void OnDrag(const FPointerEvent& MouseEvent, FVector2D LocalMousePos, const FVirtualTrackArea& VirtualTrackArea) override { UE::MovieScene::FScopedSignedObjectModifyDefer Defer(true); const FFrameTime NewTime = VirtualTrackArea.PixelToFrame(LocalMousePos.X); for (UObject* Object : ModifiedObjects) { Object->Modify(); } // Set the position of leading and trailing keys TArray<FFrameTime> NewKeyTimes; NewKeyTimes.SetNumUninitialized(RelativeStartTimes.Num()); for (int32 Index = 0; Index < RelativeStartTimes.Num(); ++Index) { NewKeyTimes[Index] = NewTime + RelativeStartTimes[Index]; } if (Hotspot.IsValid() && Hotspot->WeakSequencer.IsValid() && Hotspot->WeakSequencer.Pin()->GetSequencerSettings()->GetIsSnapEnabled()) { const float PixelSnapWidth = 20.f; const int32 SnapThreshold = VirtualTrackArea.PixelDeltaToFrame(PixelSnapWidth).FloorToFrame().Value; if (TOptional<FSequencerSnapField::FSnapResult> SnappedTime = SnapField.Snap(NewKeyTimes, SnapThreshold)) { FFrameTime SnappedDiff = SnappedTime->SnappedTime - SnappedTime->OriginalTime; for (int32 Index = 0; Index < RelativeStartTimes.Num(); ++Index) { NewKeyTimes[Index] = NewKeyTimes[Index] + SnappedDiff; } } } TArray<FFrameNumber> NewKeyFrames; NewKeyFrames.SetNumUninitialized(NewKeyTimes.Num()); for (int32 Index = 0; Index < NewKeyTimes.Num(); ++Index) { NewKeyFrames[Index] = NewKeyTimes[Index].RoundToFrame(); } SetKeyTimes(AllLinearKeys, NewKeyFrames); } void OnEndDrag( const FPointerEvent& MouseEvent, FVector2D LocalMousePos, const FVirtualTrackArea& VirtualTrackArea) override { Transaction.Reset(); } FCursorReply GetCursor() const override { return FCursorReply::Cursor(EMouseCursor::ResizeLeftRight); } int32 OnPaint(const FGeometry& AllottedGeometry, const FSlateRect& MyCullingRect, FSlateWindowElementList& OutDrawElements, int32 LayerId) const override { return LayerId; } bool IsKeyApplicable(FKeyHandle KeyHandle, const UE::Sequencer::FViewModelPtr& Owner) const override { using namespace UE::Sequencer; TSharedPtr<FChannelModel> Channel = Owner.ImplicitCast(); return Channel && !AllKeys.Contains(FSequencerSelectedKey(*Channel->GetSection(), Channel, KeyHandle)); } bool AreSectionBoundsApplicable(UMovieSceneSection* Section) const override { return true; } }
511 Возвращает MakeShared<FKeyBarDrag>(SharedThis(this), WeakSequencer.Pin())
```

<a id="sym-1093047"></a>

## UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::FKeyBarDrag

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 402 · function

```
UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::FKeyBarDrag(TSharedPtr<FKeyBarHotspot> InHotspot,TSharedPtr<FSequencer> InSequencer)
```

AST · строки 402–413

```
403 Инициализирует — : Hotspot(InHotspot)
405 Вызывает AllKeys.Append(Hotspot->LeadingKeys)
406 Вызывает AllKeys.Append(Hotspot->TrailingKeys)
407 Вызывает FSequencerSelectedKey::AppendKeySelection(AllKeys, InSequencer->GetViewModel()->GetSelection()->KeySelection)
409 Записывает в AllLinearKeys значение AllKeys.Array()
411 Записывает в SnapField значение FSequencerSnapField(*InSequencer, *this)
412 Вызывает SnapField.SetSnapToInterval(InSequencer->GetSequencerSettings()->GetForceWholeFrames())
```

<a id="sym-1093048"></a>

## UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::OnBeginDrag

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 415 · function

```
void UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::OnBeginDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 415–443

```
417 Записывает в RelativeStartTime значение VirtualTrackArea.PixelToFrame(LocalMousePos.X)
420 Объявляет — TArray<FFrameNumber> AbsoluteStartTimes;
421 Вызывает AbsoluteStartTimes.SetNumUninitialized(AllLinearKeys.Num())
422 Вызывает RelativeStartTimes.SetNumUninitialized(AllLinearKeys.Num())
425 Вызывает GetKeyTimes(AllLinearKeys, AbsoluteStartTimes)
426 Цикл — for (int32 Index = 0; Index < AbsoluteStartTimes.Num() ; ++Index)
428   Записывает в RelativeStartTimes[Index] значение (AbsoluteStartTimes[Index] - RelativeStartTime)
431 Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("DragKeyBarTransaction", "Move Keys"))
433 Перебор — for (const FSequencerSelectedKey& Key : AllLinearKeys)
435   Объявляет — TSharedPtr<FChannelModel> Channel = Key.WeakChannel.Pin();
436   Объявляет — UObject* OwningObject = Channel ? Channel->GetOwningObject() : nullptr;
438   Если (OwningObject && !ModifiedObjects.Contains(OwningObject))
440     Вызывает ModifiedObjects.Add(OwningObject)
```

<a id="sym-1093049"></a>

## UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::OnDrag

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 444 · function

```
void UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::OnDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 444–485

```
446 Объявляет — UE::MovieScene::FScopedSignedObjectModifyDefer Defer(true);
448 Объявляет — const FFrameTime NewTime = VirtualTrackArea.PixelToFrame(LocalMousePos.X);
450 Перебор — for (UObject* Object : ModifiedObjects)
452   Вызывает Object->Modify()
456 Объявляет — TArray<FFrameTime> NewKeyTimes;
457 Вызывает NewKeyTimes.SetNumUninitialized(RelativeStartTimes.Num())
459 Цикл — for (int32 Index = 0; Index < RelativeStartTimes.Num(); ++Index)
461   Записывает в NewKeyTimes[Index] значение NewTime + RelativeStartTimes[Index]
464 Если (Hotspot.IsValid() && Hotspot->WeakSequencer.IsValid() && Hotspot->WeakSequencer.Pin()->GetSequencerSettings()->GetIsSnapEnabled())
466   Объявляет — const float PixelSnapWidth = 20.f;
467   Объявляет — const int32 SnapThreshold = VirtualTrackArea.PixelDeltaToFrame(PixelSnapWidth).FloorToFrame().Value;
468   Если (TOptional<FSequencerSnapField::FSnapResult> SnappedTime = SnapField.Snap(NewKeyTimes, SnapThreshold))
470     Объявляет — FFrameTime SnappedDiff = SnappedTime->SnappedTime - SnappedTime->OriginalTime;
471     Цикл — for (int32 Index = 0; Index < RelativeStartTimes.Num(); ++Index)
473       Записывает в NewKeyTimes[Index] значение NewKeyTimes[Index] + SnappedDiff
478 Объявляет — TArray<FFrameNumber> NewKeyFrames;
479 Вызывает NewKeyFrames.SetNumUninitialized(NewKeyTimes.Num())
480 Цикл — for (int32 Index = 0; Index < NewKeyTimes.Num(); ++Index)
482   Записывает в NewKeyFrames[Index] значение NewKeyTimes[Index].RoundToFrame()
484 Вызывает SetKeyTimes(AllLinearKeys, NewKeyFrames)
```

<a id="sym-1093050"></a>

## UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::OnEndDrag

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 486 · function

```
void UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::OnEndDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const FVirtualTrackArea & VirtualTrackArea)
```

Передаёт управление Transaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 486–489

```
488 Вызывает Transaction.Reset()
```

<a id="sym-1093051"></a>

## UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::GetCursor

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 490 · function

```
FCursorReply UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::GetCursor() const
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::ResizeLeftRight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
```

<a id="sym-1093052"></a>

## UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::OnPaint

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 494 · function

```
int32 UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 494–497

```
496 Возвращает LayerId
```

<a id="sym-1093053"></a>

## UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::IsKeyApplicable

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 498 · function

```
bool UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::IsKeyApplicable(FKeyHandle KeyHandle,const UE::Sequencer::FViewModelPtr & Owner) const
```

AST · строки 498–504

```
500 Объявляет — using namespace UE::Sequencer;
502 Объявляет — TSharedPtr<FChannelModel> Channel = Owner.ImplicitCast();
503 Возвращает Channel && !AllKeys.Contains(FSequencerSelectedKey(*Channel->GetSection(), Channel, KeyHandle))
```

<a id="sym-1093054"></a>

## UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::AreSectionBoundsApplicable

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 505 · function

```
bool UE::Sequencer::FKeyBarHotspot::InitiateDrag::FKeyBarDrag::AreSectionBoundsApplicable(UMovieSceneSection * Section) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 505–508

```
507 Возвращает true
```

<a id="sym-1093055"></a>

## UE::Sequencer::FSectionHotspotBase::GetSection

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 514 · function

```
UMovieSceneSection * UE::Sequencer::FSectionHotspotBase::GetSection() const
```

AST · строки 514–521

```
516 Если (TSharedPtr<FSectionModel> Model = WeakSectionModel.Pin())
518   Возвращает Model->GetSection()
520 Возвращает nullptr
```

<a id="sym-1093056"></a>

## UE::Sequencer::FSectionHotspotBase::HandleMouseSelection

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 523 · function

```
void UE::Sequencer::FSectionHotspotBase::HandleMouseSelection(FHotspotSelectionManager & SelectionManager)
```

AST · строки 523–532

```
527 Объявляет — TSharedPtr<FSectionModel> Section = WeakSectionModel.Pin();
528 Если (Section && SelectionManager.MouseEvent->GetEffectingButton() == EKeys::RightMouseButton)
530   Вызывает SelectionManager.SelectModelExclusive(Section)
```

<a id="sym-1093057"></a>

## UE::Sequencer::FSectionHotspotBase::GetTime

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 534 · function

```
TOptional<FFrameNumber> UE::Sequencer::FSectionHotspotBase::GetTime() const
```

AST · строки 534–538

```
536 Объявляет — UMovieSceneSection* ThisSection = GetSection();
537 Возвращает ThisSection && ThisSection->HasStartFrame() ? ThisSection->GetInclusiveStartFrame() : TOptional<FFrameNumber>()
```

<a id="sym-1093058"></a>

## UE::Sequencer::FSectionHotspotBase::GetOffsetTime

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 540 · function

```
TOptional<FFrameTime> UE::Sequencer::FSectionHotspotBase::GetOffsetTime() const
```

AST · строки 540–544

```
542 Объявляет — UMovieSceneSection* ThisSection = GetSection();
543 Возвращает ThisSection ? ThisSection->GetOffsetTime() : TOptional<FFrameTime>()
```

<a id="sym-1093059"></a>

## UE::Sequencer::FSectionHotspotBase::UpdateOnHover

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 546 · function

```
void UE::Sequencer::FSectionHotspotBase::UpdateOnHover(FTrackAreaViewModel & InTrackArea) const
```

AST · строки 546–592

```
548 Объявляет — UMovieSceneSection* ThisSection = GetSection();
551 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
552 Если (!Sequencer)
554   Завершает вызов без значения
557 Если (Sequencer->GetViewModel()->GetSelection()->TrackArea.IsSelected(WeakSectionModel))
559   Если (ThisSection && ThisSection->GetRange() != TRange<FFrameNumber>::All())
561     Вызывает InTrackArea.AttemptToActivateTool(FSequencerEditTool_Movement::Identifier)
564 Иначе
564   Если (ThisSection)
567     Объявляет — TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin();
568     Объявляет — TSharedPtr<ISequencerSection> SectionInterface = SectionModel ? SectionModel->GetSectionInterface() : nullptr;
569     Объявляет — const bool bShowKeyArea = !SectionInterface || SectionInterface->ShouldShowKeyAreaWhenCollapsed();
572     Если (bShowKeyArea)
574       Перебор — for (const FMovieSceneChannelEntry& Entry : ThisSection->GetChannelProxy().GetAllEntries())
576         Перебор — for (const FMovieSceneChannel* Channel : Entry.GetChannels())
578           Если (Channel && Channel->GetNumKeys() != 0)
580             Вызывает InTrackArea.AttemptToActivateTool(FSequencerEditTool_Selection::Identifier)
581             Завершает вызов без значения
587     Если (ThisSection->GetRange() != TRange<FFrameNumber>::All())
589       Вызывает InTrackArea.AttemptToActivateTool(FSequencerEditTool_Movement::Identifier)
```

<a id="sym-1093060"></a>

## UE::Sequencer::FSectionHotspotBase::PopulateContextMenu

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 594 · function

```
bool UE::Sequencer::FSectionHotspotBase::PopulateContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,FFrameTime MouseDownTime)
```

AST · строки 594–609

```
596 Объявляет — TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin();
597 Объявляет — UMovieSceneSection* ThisSection = SectionModel ? SectionModel->GetSection() : nullptr;
598 Если (ThisSection)
600   Вызывает FSectionContextMenu::BuildMenu(MenuBuilder, MenuExtender, WeakSequencer, MouseDownTime)
602   Объявляет — TSharedPtr<IObjectBindingExtension> ObjectBinding = SectionModel->FindAncestorOfType<IObjectBindingExtension>();
603   Объявляет — FGuid ObjectBindingGuid = ObjectBinding ? ObjectBinding->GetObjectGuid() : FGuid();
604   Вызывает SectionModel->GetSectionInterface()->BuildSectionContextMenu(MenuBuilder, ObjectBindingGuid)
605   Вызывает BuildDecorationContextMenu(MenuBuilder, ThisSection, ObjectBindingGuid, WeakSequencer.Pin())
608 Возвращает true
```

<a id="sym-1093061"></a>

## UE::Sequencer::FSectionHotspot::HandleMouseSelection

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 611 · function

```
void UE::Sequencer::FSectionHotspot::HandleMouseSelection(FHotspotSelectionManager & SelectionManager)
```

AST · строки 611–622

```
613 Объявляет — TSharedPtr<FSectionModel> Section = WeakSectionModel.Pin();
614 Если (Section && SelectionManager.MouseEvent->GetEffectingButton() == EKeys::LeftMouseButton)
616   Вызывает SelectionManager.ToggleModel(Section)
618 Иначе
620   Вызывает FSectionHotspotBase::HandleMouseSelection(SelectionManager)
```

<a id="sym-1093062"></a>

## UE::Sequencer::FSectionResizeHotspot::GetTime

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 624 · function

```
TOptional<FFrameNumber> UE::Sequencer::FSectionResizeHotspot::GetTime() const
```

AST · строки 624–632

```
626 Объявляет — UMovieSceneSection* ThisSection = GetSection();
627 Если (!ThisSection)
629   Возвращает TOptional<FFrameNumber>()
631 Возвращает HandleType == Left ? ThisSection->GetInclusiveStartFrame() : ThisSection->GetExclusiveEndFrame()
```

<a id="sym-1093063"></a>

## UE::Sequencer::FSectionResizeHotspot::UpdateOnHover

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 634 · function

```
void UE::Sequencer::FSectionResizeHotspot::UpdateOnHover(FTrackAreaViewModel & InTrackArea) const
```

Передаёт управление InTrackArea.AttemptToActivateTool с аргументами FSequencerEditTool_Movement::Identifier. Сам вызов записан как отдельная инструкция.

AST · строки 634–637

```
636 Вызывает InTrackArea.AttemptToActivateTool(FSequencerEditTool_Movement::Identifier)
```

<a id="sym-1093064"></a>

## UE::Sequencer::FSectionResizeHotspot::InitiateDrag

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 639 · function

```
TSharedPtr<ISequencerEditToolDragOperation> UE::Sequencer::FSectionResizeHotspot::InitiateDrag(const FPointerEvent & MouseEvent)
```

AST · строки 639–654

```
641 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
642 Объявляет — TSharedPtr<FSequencerSelection> Selection = Sequencer->GetViewModel()->GetSelection();
644 Если (!Selection->TrackArea.IsSelected(WeakSectionModel))
646   Объявляет — FSelectionEventSuppressor SuppressEvents = Selection->SuppressEvents();
648   Вызывает Selection->Empty()
649   Вызывает Selection->TrackArea.Select(WeakSectionModel)
652 Объявляет — const bool bIsSlipping = false;
653 Возвращает MakeShareable( new FResizeSection(*Sequencer, HandleType == Right, bIsSlipping) )
```

<a id="sym-1093065"></a>

## UE::Sequencer::FSectionResizeHotspot::GetCursorDecorator

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 656 · function

```
const FSlateBrush * UE::Sequencer::FSectionResizeHotspot::GetCursorDecorator(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 656–666

```
658 Если (CursorEvent.IsControlDown())
660   Возвращает FAppStyle::Get().GetBrush(TEXT("Sequencer.CursorDecorator_Retime"))
662 Иначе
664   Возвращает ITrackAreaHotspot::GetCursorDecorator(MyGeometry, CursorEvent)
```

<a id="sym-1093066"></a>

## UE::Sequencer::FSectionEasingHandleHotspot::GetTime

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 668 · function

```
TOptional<FFrameNumber> UE::Sequencer::FSectionEasingHandleHotspot::GetTime() const
```

AST · строки 668–683

```
670 Объявляет — UMovieSceneSection* ThisSection = GetSection();
671 Если (ThisSection)
673   Если (HandleType == ESequencerEasingType::In && !ThisSection->GetEaseInRange().IsEmpty())
675     Возвращает ThisSection->GetEaseInRange().GetUpperBoundValue()
677   Иначе
677     Если (HandleType == ESequencerEasingType::Out && !ThisSection->GetEaseOutRange().IsEmpty())
679       Возвращает ThisSection->GetEaseOutRange().GetLowerBoundValue()
682 Возвращает TOptional<FFrameNumber>()
```

<a id="sym-1093067"></a>

## UE::Sequencer::FSectionEasingHandleHotspot::UpdateOnHover

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 685 · function

```
void UE::Sequencer::FSectionEasingHandleHotspot::UpdateOnHover(FTrackAreaViewModel & InTrackArea) const
```

Передаёт управление InTrackArea.AttemptToActivateTool с аргументами FSequencerEditTool_Movement::Identifier. Сам вызов записан как отдельная инструкция.

AST · строки 685–688

```
687 Вызывает InTrackArea.AttemptToActivateTool(FSequencerEditTool_Movement::Identifier)
```

<a id="sym-1093068"></a>

## UE::Sequencer::FSectionEasingHandleHotspot::PopulateContextMenu

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 690 · function

```
bool UE::Sequencer::FSectionEasingHandleHotspot::PopulateContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,FFrameTime MouseDownTime)
```

AST · строки 690–694

```
692 Вызывает FEasingContextMenu::BuildMenu(MenuBuilder, MenuExtender, { FEasingAreaHandle{WeakSectionModel, HandleType} }, WeakSequencer, MouseDownTime)
693 Возвращает true
```

<a id="sym-1093069"></a>

## UE::Sequencer::FSectionEasingHandleHotspot::InitiateDrag

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 696 · function

```
TSharedPtr<ISequencerEditToolDragOperation> UE::Sequencer::FSectionEasingHandleHotspot::InitiateDrag(const FPointerEvent & MouseEvent)
```

AST · строки 696–701

```
698 Объявляет — UMovieSceneSection* Section = GetSection();
699 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
700 Возвращает MakeShareable( new FManipulateSectionEasing(*static_cast<FSequencer*>(Sequencer.Get()), Section, HandleType == ESequencerEasingType::In) )
```

<a id="sym-1093070"></a>

## UE::Sequencer::FSectionEasingHandleHotspot::GetCursorDecorator

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 703 · function

```
const FSlateBrush * UE::Sequencer::FSectionEasingHandleHotspot::GetCursorDecorator(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 703–706

```
705 Возвращает FAppStyle::Get().GetBrush(TEXT("Sequencer.CursorDecorator_EasingHandle"))
```

<a id="sym-1093071"></a>

## UE::Sequencer::FSectionEasingAreaHotspot::PopulateContextMenu

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 708 · function

```
bool UE::Sequencer::FSectionEasingAreaHotspot::PopulateContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,FFrameTime MouseDownTime)
```

AST · строки 708–726

```
710 Объявляет — using namespace UE::Sequencer;
712 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
713 Вызывает FEasingContextMenu::BuildMenu(MenuBuilder, MenuExtender, Easings, WeakSequencer, MouseDownTime)
715 Объявляет — TSharedPtr<FSectionModel> SectionModel = WeakSectionModel.Pin();
716 Объявляет — UMovieSceneSection* ThisSection = SectionModel ? SectionModel->GetSection() : nullptr;
717 Если (ThisSection)
719   Объявляет — TSharedPtr<IObjectBindingExtension> ObjectBinding = SectionModel->FindAncestorOfType<IObjectBindingExtension>();
720   Объявляет — FGuid ObjectBindingGuid = ObjectBinding ? ObjectBinding->GetObjectGuid() : FGuid();
721   Вызывает SectionModel->GetSectionInterface()->BuildSectionContextMenu(MenuBuilder, ObjectBindingGuid)
722   Вызывает BuildDecorationContextMenu(MenuBuilder, ThisSection, ObjectBindingGuid, Sequencer)
725 Возвращает true
```

<a id="sym-1093072"></a>

## UE::Sequencer::FSectionEasingAreaHotspot::HandleMouseSelection

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 728 · function

```
void UE::Sequencer::FSectionEasingAreaHotspot::HandleMouseSelection(FHotspotSelectionManager & SelectionManager)
```

AST · строки 728–739

```
730 Объявляет — TSharedPtr<FSectionModel> Section = WeakSectionModel.Pin();
731 Если (Section && SelectionManager.MouseEvent->GetEffectingButton() == EKeys::LeftMouseButton)
733   Вызывает SelectionManager.ToggleModel(Section)
735 Иначе
737   Вызывает FSectionHotspotBase::HandleMouseSelection(SelectionManager)
```

<a id="sym-1093073"></a>

## UE::Sequencer::FSectionEasingAreaHotspot::Contains

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 741 · function

```
bool UE::Sequencer::FSectionEasingAreaHotspot::Contains(UMovieSceneSection * InSection) const
```

AST · строки 741–744

```
743 Возвращает Easings.ContainsByPredicate([=](const FEasingAreaHandle& InHandle){ return InHandle.WeakSectionModel.IsValid() && InHandle.WeakSectionModel.Pin()->GetSection() == InSection; })
```

<a id="sym-1093074"></a>

## UE::Sequencer::FSectionEasingAreaHotspot::Contains::__anon7c226c3f0102

Source/Editor/Sequencer/Private/SequencerHotspots.cpp, строка 743 · function

```
UE::Sequencer::FSectionEasingAreaHotspot::Contains::__anon7c226c3f0102(const FEasingAreaHandle& InHandle)
```

Лямбда AST · строки 743–743

```
743 Захват лямбды — [=]
743 Возвращает InHandle.WeakSectionModel.IsValid() && InHandle.WeakSectionModel.Pin()->GetSection() == InSection
```

<a id="sym-1093075"></a>

## UE::Sequencer::FHotspotSelectionManager::FHotspotSelectionManager

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 37 · prototype

```
UE::Sequencer::FHotspotSelectionManager::FHotspotSelectionManager(const FPointerEvent * InMouseEvent,FSequencer * InSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093027)

<a id="sym-1093076"></a>

## UE::Sequencer::FHotspotSelectionManager::~FHotspotSelectionManager

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 38 · prototype

```
UE::Sequencer::FHotspotSelectionManager::~FHotspotSelectionManager()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093028)

<a id="sym-1093077"></a>

## UE::Sequencer::FHotspotSelectionManager::ConditionallyClearSelection

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 40 · prototype

```
void UE::Sequencer::FHotspotSelectionManager::ConditionallyClearSelection()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093029)

<a id="sym-1093078"></a>

## UE::Sequencer::FHotspotSelectionManager::ToggleKeys

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 42 · prototype

```
void UE::Sequencer::FHotspotSelectionManager::ToggleKeys(TArrayView<const FSequencerSelectedKey> InKeys)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093030)

<a id="sym-1093079"></a>

## UE::Sequencer::FHotspotSelectionManager::ToggleModel

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 43 · prototype

```
void UE::Sequencer::FHotspotSelectionManager::ToggleModel(TSharedPtr<FViewModel> InModel)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093031)

<a id="sym-1093080"></a>

## UE::Sequencer::FHotspotSelectionManager::DefaultModelSelection

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 44 · prototype

```
void UE::Sequencer::FHotspotSelectionManager::DefaultModelSelection(TSharedPtr<FViewModel> InModel)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093033)

<a id="sym-1093081"></a>

## UE::Sequencer::FHotspotSelectionManager::SelectKeysExclusive

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 46 · prototype

```
void UE::Sequencer::FHotspotSelectionManager::SelectKeysExclusive(TArrayView<const FSequencerSelectedKey> InKeys)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093032)

<a id="sym-1093082"></a>

## UE::Sequencer::FHotspotSelectionManager::SelectModelExclusive

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 47 · prototype

```
void UE::Sequencer::FHotspotSelectionManager::SelectModelExclusive(TSharedPtr<FViewModel> InModel)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093034)

<a id="sym-1093083"></a>

## UE::Sequencer::IMouseHandlerHotspot::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 52 · prototype

```
UE::Sequencer::IMouseHandlerHotspot::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID(IMouseHandlerHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1978)

<a id="sym-1093084"></a>

## UE::Sequencer::IMouseHandlerHotspot::~IMouseHandlerHotspot

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 54 · prototype

```
UE::Sequencer::IMouseHandlerHotspot::~IMouseHandlerHotspot()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1093085"></a>

## UE::Sequencer::IMouseHandlerHotspot::HandleMouseSelection

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 56 · prototype

```
void UE::Sequencer::IMouseHandlerHotspot::HandleMouseSelection(FHotspotSelectionManager & SelectionManager)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1093086"></a>

## UE::Sequencer::FKeyHotspot::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 68 · prototype

```
UE::Sequencer::FKeyHotspot::UE_SEQUENCER_DECLARE_CASTABLE(FKeyHotspot,ITrackAreaHotspot,IMouseHandlerHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1093087"></a>

## UE::Sequencer::FKeyHotspot::FKeyHotspot

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 70 · prototype

```
UE::Sequencer::FKeyHotspot::FKeyHotspot(const TArray<FSequencerSelectedKey> & InKeys,TWeakPtr<FSequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093035)

<a id="sym-1093088"></a>

## UE::Sequencer::FKeyHotspot::UpdateOnHover

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 72 · prototype

```
void UE::Sequencer::FKeyHotspot::UpdateOnHover(FTrackAreaViewModel & InTrackArea) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093037)

<a id="sym-1093089"></a>

## UE::Sequencer::FKeyHotspot::GetDomain

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 73 · prototype

```
TOptional<ETimeDomain> UE::Sequencer::FKeyHotspot::GetDomain() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093038)

<a id="sym-1093090"></a>

## UE::Sequencer::FKeyHotspot::GetTime

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 74 · prototype

```
TOptional<FFrameNumber> UE::Sequencer::FKeyHotspot::GetTime() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093039)

<a id="sym-1093091"></a>

## UE::Sequencer::FKeyHotspot::PopulateContextMenu

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 75 · prototype

```
bool UE::Sequencer::FKeyHotspot::PopulateContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,FFrameTime MouseDownTime)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093040)

<a id="sym-1093092"></a>

## UE::Sequencer::FKeyHotspot::HandleMouseSelection

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 77 · prototype

```
void UE::Sequencer::FKeyHotspot::HandleMouseSelection(FHotspotSelectionManager & SelectionManager)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093036)

<a id="sym-1093093"></a>

## UE::Sequencer::FKeyBarHotspot::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 91 · prototype

```
UE::Sequencer::FKeyBarHotspot::UE_SEQUENCER_DECLARE_CASTABLE(FKeyBarHotspot,ITrackAreaHotspot,IMouseHandlerHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1093094"></a>

## UE::Sequencer::FKeyBarHotspot::FKeyBarHotspot

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 93 · function

```
UE::Sequencer::FKeyBarHotspot::FKeyBarHotspot(const TRange<FFrameTime> & InRange,TArray<FSequencerSelectedKey> && InLeadingKeys,TArray<FSequencerSelectedKey> && InTrailingKeys,TWeakPtr<FSequencer> InWeakSequencer)
```

AST · строки 93–98

```
94 Инициализирует — : LeadingKeys(MoveTemp(InLeadingKeys)) , TrailingKeys(MoveTemp(InTrailingKeys)) , WeakSequencer(InWeakSequencer) , Range(InRange)
98 Пустое тело функции.
```

<a id="sym-1093095"></a>

## UE::Sequencer::FKeyBarHotspot::UpdateOnHover

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 100 · prototype

```
void UE::Sequencer::FKeyBarHotspot::UpdateOnHover(FTrackAreaViewModel & InTrackArea) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093041)

<a id="sym-1093096"></a>

## UE::Sequencer::FKeyBarHotspot::GetTime

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 101 · prototype

```
TOptional<FFrameNumber> UE::Sequencer::FKeyBarHotspot::GetTime() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093042)

<a id="sym-1093097"></a>

## UE::Sequencer::FKeyBarHotspot::PopulateContextMenu

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 102 · prototype

```
bool UE::Sequencer::FKeyBarHotspot::PopulateContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,FFrameTime MouseDownTime)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093043)

<a id="sym-1093098"></a>

## UE::Sequencer::FKeyBarHotspot::InitiateDrag

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 103 · prototype

```
TSharedPtr<ISequencerEditToolDragOperation> UE::Sequencer::FKeyBarHotspot::InitiateDrag(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093046)

<a id="sym-1093099"></a>

## UE::Sequencer::FKeyBarHotspot::GetCursor

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 104 · prototype

```
FCursorReply UE::Sequencer::FKeyBarHotspot::GetCursor() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093044)

<a id="sym-1093100"></a>

## UE::Sequencer::FKeyBarHotspot::HandleMouseSelection

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 107 · prototype

```
void UE::Sequencer::FKeyBarHotspot::HandleMouseSelection(FHotspotSelectionManager & SelectionManager)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093045)

Комментарий исходника

```
IMouseHandlerHotspot
```

<a id="sym-1093101"></a>

## UE::Sequencer::FSectionHotspotBase::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 120 · prototype

```
UE::Sequencer::FSectionHotspotBase::UE_SEQUENCER_DECLARE_CASTABLE(FSectionHotspotBase,ITrackAreaHotspot,IMouseHandlerHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1093102"></a>

## UE::Sequencer::FSectionHotspotBase::FSectionHotspotBase

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 122 · function

```
UE::Sequencer::FSectionHotspotBase::FSectionHotspotBase(TWeakPtr<FSectionModel> InSectionModel,TWeakPtr<FSequencer> InWeakSequencer)
```

AST · строки 122–125

```
123 Инициализирует — : WeakSectionModel(InSectionModel) , WeakSequencer(InWeakSequencer)
125 Пустое тело функции.
```

<a id="sym-1093103"></a>

## UE::Sequencer::FSectionHotspotBase::UpdateOnHover

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 127 · prototype

```
void UE::Sequencer::FSectionHotspotBase::UpdateOnHover(FTrackAreaViewModel & InTrackArea) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093059)

<a id="sym-1093104"></a>

## UE::Sequencer::FSectionHotspotBase::GetTime

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 128 · prototype

```
TOptional<FFrameNumber> UE::Sequencer::FSectionHotspotBase::GetTime() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093057)

<a id="sym-1093105"></a>

## UE::Sequencer::FSectionHotspotBase::GetOffsetTime

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 129 · prototype

```
TOptional<FFrameTime> UE::Sequencer::FSectionHotspotBase::GetOffsetTime() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093058)

<a id="sym-1093106"></a>

## UE::Sequencer::FSectionHotspotBase::InitiateDrag

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 130 · function

```
TSharedPtr<ISequencerEditToolDragOperation> UE::Sequencer::FSectionHotspotBase::InitiateDrag(const FPointerEvent & MouseEvent)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 130–130

```
130 Возвращает nullptr
```

<a id="sym-1093107"></a>

## UE::Sequencer::FSectionHotspotBase::PopulateContextMenu

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 131 · prototype

```
bool UE::Sequencer::FSectionHotspotBase::PopulateContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,FFrameTime MouseDownTime)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093060)

<a id="sym-1093108"></a>

## UE::Sequencer::FSectionHotspotBase::HandleMouseSelection

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 134 · prototype

```
void UE::Sequencer::FSectionHotspotBase::HandleMouseSelection(FHotspotSelectionManager & SelectionManager)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093056)

Комментарий исходника

```
IMouseHandlerHotspot
```

<a id="sym-1093109"></a>

## UE::Sequencer::FSectionHotspotBase::GetSection

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 136 · prototype

```
UMovieSceneSection * UE::Sequencer::FSectionHotspotBase::GetSection() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093055)

<a id="sym-1093110"></a>

## UE::Sequencer::FSectionHotspot::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 146 · prototype

```
UE::Sequencer::FSectionHotspot::UE_SEQUENCER_DECLARE_CASTABLE(FSectionHotspot,FSectionHotspotBase)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1093111"></a>

## UE::Sequencer::FSectionHotspot::FSectionHotspot

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 148 · function

```
UE::Sequencer::FSectionHotspot::FSectionHotspot(TWeakPtr<FSectionModel> InSectionModel,TWeakPtr<FSequencer> InWeakSequencer)
```

AST · строки 148–150

```
149 Инициализирует — : FSectionHotspotBase(InSectionModel, InWeakSequencer)
150 Пустое тело функции.
```

<a id="sym-1093112"></a>

## UE::Sequencer::FSectionHotspot::HandleMouseSelection

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 153 · prototype

```
void UE::Sequencer::FSectionHotspot::HandleMouseSelection(FHotspotSelectionManager & SelectionManager)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093061)

Комментарий исходника

```
IMouseHandlerHotspot
```

<a id="sym-1093113"></a>

## UE::Sequencer::FSectionResizeHotspot::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 160 · prototype

```
UE::Sequencer::FSectionResizeHotspot::UE_SEQUENCER_DECLARE_CASTABLE(FSectionResizeHotspot,FSectionHotspotBase)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1093114"></a>

## UE::Sequencer::FSectionResizeHotspot::FSectionResizeHotspot

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 168 · function

```
UE::Sequencer::FSectionResizeHotspot::FSectionResizeHotspot(EHandle InHandleType,TWeakPtr<FSectionModel> InSectionModel,TWeakPtr<FSequencer> InWeakSequencer)
```

AST · строки 168–171

```
169 Инициализирует — : FSectionHotspotBase(InSectionModel, InWeakSequencer) , HandleType(InHandleType)
171 Пустое тело функции.
```

<a id="sym-1093115"></a>

## UE::Sequencer::FSectionResizeHotspot::UpdateOnHover

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 173 · prototype

```
void UE::Sequencer::FSectionResizeHotspot::UpdateOnHover(FTrackAreaViewModel & InTrackArea) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093063)

<a id="sym-1093116"></a>

## UE::Sequencer::FSectionResizeHotspot::GetTime

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 174 · prototype

```
TOptional<FFrameNumber> UE::Sequencer::FSectionResizeHotspot::GetTime() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093062)

<a id="sym-1093117"></a>

## UE::Sequencer::FSectionResizeHotspot::InitiateDrag

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 175 · prototype

```
TSharedPtr<ISequencerEditToolDragOperation> UE::Sequencer::FSectionResizeHotspot::InitiateDrag(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093064)

<a id="sym-1093118"></a>

## UE::Sequencer::FSectionResizeHotspot::GetCursor

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 176 · function

```
FCursorReply UE::Sequencer::FSectionResizeHotspot::GetCursor() const
```

Возвращает результат FCursorReply::Cursor с аргументами  EMouseCursor::ResizeLeftRight . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает FCursorReply::Cursor( EMouseCursor::ResizeLeftRight )
```

<a id="sym-1093119"></a>

## UE::Sequencer::FSectionResizeHotspot::GetCursorDecorator

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 177 · prototype

```
const FSlateBrush * UE::Sequencer::FSectionResizeHotspot::GetCursorDecorator(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093065)

<a id="sym-1093120"></a>

## UE::Sequencer::FSectionEasingHandleHotspot::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 186 · prototype

```
UE::Sequencer::FSectionEasingHandleHotspot::UE_SEQUENCER_DECLARE_CASTABLE(FSectionEasingHandleHotspot,FSectionHotspotBase)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1093121"></a>

## UE::Sequencer::FSectionEasingHandleHotspot::FSectionEasingHandleHotspot

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 188 · function

```
UE::Sequencer::FSectionEasingHandleHotspot::FSectionEasingHandleHotspot(ESequencerEasingType InHandleType,TWeakPtr<FSectionModel> InSectionModel,TWeakPtr<FSequencer> InWeakSequencer)
```

AST · строки 188–191

```
189 Инициализирует — : FSectionHotspotBase(InSectionModel, InWeakSequencer) , HandleType(InHandleType)
191 Пустое тело функции.
```

<a id="sym-1093122"></a>

## UE::Sequencer::FSectionEasingHandleHotspot::UpdateOnHover

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 193 · prototype

```
void UE::Sequencer::FSectionEasingHandleHotspot::UpdateOnHover(FTrackAreaViewModel & InTrackArea) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093067)

<a id="sym-1093123"></a>

## UE::Sequencer::FSectionEasingHandleHotspot::PopulateContextMenu

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 194 · prototype

```
bool UE::Sequencer::FSectionEasingHandleHotspot::PopulateContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,FFrameTime MouseDownTime)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093068)

<a id="sym-1093124"></a>

## UE::Sequencer::FSectionEasingHandleHotspot::GetTime

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 195 · prototype

```
TOptional<FFrameNumber> UE::Sequencer::FSectionEasingHandleHotspot::GetTime() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093066)

<a id="sym-1093125"></a>

## UE::Sequencer::FSectionEasingHandleHotspot::InitiateDrag

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 196 · prototype

```
TSharedPtr<ISequencerEditToolDragOperation> UE::Sequencer::FSectionEasingHandleHotspot::InitiateDrag(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093069)

<a id="sym-1093126"></a>

## UE::Sequencer::FSectionEasingHandleHotspot::GetCursor

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 197 · function

```
FCursorReply UE::Sequencer::FSectionEasingHandleHotspot::GetCursor() const
```

Возвращает результат FCursorReply::Cursor с аргументами  EMouseCursor::ResizeLeftRight . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает FCursorReply::Cursor( EMouseCursor::ResizeLeftRight )
```

<a id="sym-1093127"></a>

## UE::Sequencer::FSectionEasingHandleHotspot::GetCursorDecorator

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 198 · prototype

```
const FSlateBrush * UE::Sequencer::FSectionEasingHandleHotspot::GetCursorDecorator(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093070)

<a id="sym-1093128"></a>

## UE::Sequencer::FSectionEasingAreaHotspot::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 213 · prototype

```
UE::Sequencer::FSectionEasingAreaHotspot::UE_SEQUENCER_DECLARE_CASTABLE(FSectionEasingAreaHotspot,FSectionHotspotBase)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1093129"></a>

## UE::Sequencer::FSectionEasingAreaHotspot::FSectionEasingAreaHotspot

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 215 · function

```
UE::Sequencer::FSectionEasingAreaHotspot::FSectionEasingAreaHotspot(const TArray<FEasingAreaHandle> & InEasings,TWeakPtr<FSectionModel> InSectionModel,TWeakPtr<FSequencer> InWeakSequencer)
```

AST · строки 215–218

```
216 Инициализирует — : FSectionHotspotBase(InSectionModel, InWeakSequencer) , Easings(InEasings)
218 Пустое тело функции.
```

<a id="sym-1093130"></a>

## UE::Sequencer::FSectionEasingAreaHotspot::PopulateContextMenu

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 220 · prototype

```
bool UE::Sequencer::FSectionEasingAreaHotspot::PopulateContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,FFrameTime MouseDownTime)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093071)

<a id="sym-1093131"></a>

## UE::Sequencer::FSectionEasingAreaHotspot::HandleMouseSelection

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 223 · prototype

```
void UE::Sequencer::FSectionEasingAreaHotspot::HandleMouseSelection(FHotspotSelectionManager & SelectionManager)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093072)

Комментарий исходника

```
IMouseHandlerHotspot
```

<a id="sym-1093132"></a>

## UE::Sequencer::FSectionEasingAreaHotspot::Contains

Source/Editor/Sequencer/Private/SequencerHotspots.h, строка 225 · prototype

```
bool UE::Sequencer::FSectionEasingAreaHotspot::Contains(UMovieSceneSection * InSection) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093073)

<a id="sym-1093133"></a>

## Sequencer::FGetActorInfo::FGetActorInfo

Source/Editor/Sequencer/Private/SequencerInfoColumn.cpp, строка 29 · function

```
Sequencer::FGetActorInfo::FGetActorInfo(const FSequencerInfoColumn & InColumn)
```

AST · строки 29–31

```
30 Инициализирует — : WeakColumn(StaticCastSharedRef<const FSequencerInfoColumn>(InColumn.AsShared()))
31 Пустое тело функции.
```

<a id="sym-1093134"></a>

## Sequencer::FGetActorInfo::operator ()

Source/Editor/Sequencer/Private/SequencerInfoColumn.cpp, строка 33 · function

```
FString Sequencer::FGetActorInfo::operator ()(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 33–46

```
35 Если (!WeakColumn.IsValid())
37   Возвращает FString()
40 Объявляет — const FSequencerInfoColumn& Column = *WeakColumn.Pin();
41 Если (const TWeakObjectPtr<AActor> Actor = Column.GetActorFromItem(Item); Actor.IsValid())
43   Возвращает Column.GetTextForActor(Actor.Get())
45 Возвращает FString()
```

<a id="sym-1093135"></a>

## Sequencer::FSequencerInfoColumn::FSequencerInfoColumn

Source/Editor/Sequencer/Private/SequencerInfoColumn.cpp, строка 53 · function

```
Sequencer::FSequencerInfoColumn::FSequencerInfoColumn(ISceneOutliner & InSceneOutliner,FSequencer & InSequencer,const FLevelEditorSequencerBindingData & InBindingData)
```

AST · строки 53–58

```
54 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(InSceneOutliner.AsShared())) , WeakSequencer(StaticCastSharedRef<FSequencer>(InSequencer.AsShared())) , WeakBindingData(ConstCastSharedRef<FLevelEditorSequencerBindingData>(InBindingData.AsShared()))
57 Пустое тело функции.
```

<a id="sym-1093136"></a>

## Sequencer::FSequencerInfoColumn::FSequencerInfoColumn

Source/Editor/Sequencer/Private/SequencerInfoColumn.cpp, строка 60 · function

```
Sequencer::FSequencerInfoColumn::FSequencerInfoColumn(ISceneOutliner & InSceneOutliner)
```

AST · строки 60–63

```
61 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(InSceneOutliner.AsShared()))
62 Пустое тело функции.
```

<a id="sym-1093137"></a>

## Sequencer::FSequencerInfoColumn::~FSequencerInfoColumn

Source/Editor/Sequencer/Private/SequencerInfoColumn.cpp, строка 65 · function

```
Sequencer::FSequencerInfoColumn::~FSequencerInfoColumn()
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-1093138"></a>

## Sequencer::FSequencerInfoColumn::GetID

Source/Editor/Sequencer/Private/SequencerInfoColumn.cpp, строка 69 · function

```
FName Sequencer::FSequencerInfoColumn::GetID()
```

AST · строки 69–73

```
71 Объявляет — static FName IDName("Sequence");
72 Возвращает IDName
```

<a id="sym-1093139"></a>

## Sequencer::FSequencerInfoColumn::GetColumnID

Source/Editor/Sequencer/Private/SequencerInfoColumn.cpp, строка 75 · function

```
FName Sequencer::FSequencerInfoColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает GetID()
```

<a id="sym-1093140"></a>

## Sequencer::FSequencerInfoColumn::ConstructHeaderRowColumn

Source/Editor/Sequencer/Private/SequencerInfoColumn.cpp, строка 80 · function

```
SHeaderRow::FColumn::FArguments Sequencer::FSequencerInfoColumn::ConstructHeaderRowColumn()
```

AST · строки 80–86

```
82 Возвращает SHeaderRow::Column(GetColumnID()) .DefaultLabel(LOCTEXT("SequencerColumn", "Sequence")) .DefaultTooltip(LOCTEXT("SequencerColumnTooltip", "The sequence that this actor is referenced from")) .FillWidth( 5.0f )
```

<a id="sym-1093141"></a>

## Sequencer::FSequencerInfoColumn::ConstructRowWidget

Source/Editor/Sequencer/Private/SequencerInfoColumn.cpp, строка 88 · function

```
const TSharedRef<SWidget> Sequencer::FSequencerInfoColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 88–108

```
90 Объявляет — auto SceneOutliner = WeakSceneOutliner.Pin();
91 Вызывает check(SceneOutliner.IsValid())
93 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
95 Объявляет — TSharedRef<STextBlock> MainText = SNew( STextBlock ) .Text( this, &FSequencerInfoColumn::GetTextForItem, TWeakPtr<ISceneOutlinerTreeItem>(TreeItem) ) .HighlightText( SceneOutliner->GetFilterHighlightText() ) .ColorAndOpacity( FSlateColor::UseSubduedForeground() );
100 Операция — HorizontalBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ MainText ]
107 Возвращает HorizontalBox
```

<a id="sym-1093142"></a>

## Sequencer::FSequencerInfoColumn::PopulateSearchStrings

Source/Editor/Sequencer/Private/SequencerInfoColumn.cpp, строка 110 · function

```
void Sequencer::FSequencerInfoColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

AST · строки 110–113

```
112 Вызывает OutSearchStrings.Add(Item.GetDisplayString())
```

<a id="sym-1093143"></a>

## Sequencer::FSequencerInfoColumn::SortItems

Source/Editor/Sequencer/Private/SequencerInfoColumn.cpp, строка 115 · function

```
void Sequencer::FSequencerInfoColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 115–123

```
117 Если (WeakBindingData.IsValid())
119   Вызывает FSceneOutlinerSortHelper<FString>() .Primary(FGetActorInfo(*this), SortMode) .Sort(OutItems)
```

<a id="sym-1093144"></a>

## Sequencer::FSequencerInfoColumn::GetActorFromItem

Source/Editor/Sequencer/Private/SequencerInfoColumn.cpp, строка 125 · function

```
TWeakObjectPtr<AActor> Sequencer::FSequencerInfoColumn::GetActorFromItem(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 125–128

```
127 Возвращает SceneOutliner::FSceneOutlinerHelpers::GetActorFromOutlinerTreeItem(Item, WeakSceneOutliner.Pin())
```

<a id="sym-1093145"></a>

## Sequencer::FSequencerInfoColumn::GetTextForActor

Source/Editor/Sequencer/Private/SequencerInfoColumn.cpp, строка 130 · function

```
FString Sequencer::FSequencerInfoColumn::GetTextForActor(AActor * InActor) const
```

AST · строки 130–138

```
132 Если (WeakBindingData.IsValid() && WeakSequencer.IsValid())
134   Возвращает WeakBindingData.Pin()->GetLevelSequencesForActor(WeakSequencer.Pin(), InActor)
137 Возвращает FString()
```

<a id="sym-1093146"></a>

## Sequencer::FSequencerInfoColumn::GetTextForItem

Source/Editor/Sequencer/Private/SequencerInfoColumn.cpp, строка 140 · function

```
FText Sequencer::FSequencerInfoColumn::GetTextForItem(TWeakPtr<ISceneOutlinerTreeItem> TreeItem) const
```

AST · строки 140–144

```
142 Объявляет — auto Item = TreeItem.Pin();
143 Возвращает Item.IsValid() && WeakBindingData.IsValid() ? FText::FromString(FGetActorInfo(*this)(*Item)) : FText::GetEmpty()
```

<a id="sym-1093147"></a>

## Sequencer::FSequencerInfoColumn::FSequencerInfoColumn

Source/Editor/Sequencer/Private/SequencerInfoColumn.h, строка 34 · prototype

```
Sequencer::FSequencerInfoColumn::FSequencerInfoColumn(ISceneOutliner & InSceneOutliner,FSequencer & InSequencer,const FLevelEditorSequencerBindingData & InBindingData)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093135)

<a id="sym-1093148"></a>

## Sequencer::FSequencerInfoColumn::FSequencerInfoColumn

Source/Editor/Sequencer/Private/SequencerInfoColumn.h, строка 35 · prototype

```
Sequencer::FSequencerInfoColumn::FSequencerInfoColumn(ISceneOutliner & InSceneOutliner)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093136)

<a id="sym-1093149"></a>

## Sequencer::FSequencerInfoColumn::~FSequencerInfoColumn

Source/Editor/Sequencer/Private/SequencerInfoColumn.h, строка 37 · prototype

```
Sequencer::FSequencerInfoColumn::~FSequencerInfoColumn()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093137)

<a id="sym-1093150"></a>

## Sequencer::FSequencerInfoColumn::GetID

Source/Editor/Sequencer/Private/SequencerInfoColumn.h, строка 39 · prototype

```
FName Sequencer::FSequencerInfoColumn::GetID()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093138)

<a id="sym-1093151"></a>

## Sequencer::FSequencerInfoColumn::GetColumnID

Source/Editor/Sequencer/Private/SequencerInfoColumn.h, строка 44 · prototype

```
FName Sequencer::FSequencerInfoColumn::GetColumnID()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093139)

<a id="sym-1093152"></a>

## Sequencer::FSequencerInfoColumn::ConstructHeaderRowColumn

Source/Editor/Sequencer/Private/SequencerInfoColumn.h, строка 46 · prototype

```
SHeaderRow::FColumn::FArguments Sequencer::FSequencerInfoColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093140)

<a id="sym-1093153"></a>

## Sequencer::FSequencerInfoColumn::ConstructRowWidget

Source/Editor/Sequencer/Private/SequencerInfoColumn.h, строка 48 · prototype

```
const TSharedRef<SWidget> Sequencer::FSequencerInfoColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093141)

<a id="sym-1093154"></a>

## Sequencer::FSequencerInfoColumn::PopulateSearchStrings

Source/Editor/Sequencer/Private/SequencerInfoColumn.h, строка 50 · prototype

```
void Sequencer::FSequencerInfoColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093142)

<a id="sym-1093155"></a>

## Sequencer::FSequencerInfoColumn::SupportsSorting

Source/Editor/Sequencer/Private/SequencerInfoColumn.h, строка 52 · function

```
bool Sequencer::FSequencerInfoColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-1093156"></a>

## Sequencer::FSequencerInfoColumn::SortItems

Source/Editor/Sequencer/Private/SequencerInfoColumn.h, строка 54 · prototype

```
void Sequencer::FSequencerInfoColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093143)

<a id="sym-1093157"></a>

## Sequencer::FSequencerInfoColumn::GetTextForActor

Source/Editor/Sequencer/Private/SequencerInfoColumn.h, строка 59 · prototype

```
FString Sequencer::FSequencerInfoColumn::GetTextForActor(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093145)

<a id="sym-1093158"></a>

## Sequencer::FSequencerInfoColumn::GetActorFromItem

Source/Editor/Sequencer/Private/SequencerInfoColumn.h, строка 60 · prototype

```
TWeakObjectPtr<AActor> Sequencer::FSequencerInfoColumn::GetActorFromItem(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093144)

<a id="sym-1093159"></a>

## Sequencer::FSequencerInfoColumn::GetTextForItem

Source/Editor/Sequencer/Private/SequencerInfoColumn.h, строка 64 · prototype

```
FText Sequencer::FSequencerInfoColumn::GetTextForItem(const TWeakPtr<ISceneOutlinerTreeItem> TreeItem) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093146)

<a id="sym-1093160"></a>

## FSequencerKeyCollectionSignature::FromNodes

Source/Editor/Sequencer/Private/SequencerKeyCollection.cpp, строка 23 · function

```
FSequencerKeyCollectionSignature FSequencerKeyCollectionSignature::FromNodes(const TArray<TSharedRef<FViewModel>> & InNodes,FFrameNumber InDuplicateThresholdTime)
```

AST · строки 23–56

```
25 Объявляет — using namespace UE::Sequencer;
27 Объявляет — FSequencerKeyCollectionSignature Result;
28 Записывает в Result.DuplicateThresholdTime значение InDuplicateThresholdTime
30 Перебор — for (const TSharedRef<FViewModel>& Node : InNodes)
32   Перебор — for (TViewModelPtr<const FChannelGroupModel> ChannelGroupModel : Node->GetChildrenOfType<FChannelGroupModel>())
34     Объявляет — const IOutlinerExtension* OutlinerExtension = ChannelGroupModel->CastThis<IOutlinerExtension>();
35     Если (!OutlinerExtension || OutlinerExtension->IsFilteredOut() == false)
37       Перебор — for (const TSharedRef<IKeyArea>& KeyArea : ChannelGroupModel->GetAllKeyAreas())
39         Объявляет — const UMovieSceneSection* Section = KeyArea->GetOwningSection();
40         Вызывает Result.KeyAreaToSignature.Add(KeyArea, Section ? Section->GetSignature() : FGuid())
45   Перебор — for (TSharedPtr<FSectionModel> SectionModel : Node->GetChildrenOfType<FSectionModel>())
47     Если (UMovieSceneSection* Section = SectionModel->GetSection())
49       Объявляет — TRange<FFrameNumber> SectionRange = SectionModel->GetRange();
50       Вызывает Result.SignatureToSectionBounds.Add(Section->GetSignature(), SectionRange)
55 Возвращает Result
```

<a id="sym-1093161"></a>

## FSequencerKeyCollectionSignature::FromNodesRecursive

Source/Editor/Sequencer/Private/SequencerKeyCollection.cpp, строка 58 · function

```
FSequencerKeyCollectionSignature FSequencerKeyCollectionSignature::FromNodesRecursive(const TArray<TSharedRef<FViewModel>> & InNodes,FFrameNumber InDuplicateThresholdTime)
```

AST · строки 58–99

```
60 Объявляет — using namespace UE::Sequencer;
62 Объявляет — FSequencerKeyCollectionSignature Result;
63 Записывает в Result.DuplicateThresholdTime значение InDuplicateThresholdTime
65 Объявляет — TArray<TSharedPtr<FChannelGroupModel>> AllKeyAreaNodes;
66 Вызывает AllKeyAreaNodes.Reserve(36)
67 Перебор — for (const TSharedRef<FViewModel>& Node : InNodes)
69   Объявляет — const bool bIncludeThis = true;
70   Перебор — for (const TViewModelPtr<FChannelGroupModel>& KeyAreaNode : Node->GetDescendantsOfType<FChannelGroupModel>(bIncludeThis))
72     Объявляет — IOutlinerExtension* OutlinerExtension = KeyAreaNode->CastThis<IOutlinerExtension>();
73     Если (!OutlinerExtension || OutlinerExtension->IsFilteredOut() == false)
75       Вызывает AllKeyAreaNodes.Add(KeyAreaNode)
79   Перебор — for (TSharedPtr<FSectionModel> SectionModel : Node->GetDescendantsOfType<FSectionModel>())
81     Если (UMovieSceneSection* Section = SectionModel->GetSection())
83       Объявляет — TRange<FFrameNumber> SectionRange = SectionModel->GetRange();
84       Вызывает Result.SignatureToSectionBounds.Add(Section->GetSignature(), SectionRange)
89 Перебор — for (const TSharedPtr<FChannelGroupModel>& Node : AllKeyAreaNodes)
91   Перебор — for (const TSharedRef<IKeyArea>& KeyArea : Node->GetAllKeyAreas())
93     Объявляет — const UMovieSceneSection* Section = KeyArea->GetOwningSection();
94     Вызывает Result.KeyAreaToSignature.Add(KeyArea, Section ? Section->GetSignature() : FGuid())
98 Возвращает Result
```

<a id="sym-1093162"></a>

## FSequencerKeyCollectionSignature::FromNodeRecursive

Source/Editor/Sequencer/Private/SequencerKeyCollection.cpp, строка 101 · function

```
FSequencerKeyCollectionSignature FSequencerKeyCollectionSignature::FromNodeRecursive(TSharedRef<FViewModel> InNode,UMovieSceneSection * InSection,FFrameNumber InDuplicateThresholdTime)
```

AST · строки 101–138

```
103 Объявляет — using namespace UE::Sequencer;
105 Объявляет — FSequencerKeyCollectionSignature Result;
106 Записывает в Result.DuplicateThresholdTime значение InDuplicateThresholdTime
108 Объявляет — TArray<TSharedPtr<FChannelGroupModel>> AllKeyAreaNodes;
109 Вызывает AllKeyAreaNodes.Reserve(36)
110 Перебор — for (TSharedPtr<FChannelGroupModel> KeyAreaNode : InNode->GetDescendantsOfType<FChannelGroupModel>(true))
112   Объявляет — IOutlinerExtension* OutlinerExtension = KeyAreaNode->CastThis<IOutlinerExtension>();
113   Если (!OutlinerExtension || OutlinerExtension->IsFilteredOut() == false)
115     Вызывает AllKeyAreaNodes.Add(KeyAreaNode)
119 Перебор — for (TSharedPtr<FSectionModel> SectionModel : InNode->GetChildrenOfType<FSectionModel>())
121   Если (UMovieSceneSection* Section = SectionModel->GetSection())
123     Объявляет — TRange<FFrameNumber> SectionRange = SectionModel->GetRange();
124     Вызывает Result.SignatureToSectionBounds.Add(Section->GetSignature(), SectionRange)
128 Перебор — for (const TSharedPtr<FChannelGroupModel>& Node : AllKeyAreaNodes)
130   Объявляет — TSharedPtr<IKeyArea> KeyArea = Node->GetKeyArea(InSection);
131   Если (KeyArea.IsValid())
133     Вызывает Result.KeyAreaToSignature.Add(KeyArea.ToSharedRef(), InSection ? InSection->GetSignature() : FGuid())
137 Возвращает Result
```

<a id="sym-1093163"></a>

## FSequencerKeyCollectionSignature::HasUncachableContent

Source/Editor/Sequencer/Private/SequencerKeyCollection.cpp, строка 140 · function

```
bool FSequencerKeyCollectionSignature::HasUncachableContent() const
```

AST · строки 140–157

```
142 Перебор — for (auto& Pair : KeyAreaToSignature)
144   Если (!Pair.Value.IsValid())
146     Возвращает true
149 Перебор — for (auto& Pair : SignatureToSectionBounds)
151   Если (!Pair.Key.IsValid())
153     Возвращает true
156 Возвращает false
```

<a id="sym-1093164"></a>

## operator !=

Source/Editor/Sequencer/Private/SequencerKeyCollection.cpp, строка 159 · function

```
bool operator !=(const FSequencerKeyCollectionSignature & A,const FSequencerKeyCollectionSignature & B)
```

AST · строки 159–190

```
161 Если (A.HasUncachableContent() || B.HasUncachableContent())
163   Возвращает true
166 Если (A.KeyAreaToSignature.Num() != B.KeyAreaToSignature.Num() || A.DuplicateThresholdTime != B.DuplicateThresholdTime || A.SignatureToSectionBounds.Num() != B.SignatureToSectionBounds.Num())
168   Возвращает true
171 Перебор — for (auto& Pair : A.KeyAreaToSignature)
173   Объявляет — const FGuid* BSig = B.KeyAreaToSignature.Find(Pair.Key);
174   Если (!BSig || *BSig != Pair.Value)
176     Возвращает true
180 Перебор — for (auto& Pair : A.SignatureToSectionBounds)
182   Объявляет — const TRange<FFrameNumber>* SectionBounds = B.SignatureToSectionBounds.Find(Pair.Key);
183   Если (!SectionBounds || *SectionBounds != Pair.Value)
185     Возвращает true
189 Возвращает false
```

<a id="sym-1093165"></a>

## operator ==

Source/Editor/Sequencer/Private/SequencerKeyCollection.cpp, строка 192 · function

```
bool operator ==(const FSequencerKeyCollectionSignature & A,const FSequencerKeyCollectionSignature & B)
```

AST · строки 192–223

```
194 Если (A.HasUncachableContent() || B.HasUncachableContent())
196   Возвращает false
199 Если (A.KeyAreaToSignature.Num() != B.KeyAreaToSignature.Num() || A.DuplicateThresholdTime != B.DuplicateThresholdTime || A.SignatureToSectionBounds.Num() != B.SignatureToSectionBounds.Num())
201   Возвращает false
204 Перебор — for (auto& Pair : A.KeyAreaToSignature)
206   Объявляет — const FGuid* BSig = B.KeyAreaToSignature.Find(Pair.Key);
207   Если (!BSig || *BSig != Pair.Value)
209     Возвращает false
213 Перебор — for (auto& Pair : A.SignatureToSectionBounds)
215   Объявляет — const TRange<FFrameNumber>* SectionBounds = B.SignatureToSectionBounds.Find(Pair.Key);
216   Если (!SectionBounds || *SectionBounds != Pair.Value)
218     Возвращает false
222 Возвращает true
```

<a id="sym-1093166"></a>

## FSequencerKeyCollection::Update

Source/Editor/Sequencer/Private/SequencerKeyCollection.cpp, строка 225 · function

```
bool FSequencerKeyCollection::Update(const FSequencerKeyCollectionSignature & InSignature)
```

AST · строки 225–307

```
227 Если (InSignature == Signature)
229   Возвращает false
232 Объявляет — TArray<FFrameNumber> AllTimes;
233 Объявляет — TArray<FFrameNumber> AllSectionTimes;
236 Перебор — for (auto& Pair : InSignature.GetKeyAreas())
238   Если (UMovieSceneSection* Section = Pair.Key->GetOwningSection())
240     Вызывает Pair.Key->GetKeyTimes(AllTimes, Section->GetRange())
244 Перебор — for (auto& Pair : InSignature.GetSectionBounds())
246   Если (Pair.Value.HasLowerBound())
248     Вызывает AllSectionTimes.Add(Pair.Value.GetLowerBoundValue())
250   Если (Pair.Value.HasUpperBound())
252     Вызывает AllSectionTimes.Add(Pair.Value.GetUpperBoundValue())
256 Вызывает AllTimes.Sort()
257 Вызывает AllSectionTimes.Sort()
259 Вызывает GroupedTimes.Reset(AllTimes.Num())
260 Объявляет — int32 Index = 0;
261 Цикл с условием — while ( Index < AllTimes.Num() )
263   Объявляет — FFrameNumber PredicateTime = AllTimes[Index];
264   Вызывает GroupedTimes.Add(PredicateTime)
265   Цикл с условием — while (Index < AllTimes.Num() && FMath::Abs(AllTimes[Index] - PredicateTime) <= InSignature.GetDuplicateThreshold())
267     Операция — ++Index
270 Вызывает GroupedTimes.Shrink()
272 Вызывает GroupedSectionTimes.Reset(AllSectionTimes.Num())
273 Записывает в Index значение 0
274 Цикл с условием — while (Index < AllSectionTimes.Num())
276   Объявляет — FFrameNumber PredicateTime = AllSectionTimes[Index];
277   Вызывает GroupedSectionTimes.Add(PredicateTime)
278   Цикл с условием — while (Index < AllSectionTimes.Num() && FMath::Abs(AllSectionTimes[Index] - PredicateTime) <= InSignature.GetDuplicateThreshold())
280     Операция — ++Index
283 Вызывает GroupedSectionTimes.Shrink()
285 Записывает в AllTimes значение GroupedTimes
286 Если (GroupedSectionTimes.Num() > 0)
288   Вызывает AllTimes.Insert(GroupedSectionTimes, 0)
289   Вызывает AllTimes.Sort()
291 Вызывает AllGroupedTimes.Reset(AllTimes.Num())
292 Записывает в Index значение 0
293 Цикл с условием — while (Index < AllTimes.Num())
295   Объявляет — FFrameNumber PredicateTime = AllTimes[Index];
296   Вызывает AllGroupedTimes.Add(PredicateTime)
297   Цикл с условием — while (Index < AllTimes.Num() && FMath::Abs(AllTimes[Index] - PredicateTime) <= InSignature.GetDuplicateThreshold())
299     Операция — ++Index
302 Вызывает AllGroupedTimes.Shrink()
304 Записывает в Signature значение InSignature
306 Возвращает true
```

<a id="sym-1093167"></a>

## GetKeysInRangeInternal

Source/Editor/Sequencer/Private/SequencerKeyCollection.cpp, строка 309 · function

```
TArrayView<const FFrameNumber> GetKeysInRangeInternal(const TArray<FFrameNumber> & Times,const TRange<FFrameNumber> & Range)
```

AST · строки 309–323

```
312 Объявляет — int32 FirstVisibleIndex = Range.GetLowerBound().IsClosed() ? Algo::LowerBound(Times, Range.GetLowerBoundValue()) : 0;
314 Объявляет — int32 LastVisibleIndex = Range.GetUpperBound().IsClosed() ? Algo::UpperBound(Times, Range.GetUpperBoundValue()) : Times.Num();
316 Объявляет — int32 Num = LastVisibleIndex - FirstVisibleIndex;
317 Если (Times.IsValidIndex(FirstVisibleIndex) && LastVisibleIndex <= Times.Num() && Num > 0)
319   Возвращает MakeArrayView(&Times[FirstVisibleIndex], Num)
322 Возвращает TArrayView<const FFrameNumber>()
```

<a id="sym-1093168"></a>

## GetNextKeyInternal

Source/Editor/Sequencer/Private/SequencerKeyCollection.cpp, строка 325 · function

```
TOptional<FFrameNumber> GetNextKeyInternal(const TArray<FFrameNumber> & Times,FFrameNumber FrameNumber,EFindKeyDirection Direction,const TRange<FFrameNumber> & Range,const bool bAllowLoop)
```

AST · строки 325–357

```
327 Объявляет — TArrayView<const FFrameNumber> KeysInRange = GetKeysInRangeInternal(Times, Range);
329 Объявляет — int32 Index = INDEX_NONE;
330 Если (Direction == EFindKeyDirection::Forwards)
332   Записывает в Index значение Algo::UpperBound(KeysInRange, FrameNumber)
334 Иначе
336   Записывает в Index значение Algo::LowerBound(KeysInRange, FrameNumber) - 1
339 Если (KeysInRange.IsValidIndex(Index))
341   Возвращает KeysInRange[Index]
343 Иначе
343   Если (KeysInRange.Num() > 0 && bAllowLoop)
345     Если (Direction == EFindKeyDirection::Forwards)
347       Возвращает KeysInRange[0]
349     Иначе
351       Возвращает KeysInRange.Last()
355 Возвращает TOptional<FFrameNumber>()
```

<a id="sym-1093169"></a>

## FindFirstKeyInRangeInternal

Source/Editor/Sequencer/Private/SequencerKeyCollection.cpp, строка 359 · function

```
TOptional<FFrameNumber> FindFirstKeyInRangeInternal(const TArray<FFrameNumber> & Times,const TRange<FFrameNumber> & Range,EFindKeyDirection Direction)
```

AST · строки 359–367

```
361 Объявляет — TArrayView<const FFrameNumber> KeysInRange = GetKeysInRangeInternal(Times, Range);
362 Если (KeysInRange.Num())
364   Возвращает Direction == EFindKeyDirection::Forwards ? KeysInRange[0] : KeysInRange[KeysInRange.Num() - 1]
366 Возвращает TOptional<FFrameNumber>()
```

<a id="sym-1093170"></a>

## FSequencerKeyCollection::FindFirstKeyInRange

Source/Editor/Sequencer/Private/SequencerKeyCollection.cpp, строка 369 · function

```
TOptional<FFrameNumber> FSequencerKeyCollection::FindFirstKeyInRange(const TRange<FFrameNumber> & Range,EFindKeyDirection Direction,EFindKeyType FindKeyType) const
```

AST · строки 369–384

```
371 Если (FindKeyType == EFindKeyType::FKT_Keys)
373   Возвращает FindFirstKeyInRangeInternal(GroupedTimes, Range, Direction)
375 Иначе
375   Если (FindKeyType == EFindKeyType::FKT_Sections)
377     Возвращает FindFirstKeyInRangeInternal(GroupedSectionTimes, Range, Direction)
379   Иначе
379     Если (FindKeyType == EFindKeyType::FKT_All)
381       Возвращает FindFirstKeyInRangeInternal(AllGroupedTimes, Range, Direction)
383 Возвращает TOptional<FFrameNumber>()
```

<a id="sym-1093171"></a>

## FSequencerKeyCollection::GetKeysInRange

Source/Editor/Sequencer/Private/SequencerKeyCollection.cpp, строка 386 · function

```
TArrayView<const FFrameNumber> FSequencerKeyCollection::GetKeysInRange(const TRange<FFrameNumber> & Range,EFindKeyType FindKeyType) const
```

AST · строки 386–401

```
388 Если (FindKeyType == EFindKeyType::FKT_Keys)
390   Возвращает GetKeysInRangeInternal(GroupedTimes, Range)
392 Иначе
392   Если (FindKeyType == EFindKeyType::FKT_Sections)
394     Возвращает GetKeysInRangeInternal(GroupedSectionTimes, Range)
396   Иначе
396     Если (FindKeyType == EFindKeyType::FKT_All)
398       Возвращает GetKeysInRangeInternal(AllGroupedTimes, Range)
400 Возвращает TArrayView<const FFrameNumber>()
```

<a id="sym-1093172"></a>

## FSequencerKeyCollection::GetNextKey

Source/Editor/Sequencer/Private/SequencerKeyCollection.cpp, строка 403 · function

```
TOptional<FFrameNumber> FSequencerKeyCollection::GetNextKey(FFrameNumber FrameNumber,EFindKeyDirection Direction,const TRange<FFrameNumber> & Range,EFindKeyType FindKeyType,const bool bAllowLoop) const
```

AST · строки 403–418

```
405 Если (FindKeyType == EFindKeyType::FKT_Keys)
407   Возвращает GetNextKeyInternal(GroupedTimes, FrameNumber, Direction, Range, bAllowLoop)
409 Иначе
409   Если (FindKeyType == EFindKeyType::FKT_Sections)
411     Возвращает GetNextKeyInternal(GroupedSectionTimes, FrameNumber, Direction, Range, bAllowLoop)
413   Иначе
413     Если (FindKeyType == EFindKeyType::FKT_All)
415       Возвращает GetNextKeyInternal(AllGroupedTimes, FrameNumber, Direction, Range, bAllowLoop)
417 Возвращает TOptional<FFrameNumber>()
```

<a id="sym-1093173"></a>

## UE::Sequencer::FKeyOperation::IterateOperations

Source/Editor/Sequencer/Private/SequencerKeyParams.cpp, строка 27 · function

```
void UE::Sequencer::FKeyOperation::IterateOperations(TFunctionRef<CallbackType> Callback) const
```

AST · строки 27–36

```
29 Перебор — for (const TTuple<UMovieSceneTrack*, FSectionCandidates>& Pair : CandidatesByTrack)
31   Объявляет — UMovieSceneTrack* Track = Pair.Key;
32   Объявляет — TArrayView<const FKeySectionOperation> Operations = Pair.Value.Operations;
34   Вызывает Callback(Track, Operations)
```

<a id="sym-1093174"></a>

## UE::Sequencer::FKeyOperation::InitializeOperation

Source/Editor/Sequencer/Private/SequencerKeyParams.cpp, строка 38 · function

```
void UE::Sequencer::FKeyOperation::InitializeOperation(FFrameNumber InKeyTime)
```

AST · строки 38–67

```
40 Цикл — for (auto It = CandidatesByTrack.CreateIterator(); It; ++It)
42   Объявляет — UMovieSceneTrack* Track = It.Key();
43   Объявляет — FSectionCandidates& Candidates = It.Value();
45   Вызывает Candidates.FilterOperations(Track, InKeyTime)
46   Если (Candidates.Operations.Num() == 0)
48     Вызывает It.RemoveCurrent()
49     Переходит к следующей итерации — continue;
52   Перебор — for (const FKeySectionOperation& Operation : Candidates.Operations)
54     Объявляет — UMovieSceneSection* SectionObject = Operation.Section->GetSectionObject();
55     Вызывает SectionObject->Modify()
56     Перебор — for (TSharedPtr<IKeyArea> KeyArea : Operation.KeyAreas)
58       Объявляет — UObject* OwningObject = KeyArea->GetOwningObject();
59       Если (OwningObject != SectionObject)
61         Вызывает OwningObject->Modify()
64     Вызывает SectionObject->ExpandToFrame(InKeyTime)
```

<a id="sym-1093175"></a>

## UE::Sequencer::FKeyOperation::ApplyDefault

Source/Editor/Sequencer/Private/SequencerKeyParams.cpp, строка 69 · function

```
void UE::Sequencer::FKeyOperation::ApplyDefault(FFrameNumber InKeyTime,ISequencer & InSequencer,TArray<FAddKeyResult> * OutResults) const
```

AST · строки 69–77

```
71 Объявляет — auto Iterator = [InKeyTime, &InSequencer, &OutResults](UMovieSceneTrack* Track, TArrayView<const FKeySectionOperation> Operations) { ApplyOperations(InKeyTime, Operations, Track->FindObjectBindingGuid(), InSequencer, OutResults); };
76 Вызывает IterateOperations(Iterator)
```

<a id="sym-1093176"></a>

## UE::Sequencer::FKeyOperation::ApplyDefault::__anon4415dae80102

Source/Editor/Sequencer/Private/SequencerKeyParams.cpp, строка 72 · function

```
UE::Sequencer::FKeyOperation::ApplyDefault::__anon4415dae80102(UMovieSceneTrack* Track, TArrayView<const FKeySectionOperation> Operations)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [InKeyTime, &InSequencer, &OutResults]
73 Вызывает ApplyOperations(InKeyTime, Operations, Track->FindObjectBindingGuid(), InSequencer, OutResults)
```

<a id="sym-1093177"></a>

## UE::Sequencer::FKeyOperation::ApplyOperations

Source/Editor/Sequencer/Private/SequencerKeyParams.cpp, строка 79 · function

```
void UE::Sequencer::FKeyOperation::ApplyOperations(FFrameNumber InKeyTime,TArrayView<const FKeySectionOperation> InOperations,const FGuid & ObjectBindingID,ISequencer & InSequencer,TArray<FAddKeyResult> * OutResults)
```

AST · строки 79–97

```
82 Перебор — for (const FKeySectionOperation& Operation : InOperations)
84   Перебор — for (TSharedPtr<IKeyArea> KeyArea : Operation.KeyAreas)
86     Объявляет — FKeyHandle KeyHandle = KeyArea->AddOrUpdateKey(InKeyTime, ObjectBindingID, InSequencer);
88     Если (OutResults)
90       Объявляет — FAddKeyResult Result;
91       Записывает в Result.KeyArea значение KeyArea
92       Записывает в Result.KeyHandle значение KeyHandle
93       Вызывает OutResults->Add(Result)
```

<a id="sym-1093178"></a>

## UE::Sequencer::FKeyOperation::Populate

Source/Editor/Sequencer/Private/SequencerKeyParams.cpp, строка 99 · function

```
void UE::Sequencer::FKeyOperation::Populate(UMovieSceneTrack * InTrack,TSharedPtr<ISequencerSection> InSection,TSharedPtr<IKeyArea> InKeyArea)
```

AST · строки 99–122

```
101 Объявляет — UMovieSceneSection* SectionObject = InSection->GetSectionObject();
102 Если (SectionObject->IsReadOnly())
104   Завершает вызов без значения
107 Если (!MovieSceneHelpers::IsSectionKeyable(SectionObject))
109   Завершает вызов без значения
112 Объявляет — FSectionCandidates& Candidates = CandidatesByTrack.FindOrAdd(InTrack);
113 Объявляет — FKeySectionOperation* ExistingOperation = Algo::FindBy(Candidates.Operations, InSection, &FKeySectionOperation::Section);
114 Если (ExistingOperation)
116   Вызывает ExistingOperation->KeyAreas.Add(InKeyArea)
118 Иначе
120   Вызывает Candidates.Operations.Add(FKeySectionOperation{ InSection, { InKeyArea } })
```

<a id="sym-1093179"></a>

## UE::Sequencer::FKeyOperation::FSectionCandidates::FilterOperations

Source/Editor/Sequencer/Private/SequencerKeyParams.cpp, строка 124 · function

```
void UE::Sequencer::FKeyOperation::FSectionCandidates::FilterOperations(UMovieSceneTrack * Track,FFrameNumber KeyTime)
```

Границы Ctags · строки 124–213

```
126 Вызывает checkf(Operations.Num() != 0, TEXT("FSectionCandidates should never have been constructed with empty sections"))
128 Объявляет — UMovieSceneSection* SectionToKey = Track->GetSectionToKey();
129 Если (SectionToKey)
132   Объявляет — const int32 SectionToKeyIndex = Algo::IndexOfBy(Operations, SectionToKey, [](const FKeySectionOperation& In) { return In.Section->GetSectionObject(); });
133   Если (SectionToKeyIndex != INDEX_NONE)
135     Объявляет — FKeySectionOperation Op = MoveTemp(Operations[SectionToKeyIndex]);
136     Вызывает Operations.Empty()
137     Вызывает Operations.Add(MoveTemp(Op))
138     Завершает вызов без значения
142 Если (Operations.Num() > 1)
144   Объявляет — TArray<FKeySectionOperation, TInlineAllocator<1>> OldOperations;
145   Вызывает Swap(OldOperations, Operations)
147   Объявляет — TArray<UMovieSceneSection*, TInlineAllocator<1>> Sections;
148   Перебор — for (const FKeySectionOperation& Operation : OldOperations)
150     Объявляет — UMovieSceneSection* Section = Operation.Section->GetSectionObject();
151     Вызывает Sections.Add(Section)
155   Вызывает Algo::SortBy(Sections, &UMovieSceneSection::GetRowIndex)
157   Объявляет — bool bFoundOverlap = false;
160   Цикл — for (int32 Index = 0; Index < Sections.Num(); )
162     Объявляет — const int32 StartIndex = Index;
163     Объявляет — const int32 RowIndex = Sections[Index]->GetRowIndex();
165     Объявляет — UMovieSceneSection* ThisSectionToKey = nullptr;
168     Цикл — for (; Index < Sections.Num() && Sections[Index]->GetRowIndex() == RowIndex; ++Index)
170       Если (Sections[Index]->GetRange().Contains(KeyTime))
172         Если (!ThisSectionToKey || ThisSectionToKey->GetOverlapPriority() > Sections[Index]->GetOverlapPriority())
174           Записывает в ThisSectionToKey значение Sections[Index]
179     Если (ThisSectionToKey)
181       Записывает в bFoundOverlap значение true
183       Объявляет — const int32 ThisSectionToKeyIndex = Algo::IndexOfBy(OldOperations, ThisSectionToKey, [](const FKeySectionOperation& In) { return In.Section->GetSectionObject(); });
184       Вызывает Operations.Add(MoveTemp(OldOperations[ThisSectionToKeyIndex]))
185       Вызывает OldOperations.RemoveAt(ThisSectionToKeyIndex, EAllowShrinking::No)
190   Если (!bFoundOverlap)
192     Цикл — for (int32 Index = 0; Index < Sections.Num(); )
194       Объявляет — const int32 StartIndex = Index;
195       Объявляет — const int32 RowIndex = Sections[Index]->GetRowIndex();
198       Цикл — for (; Index < Sections.Num() && Sections[Index]->GetRowIndex() == RowIndex; ++Index)
201       Объявляет — TArrayView<UMovieSceneSection* const> Row = MakeArrayView(Sections.GetData() + StartIndex, Index - StartIndex);
203       Объявляет — UMovieSceneSection* ThisSectionToKey = MovieSceneHelpers::FindNearestSectionAtTime(Row, KeyTime);
204       Если (ThisSectionToKey)
206         Объявляет — const int32 ThisSectionToKeyIndex = Algo::IndexOfBy(OldOperations, ThisSectionToKey, [](const FKeySectionOperation& In) { return In.Section->GetSectionObject(); });
207         Вызывает Operations.Add(MoveTemp(OldOperations[ThisSectionToKeyIndex]))
208         Вызывает OldOperations.RemoveAt(ThisSectionToKeyIndex, EAllowShrinking::No)
```

<a id="sym-1093180"></a>

## UE::Sequencer::FKeyOperation::FSectionCandidates::FilterOperations::__anon4415dae80202

Source/Editor/Sequencer/Private/SequencerKeyParams.cpp, строка 132 · function

```
UE::Sequencer::FKeyOperation::FSectionCandidates::FilterOperations::__anon4415dae80202(const FKeySectionOperation& In)
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — []
132 Возвращает In.Section->GetSectionObject()
```

<a id="sym-1093181"></a>

## UE::Sequencer::FKeyOperation::FSectionCandidates::FilterOperations::__anon4415dae80302

Source/Editor/Sequencer/Private/SequencerKeyParams.cpp, строка 183 · function

```
UE::Sequencer::FKeyOperation::FSectionCandidates::FilterOperations::__anon4415dae80302(const FKeySectionOperation& In)
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — []
183 Возвращает In.Section->GetSectionObject()
```

<a id="sym-1093182"></a>

## UE::Sequencer::FKeyOperation::FSectionCandidates::FilterOperations::__anon4415dae80402

Source/Editor/Sequencer/Private/SequencerKeyParams.cpp, строка 206 · function

```
UE::Sequencer::FKeyOperation::FSectionCandidates::FilterOperations::__anon4415dae80402(const FKeySectionOperation& In)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — []
206 Возвращает In.Section->GetSectionObject()
```

<a id="sym-1093183"></a>

## UMovieSceneKeyStructType::UMovieSceneKeyStructType

Source/Editor/Sequencer/Private/SequencerKeyStructGenerator.cpp, строка 12 · function

```
UMovieSceneKeyStructType::UMovieSceneKeyStructType(const FObjectInitializer & ObjInit)
```

AST · строки 12–22

```
13 Инициализирует — : Super(ObjInit)
15 Записывает в SourceValuesProperty значение nullptr
16 Записывает в SourceTimesProperty значение nullptr
17 Записывает в DestValueProperty значение nullptr
18 Записывает в DestTimeProperty значение nullptr
20 Вызывает SetSuperStruct(FGeneratedMovieSceneKeyStruct::StaticStruct())
21 Вызывает ensureMsgf(FGeneratedMovieSceneKeyStruct::StaticStruct()->PropertyLink == nullptr, TEXT("FGeneratedMovieSceneKeyStruct must not have any UPROPERTY members."))
```

<a id="sym-1093184"></a>

## UMovieSceneKeyStructType::InitializeStruct

Source/Editor/Sequencer/Private/SequencerKeyStructGenerator.cpp, строка 24 · function

```
void UMovieSceneKeyStructType::InitializeStruct(void * InDest,int32 ArrayDim) const
```

AST · строки 24–42

```
26 Объявляет — const int32 Stride = GetStructureSize();
28 Вызывает FMemory::Memzero(InDest, ArrayDim*Stride)
31 Цикл — for (int32 Index = 0; Index < ArrayDim; ++Index)
33   Объявляет — uint8* ElementBytes = reinterpret_cast<uint8*>(InDest) + Index*Stride;
34   Операция — new (ElementBytes) FGeneratedMovieSceneKeyStruct()
37   Цикл — for (FProperty* Property = PropertyLink; Property; Property = Property->PropertyLinkNext)
39     Вызывает Property->InitializeValue_InContainer(ElementBytes)
```

<a id="sym-1093185"></a>

## UMovieSceneKeyStructType::DestroyStruct

Source/Editor/Sequencer/Private/SequencerKeyStructGenerator.cpp, строка 44 · function

```
void UMovieSceneKeyStructType::DestroyStruct(void * InDest,int32 ArrayDim) const
```

AST · строки 44–61

```
46 Объявляет — const int32 Stride = GetStructureSize();
48 Цикл — for (int32 Index = 0; Index < ArrayDim; ++Index)
50   Объявляет — uint8* ElementBytes = reinterpret_cast<uint8*>(InDest) + Index*Stride;
53   Цикл — for (FProperty* Property = PropertyLink; Property; Property = Property->PropertyLinkNext)
55     Вызывает Property->DestroyValue_InContainer(ElementBytes)
59   Вызывает reinterpret_cast<FGeneratedMovieSceneKeyStruct*>(ElementBytes)->~FGeneratedMovieSceneKeyStruct()
```

<a id="sym-1093186"></a>

## FSequencerKeyStructGenerator::Get

Source/Editor/Sequencer/Private/SequencerKeyStructGenerator.cpp, строка 63 · function

```
FSequencerKeyStructGenerator & FSequencerKeyStructGenerator::Get()
```

Границы Ctags · строки 63–67

```
65 Объявляет — static FSequencerKeyStructGenerator Instance;
66 Возвращает Instance
```

<a id="sym-1093187"></a>

## FSequencerKeyStructGenerator::AllocateNewKeyStruct

Source/Editor/Sequencer/Private/SequencerKeyStructGenerator.cpp, строка 69 · function

```
UMovieSceneKeyStructType * FSequencerKeyStructGenerator::AllocateNewKeyStruct()
```

AST · строки 69–73

```
71 Объявляет — UMovieSceneKeyStructType* NewStruct = NewObject<UMovieSceneKeyStructType>(GetTransientPackage(), NAME_None, RF_Public | RF_Standalone);
72 Возвращает NewStruct
```

<a id="sym-1093188"></a>

## FSequencerKeyStructGenerator::AllocateNewKeyStruct

Source/Editor/Sequencer/Private/SequencerKeyStructGenerator.cpp, строка 75 · function

```
UMovieSceneKeyStructType * FSequencerKeyStructGenerator::AllocateNewKeyStruct(UScriptStruct * ChannelType)
```

AST · строки 75–98

```
77 Объявляет — static const FName TimesMetaDataTag("KeyTimes");
78 Объявляет — static const FName ValuesMetaDataTag("KeyValues");
80 Объявляет — FArrayProperty* SourceTimes = FindArrayPropertyWithTag(ChannelType, TimesMetaDataTag);
81 Объявляет — FArrayProperty* SourceValues = FindArrayPropertyWithTag(ChannelType, ValuesMetaDataTag);
83 Если (!ensureMsgf(SourceTimes, TEXT("No times property could be found for channel type %s. Please add KeyTimes meta data to the array containing the channel's key time."), *ChannelType->GetName()))
85   Возвращает nullptr
87 Иначе
87   Если (!ensureMsgf(SourceValues, TEXT("No value property could be found for channel type %s. Please add KeyValues meta data to the array containing the channel's key values."), *ChannelType->GetName()))
89     Возвращает nullptr
92 Объявляет — UMovieSceneKeyStructType* NewStruct = AllocateNewKeyStruct();
94 Записывает в NewStruct->SourceTimesProperty значение SourceTimes
95 Записывает в NewStruct->SourceValuesProperty значение SourceValues
97 Возвращает NewStruct
```

<a id="sym-1093189"></a>

## FSequencerKeyStructGenerator::DefaultInstanceGeneratedStruct

Source/Editor/Sequencer/Private/SequencerKeyStructGenerator.cpp, строка 100 · function

```
UMovieSceneKeyStructType * FSequencerKeyStructGenerator::DefaultInstanceGeneratedStruct(UScriptStruct * ChannelType)
```

AST · строки 100–129

```
102 Объявляет — UMovieSceneKeyStructType* Existing = FindGeneratedStruct(ChannelType->GetFName());
103 Если (Existing)
105   Возвращает Existing
107 Иначе
109   Объявляет — UMovieSceneKeyStructType* NewStruct = FSequencerKeyStructGenerator::AllocateNewKeyStruct(ChannelType);
110   Если (!NewStruct)
112     Возвращает nullptr
115   Объявляет — FProperty* NewValueProperty = CastField<FProperty>(FField::Duplicate(NewStruct->SourceValuesProperty->Inner, NewStruct, "Value"));
116   Вызывает NewValueProperty->SetPropertyFlags(CPF_Edit)
117   Вызывает NewValueProperty->SetMetaData("Category", TEXT("Key"))
118   Вызывает NewValueProperty->SetMetaData("ShowOnlyInnerProperties", TEXT("true"))
119   Записывает в NewValueProperty->ArrayDim значение 1
121   Вызывает NewStruct->AddCppProperty(NewValueProperty)
122   Записывает в NewStruct->DestValueProperty значение NewValueProperty
124   Вызывает FSequencerKeyStructGenerator::FinalizeNewKeyStruct(NewStruct)
126   Вызывает AddGeneratedStruct(ChannelType->GetFName(), NewStruct)
127   Возвращает NewStruct
```

<a id="sym-1093190"></a>

## FSequencerKeyStructGenerator::FinalizeNewKeyStruct

Source/Editor/Sequencer/Private/SequencerKeyStructGenerator.cpp, строка 131 · function

```
void FSequencerKeyStructGenerator::FinalizeNewKeyStruct(UMovieSceneKeyStructType * InStruct)
```

AST · строки 131–150

```
133 Вызывает check(InStruct)
136 Объявляет — FStructProperty* NewTimeProperty = new FStructProperty(InStruct, "Time");
137 Вызывает NewTimeProperty->SetPropertyFlags(CPF_Edit)
138 Вызывает NewTimeProperty->SetMetaData("Category", TEXT("Key"))
139 Записывает в NewTimeProperty->ArrayDim значение 1
140 Записывает в NewTimeProperty->Struct значение TBaseStructure<FFrameNumber>::Get()
142 Вызывает InStruct->AddCppProperty(NewTimeProperty)
143 Записывает в InStruct->DestTimeProperty значение NewTimeProperty
146 Вызывает InStruct->Bind()
147 Вызывает InStruct->StaticLink(true)
149 Вызывает check(InStruct->IsComplete())
```

<a id="sym-1093191"></a>

## FSequencerKeyStructGenerator::AddReferencedObjects

Source/Editor/Sequencer/Private/SequencerKeyStructGenerator.cpp, строка 152 · function

```
void FSequencerKeyStructGenerator::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами InstanceNameToGeneratedStruct. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает Collector.AddReferencedObjects(InstanceNameToGeneratedStruct)
```

<a id="sym-1093192"></a>

## FSequencerKeyStructGenerator::AddGeneratedStruct

Source/Editor/Sequencer/Private/SequencerKeyStructGenerator.cpp, строка 157 · function

```
void FSequencerKeyStructGenerator::AddGeneratedStruct(FName InstancedStructName,UMovieSceneKeyStructType * Struct)
```

AST · строки 157–161

```
159 Вызывает check(!InstanceNameToGeneratedStruct.Contains(InstancedStructName))
160 Вызывает InstanceNameToGeneratedStruct.Add(InstancedStructName, Struct)
```

<a id="sym-1093193"></a>

## FSequencerKeyStructGenerator::FindGeneratedStruct

Source/Editor/Sequencer/Private/SequencerKeyStructGenerator.cpp, строка 163 · function

```
UMovieSceneKeyStructType * FSequencerKeyStructGenerator::FindGeneratedStruct(FName InstancedStructName)
```

Возвращает результат InstanceNameToGeneratedStruct.FindRef с аргументами InstancedStructName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает InstanceNameToGeneratedStruct.FindRef(InstancedStructName)
```

<a id="sym-1093194"></a>

## FSequencerKeyStructGenerator::FindArrayPropertyWithTag

Source/Editor/Sequencer/Private/SequencerKeyStructGenerator.cpp, строка 168 · function

```
FArrayProperty * FSequencerKeyStructGenerator::FindArrayPropertyWithTag(UScriptStruct * ChannelStruct,FName MetaDataTag)
```

AST · строки 168–179

```
170 Перебор — for (FArrayProperty* ArrayProperty : TFieldRange<FArrayProperty>(ChannelStruct))
172   Если (ArrayProperty->HasMetaData(MetaDataTag))
174     Возвращает ArrayProperty
178 Возвращает nullptr
```

<a id="sym-1093195"></a>

## FSequencerKeyStructGenerator::CreateInitialStructInstance

Source/Editor/Sequencer/Private/SequencerKeyStructGenerator.cpp, строка 181 · function

```
TSharedPtr<FStructOnScope> FSequencerKeyStructGenerator::CreateInitialStructInstance(const void * SourceChannel,UMovieSceneKeyStructType * GeneratedStructType,int32 InitialKeyIndex)
```

AST · строки 181–198

```
183 Вызывает check(InitialKeyIndex != INDEX_NONE)
185 Объявляет — TSharedPtr<FStructOnScope> Struct = MakeShared<FStructOnScope>(GeneratedStructType);
186 Объявляет — FGeneratedMovieSceneKeyStruct* StructPtr = reinterpret_cast<FGeneratedMovieSceneKeyStruct*>(Struct->GetStructMemory());
190 Объявляет — const uint8* SrcTimeData = GeneratedStructType->SourceTimesProperty->ContainerPtrToValuePtr<uint8>(SourceChannel);
191 Объявляет — uint8* DestTimeData = GeneratedStructType->DestTimeProperty->ContainerPtrToValuePtr<uint8>(StructPtr);
193 Объявляет — FScriptArrayHelper SourceTimesArray(GeneratedStructType->SourceTimesProperty.Get(), SrcTimeData);
194 Вызывает GeneratedStructType->SourceTimesProperty->Inner->CopyCompleteValue(DestTimeData, SourceTimesArray.GetRawPtr(InitialKeyIndex))
197 Возвращает Struct
```

<a id="sym-1093196"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/Sequencer/Private/SequencerLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSequencer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1093197"></a>

## UE::MovieScene::FindGlobalMarkedFrames

Source/Editor/Sequencer/Private/SequencerMarkedFrameHelper.cpp, строка 35 · function

```
void UE::MovieScene::FindGlobalMarkedFrames(const ISequencer & Sequencer,const FMovieSceneSequenceHierarchy * SequenceHierarchy,FMovieSceneSequenceIDRef FocusedSequenceID,FMovieSceneSequenceIDRef SequenceID,TRange<FFrameNumber> GatherRange,const FMovieSceneInverseSequenceTransform & SequenceToRootTransform,const FMovieSceneTransformBreadcrumbs & StartBreadcrumbs,const FMovieSceneTransformBreadcrumbs & EndBreadcrumbs,TMovieSceneTimeArray<FMovieSceneMarkedFrame> & OutTimestampedGlobalMarkedFrames)
```

AST · строки 35–107

```
45 Объявляет — const FMovieSceneSubSequenceData* const SequenceSubData = SequenceHierarchy->FindSubData(SequenceID);
46 Объявляет — const UMovieSceneSequence* const Sequence = SequenceSubData ? SequenceSubData->GetSequence() : Sequencer.GetRootMovieSceneSequence();
47 Объявляет — const UMovieScene* const MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
48 Если (UNLIKELY(!ensure(MovieScene)))
50   Завершает вызов без значения
54 Если (SequenceID != FocusedSequenceID && MovieScene->GetGloballyShowMarkedFrames())
56   Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = MovieScene->GetMarkedFrames();
57   Перебор — for (const FMovieSceneMarkedFrame& MarkedFrame : MarkedFrames)
59     Если (GatherRange.Contains(MarkedFrame.FrameNumber))
62       Объявляет — auto VisitMarkedFrame = [&OutTimestampedGlobalMarkedFrames, &MarkedFrame](FFrameTime RootTime) { OutTimestampedGlobalMarkedFrames.Add(RootTime, MarkedFrame); return true; };
68       Вызывает SequenceToRootTransform.TransformTimeWithinRange(MarkedFrame.FrameNumber, VisitMarkedFrame, StartBreadcrumbs, EndBreadcrumbs)
74 Объявляет — const FMovieSceneSequenceHierarchyNode* const SequenceNode = SequenceHierarchy->FindNode(SequenceID);
75 Если (ensure(SequenceNode))
77   Перебор — for (const FMovieSceneSequenceID ChildID : SequenceNode->Children)
79     Объявляет — const FMovieSceneSubSequenceData* const ChildSubData = SequenceHierarchy->FindSubData(ChildID);
80     Если (UNLIKELY(!ensure(ChildSubData)))
82       Переходит к следующей итерации — continue;
85     Объявляет — const UMovieSceneSequence* const ChildSequence = ChildSubData->GetSequence();
86     Объявляет — const UMovieScene* const ChildMovieScene = ChildSequence ? ChildSequence->GetMovieScene() : nullptr;
87     Если (UNLIKELY(!ensure(ChildMovieScene)))
89       Переходит к следующей итерации — continue;
93     Вызывает FindGlobalMarkedFrames( Sequencer, SequenceHierarchy, FocusedSequenceID, ChildID, ChildSubData->PlayRange.Value, ChildSubData->RootToSequenceTransform.Inverse(), ChildSubData->StartTimeBreadcrumbs, ChildSubData->EndTimeBreadcrumbs, OutTimestampedGlobalMarkedFrames )
```

<a id="sym-1093198"></a>

## UE::MovieScene::FindGlobalMarkedFrames::__anon861ac27a0102

Source/Editor/Sequencer/Private/SequencerMarkedFrameHelper.cpp, строка 63 · function

```
UE::MovieScene::FindGlobalMarkedFrames::__anon861ac27a0102(FFrameTime RootTime)
```

Лямбда AST · строки 63–66

```
62 Захват лямбды — [&OutTimestampedGlobalMarkedFrames, &MarkedFrame]
64 Вызывает OutTimestampedGlobalMarkedFrames.Add(RootTime, MarkedFrame)
65 Возвращает true
```

<a id="sym-1093199"></a>

## FSequencerMarkedFrameHelper::FindGlobalMarkedFrames

Source/Editor/Sequencer/Private/SequencerMarkedFrameHelper.cpp, строка 112 · function

```
void FSequencerMarkedFrameHelper::FindGlobalMarkedFrames(ISequencer & Sequencer,TArray<FMovieSceneMarkedFrame> & OutGlobalMarkedFrames)
```

AST · строки 112–165

```
116 Объявляет — UMovieSceneSequence* FocusedMovieSequence = Sequencer.GetFocusedMovieSceneSequence();
117 Объявляет — const FMovieSceneSequenceID FocusedMovieSequenceID = Sequencer.GetFocusedTemplateID();
119 Объявляет — UMovieSceneSequence* RootMovieSequence = Sequencer.GetRootMovieSceneSequence();
121 Если (!FocusedMovieSequence || !RootMovieSequence)
123   Завершает вызов без значения
127 Объявляет — const FMovieSceneRootEvaluationTemplateInstance& EvalTemplate = Sequencer.GetEvaluationTemplate();
128 Объявляет — const FMovieSceneSequenceHierarchy* SequenceHierarchy = EvalTemplate.GetHierarchy();
129 Если (!SequenceHierarchy)
131   Завершает вызов без значения
138 Объявляет — TMovieSceneTimeArray<FMovieSceneMarkedFrame> TimestampedGlobalMarkedFrames;
141 Вызывает UE::MovieScene::FindGlobalMarkedFrames( Sequencer, SequenceHierarchy, FocusedMovieSequenceID, MovieSceneSequenceID::Root, TRange<FFrameNumber>::All(), FMovieSceneInverseSequenceTransform(), FMovieSceneTransformBreadcrumbs(), FMovieSceneTransformBreadcrumbs(), TimestampedGlobalMarkedFrames)
152 Объявляет — FMovieSceneSequenceTransform RootToFocusedTransform;
153 Если (const FMovieSceneSubSequenceData* SubData = SequenceHierarchy->FindSubData(FocusedMovieSequenceID))
155   Записывает в RootToFocusedTransform значение SubData->RootToSequenceTransform
159 Перебор — for (const TMovieSceneTimeArrayEntry<FMovieSceneMarkedFrame>& Entry : TimestampedGlobalMarkedFrames.GetEntries())
161   Объявляет — FMovieSceneMarkedFrame MarkedFrame = Entry.Datum;
162   Записывает в MarkedFrame.FrameNumber значение RootToFocusedTransform.TransformTime(Entry.RootTime).FrameNumber
163   Вызывает OutGlobalMarkedFrames.Add(MarkedFrame)
```

<a id="sym-1093200"></a>

## FSequencerMarkedFrameHelper::ClearGlobalMarkedFrames

Source/Editor/Sequencer/Private/SequencerMarkedFrameHelper.cpp, строка 167 · function

```
void FSequencerMarkedFrameHelper::ClearGlobalMarkedFrames(ISequencer & Sequencer)
```

AST · строки 167–181

```
169 Объявляет — const FMovieSceneRootEvaluationTemplateInstance& EvalTemplate = Sequencer.GetEvaluationTemplate();
171 Вызывает ClearGlobalMarkedFrames(EvalTemplate.GetRootSequence())
173 Объявляет — const FMovieSceneSequenceHierarchy* SequenceHierarchy = EvalTemplate.GetHierarchy();
174 Если (SequenceHierarchy)
176   Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : SequenceHierarchy->AllSubSequenceData())
178     Вызывает ClearGlobalMarkedFrames(Pair.Value.GetSequence())
```

<a id="sym-1093201"></a>

## FSequencerMarkedFrameHelper::ClearGlobalMarkedFrames

Source/Editor/Sequencer/Private/SequencerMarkedFrameHelper.cpp, строка 183 · function

```
void FSequencerMarkedFrameHelper::ClearGlobalMarkedFrames(UMovieSceneSequence * Sequence)
```

AST · строки 183–192

```
185 Если (Sequence)
187   Если (UMovieScene* MovieScene = Sequence->GetMovieScene())
189     Вызывает MovieScene->SetGloballyShowMarkedFrames(false)
```

<a id="sym-1093202"></a>

## FSequencerMarkedFrameHelper::FindGlobalMarkedFrames

Source/Editor/Sequencer/Private/SequencerMarkedFrameHelper.h, строка 19 · prototype

```
void FSequencerMarkedFrameHelper::FindGlobalMarkedFrames(ISequencer & Sequencer,TArray<FMovieSceneMarkedFrame> & OutGlobalMarkedFrames)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093199)

Комментарий исходника

```
Find all marked frames in a sequence hierarchy, relative to the Sequencer's currently focused sequence
```

<a id="sym-1093203"></a>

## FSequencerMarkedFrameHelper::ClearGlobalMarkedFrames

Source/Editor/Sequencer/Private/SequencerMarkedFrameHelper.h, строка 22 · prototype

```
void FSequencerMarkedFrameHelper::ClearGlobalMarkedFrames(ISequencer & Sequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093200)

Комментарий исходника

```
Clear the setting to show marked frames globally across an entire sequence hierarchy
```

<a id="sym-1093204"></a>

## FSequencerMarkedFrameHelper::ClearGlobalMarkedFrames

Source/Editor/Sequencer/Private/SequencerMarkedFrameHelper.h, строка 25 · prototype

```
void FSequencerMarkedFrameHelper::ClearGlobalMarkedFrames(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093201)

<a id="sym-1093205"></a>

## ISequencerModule::~ISequencerModule

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 90 · function

```
ISequencerModule::~ISequencerModule()
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-1093206"></a>

## ISequencerModule::GetSequencerSelectionFilterType

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 94 · function

```
ECurveEditorTreeFilterType ISequencerModule::GetSequencerSelectionFilterType()
```

AST · строки 94–98

```
96 Объявляет — static ECurveEditorTreeFilterType FilterType = FCurveEditorTreeFilter::RegisterFilterType();
97 Возвращает FilterType
```

<a id="sym-1093207"></a>

## GetKeyframeHandler

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 100 · function

```
TSharedPtr<IDetailKeyframeHandler> GetKeyframeHandler(TWeakPtr<IDetailTreeNode> OwnerTreeNode)
```

AST · строки 100–115

```
102 Объявляет — TSharedPtr<IDetailTreeNode> OwnerTreeNodePtr = OwnerTreeNode.Pin();
103 Если (!OwnerTreeNodePtr.IsValid())
105   Возвращает TSharedPtr<IDetailKeyframeHandler>()
108 Объявляет — TSharedPtr<IDetailsView> DetailsView = OwnerTreeNodePtr->GetNodeDetailsViewSharedPtr();
109 Если (DetailsView == nullptr)
111   Возвращает TSharedPtr<IDetailKeyframeHandler>()
114 Возвращает DetailsView->GetKeyframeHandler()
```

<a id="sym-1093208"></a>

## GetKeyframeIcon

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 117 · function

```
FSlateIcon GetKeyframeIcon(TWeakPtr<IDetailTreeNode> OwnerTreeNode,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 117–132

```
119 Если (!PropertyHandle.IsValid())
121   Возвращает FSlateIcon()
124 Объявляет — EPropertyKeyedStatus KeyedStatus = EPropertyKeyedStatus::NotKeyed;
126 Если (TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = GetKeyframeHandler(OwnerTreeNode))
128   Записывает в KeyedStatus значение KeyframeHandler->GetPropertyKeyedStatus(*PropertyHandle)
131 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), UE::Sequencer::Private::KeyedStatusStyleNames[KeyedStatus])
```

<a id="sym-1093209"></a>

## IsKeyframeButtonVisible

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 134 · function

```
bool IsKeyframeButtonVisible(TWeakPtr<IDetailTreeNode> OwnerTreeNode,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 134–149

```
136 Объявляет — TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = GetKeyframeHandler(OwnerTreeNode);
137 Если (!KeyframeHandler.IsValid() || !PropertyHandle.IsValid())
139   Возвращает false
142 Объявляет — const UClass* ObjectClass = PropertyHandle->GetOuterBaseClass();
143 Если (ObjectClass == nullptr)
145   Возвращает false
148 Возвращает KeyframeHandler->IsPropertyKeyable(ObjectClass, *PropertyHandle)
```

<a id="sym-1093210"></a>

## IsKeyframeButtonEnabled

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 151 · function

```
bool IsKeyframeButtonEnabled(TWeakPtr<IDetailTreeNode> OwnerTreeNode)
```

AST · строки 151–160

```
153 Объявляет — TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = GetKeyframeHandler(OwnerTreeNode);
154 Если (!KeyframeHandler.IsValid())
156   Возвращает false
159 Возвращает KeyframeHandler->IsPropertyKeyingEnabled()
```

<a id="sym-1093211"></a>

## OnAddKeyframeClicked

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 162 · function

```
void OnAddKeyframeClicked(TWeakPtr<IDetailTreeNode> OwnerTreeNode,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 162–171

```
164 Объявляет — TSharedPtr<IDetailKeyframeHandler> KeyframeHandler = GetKeyframeHandler(OwnerTreeNode);
165 Если (!KeyframeHandler.IsValid() || !PropertyHandle.IsValid())
167   Завершает вызов без значения
170 Вызывает KeyframeHandler->OnKeyPropertyClicked(*PropertyHandle)
```

<a id="sym-1093212"></a>

## RegisterKeyframeExtensionHandler

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 173 · function

```
void RegisterKeyframeExtensionHandler(const FOnGenerateGlobalRowExtensionArgs & Args,TArray<FPropertyRowExtensionButton> & OutExtensionButtons)
```

AST · строки 173–195

```
176 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = Args.PropertyHandle;
177 Если (!PropertyHandle.IsValid())
179   Завершает вызов без значения
182 Объявляет — TWeakPtr<IDetailTreeNode> OwnerTreeNode = Args.OwnerTreeNode;
184 Объявляет — FPropertyRowExtensionButton& CreateKey = OutExtensionButtons.AddDefaulted_GetRef();
186 Записывает в CreateKey.Icon значение TAttribute<FSlateIcon>::Create(TAttribute<FSlateIcon>::FGetter::CreateStatic(&GetKeyframeIcon, OwnerTreeNode, PropertyHandle))
187 Записывает в CreateKey.Label значение NSLOCTEXT("PropertyEditor", "CreateKey", "Create Key")
188 Записывает в CreateKey.ToolTip значение NSLOCTEXT("PropertyEditor", "CreateKeyToolTip", "Add a keyframe for this property.")
189 Записывает в CreateKey.UIAction значение FUIAction( FExecuteAction::CreateStatic(&OnAddKeyframeClicked, OwnerTreeNode, PropertyHandle), FCanExecuteAction::CreateStatic(&IsKeyframeButtonEnabled, OwnerTreeNode), FGetActionCheckState(), FIsActionButtonVisible::CreateStatic(&IsKeyframeButtonVisible, OwnerTreeNode, PropertyHandle) )
```

<a id="sym-1093213"></a>

## UE::SequencerModule::Private::RenderTimecode

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 199 · function

```
int32 UE::SequencerModule::Private::RenderTimecode(FCanvas * Canvas,int32 X,int32 Y,const FTimecode & Timecode,const FString & SequenceName)
```

AST · строки 199–216

```
201 Объявляет — UFont* Font = FPlatformProperties::SupportsWindowedMode() ? GEngine->GetSmallFont() : GEngine->GetMediumFont();
202 Объявляет — const int32 RowHeight = FMath::TruncToInt(Font->GetMaxCharHeight());
204 Объявляет — const bool bForceSignDisplay = false;
205 Объявляет — const bool bAlwaysDisplaySubframe = true;
207 Объявляет — FString TimecodeStr = Timecode.ToString(bForceSignDisplay, bAlwaysDisplaySubframe);
208 Объявляет — float CharWidth, CharHeight;
209 Вызывает Font->GetCharSize(TEXT(' '), CharWidth, CharHeight)
210 Объявляет — int32 NewX = X - Font->GetStringSize(*SequenceName) - (int32)CharWidth*14;
212 Вызывает Canvas->DrawShadowedString(NewX, Y, *FString::Printf(TEXT("%s TC: %s"), *SequenceName, *TimecodeStr), Font, FColor::Green)
213 Обновляет Y операцией += с RowHeight
215 Возвращает Y
```

<a id="sym-1093214"></a>

## UE::SequencerModule::Private::RenderTimeForSequences

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 218 · function

```
int32 UE::SequencerModule::Private::RenderTimeForSequences(FCanvas * Canvas,int32 X,int32 Y,TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 218–248

```
220 Объявляет — const FFrameRate RootDisplayRate = InSequencer->GetRootDisplayRate();
221 Объявляет — const FFrameRate LocalDisplayRate = InSequencer->GetFocusedDisplayRate();
222 Объявляет — const FQualifiedFrameTime LocalCurrentTime = InSequencer->GetLocalTime();
223 Объявляет — const FQualifiedFrameTime RootCurrentTime = InSequencer->GetGlobalTime();
225 Объявляет — const FTimecode LocalTimecode = FTimecode::FromFrameTime(LocalCurrentTime.ConvertTo(LocalDisplayRate), LocalDisplayRate);
226 Объявляет — const FTimecode RootTimecode = FTimecode::FromFrameTime(RootCurrentTime.ConvertTo(RootDisplayRate), RootDisplayRate);
228 Объявляет — const TArray<FMovieSceneSequenceID>& SubSequenceHierarchy = InSequencer->GetSubSequenceHierarchy();
229 Если (SubSequenceHierarchy.Num() > 0)
232   Объявляет — UMovieSceneSequence* Sequence = FSequencerUtilities::GetMovieSceneSequence(InSequencer, SubSequenceHierarchy[0]);
233   Вызывает check(Sequence)
234   Объявляет — FString SequenceName = Sequence->GetDisplayName().ToString();
235   Записывает в Y значение RenderTimecode(Canvas, X, Y, RootTimecode, SequenceName)
237   Если (SubSequenceHierarchy.Num() > 1)
240     Записывает в Sequence значение FSequencerUtilities::GetMovieSceneSequence(InSequencer, SubSequenceHierarchy.Last())
241     Вызывает check(Sequence)
242     Записывает в SequenceName значение Sequence->GetDisplayName().ToString()
243     Записывает в Y значение RenderTimecode(Canvas, X, Y, LocalTimecode, SequenceName)
247 Возвращает Y
```

<a id="sym-1093215"></a>

## UE::SequencerModule::Private::RenderStatSequencerTime

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 253 · function

```
int32 UE::SequencerModule::Private::RenderStatSequencerTime(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 253–263

```
255 Перебор — for (const FOpenSequencerWatcher::FOpenSequencerData& OpenSequencer : SequencerWatcher.OpenSequencers)
257   Если (TSharedPtr<ISequencer> Sequencer = OpenSequencer.WeakSequencer.Pin())
259     Записывает в Y значение RenderTimeForSequences(Canvas, X, Y, Sequencer)
262 Возвращает Y
```

<a id="sym-1093216"></a>

## UE::SequencerModule::Private::InitStatCommands

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 265 · function

```
void UE::SequencerModule::Private::InitStatCommands()
```

AST · строки 265–281

```
267 Объявляет — auto StartupComplete = []() { check(GEngine); if (GIsEditor) { const bool bIsRHS = true; GEngine->AddEngineStat(TEXT("STAT_SequencerTimecode"), TEXT("STATCAT_Sequencer"), LOCTEXT("SequencerTimeDisplay", "Displays current timecode, rate, and frame for active sequencer editor."), UEngine::FEngineStatRender::CreateStatic(&RenderStatSequencerTime), nullptr, bIsRHS); } };
280 Вызывает SequencerWatcher.DoStartup(StartupComplete)
```

<a id="sym-1093217"></a>

## UE::SequencerModule::Private::InitStatCommands::__anon2eb945210102

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 268 · function

```
UE::SequencerModule::Private::InitStatCommands::__anon2eb945210102()
```

Лямбда AST · строки 268–278

```
267 Захват лямбды — []
269 Вызывает check(GEngine)
270 Если (GIsEditor)
272   Объявляет — const bool bIsRHS = true;
273   Вызывает GEngine->AddEngineStat(TEXT("STAT_SequencerTimecode"), TEXT("STATCAT_Sequencer"), LOCTEXT("SequencerTimeDisplay", "Displays current timecode, rate, and frame for active sequencer editor."), UEngine::FEngineStatRender::CreateStatic(&RenderStatSequencerTime), nullptr, bIsRHS)
```

<a id="sym-1093218"></a>

## FSequencerModule::CreateSequencer

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 293 · function

```
TSharedRef<ISequencer> FSequencerModule::CreateSequencer(const FSequencerInitParams & InitParams)
```

AST · строки 293–307

```
295 Объявляет — using namespace UE::Sequencer;
297 Объявляет — TSharedRef<FSequencer> Sequencer = MakeShared<FSequencer>();
298 Объявляет — TSharedRef<ISequencerObjectChangeListener> ObjectChangeListener = MakeShared<FSequencerObjectChangeListener>(Sequencer);
300 Вызывает OnPreSequencerInit.Broadcast(Sequencer, ObjectChangeListener, InitParams)
302 Вызывает Sequencer->InitSequencer(InitParams, ObjectChangeListener, TrackEditorDelegates, DecorationEditorDelegates, EditorObjectBindingDelegates, OutlinerColumnDelegates, OutlinerIndicatorDelegates)
304 Вызывает OnSequencerCreated.Broadcast(Sequencer)
306 Возвращает Sequencer
```

<a id="sym-1093219"></a>

## FSequencerModule::RegisterTrackEditor

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 309 · function

```
FDelegateHandle FSequencerModule::RegisterTrackEditor(FOnCreateTrackEditor InOnCreateTrackEditor,TArrayView<FAnimatedPropertyKey> AnimatedPropertyTypes)
```

AST · строки 309–329

```
311 Вызывает TrackEditorDelegates.Add( InOnCreateTrackEditor )
312 Объявляет — FDelegateHandle Handle = TrackEditorDelegates.Last().GetHandle();
313 Перебор — for (const FAnimatedPropertyKey& Key : AnimatedPropertyTypes)
315   Вызывает PropertyAnimators.Add(Key)
318 Если (AnimatedPropertyTypes.Num() > 0)
320   Объявляет — FAnimatedTypeCache CachedTypes;
321   Записывает в CachedTypes.FactoryHandle значение Handle
322   Перебор — for (const FAnimatedPropertyKey& Key : AnimatedPropertyTypes)
324     Вызывает CachedTypes.AnimatedTypes.Add(Key)
326   Вызывает AnimatedTypeCache.Add(CachedTypes)
328 Возвращает Handle
```

<a id="sym-1093220"></a>

## FSequencerModule::UnRegisterTrackEditor

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 331 · function

```
void FSequencerModule::UnRegisterTrackEditor(FDelegateHandle InHandle)
```

AST · строки 331–343

```
333 Вызывает TrackEditorDelegates.RemoveAll( [=](const FOnCreateTrackEditor& Delegate){ return Delegate.GetHandle() == InHandle; } )
334 Объявляет — int32 CacheIndex = AnimatedTypeCache.IndexOfByPredicate([=](const FAnimatedTypeCache& In) { return In.FactoryHandle == InHandle; });
335 Если (CacheIndex != INDEX_NONE)
337   Перебор — for (const FAnimatedPropertyKey& Key : AnimatedTypeCache[CacheIndex].AnimatedTypes)
339     Вызывает PropertyAnimators.Remove(Key)
341   Вызывает AnimatedTypeCache.RemoveAtSwap(CacheIndex)
```

<a id="sym-1093221"></a>

## FSequencerModule::UnRegisterTrackEditor::__anon2eb945210202

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 333 · function

```
FSequencerModule::UnRegisterTrackEditor::__anon2eb945210202(const FOnCreateTrackEditor& Delegate)
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [=]
333 Возвращает Delegate.GetHandle() == InHandle
```

<a id="sym-1093222"></a>

## FSequencerModule::UnRegisterTrackEditor::__anon2eb945210302

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 334 · function

```
FSequencerModule::UnRegisterTrackEditor::__anon2eb945210302(const FAnimatedTypeCache& In)
```

Лямбда AST · строки 334–334

```
334 Захват лямбды — [=]
334 Возвращает In.FactoryHandle == InHandle
```

<a id="sym-1093223"></a>

## FSequencerModule::RegisterDecorationEditor

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 345 · function

```
FDelegateHandle FSequencerModule::RegisterDecorationEditor(FOnCreateDecorationEditor InOnCreateDecorationEditor)
```

AST · строки 345–349

```
347 Вызывает DecorationEditorDelegates.Add(InOnCreateDecorationEditor)
348 Возвращает DecorationEditorDelegates.Last().GetHandle()
```

<a id="sym-1093224"></a>

## FSequencerModule::UnRegisterDecorationEditor

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 351 · function

```
void FSequencerModule::UnRegisterDecorationEditor(FDelegateHandle InHandle)
```

AST · строки 351–354

```
353 Вызывает DecorationEditorDelegates.RemoveAll([=](const FOnCreateDecorationEditor& Delegate) { return Delegate.GetHandle() == InHandle; })
```

<a id="sym-1093225"></a>

## FSequencerModule::UnRegisterDecorationEditor::__anon2eb945210402

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 353 · function

```
FSequencerModule::UnRegisterDecorationEditor::__anon2eb945210402(const FOnCreateDecorationEditor& Delegate)
```

Лямбда AST · строки 353–353

```
353 Захват лямбды — [=]
353 Возвращает Delegate.GetHandle() == InHandle
```

<a id="sym-1093226"></a>

## FSequencerModule::RegisterTrackModel

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 356 · function

```
FDelegateHandle FSequencerModule::RegisterTrackModel(FOnCreateTrackModel InCreator)
```

AST · строки 356–360

```
358 Вызывает TrackModelDelegates.Add(InCreator)
359 Возвращает TrackModelDelegates.Last().GetHandle()
```

<a id="sym-1093227"></a>

## FSequencerModule::UnregisterTrackModel

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 362 · function

```
void FSequencerModule::UnregisterTrackModel(FDelegateHandle InHandle)
```

AST · строки 362–365

```
364 Вызывает TrackModelDelegates.RemoveAll([=](const FOnCreateTrackModel& Delegate) { return Delegate.GetHandle() == InHandle; })
```

<a id="sym-1093228"></a>

## FSequencerModule::UnregisterTrackModel::__anon2eb945210502

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 364 · function

```
FSequencerModule::UnregisterTrackModel::__anon2eb945210502(const FOnCreateTrackModel& Delegate)
```

Лямбда AST · строки 364–364

```
364 Захват лямбды — [=]
364 Возвращает Delegate.GetHandle() == InHandle
```

<a id="sym-1093229"></a>

## FSequencerModule::RegisterOutlinerColumn

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 367 · function

```
FDelegateHandle FSequencerModule::RegisterOutlinerColumn(FOnCreateOutlinerColumn InCreator)
```

AST · строки 367–370

```
368 Вызывает OutlinerColumnDelegates.Add(InCreator)
369 Возвращает OutlinerColumnDelegates.Last().GetHandle()
```

<a id="sym-1093230"></a>

## FSequencerModule::UnregisterOutlinerColumn

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 372 · function

```
void FSequencerModule::UnregisterOutlinerColumn(FDelegateHandle InHandle)
```

AST · строки 372–374

```
373 Вызывает OutlinerColumnDelegates.RemoveAll([=](const FOnCreateOutlinerColumn& Delegate) { return Delegate.GetHandle() == InHandle; })
```

<a id="sym-1093231"></a>

## FSequencerModule::UnregisterOutlinerColumn::__anon2eb945210602

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 373 · function

```
FSequencerModule::UnregisterOutlinerColumn::__anon2eb945210602(const FOnCreateOutlinerColumn& Delegate)
```

Лямбда AST · строки 373–373

```
373 Захват лямбды — [=]
373 Возвращает Delegate.GetHandle() == InHandle
```

<a id="sym-1093232"></a>

## FSequencerModule::RegisterOutlinerIndicator

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 376 · function

```
FDelegateHandle FSequencerModule::RegisterOutlinerIndicator(FOnCreateOutlinerIndicator InCreator)
```

AST · строки 376–379

```
377 Вызывает OutlinerIndicatorDelegates.Add(InCreator)
378 Возвращает OutlinerIndicatorDelegates.Last().GetHandle()
```

<a id="sym-1093233"></a>

## FSequencerModule::UnregisterOutlinerIndicator

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 381 · function

```
void FSequencerModule::UnregisterOutlinerIndicator(FDelegateHandle InHandle)
```

AST · строки 381–383

```
382 Вызывает OutlinerIndicatorDelegates.RemoveAll([=](const FOnCreateOutlinerIndicator& Delegate) { return Delegate.GetHandle() == InHandle; })
```

<a id="sym-1093234"></a>

## FSequencerModule::UnregisterOutlinerIndicator::__anon2eb945210702

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 382 · function

```
FSequencerModule::UnregisterOutlinerIndicator::__anon2eb945210702(const FOnCreateOutlinerIndicator& Delegate)
```

Лямбда AST · строки 382–382

```
382 Захват лямбды — [=]
382 Возвращает Delegate.GetHandle() == InHandle
```

<a id="sym-1093235"></a>

## FSequencerModule::RegisterOnSequencerCreated

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 385 · function

```
FDelegateHandle FSequencerModule::RegisterOnSequencerCreated(FOnSequencerCreated::FDelegate InOnSequencerCreated)
```

Возвращает результат OnSequencerCreated.Add с аргументами InOnSequencerCreated. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает OnSequencerCreated.Add(InOnSequencerCreated)
```

<a id="sym-1093236"></a>

## FSequencerModule::UnregisterOnSequencerCreated

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 390 · function

```
void FSequencerModule::UnregisterOnSequencerCreated(FDelegateHandle InHandle)
```

Передаёт управление OnSequencerCreated.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 390–393

```
392 Вызывает OnSequencerCreated.Remove(InHandle)
```

<a id="sym-1093237"></a>

## FSequencerModule::RegisterOnPreSequencerInit

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 395 · function

```
FDelegateHandle FSequencerModule::RegisterOnPreSequencerInit(FOnPreSequencerInit::FDelegate InOnPreSequencerInit)
```

Возвращает результат OnPreSequencerInit.Add с аргументами InOnPreSequencerInit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает OnPreSequencerInit.Add(InOnPreSequencerInit)
```

<a id="sym-1093238"></a>

## FSequencerModule::UnregisterOnPreSequencerInit

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 400 · function

```
void FSequencerModule::UnregisterOnPreSequencerInit(FDelegateHandle InHandle)
```

Передаёт управление OnPreSequencerInit.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 400–403

```
402 Вызывает OnPreSequencerInit.Remove(InHandle)
```

<a id="sym-1093239"></a>

## FSequencerModule::RegisterEditorObjectBinding

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 405 · function

```
FDelegateHandle FSequencerModule::RegisterEditorObjectBinding(FOnCreateEditorObjectBinding InOnCreateEditorObjectBinding)
```

AST · строки 405–409

```
407 Вызывает EditorObjectBindingDelegates.Add(InOnCreateEditorObjectBinding)
408 Возвращает EditorObjectBindingDelegates.Last().GetHandle()
```

<a id="sym-1093240"></a>

## FSequencerModule::UnRegisterEditorObjectBinding

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 411 · function

```
void FSequencerModule::UnRegisterEditorObjectBinding(FDelegateHandle InHandle)
```

AST · строки 411–414

```
413 Вызывает EditorObjectBindingDelegates.RemoveAll([=](const FOnCreateEditorObjectBinding& Delegate) { return Delegate.GetHandle() == InHandle; })
```

<a id="sym-1093241"></a>

## FSequencerModule::UnRegisterEditorObjectBinding::__anon2eb945210802

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 413 · function

```
FSequencerModule::UnRegisterEditorObjectBinding::__anon2eb945210802(const FOnCreateEditorObjectBinding& Delegate)
```

Лямбда AST · строки 413–413

```
413 Захват лямбды — [=]
413 Возвращает Delegate.GetHandle() == InHandle
```

<a id="sym-1093242"></a>

## FSequencerModule::RegisterMenus

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 416 · function

```
void FSequencerModule::RegisterMenus()
```

AST · строки 416–474

```
418 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
419 Объявляет — UToolMenu* Menu = ToolMenus->ExtendMenu("ContentBrowser.AssetContextMenu.LevelSequence");
420 Если (!Menu)
422   Завершает вызов без значения
425 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
426 Вызывает Section.AddDynamicEntry("SequencerActions", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>(); if (!Context) { return; } if (Context->SelectedAssets.Num() == 1 && Context->SelectedAssets[0].IsInstanceOf(ULevelSequence::StaticClass())) { const FAssetData LevelSequenceAsset = Context->SelectedAssets[0]; // if this LevelSequence has associated maps, offer to load them TArray<FString> AssociatedMaps = FSequencerUtilities::GetAssociatedLevelSequenceMapPackages(LevelSequenceAsset.PackageName); if (AssociatedMaps.Num() > 0) { InSection.AddSubMenu( "SequencerOpenMap_Label", LOCTEXT("SequencerOpenMap_Label", "Open Map"), LOCTEXT("SequencerOpenMap_Tooltip", "Open a map associated with this Level Sequence Asset"), FNewMenuDelegate::CreateLambda( [AssociatedMaps](FMenuBuilder& SubMenuBuilder) { for (const FString& AssociatedMap : AssociatedMaps) { SubMenuBuilder.AddMenuEntry( FText::FromString(FPaths::GetBaseFilename(AssociatedMap)), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Levels"), FExecuteAction::CreateLambda( [AssociatedMap] { FEditorFileUtils::LoadMap(AssociatedMap); } ) ); } } ), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Levels") ); } } }))
473 Вызывает UE::Sequencer::SimpleView::FSequencerToolbarExtension::AddExtension()
```

<a id="sym-1093243"></a>

## FSequencerModule::RegisterMenus::__anon2eb945210902

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 427 · function

```
FSequencerModule::RegisterMenus::__anon2eb945210902(FToolMenuSection& InSection)
```

Лямбда AST · строки 427–471

```
426 Захват лямбды — []
428 Объявляет — UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
429 Если (!Context)
431   Завершает вызов без значения
434 Если (Context->SelectedAssets.Num() == 1 && Context->SelectedAssets[0].IsInstanceOf(ULevelSequence::StaticClass()))
436   Объявляет — const FAssetData LevelSequenceAsset = Context->SelectedAssets[0];
439   Объявляет — TArray<FString> AssociatedMaps = FSequencerUtilities::GetAssociatedLevelSequenceMapPackages(LevelSequenceAsset.PackageName);
441   Если (AssociatedMaps.Num() > 0)
443     Вызывает InSection.AddSubMenu( "SequencerOpenMap_Label", LOCTEXT("SequencerOpenMap_Label", "Open Map"), LOCTEXT("SequencerOpenMap_Tooltip", "Open a map associated with this Level Sequence Asset"), FNewMenuDelegate::CreateLambda( [AssociatedMaps](FMenuBuilder& SubMenuBuilder) { for (const FString& AssociatedMap : AssociatedMaps) { SubMenuBuilder.AddMenuEntry( FText::FromString(FPaths::GetBaseFilename(AssociatedMap)), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Levels"), FExecuteAction::CreateLambda( [AssociatedMap] { FEditorFileUtils::LoadMap(AssociatedMap); } ) ); } } ), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Levels") )
```

<a id="sym-1093244"></a>

## FSequencerModule::RegisterMenus::__anon2eb945210902::__anon2eb945210a02

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 449 · function

```
FSequencerModule::RegisterMenus::__anon2eb945210902::__anon2eb945210a02(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 449–464

```
448 Захват лямбды — [AssociatedMaps]
450 Перебор — for (const FString& AssociatedMap : AssociatedMaps)
452   Вызывает SubMenuBuilder.AddMenuEntry( FText::FromString(FPaths::GetBaseFilename(AssociatedMap)), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Levels"), FExecuteAction::CreateLambda( [AssociatedMap] { FEditorFileUtils::LoadMap(AssociatedMap); } ) )
```

<a id="sym-1093245"></a>

## FSequencerModule::RegisterMenus::__anon2eb945210902::__anon2eb945210a02::__anon2eb945210b02

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 458 · function

```
FSequencerModule::RegisterMenus::__anon2eb945210902::__anon2eb945210a02::__anon2eb945210b02
```

Лямбда AST · строки 458–460

```
457 Захват лямбды — [AssociatedMap]
459 Вызывает FEditorFileUtils::LoadMap(AssociatedMap)
```

<a id="sym-1093246"></a>

## FSequencerModule::RegisterObjectSchemas

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 476 · function

```
void FSequencerModule::RegisterObjectSchemas()
```

AST · строки 476–480

```
478 Вызывает RegisterObjectSchema(MakeShared<UE::Sequencer::FActorSchema>())
479 Вызывает RegisterObjectSchema(MakeShared<UE::Sequencer::FSkeletalMeshComponentSchema>())
```

<a id="sym-1093247"></a>

## FSequencerModule::StartupModule

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 482 · function

```
void FSequencerModule::StartupModule()
```

AST · строки 482–559

```
484 Объявляет — using namespace UE::Sequencer;
485 Объявляет — using namespace UE::MovieScene;
487 Если (GIsEditor)
489   Вызывает FEditorModeRegistry::Get().RegisterMode<FSequencerEdMode>( FSequencerEdMode::EM_SequencerMode, NSLOCTEXT("Sequencer", "SequencerEditMode", "Sequencer Mode"), FSlateIcon(), false)
495   Если (UToolMenus::TryGet())
497     Вызывает FSequencerCommands::Register()
498     Вызывает RegisterMenus()
500   Иначе
502     Вызывает FCoreDelegates::GetOnPostEngineInit().AddStatic(&FSequencerCommands::Register)
503     Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FSequencerModule::RegisterMenus)
505   Вызывает UE::SequencerModule::Private::InitStatCommands()
507   Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
508   Записывает в OnGetGlobalRowExtensionHandle значение EditModule.GetGlobalRowExtensionDelegate().AddStatic(&RegisterKeyframeExtensionHandler)
511   Записывает в OutlinerIndicatorColumnHandle значение RegisterOutlinerColumn(FOnCreateOutlinerColumn::CreateStatic([] { return TSharedRef<IOutlinerColumn>(MakeShared<FOutlinerIndicatorColumn>()); }))
514   Записывает в PinOutlinerColumnHandle значение RegisterOutlinerColumn(FOnCreateOutlinerColumn::CreateStatic([]{ return TSharedRef<IOutlinerColumn>(MakeShared<FPinOutlinerColumn>()); }))
515   Записывает в LockOutlinerColumnHandle значение RegisterOutlinerColumn(FOnCreateOutlinerColumn::CreateStatic([]{ return TSharedRef<IOutlinerColumn>(MakeShared<FLockOutlinerColumn>()); }))
516   Записывает в DeactivateOutlinerColumnHandle значение RegisterOutlinerColumn(FOnCreateOutlinerColumn::CreateStatic([]{ return TSharedRef<IOutlinerColumn>(MakeShared<FDeactivateOutlinerColumn>()); }))
519   Записывает в MuteOutlinerColumnHandle значение RegisterOutlinerColumn(FOnCreateOutlinerColumn::CreateStatic([]{ return TSharedRef<IOutlinerColumn>(MakeShared<FMuteOutlinerColumn>()); }))
520   Записывает в SoloOutlinerColumnHandle значение RegisterOutlinerColumn(FOnCreateOutlinerColumn::CreateStatic([]{ return TSharedRef<IOutlinerColumn>(MakeShared<FSoloOutlinerColumn>()); }))
523   Записывает в LabelOutlinerColumnHandle значение RegisterOutlinerColumn(FOnCreateOutlinerColumn::CreateStatic([]{ return TSharedRef<IOutlinerColumn>(MakeShared<FLabelOutlinerColumn>()); }))
524   Записывает в EditOutlinerColumnHandle значение RegisterOutlinerColumn(FOnCreateOutlinerColumn::CreateStatic([]{ return TSharedRef<IOutlinerColumn>(MakeShared<FEditOutlinerColumn>()); }))
525   Записывает в AddOutlinerColumnHandle значение RegisterOutlinerColumn(FOnCreateOutlinerColumn::CreateStatic([]{ return TSharedRef<IOutlinerColumn>(MakeShared<FAddOutlinerColumn>()); }))
528   Записывает в KeyFrameOutlinerColumnHandle значение RegisterOutlinerColumn(FOnCreateOutlinerColumn::CreateStatic([]{ return TSharedRef<IOutlinerColumn>(MakeShared<FKeyFrameOutlinerColumn>()); }))
529   Записывает в NavOutlinerColumnHandle значение RegisterOutlinerColumn(FOnCreateOutlinerColumn::CreateStatic([]{ return TSharedRef<IOutlinerColumn>(MakeShared<FNavOutlinerColumn>()); }))
530   Записывает в ColorPickerOutlinerColumnHandle значение RegisterOutlinerColumn(FOnCreateOutlinerColumn::CreateStatic([]{ return TSharedRef<IOutlinerColumn>(MakeShared<FColorPickerOutlinerColumn>()); }))
533   Записывает в ConditionOutlinerIndicatorHandle значение RegisterOutlinerIndicator(FOnCreateOutlinerIndicator::CreateStatic([] { return TSharedRef<IOutlinerIndicatorBuilder>(MakeShared<FConditionOutlinerIndicatorBuilder>()); }))
534   Записывает в TimeWarpOutlinerIndicatorHandle значение RegisterOutlinerIndicator(FOnCreateOutlinerIndicator::CreateStatic([] { return TSharedRef<IOutlinerIndicatorBuilder>(MakeShared<FTimeWarpOutlinerIndicatorBuilder>()); }))
536   Вызывает RegisterObjectSchemas()
539 Вызывает FSequenceModel::CreateExtensionsEvent.AddLambda( [&](TSharedPtr<FEditorViewModel> InEditor, TSharedPtr<FSequenceModel> InModel) { InModel->AddDynamicExtension(FFolderModelStorageExtension::ID); InModel->AddDynamicExtension(FObjectBindingModelStorageExtension::ID); InModel->AddDynamicExtension(FTrackModelStorageExtension::ID, TrackModelDelegates); InModel->AddDynamicExtension(FTrackRowModelStorageExtension::ID); InModel->AddDynamicExtension(FSectionModelStorageExtension::ID); InModel->AddDynamicExtension(FDecorationModelStorageExtension::ID); } )
551 Записывает в ObjectBindingContextMenuExtensibilityManager значение MakeShareable( new FExtensibilityManager )
552 Записывает в AddTrackMenuExtensibilityManager значение MakeShareable( new FExtensibilityManager )
553 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
554 Записывает в ActionsMenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
555 Записывает в ViewMenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
556 Записывает в SidebarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
558 Записывает в SequencerCustomizationManager значение MakeShareable(new FSequencerCustomizationManager)
```

<a id="sym-1093248"></a>

## FSequencerModule::StartupModule::__anon2eb945210c02

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 511 · function

```
FSequencerModule::StartupModule::__anon2eb945210c02
```

Лямбда AST · строки 511–511

```
511 Захват лямбды — []
511 Возвращает TSharedRef<IOutlinerColumn>(MakeShared<FOutlinerIndicatorColumn>())
```

<a id="sym-1093249"></a>

## FSequencerModule::StartupModule::__anon2eb945210d02

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 514 · function

```
FSequencerModule::StartupModule::__anon2eb945210d02
```

Лямбда AST · строки 514–514

```
514 Захват лямбды — []
514 Возвращает TSharedRef<IOutlinerColumn>(MakeShared<FPinOutlinerColumn>())
```

<a id="sym-1093250"></a>

## FSequencerModule::StartupModule::__anon2eb945210e02

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 515 · function

```
FSequencerModule::StartupModule::__anon2eb945210e02
```

Лямбда AST · строки 515–515

```
515 Захват лямбды — []
515 Возвращает TSharedRef<IOutlinerColumn>(MakeShared<FLockOutlinerColumn>())
```

<a id="sym-1093251"></a>

## FSequencerModule::StartupModule::__anon2eb945210f02

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 516 · function

```
FSequencerModule::StartupModule::__anon2eb945210f02
```

Лямбда AST · строки 516–516

```
516 Захват лямбды — []
516 Возвращает TSharedRef<IOutlinerColumn>(MakeShared<FDeactivateOutlinerColumn>())
```

<a id="sym-1093252"></a>

## FSequencerModule::StartupModule::__anon2eb945211002

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 519 · function

```
FSequencerModule::StartupModule::__anon2eb945211002
```

Лямбда AST · строки 519–519

```
519 Захват лямбды — []
519 Возвращает TSharedRef<IOutlinerColumn>(MakeShared<FMuteOutlinerColumn>())
```

<a id="sym-1093253"></a>

## FSequencerModule::StartupModule::__anon2eb945211102

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 520 · function

```
FSequencerModule::StartupModule::__anon2eb945211102
```

Лямбда AST · строки 520–520

```
520 Захват лямбды — []
520 Возвращает TSharedRef<IOutlinerColumn>(MakeShared<FSoloOutlinerColumn>())
```

<a id="sym-1093254"></a>

## FSequencerModule::StartupModule::__anon2eb945211202

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 523 · function

```
FSequencerModule::StartupModule::__anon2eb945211202
```

Лямбда AST · строки 523–523

```
523 Захват лямбды — []
523 Возвращает TSharedRef<IOutlinerColumn>(MakeShared<FLabelOutlinerColumn>())
```

<a id="sym-1093255"></a>

## FSequencerModule::StartupModule::__anon2eb945211302

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 524 · function

```
FSequencerModule::StartupModule::__anon2eb945211302
```

Лямбда AST · строки 524–524

```
524 Захват лямбды — []
524 Возвращает TSharedRef<IOutlinerColumn>(MakeShared<FEditOutlinerColumn>())
```

<a id="sym-1093256"></a>

## FSequencerModule::StartupModule::__anon2eb945211402

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 525 · function

```
FSequencerModule::StartupModule::__anon2eb945211402
```

Лямбда AST · строки 525–525

```
525 Захват лямбды — []
525 Возвращает TSharedRef<IOutlinerColumn>(MakeShared<FAddOutlinerColumn>())
```

<a id="sym-1093257"></a>

## FSequencerModule::StartupModule::__anon2eb945211502

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 528 · function

```
FSequencerModule::StartupModule::__anon2eb945211502
```

Лямбда AST · строки 528–528

```
528 Захват лямбды — []
528 Возвращает TSharedRef<IOutlinerColumn>(MakeShared<FKeyFrameOutlinerColumn>())
```

<a id="sym-1093258"></a>

## FSequencerModule::StartupModule::__anon2eb945211602

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 529 · function

```
FSequencerModule::StartupModule::__anon2eb945211602
```

Лямбда AST · строки 529–529

```
529 Захват лямбды — []
529 Возвращает TSharedRef<IOutlinerColumn>(MakeShared<FNavOutlinerColumn>())
```

<a id="sym-1093259"></a>

## FSequencerModule::StartupModule::__anon2eb945211702

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 530 · function

```
FSequencerModule::StartupModule::__anon2eb945211702
```

Лямбда AST · строки 530–530

```
530 Захват лямбды — []
530 Возвращает TSharedRef<IOutlinerColumn>(MakeShared<FColorPickerOutlinerColumn>())
```

<a id="sym-1093260"></a>

## FSequencerModule::StartupModule::__anon2eb945211802

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 533 · function

```
FSequencerModule::StartupModule::__anon2eb945211802
```

Лямбда AST · строки 533–533

```
533 Захват лямбды — []
533 Возвращает TSharedRef<IOutlinerIndicatorBuilder>(MakeShared<FConditionOutlinerIndicatorBuilder>())
```

<a id="sym-1093261"></a>

## FSequencerModule::StartupModule::__anon2eb945211902

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 534 · function

```
FSequencerModule::StartupModule::__anon2eb945211902
```

Лямбда AST · строки 534–534

```
534 Захват лямбды — []
534 Возвращает TSharedRef<IOutlinerIndicatorBuilder>(MakeShared<FTimeWarpOutlinerIndicatorBuilder>())
```

<a id="sym-1093262"></a>

## FSequencerModule::StartupModule::__anon2eb945211a02

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 541 · function

```
FSequencerModule::StartupModule::__anon2eb945211a02(TSharedPtr<FEditorViewModel> InEditor, TSharedPtr<FSequenceModel> InModel)
```

Лямбда AST · строки 541–548

```
540 Захват лямбды — [&]
542 Вызывает InModel->AddDynamicExtension(FFolderModelStorageExtension::ID)
543 Вызывает InModel->AddDynamicExtension(FObjectBindingModelStorageExtension::ID)
544 Вызывает InModel->AddDynamicExtension(FTrackModelStorageExtension::ID, TrackModelDelegates)
545 Вызывает InModel->AddDynamicExtension(FTrackRowModelStorageExtension::ID)
546 Вызывает InModel->AddDynamicExtension(FSectionModelStorageExtension::ID)
547 Вызывает InModel->AddDynamicExtension(FDecorationModelStorageExtension::ID)
```

<a id="sym-1093263"></a>

## FSequencerModule::ShutdownModule

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 561 · function

```
void FSequencerModule::ShutdownModule()
```

AST · строки 561–596

```
563 Вызывает UE::Sequencer::SimpleView::FSequencerToolbarExtension::RemoveExtension()
565 Если (GIsEditor)
567   Вызывает UMovieSceneSignedObject::SetDeferredHandler(nullptr)
569   Вызывает FSequencerCommands::Unregister()
571   Если (FPropertyEditorModule* EditModulePtr = FModuleManager::Get().GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
573     Вызывает EditModulePtr->GetGlobalRowExtensionDelegate().Remove(OnGetGlobalRowExtensionHandle)
576   Вызывает FEditorModeRegistry::Get().UnregisterMode(FSequencerEdMode::EM_SequencerMode)
579   Вызывает UnregisterOutlinerColumn(OutlinerIndicatorColumnHandle)
580   Вызывает UnregisterOutlinerColumn(DeactivateOutlinerColumnHandle)
581   Вызывает UnregisterOutlinerColumn(PinOutlinerColumnHandle)
582   Вызывает UnregisterOutlinerColumn(MuteOutlinerColumnHandle)
583   Вызывает UnregisterOutlinerColumn(LockOutlinerColumnHandle)
584   Вызывает UnregisterOutlinerColumn(SoloOutlinerColumnHandle)
585   Вызывает UnregisterOutlinerColumn(LabelOutlinerColumnHandle)
586   Вызывает UnregisterOutlinerColumn(EditOutlinerColumnHandle)
587   Вызывает UnregisterOutlinerColumn(AddOutlinerColumnHandle)
588   Вызывает UnregisterOutlinerColumn(KeyFrameOutlinerColumnHandle)
589   Вызывает UnregisterOutlinerColumn(NavOutlinerColumnHandle)
590   Вызывает UnregisterOutlinerColumn(ColorPickerOutlinerColumnHandle)
593   Вызывает UnregisterOutlinerIndicator(ConditionOutlinerIndicatorHandle)
594   Вызывает UnregisterOutlinerIndicator(TimeWarpOutlinerIndicatorHandle)
```

<a id="sym-1093264"></a>

## FSequencerModule::RegisterPropertyAnimator

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 598 · function

```
void FSequencerModule::RegisterPropertyAnimator(FAnimatedPropertyKey Key)
```

Передаёт управление PropertyAnimators.Add с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 598–601

```
600 Вызывает PropertyAnimators.Add(Key)
```

<a id="sym-1093265"></a>

## FSequencerModule::UnRegisterPropertyAnimator

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 603 · function

```
void FSequencerModule::UnRegisterPropertyAnimator(FAnimatedPropertyKey Key)
```

Передаёт управление PropertyAnimators.Remove с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 603–606

```
605 Вызывает PropertyAnimators.Remove(Key)
```

<a id="sym-1093266"></a>

## FSequencerModule::CanAnimateProperty

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 608 · function

```
bool FSequencerModule::CanAnimateProperty(FProperty * Property)
```

AST · строки 608–658

```
610 Если (PropertyAnimators.Contains(FAnimatedPropertyKey::FromProperty(Property)))
612   Возвращает true
615 Объявляет — const UE::MovieScene::FPropertyRegistry& PropertyRegistry = UE::MovieScene::FBuiltInComponentTypes::Get()->PropertyRegistry;
618 Перебор — for (const UE::MovieScene::FPropertyDefinition& PropertyDefinition : PropertyRegistry.GetProperties())
620   Если (PropertyDefinition.Handler->SupportsProperty(PropertyDefinition, *Property))
622     Возвращает true
627 Объявляет — FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property);
630 Объявляет — FFieldClass* PropertyType = Property->GetClass();
631 Цикл с условием — while (PropertyType && PropertyType != FProperty::StaticClass())
633   Объявляет — FAnimatedPropertyKey Key = FAnimatedPropertyKey::FromPropertyTypeName(PropertyType->GetFName());
636   Объявляет — UClass* ClassType = (ObjectProperty && ObjectProperty->PropertyClass) ? ObjectProperty->PropertyClass->GetSuperClass() : nullptr;
637   Цикл с условием — while (ClassType)
639     Записывает в Key.ObjectTypeName значение ClassType->GetFName()
640     Если (PropertyAnimators.Contains(Key))
642       Возвращает true
644     Записывает в ClassType значение ClassType->GetSuperClass()
647   Записывает в Key.ObjectTypeName значение NAME_None
648   Если (PropertyAnimators.Contains(Key))
650     Возвращает true
654   Записывает в PropertyType значение PropertyType->GetSuperClass()
657 Возвращает false
```

<a id="sym-1093267"></a>

## FSequencerModule::GetObjectBindingContextMenuExtensibilityManager

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 660 · function

```
TSharedPtr<FExtensibilityManager> FSequencerModule::GetObjectBindingContextMenuExtensibilityManager() const
```

AST · строки 660–660

```
660 Возвращает ObjectBindingContextMenuExtensibilityManager
```

<a id="sym-1093268"></a>

## FSequencerModule::GetAddTrackMenuExtensibilityManager

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 661 · function

```
TSharedPtr<FExtensibilityManager> FSequencerModule::GetAddTrackMenuExtensibilityManager() const
```

AST · строки 661–661

```
661 Возвращает AddTrackMenuExtensibilityManager
```

<a id="sym-1093269"></a>

## FSequencerModule::GetToolBarExtensibilityManager

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 662 · function

```
TSharedPtr<FExtensibilityManager> FSequencerModule::GetToolBarExtensibilityManager() const
```

AST · строки 662–662

```
662 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1093270"></a>

## FSequencerModule::GetActionsMenuExtensibilityManager

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 663 · function

```
TSharedPtr<FExtensibilityManager> FSequencerModule::GetActionsMenuExtensibilityManager() const
```

AST · строки 663–663

```
663 Возвращает ActionsMenuExtensibilityManager
```

<a id="sym-1093271"></a>

## FSequencerModule::GetViewMenuExtensibilityManager

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 664 · function

```
TSharedPtr<FExtensibilityManager> FSequencerModule::GetViewMenuExtensibilityManager() const
```

AST · строки 664–664

```
664 Возвращает ViewMenuExtensibilityManager
```

<a id="sym-1093272"></a>

## FSequencerModule::GetSidebarExtensibilityManager

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 665 · function

```
TSharedPtr<FExtensibilityManager> FSequencerModule::GetSidebarExtensibilityManager() const
```

AST · строки 665–665

```
665 Возвращает SidebarExtensibilityManager
```

<a id="sym-1093273"></a>

## FSequencerModule::GetSequencerCustomizationManager

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 667 · function

```
TSharedPtr<FSequencerCustomizationManager> FSequencerModule::GetSequencerCustomizationManager() const
```

AST · строки 667–667

```
667 Возвращает SequencerCustomizationManager
```

<a id="sym-1093274"></a>

## FSequencerModule::RegisterObjectSchema

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 669 · function

```
void FSequencerModule::RegisterObjectSchema(TSharedPtr<UE::Sequencer::IObjectSchema> InSchema)
```

Передаёт управление ObjectSchemas.Add с аргументами InSchema. Сам вызов записан как отдельная инструкция.

AST · строки 669–672

```
671 Вызывает ObjectSchemas.Add(InSchema)
```

<a id="sym-1093275"></a>

## FSequencerModule::UnregisterObjectSchema

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 674 · function

```
void FSequencerModule::UnregisterObjectSchema(TSharedPtr<UE::Sequencer::IObjectSchema> InSchema)
```

Передаёт управление ObjectSchemas.Remove с аргументами InSchema. Сам вызов записан как отдельная инструкция.

AST · строки 674–677

```
676 Вызывает ObjectSchemas.Remove(InSchema)
```

<a id="sym-1093276"></a>

## FSequencerModule::FindObjectSchema

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 679 · function

```
TSharedPtr<UE::Sequencer::IObjectSchema> FSequencerModule::FindObjectSchema(const UObject * Object) const
```

AST · строки 679–696

```
681 Объявляет — using namespace UE::Sequencer;
683 Объявляет — FObjectSchemaRelevancy Relevancy;
684 Объявляет — TSharedPtr<IObjectSchema> RelevantSchema;
686 Перебор — for (const TSharedPtr<IObjectSchema>& Schema : ObjectSchemas)
688   Объявляет — FObjectSchemaRelevancy ThisRelevancy = Schema->GetRelevancy(Object);
689   Если (ThisRelevancy > Relevancy)
691     Записывает в Relevancy значение ThisRelevancy
692     Записывает в RelevantSchema значение Schema
695 Возвращает RelevantSchema
```

<a id="sym-1093277"></a>

## FSequencerModule::RegisterMovieRenderer

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 698 · function

```
FDelegateHandle FSequencerModule::RegisterMovieRenderer(TUniquePtr<IMovieRendererInterface> && InMovieRenderer)
```

AST · строки 698–703

```
700 Объявляет — FDelegateHandle NewHandle(FDelegateHandle::GenerateNewHandle);
701 Вызывает MovieRenderers.Add(FMovieRendererEntry{ NewHandle, MoveTemp(InMovieRenderer) })
702 Возвращает NewHandle
```

<a id="sym-1093278"></a>

## FSequencerModule::UnregisterMovieRenderer

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 705 · function

```
void FSequencerModule::UnregisterMovieRenderer(FDelegateHandle InDelegateHandle)
```

AST · строки 705–708

```
707 Вызывает MovieRenderers.RemoveAll([InDelegateHandle](const FMovieRendererEntry& In){ return In.Handle == InDelegateHandle; })
```

<a id="sym-1093279"></a>

## FSequencerModule::UnregisterMovieRenderer::__anon2eb945211b02

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 707 · function

```
FSequencerModule::UnregisterMovieRenderer::__anon2eb945211b02(const FMovieRendererEntry& In)
```

Лямбда AST · строки 707–707

```
707 Захват лямбды — [InDelegateHandle]
707 Возвращает In.Handle == InDelegateHandle
```

<a id="sym-1093280"></a>

## FSequencerModule::GetMovieRenderer

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 710 · function

```
IMovieRendererInterface * FSequencerModule::GetMovieRenderer(const FString & InMovieRendererName)
```

AST · строки 710–721

```
712 Перебор — for (const FMovieRendererEntry& MovieRenderer : MovieRenderers)
714   Если (MovieRenderer.Renderer->GetDisplayName() == InMovieRendererName)
716     Возвращает MovieRenderer.Renderer.Get()
720 Возвращает nullptr
```

<a id="sym-1093281"></a>

## FSequencerModule::GetMovieRendererNames

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 723 · function

```
TArray<FString> FSequencerModule::GetMovieRendererNames()
```

AST · строки 723–731

```
725 Объявляет — TArray<FString> MovieRendererNames;
726 Перебор — for (const FMovieRendererEntry& MovieRenderer : MovieRenderers)
728   Вызывает MovieRendererNames.Add(MovieRenderer.Renderer->GetDisplayName())
730 Возвращает MovieRendererNames
```

<a id="sym-1093282"></a>

## FSequencerModule::GetObjectSchemas

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 733 · function

```
TArrayView<const TSharedPtr<UE::Sequencer::IObjectSchema>> FSequencerModule::GetObjectSchemas() const
```

AST · строки 733–736

```
735 Возвращает ObjectSchemas
```

<a id="sym-1093283"></a>

## IMPLEMENT_MODULE

Source/Editor/Sequencer/Private/SequencerModule.cpp, строка 817 · prototype

```
IMPLEMENT_MODULE(FSequencerModule,Sequencer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1093284"></a>

## FSequencerNodeTree::~FSequencerNodeTree

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 47 · function

```
FSequencerNodeTree::~FSequencerNodeTree()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-1093285"></a>

## FSequencerNodeTree::FSequencerNodeTree

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 51 · function

```
FSequencerNodeTree::FSequencerNodeTree(FSequencer & InSequencer)
```

AST · строки 51–55

```
52 Инициализирует — : Sequencer(InSequencer) , FilterEvaluator(MakeShared<UE::Sequencer::FFilterEvaluator>())
54 Пустое тело функции.
```

<a id="sym-1093286"></a>

## FSequencerNodeTree::FindObjectBindingNode

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 57 · function

```
TSharedPtr<UE::Sequencer::FObjectBindingModel> FSequencerNodeTree::FindObjectBindingNode(const FGuid & BindingID) const
```

AST · строки 57–69

```
59 Объявляет — using namespace UE::Sequencer;
61 Объявляет — const FObjectBindingModelStorageExtension* ObjectBindingStorage = RootNode->CastDynamic<FObjectBindingModelStorageExtension>();
62 Если (ObjectBindingStorage)
64   Объявляет — TSharedPtr<FObjectBindingModel> Model = ObjectBindingStorage->FindModelForObjectBinding(BindingID);
65   Возвращает Model
68 Возвращает nullptr
```

<a id="sym-1093287"></a>

## FSequencerNodeTree::UpdateFiltersOnTrackValueChanged

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 71 · function

```
bool FSequencerNodeTree::UpdateFiltersOnTrackValueChanged()
```

Возвращает результат FilterEvaluator->UpdateFiltersOnTrackValueChanged без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FilterEvaluator->UpdateFiltersOnTrackValueChanged()
```

<a id="sym-1093288"></a>

## FSequencerNodeTree::Update

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 76 · function

```
void FSequencerNodeTree::Update()
```

AST · строки 76–116

```
78 Объявляет — using namespace UE::Sequencer;
80 Объявляет — FViewModelHierarchyOperation UpdateOp(RootNode->GetSharedData());
82 Если (!ensure(RootNode))
84   Завершает вызов без значения
87 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = RootNode->CastThisShared<FSequenceModel>();
88 Вызывает check(SequenceModel)
91 Вызывает FPinnableExtensionShim::UpdateCachedPinnedState(RootNode)
95 Объявляет — constexpr bool bForce = true;
96 Вызывает FilterEvaluator->UpdateFilters(bForce)
99 Объявляет — const bool bIncludeRootNode = true;
100 Перебор — for (TSharedPtr<ISortableExtension> SortableChild : RootNode->GetDescendantsOfType<ISortableExtension>(bIncludeRootNode))
102   Вызывает SortableChild->SortChildren()
107 Если (!GIsTransacting)
111   Вызывает IGeometryExtension::UpdateVirtualGeometry(0.f, RootNode)
115 Вызывает OnUpdatedDelegate.Broadcast()
```

<a id="sym-1093289"></a>

## FindNodeWithPath

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 118 · function

```
UE::Sequencer::TViewModelPtr<UE::Sequencer::IOutlinerExtension> FindNodeWithPath(UE::Sequencer::TViewModelPtr<UE::Sequencer::IOutlinerExtension> InNode,const FString & NodePath)
```

AST · строки 118–157

```
120 Объявляет — using namespace UE::Sequencer;
122 Если (!InNode)
124   Возвращает nullptr
127 Объявляет — FString HeadPath, TailPath;
128 Объявляет — const bool bHasDelimiter = NodePath.Split(".", &HeadPath, &TailPath);
129 Объявляет — const FString NodeIdentifier = InNode->GetIdentifier().ToString();
131 Если (bHasDelimiter)
133   Если (NodeIdentifier != HeadPath)
136     Возвращает nullptr
139 Иначе
142   Возвращает (NodeIdentifier == NodePath) ? InNode : nullptr
145 Вызывает check(bHasDelimiter && !TailPath.IsEmpty())
147 Перебор — for (TViewModelPtr<IOutlinerExtension> Child : InNode.AsModel()->GetChildrenOfType<IOutlinerExtension>())
149   Объявляет — TViewModelPtr<IOutlinerExtension> FoundNode = FindNodeWithPath(Child, TailPath);
150   Если (FoundNode)
152     Возвращает FoundNode
156 Возвращает nullptr
```

<a id="sym-1093290"></a>

## FSequencerNodeTree::GetNodeAtPath

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 160 · function

```
UE::Sequencer::TViewModelPtr<UE::Sequencer::IOutlinerExtension> FSequencerNodeTree::GetNodeAtPath(const FString & NodePath) const
```

AST · строки 160–173

```
162 Объявляет — using namespace UE::Sequencer;
164 Перебор — for (const TViewModelPtr<IOutlinerExtension>& RootChild : RootNode->GetChildrenOfType<IOutlinerExtension>())
166   Объявляет — TViewModelPtr<IOutlinerExtension> NodeAtPath = FindNodeWithPath(RootChild, NodePath);
167   Если (NodeAtPath)
169     Возвращает NodeAtPath
172 Возвращает nullptr
```

<a id="sym-1093291"></a>

## FSequencerNodeTree::SetRootNode

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 175 · function

```
void FSequencerNodeTree::SetRootNode(const UE::Sequencer::FViewModelPtr & InRootNode)
```

AST · строки 175–179

```
177 Вызывает ensureMsgf(!RootNode, TEXT("Re-assinging the root node is currently an undefined behavior"))
178 Записывает в RootNode значение InRootNode
```

<a id="sym-1093292"></a>

## FSequencerNodeTree::GetRootNode

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 181 · function

```
UE::Sequencer::FViewModelPtr FSequencerNodeTree::GetRootNode() const
```

AST · строки 181–184

```
183 Возвращает RootNode
```

<a id="sym-1093293"></a>

## FSequencerNodeTree::GetRootNodes

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 186 · function

```
TArray<UE::Sequencer::TViewModelPtr<UE::Sequencer::IOutlinerExtension>> FSequencerNodeTree::GetRootNodes() const
```

AST · строки 186–196

```
188 Объявляет — using namespace UE::Sequencer;
190 Объявляет — TArray<TViewModelPtr<IOutlinerExtension>> RootNodes;
191 Перебор — for (const TViewModelPtr<IOutlinerExtension>& Child : RootNode->GetChildrenOfType<IOutlinerExtension>())
193   Вызывает RootNodes.Add(Child)
195 Возвращает RootNodes
```

<a id="sym-1093294"></a>

## FSequencerNodeTree::ClearCustomSortOrders

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 198 · function

```
void FSequencerNodeTree::ClearCustomSortOrders()
```

AST · строки 198–210

```
200 Объявляет — using namespace UE::Sequencer;
202 Объявляет — const bool bIncludeRootNode = true;
203 Перебор — for (TSharedPtr<FViewModel> Child : RootNode->GetDescendants(bIncludeRootNode))
205   Если (ISortableExtension* SortableExtension = Child->CastThis<ISortableExtension>())
207     Вызывает SortableExtension->SetCustomOrder(-1)
```

<a id="sym-1093295"></a>

## FSequencerNodeTree::SortAllNodesAndDescendants

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 212 · function

```
void FSequencerNodeTree::SortAllNodesAndDescendants()
```

AST · строки 212–229

```
214 Объявляет — using namespace UE::Sequencer;
216 Объявляет — const bool bIncludeRootNode = true;
217 Объявляет — TArray<ISortableExtension*> SortableChildren;
218 Перебор — for (TSharedPtr<FViewModel> Child : RootNode->GetDescendants(bIncludeRootNode))
220   Если (ISortableExtension* SortableExtension = Child->CastThis<ISortableExtension>())
222     Вызывает SortableChildren.Add(SortableExtension)
225 Перебор — for (ISortableExtension* SortableChild : SortableChildren)
227   Вызывает SortableChild->SortChildren()
```

<a id="sym-1093296"></a>

## FSequencerNodeTree::SaveExpansionState

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 231 · function

```
void FSequencerNodeTree::SaveExpansionState(const UE::Sequencer::FViewModel & Node,bool bExpanded)
```

AST · строки 231–240

```
233 Объявляет — using namespace UE::Sequencer;
236 Объявляет — UMovieScene* MovieScene = Sequencer.GetFocusedMovieSceneSequence()->GetMovieScene();
237 Объявляет — FMovieSceneEditorData& EditorData = MovieScene->GetEditorData();
239 Вызывает EditorData.ExpansionStates.Add(IOutlinerExtension::GetPathName(Node), FMovieSceneExpansionState(bExpanded))
```

<a id="sym-1093297"></a>

## FSequencerNodeTree::GetSavedExpansionState

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 242 · function

```
TOptional<bool> FSequencerNodeTree::GetSavedExpansionState(const FViewModel & Node)
```

AST · строки 242–251

```
244 Объявляет — using namespace UE::Sequencer;
246 Объявляет — UMovieScene* MovieScene = Sequencer.GetFocusedMovieSceneSequence()->GetMovieScene();
247 Объявляет — FMovieSceneEditorData& EditorData = MovieScene->GetEditorData();
248 Объявляет — FMovieSceneExpansionState* ExpansionState = EditorData.ExpansionStates.Find(IOutlinerExtension::GetPathName(Node));
250 Возвращает ExpansionState ? ExpansionState->bExpanded : TOptional<bool>()
```

<a id="sym-1093298"></a>

## FSequencerNodeTree::SavePinnedState

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 253 · function

```
void FSequencerNodeTree::SavePinnedState(const UE::Sequencer::FViewModel & Node,bool bPinned)
```

AST · строки 253–268

```
255 Объявляет — using namespace UE::Sequencer;
257 Объявляет — UMovieScene* MovieScene = Sequencer.GetFocusedMovieSceneSequence()->GetMovieScene();
258 Объявляет — FMovieSceneEditorData& EditorData = MovieScene->GetEditorData();
260 Если (bPinned)
262   Вызывает EditorData.PinnedNodes.AddUnique(IOutlinerExtension::GetPathName(Node))
264 Иначе
266   Вызывает EditorData.PinnedNodes.RemoveSingle(IOutlinerExtension::GetPathName(Node))
```

<a id="sym-1093299"></a>

## FSequencerNodeTree::GetSavedPinnedState

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 271 · function

```
bool FSequencerNodeTree::GetSavedPinnedState(const UE::Sequencer::FViewModel & Node) const
```

AST · строки 271–280

```
273 Объявляет — using namespace UE::Sequencer;
275 Объявляет — UMovieScene* MovieScene = Sequencer.GetFocusedMovieSceneSequence()->GetMovieScene();
276 Объявляет — FMovieSceneEditorData& EditorData = MovieScene->GetEditorData();
277 Объявляет — bool bPinned = EditorData.PinnedNodes.Contains(IOutlinerExtension::GetPathName(Node));
279 Возвращает bPinned
```

<a id="sym-1093300"></a>

## FSequencerNodeTree::IsNodeFiltered

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 282 · function

```
bool FSequencerNodeTree::IsNodeFiltered(const TSharedPtr<UE::Sequencer::FViewModel> & Node) const
```

AST · строки 282–288

```
284 Объявляет — using namespace UE::Sequencer;
286 Объявляет — const TViewModelPtr<IOutlinerExtension> OutlinerItem = CastViewModel<IOutlinerExtension>(Node);
287 Возвращает OutlinerItem && !OutlinerItem->IsFilteredOut()
```

<a id="sym-1093301"></a>

## FSequencerNodeTree::RequestFilterUpdate

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 290 · function

```
void FSequencerNodeTree::RequestFilterUpdate()
```

AST · строки 290–293

```
292 Вызывает FilterEvaluator->RequestFilterUpdate(Sequencer.GetFilterBar())
```

<a id="sym-1093302"></a>

## FSequencerNodeTree::NeedsFilterUpdate

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 295 · function

```
bool FSequencerNodeTree::NeedsFilterUpdate() const
```

Возвращает результат FilterEvaluator->NeedsFilterUpdate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает FilterEvaluator->NeedsFilterUpdate()
```

<a id="sym-1093303"></a>

## FSequencerNodeTree::GetSectionModel

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 300 · function

```
TSharedPtr<UE::Sequencer::FSectionModel> FSequencerNodeTree::GetSectionModel(const UMovieSceneSection * Section) const
```

AST · строки 300–310

```
302 Объявляет — using namespace UE::Sequencer;
304 Объявляет — FSectionModelStorageExtension* SectionStorage = RootNode->CastThis<FSectionModelStorageExtension>();
305 Если (ensure(SectionStorage))
307   Возвращает SectionStorage->FindModelForSection(Section)
309 Возвращает nullptr
```

<a id="sym-1093304"></a>

## FSequencerNodeTree::GetTotalDisplayNodeCount

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 312 · function

```
int32 FSequencerNodeTree::GetTotalDisplayNodeCount() const
```

AST · строки 312–315

```
314 Возвращает Sequencer.GetFilterBar()->GetFilterData().GetTotalNodeCount()
```

<a id="sym-1093305"></a>

## FSequencerNodeTree::GetFilteredDisplayNodeCount

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 317 · function

```
int32 FSequencerNodeTree::GetFilteredDisplayNodeCount() const
```

AST · строки 317–320

```
319 Возвращает Sequencer.GetFilterBar()->GetFilterData().GetDisplayNodeCount()
```

<a id="sym-1093306"></a>

## FSequencerNodeTree::NodeGroupsCollectionChanged

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 322 · function

```
void FSequencerNodeTree::NodeGroupsCollectionChanged()
```

AST · строки 322–328

```
324 Если (Sequencer.GetFocusedMovieSceneSequence()->GetMovieScene()->GetNodeGroups().HasAnyActiveFilter() || bFilteringOnNodeGroups)
326   Вызывает RequestFilterUpdate()
```

<a id="sym-1093307"></a>

## FSequencerNodeTree::GetAllNodes

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 330 · function

```
void FSequencerNodeTree::GetAllNodes(TArray<TSharedPtr<UE::Sequencer::FViewModel>> & OutNodes) const
```

AST · строки 330–339

```
332 Объявляет — using namespace UE::Sequencer;
334 Объявляет — const bool bIncludeRootNode = false;
335 Перебор — for (const FViewModelPtr& It : RootNode->GetDescendants(bIncludeRootNode))
337   Вызывает OutNodes.Add(It.AsModel())
```

<a id="sym-1093308"></a>

## FSequencerNodeTree::GetAllNodes

Source/Editor/Sequencer/Private/SequencerNodeTree.cpp, строка 341 · function

```
void FSequencerNodeTree::GetAllNodes(TArray<TSharedRef<UE::Sequencer::FViewModel>> & OutNodes) const
```

AST · строки 341–350

```
343 Объявляет — using namespace UE::Sequencer;
345 Объявляет — const bool bIncludeRootNode = false;
346 Перебор — for (const FViewModelPtr& It : RootNode->GetDescendants(bIncludeRootNode))
348   Вызывает OutNodes.Add(It.AsModel().ToSharedRef())
```

<a id="sym-1093309"></a>

## FSequencerNodeTree::DECLARE_MULTICAST_DELEGATE

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 41 · prototype

```
FSequencerNodeTree::DECLARE_MULTICAST_DELEGATE(FOnUpdated)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1093310"></a>

## FSequencerNodeTree::FSequencerNodeTree

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 49 · prototype

```
FSequencerNodeTree::FSequencerNodeTree(FSequencer & InSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093285)

<a id="sym-1093311"></a>

## FSequencerNodeTree::~FSequencerNodeTree

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 51 · prototype

```
FSequencerNodeTree::~FSequencerNodeTree()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093284)

<a id="sym-1093312"></a>

## FSequencerNodeTree::Update

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 56 · prototype

```
void FSequencerNodeTree::Update()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093288)

Комментарий исходника

```
Updates the tree with sections from a MovieScene
```

<a id="sym-1093313"></a>

## FSequencerNodeTree::SetRootNode

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 61 · prototype

```
void FSequencerNodeTree::SetRootNode(const UE::Sequencer::FViewModelPtr & InRootNode)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093291)

Комментарий исходника

```
Set this tree's symbolic root node
```

<a id="sym-1093314"></a>

## FSequencerNodeTree::GetRootNode

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 66 · prototype

```
UE::Sequencer::FViewModelPtr FSequencerNodeTree::GetRootNode() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093292)

Комментарий исходника

```
Access this tree's symbolic root node
```

<a id="sym-1093315"></a>

## FSequencerNodeTree::GetRootNodes

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 71 · prototype

```
TArray<UE::Sequencer::TViewModelPtr<UE::Sequencer::IOutlinerExtension>> FSequencerNodeTree::GetRootNodes() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093293)

Комментарий исходника

```
@return The root nodes of the tree
```

<a id="sym-1093316"></a>

## FSequencerNodeTree::UpdateFiltersOnTrackValueChanged

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 77 · prototype

```
bool FSequencerNodeTree::UpdateFiltersOnTrackValueChanged()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093287)

Комментарий исходника

```
Checks if filters should be updated on track value changes, and if so updates them.
@return Whether the filtered node list was modified
```

<a id="sym-1093317"></a>

## FSequencerNodeTree::IsNodeFiltered

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 84 · prototype

```
bool FSequencerNodeTree::IsNodeFiltered(const TSharedPtr<FViewModel> & Node) const
```

Комментарий исходника

```
Returns whether or not a node is filtered

@param Node	The node to check if it is filtered
```

<a id="sym-1093318"></a>

## FSequencerNodeTree::RequestFilterUpdate

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 87 · prototype

```
void FSequencerNodeTree::RequestFilterUpdate()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093301)

Комментарий исходника

```
Schedules an update of the Sequencer outliner filter bar.
```

<a id="sym-1093319"></a>

## FSequencerNodeTree::NeedsFilterUpdate

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 90 · prototype

```
bool FSequencerNodeTree::NeedsFilterUpdate() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093302)

Комментарий исходника

```
@return Whether any filter bar needs to be filtered.
```

<a id="sym-1093320"></a>

## FSequencerNodeTree::NodeGroupsCollectionChanged

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 94 · prototype

```
void FSequencerNodeTree::NodeGroupsCollectionChanged()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093306)

Комментарий исходника

```
Called when the active MovieScene's node group colletion has been modifed
```

<a id="sym-1093321"></a>

## FSequencerNodeTree::GetAllNodes

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 99 · prototype

```
void FSequencerNodeTree::GetAllNodes(TArray<TSharedPtr<FViewModel>> & OutNodes) const
```

Комментарий исходника

```
@return All nodes in a flat array
```

<a id="sym-1093322"></a>

## FSequencerNodeTree::GetAllNodes

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 104 · prototype

```
void FSequencerNodeTree::GetAllNodes(TArray<TSharedRef<FViewModel>> & OutNodes) const
```

Комментарий исходника

```
@return All nodes in a flat array
```

<a id="sym-1093323"></a>

## FSequencerNodeTree::GetSequencer

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 107 · function

```
FSequencer & FSequencerNodeTree::GetSequencer()
```

Границы Ctags · строки 107–107

```
107 Возвращает Sequencer
```

<a id="sym-1093324"></a>

## FSequencerNodeTree::SaveExpansionState

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 115 · prototype

```
void FSequencerNodeTree::SaveExpansionState(const FViewModel & Node,bool bExpanded)
```

Комментарий исходника

```
Saves the expansion state of a display node

@param Node		The node whose expansion state should be saved
@param bExpanded	The new expansion state of the node
```

<a id="sym-1093325"></a>

## FSequencerNodeTree::GetSavedExpansionState

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 123 · prototype

```
TOptional<bool> FSequencerNodeTree::GetSavedExpansionState(const FViewModel & Node)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093297)

Комментарий исходника

```
Gets the saved expansion state of a display node

@param Node	The node whose expansion state may have been saved
@return true if the node should be expanded, false otherwise, unset if it wasn't saved
```

<a id="sym-1093326"></a>

## FSequencerNodeTree::SavePinnedState

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 131 · prototype

```
void FSequencerNodeTree::SavePinnedState(const FViewModel & Node,bool bPinned)
```

Комментарий исходника

```
Saves the pinned state of a display node

@param Node		The node whose pinned state should be saved
@param bPinned	The new pinned state of the node
```

<a id="sym-1093327"></a>

## FSequencerNodeTree::GetSavedPinnedState

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 139 · prototype

```
bool FSequencerNodeTree::GetSavedPinnedState(const FViewModel & Node) const
```

Комментарий исходника

```
Gets the saved pinned state of a display node

@param Node	The node whose pinned state may have been saved
@return true if the node should be pinned, false otherwise
```

<a id="sym-1093328"></a>

## FSequencerNodeTree::FindObjectBindingNode

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 144 · prototype

```
TSharedPtr<FObjectBindingModel> FSequencerNodeTree::FindObjectBindingNode(const FGuid & BindingID) const
```

Комментарий исходника

```
Find the object binding node with the specified GUID
```

<a id="sym-1093329"></a>

## FSequencerNodeTree::OnUpdated

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 149 · function

```
FOnUpdated & FSequencerNodeTree::OnUpdated()
```

Границы Ctags · строки 149–149

```
149 Возвращает OnUpdatedDelegate
```

<a id="sym-1093330"></a>

## FSequencerNodeTree::ClearCustomSortOrders

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 152 · prototype

```
void FSequencerNodeTree::ClearCustomSortOrders()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093294)

Комментарий исходника

```
Clears all custom sort orders so that sorting will be by category then alphabetically.
```

<a id="sym-1093331"></a>

## FSequencerNodeTree::SortAllNodesAndDescendants

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 155 · prototype

```
void FSequencerNodeTree::SortAllNodesAndDescendants()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093295)

Комментарий исходника

```
Sorts all nodes and their descendants
```

<a id="sym-1093332"></a>

## FSequencerNodeTree::GetNodeAtPath

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 163 · prototype

```
UE::Sequencer::TViewModelPtr<UE::Sequencer::IOutlinerExtension> FSequencerNodeTree::GetNodeAtPath(const FString & NodePath) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093290)

Комментарий исходника

```
Attempt to get a node at the specified path

@param NodePath The path of the node to search for
@return The node located at NodePath, or nullptr if not found
```

<a id="sym-1093333"></a>

## FSequencerNodeTree::GetFilterEvaluator

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 166 · function

```
const TSharedRef<UE::Sequencer::FFilterEvaluator> & FSequencerNodeTree::GetFilterEvaluator() const
```

Границы Ctags · строки 166–166

```
166 Возвращает FilterEvaluator
```

<a id="sym-1093334"></a>

## FSequencerNodeTree::GetSectionModel

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 173 · prototype

```
TSharedPtr<FSectionModel> FSequencerNodeTree::GetSectionModel(const UMovieSceneSection * Section) const
```

Комментарий исходника

```
Finds the section handle relating to the specified section object, or Null if one was not found (perhaps, if it's filtered away)
```

<a id="sym-1093335"></a>

## FSequencerNodeTree::GetTotalDisplayNodeCount

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 177 · prototype

```
int32 FSequencerNodeTree::GetTotalDisplayNodeCount() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093304)

<a id="sym-1093336"></a>

## FSequencerNodeTree::GetFilteredDisplayNodeCount

Source/Editor/Sequencer/Private/SequencerNodeTree.h, строка 178 · prototype

```
int32 FSequencerNodeTree::GetFilteredDisplayNodeCount() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093305)

<a id="sym-1093337"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSequencerTools,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1093338"></a>

## UE::MovieScene::GetPropertyAccessibility

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 25 · function

```
EPropertyAccessibility UE::MovieScene::GetPropertyAccessibility(const FProperty & Property)
```

AST · строки 25–45

```
28 Объявляет — static const FName NAME_DeprecatedProperty = TEXT("DeprecatedProperty");
29 Если (Property.HasAnyPropertyFlags(CPF_Deprecated) || Property.HasMetaData(NAME_DeprecatedProperty))
31   Возвращает EPropertyAccessibility::Inaccessible
35 Если (Property.HasAnyPropertyFlags(CPF_Interp))
37   Возвращает EPropertyAccessibility::ExplicitlyAccessible
40 Если (Property.HasSetter())
42   Возвращает EPropertyAccessibility::ExplicitlyAccessible
44 Возвращает EPropertyAccessibility::Unknown
```

<a id="sym-1093339"></a>

## FSequencerObjectChangeListener::FSequencerObjectChangeListener

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 48 · function

```
FSequencerObjectChangeListener::FSequencerObjectChangeListener(TSharedRef<ISequencer> InSequencer)
```

AST · строки 48–55

```
49 Инициализирует — : Sequencer( InSequencer )
51 Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.AddRaw(this, &FSequencerObjectChangeListener::OnObjectPreEditChange)
52 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FSequencerObjectChangeListener::OnObjectPostEditChange)
54 Вызывает GEditor->OnActorMoved().AddRaw( this, &FSequencerObjectChangeListener::OnActorPostEditMove )
```

<a id="sym-1093340"></a>

## FSequencerObjectChangeListener::~FSequencerObjectChangeListener

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 57 · function

```
FSequencerObjectChangeListener::~FSequencerObjectChangeListener()
```

AST · строки 57–62

```
59 Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.RemoveAll(this)
60 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
61 Вызывает GEditor->OnActorMoved().RemoveAll( this )
```

<a id="sym-1093341"></a>

## FSequencerObjectChangeListener::OnPropertyChanged

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 64 · function

```
void FSequencerObjectChangeListener::OnPropertyChanged(const TArray<UObject * > & ChangedObjects,const IPropertyHandle & PropertyHandle) const
```

AST · строки 64–84

```
66 Если (Sequencer.IsValid() && !Sequencer.Pin()->IsAllowedToChange())
68   Завершает вызов без значения
71 Вызывает BroadcastPropertyChanged(FKeyPropertyParams(ChangedObjects, PropertyHandle, ESequencerKeyMode::AutoKey))
73 Перебор — for (UObject* Object : ChangedObjects)
75   Если (Object)
77     Объявляет — const FOnObjectPropertyChanged* Event = ObjectToPropertyChangedEvent.Find(Object);
78     Если (Event)
80       Вызывает Event->Broadcast(*Object)
```

<a id="sym-1093342"></a>

## FSequencerObjectChangeListener::BroadcastPropertyChanged

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 86 · function

```
void FSequencerObjectChangeListener::BroadcastPropertyChanged(FKeyPropertyParams KeyPropertyParams) const
```

AST · строки 86–154

```
88 Если (Sequencer.IsValid() && !Sequencer.Pin()->IsAllowedToChange())
90   Завершает вызов без значения
97 Объявляет — TArray<UObject*> KeyableObjects;
98 Объявляет — FOnAnimatablePropertyChanged Delegate;
99 Объявляет — const FProperty* Property = nullptr;
100 Объявляет — FPropertyPath PropertyPath;
101 Перебор — for (auto ObjectToKey : KeyPropertyParams.ObjectsToKey)
103   Если (KeyPropertyParams.PropertyPath.GetNumProperties() > 0)
105     Цикл — for (TFieldIterator<FProperty> PropertyIterator(ObjectToKey->GetClass()); PropertyIterator; ++PropertyIterator)
107       Объявляет — FProperty* CheckProperty = *PropertyIterator;
109       Цикл — for (int32 Index = 0; Index < KeyPropertyParams.PropertyPath.GetNumProperties(); ++Index)
111         Объявляет — const FPropertyInfo& PropertyInfo = KeyPropertyParams.PropertyPath.GetPropertyInfo(Index);
113         Если (CheckProperty == PropertyInfo.Property.Get())
115           Объявляет — FPropertyPath TrimmedPropertyPath;
116           Цикл — for (int32 TrimmedIndex = Index; TrimmedIndex < KeyPropertyParams.PropertyPath.GetNumProperties(); ++TrimmedIndex)
118             Вызывает TrimmedPropertyPath.AddProperty(KeyPropertyParams.PropertyPath.GetPropertyInfo(TrimmedIndex))
121           Если (CanKeyProperty_Internal(FCanKeyPropertyParams(ObjectToKey->GetClass(), TrimmedPropertyPath), Delegate, Property, PropertyPath))
123             Вызывает KeyableObjects.Add(ObjectToKey)
124             Выходит из ближайшего цикла или switch — break;
132 Если (!KeyableObjects.Num())
134   Завершает вызов без значения
137 Если (Delegate.IsBound() && PropertyPath.GetNumProperties() > 0 && Property != nullptr)
141   Объявляет — FPropertyPath StructPathToKey;
142   Если (PropertyPath.GetNumProperties() < KeyPropertyParams.PropertyPath.GetNumProperties())
144     Записывает в StructPathToKey значение *KeyPropertyParams.PropertyPath.TrimRoot(PropertyPath.GetNumProperties())
148   Объявляет — const bool bShouldActuallyTransact = !GIsTransacting;
149   Объявляет — FScopedTransaction PropertyChangedTransaction(NSLOCTEXT("Sequencer", "PropertyChanged", "Animatable Property Changed"), bShouldActuallyTransact);
151   Объявляет — FPropertyChangedParams Params(KeyableObjects, PropertyPath, StructPathToKey, KeyPropertyParams.KeyMode);
152   Вызывает Delegate.Broadcast(Params)
```

<a id="sym-1093343"></a>

## FSequencerObjectChangeListener::IsObjectValidForListening

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 156 · function

```
bool FSequencerObjectChangeListener::IsObjectValidForListening(UObject * Object) const
```

AST · строки 156–167

```
160 Если (Sequencer.IsValid())
162   Объявляет — TSharedRef<ISequencer> PinnedSequencer = Sequencer.Pin().ToSharedRef();
163   Возвращает (PinnedSequencer->GetFocusedMovieSceneSequence() && PinnedSequencer->GetFocusedMovieSceneSequence()->CanAnimateObject(*Object))
166 Возвращает false
```

<a id="sym-1093344"></a>

## FSequencerObjectChangeListener::GetOnAnimatablePropertyChanged

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 169 · function

```
FOnAnimatablePropertyChanged & FSequencerObjectChangeListener::GetOnAnimatablePropertyChanged(FAnimatedPropertyKey PropertyKey)
```

Возвращает результат PropertyChangedEventMap.FindOrAdd с аргументами  PropertyKey . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 169–172

```
171 Возвращает PropertyChangedEventMap.FindOrAdd( PropertyKey )
```

<a id="sym-1093345"></a>

## FSequencerObjectChangeListener::GetOnAnimatablePropertyChanged

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 174 · function

```
FOnAnimatablePropertyChanged & FSequencerObjectChangeListener::GetOnAnimatablePropertyChanged(const FProperty * Property)
```

Возвращает результат PropertyPathChangedEventMap.FindOrAdd с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 174–177

```
176 Возвращает PropertyPathChangedEventMap.FindOrAdd(Property)
```

<a id="sym-1093346"></a>

## FSequencerObjectChangeListener::GetOnPropagateObjectChanges

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 179 · function

```
FOnPropagateObjectChanges & FSequencerObjectChangeListener::GetOnPropagateObjectChanges()
```

Границы Ctags · строки 179–182

```
181 Возвращает OnPropagateObjectChanges
```

<a id="sym-1093347"></a>

## FSequencerObjectChangeListener::GetOnAnyPropertyChanged

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 184 · function

```
FOnObjectPropertyChanged & FSequencerObjectChangeListener::GetOnAnyPropertyChanged(UObject & Object)
```

Возвращает результат ObjectToPropertyChangedEvent.FindOrAdd с аргументами &Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 184–187

```
186 Возвращает ObjectToPropertyChangedEvent.FindOrAdd(&Object)
```

<a id="sym-1093348"></a>

## FSequencerObjectChangeListener::AddFindPropertyChangedHandler

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 189 · function

```
void FSequencerObjectChangeListener::AddFindPropertyChangedHandler(FFindAnimatablePropertyChangedHandler && Handler)
```

AST · строки 189–192

```
191 Вызывает FindPropertyChangedHandlers.Emplace(MoveTemp(Handler))
```

<a id="sym-1093349"></a>

## FSequencerObjectChangeListener::ReportObjectDestroyed

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 194 · function

```
void FSequencerObjectChangeListener::ReportObjectDestroyed(UObject & Object)
```

Передаёт управление ObjectToPropertyChangedEvent.Remove с аргументами &Object. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает ObjectToPropertyChangedEvent.Remove(&Object)
```

<a id="sym-1093350"></a>

## GetFunctionName

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 199 · function

```
FName GetFunctionName(FAnimatedPropertyKey PropertyKey,const FString & InPropertyVarName)
```

AST · строки 199–217

```
201 Объявляет — FString PropertyVarName = InPropertyVarName;
205 Если (PropertyKey.PropertyTypeName == "BoolProperty")
207   Вызывает PropertyVarName.RemoveFromStart("b", ESearchCase::CaseSensitive)
210 Объявляет — static const FString Set(TEXT("Set"));
212 Объявляет — const FString FunctionString = Set + PropertyVarName;
214 Объявляет — FName FunctionName = FName(*FunctionString);
216 Возвращает FunctionName
```

<a id="sym-1093351"></a>

## IsHiddenFunction

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 219 · function

```
bool IsHiddenFunction(const UStruct & PropertyStructure,FAnimatedPropertyKey PropertyKey,const FString & InPropertyVarName)
```

AST · строки 219–232

```
221 Объявляет — FName FunctionName = GetFunctionName(PropertyKey, InPropertyVarName);
223 Объявляет — static const FName HideFunctionsName(TEXT("HideFunctions"));
224 Объявляет — bool bIsHiddenFunction = false;
225 Объявляет — TArray<FString> HideFunctions;
226 Если (const UClass* Class = Cast<const UClass>(&PropertyStructure))
228   Вызывает Class->GetHideFunctions(HideFunctions)
231 Возвращает HideFunctions.Contains(FunctionName.ToString())
```

<a id="sym-1093352"></a>

## FSequencerObjectChangeListener::FindPropertySetter

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 234 · function

```
TOptional<FOnAnimatablePropertyChanged> FSequencerObjectChangeListener::FindPropertySetter(const UStruct & PropertyStructure,FAnimatedPropertyKey PropertyKey,const FProperty & Property) const
```

AST · строки 234–332

```
236 Объявляет — using namespace UE::MovieScene;
238 Объявляет — const FArrayProperty* ArrayOwner = Property.GetTypedOwner<FArrayProperty>();
239 Объявляет — const FProperty* PropertyOrContainer = ArrayOwner ? ArrayOwner : &Property;
243 Объявляет — const bool bCanApplyFunction = PropertyOrContainer == &Property;
246 Если (const FOnAnimatablePropertyChanged* DelegatePtr = PropertyPathChangedEventMap.Find(&Property))
248   Возвращает *DelegatePtr
252 Объявляет — TOptional<FOnAnimatablePropertyChanged> Result;
253 Если (const FOnAnimatablePropertyChanged* DelegatePtr = PropertyChangedEventMap.Find(PropertyKey))
255   Записывает в Result значение *DelegatePtr
257 Иначе
257   Перебор — for (const FFindAnimatablePropertyChangedHandler& FindHandler : FindPropertyChangedHandlers)
259     Объявляет — FOnAnimatablePropertyChanged PropertyChanged = FindHandler.Execute(&Property);
260     Если (PropertyChanged.IsBound())
262       Записывает в Result значение MoveTemp(PropertyChanged)
263       Выходит из ближайшего цикла или switch — break;
267 Если (Result.IsSet())
270   Объявляет — const bool bHiddenFunction = bCanApplyFunction && IsHiddenFunction(PropertyStructure, FAnimatedPropertyKey::FromProperty(&Property), Property.GetName());
271   Если (bHiddenFunction)
273     Возвращает {}
276   Выбор ветви — switch (GetPropertyAccessibility(*PropertyOrContainer))
278     Ветка EPropertyAccessibility::Inaccessible
279       Возвращает {}
280     Ветка EPropertyAccessibility::ExplicitlyAccessible
281       Возвращает Result
282     Ветка EPropertyAccessibility::Unknown
283       Выходит из ближайшего цикла или switch — break;
286   Если (bCanApplyFunction)
289     Если (IsHiddenFunction(PropertyStructure, FAnimatedPropertyKey::FromProperty(&Property), Property.GetName()))
291       Возвращает {}
295     Если (Property.HasSetter())
297       Возвращает Result
301     Если (const UClass* Class = Cast<const UClass>(&PropertyStructure))
303       Объявляет — static const FString Set(TEXT("Set"));
304       Объявляет — static const FName DeprecatedFunctionName(TEXT("DeprecatedFunction"));
306       Объявляет — FString PropertyVarName = PropertyOrContainer->GetName();
310       Если (PropertyKey.PropertyTypeName == "BoolProperty")
312         Вызывает PropertyVarName.RemoveFromStart("b", ESearchCase::CaseSensitive)
315       Объявляет — FName FunctionName = FName(*(Set + PropertyVarName));
316       Объявляет — UFunction* Function = Class->FindFunctionByName(FunctionName);
319       Объявляет — const bool bEditable = Property.HasAnyPropertyFlags(CPF_Edit) && !Property.HasAnyPropertyFlags(CPF_DisableEditOnInstance);
320       Объявляет — const bool bFoundValidFunction = Function && !Function->HasMetaData(DeprecatedFunctionName);
323       Если (bFoundValidFunction && bEditable)
325         Возвращает Result
331 Возвращает {}
```

<a id="sym-1093353"></a>

## FSequencerObjectChangeListener::CanKeyProperty

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 334 · function

```
bool FSequencerObjectChangeListener::CanKeyProperty(FCanKeyPropertyParams CanKeyPropertyParams) const
```

AST · строки 334–340

```
336 Объявляет — FOnAnimatablePropertyChanged Delegate;
337 Объявляет — const FProperty* Property = nullptr;
338 Объявляет — FPropertyPath PropertyPath;
339 Возвращает CanKeyProperty_Internal(CanKeyPropertyParams, Delegate, Property, PropertyPath)
```

<a id="sym-1093354"></a>

## FSequencerObjectChangeListener::CanKeyProperty

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 342 · function

```
bool FSequencerObjectChangeListener::CanKeyProperty(FCanKeyPropertyParams KeyPropertyParams,FPropertyPath & OutPropertyPath) const
```

AST · строки 342–347

```
344 Объявляет — const FProperty* Property = nullptr;
345 Объявляет — FOnAnimatablePropertyChanged Delegate;
346 Возвращает CanKeyProperty_Internal(KeyPropertyParams, Delegate, Property, OutPropertyPath)
```

<a id="sym-1093355"></a>

## FSequencerObjectChangeListener::CanKeyProperty_Internal

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 349 · function

```
bool FSequencerObjectChangeListener::CanKeyProperty_Internal(FCanKeyPropertyParams CanKeyPropertyParams,FOnAnimatablePropertyChanged & InOutDelegate,const FProperty * & InOutProperty,FPropertyPath & InOutPropertyPath) const
```

AST · строки 349–468

```
351 Объявляет — using namespace UE::MovieScene;
353 Если (CanKeyPropertyParams.PropertyPath.GetNumProperties() == 0)
355   Возвращает false
359 Записывает в InOutPropertyPath значение FPropertyPath()
360 Цикл — for (int32 Index = 0; Index < CanKeyPropertyParams.PropertyPath.GetNumProperties(); ++Index)
362   Объявляет — const FPropertyInfo& PropertyInfo = CanKeyPropertyParams.PropertyPath.GetPropertyInfo(Index);
365   Вызывает InOutPropertyPath.AddProperty(PropertyInfo)
367   Объявляет — const FProperty* Property = CanKeyPropertyParams.PropertyPath.GetPropertyInfo(Index).Property.Get();
368   Если (Property)
370     Если (Property->IsA<FArrayProperty>())
372       Переходит к следующей итерации — continue;
375     Объявляет — const UStruct* PropertyOwner = CanKeyPropertyParams.FindPropertyOwner(Property);
376     Если (!PropertyOwner)
378       Переходит к следующей итерации — continue;
381     Если (!FPropertyEditorPermissionList::Get().DoesPropertyPassFilter(PropertyOwner, Property->GetFName()))
383       Переходит к следующей итерации — continue;
386     Объявляет — const UStruct* PropertyContainer = CanKeyPropertyParams.FindPropertyContainer(Property);
387     Если (!PropertyContainer)
389       Переходит к следующей итерации — continue;
392     Объявляет — FAnimatedPropertyKey PropertyKey = FAnimatedPropertyKey::FromProperty(Property);
395     Если (UE::MovieScene::GlobalCustomAccessorExists(CanKeyPropertyParams.ObjectClass, InOutPropertyPath.ToString(TEXT("."))))
397       Если (const FOnAnimatablePropertyChanged* DelegatePtr = PropertyPathChangedEventMap.Find(Property))
399         Записывает в InOutProperty значение Property
400         Записывает в InOutDelegate значение *DelegatePtr
401         Возвращает true
403       Если (const FOnAnimatablePropertyChanged* DelegatePtr = PropertyChangedEventMap.Find(PropertyKey))
405         Записывает в InOutProperty значение Property
406         Записывает в InOutDelegate значение *DelegatePtr
407         Возвращает true
409       Перебор — for (const FFindAnimatablePropertyChangedHandler& FindHandler : FindPropertyChangedHandlers)
411         Объявляет — FOnAnimatablePropertyChanged PropertyChanged = FindHandler.Execute(Property);
412         Если (PropertyChanged.IsBound())
414           Записывает в InOutProperty значение Property
415           Записывает в InOutDelegate значение MoveTemp(PropertyChanged)
416           Возвращает true
422     Если (TOptional<FOnAnimatablePropertyChanged> Delegate = FindPropertySetter(*PropertyContainer, PropertyKey, *Property))
424       Записывает в InOutProperty значение Property
425       Записывает в InOutDelegate значение MoveTemp(Delegate.GetValue())
426       Возвращает true
429     Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property);
432     Объявляет — FFieldClass* PropertyType = Property->GetClass();
433     Цикл с условием — while (PropertyType && PropertyType != FProperty::StaticClass())
435       Объявляет — FAnimatedPropertyKey Key = FAnimatedPropertyKey::FromPropertyTypeName(PropertyType->GetFName());
438       Объявляет — UClass* ClassType = (ObjectProperty && ObjectProperty->PropertyClass) ? ObjectProperty->PropertyClass->GetSuperClass() : nullptr;
439       Цикл с условием — while (ClassType)
441         Записывает в Key.ObjectTypeName значение ClassType->GetFName()
443         Если (TOptional<FOnAnimatablePropertyChanged> Delegate = FindPropertySetter(*PropertyContainer, Key, *Property))
445           Записывает в InOutProperty значение Property
446           Записывает в InOutDelegate значение MoveTemp(Delegate.GetValue())
447           Возвращает true
450         Записывает в ClassType значение ClassType->GetSuperClass()
453       Записывает в Key.ObjectTypeName значение NAME_None
454       Если (TOptional<FOnAnimatablePropertyChanged> Delegate = FindPropertySetter(*PropertyContainer, Key, *Property))
456         Записывает в InOutProperty значение Property
457         Записывает в InOutDelegate значение MoveTemp(Delegate.GetValue())
458         Возвращает true
462       Записывает в PropertyType значение PropertyType->GetSuperClass()
467 Возвращает false
```

<a id="sym-1093356"></a>

## FSequencerObjectChangeListener::KeyProperty

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 470 · function

```
void FSequencerObjectChangeListener::KeyProperty(FKeyPropertyParams KeyPropertyParams) const
```

Передаёт управление BroadcastPropertyChanged с аргументами KeyPropertyParams. Сам вызов записан как отдельная инструкция.

AST · строки 470–473

```
472 Вызывает BroadcastPropertyChanged(KeyPropertyParams)
```

<a id="sym-1093357"></a>

## FSequencerObjectChangeListener::OnObjectPreEditChange

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 475 · function

```
void FSequencerObjectChangeListener::OnObjectPreEditChange(UObject * Object,const FEditPropertyChain & PropertyChain)
```

AST · строки 475–535

```
477 Если (Sequencer.IsValid() && !Sequencer.Pin()->IsAllowedToChange())
479   Завершает вызов без значения
483 Если ( Sequencer.IsValid() && !Object->HasAnyFlags(RF_ClassDefaultObject) && PropertyChain.GetActiveMemberNode() )
486   Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
489   Если ( IsObjectValidForListening(Object) && Object->GetClass()->HasProperty(PropertyChain.GetActiveMemberNode()->GetValue()) )
491     Объявляет — TSharedPtr<IPropertyChangeListener> PropertyChangeListener = ActivePropertyChangeListeners.FindRef( Object );
493     Если ( !PropertyChangeListener.IsValid() )
495       Записывает в PropertyChangeListener значение PropertyEditor.CreatePropertyChangeListener()
497       Вызывает ActivePropertyChangeListeners.Add( Object, PropertyChangeListener )
499       Вызывает PropertyChangeListener->GetOnPropertyChangedDelegate().AddRaw( this, &FSequencerObjectChangeListener::OnPropertyChanged )
501       Объявляет — FPropertyListenerSettings Settings;
503       Записывает в Settings.bIgnoreArrayProperties значение true
504       Записывает в Settings.bIgnoreObjectProperties значение false
506       Записывает в Settings.RequiredPropertyFlags значение 0
508       Записывает в Settings.DisallowedPropertyFlags значение CPF_EditConst
510       Вызывает PropertyChangeListener->SetObject( *Object, Settings )
517 Объявляет — TArray<FPropertyInfo, TInlineAllocator<16>> ReversePropertyPath;
518 Объявляет — FEditPropertyChain::TDoubleLinkedListNode* ActiveNode = PropertyChain.GetActiveNode();
519 Цикл с условием — while (ActiveNode && ActiveNode->GetValue())
521   Вызывает ReversePropertyPath.Add(FPropertyInfo(ActiveNode->GetValue()))
522   Записывает в ActiveNode значение ActiveNode->GetPrevNode()
525 Объявляет — FPropertyPath PropertyPath;
526 Цикл — for (int32 Index = ReversePropertyPath.Num() - 1; Index >= 0; --Index)
528   Вызывает PropertyPath.AddProperty(ReversePropertyPath[Index])
531 Объявляет — TArray<UObject*> Objects;
532 Вызывает Objects.Add(Object)
534 Вызывает BroadcastPropertyChanged(FKeyPropertyParams(Objects, PropertyPath, ESequencerKeyMode::AutoKey))
```

<a id="sym-1093358"></a>

## FSequencerObjectChangeListener::OnObjectPostEditChange

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 537 · function

```
void FSequencerObjectChangeListener::OnObjectPostEditChange(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 537–571

```
539 Если ( Object )
541   Объявляет — bool bIsObjectValid = IsObjectValidForListening( Object );
543   Объявляет — bool bShouldPropagateChanges = bIsObjectValid;
546   Если ( Sequencer.IsValid() && bIsObjectValid && !Object->HasAnyFlags(RF_ClassDefaultObject) )
548     Объявляет — TSharedPtr< IPropertyChangeListener > Listener;
549     Вызывает ActivePropertyChangeListeners.RemoveAndCopyValue( Object, Listener )
551     Если ( Listener.IsValid() )
553       Вызывает check( Listener.IsUnique() )
556       Объявляет — const bool bRecacheNewValues = false;
558       Объявляет — const bool bFoundChanges = Listener->ScanForChanges( bRecacheNewValues );
562       Записывает в bShouldPropagateChanges значение !bFoundChanges
566   Если ( bShouldPropagateChanges )
568     Вызывает OnPropagateObjectChanges.Broadcast( Object )
```

<a id="sym-1093359"></a>

## FSequencerObjectChangeListener::OnActorPostEditMove

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 574 · function

```
void FSequencerObjectChangeListener::OnActorPostEditMove(AActor * Actor)
```

AST · строки 574–580

```
578 Объявляет — FPropertyChangedEvent PropertyChangedEvent(nullptr);
579 Вызывает OnObjectPostEditChange( Actor, PropertyChangedEvent )
```

<a id="sym-1093360"></a>

## FSequencerObjectChangeListener::TriggerAllPropertiesChanged

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.cpp, строка 582 · function

```
void FSequencerObjectChangeListener::TriggerAllPropertiesChanged(UObject * Object)
```

AST · строки 582–623

```
584 Если ( Object )
588   Объявляет — bool bObjectIsActor = Object->IsA( AActor::StaticClass() );
592   Объявляет — bool bShouldPropagateChanges = bObjectIsActor;
595   Если ( Sequencer.IsValid() && bObjectIsActor && !Object->HasAnyFlags(RF_ClassDefaultObject) )
597     Объявляет — TSharedPtr<IPropertyChangeListener> PropertyChangeListener = ActivePropertyChangeListeners.FindRef( Object );
599     Если ( !PropertyChangeListener.IsValid() )
602       Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
604       Записывает в PropertyChangeListener значение PropertyEditor.CreatePropertyChangeListener()
606       Вызывает PropertyChangeListener->GetOnPropertyChangedDelegate().AddRaw( this, &FSequencerObjectChangeListener::OnPropertyChanged )
608       Объявляет — FPropertyListenerSettings Settings;
610       Записывает в Settings.bIgnoreArrayProperties значение true
611       Записывает в Settings.bIgnoreObjectProperties значение true
613       Записывает в Settings.RequiredPropertyFlags значение 0
615       Записывает в Settings.DisallowedPropertyFlags значение CPF_EditConst
617       Вызывает PropertyChangeListener->SetObject( *Object, Settings )
620     Вызывает PropertyChangeListener->TriggerAllPropertiesChangedDelegate()
```

<a id="sym-1093361"></a>

## FSequencerObjectChangeListener::FSequencerObjectChangeListener

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 24 · prototype

```
FSequencerObjectChangeListener::FSequencerObjectChangeListener(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093339)

<a id="sym-1093362"></a>

## FSequencerObjectChangeListener::~FSequencerObjectChangeListener

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 25 · prototype

```
FSequencerObjectChangeListener::~FSequencerObjectChangeListener()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093340)

<a id="sym-1093363"></a>

## FSequencerObjectChangeListener::GetOnAnimatablePropertyChanged

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 28 · prototype

```
FOnAnimatablePropertyChanged & FSequencerObjectChangeListener::GetOnAnimatablePropertyChanged(FAnimatedPropertyKey PropertyKey)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093344)

Комментарий исходника

```
ISequencerObjectChangeListener interface
```

<a id="sym-1093364"></a>

## FSequencerObjectChangeListener::GetOnAnimatablePropertyChanged

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 29 · prototype

```
FOnAnimatablePropertyChanged & FSequencerObjectChangeListener::GetOnAnimatablePropertyChanged(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093345)

<a id="sym-1093365"></a>

## FSequencerObjectChangeListener::GetOnPropagateObjectChanges

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 30 · prototype

```
FOnPropagateObjectChanges & FSequencerObjectChangeListener::GetOnPropagateObjectChanges()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093346)

<a id="sym-1093366"></a>

## FSequencerObjectChangeListener::GetOnAnyPropertyChanged

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 31 · prototype

```
FOnObjectPropertyChanged & FSequencerObjectChangeListener::GetOnAnyPropertyChanged(UObject & Object)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093347)

<a id="sym-1093367"></a>

## FSequencerObjectChangeListener::AddFindPropertyChangedHandler

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 32 · prototype

```
void FSequencerObjectChangeListener::AddFindPropertyChangedHandler(FFindAnimatablePropertyChangedHandler && Handler)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093348)

<a id="sym-1093368"></a>

## FSequencerObjectChangeListener::ReportObjectDestroyed

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 33 · prototype

```
void FSequencerObjectChangeListener::ReportObjectDestroyed(UObject & Object)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093349)

<a id="sym-1093369"></a>

## FSequencerObjectChangeListener::CanKeyProperty

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 35 · prototype

```
bool FSequencerObjectChangeListener::CanKeyProperty(FCanKeyPropertyParams KeyPropertyParams) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093353)

<a id="sym-1093370"></a>

## FSequencerObjectChangeListener::CanKeyProperty

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 36 · prototype

```
bool FSequencerObjectChangeListener::CanKeyProperty(FCanKeyPropertyParams KeyPropertyParams,FPropertyPath & OutPropertyPath) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093354)

<a id="sym-1093371"></a>

## FSequencerObjectChangeListener::KeyProperty

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 37 · prototype

```
void FSequencerObjectChangeListener::KeyProperty(FKeyPropertyParams KeyPropertyParams) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093356)

<a id="sym-1093372"></a>

## FSequencerObjectChangeListener::TriggerAllPropertiesChanged

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 38 · prototype

```
void FSequencerObjectChangeListener::TriggerAllPropertiesChanged(UObject * Object)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093360)

<a id="sym-1093373"></a>

## FSequencerObjectChangeListener::OnObjectPreEditChange

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 47 · prototype

```
void FSequencerObjectChangeListener::OnObjectPreEditChange(UObject * Object,const FEditPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093357)

Комментарий исходника

```
Called when PreEditChange is called on an object

@param Object	The object that PreEditChange was called on
@param Property	The property that is about to change
```

<a id="sym-1093374"></a>

## FSequencerObjectChangeListener::OnObjectPostEditChange

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 54 · prototype

```
void FSequencerObjectChangeListener::OnObjectPostEditChange(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093358)

Комментарий исходника

```
Called when PostEditChange is called on an object

@param Object	The object that PostEditChange was called on
```

<a id="sym-1093375"></a>

## FSequencerObjectChangeListener::OnActorPostEditMove

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 61 · prototype

```
void FSequencerObjectChangeListener::OnActorPostEditMove(AActor * Actor)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093359)

Комментарий исходника

```
Called after an actor is moved (PostEditMove)

@param Actor The actor that PostEditMove was called on
```

<a id="sym-1093376"></a>

## FSequencerObjectChangeListener::OnPropertyChanged

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 68 · prototype

```
void FSequencerObjectChangeListener::OnPropertyChanged(const TArray<UObject * > & ChangedObjects,const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093341)

Комментарий исходника

```
Called when a property changes on an object that is being observed

@param Object	The object that PostEditChange was called on
```

<a id="sym-1093377"></a>

## FSequencerObjectChangeListener::BroadcastPropertyChanged

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 71 · prototype

```
void FSequencerObjectChangeListener::BroadcastPropertyChanged(FKeyPropertyParams KeyPropertyParams) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093342)

Комментарий исходника

```
Broadcasts the property change callback to the appropriate listeners.
```

<a id="sym-1093378"></a>

## FSequencerObjectChangeListener::IsObjectValidForListening

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 76 · prototype

```
bool FSequencerObjectChangeListener::IsObjectValidForListening(UObject * Object) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093343)

Комментарий исходника

```
@return True if an object is valid for listening to property changes
```

<a id="sym-1093379"></a>

## FSequencerObjectChangeListener::FindPropertySetter

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 79 · prototype

```
TOptional<FOnAnimatablePropertyChanged> FSequencerObjectChangeListener::FindPropertySetter(const UStruct & PropertyStructure,FAnimatedPropertyKey PropertyKey,const FProperty & Property) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093352)

Комментарий исходника

```
@return A valid delegate if property a setter could be found for a property on a class
```

<a id="sym-1093380"></a>

## FSequencerObjectChangeListener::CanKeyProperty_Internal

Source/Editor/Sequencer/Private/SequencerObjectChangeListener.h, строка 90 · prototype

```
bool FSequencerObjectChangeListener::CanKeyProperty_Internal(FCanKeyPropertyParams KeyPropertyParams,FOnAnimatablePropertyChanged & InOutDelegate,const FProperty * & InOutProperty,FPropertyPath & InOutPropertyPath) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093355)

Комментарий исходника

```
Internal implementation of CanKeyProperty that allows us to also retrieve a delegate that can be used to broadcast keyable properties.
This traverses the property path until it finds the first property that we can key.
@param	KeyPropertyParams	Parameters describing what to key
@param	InOutDelegate		Delegate to call to key a property (if any)
@param	InOutProperty		The property that we will actually key
@param	InOutPropertyPath	The property path of the proepty we will actually key
@return true if we can key the property
```

<a id="sym-1093381"></a>

## UE::Sequencer::FSequencerOutlinerDragDropOp::New

Source/Editor/Sequencer/Private/SequencerOutlinerItemDragDropOp.cpp, строка 25 · function

```
TSharedRef<FSequencerOutlinerDragDropOp> UE::Sequencer::FSequencerOutlinerDragDropOp::New(TArray<TWeakViewModelPtr<IOutlinerExtension>> && InDraggedNodes,FText InDefaultText,const FSlateBrush * InDefaultIcon)
```

AST · строки 25–35

```
27 Объявляет — TSharedRef<FSequencerOutlinerDragDropOp> NewOp = MakeShared<FSequencerOutlinerDragDropOp>();
29 Записывает в NewOp->WeakViewModels значение MoveTemp(InDraggedNodes)
30 Записывает в NewOp->DefaultHoverText значение NewOp->CurrentHoverText = InDefaultText
31 Записывает в NewOp->DefaultHoverIcon значение NewOp->CurrentIconBrush = InDefaultIcon
33 Вызывает NewOp->Construct()
34 Возвращает NewOp
```

<a id="sym-1093382"></a>

## UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedBindings

Source/Editor/Sequencer/Private/SequencerOutlinerItemDragDropOp.cpp, строка 37 · function

```
TArray<MovieScene::FFixedObjectBindingID> UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedBindings() const
```

AST · строки 37–45

```
39 Возвращает GetDraggedBindingsImpl( [](const TWeakViewModelPtr<IOutlinerExtension>&) { return true; } )
```

<a id="sym-1093383"></a>

## UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedBindings::__anona5c747ce0102

Source/Editor/Sequencer/Private/SequencerOutlinerItemDragDropOp.cpp, строка 41 · function

```
UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedBindings::__anona5c747ce0102(const TWeakViewModelPtr<IOutlinerExtension>&)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — []
42 Возвращает true
```

<a id="sym-1093384"></a>

## UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedRebindableBindings

Source/Editor/Sequencer/Private/SequencerOutlinerItemDragDropOp.cpp, строка 47 · function

```
TArray<MovieScene::FFixedObjectBindingID> UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedRebindableBindings() const
```

AST · строки 47–56

```
49 Возвращает GetDraggedBindingsImpl( [](const TWeakViewModelPtr<IOutlinerExtension>& WeakModel) { TViewModelPtr<FObjectBindingModel> Object = WeakModel.ImplicitPin(); return Object && Object->SupportsRebinding(); } )
```

<a id="sym-1093385"></a>

## UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedRebindableBindings::__anona5c747ce0202

Source/Editor/Sequencer/Private/SequencerOutlinerItemDragDropOp.cpp, строка 51 · function

```
UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedRebindableBindings::__anona5c747ce0202(const TWeakViewModelPtr<IOutlinerExtension>& WeakModel)
```

Лямбда AST · строки 51–54

```
50 Захват лямбды — []
52 Объявляет — TViewModelPtr<FObjectBindingModel> Object = WeakModel.ImplicitPin();
53 Возвращает Object && Object->SupportsRebinding()
```

<a id="sym-1093386"></a>

## UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedBindingsImpl

Source/Editor/Sequencer/Private/SequencerOutlinerItemDragDropOp.cpp, строка 58 · function

```
TArray<MovieScene::FFixedObjectBindingID> UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedBindingsImpl(TFunctionRef<bool (const TWeakViewModelPtr<IOutlinerExtension> &)> InFilter) const
```

AST · строки 58–82

```
60 Объявляет — using namespace MovieScene;
62 Объявляет — TArray<FFixedObjectBindingID> Bindings;
64 Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& WeakModel : GetDraggedViewModels())
66   Объявляет — TViewModelPtr<IObjectBindingExtension> ObjectBinding = WeakModel.ImplicitPin();
67   Если (!ObjectBinding || !InFilter(WeakModel))
69     Переходит к следующей итерации — continue;
72   Объявляет — FGuid ObjectBindingID = ObjectBinding->GetObjectGuid();
73   Объявляет — TViewModelPtr<FSequenceModel> Sequence = WeakModel.Pin().AsModel()->FindAncestorOfType<FSequenceModel>();
75   Если (Sequence && ObjectBindingID.IsValid())
77     Вызывает Bindings.Emplace(MovieScene::FFixedObjectBindingID(ObjectBindingID, Sequence->GetSequenceID()))
81 Возвращает Bindings
```

<a id="sym-1093387"></a>

## UE::Sequencer::FSequencerOutlinerDragDropOp::HoverTargetChanged

Source/Editor/Sequencer/Private/SequencerOutlinerItemDragDropOp.cpp, строка 84 · function

```
void UE::Sequencer::FSequencerOutlinerDragDropOp::HoverTargetChanged()
```

AST · строки 84–95

```
86 Если (GetHoveredGraph() && GetDraggedBindings().Num() > 0)
88   Записывает в CurrentHoverText значение LOCTEXT("CreateNode", "Add binding ID to graph")
89   Записывает в CurrentIconBrush значение FAppStyle::GetBrush( TEXT( "Graph.ConnectorFeedback.NewNode" ) )
91 Иначе
93   Вызывает ResetToDefaultToolTip()
```

<a id="sym-1093388"></a>

## UE::Sequencer::FSequencerOutlinerDragDropOp::DroppedOnPanel

Source/Editor/Sequencer/Private/SequencerOutlinerItemDragDropOp.cpp, строка 97 · function

```
FReply UE::Sequencer::FSequencerOutlinerDragDropOp::DroppedOnPanel(const TSharedRef<class SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

AST · строки 97–135

```
99 Объявляет — using namespace MovieScene;
101 Объявляет — const UEdGraphSchema* Schema = Graph.GetSchema();
102 Если (Schema)
104   Объявляет — UK2Node_GetSequenceBinding* Template = NewObject<UK2Node_GetSequenceBinding>(GetTransientPackage());
106   Объявляет — FEdGraphSchemaAction_NewNode Action;
107   Записывает в Action.NodeTemplate значение Template
109   Объявляет — FVector2f AddGraphPosition = GraphPosition;
110   Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& WeakModel : GetDraggedViewModels())
112     Объявляет — FViewModelPtr Model = WeakModel.Pin();
113     Объявляет — TViewModelPtr<FObjectBindingModel> ObjectBinding = Model.ImplicitCast();
114     Если (!ObjectBinding || !ObjectBinding->SupportsRebinding())
116       Переходит к следующей итерации — continue;
119     Объявляет — TViewModelPtr<FSequenceModel> SequenceModel = Model->FindAncestorOfType<FSequenceModel>();
120     Если (SequenceModel)
123       Вызывает Template->SetSequence(SequenceModel->GetSequencer()->GetRootMovieSceneSequence())
124       Записывает в Template->Binding значение FFixedObjectBindingID(ObjectBinding->GetObjectGuid(), SequenceModel->GetSequenceID())
125       Объявляет — UEdGraphNode* NewNode = Action.PerformAction(&Graph, GetHoveredPin(), FDeprecateSlateVector2D(AddGraphPosition), false);
127       Объявляет — int32 Offset = FMath::Max(NewNode->NodeHeight, 100);
128       Обновляет Offset операцией += с Offset % 16
129       Обновляет AddGraphPosition.Y операцией += с Offset
134 Возвращает FReply::Handled()
```

<a id="sym-1093389"></a>

## UE::Sequencer::FSequencerOutlinerDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Sequencer/Private/SequencerOutlinerItemDragDropOp.h, строка 26 · prototype

```
UE::Sequencer::FSequencerOutlinerDragDropOp::DRAG_DROP_OPERATOR_TYPE(FSequencerOutlinerDragDropOp,FSequencerObjectBindingDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1093390"></a>

## UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedBindings

Source/Editor/Sequencer/Private/SequencerOutlinerItemDragDropOp.h, строка 36 · prototype

```
TArray<MovieScene::FFixedObjectBindingID> UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedBindings() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093382)

Комментарий исходника

```
~ FSequencerObjectBindingDragDropOp interface
```

<a id="sym-1093391"></a>

## UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedRebindableBindings

Source/Editor/Sequencer/Private/SequencerOutlinerItemDragDropOp.h, строка 37 · prototype

```
TArray<MovieScene::FFixedObjectBindingID> UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedRebindableBindings() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093384)

<a id="sym-1093392"></a>

## UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedBindingsImpl

Source/Editor/Sequencer/Private/SequencerOutlinerItemDragDropOp.h, строка 39 · prototype

```
TArray<MovieScene::FFixedObjectBindingID> UE::Sequencer::FSequencerOutlinerDragDropOp::GetDraggedBindingsImpl(TFunctionRef<bool (const TWeakViewModelPtr<IOutlinerExtension> &)> InFilter) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093386)

<a id="sym-1093393"></a>

## UE::Sequencer::FSequencerOutlinerDragDropOp::HoverTargetChanged

Source/Editor/Sequencer/Private/SequencerOutlinerItemDragDropOp.h, строка 42 · prototype

```
void UE::Sequencer::FSequencerOutlinerDragDropOp::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093387)

Комментарий исходника

```
~ FGraphEditorDragDropAction interface
```

<a id="sym-1093394"></a>

## UE::Sequencer::FSequencerOutlinerDragDropOp::DroppedOnPanel

Source/Editor/Sequencer/Private/SequencerOutlinerItemDragDropOp.h, строка 43 · prototype

```
FReply UE::Sequencer::FSequencerOutlinerDragDropOp::DroppedOnPanel(const TSharedRef<class SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093388)

<a id="sym-1093395"></a>

## FSequencerPropertyKeyedStatusHandler::FPropertyParameters::FPropertyParameters

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 12 · function

```
FSequencerPropertyKeyedStatusHandler::FPropertyParameters::FPropertyParameters(ISequencer & InSequencer,const IPropertyHandle & ActualProperty)
```

Границы Ctags · строки 12–22

```
16 Записывает в CurrentFrameRange значение TRange<FFrameNumber>(Sequencer.GetLocalTime().Time.FrameNumber)
18 Объявляет — FPropertyPath PropertyPath = SequencerHelpers::PropertyHandleToPropertyPath(ActualProperty);
19 Записывает в TrackPropertyName значение FindTrackPropertyName(PropertyPath)
20 Записывает в SubPropertyPath значение BuildSubPropertyPath()
21 Записывает в TrackPropertyStructName значение FindTrackPropertyStructName(PropertyPath)
```

<a id="sym-1093396"></a>

## FSequencerPropertyKeyedStatusHandler::FPropertyParameters::FindTrackPropertyName

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 24 · function

```
FString FSequencerPropertyKeyedStatusHandler::FPropertyParameters::FindTrackPropertyName(FPropertyPath & InOutPropertyPath) const
```

Границы Ctags · строки 24–29

```
26 Объявляет — const UClass* ObjectClass = ActualProperty.GetOuterBaseClass();
27 Вызывает Sequencer.GetObjectChangeListener().CanKeyProperty(FCanKeyPropertyParams(ObjectClass, InOutPropertyPath), InOutPropertyPath)
28 Возвращает InOutPropertyPath.ToString(TEXT("."))
```

<a id="sym-1093397"></a>

## FSequencerPropertyKeyedStatusHandler::FPropertyParameters::FindTrackPropertyStructName

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 31 · function

```
FName FSequencerPropertyKeyedStatusHandler::FPropertyParameters::FindTrackPropertyStructName(const FPropertyPath & PropertyPath)
```

Границы Ctags · строки 31–42

```
33 Если (PropertyPath.GetNumProperties() > 0)
35   Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(PropertyPath.GetLeafMostProperty().Property.Get());
36   Если (StructProperty && StructProperty->Struct)
38     Возвращает StructProperty->Struct->GetFName()
41 Возвращает NAME_None
```

<a id="sym-1093398"></a>

## FSequencerPropertyKeyedStatusHandler::FPropertyParameters::BuildSubPropertyPath

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 44 · function

```
FName FSequencerPropertyKeyedStatusHandler::FPropertyParameters::BuildSubPropertyPath() const
```

Границы Ctags · строки 44–61

```
48 Объявляет — FString PropertyPath = FString(ActualProperty.GetPropertyPath()).Replace(TEXT("->"), TEXT("."));
50 Объявляет — int32 Index = PropertyPath.Find(TrackPropertyName);
51 Если (Index != INDEX_NONE)
57   Вызывает PropertyPath.RightChopInline(Index + TrackPropertyName.Len() + 1, EAllowShrinking::No)
60 Возвращает *PropertyPath
```

<a id="sym-1093399"></a>

## FSequencerPropertyKeyedStatusHandler::FSequencerPropertyKeyedStatusHandler

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 63 · function

```
FSequencerPropertyKeyedStatusHandler::FSequencerPropertyKeyedStatusHandler(TSharedRef<ISequencer> InSequencer)
```

AST · строки 63–71

```
64 Инициализирует — : SequencerWeak(InSequencer)
66 Вызывает InSequencer->OnMovieSceneDataChanged().AddRaw(this, &FSequencerPropertyKeyedStatusHandler::OnMovieSceneDataChanged)
67 Вызывает InSequencer->OnGlobalTimeChanged().AddRaw(this, &FSequencerPropertyKeyedStatusHandler::OnGlobalTimeChanged)
68 Вызывает InSequencer->OnEndScrubbingEvent().AddRaw(this, &FSequencerPropertyKeyedStatusHandler::ResetCachedData)
69 Вызывает InSequencer->OnChannelChangedWithTime().AddRaw(this, &FSequencerPropertyKeyedStatusHandler::OnChannelChanged)
70 Вызывает InSequencer->OnStopEvent().AddRaw(this, &FSequencerPropertyKeyedStatusHandler::ResetCachedData)
```

<a id="sym-1093400"></a>

## FSequencerPropertyKeyedStatusHandler::~FSequencerPropertyKeyedStatusHandler

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 73 · function

```
FSequencerPropertyKeyedStatusHandler::~FSequencerPropertyKeyedStatusHandler()
```

AST · строки 73–83

```
75 Если (TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin())
77   Вызывает Sequencer->OnMovieSceneDataChanged().RemoveAll(this)
78   Вызывает Sequencer->OnGlobalTimeChanged().RemoveAll(this)
79   Вызывает Sequencer->OnEndScrubbingEvent().RemoveAll(this)
80   Вызывает Sequencer->OnChannelChangedWithTime().RemoveAll(this)
81   Вызывает Sequencer->OnStopEvent().RemoveAll(this)
```

<a id="sym-1093401"></a>

## FSequencerPropertyKeyedStatusHandler::GetPropertyKeyedStatus

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 85 · function

```
EPropertyKeyedStatus FSequencerPropertyKeyedStatusHandler::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

AST · строки 85–106

```
87 Если (const EPropertyKeyedStatus* ExistingKeyedStatus = CachedPropertyKeyedStatusMap.Find(&PropertyHandle))
89   Возвращает *ExistingKeyedStatus
92 Объявляет — EPropertyKeyedStatus KeyedStatus;
94 Объявляет — const FOnGetPropertyKeyedStatus* ExternalHandler = ExternalHandlers.Find(PropertyHandle.GetProperty());
95 Если (ExternalHandler && ExternalHandler->IsBound())
97   Записывает в KeyedStatus значение ExternalHandler->Execute(PropertyHandle)
99 Иначе
101   Записывает в KeyedStatus значение CalculatePropertyKeyedStatus(PropertyHandle)
104 Вызывает CachedPropertyKeyedStatusMap.Add(&PropertyHandle, KeyedStatus)
105 Возвращает KeyedStatus
```

<a id="sym-1093402"></a>

## FSequencerPropertyKeyedStatusHandler::GetExternalHandler

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 108 · function

```
ISequencerPropertyKeyedStatusHandler::FOnGetPropertyKeyedStatus & FSequencerPropertyKeyedStatusHandler::GetExternalHandler(const FProperty * Property)
```

Возвращает результат ExternalHandlers.FindOrAdd с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 108–111

```
110 Возвращает ExternalHandlers.FindOrAdd(Property)
```

<a id="sym-1093403"></a>

## FSequencerPropertyKeyedStatusHandler::ResetCachedData

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 113 · function

```
void FSequencerPropertyKeyedStatusHandler::ResetCachedData()
```

Передаёт управление CachedPropertyKeyedStatusMap.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает CachedPropertyKeyedStatusMap.Reset()
```

<a id="sym-1093404"></a>

## FSequencerPropertyKeyedStatusHandler::OnGlobalTimeChanged

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 118 · function

```
void FSequencerPropertyKeyedStatusHandler::OnGlobalTimeChanged()
```

AST · строки 118–126

```
121 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin();
122 Если (Sequencer.IsValid() && Sequencer->GetPlaybackStatus() != EMovieScenePlayerStatus::Playing)
124   Вызывает ResetCachedData()
```

<a id="sym-1093405"></a>

## FSequencerPropertyKeyedStatusHandler::OnMovieSceneDataChanged

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 128 · function

```
void FSequencerPropertyKeyedStatusHandler::OnMovieSceneDataChanged(EMovieSceneDataChangeType DataChangeType)
```

AST · строки 128–138

```
130 Если (DataChangeType == EMovieSceneDataChangeType::MovieSceneStructureItemAdded || DataChangeType == EMovieSceneDataChangeType::MovieSceneStructureItemRemoved || DataChangeType == EMovieSceneDataChangeType::MovieSceneStructureItemsChanged || DataChangeType == EMovieSceneDataChangeType::ActiveMovieSceneChanged || DataChangeType == EMovieSceneDataChangeType::RefreshAllImmediately)
136   Вызывает ResetCachedData()
```

<a id="sym-1093406"></a>

## FSequencerPropertyKeyedStatusHandler::OnChannelChanged

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 140 · function

```
void FSequencerPropertyKeyedStatusHandler::OnChannelChanged(const TArray<FFrameNumber> &,const FMovieSceneChannelMetaData *,UMovieSceneSection *)
```

Передаёт управление ResetCachedData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает ResetCachedData()
```

<a id="sym-1093407"></a>

## FSequencerPropertyKeyedStatusHandler::CalculatePropertyKeyedStatus

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 145 · function

```
EPropertyKeyedStatus FSequencerPropertyKeyedStatusHandler::CalculatePropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

AST · строки 145–286

```
147 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSequencerPropertyKeyedStatus::CalculatePropertyKeyedStatus)
149 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin();
150 Если (!Sequencer.IsValid())
152   Возвращает EPropertyKeyedStatus::NotKeyed
155 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
156 Если (!Sequence)
158   Возвращает EPropertyKeyedStatus::NotKeyed
161 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
162 Если (!MovieScene)
164   Возвращает EPropertyKeyedStatus::NotKeyed
167 Объявляет — TArray<UObject*> OuterObjects;
168 Вызывает PropertyHandle.GetOuterObjects(OuterObjects)
169 Если (OuterObjects.IsEmpty())
171   Возвращает EPropertyKeyedStatus::NotKeyed
174 Объявляет — const FPropertyParameters Parameters(*Sequencer, PropertyHandle);
176 Объявляет — EPropertyKeyedStatus KeyedStatus = EPropertyKeyedStatus::NotKeyed;
180 Объявляет — TArray<const UMovieScenePropertyTrack*> TracksToCheck;
181 Вызывает TracksToCheck.Reserve(OuterObjects.Num())
183 Объявляет — TSet<const UMovieSceneSection*> ProcessedSections;
184 Вызывает ProcessedSections.Reserve(OuterObjects.Num())
186 Перебор — for (UObject* Object : OuterObjects)
189   Объявляет — constexpr bool bCreateHandleIfMissing = false;
190   Объявляет — FGuid ObjectHandle = Parameters.Sequencer.GetHandleToObject(Object, bCreateHandleIfMissing);
191   Если (!ObjectHandle.IsValid())
193     Переходит к следующей итерации — continue;
196   Объявляет — UMovieScenePropertyTrack* PropertyTrack = MovieScene->FindTrack<UMovieScenePropertyTrack>(ObjectHandle, *Parameters.TrackPropertyName);
197   Если (!PropertyTrack || PropertyTrack->IsEmpty())
199     Переходит к следующей итерации — continue;
202   Объявляет — TArray<UMovieSceneSection*, TInlineAllocator<5>> Sections;
203   Записывает в Sections значение PropertyTrack->FindAllSections(Parameters.CurrentFrameRange.GetLowerBoundValue())
205   Объявляет — UMovieSceneSection* const SectionToKey = PropertyTrack->GetSectionToKey();
208   Если (SectionToKey)
210     Объявляет — int32 Index = Sections.Find(SectionToKey);
211     Если (Index == INDEX_NONE)
213       Записывает в Index значение Sections.Add(SectionToKey)
216     Если (Index != INDEX_NONE)
219       Вызывает Sections.Swap(0, Index)
223   Перебор — for (const UMovieSceneSection* Section : Sections)
225     Вызывает check(Section)
226     Вызывает ProcessedSections.Add(Section)
228     Объявляет — constexpr EPropertyKeyedStatus MaxStatus = EPropertyKeyedStatus::KeyedInFrame;
229     Объявляет — EPropertyKeyedStatus SectionKeyedStatus = GetKeyedStatusInSection(Parameters, *Section, MaxStatus);
232     Если (Section == SectionToKey)
234       Возвращает SectionKeyedStatus
237     Записывает в KeyedStatus значение FMath::Max(KeyedStatus, SectionKeyedStatus)
240     Если (KeyedStatus >= MaxStatus)
242       Возвращает KeyedStatus
248   Если (KeyedStatus == EPropertyKeyedStatus::NotKeyed)
250     Вызывает TracksToCheck.Add(PropertyTrack)
256 Если (KeyedStatus == EPropertyKeyedStatus::NotKeyed)
258   Перебор — for (const UMovieScenePropertyTrack* PropertyTrack : TracksToCheck)
260     Если (!PropertyTrack)
262       Переходит к следующей итерации — continue;
265     Перебор — for (const UMovieSceneSection* Section : PropertyTrack->GetAllSections())
268       Если (Section && !ProcessedSections.Contains(Section))
270         Объявляет — constexpr EPropertyKeyedStatus MaxStatus = EPropertyKeyedStatus::KeyedInOtherFrame;
271         Объявляет — EPropertyKeyedStatus SectionKeyedStatus = GetKeyedStatusInSection(Parameters, *Section, MaxStatus);
273         Записывает в KeyedStatus значение FMath::Max(KeyedStatus, SectionKeyedStatus)
276         Если (KeyedStatus >= MaxStatus)
278           Возвращает KeyedStatus
285 Возвращает KeyedStatus
```

<a id="sym-1093408"></a>

## FSequencerPropertyKeyedStatusHandler::GetKeyedStatusInSection

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 288 · function

```
EPropertyKeyedStatus FSequencerPropertyKeyedStatusHandler::GetKeyedStatusInSection(const FPropertyParameters & Parameters,const UMovieSceneSection & Section,EPropertyKeyedStatus MaxPropertyKeyedStatus) const
```

AST · строки 288–363

```
290 Объявляет — EPropertyKeyedStatus KeyedStatus = EPropertyKeyedStatus::NotKeyed;
292 Объявляет — int32 EmptyChannelCount = 0;
294 Перебор — for (const FMovieSceneChannelEntry& ChannelEntry : Section.GetChannelProxy().GetAllEntries())
296   Объявляет — TConstArrayView<FMovieSceneChannel*> Channels = ChannelEntry.GetChannels();
298   Объявляет — TConstArrayView<FMovieSceneChannelMetaData> ChannelMetaData = ChannelEntry.GetMetaData();
300   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Channels.Num(); ++ChannelIndex)
302     Если (KeyedStatus >= MaxPropertyKeyedStatus)
304       Возвращает KeyedStatus
307     Объявляет — FMovieSceneChannel* const Channel = Channels[ChannelIndex];
308     Если (!Channel)
310       Переходит к следующей итерации — continue;
313     Объявляет — const FMovieSceneChannelMetaData& MetaData = ChannelMetaData[ChannelIndex];
315     Объявляет — FName SubPropertyPath = MetaData.SubPropertyPath;
316     Если (SubPropertyPath.IsNone())
319       Записывает в SubPropertyPath значение MetaData.SubPropertyPathMap.FindRef(Parameters.TrackPropertyStructName)
323     Объявляет — const bool bSkipChannel = !Parameters.TrackPropertyStructName.IsNone() && SubPropertyPath.IsNone();
325     Если (bSkipChannel || !HasMatchingProperty(Parameters, SubPropertyPath))
327       Переходит к следующей итерации — continue;
331     Если (Channel->GetNumKeys() == 0 || !MetaData.bEnabled)
333       Операция — ++EmptyChannelCount
334       Переходит к следующей итерации — continue;
338     Записывает в KeyedStatus значение FMath::Max(KeyedStatus, EPropertyKeyedStatus::KeyedInOtherFrame)
339     Если (KeyedStatus >= MaxPropertyKeyedStatus)
341       Возвращает KeyedStatus
344     Объявляет — TArray<FFrameNumber> KeyTimes;
345     Вызывает Channel->GetKeys(Parameters.CurrentFrameRange, &KeyTimes, nullptr)
346     Если (KeyTimes.IsEmpty())
348       Операция — ++EmptyChannelCount
350     Иначе
353       Записывает в KeyedStatus значение FMath::Max(KeyedStatus, EPropertyKeyedStatus::PartiallyKeyed)
358 Если (KeyedStatus == EPropertyKeyedStatus::PartiallyKeyed && EmptyChannelCount == 0)
360   Записывает в KeyedStatus значение EPropertyKeyedStatus::KeyedInFrame
362 Возвращает KeyedStatus
```

<a id="sym-1093409"></a>

## FSequencerPropertyKeyedStatusHandler::HasMatchingProperty

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 365 · function

```
bool FSequencerPropertyKeyedStatusHandler::HasMatchingProperty(const FPropertyParameters & Parameters,FName SubPropertyPath) const
```

AST · строки 365–392

```
367 Объявляет — FProperty* Property = Parameters.ActualProperty.GetProperty();
368 Если (Property->GetFName() == SubPropertyPath || Parameters.SubPropertyPath == SubPropertyPath)
370   Возвращает true
377 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
378 Если (!StructProperty)
380   Возвращает false
384 Если (!Parameters.SubPropertyPath.IsNone() && !SubPropertyPath.ToString().StartsWith(Parameters.SubPropertyPath.ToString()))
386   Возвращает false
389 Объявляет — TArray<FString> PropertySegments;
390 Вызывает SubPropertyPath.ToString().ParseIntoArray(PropertySegments, TEXT("."))
391 Возвращает HasMatchingSubProperty(*StructProperty, PropertySegments)
```

<a id="sym-1093410"></a>

## FSequencerPropertyKeyedStatusHandler::HasMatchingSubProperty

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.cpp, строка 394 · function

```
bool FSequencerPropertyKeyedStatusHandler::HasMatchingSubProperty(const FStructProperty & StructProperty,TConstArrayView<FString> InPropertySegments) const
```

AST · строки 394–420

```
396 Перебор — for (const FProperty* Property : TFieldRange<FProperty>(StructProperty.Struct))
398   Объявляет — int32 SegmentIndex = InPropertySegments.Find(Property->GetName());
399   Если (SegmentIndex == INDEX_NONE)
401     Переходит к следующей итерации — continue;
405   Если (SegmentIndex == InPropertySegments.Num() - 1)
407     Возвращает true
411   Если (const FStructProperty* SubStructProperty = CastField<FStructProperty>(Property))
413     Если (HasMatchingSubProperty(*SubStructProperty, InPropertySegments.RightChop(SegmentIndex + 1)))
415       Возвращает true
419 Возвращает false
```

<a id="sym-1093411"></a>

## FSequencerPropertyKeyedStatusHandler::FPropertyParameters::FPropertyParameters

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 27 · prototype

```
FSequencerPropertyKeyedStatusHandler::FPropertyParameters::FPropertyParameters(ISequencer & InSequencer,const IPropertyHandle & ActualProperty)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093395)

<a id="sym-1093412"></a>

## FSequencerPropertyKeyedStatusHandler::FPropertyParameters::BuildPropertyPath

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 50 · prototype

```
FPropertyPath FSequencerPropertyKeyedStatusHandler::FPropertyParameters::BuildPropertyPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1093413"></a>

## FSequencerPropertyKeyedStatusHandler::FPropertyParameters::FindTrackPropertyName

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 52 · prototype

```
FString FSequencerPropertyKeyedStatusHandler::FPropertyParameters::FindTrackPropertyName(FPropertyPath & InOutPropertyPath) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093396)

<a id="sym-1093414"></a>

## FSequencerPropertyKeyedStatusHandler::FPropertyParameters::FindTrackPropertyStructName

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 54 · prototype

```
FName FSequencerPropertyKeyedStatusHandler::FPropertyParameters::FindTrackPropertyStructName(const FPropertyPath & PropertyPath)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093397)

<a id="sym-1093415"></a>

## FSequencerPropertyKeyedStatusHandler::FPropertyParameters::BuildSubPropertyPath

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 56 · prototype

```
FName FSequencerPropertyKeyedStatusHandler::FPropertyParameters::BuildSubPropertyPath() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093398)

<a id="sym-1093416"></a>

## FSequencerPropertyKeyedStatusHandler::FSequencerPropertyKeyedStatusHandler

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 60 · prototype

```
FSequencerPropertyKeyedStatusHandler::FSequencerPropertyKeyedStatusHandler(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093399)

<a id="sym-1093417"></a>

## FSequencerPropertyKeyedStatusHandler::GetPropertyKeyedStatus

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 64 · prototype

```
EPropertyKeyedStatus FSequencerPropertyKeyedStatusHandler::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093401)

<a id="sym-1093418"></a>

## FSequencerPropertyKeyedStatusHandler::GetExternalHandler

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 67 · prototype

```
FOnGetPropertyKeyedStatus & FSequencerPropertyKeyedStatusHandler::GetExternalHandler(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093402)

Комментарий исходника

```
~ Begin ISequencerPropertyKeyedStatusHandler
```

<a id="sym-1093419"></a>

## FSequencerPropertyKeyedStatusHandler::ResetCachedData

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 71 · prototype

```
void FSequencerPropertyKeyedStatusHandler::ResetCachedData()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093403)

<a id="sym-1093420"></a>

## FSequencerPropertyKeyedStatusHandler::OnGlobalTimeChanged

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 74 · prototype

```
void FSequencerPropertyKeyedStatusHandler::OnGlobalTimeChanged()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093404)

Комментарий исходника

```
Delegates Resetting Cached Data
```

<a id="sym-1093421"></a>

## FSequencerPropertyKeyedStatusHandler::OnMovieSceneDataChanged

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 75 · prototype

```
void FSequencerPropertyKeyedStatusHandler::OnMovieSceneDataChanged(EMovieSceneDataChangeType)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093405)

<a id="sym-1093422"></a>

## FSequencerPropertyKeyedStatusHandler::OnChannelChanged

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 76 · prototype

```
void FSequencerPropertyKeyedStatusHandler::OnChannelChanged(const TArray<FFrameNumber> &,const FMovieSceneChannelMetaData *,UMovieSceneSection *)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093406)

<a id="sym-1093423"></a>

## FSequencerPropertyKeyedStatusHandler::CalculatePropertyKeyedStatus

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 78 · prototype

```
EPropertyKeyedStatus FSequencerPropertyKeyedStatusHandler::CalculatePropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093407)

<a id="sym-1093424"></a>

## FSequencerPropertyKeyedStatusHandler::GetKeyedStatusInSection

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 80 · prototype

```
EPropertyKeyedStatus FSequencerPropertyKeyedStatusHandler::GetKeyedStatusInSection(const FPropertyParameters & Parameters,const UMovieSceneSection & Section,EPropertyKeyedStatus MaxPropertyKeyedStatus) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093408)

<a id="sym-1093425"></a>

## FSequencerPropertyKeyedStatusHandler::HasMatchingProperty

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 82 · prototype

```
bool FSequencerPropertyKeyedStatusHandler::HasMatchingProperty(const FPropertyParameters & Parameters,FName SubPropertyPath) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093409)

<a id="sym-1093426"></a>

## FSequencerPropertyKeyedStatusHandler::HasMatchingSubProperty

Source/Editor/Sequencer/Private/SequencerPropertyKeyedStatus.h, строка 84 · prototype

```
bool FSequencerPropertyKeyedStatusHandler::HasMatchingSubProperty(const FStructProperty & StructProperty,TConstArrayView<FString> InPropertySegments) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093410)

<a id="sym-1093427"></a>

## FSequencerSectionPainter::FSequencerSectionPainter

Source/Editor/Sequencer/Private/SequencerSectionPainter.cpp, строка 11 · function

```
FSequencerSectionPainter::FSequencerSectionPainter(FSlateWindowElementList & OutDrawElements,const FGeometry & InSectionGeometry,TSharedPtr<UE::Sequencer::FSectionModel> InSection)
```

AST · строки 11–29

```
12 Инициализирует — : SectionModel(InSection) , DrawElements(OutDrawElements) , SectionGeometry(InSectionGeometry) , LayerId(0) , bParentEnabled(true) , bIsHighlighted(false) , bIsSelected(false) , GhostAlpha(1.f)
21 Записывает в HeaderGeometry значение SectionGeometry.MakeChild( FVector2f( SectionGeometry.GetLocalSize().X, InSection->GetLinkedOutlinerItem()->GetOutlinerSizing().Height ), FSlateLayoutTransform() )
```

<a id="sym-1093428"></a>

## FSequencerSectionPainter::~FSequencerSectionPainter

Source/Editor/Sequencer/Private/SequencerSectionPainter.cpp, строка 31 · function

```
FSequencerSectionPainter::~FSequencerSectionPainter()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1093429"></a>

## FSequencerSectionPainter::PaintSectionBackground

Source/Editor/Sequencer/Private/SequencerSectionPainter.cpp, строка 35 · function

```
int32 FSequencerSectionPainter::PaintSectionBackground()
```

AST · строки 35–45

```
37 Объявляет — FLinearColor TrackColor = FLinearColor(GetTrack()->GetColorTint());
38 Объявляет — FLinearColor SectionColor = FLinearColor(SectionModel->GetSection()->GetColorTint());
40 Объявляет — const float Alpha = SectionColor.A;
41 Записывает в SectionColor.A значение 1.f
43 Объявляет — FLinearColor BackgroundColor = TrackColor * (1.f - Alpha) + SectionColor * Alpha;
44 Возвращает PaintSectionBackground(BackgroundColor)
```

<a id="sym-1093430"></a>

## FSequencerSectionPainter::GetTrack

Source/Editor/Sequencer/Private/SequencerSectionPainter.cpp, строка 47 · function

```
UMovieSceneTrack * FSequencerSectionPainter::GetTrack() const
```

AST · строки 47–50

```
49 Возвращает SectionModel->GetSection()->GetTypedOuter<UMovieSceneTrack>()
```

<a id="sym-1093431"></a>

## FSequencerSectionPainter::BlendColor

Source/Editor/Sequencer/Private/SequencerSectionPainter.cpp, строка 52 · function

```
FLinearColor FSequencerSectionPainter::BlendColor(FLinearColor InColor)
```

AST · строки 52–60

```
54 Объявляет — static FLinearColor BaseColor(FColor(71,71,71));
56 Объявляет — const float Alpha = InColor.A;
57 Записывает в InColor.A значение 1.f
59 Возвращает BaseColor * (1.f - Alpha) + InColor * Alpha
```

<a id="sym-1093432"></a>

## FSequencerSectionPainter::GetSectionColor

Source/Editor/Sequencer/Private/SequencerSectionPainter.cpp, строка 62 · function

```
FLinearColor FSequencerSectionPainter::GetSectionColor() const
```

AST · строки 62–76

```
64 Объявляет — using namespace UE::Sequencer;
66 Объявляет — TSharedPtr<ITrackExtension> Track = SectionModel->FindAncestorOfType<ITrackExtension>();
67 Объявляет — UMovieSceneTrack* TrackObject = Track ? Track->GetTrack() : nullptr;
69 Объявляет — FLinearColor Tint = FLinearColor::White;
70 Если (TrackObject)
72   Возвращает BlendColor(TrackObject->GetColorTint()).CopyWithNewOpacity(1.f)
75 Возвращает Tint
```

<a id="sym-1093433"></a>

## FSequencerSelectabilityTool::FSequencerSelectabilityTool

Source/Editor/Sequencer/Private/SequencerSelectabilityTool.cpp, строка 11 · function

```
FSequencerSelectabilityTool::FSequencerSelectabilityTool(const FOnGetWorld & InOnGetWorld,const FOnIsObjectSelectableInViewport & InOnIsObjectSelectableInViewport)
```

AST · строки 11–14

```
12 Инициализирует — : FEditorViewportSelectability(InOnGetWorld, InOnIsObjectSelectableInViewport)
13 Пустое тело функции.
```

<a id="sym-1093434"></a>

## FSequencerSelectabilityTool::BoxSelect

Source/Editor/Sequencer/Private/SequencerSelectabilityTool.cpp, строка 16 · function

```
bool FSequencerSelectabilityTool::BoxSelect(FBox & InBox,const bool InSelect)
```

AST · строки 16–26

```
18 Если (!bSelectionLimited || !GCurrentLevelEditingViewportClient || GCurrentLevelEditingViewportClient->IsInGameView())
22   Возвращает false
25 Возвращает BoxSelectWorldActors(InBox, GCurrentLevelEditingViewportClient, InSelect)
```

<a id="sym-1093435"></a>

## FSequencerSelectabilityTool::FrustumSelect

Source/Editor/Sequencer/Private/SequencerSelectabilityTool.cpp, строка 28 · function

```
bool FSequencerSelectabilityTool::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * const InEditorViewportClient,const bool InSelect)
```

AST · строки 28–48

```
32 Если (!bSelectionLimited || !InEditorViewportClient || InEditorViewportClient->IsInGameView())
36   Возвращает false
40 Объявляет — const bool bAreTopBottomMalformed = InFrustum.Planes[0].IsNearlyZero() && InFrustum.Planes[2].IsNearlyZero();
41 Объявляет — const bool bAreRightLeftMalformed = InFrustum.Planes[1].IsNearlyZero() && InFrustum.Planes[3].IsNearlyZero();
42 Если (bAreTopBottomMalformed || bAreRightLeftMalformed || InEditorViewportClient->IsInGameView())
44   Возвращает false
47 Возвращает FrustumSelectWorldActors(InFrustum, InEditorViewportClient, InSelect)
```

<a id="sym-1093436"></a>

## FSequencerSelectabilityTool::FSequencerSelectabilityTool

Source/Editor/Sequencer/Private/SequencerSelectabilityTool.h, строка 11 · prototype

```
FSequencerSelectabilityTool::FSequencerSelectabilityTool()
```

Явное объявление · строки 11–11

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1093437"></a>

## FSequencerSelectabilityTool::FSequencerSelectabilityTool

Source/Editor/Sequencer/Private/SequencerSelectabilityTool.h, строка 12 · prototype

```
FSequencerSelectabilityTool::FSequencerSelectabilityTool(const FOnGetWorld & InOnGetWorld,const FOnIsObjectSelectableInViewport & InOnIsObjectSelectableInViewport)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093433)

<a id="sym-1093438"></a>

## FSequencerSelectabilityTool::GetName

Source/Editor/Sequencer/Private/SequencerSelectabilityTool.h, строка 15 · function

```
FString FSequencerSelectabilityTool::GetName() const
```

Возвращает результат TEXT с аргументами "Sequencer Selectability". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает TEXT("Sequencer Selectability")
```

<a id="sym-1093439"></a>

## FSequencerSelectabilityTool::BoxSelect

Source/Editor/Sequencer/Private/SequencerSelectabilityTool.h, строка 19 · prototype

```
bool FSequencerSelectabilityTool::BoxSelect(FBox & InBox,const bool InSelect)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093434)

<a id="sym-1093440"></a>

## FSequencerSelectabilityTool::FrustumSelect

Source/Editor/Sequencer/Private/SequencerSelectabilityTool.h, строка 20 · prototype

```
bool FSequencerSelectabilityTool::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * const InEditorViewportClient,const bool InSelect)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093435)

<a id="sym-1093441"></a>

## FSequencerSelectedKey::AppendKeySelection

Source/Editor/Sequencer/Private/SequencerSelectedKey.cpp, строка 13 · function

```
void FSequencerSelectedKey::AppendKeySelection(TSet<FSequencerSelectedKey> & OutSelectedKeys,const UE::Sequencer::FKeySelection & InKeySelection)
```

AST · строки 13–26

```
15 Объявляет — using namespace UE::Sequencer;
17 Перебор — for (FKeyHandle Key : InKeySelection)
19   Объявляет — TSharedPtr<FChannelModel> Channel = InKeySelection.GetModelForKey(Key);
20   Объявляет — UMovieSceneSection* Section = Channel ? Channel->GetSection() : nullptr;
21   Если (Channel && Section)
23     Вызывает OutSelectedKeys.Emplace(FSequencerSelectedKey(*Section, Channel, Key))
```

<a id="sym-1093442"></a>

## FSelectedKeysByChannel::FSelectedKeysByChannel

Source/Editor/Sequencer/Private/SequencerSelectedKey.cpp, строка 28 · function

```
FSelectedKeysByChannel::FSelectedKeysByChannel(const UE::Sequencer::FKeySelection & KeySelection)
```

AST · строки 28–55

```
30 Объявляет — using namespace UE::Sequencer;
32 Объявляет — TMap<const IKeyArea*, int32> KeyAreaToChannelIndex;
34 Объявляет — int32 Index = 0;
35 Перебор — for (FKeyHandle Key : KeySelection)
37   Объявляет — TSharedPtr<FChannelModel> Channel = KeySelection.GetModelForKey(Key);
39   Если (Channel)
41     Объявляет — const int32* ChannelArrayIndex = KeyAreaToChannelIndex.Find(Channel->GetKeyArea().Get());
42     Если (!ChannelArrayIndex)
44       Объявляет — int32 NewIndex = SelectedChannels.Add(FSelectedChannelInfo(Channel->GetKeyArea()->GetChannel(), Channel->GetSection(), Channel->GetOwningObject()));
45       Записывает в ChannelArrayIndex значение &KeyAreaToChannelIndex.Add(Channel->GetKeyArea().Get(), NewIndex)
48     Объявляет — FSelectedChannelInfo& ThisChannelInfo = SelectedChannels[*ChannelArrayIndex];
49     Вызывает ThisChannelInfo.KeyHandles.Add(Key)
50     Вызывает ThisChannelInfo.OriginalIndices.Add(Index)
52     Операция — ++Index
```

<a id="sym-1093443"></a>

## FSelectedKeysByChannel::FSelectedKeysByChannel

Source/Editor/Sequencer/Private/SequencerSelectedKey.cpp, строка 57 · function

```
FSelectedKeysByChannel::FSelectedKeysByChannel(TArrayView<const FSequencerSelectedKey> InSelectedKeys)
```

AST · строки 57–82

```
59 Объявляет — using namespace UE::Sequencer;
61 Объявляет — TMap<const IKeyArea*, int32> KeyAreaToChannelIndex;
63 Цикл — for (int32 Index = 0; Index < InSelectedKeys.Num(); ++Index)
65   Объявляет — FSequencerSelectedKey Key = InSelectedKeys[Index];
66   Объявляет — TSharedPtr<FChannelModel> Channel = Key.WeakChannel.Pin();
68   Если (Channel && Key.IsValid())
70     Объявляет — const int32* ChannelArrayIndex = KeyAreaToChannelIndex.Find(Channel->GetKeyArea().Get());
71     Если (!ChannelArrayIndex)
73       Объявляет — int32 NewIndex = SelectedChannels.Add(FSelectedChannelInfo(Channel->GetKeyArea()->GetChannel(), Channel->GetSection(), Channel->GetOwningObject()));
74       Записывает в ChannelArrayIndex значение &KeyAreaToChannelIndex.Add(Channel->GetKeyArea().Get(), NewIndex)
77     Объявляет — FSelectedChannelInfo& ThisChannelInfo = SelectedChannels[*ChannelArrayIndex];
78     Вызывает ThisChannelInfo.KeyHandles.Add(Key.KeyHandle)
79     Вызывает ThisChannelInfo.OriginalIndices.Add(Index)
```

<a id="sym-1093444"></a>

## GetKeyTimes

Source/Editor/Sequencer/Private/SequencerSelectedKey.cpp, строка 84 · function

```
void GetKeyTimes(TArrayView<const FSequencerSelectedKey> InSelectedKeys,TArrayView<FFrameNumber> OutTimes)
```

AST · строки 84–115

```
86 Вызывает check(InSelectedKeys.Num() == OutTimes.Num())
88 Объявляет — FSelectedKeysByChannel KeysByChannel(InSelectedKeys);
90 Объявляет — TArray<FFrameNumber> KeyTimesScratch;
92 Перебор — for (const FSelectedChannelInfo& ChannelInfo : KeysByChannel.SelectedChannels)
94   Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelInfo.Channel.GetMetaData();
95   Объявляет — FMovieSceneChannel* Channel = ChannelInfo.Channel.Get();
96   Объявляет — UMovieSceneSection* Section = ChannelInfo.OwningSection;
97   Если (Channel && MetaData && Section)
100     Объявляет — const int32 NumKeys = ChannelInfo.KeyHandles.Num();
101     Вызывает KeyTimesScratch.Reset(NumKeys)
102     Вызывает KeyTimesScratch.SetNum(NumKeys)
105     Вызывает Channel->GetKeyTimes(ChannelInfo.KeyHandles, KeyTimesScratch)
107     Объявляет — FFrameNumber Offset = MetaData->GetOffsetTime(Section);
108     Цикл — for(int32 Index = 0; Index < KeyTimesScratch.Num(); ++Index)
110       Объявляет — int32 OriginalIndex = ChannelInfo.OriginalIndices[Index];
111       Записывает в OutTimes[OriginalIndex] значение KeyTimesScratch[Index] + Offset
```

<a id="sym-1093445"></a>

## SetKeyTimes

Source/Editor/Sequencer/Private/SequencerSelectedKey.cpp, строка 117 · function

```
void SetKeyTimes(TArrayView<const FSequencerSelectedKey> InSelectedKeys,TArrayView<const FFrameNumber> InTimes)
```

AST · строки 117–157

```
119 Вызывает check(InSelectedKeys.Num() == InTimes.Num())
121 Объявляет — FSelectedKeysByChannel KeysByChannel(InSelectedKeys);
123 Объявляет — TArray<FFrameNumber> KeyTimesScratch;
125 Перебор — for (const FSelectedChannelInfo& ChannelInfo : KeysByChannel.SelectedChannels)
127   Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelInfo.Channel.GetMetaData();
128   Объявляет — FMovieSceneChannel* Channel = ChannelInfo.Channel.Get();
129   Объявляет — UMovieSceneSection* Section = ChannelInfo.OwningSection;
130   Если (Channel && MetaData && Section)
133     Вызывает KeyTimesScratch.Reset(ChannelInfo.OriginalIndices.Num())
134     Перебор — for (int32 Index : ChannelInfo.OriginalIndices)
136       Вызывает KeyTimesScratch.Add(InTimes[Index])
138       Если (!Section->GetRange().Contains(InTimes[Index]))
140         Вызывает Section->ExpandToFrame(InTimes[Index])
144     Объявляет — FFrameNumber Offset = MetaData->GetOffsetTime(Section);
146     Если (Offset != 0)
148       Перебор — for (FFrameNumber& Frame : KeyTimesScratch)
150         Обновляет Frame операцией -= с Offset
154     Вызывает Channel->SetKeyTimes(ChannelInfo.KeyHandles, KeyTimesScratch)
```

<a id="sym-1093446"></a>

## DuplicateKeys

Source/Editor/Sequencer/Private/SequencerSelectedKey.cpp, строка 159 · function

```
void DuplicateKeys(TArrayView<const FSequencerSelectedKey> InSelectedKeys,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 159–187

```
161 Вызывает check(InSelectedKeys.Num() == OutNewHandles.Num())
163 Объявляет — FSelectedKeysByChannel KeysByChannel(InSelectedKeys);
165 Объявляет — TArray<FKeyHandle> KeyHandlesScratch;
166 Перебор — for (const FSelectedChannelInfo& ChannelInfo : KeysByChannel.SelectedChannels)
168   Объявляет — FMovieSceneChannel* Channel = ChannelInfo.Channel.Get();
169   Если (Channel)
172     Объявляет — const int32 NumKeys = ChannelInfo.KeyHandles.Num();
173     Вызывает KeyHandlesScratch.Reset(NumKeys)
174     Вызывает KeyHandlesScratch.SetNum(NumKeys)
177     Вызывает Channel->DuplicateKeys(ChannelInfo.KeyHandles, KeyHandlesScratch)
180     Цикл — for(int32 Index = 0; Index < KeyHandlesScratch.Num(); ++Index)
182       Объявляет — int32 OriginalIndex = ChannelInfo.OriginalIndices[Index];
183       Записывает в OutNewHandles[OriginalIndex] значение KeyHandlesScratch[Index]
```

<a id="sym-1093447"></a>

## FSequencerSelectedKey::AppendKeySelection

Source/Editor/Sequencer/Private/SequencerSelectedKey.h, строка 46 · prototype

```
void FSequencerSelectedKey::AppendKeySelection(TSet<FSequencerSelectedKey> & OutSelectedKeys,const UE::Sequencer::FKeySelection & InKeySelection)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093441)

<a id="sym-1093448"></a>

## FSequencerSelectedKey::FSequencerSelectedKey

Source/Editor/Sequencer/Private/SequencerSelectedKey.h, строка 49 · function

```
FSequencerSelectedKey::FSequencerSelectedKey(UMovieSceneSection & InSection,TWeakPtr<UE::Sequencer::FChannelModel> InChannel,FKeyHandle InKeyHandle)
```

AST · строки 49–53

```
50 Инициализирует — : Section(&InSection) , WeakChannel(MoveTemp(InChannel)) , KeyHandle(InKeyHandle)
53 Пустое тело функции.
```

<a id="sym-1093449"></a>

## FSequencerSelectedKey::FSequencerSelectedKey

Source/Editor/Sequencer/Private/SequencerSelectedKey.h, строка 56 · function

```
FSequencerSelectedKey::FSequencerSelectedKey()
```

AST · строки 56–59

```
57 Инициализирует — : Section(nullptr) , KeyHandle(FKeyHandle::Invalid())
59 Пустое тело функции.
```

<a id="sym-1093450"></a>

## FSequencerSelectedKey::IsValid

Source/Editor/Sequencer/Private/SequencerSelectedKey.h, строка 62 · function

```
bool FSequencerSelectedKey::IsValid() const
```

AST · строки 62–66

```
64 Возвращает Section != nullptr && WeakChannel.Pin().IsValid() && KeyHandle != FKeyHandle::Invalid()
```

<a id="sym-1093451"></a>

## GetTypeHash

Source/Editor/Sequencer/Private/SequencerSelectedKey.h, строка 68 · function

```
uint32 GetTypeHash(const FSequencerSelectedKey & SelectedKey)
```

AST · строки 68–72

```
70 Возвращает GetTypeHash(SelectedKey.Section) ^ GetTypeHash(SelectedKey.WeakChannel) ^ GetTypeHash(SelectedKey.KeyHandle)
```

<a id="sym-1093452"></a>

## FSequencerSelectedKey::operator ==

Source/Editor/Sequencer/Private/SequencerSelectedKey.h, строка 74 · function

```
bool FSequencerSelectedKey::operator ==(const FSequencerSelectedKey & OtherKey) const
```

AST · строки 74–78

```
76 Возвращает Section == OtherKey.Section && WeakChannel == OtherKey.WeakChannel && KeyHandle == OtherKey.KeyHandle
```

<a id="sym-1093453"></a>

## FSelectedChannelInfo::FSelectedChannelInfo

Source/Editor/Sequencer/Private/SequencerSelectedKey.h, строка 86 · function

```
FSelectedChannelInfo::FSelectedChannelInfo(FMovieSceneChannelHandle InChannel,UMovieSceneSection * InOwningSection,UObject * InOwningObject)
```

AST · строки 86–88

```
87 Инициализирует — : Channel(InChannel), OwningSection(InOwningSection), OwningObject(InOwningObject)
88 Пустое тело функции.
```

<a id="sym-1093454"></a>

## FSelectedKeysByChannel::FSelectedKeysByChannel

Source/Editor/Sequencer/Private/SequencerSelectedKey.h, строка 111 · prototype

```
FSelectedKeysByChannel::FSelectedKeysByChannel(const UE::Sequencer::FKeySelection & KeySelection)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093442)

<a id="sym-1093455"></a>

## FSelectedKeysByChannel::FSelectedKeysByChannel

Source/Editor/Sequencer/Private/SequencerSelectedKey.h, строка 112 · prototype

```
FSelectedKeysByChannel::FSelectedKeysByChannel(TArrayView<const FSequencerSelectedKey> InSelectedKeys)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093443)

<a id="sym-1093456"></a>

## GetKeyTimes

Source/Editor/Sequencer/Private/SequencerSelectedKey.h, строка 124 · prototype

```
void GetKeyTimes(TArrayView<const FSequencerSelectedKey> InSelectedKeys,TArrayView<FFrameNumber> OutTimes)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093444)

Комментарий исходника

```
Populate the specified key times array with the times of all the specified keys. Array sizes must match.

@param InSelectedKeys    Array of selected keys
@param OutTimes          Pre-allocated array of key times to fill with the times of the above keys
```

<a id="sym-1093457"></a>

## SetKeyTimes

Source/Editor/Sequencer/Private/SequencerSelectedKey.h, строка 132 · prototype

```
void SetKeyTimes(TArrayView<const FSequencerSelectedKey> InSelectedKeys,TArrayView<const FFrameNumber> InTimes)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093445)

Комментарий исходника

```
Set the key times for each of the specified keys. Array sizes must match.

@param InSelectedKeys    Array of selected keys
@param InTimes           Array of times to apply, one per selected key index
```

<a id="sym-1093458"></a>

## DuplicateKeys

Source/Editor/Sequencer/Private/SequencerSelectedKey.h, строка 140 · prototype

```
void DuplicateKeys(TArrayView<const FSequencerSelectedKey> InSelectedKeys,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093446)

Комментарий исходника

```
Duplicate the specified keys, populating another array with the duplicated key handles. Array sizes must match.

@param InSelectedKeys    Array of selected keys
@param OutNewHandles     Pre-allocated array to receive duplicated key handles, one per input key.
```

<a id="sym-1093459"></a>

## UE::Sequencer::FSequencerSelectionCurveFilter::FSequencerSelectionCurveFilter

Source/Editor/Sequencer/Private/SequencerSelectionCurveFilter.h, строка 24 · function

```
UE::Sequencer::FSequencerSelectionCurveFilter::FSequencerSelectionCurveFilter()
```

AST · строки 24–26

```
25 Инициализирует — : FCurveEditorTreeFilter(ISequencerModule::GetSequencerSelectionFilterType(), FilterPass)
26 Пустое тело функции.
```

<a id="sym-1093460"></a>

## UE::Sequencer::FSequencerSelectionCurveFilter::Update

Source/Editor/Sequencer/Private/SequencerSelectionCurveFilter.h, строка 31 · function

```
void UE::Sequencer::FSequencerSelectionCurveFilter::Update(TSharedPtr<FSequencerSelection> Selection,const bool bExpandTreeToSelectedNodes=true)
```

AST · строки 31–46

```
33 Вызывает NodesToFilter.Empty(Selection->Outliner.Num())
35 Перебор — for (TViewModelPtr<IOutlinerExtension> SelectedNode : Selection->Outliner)
37   Вызывает NodesToFilter.Add(SelectedNode.AsModel())
39   Перебор — for (TViewModelPtr<IObjectBindingExtension> ParentObject : SelectedNode.AsModel()->GetAncestorsOfType<IObjectBindingExtension>())
41     Вызывает NodesToFilter.Add(ParentObject.AsModel())
45 Записывает в bExpandToMatchedItems значение bExpandTreeToSelectedNodes
```

<a id="sym-1093461"></a>

## UE::Sequencer::FSequencerSelectionCurveFilter::Match

Source/Editor/Sequencer/Private/SequencerSelectionCurveFilter.h, строка 48 · function

```
bool UE::Sequencer::FSequencerSelectionCurveFilter::Match(TSharedRef<const FViewModel> InNode) const
```

Возвращает результат NodesToFilter.Contains с аргументами InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает NodesToFilter.Contains(InNode)
```

<a id="sym-1093462"></a>

## FSequencerSelectionPreview::SetSelectionState

Source/Editor/Sequencer/Private/SequencerSelectionPreview.cpp, строка 11 · function

```
void FSequencerSelectionPreview::SetSelectionState(const UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::FChannelModel> & Channel,FKeyHandle Key,ESelectionPreviewState InState)
```

AST · строки 11–25

```
13 Если (InState == ESelectionPreviewState::Undefined)
15   Вызывает RawDefinedKeyStates.Remove(Key)
16   Вызывает KeyHandleToModel.Remove(Key)
18 Иначе
20   Вызывает RawDefinedKeyStates.Add(Key, InState)
21   Вызывает KeyHandleToModel.Add(Key, Channel)
24 Вызывает CachedSelectionHash.Reset()
```

<a id="sym-1093463"></a>

## FSequencerSelectionPreview::SetSelectionState

Source/Editor/Sequencer/Private/SequencerSelectionPreview.cpp, строка 27 · function

```
void FSequencerSelectionPreview::SetSelectionState(TWeakPtr<UE::Sequencer::FViewModel> InModel,ESelectionPreviewState InState)
```

AST · строки 27–38

```
29 Если (InState == ESelectionPreviewState::Undefined)
31   Вызывает DefinedModelStates.Remove(InModel)
33 Иначе
35   Вызывает DefinedModelStates.Add(InModel, InState)
37 Вызывает CachedSelectionHash.Reset()
```

<a id="sym-1093464"></a>

## FSequencerSelectionPreview::GetSelectionState

Source/Editor/Sequencer/Private/SequencerSelectionPreview.cpp, строка 40 · function

```
ESelectionPreviewState FSequencerSelectionPreview::GetSelectionState(FKeyHandle Key) const
```

AST · строки 40–47

```
42 Если (const ESelectionPreviewState* State = RawDefinedKeyStates.Find(Key))
44   Возвращает *State
46 Возвращает ESelectionPreviewState::Undefined
```

<a id="sym-1093465"></a>

## FSequencerSelectionPreview::GetSelectionState

Source/Editor/Sequencer/Private/SequencerSelectionPreview.cpp, строка 50 · function

```
ESelectionPreviewState FSequencerSelectionPreview::GetSelectionState(TWeakPtr<UE::Sequencer::FViewModel> InModel) const
```

AST · строки 50–57

```
52 Если (const ESelectionPreviewState* State = DefinedModelStates.Find(InModel))
54   Возвращает *State
56 Возвращает ESelectionPreviewState::Undefined
```

<a id="sym-1093466"></a>

## FSequencerSelectionPreview::GetChannelForKey

Source/Editor/Sequencer/Private/SequencerSelectionPreview.cpp, строка 59 · function

```
UE::Sequencer::TViewModelPtr<UE::Sequencer::FChannelModel> FSequencerSelectionPreview::GetChannelForKey(FKeyHandle KeyHandle) const
```

AST · строки 59–62

```
61 Возвращает KeyHandleToModel.FindRef(KeyHandle).Pin()
```

<a id="sym-1093467"></a>

## FSequencerSelectionPreview::Empty

Source/Editor/Sequencer/Private/SequencerSelectionPreview.cpp, строка 64 · function

```
void FSequencerSelectionPreview::Empty()
```

AST · строки 64–68

```
66 Вызывает EmptyDefinedKeyStates()
67 Вызывает EmptyDefinedModelStates()
```

<a id="sym-1093468"></a>

## FSequencerSelectionPreview::EmptyDefinedKeyStates

Source/Editor/Sequencer/Private/SequencerSelectionPreview.cpp, строка 70 · function

```
void FSequencerSelectionPreview::EmptyDefinedKeyStates()
```

AST · строки 70–75

```
72 Вызывает RawDefinedKeyStates.Reset()
73 Вызывает KeyHandleToModel.Reset()
74 Вызывает CachedSelectionHash.Reset()
```

<a id="sym-1093469"></a>

## FSequencerSelectionPreview::EmptyDefinedModelStates

Source/Editor/Sequencer/Private/SequencerSelectionPreview.cpp, строка 77 · function

```
void FSequencerSelectionPreview::EmptyDefinedModelStates()
```

AST · строки 77–81

```
79 Вызывает DefinedModelStates.Reset()
80 Вызывает CachedSelectionHash.Reset()
```

<a id="sym-1093470"></a>

## FSequencerSelectionPreview::GetSelectionHash

Source/Editor/Sequencer/Private/SequencerSelectionPreview.cpp, строка 83 · function

```
uint32 FSequencerSelectionPreview::GetSelectionHash() const
```

AST · строки 83–102

```
85 Если (!CachedSelectionHash.IsSet())
87   Объявляет — uint32 NewHash = 0;
89   Перебор — for (TPair<FKeyHandle, ESelectionPreviewState> Pair : RawDefinedKeyStates)
91     Записывает в NewHash значение HashCombine(NewHash, HashCombine(GetTypeHash(Pair.Key), GetTypeHash(Pair.Value)))
93   Перебор — for (TPair<TWeakPtr<UE::Sequencer::FViewModel>, ESelectionPreviewState> Pair : DefinedModelStates)
95     Записывает в NewHash значение HashCombine(NewHash, HashCombine(GetTypeHash(Pair.Key), GetTypeHash(Pair.Value)))
98   Записывает в CachedSelectionHash значение NewHash
101 Возвращает CachedSelectionHash.GetValue()
```

<a id="sym-1093471"></a>

## FSequencerSelectionPreview::GetDefinedKeyStates

Source/Editor/Sequencer/Private/SequencerSelectionPreview.h, строка 31 · function

```
const TMap<FKeyHandle,ESelectionPreviewState> & FSequencerSelectionPreview::GetDefinedKeyStates() const
```

Границы Ctags · строки 31–31

```
31 Возвращает RawDefinedKeyStates
```

<a id="sym-1093472"></a>

## FSequencerSelectionPreview::GetDefinedModelStates

Source/Editor/Sequencer/Private/SequencerSelectionPreview.h, строка 34 · function

```
const TMap<TWeakPtr<UE::Sequencer::FViewModel>,ESelectionPreviewState> & FSequencerSelectionPreview::GetDefinedModelStates() const
```

Границы Ctags · строки 34–34

```
34 Возвращает DefinedModelStates
```

<a id="sym-1093473"></a>

## FSequencerSelectionPreview::SetSelectionState

Source/Editor/Sequencer/Private/SequencerSelectionPreview.h, строка 37 · prototype

```
void FSequencerSelectionPreview::SetSelectionState(const UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::FChannelModel> & Channel,FKeyHandle Key,ESelectionPreviewState InState)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093462)

Комментарий исходника

```
Adds a key to the selection
```

<a id="sym-1093474"></a>

## FSequencerSelectionPreview::SetSelectionState

Source/Editor/Sequencer/Private/SequencerSelectionPreview.h, строка 40 · prototype

```
void FSequencerSelectionPreview::SetSelectionState(TWeakPtr<UE::Sequencer::FViewModel> InModel,ESelectionPreviewState InState)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093463)

Комментарий исходника

```
Adds a model to the selection
```

<a id="sym-1093475"></a>

## FSequencerSelectionPreview::GetSelectionState

Source/Editor/Sequencer/Private/SequencerSelectionPreview.h, строка 43 · prototype

```
ESelectionPreviewState FSequencerSelectionPreview::GetSelectionState(FKeyHandle Key) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093464)

Комментарий исходника

```
Returns the selection state for the the specified key.
```

<a id="sym-1093476"></a>

## FSequencerSelectionPreview::GetSelectionState

Source/Editor/Sequencer/Private/SequencerSelectionPreview.h, строка 46 · prototype

```
ESelectionPreviewState FSequencerSelectionPreview::GetSelectionState(TWeakPtr<UE::Sequencer::FViewModel> InModel) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093465)

Комментарий исходника

```
Returns the selection state for the the specified model.
```

<a id="sym-1093477"></a>

## FSequencerSelectionPreview::GetChannelForKey

Source/Editor/Sequencer/Private/SequencerSelectionPreview.h, строка 49 · prototype

```
UE::Sequencer::TViewModelPtr<UE::Sequencer::FChannelModel> FSequencerSelectionPreview::GetChannelForKey(FKeyHandle KeyHandle) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093466)

Комментарий исходника

```
Finds the channel associated with the specified key.
```

<a id="sym-1093478"></a>

## FSequencerSelectionPreview::Empty

Source/Editor/Sequencer/Private/SequencerSelectionPreview.h, строка 52 · prototype

```
void FSequencerSelectionPreview::Empty()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093467)

Комментарий исходника

```
Empties all selections.
```

<a id="sym-1093479"></a>

## FSequencerSelectionPreview::EmptyDefinedKeyStates

Source/Editor/Sequencer/Private/SequencerSelectionPreview.h, строка 55 · prototype

```
void FSequencerSelectionPreview::EmptyDefinedKeyStates()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093468)

Комментарий исходника

```
Empties the key selection.
```

<a id="sym-1093480"></a>

## FSequencerSelectionPreview::EmptyDefinedModelStates

Source/Editor/Sequencer/Private/SequencerSelectionPreview.h, строка 58 · prototype

```
void FSequencerSelectionPreview::EmptyDefinedModelStates()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093469)

Комментарий исходника

```
Empties the model selection.
```

<a id="sym-1093481"></a>

## FSequencerSelectionPreview::GetSelectionHash

Source/Editor/Sequencer/Private/SequencerSelectionPreview.h, строка 61 · prototype

```
uint32 FSequencerSelectionPreview::GetSelectionHash() const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093470)

Комментарий исходника

```
Hash the contents of this selection preview.
```

<a id="sym-1093482"></a>

## USequencerSettings::USequencerSettings

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 13 · function

```
USequencerSettings::USequencerSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–111

```
14 Инициализирует — : Super( ObjectInitializer )
16 Записывает в AutoChangeMode значение EAutoChangeMode::None
17 Записывает в AllowEditsMode значение EAllowEditsMode::AllEdits
18 Записывает в KeyGroupMode значение EKeyGroupMode::KeyChanged
19 Записывает в KeyInterpolation значение EMovieSceneKeyInterpolation::Auto
20 Записывает в bAutoSetTrackDefaults значение false
21 Записывает в SpawnPosition значение SSP_Origin
22 Записывает в bCreateSpawnableCameras значение true
23 Записывает в bShowRangeSlider значение false
24 Записывает в bShowBottomTimeSlider значение true
25 Записывает в bIsSnapEnabled значение true
26 Записывает в bSnapKeyTimesToElements значение false
27 Записывает в bSnapSectionTimesToElements значение false
28 Записывает в bSnapPlayTimeToKeys значение false
29 Записывает в bSnapPlayTimeToSections значение false
30 Записывает в bSnapPlayTimeToMarkers значение false
31 Записывает в bSnapPlayTimeToPressedKey значение true
32 Записывает в bSnapPlayTimeToDraggedKey значение true
33 Записывает в bForceWholeFrames значение true
34 Записывает в CurveValueSnapInterval значение 0.1f
35 Записывает в GridSpacing значение TOptional<float>()
36 Записывает в bSnapCurveValueToInterval значение false
37 Записывает в bShowSelectedNodesOnly значение false
38 Записывает в ZoomPosition значение ESequencerZoomPosition::SZP_CurrentTime
39 Записывает в bAutoScrollEnabled значение false
40 Записывает в bLinkCurveEditorTimeRange значение false
41 Записывает в bSynchronizeCurveEditorSelection значение true
42 Записывает в bSynchronizeOutlinerSelectionToCurveEditor значение true
43 Записывает в bIsolateCurveEditorToSelection значение true
44 Записывает в bCurveEditorVisible значение false
45 Записывает в LoopMode значение ESequencerLoopMode::SLM_NoLoop
46 Записывает в bResetPlayheadWhenNavigating значение false
47 Записывает в PlayheadScrubbingLimit значение ESequencerPlayheadScrubbingLimit::SPSL_None
48 Записывает в bKeepPlayRangeInSectionBounds значение true
49 Записывает в bCompileDirectorOnEvaluate значение true
50 Записывает в bLeftMouseDragDoesMarquee значение false
51 Записывает в ZeroPadFrames значение 0
52 Записывает в JumpFrameIncrement значение FFrameNumber(5)
53 Записывает в TimeWarpDisplay значение ESequencerTimeWarpDisplay::Both
54 Записывает в bShowLayerBars значение true
55 Записывает в bShowKeyBars значение true
56 Записывает в bInfiniteKeyAreas значение false
57 Записывает в bShowChannelColors значение false
58 Записывает в bShowInfoButton значение true
59 Записывает в ReduceKeysTolerance значение KINDA_SMALL_NUMBER
60 Записывает в KeyAreaHeightWithCurves значение SequencerLayoutConstants::KeyAreaHeight
61 Записывает в bDeleteKeysWhenTrimming значение true
62 Записывает в bDisableSectionsAfterBaking значение true
63 Записывает в PlaybackRangeStartColor значение FLinearColor(0.1f, 0.5f, 0.1f, 1.0f)
64 Записывает в PlaybackRangeEndColor значение FLinearColor(0.5f, 0.01f, 0.01f, 1.0f)
65 Записывает в MarkedFrameColor значение FLinearColor(0.f, 1.f, 1.f, 0.4f)
66 Записывает в SectionColorAlpha значение 1.0f
67 Записывает в bDrawHorizontalTrackSeparatorLines значение false
68 Записывает в bCleanPlaybackMode значение true
69 Записывает в bActivateRealtimeViewports значение true
70 Записывает в bEvaluateSubSequencesInIsolation значение false
71 Записывает в bRerunConstructionScripts значение true
72 Записывает в bScrubTimeStartFromCursor значение true
73 Записывает в bStopPlayingWhenJumpingToStartOrEnd значение false
74 Записывает в bVisualizePreAndPostRoll значение true
75 Записывает в TrajectoryPathCap значение 250
76 Записывает в FrameNumberDisplayFormat значение EFrameNumberDisplayFormats::Seconds
77 Записывает в bAutoExpandNodesOnSelection значение true
78 Записывает в bAutoExpandOnCurveEditorSelection значение true
79 Записывает в bRestoreOriginalViewportOnCameraCutUnlock значение true
80 Записывает в TreeViewWidth значение SSequencer::DefaultOutlinerWidth
81 Записывает в bShowTickLines значение true
82 Записывает в bShowSequencerToolbar значение true
83 Записывает в bShowMarkedFrames значение true
84 Записывает в bShowScalingAnchors значение true
85 Записывает в ViewDensity значение "Relaxed"
86 Записывает в AssetBrowserWidth значение 500.f
87 Записывает в AssetBrowserHeight значение 300.f
88 Записывает в bFilterBarVisible значение true
89 Записывает в bNavigationToolVisible значение false
90 Записывает в bSelectionDetailsPoppedOut значение false
91 Записывает в bShowTransportControls значение true
92 Записывает в bTransportControlsPoppedOut значение false
93 Записывает в bRestoreTransportControlsPoppedOut значение false
95 Вызывает SectionColorTints.Add(FColor(88, 102, 142, 255))
96 Вызывает SectionColorTints.Add(FColor(99, 137, 132, 255))
97 Вызывает SectionColorTints.Add(FColor(110, 127, 92, 255))
98 Вызывает SectionColorTints.Add(FColor(151, 142, 102, 255))
99 Вызывает SectionColorTints.Add(FColor(147, 119, 101, 255))
100 Вызывает SectionColorTints.Add(FColor(139, 95, 108, 255))
101 Вызывает SectionColorTints.Add(FColor(109, 74, 121, 255))
105 Вызывает CurveEditorZoomScaling.HorizontalZoomScale.EditorCurveData.AddKey(100, 6)
106 Вызывает CurveEditorZoomScaling.VerticalZoomScale.EditorCurveData.AddKey(100, 6)
107 Записывает в CurveEditorZoomScaling.bLimitHorizontalZoomOut значение false
108 Записывает в CurveEditorZoomScaling.bLimitVerticalZoomOut значение false
109 Записывает в CurveEditorZoomScaling.MaxHorizontalZoomOut значение 900
110 Записывает в CurveEditorZoomScaling.MaxVerticalZoomOut значение 10000
```

<a id="sym-1093483"></a>

## USequencerSettings::GetAutoChangeMode

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 113 · function

```
EAutoChangeMode USequencerSettings::GetAutoChangeMode() const
```

AST · строки 113–116

```
115 Возвращает AutoChangeMode
```

<a id="sym-1093484"></a>

## USequencerSettings::SetAutoChangeMode

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 118 · function

```
void USequencerSettings::SetAutoChangeMode(EAutoChangeMode InAutoChangeMode)
```

AST · строки 118–125

```
120 Если ( AutoChangeMode != InAutoChangeMode )
122   Записывает в AutoChangeMode значение InAutoChangeMode
123   Вызывает SaveConfig()
```

<a id="sym-1093485"></a>

## USequencerSettings::GetAllowEditsMode

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 127 · function

```
EAllowEditsMode USequencerSettings::GetAllowEditsMode() const
```

AST · строки 127–130

```
129 Возвращает AllowEditsMode
```

<a id="sym-1093486"></a>

## USequencerSettings::SetAllowEditsMode

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 132 · function

```
void USequencerSettings::SetAllowEditsMode(EAllowEditsMode InAllowEditsMode)
```

AST · строки 132–141

```
134 Если ( AllowEditsMode != InAllowEditsMode )
136   Записывает в AllowEditsMode значение InAllowEditsMode
137   Вызывает SaveConfig()
139   Вызывает OnAllowEditsModeChangedEvent.Broadcast(InAllowEditsMode)
```

<a id="sym-1093487"></a>

## USequencerSettings::GetKeyGroupMode

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 143 · function

```
EKeyGroupMode USequencerSettings::GetKeyGroupMode() const
```

AST · строки 143–146

```
145 Возвращает KeyGroupMode
```

<a id="sym-1093488"></a>

## USequencerSettings::SetKeyGroupMode

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 148 · function

```
void USequencerSettings::SetKeyGroupMode(EKeyGroupMode InKeyGroupMode)
```

AST · строки 148–155

```
150 Если (KeyGroupMode != InKeyGroupMode)
152   Записывает в KeyGroupMode значение InKeyGroupMode
153   Вызывает SaveConfig()
```

<a id="sym-1093489"></a>

## USequencerSettings::GetKeyInterpolation

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 157 · function

```
EMovieSceneKeyInterpolation USequencerSettings::GetKeyInterpolation() const
```

AST · строки 157–160

```
159 Возвращает KeyInterpolation
```

<a id="sym-1093490"></a>

## USequencerSettings::SetKeyInterpolation

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 162 · function

```
void USequencerSettings::SetKeyInterpolation(EMovieSceneKeyInterpolation InKeyInterpolation)
```

AST · строки 162–169

```
164 Если ( KeyInterpolation != InKeyInterpolation)
166   Записывает в KeyInterpolation значение InKeyInterpolation
167   Вызывает SaveConfig()
```

<a id="sym-1093491"></a>

## USequencerSettings::GetSpawnPosition

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 171 · function

```
ESequencerSpawnPosition USequencerSettings::GetSpawnPosition() const
```

AST · строки 171–174

```
173 Возвращает SpawnPosition
```

<a id="sym-1093492"></a>

## USequencerSettings::SetSpawnPosition

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 176 · function

```
void USequencerSettings::SetSpawnPosition(ESequencerSpawnPosition InSpawnPosition)
```

AST · строки 176–183

```
178 Если ( SpawnPosition != InSpawnPosition)
180   Записывает в SpawnPosition значение InSpawnPosition
181   Вызывает SaveConfig()
```

<a id="sym-1093493"></a>

## USequencerSettings::GetCreateSpawnableCameras

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 185 · function

```
bool USequencerSettings::GetCreateSpawnableCameras() const
```

AST · строки 185–188

```
187 Возвращает bCreateSpawnableCameras
```

<a id="sym-1093494"></a>

## USequencerSettings::SetCreateSpawnableCameras

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 190 · function

```
void USequencerSettings::SetCreateSpawnableCameras(bool bInCreateSpawnableCameras)
```

AST · строки 190–197

```
192 Если ( bCreateSpawnableCameras != bInCreateSpawnableCameras)
194   Записывает в bCreateSpawnableCameras значение bInCreateSpawnableCameras
195   Вызывает SaveConfig()
```

<a id="sym-1093495"></a>

## USequencerSettings::GetShowRangeSlider

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 199 · function

```
bool USequencerSettings::GetShowRangeSlider() const
```

AST · строки 199–202

```
201 Возвращает bShowRangeSlider
```

<a id="sym-1093496"></a>

## USequencerSettings::SetShowRangeSlider

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 204 · function

```
void USequencerSettings::SetShowRangeSlider(bool InbShowRangeSlider)
```

AST · строки 204–211

```
206 Если ( bShowRangeSlider != InbShowRangeSlider )
208   Записывает в bShowRangeSlider значение InbShowRangeSlider
209   Вызывает SaveConfig()
```

<a id="sym-1093497"></a>

## USequencerSettings::GetShowBottomTimeSlider

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 213 · function

```
bool USequencerSettings::GetShowBottomTimeSlider() const
```

AST · строки 213–216

```
215 Возвращает bShowBottomTimeSlider
```

<a id="sym-1093498"></a>

## USequencerSettings::SetShowBottomTimeSlider

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 218 · function

```
void USequencerSettings::SetShowBottomTimeSlider(const bool bInShow)
```

AST · строки 218–225

```
220 Если (bShowBottomTimeSlider != bInShow)
222   Записывает в bShowBottomTimeSlider значение bInShow
223   Вызывает SaveConfig()
```

<a id="sym-1093499"></a>

## USequencerSettings::GetIsSnapEnabled

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 227 · function

```
bool USequencerSettings::GetIsSnapEnabled() const
```

AST · строки 227–230

```
229 Возвращает bIsSnapEnabled
```

<a id="sym-1093500"></a>

## USequencerSettings::SetIsSnapEnabled

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 232 · function

```
void USequencerSettings::SetIsSnapEnabled(bool InbIsSnapEnabled)
```

AST · строки 232–239

```
234 Если ( bIsSnapEnabled != InbIsSnapEnabled )
236   Записывает в bIsSnapEnabled значение InbIsSnapEnabled
237   Вызывает SaveConfig()
```

<a id="sym-1093501"></a>

## USequencerSettings::GetSnapKeyTimesToElements

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 241 · function

```
bool USequencerSettings::GetSnapKeyTimesToElements() const
```

AST · строки 241–244

```
243 Возвращает bSnapKeyTimesToElements
```

<a id="sym-1093502"></a>

## USequencerSettings::SetSnapKeyTimesToElements

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 246 · function

```
void USequencerSettings::SetSnapKeyTimesToElements(bool InbSnapKeyTimesToElements)
```

AST · строки 246–253

```
248 Если ( bSnapKeyTimesToElements != InbSnapKeyTimesToElements)
250   Записывает в bSnapKeyTimesToElements значение InbSnapKeyTimesToElements
251   Вызывает SaveConfig()
```

<a id="sym-1093503"></a>

## USequencerSettings::GetLeftMouseDragDoesMarquee

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 255 · function

```
bool USequencerSettings::GetLeftMouseDragDoesMarquee() const
```

AST · строки 255–258

```
257 Возвращает bLeftMouseDragDoesMarquee
```

<a id="sym-1093504"></a>

## USequencerSettings::SetLeftMouseDragDoesMarque

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 259 · function

```
void USequencerSettings::SetLeftMouseDragDoesMarque(bool bDoMarque)
```

AST · строки 259–266

```
261 Если (bLeftMouseDragDoesMarquee != bDoMarque)
263   Записывает в bLeftMouseDragDoesMarquee значение bDoMarque
264   Вызывает SaveConfig()
```

<a id="sym-1093505"></a>

## USequencerSettings::GetSnapSectionTimesToElements

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 268 · function

```
bool USequencerSettings::GetSnapSectionTimesToElements() const
```

AST · строки 268–271

```
270 Возвращает bSnapSectionTimesToElements
```

<a id="sym-1093506"></a>

## USequencerSettings::SetSnapSectionTimesToElements

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 273 · function

```
void USequencerSettings::SetSnapSectionTimesToElements(bool InbSnapSectionTimesToElements)
```

AST · строки 273–280

```
275 Если (bSnapSectionTimesToElements != InbSnapSectionTimesToElements)
277   Записывает в bSnapSectionTimesToElements значение InbSnapSectionTimesToElements
278   Вызывает SaveConfig()
```

<a id="sym-1093507"></a>

## USequencerSettings::GetSnapPlayTimeToKeys

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 282 · function

```
bool USequencerSettings::GetSnapPlayTimeToKeys() const
```

AST · строки 282–285

```
284 Возвращает bSnapPlayTimeToKeys
```

<a id="sym-1093508"></a>

## USequencerSettings::SetSnapPlayTimeToKeys

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 287 · function

```
void USequencerSettings::SetSnapPlayTimeToKeys(bool InbSnapPlayTimeToKeys)
```

AST · строки 287–294

```
289 Если ( bSnapPlayTimeToKeys != InbSnapPlayTimeToKeys )
291   Записывает в bSnapPlayTimeToKeys значение InbSnapPlayTimeToKeys
292   Вызывает SaveConfig()
```

<a id="sym-1093509"></a>

## USequencerSettings::GetSnapPlayTimeToSections

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 296 · function

```
bool USequencerSettings::GetSnapPlayTimeToSections() const
```

AST · строки 296–299

```
298 Возвращает bSnapPlayTimeToSections
```

<a id="sym-1093510"></a>

## USequencerSettings::SetSnapPlayTimeToSections

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 301 · function

```
void USequencerSettings::SetSnapPlayTimeToSections(bool InbSnapPlayTimeToSections)
```

AST · строки 301–308

```
303 Если (bSnapPlayTimeToSections != InbSnapPlayTimeToSections)
305   Записывает в bSnapPlayTimeToSections значение InbSnapPlayTimeToSections
306   Вызывает SaveConfig()
```

<a id="sym-1093511"></a>

## USequencerSettings::GetSnapPlayTimeToMarkers

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 310 · function

```
bool USequencerSettings::GetSnapPlayTimeToMarkers() const
```

AST · строки 310–313

```
312 Возвращает bSnapPlayTimeToMarkers
```

<a id="sym-1093512"></a>

## USequencerSettings::SetSnapPlayTimeToMarkers

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 315 · function

```
void USequencerSettings::SetSnapPlayTimeToMarkers(bool InbSnapPlayTimeToMarkers)
```

AST · строки 315–322

```
317 Если ( bSnapPlayTimeToMarkers != InbSnapPlayTimeToMarkers )
319   Записывает в bSnapPlayTimeToMarkers значение InbSnapPlayTimeToMarkers
320   Вызывает SaveConfig()
```

<a id="sym-1093513"></a>

## USequencerSettings::GetSnapPlayTimeToPressedKey

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 324 · function

```
bool USequencerSettings::GetSnapPlayTimeToPressedKey() const
```

AST · строки 324–327

```
326 Возвращает bSnapPlayTimeToPressedKey
```

<a id="sym-1093514"></a>

## USequencerSettings::SetSnapPlayTimeToPressedKey

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 329 · function

```
void USequencerSettings::SetSnapPlayTimeToPressedKey(bool InbSnapPlayTimeToPressedKey)
```

AST · строки 329–336

```
331 Если ( bSnapPlayTimeToPressedKey != InbSnapPlayTimeToPressedKey )
333   Записывает в bSnapPlayTimeToPressedKey значение InbSnapPlayTimeToPressedKey
334   Вызывает SaveConfig()
```

<a id="sym-1093515"></a>

## USequencerSettings::GetSnapPlayTimeToDraggedKey

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 338 · function

```
bool USequencerSettings::GetSnapPlayTimeToDraggedKey() const
```

AST · строки 338–341

```
340 Возвращает bSnapPlayTimeToDraggedKey
```

<a id="sym-1093516"></a>

## USequencerSettings::SetSnapPlayTimeToDraggedKey

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 343 · function

```
void USequencerSettings::SetSnapPlayTimeToDraggedKey(bool InbSnapPlayTimeToDraggedKey)
```

AST · строки 343–350

```
345 Если ( bSnapPlayTimeToDraggedKey != InbSnapPlayTimeToDraggedKey )
347   Записывает в bSnapPlayTimeToDraggedKey значение InbSnapPlayTimeToDraggedKey
348   Вызывает SaveConfig()
```

<a id="sym-1093517"></a>

## USequencerSettings::GetCurveValueSnapInterval

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 352 · function

```
float USequencerSettings::GetCurveValueSnapInterval() const
```

AST · строки 352–355

```
354 Возвращает CurveValueSnapInterval
```

<a id="sym-1093518"></a>

## USequencerSettings::SetCurveValueSnapInterval

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 357 · function

```
void USequencerSettings::SetCurveValueSnapInterval(float InCurveValueSnapInterval)
```

AST · строки 357–364

```
359 Если ( CurveValueSnapInterval != InCurveValueSnapInterval )
361   Записывает в CurveValueSnapInterval значение InCurveValueSnapInterval
362   Вызывает SaveConfig()
```

<a id="sym-1093519"></a>

## USequencerSettings::GetGridSpacing

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 366 · function

```
TOptional<float> USequencerSettings::GetGridSpacing() const
```

AST · строки 366–369

```
368 Возвращает GridSpacing
```

<a id="sym-1093520"></a>

## USequencerSettings::SetGridSpacing

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 371 · function

```
void USequencerSettings::SetGridSpacing(TOptional<float> InGridSpacing)
```

AST · строки 371–378

```
373 Если (InGridSpacing != GridSpacing)
375   Записывает в GridSpacing значение InGridSpacing
376   Вызывает SaveConfig()
```

<a id="sym-1093521"></a>

## USequencerSettings::GetSnapCurveValueToInterval

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 380 · function

```
bool USequencerSettings::GetSnapCurveValueToInterval() const
```

AST · строки 380–383

```
382 Возвращает bSnapCurveValueToInterval
```

<a id="sym-1093522"></a>

## USequencerSettings::SetSnapCurveValueToInterval

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 385 · function

```
void USequencerSettings::SetSnapCurveValueToInterval(bool InbSnapCurveValueToInterval)
```

AST · строки 385–392

```
387 Если ( bSnapCurveValueToInterval != InbSnapCurveValueToInterval )
389   Записывает в bSnapCurveValueToInterval значение InbSnapCurveValueToInterval
390   Вызывает SaveConfig()
```

<a id="sym-1093523"></a>

## USequencerSettings::GetForceWholeFrames

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 394 · function

```
bool USequencerSettings::GetForceWholeFrames() const
```

AST · строки 394–397

```
396 Возвращает bForceWholeFrames
```

<a id="sym-1093524"></a>

## USequencerSettings::SetForceWholeFrames

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 399 · function

```
void USequencerSettings::SetForceWholeFrames(bool InbForceWholeFrames)
```

AST · строки 399–406

```
401 Если (bForceWholeFrames != InbForceWholeFrames)
403   Записывает в bForceWholeFrames значение InbForceWholeFrames
404   Вызывает SaveConfig()
```

<a id="sym-1093525"></a>

## USequencerSettings::GetShowSelectedNodesOnly

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 408 · function

```
bool USequencerSettings::GetShowSelectedNodesOnly() const
```

AST · строки 408–411

```
410 Возвращает bShowSelectedNodesOnly
```

<a id="sym-1093526"></a>

## USequencerSettings::SetShowSelectedNodesOnly

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 413 · function

```
void USequencerSettings::SetShowSelectedNodesOnly(bool Visible)
```

AST · строки 413–422

```
415 Если (bShowSelectedNodesOnly != Visible)
417   Записывает в bShowSelectedNodesOnly значение Visible
418   Вызывает SaveConfig()
420   Вызывает OnShowSelectedNodesOnlyChangedEvent.Broadcast()
```

<a id="sym-1093527"></a>

## USequencerSettings::GetZoomPosition

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 424 · function

```
ESequencerZoomPosition USequencerSettings::GetZoomPosition() const
```

AST · строки 424–427

```
426 Возвращает ZoomPosition
```

<a id="sym-1093528"></a>

## USequencerSettings::SetZoomPosition

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 429 · function

```
void USequencerSettings::SetZoomPosition(ESequencerZoomPosition InZoomPosition)
```

AST · строки 429–436

```
431 Если ( ZoomPosition != InZoomPosition)
433   Записывает в ZoomPosition значение InZoomPosition
434   Вызывает SaveConfig()
```

<a id="sym-1093529"></a>

## USequencerSettings::GetAutoScrollEnabled

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 438 · function

```
bool USequencerSettings::GetAutoScrollEnabled() const
```

AST · строки 438–441

```
440 Возвращает bAutoScrollEnabled
```

<a id="sym-1093530"></a>

## USequencerSettings::SetAutoScrollEnabled

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 443 · function

```
void USequencerSettings::SetAutoScrollEnabled(bool bInAutoScrollEnabled)
```

AST · строки 443–450

```
445 Если (bAutoScrollEnabled != bInAutoScrollEnabled)
447   Записывает в bAutoScrollEnabled значение bInAutoScrollEnabled
448   Вызывает SaveConfig()
```

<a id="sym-1093531"></a>

## USequencerSettings::GetScrubTimeStartFromCursor

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 452 · function

```
bool USequencerSettings::GetScrubTimeStartFromCursor() const
```

AST · строки 452–455

```
454 Возвращает bScrubTimeStartFromCursor
```

<a id="sym-1093532"></a>

## USequencerSettings::SetScrubTimeStartFromCursor

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 457 · function

```
void USequencerSettings::SetScrubTimeStartFromCursor(bool bInValue)
```

AST · строки 457–464

```
459 Если (bScrubTimeStartFromCursor != bInValue)
461   Записывает в bScrubTimeStartFromCursor значение bInValue
462   Вызывает SaveConfig()
```

<a id="sym-1093533"></a>

## USequencerSettings::GetStopPlayingWhenJumpingToStartOrEnd

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 466 · function

```
bool USequencerSettings::GetStopPlayingWhenJumpingToStartOrEnd() const
```

AST · строки 466–469

```
468 Возвращает bStopPlayingWhenJumpingToStartOrEnd
```

<a id="sym-1093534"></a>

## USequencerSettings::SetStopPlayingWhenJumpingToStartOrEnd

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 471 · function

```
void USequencerSettings::SetStopPlayingWhenJumpingToStartOrEnd(bool bInValue)
```

AST · строки 471–478

```
473 Если (bStopPlayingWhenJumpingToStartOrEnd != bInValue)
475   Записывает в bStopPlayingWhenJumpingToStartOrEnd значение bInValue
476   Вызывает SaveConfig()
```

<a id="sym-1093535"></a>

## USequencerSettings::SetCurveEditorZoomScaling

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 480 · function

```
void USequencerSettings::SetCurveEditorZoomScaling(const FCurveEditorZoomScaleConfig & Value)
```

AST · строки 480–484

```
482 Записывает в CurveEditorZoomScaling значение Value
483 Вызывает SaveConfig()
```

<a id="sym-1093536"></a>

## USequencerSettings::GetLoopMode

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 486 · function

```
ESequencerLoopMode USequencerSettings::GetLoopMode() const
```

AST · строки 486–489

```
488 Возвращает LoopMode
```

<a id="sym-1093537"></a>

## USequencerSettings::SetLoopMode

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 491 · function

```
void USequencerSettings::SetLoopMode(ESequencerLoopMode InLoopMode)
```

AST · строки 491–499

```
493 Если (LoopMode != InLoopMode)
495   Записывает в LoopMode значение InLoopMode
496   Вызывает OnLoopStateChangedEvent.Broadcast()
497   Вызывает SaveConfig()
```

<a id="sym-1093538"></a>

## USequencerSettings::ShouldResetPlayheadWhenNavigating

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 501 · function

```
bool USequencerSettings::ShouldResetPlayheadWhenNavigating() const
```

AST · строки 501–504

```
503 Возвращает bResetPlayheadWhenNavigating
```

<a id="sym-1093539"></a>

## USequencerSettings::SetResetPlayheadWhenNavigating

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 506 · function

```
void USequencerSettings::SetResetPlayheadWhenNavigating(bool bInResetPlayheadWhenNavigating)
```

AST · строки 506–513

```
508 Если (bResetPlayheadWhenNavigating != bInResetPlayheadWhenNavigating)
510   Записывает в bResetPlayheadWhenNavigating значение bInResetPlayheadWhenNavigating
511   Вызывает SaveConfig()
```

<a id="sym-1093540"></a>

## USequencerSettings::GetPlayheadScrubbingLimit

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 515 · function

```
ESequencerPlayheadScrubbingLimit USequencerSettings::GetPlayheadScrubbingLimit() const
```

AST · строки 515–518

```
517 Возвращает PlayheadScrubbingLimit
```

<a id="sym-1093541"></a>

## USequencerSettings::SetPlayheadScrubbingLimit

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 520 · function

```
void USequencerSettings::SetPlayheadScrubbingLimit(ESequencerPlayheadScrubbingLimit InPlayheadScrubbingLimit)
```

AST · строки 520–527

```
522 Если (PlayheadScrubbingLimit != InPlayheadScrubbingLimit)
524   Записывает в PlayheadScrubbingLimit значение InPlayheadScrubbingLimit
525   Вызывает SaveConfig()
```

<a id="sym-1093542"></a>

## USequencerSettings::GetPlayheadScrubbingRange

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 529 · function

```
TRange<FFrameNumber> USequencerSettings::GetPlayheadScrubbingRange(TWeakPtr<ISequencer> InSequencer) const
```

AST · строки 529–547

```
531 Объявляет — TSharedPtr<ISequencer> Sequencer = InSequencer.Pin();
532 Если (!Sequencer)
534   Возвращает TRange<FFrameNumber>::Empty()
537 Объявляет — TRange<FFrameNumber> PlayheadScrubbingRange;
538 Если (PlayheadScrubbingLimit == ESequencerPlayheadScrubbingLimit::SPSL_PlaybackRange)
540   Возвращает PlayheadScrubbingRange = Sequencer->GetSubSequenceRange().Get(Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange())
542 Иначе
542   Если (PlayheadScrubbingLimit == ESequencerPlayheadScrubbingLimit::SPSL_SelectionRange)
544     Возвращает PlayheadScrubbingRange = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetSelectionRange()
546 Возвращает TRange<FFrameNumber>::Empty()
```

<a id="sym-1093543"></a>

## USequencerSettings::ShouldKeepPlayRangeInSectionBounds

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 549 · function

```
bool USequencerSettings::ShouldKeepPlayRangeInSectionBounds() const
```

AST · строки 549–552

```
551 Возвращает bKeepPlayRangeInSectionBounds
```

<a id="sym-1093544"></a>

## USequencerSettings::SetKeepPlayRangeInSectionBounds

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 554 · function

```
void USequencerSettings::SetKeepPlayRangeInSectionBounds(bool bInKeepPlayRangeInSectionBounds)
```

AST · строки 554–561

```
556 Если (bKeepPlayRangeInSectionBounds != bInKeepPlayRangeInSectionBounds)
558   Записывает в bKeepPlayRangeInSectionBounds значение bInKeepPlayRangeInSectionBounds
559   Вызывает SaveConfig()
```

<a id="sym-1093545"></a>

## USequencerSettings::GetLinkCurveEditorTimeRange

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 564 · function

```
bool USequencerSettings::GetLinkCurveEditorTimeRange() const
```

AST · строки 564–567

```
566 Возвращает bLinkCurveEditorTimeRange
```

<a id="sym-1093546"></a>

## USequencerSettings::SetLinkCurveEditorTimeRange

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 569 · function

```
void USequencerSettings::SetLinkCurveEditorTimeRange(bool InbLinkCurveEditorTimeRange)
```

AST · строки 569–576

```
571 Если (bLinkCurveEditorTimeRange != InbLinkCurveEditorTimeRange)
573   Записывает в bLinkCurveEditorTimeRange значение InbLinkCurveEditorTimeRange
574   Вызывает SaveConfig()
```

<a id="sym-1093547"></a>

## USequencerSettings::GetLinkFiltersWithCurveEditor

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 579 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool USequencerSettings::GetLinkFiltersWithCurveEditor() const
```

AST · строки 579–582

```
581 Возвращает bLinkFiltersWithCurveEditor_DEPRECATED
```

<a id="sym-1093548"></a>

## USequencerSettings::SetLinkFiltersWithCurveEditor

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 586 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void USequencerSettings::SetLinkFiltersWithCurveEditor(bool bInLinkFiltersWithCurveEditor)
```

AST · строки 586–593

```
588 Если (bLinkFiltersWithCurveEditor_DEPRECATED != bInLinkFiltersWithCurveEditor)
590   Записывает в bLinkFiltersWithCurveEditor_DEPRECATED значение bInLinkFiltersWithCurveEditor
591   Вызывает SaveConfig()
```

<a id="sym-1093549"></a>

## USequencerSettings::SyncCurveEditorSelection

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 596 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void USequencerSettings::SyncCurveEditorSelection(bool bInSynchronizeCurveEditorSelection)
```

AST · строки 596–603

```
598 Если (bSynchronizeCurveEditorSelection != bInSynchronizeCurveEditorSelection)
600   Записывает в bSynchronizeCurveEditorSelection значение bInSynchronizeCurveEditorSelection
601   Вызывает SaveConfig()
```

<a id="sym-1093550"></a>

## USequencerSettings::SyncOutlinerSelectionToCurveEditor

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 605 · function

```
void USequencerSettings::SyncOutlinerSelectionToCurveEditor(bool bInValue)
```

AST · строки 605–612

```
607 Если (bSynchronizeOutlinerSelectionToCurveEditor != bInValue)
609   Записывает в bSynchronizeOutlinerSelectionToCurveEditor значение bInValue
610   Вызывает SaveConfig()
```

<a id="sym-1093551"></a>

## USequencerSettings::IsolateCurveEditorToSelection

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 614 · function

```
void USequencerSettings::IsolateCurveEditorToSelection(bool bInIsolateCurveEditorToSelection)
```

AST · строки 614–621

```
616 Если (bIsolateCurveEditorToSelection != bInIsolateCurveEditorToSelection)
618   Записывает в bIsolateCurveEditorToSelection значение bInIsolateCurveEditorToSelection
619   Вызывает SaveConfig()
```

<a id="sym-1093552"></a>

## USequencerSettings::SetCurveEditorVisible

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 623 · function

```
void USequencerSettings::SetCurveEditorVisible(bool bInCurveEditorVisible)
```

AST · строки 623–630

```
625 Если (bCurveEditorVisible != bInCurveEditorVisible)
627   Записывает в bCurveEditorVisible значение bInCurveEditorVisible
628   Вызывает SaveConfig()
```

<a id="sym-1093553"></a>

## USequencerSettings::GetZeroPadFrames

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 632 · function

```
uint8 USequencerSettings::GetZeroPadFrames() const
```

AST · строки 632–635

```
634 Возвращает ZeroPadFrames
```

<a id="sym-1093554"></a>

## USequencerSettings::SetZeroPadFrames

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 637 · function

```
void USequencerSettings::SetZeroPadFrames(uint8 InZeroPadFrames)
```

AST · строки 637–645

```
639 Если (ZeroPadFrames != InZeroPadFrames)
641   Записывает в ZeroPadFrames значение InZeroPadFrames
642   Вызывает SaveConfig()
643   Вызывает OnTimeDisplayFormatChangedEvent.Broadcast()
```

<a id="sym-1093555"></a>

## USequencerSettings::GetJumpFrameIncrement

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 647 · function

```
FFrameNumber USequencerSettings::GetJumpFrameIncrement() const
```

AST · строки 647–650

```
649 Возвращает JumpFrameIncrement
```

<a id="sym-1093556"></a>

## USequencerSettings::SetJumpFrameIncrement

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 652 · function

```
void USequencerSettings::SetJumpFrameIncrement(FFrameNumber InJumpFrameIncrement)
```

AST · строки 652–659

```
654 Если (JumpFrameIncrement != InJumpFrameIncrement)
656   Записывает в JumpFrameIncrement значение InJumpFrameIncrement
657   Вызывает SaveConfig()
```

<a id="sym-1093557"></a>

## USequencerSettings::GetTimeWarpDisplayMode

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 661 · function

```
ESequencerTimeWarpDisplay USequencerSettings::GetTimeWarpDisplayMode() const
```

AST · строки 661–664

```
663 Возвращает TimeWarpDisplay
```

<a id="sym-1093558"></a>

## USequencerSettings::SetTimeWarpDisplayMode

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 666 · function

```
void USequencerSettings::SetTimeWarpDisplayMode(ESequencerTimeWarpDisplay InTimeWarpDisplay)
```

AST · строки 666–673

```
668 Если (TimeWarpDisplay != InTimeWarpDisplay)
670   Записывает в TimeWarpDisplay значение InTimeWarpDisplay
671   Вызывает SaveConfig()
```

<a id="sym-1093559"></a>

## USequencerSettings::GetShowLayerBars

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 675 · function

```
bool USequencerSettings::GetShowLayerBars() const
```

AST · строки 675–678

```
677 Возвращает bShowLayerBars
```

<a id="sym-1093560"></a>

## USequencerSettings::SetShowLayerBars

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 680 · function

```
void USequencerSettings::SetShowLayerBars(bool InbShowLayerBars)
```

AST · строки 680–687

```
682 Если (bShowLayerBars != InbShowLayerBars)
684   Записывает в bShowLayerBars значение InbShowLayerBars
685   Вызывает SaveConfig()
```

<a id="sym-1093561"></a>

## USequencerSettings::GetShowKeyBars

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 689 · function

```
bool USequencerSettings::GetShowKeyBars() const
```

AST · строки 689–692

```
691 Возвращает bShowKeyBars
```

<a id="sym-1093562"></a>

## USequencerSettings::SetShowKeyBars

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 694 · function

```
void USequencerSettings::SetShowKeyBars(bool InbShowKeyBars)
```

AST · строки 694–701

```
696 Если (bShowKeyBars != InbShowKeyBars)
698   Записывает в bShowKeyBars значение InbShowKeyBars
699   Вызывает SaveConfig()
```

<a id="sym-1093563"></a>

## USequencerSettings::GetInfiniteKeyAreas

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 703 · function

```
bool USequencerSettings::GetInfiniteKeyAreas() const
```

AST · строки 703–706

```
705 Возвращает bInfiniteKeyAreas
```

<a id="sym-1093564"></a>

## USequencerSettings::SetInfiniteKeyAreas

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 708 · function

```
void USequencerSettings::SetInfiniteKeyAreas(bool InbInfiniteKeyAreas)
```

AST · строки 708–715

```
710 Если (bInfiniteKeyAreas != InbInfiniteKeyAreas)
712   Записывает в bInfiniteKeyAreas значение InbInfiniteKeyAreas
713   Вызывает SaveConfig()
```

<a id="sym-1093565"></a>

## USequencerSettings::GetShowChannelColors

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 718 · function

```
bool USequencerSettings::GetShowChannelColors() const
```

AST · строки 718–721

```
720 Возвращает bShowChannelColors
```

<a id="sym-1093566"></a>

## USequencerSettings::SetShowChannelColors

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 723 · function

```
void USequencerSettings::SetShowChannelColors(bool InbShowChannelColors)
```

AST · строки 723–730

```
725 Если (bShowChannelColors != InbShowChannelColors)
727   Записывает в bShowChannelColors значение InbShowChannelColors
728   Вызывает SaveConfig()
```

<a id="sym-1093567"></a>

## USequencerSettings::GetShowInfoButton

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 732 · function

```
bool USequencerSettings::GetShowInfoButton() const
```

AST · строки 732–735

```
734 Возвращает bShowInfoButton
```

<a id="sym-1093568"></a>

## USequencerSettings::SetShowInfoButton

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 737 · function

```
void USequencerSettings::SetShowInfoButton(bool InbShowInfoButton)
```

AST · строки 737–744

```
739 Если (bShowInfoButton != InbShowInfoButton)
741   Записывает в bShowInfoButton значение InbShowInfoButton
742   Вызывает SaveConfig()
```

<a id="sym-1093569"></a>

## USequencerSettings::GetShowTickLines

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 746 · function

```
bool USequencerSettings::GetShowTickLines() const
```

AST · строки 746–749

```
748 Возвращает bShowTickLines
```

<a id="sym-1093570"></a>

## USequencerSettings::SetShowTickLines

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 751 · function

```
void USequencerSettings::SetShowTickLines(bool bInDrawTickLines)
```

AST · строки 751–758

```
753 Если (bShowTickLines != bInDrawTickLines)
755   Записывает в bShowTickLines значение bInDrawTickLines
756   Вызывает SaveConfig()
```

<a id="sym-1093571"></a>

## USequencerSettings::GetShowSequencerToolbar

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 760 · function

```
bool USequencerSettings::GetShowSequencerToolbar() const
```

AST · строки 760–763

```
762 Возвращает bShowSequencerToolbar
```

<a id="sym-1093572"></a>

## USequencerSettings::SetShowSequencerToolbar

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 765 · function

```
void USequencerSettings::SetShowSequencerToolbar(bool bInShowSequencerToolbar)
```

AST · строки 765–772

```
767 Если (bShowSequencerToolbar != bInShowSequencerToolbar)
769   Записывает в bShowSequencerToolbar значение bInShowSequencerToolbar
770   Вызывает SaveConfig()
```

<a id="sym-1093573"></a>

## USequencerSettings::GetShowMarkedFrames

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 774 · function

```
bool USequencerSettings::GetShowMarkedFrames() const
```

AST · строки 774–777

```
776 Возвращает bShowMarkedFrames
```

<a id="sym-1093574"></a>

## USequencerSettings::SetShowMarkedFrames

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 779 · function

```
void USequencerSettings::SetShowMarkedFrames(bool bInShowMarkedFrames)
```

AST · строки 779–786

```
781 Если (bShowMarkedFrames != bInShowMarkedFrames)
783   Записывает в bShowMarkedFrames значение bInShowMarkedFrames
784   Вызывает SaveConfig()
```

<a id="sym-1093575"></a>

## USequencerSettings::GetShowScalingAnchors

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 788 · function

```
bool USequencerSettings::GetShowScalingAnchors() const
```

AST · строки 788–791

```
790 Возвращает bShowScalingAnchors
```

<a id="sym-1093576"></a>

## USequencerSettings::SetShowScalingAnchors

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 793 · function

```
void USequencerSettings::SetShowScalingAnchors(bool bInShowScalingAnchors)
```

AST · строки 793–800

```
795 Если (bShowScalingAnchors != bInShowScalingAnchors)
797   Записывает в bShowScalingAnchors значение bInShowScalingAnchors
798   Вызывает SaveConfig()
```

<a id="sym-1093577"></a>

## USequencerSettings::HasKeyAreaCurveExtents

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 802 · function

```
bool USequencerSettings::HasKeyAreaCurveExtents(const FString & ChannelName) const
```

AST · строки 802–818

```
804 Объявляет — TArray<FString> ChannelsArray;
805 Вызывает KeyAreaCurveExtents.ParseIntoArray(ChannelsArray, TEXT(":"))
807 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelsArray.Num(); ++ChannelIndex)
809   Объявляет — TArray<FString> ExtentsArray;
810   Вызывает ChannelsArray[ChannelIndex].ParseIntoArray(ExtentsArray, TEXT(","))
812   Если (ExtentsArray.Num() == 3 && ExtentsArray[0] == ChannelName)
814     Возвращает true
817 Возвращает false
```

<a id="sym-1093578"></a>

## USequencerSettings::RemoveKeyAreaCurveExtents

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 820 · function

```
void USequencerSettings::RemoveKeyAreaCurveExtents(const FString & ChannelName)
```

AST · строки 820–842

```
822 Объявляет — TArray<FString> ChannelsArray;
823 Вызывает KeyAreaCurveExtents.ParseIntoArray(ChannelsArray, TEXT(":"))
825 Объявляет — FString NewKeyAreaCurveExtents;
826 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelsArray.Num(); ++ChannelIndex)
828   Объявляет — TArray<FString> ExtentsArray;
829   Вызывает ChannelsArray[ChannelIndex].ParseIntoArray(ExtentsArray, TEXT(","))
831   Если (ExtentsArray.Num() == 3 && ExtentsArray[0] == ChannelName)
833     Переходит к следующей итерации — continue;
836   Вызывает NewKeyAreaCurveExtents.Append(TEXT(":"))
837   Вызывает NewKeyAreaCurveExtents.Append(ChannelsArray[ChannelIndex])
840 Записывает в KeyAreaCurveExtents значение NewKeyAreaCurveExtents
841 Вызывает SaveConfig()
```

<a id="sym-1093579"></a>

## USequencerSettings::SetKeyAreaCurveExtents

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 844 · function

```
void USequencerSettings::SetKeyAreaCurveExtents(const FString & ChannelName,double InMin,double InMax)
```

AST · строки 844–853

```
846 Вызывает RemoveKeyAreaCurveExtents(ChannelName)
848 Объявляет — FString NewChannelExtents = FString::Printf(TEXT("%s,%0.3f,%0.3f"), *ChannelName, InMin, InMax);
849 Вызывает KeyAreaCurveExtents.Append(TEXT(":"))
850 Вызывает KeyAreaCurveExtents.Append(NewChannelExtents)
852 Вызывает SaveConfig()
```

<a id="sym-1093580"></a>

## USequencerSettings::GetKeyAreaCurveExtents

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 855 · function

```
void USequencerSettings::GetKeyAreaCurveExtents(const FString & ChannelName,double & OutMin,double & OutMax) const
```

AST · строки 855–872

```
857 Объявляет — TArray<FString> ChannelsArray;
858 Вызывает KeyAreaCurveExtents.ParseIntoArray(ChannelsArray, TEXT(":"))
860 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelsArray.Num(); ++ChannelIndex)
862   Объявляет — TArray<FString> ExtentsArray;
863   Вызывает ChannelsArray[ChannelIndex].ParseIntoArray(ExtentsArray, TEXT(","))
865   Если (ExtentsArray.Num() == 3 && ExtentsArray[0] == ChannelName)
867     Записывает в OutMin значение FCString::Atod(*ExtentsArray[1])
868     Записывает в OutMax значение FCString::Atod(*ExtentsArray[2])
869     Завершает вызов без значения
```

<a id="sym-1093581"></a>

## USequencerSettings::GetKeyAreaHeightWithCurves

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 874 · function

```
float USequencerSettings::GetKeyAreaHeightWithCurves() const
```

AST · строки 874–877

```
876 Возвращает KeyAreaHeightWithCurves
```

<a id="sym-1093582"></a>

## USequencerSettings::SetKeyAreaHeightWithCurves

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 879 · function

```
void USequencerSettings::SetKeyAreaHeightWithCurves(float InKeyAreaHeightWithCurves)
```

AST · строки 879–886

```
881 Если (KeyAreaHeightWithCurves != InKeyAreaHeightWithCurves)
883   Записывает в KeyAreaHeightWithCurves значение InKeyAreaHeightWithCurves
884   Вызывает SaveConfig()
```

<a id="sym-1093583"></a>

## USequencerSettings::GetReduceKeysTolerance

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 888 · function

```
float USequencerSettings::GetReduceKeysTolerance() const
```

AST · строки 888–891

```
890 Возвращает ReduceKeysTolerance
```

<a id="sym-1093584"></a>

## USequencerSettings::SetReduceKeysTolerance

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 893 · function

```
void USequencerSettings::SetReduceKeysTolerance(float InReduceKeysTolerance)
```

AST · строки 893–900

```
895 Если (ReduceKeysTolerance != InReduceKeysTolerance)
897   Записывает в ReduceKeysTolerance значение InReduceKeysTolerance
898   Вызывает SaveConfig()
```

<a id="sym-1093585"></a>

## USequencerSettings::GetDeleteKeysWhenTrimming

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 902 · function

```
bool USequencerSettings::GetDeleteKeysWhenTrimming() const
```

AST · строки 902–905

```
904 Возвращает bDeleteKeysWhenTrimming
```

<a id="sym-1093586"></a>

## USequencerSettings::SetDeleteKeysWhenTrimming

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 907 · function

```
void USequencerSettings::SetDeleteKeysWhenTrimming(bool bInDeleteKeysWhenTrimming)
```

AST · строки 907–914

```
909 Если (bDeleteKeysWhenTrimming != bInDeleteKeysWhenTrimming)
911   Записывает в bDeleteKeysWhenTrimming значение bInDeleteKeysWhenTrimming
912   Вызывает SaveConfig()
```

<a id="sym-1093587"></a>

## USequencerSettings::GetDisableSectionsAfterBaking

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 916 · function

```
bool USequencerSettings::GetDisableSectionsAfterBaking() const
```

AST · строки 916–919

```
918 Возвращает bDisableSectionsAfterBaking
```

<a id="sym-1093588"></a>

## USequencerSettings::SetDisableSectionsAfterBaking

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 921 · function

```
void USequencerSettings::SetDisableSectionsAfterBaking(bool bInDisableSectionsAfterBaking)
```

AST · строки 921–928

```
923 Если (bDisableSectionsAfterBaking != bInDisableSectionsAfterBaking)
925   Записывает в bDisableSectionsAfterBaking значение bInDisableSectionsAfterBaking
926   Вызывает SaveConfig()
```

<a id="sym-1093589"></a>

## USequencerSettings::GetPlaybackRangeStartColor

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 930 · function

```
FLinearColor USequencerSettings::GetPlaybackRangeStartColor() const
```

AST · строки 930–933

```
932 Возвращает PlaybackRangeStartColor
```

<a id="sym-1093590"></a>

## USequencerSettings::SetPlaybackRangeStartColor

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 935 · function

```
void USequencerSettings::SetPlaybackRangeStartColor(const FLinearColor & InPlaybackRangeStartColor)
```

AST · строки 935–942

```
937 Если (PlaybackRangeStartColor != InPlaybackRangeStartColor)
939   Записывает в PlaybackRangeStartColor значение InPlaybackRangeStartColor
940   Вызывает SaveConfig()
```

<a id="sym-1093591"></a>

## USequencerSettings::GetPlaybackRangeEndColor

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 944 · function

```
FLinearColor USequencerSettings::GetPlaybackRangeEndColor() const
```

AST · строки 944–947

```
946 Возвращает PlaybackRangeEndColor
```

<a id="sym-1093592"></a>

## USequencerSettings::SetPlaybackRangeEndColor

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 949 · function

```
void USequencerSettings::SetPlaybackRangeEndColor(const FLinearColor & InPlaybackRangeEndColor)
```

AST · строки 949–956

```
951 Если (PlaybackRangeEndColor != InPlaybackRangeEndColor)
953   Записывает в PlaybackRangeEndColor значение InPlaybackRangeEndColor
954   Вызывает SaveConfig()
```

<a id="sym-1093593"></a>

## USequencerSettings::GetMarkedFrameColor

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 958 · function

```
FLinearColor USequencerSettings::GetMarkedFrameColor() const
```

AST · строки 958–961

```
960 Возвращает MarkedFrameColor
```

<a id="sym-1093594"></a>

## USequencerSettings::SetMarkedFrameColor

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 963 · function

```
void USequencerSettings::SetMarkedFrameColor(const FLinearColor & InMarkedFrameColor)
```

AST · строки 963–970

```
965 Если (MarkedFrameColor != InMarkedFrameColor)
967   Записывает в MarkedFrameColor значение InMarkedFrameColor
968   Вызывает SaveConfig()
```

<a id="sym-1093595"></a>

## USequencerSettings::GetSectionColorTints

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 972 · function

```
TArray<FColor> USequencerSettings::GetSectionColorTints() const
```

AST · строки 972–975

```
974 Возвращает SectionColorTints
```

<a id="sym-1093596"></a>

## USequencerSettings::SetSectionColorTints

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 977 · function

```
void USequencerSettings::SetSectionColorTints(const TArray<FColor> & InSectionColorTints)
```

AST · строки 977–984

```
979 Если (SectionColorTints != InSectionColorTints)
981   Записывает в SectionColorTints значение InSectionColorTints
982   Вызывает SaveConfig()
```

<a id="sym-1093597"></a>

## USequencerSettings::GetSectionColorAlpha

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 986 · function

```
float USequencerSettings::GetSectionColorAlpha() const
```

AST · строки 986–989

```
988 Возвращает SectionColorAlpha
```

<a id="sym-1093598"></a>

## USequencerSettings::SetSectionColorAlpha

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 991 · function

```
void USequencerSettings::SetSectionColorAlpha(const float InAlpha)
```

AST · строки 991–998

```
993 Если (SectionColorAlpha != InAlpha)
995   Записывает в SectionColorAlpha значение InAlpha
996   Вызывает SaveConfig()
```

<a id="sym-1093599"></a>

## USequencerSettings::ShouldDrawHorizontalTrackSeparatorLines

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1000 · function

```
bool USequencerSettings::ShouldDrawHorizontalTrackSeparatorLines() const
```

AST · строки 1000–1003

```
1002 Возвращает bDrawHorizontalTrackSeparatorLines
```

<a id="sym-1093600"></a>

## USequencerSettings::SetDrawHorizontalTrackSeparatorLines

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1005 · function

```
void USequencerSettings::SetDrawHorizontalTrackSeparatorLines(const bool bInDraw)
```

AST · строки 1005–1012

```
1007 Если (bDrawHorizontalTrackSeparatorLines != bInDraw)
1009   Записывает в bDrawHorizontalTrackSeparatorLines значение bInDraw
1010   Вызывает SaveConfig()
```

<a id="sym-1093601"></a>

## USequencerSettings::GetCleanPlaybackMode

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1014 · function

```
bool USequencerSettings::GetCleanPlaybackMode() const
```

AST · строки 1014–1017

```
1016 Возвращает bCleanPlaybackMode
```

<a id="sym-1093602"></a>

## USequencerSettings::SetCleanPlaybackMode

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1019 · function

```
void USequencerSettings::SetCleanPlaybackMode(bool bInCleanPlaybackMode)
```

AST · строки 1019–1026

```
1021 Если (bInCleanPlaybackMode != bCleanPlaybackMode)
1023   Записывает в bCleanPlaybackMode значение bInCleanPlaybackMode
1024   Вызывает SaveConfig()
```

<a id="sym-1093603"></a>

## USequencerSettings::ShouldActivateRealtimeViewports

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1028 · function

```
bool USequencerSettings::ShouldActivateRealtimeViewports() const
```

AST · строки 1028–1031

```
1030 Возвращает bActivateRealtimeViewports
```

<a id="sym-1093604"></a>

## USequencerSettings::SetActivateRealtimeViewports

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1033 · function

```
void USequencerSettings::SetActivateRealtimeViewports(bool bInActivateRealtimeViewports)
```

AST · строки 1033–1040

```
1035 Если (bInActivateRealtimeViewports != bActivateRealtimeViewports)
1037   Записывает в bActivateRealtimeViewports значение bInActivateRealtimeViewports
1038   Вызывает SaveConfig()
```

<a id="sym-1093605"></a>

## USequencerSettings::GetAutoSetTrackDefaults

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1042 · function

```
bool USequencerSettings::GetAutoSetTrackDefaults() const
```

AST · строки 1042–1045

```
1044 Возвращает bAutoSetTrackDefaults
```

<a id="sym-1093606"></a>

## USequencerSettings::SetAutoSetTrackDefaults

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1047 · function

```
void USequencerSettings::SetAutoSetTrackDefaults(bool bInAutoSetTrackDefaults)
```

AST · строки 1047–1054

```
1049 Если (bInAutoSetTrackDefaults != bAutoSetTrackDefaults)
1051   Записывает в bAutoSetTrackDefaults значение bInAutoSetTrackDefaults
1052   Вызывает SaveConfig()
```

<a id="sym-1093607"></a>

## USequencerSettings::ShouldShowDebugVisualization

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1056 · function

```
bool USequencerSettings::ShouldShowDebugVisualization() const
```

AST · строки 1056–1059

```
1058 Возвращает bShowDebugVisualization
```

<a id="sym-1093608"></a>

## USequencerSettings::SetShowDebugVisualization

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1061 · function

```
void USequencerSettings::SetShowDebugVisualization(bool bInShowDebugVisualization)
```

AST · строки 1061–1068

```
1063 Если (bShowDebugVisualization != bInShowDebugVisualization)
1065   Записывает в bShowDebugVisualization значение bInShowDebugVisualization
1066   Вызывает SaveConfig()
```

<a id="sym-1093609"></a>

## USequencerSettings::ShouldEvaluateSubSequencesInIsolation

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1070 · function

```
bool USequencerSettings::ShouldEvaluateSubSequencesInIsolation() const
```

AST · строки 1070–1073

```
1072 Возвращает bEvaluateSubSequencesInIsolation
```

<a id="sym-1093610"></a>

## USequencerSettings::SetEvaluateSubSequencesInIsolation

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1075 · function

```
void USequencerSettings::SetEvaluateSubSequencesInIsolation(bool bInEvaluateSubSequencesInIsolation)
```

AST · строки 1075–1084

```
1077 Если (bEvaluateSubSequencesInIsolation != bInEvaluateSubSequencesInIsolation)
1079   Записывает в bEvaluateSubSequencesInIsolation значение bInEvaluateSubSequencesInIsolation
1080   Вызывает SaveConfig()
1082   Вызывает OnEvaluateSubSequencesInIsolationChangedEvent.Broadcast()
```

<a id="sym-1093611"></a>

## USequencerSettings::ShouldRerunConstructionScripts

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1086 · function

```
bool USequencerSettings::ShouldRerunConstructionScripts() const
```

AST · строки 1086–1089

```
1088 Возвращает bRerunConstructionScripts
```

<a id="sym-1093612"></a>

## USequencerSettings::SetRerunConstructionScripts

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1091 · function

```
void USequencerSettings::SetRerunConstructionScripts(bool bInRerunConstructionScripts)
```

AST · строки 1091–1098

```
1093 Если (bRerunConstructionScripts != bInRerunConstructionScripts)
1095   Записывает в bRerunConstructionScripts значение bInRerunConstructionScripts
1096   Вызывает SaveConfig()
```

<a id="sym-1093613"></a>

## USequencerSettings::ShouldShowPrePostRoll

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1100 · function

```
bool USequencerSettings::ShouldShowPrePostRoll() const
```

AST · строки 1100–1103

```
1102 Возвращает bVisualizePreAndPostRoll
```

<a id="sym-1093614"></a>

## USequencerSettings::SetShouldShowPrePostRoll

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1105 · function

```
void USequencerSettings::SetShouldShowPrePostRoll(bool bInVisualizePreAndPostRoll)
```

AST · строки 1105–1112

```
1107 Если (bInVisualizePreAndPostRoll != bVisualizePreAndPostRoll)
1109   Записывает в bVisualizePreAndPostRoll значение bInVisualizePreAndPostRoll
1110   Вызывает SaveConfig()
```

<a id="sym-1093615"></a>

## USequencerSettings::ShouldCompileDirectorOnEvaluate

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1115 · function

```
bool USequencerSettings::ShouldCompileDirectorOnEvaluate() const
```

AST · строки 1115–1118

```
1117 Возвращает bCompileDirectorOnEvaluate
```

<a id="sym-1093616"></a>

## USequencerSettings::SetCompileDirectorOnEvaluate

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1120 · function

```
void USequencerSettings::SetCompileDirectorOnEvaluate(bool bInCompileDirectorOnEvaluate)
```

AST · строки 1120–1127

```
1122 Если (bInCompileDirectorOnEvaluate != bCompileDirectorOnEvaluate)
1124   Записывает в bCompileDirectorOnEvaluate значение bInCompileDirectorOnEvaluate
1125   Вызывает SaveConfig()
```

<a id="sym-1093617"></a>

## USequencerSettings::GetOnLoopStateChanged

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1129 · function

```
USequencerSettings::FOnLoopStateChanged & USequencerSettings::GetOnLoopStateChanged()
```

Границы Ctags · строки 1129–1132

```
1131 Возвращает OnLoopStateChangedEvent
```

<a id="sym-1093618"></a>

## USequencerSettings::GetOnTimeDisplayFormatChanged

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1134 · function

```
USequencerSettings::FOnTimeDisplayFormatChanged & USequencerSettings::GetOnTimeDisplayFormatChanged()
```

Границы Ctags · строки 1134–1137

```
1136 Возвращает OnTimeDisplayFormatChangedEvent
```

<a id="sym-1093619"></a>

## USequencerSettings::SetTimeDisplayFormat

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1139 · function

```
void USequencerSettings::SetTimeDisplayFormat(EFrameNumberDisplayFormats InFormat)
```

AST · строки 1139–1147

```
1141 Если (InFormat != FrameNumberDisplayFormat)
1143   Записывает в FrameNumberDisplayFormat значение InFormat
1144   Вызывает SaveConfig()
1145   Вызывает OnTimeDisplayFormatChangedEvent.Broadcast()
```

<a id="sym-1093620"></a>

## USequencerSettings::SetMovieRendererName

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1149 · function

```
void USequencerSettings::SetMovieRendererName(const FString & InMovieRendererName)
```

AST · строки 1149–1156

```
1151 Если (InMovieRendererName != MovieRendererName)
1153   Записывает в MovieRendererName значение InMovieRendererName
1154   Вызывает SaveConfig()
```

<a id="sym-1093621"></a>

## USequencerSettings::SetAutoExpandNodesOnSelection

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1158 · function

```
void USequencerSettings::SetAutoExpandNodesOnSelection(bool bInAutoExpandNodesOnSelection)
```

AST · строки 1158–1165

```
1160 Если (bInAutoExpandNodesOnSelection != bAutoExpandNodesOnSelection)
1162   Записывает в bAutoExpandNodesOnSelection значение bInAutoExpandNodesOnSelection
1163   Вызывает SaveConfig()
```

<a id="sym-1093622"></a>

## USequencerSettings::SetAutoExpandCurveEditorOnSelection

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1167 · function

```
void USequencerSettings::SetAutoExpandCurveEditorOnSelection(bool bValue)
```

AST · строки 1167–1174

```
1169 Если (bValue != bAutoExpandOnCurveEditorSelection)
1171   Записывает в bAutoExpandOnCurveEditorSelection значение bValue
1172   Вызывает SaveConfig()
```

<a id="sym-1093623"></a>

## USequencerSettings::SetRestoreOriginalViewportOnCameraCutUnlock

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1176 · function

```
void USequencerSettings::SetRestoreOriginalViewportOnCameraCutUnlock(bool bInRestoreOriginalViewportOnCameraCutUnlock)
```

AST · строки 1176–1183

```
1178 Если (bInRestoreOriginalViewportOnCameraCutUnlock != bRestoreOriginalViewportOnCameraCutUnlock)
1180   Записывает в bRestoreOriginalViewportOnCameraCutUnlock значение bInRestoreOriginalViewportOnCameraCutUnlock
1181   Вызывает SaveConfig()
```

<a id="sym-1093624"></a>

## USequencerSettings::SetTreeViewWidth

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1185 · function

```
void USequencerSettings::SetTreeViewWidth(float InTreeViewWidth)
```

AST · строки 1185–1192

```
1187 Если (InTreeViewWidth != TreeViewWidth)
1189   Записывает в TreeViewWidth значение InTreeViewWidth
1190   Вызывает SaveConfig()
```

<a id="sym-1093625"></a>

## USequencerSettings::GetViewDensity

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1194 · function

```
UE::Sequencer::EViewDensity USequencerSettings::GetViewDensity() const
```

AST · строки 1194–1207

```
1196 Объявляет — static FName NAME_Compact("Compact");
1197 Объявляет — static FName NAME_Relaxed("Relaxed");
1198 Если (ViewDensity == NAME_Compact)
1200   Возвращает UE::Sequencer::EViewDensity::Compact
1202 Если (ViewDensity == NAME_Relaxed)
1204   Возвращает UE::Sequencer::EViewDensity::Relaxed
1206 Возвращает UE::Sequencer::EViewDensity::Variable
```

<a id="sym-1093626"></a>

## USequencerSettings::SetViewDensity

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1209 · function

```
void USequencerSettings::SetViewDensity(FName InViewDensity)
```

AST · строки 1209–1216

```
1211 Если (InViewDensity != ViewDensity)
1213   Записывает в ViewDensity значение InViewDensity
1214   Вызывает SaveConfig()
```

<a id="sym-1093627"></a>

## USequencerSettings::SetAssetBrowserWidth

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1218 · function

```
void USequencerSettings::SetAssetBrowserWidth(float InAssetBrowserWidth)
```

AST · строки 1218–1225

```
1220 Если (InAssetBrowserWidth != AssetBrowserWidth)
1222   Записывает в AssetBrowserWidth значение InAssetBrowserWidth
1223   Вызывает SaveConfig()
```

<a id="sym-1093628"></a>

## USequencerSettings::SetAssetBrowserHeight

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1227 · function

```
void USequencerSettings::SetAssetBrowserHeight(float InAssetBrowserHeight)
```

AST · строки 1227–1234

```
1229 Если (InAssetBrowserHeight != AssetBrowserHeight)
1231   Записывает в AssetBrowserHeight значение InAssetBrowserHeight
1232   Вызывает SaveConfig()
```

<a id="sym-1093629"></a>

## USequencerSettings::GetSidebarState

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1236 · function

```
FSidebarState & USequencerSettings::GetSidebarState()
```

Границы Ctags · строки 1236–1239

```
1238 Возвращает SidebarState.FindOrAdd(GetFName())
```

<a id="sym-1093630"></a>

## USequencerSettings::SetSidebarState

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1241 · function

```
void USequencerSettings::SetSidebarState(const FSidebarState & InSidebarState)
```

AST · строки 1241–1246

```
1243 Объявляет — FSidebarState& State = SidebarState.FindOrAdd(GetFName());
1244 Записывает в State значение InSidebarState
1245 Вызывает SaveConfig()
```

<a id="sym-1093631"></a>

## USequencerSettings::SetOutlinerColumnVisibility

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1248 · function

```
void USequencerSettings::SetOutlinerColumnVisibility(const TArray<FColumnVisibilitySetting> & InColumnVisibilitySettings)
```

AST · строки 1248–1255

```
1250 Если (InColumnVisibilitySettings != ColumnVisibilitySettings)
1252   Записывает в ColumnVisibilitySettings значение InColumnVisibilitySettings
1253   Вызывает SaveConfig()
```

<a id="sym-1093632"></a>

## USequencerSettings::FindOrAddTrackFilterBar

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1257 · function

```
FSequencerFilterBarConfig & USequencerSettings::FindOrAddTrackFilterBar(const FName InIdentifier,const bool bInSaveConfig)
```

Границы Ctags · строки 1257–1267

```
1259 Объявляет — FSequencerFilterBarConfig& FilterBarSettings = TrackFilterBars.FindOrAdd(InIdentifier);
1261 Если (bInSaveConfig)
1263   Вызывает SaveConfig()
1266 Возвращает FilterBarSettings
```

<a id="sym-1093633"></a>

## USequencerSettings::FindTrackFilterBar

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1269 · function

```
FSequencerFilterBarConfig * USequencerSettings::FindTrackFilterBar(const FName InIdentifier)
```

Возвращает результат TrackFilterBars.Find с аргументами InIdentifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1269–1272

```
1271 Возвращает TrackFilterBars.Find(InIdentifier)
```

<a id="sym-1093634"></a>

## USequencerSettings::RemoveTrackFilterBar

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1274 · function

```
bool USequencerSettings::RemoveTrackFilterBar(const FName InIdentifier)
```

AST · строки 1274–1279

```
1276 Объявляет — const int32 RemovedCount = TrackFilterBars.Remove(InIdentifier) > 0;
1277 Вызывает SaveConfig()
1278 Возвращает RemovedCount > 0
```

<a id="sym-1093635"></a>

## USequencerSettings::FindOrAddTrackFilterArea

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1281 · function

```
FSequencerFilterAreaConfig & USequencerSettings::FindOrAddTrackFilterArea(const FName InIdentifier,bool bInSaveConfig)
```

Границы Ctags · строки 1281–1291

```
1283 Объявляет — FSequencerFilterAreaConfig& FilterBarSettings = TrackFilterAreas.FindOrAdd(InIdentifier);
1285 Если (bInSaveConfig)
1287   Вызывает SaveConfig()
1290 Возвращает FilterBarSettings
```

<a id="sym-1093636"></a>

## USequencerSettings::FindTrackFilterArea

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1293 · function

```
FSequencerFilterAreaConfig * USequencerSettings::FindTrackFilterArea(const FName InIdentifier)
```

Возвращает результат TrackFilterAreas.Find с аргументами InIdentifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1293–1296

```
1295 Возвращает TrackFilterAreas.Find(InIdentifier)
```

<a id="sym-1093637"></a>

## USequencerSettings::RemoveTrackFilterArea

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1298 · function

```
bool USequencerSettings::RemoveTrackFilterArea(const FName InIdentifier)
```

AST · строки 1298–1307

```
1300 Объявляет — const int32 RemovedCount = TrackFilterBars.Remove(InIdentifier) > 0;
1301 Объявляет — const bool bHasChanged = RemovedCount > 0;
1302 Если (bHasChanged)
1304   Вызывает SaveConfig()
1306 Возвращает bHasChanged
```

<a id="sym-1093638"></a>

## USequencerSettings::GetIncludePinnedInFilter

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1309 · function

```
bool USequencerSettings::GetIncludePinnedInFilter() const
```

AST · строки 1309–1312

```
1311 Возвращает bIncludePinnedInFilter
```

<a id="sym-1093639"></a>

## USequencerSettings::SetIncludePinnedInFilter

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1314 · function

```
void USequencerSettings::SetIncludePinnedInFilter(const bool bInIncludePinned)
```

AST · строки 1314–1318

```
1316 Записывает в bIncludePinnedInFilter значение bInIncludePinned
1317 Вызывает SaveConfig()
```

<a id="sym-1093640"></a>

## USequencerSettings::GetAutoExpandNodesOnFilterPass

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1320 · function

```
bool USequencerSettings::GetAutoExpandNodesOnFilterPass() const
```

AST · строки 1320–1323

```
1322 Возвращает bAutoExpandNodesOnFilterPass
```

<a id="sym-1093641"></a>

## USequencerSettings::SetAutoExpandNodesOnFilterPass

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1325 · function

```
void USequencerSettings::SetAutoExpandNodesOnFilterPass(const bool bInIncludeParents)
```

AST · строки 1325–1329

```
1327 Записывает в bAutoExpandNodesOnFilterPass значение bInIncludeParents
1328 Вызывает SaveConfig()
```

<a id="sym-1093642"></a>

## USequencerSettings::GetUseFilterSubmenusForCategories

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1331 · function

```
bool USequencerSettings::GetUseFilterSubmenusForCategories() const
```

AST · строки 1331–1334

```
1333 Возвращает bUseFilterSubmenusForCategories
```

<a id="sym-1093643"></a>

## USequencerSettings::SetUseFilterSubmenusForCategories

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1336 · function

```
void USequencerSettings::SetUseFilterSubmenusForCategories(const bool bInUseFilterSubmenusForCategories)
```

AST · строки 1336–1340

```
1338 Записывает в bUseFilterSubmenusForCategories значение bInUseFilterSubmenusForCategories
1339 Вызывает SaveConfig()
```

<a id="sym-1093644"></a>

## USequencerSettings::IsFilterBarVisible

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1342 · function

```
bool USequencerSettings::IsFilterBarVisible() const
```

AST · строки 1342–1345

```
1344 Возвращает bFilterBarVisible
```

<a id="sym-1093645"></a>

## USequencerSettings::SetFilterBarVisible

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1347 · function

```
void USequencerSettings::SetFilterBarVisible(const bool bInVisible)
```

AST · строки 1347–1351

```
1349 Записывает в bFilterBarVisible значение bInVisible
1350 Вызывает SaveConfig()
```

<a id="sym-1093646"></a>

## USequencerSettings::GetFilterBarLayout

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1354 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EFilterBarLayout USequencerSettings::GetFilterBarLayout() const
```

AST · строки 1354–1357

```
1356 Возвращает LastFilterBarLayout_DEPRECATED
```

<a id="sym-1093647"></a>

## USequencerSettings::SetFilterBarLayout

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1361 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void USequencerSettings::SetFilterBarLayout(const EFilterBarLayout InLayout)
```

AST · строки 1361–1365

```
1363 Записывает в LastFilterBarLayout_DEPRECATED значение InLayout
1364 Вызывает SaveConfig()
```

<a id="sym-1093648"></a>

## USequencerSettings::GetLastFilterBarSizeCoefficient

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1368 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS float USequencerSettings::GetLastFilterBarSizeCoefficient() const
```

AST · строки 1368–1371

```
1370 Возвращает LastFilterBarSizeCoefficient
```

<a id="sym-1093649"></a>

## USequencerSettings::SetLastFilterBarSizeCoefficient

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1373 · function

```
void USequencerSettings::SetLastFilterBarSizeCoefficient(const float bInSizeCoefficient,const bool bInSaveConfig)
```

AST · строки 1373–1384

```
1375 Если (LastFilterBarSizeCoefficient != bInSizeCoefficient)
1377   Записывает в LastFilterBarSizeCoefficient значение bInSizeCoefficient
1379   Если (bInSaveConfig)
1381     Вызывает SaveConfig()
```

<a id="sym-1093650"></a>

## USequencerSettings::SetThumbnailCaptureSettings

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1386 · function

```
void USequencerSettings::SetThumbnailCaptureSettings(const FSequencerThumbnailCaptureSettings & InNewValue)
```

AST · строки 1386–1390

```
1388 Записывает в ThumbnailCaptureSettings значение InNewValue
1389 Вызывает SaveConfig()
```

<a id="sym-1093651"></a>

## USequencerSettings::ShouldShowThumbnailCaptureSettings

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1392 · function

```
bool USequencerSettings::ShouldShowThumbnailCaptureSettings()
```

Возвращает результат UE::Sequencer::CVarEnableRelevantThumbnails.GetValueOnGameThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1392–1395

```
1394 Возвращает UE::Sequencer::CVarEnableRelevantThumbnails.GetValueOnGameThread()
```

<a id="sym-1093652"></a>

## USequencerSettings::SetNavigationToolVisible

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1397 · function

```
void USequencerSettings::SetNavigationToolVisible(const bool bInVisible)
```

AST · строки 1397–1404

```
1399 Если (bNavigationToolVisible != bInVisible)
1401   Записывает в bNavigationToolVisible значение bInVisible
1402   Вызывает SaveConfig()
```

<a id="sym-1093653"></a>

## USequencerSettings::SetSelectionDetailsPoppedOut

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1406 · function

```
void USequencerSettings::SetSelectionDetailsPoppedOut(const bool bInPoppedOut)
```

AST · строки 1406–1413

```
1408 Если (bSelectionDetailsPoppedOut != bInPoppedOut)
1410   Записывает в bSelectionDetailsPoppedOut значение bInPoppedOut
1411   Вызывает SaveConfig()
```

<a id="sym-1093654"></a>

## USequencerSettings::ShouldShowTransportControls

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1415 · function

```
bool USequencerSettings::ShouldShowTransportControls() const
```

AST · строки 1415–1418

```
1417 Возвращает bShowTransportControls
```

<a id="sym-1093655"></a>

## USequencerSettings::SetShowTransportControls

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1420 · function

```
void USequencerSettings::SetShowTransportControls(const bool bInShowTransportControls)
```

AST · строки 1420–1427

```
1422 Если (bShowTransportControls != bInShowTransportControls)
1424   Записывает в bShowTransportControls значение bInShowTransportControls
1425   Вызывает SaveConfig()
```

<a id="sym-1093656"></a>

## USequencerSettings::AreTransportControlsPoppedOut

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1429 · function

```
bool USequencerSettings::AreTransportControlsPoppedOut() const
```

AST · строки 1429–1432

```
1431 Возвращает bTransportControlsPoppedOut
```

<a id="sym-1093657"></a>

## USequencerSettings::SetTransportControlsPoppedOut

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1434 · function

```
void USequencerSettings::SetTransportControlsPoppedOut(const bool bInPoppedOut)
```

AST · строки 1434–1441

```
1436 Если (bTransportControlsPoppedOut != bInPoppedOut)
1438   Записывает в bTransportControlsPoppedOut значение bInPoppedOut
1439   Вызывает SaveConfig()
```

<a id="sym-1093658"></a>

## USequencerSettings::ShouldRestoreTransportControlsPoppedOut

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1443 · function

```
bool USequencerSettings::ShouldRestoreTransportControlsPoppedOut() const
```

AST · строки 1443–1446

```
1445 Возвращает bRestoreTransportControlsPoppedOut
```

<a id="sym-1093659"></a>

## USequencerSettings::SetRestoreTransportControlsPoppedOut

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1448 · function

```
void USequencerSettings::SetRestoreTransportControlsPoppedOut(const bool bInRestorePoppedOut)
```

AST · строки 1448–1455

```
1450 Если (bRestoreTransportControlsPoppedOut != bInRestorePoppedOut)
1452   Записывает в bRestoreTransportControlsPoppedOut значение bInRestorePoppedOut
1453   Вызывает SaveConfig()
```

<a id="sym-1093660"></a>

## USequencerSettings::SetIsSimpleView

Source/Editor/Sequencer/Private/SequencerSettings.cpp, строка 1457 · function

```
void USequencerSettings::SetIsSimpleView(const bool bInSimpleView)
```

AST · строки 1457–1464

```
1459 Если (bSimpleView != bInSimpleView)
1461   Записывает в bSimpleView значение bInSimpleView
1462   Вызывает SaveConfig()
```

<a id="sym-1093661"></a>

## Sequencer::FSequencerSpawnableColumn::GetID

Source/Editor/Sequencer/Private/SequencerSpawnableColumn.cpp, строка 29 · function

```
FName Sequencer::FSequencerSpawnableColumn::GetID()
```

AST · строки 29–33

```
31 Объявляет — static FName IDName("Spawnable");
32 Возвращает IDName
```

<a id="sym-1093662"></a>

## Sequencer::FSequencerSpawnableColumn::GetColumnID

Source/Editor/Sequencer/Private/SequencerSpawnableColumn.cpp, строка 35 · function

```
FName Sequencer::FSequencerSpawnableColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetID()
```

<a id="sym-1093663"></a>

## Sequencer::FSequencerSpawnableColumn::ConstructHeaderRowColumn

Source/Editor/Sequencer/Private/SequencerSpawnableColumn.cpp, строка 40 · function

```
SHeaderRow::FColumn::FArguments Sequencer::FSequencerSpawnableColumn::ConstructHeaderRowColumn()
```

AST · строки 40–54

```
42 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(20.f) .HAlignHeader(HAlign_Left) // Note the icon has some baked in right alignment, so we are compensating here .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Left) // Note the icon has some baked in right alignment, so we are compensating here .VAlignCell(VAlign_Center) .DefaultTooltip(LOCTEXT("SpawnableColumnTooltip", "Whether this actor is spawned by Sequencer")) .HeaderContentPadding(FMargin(0.0)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Sequencer.SpawnableIconOverlay")) ]
```

<a id="sym-1093664"></a>

## Sequencer::FSequencerSpawnableColumn::ConstructRowWidget

Source/Editor/Sequencer/Private/SequencerSpawnableColumn.cpp, строка 56 · function

```
const TSharedRef<SWidget> Sequencer::FSequencerSpawnableColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 56–59

```
58 Возвращает SNew(SImage).Image(this, &FSequencerSpawnableColumn::GetSpawnableIcon, TreeItem)
```

<a id="sym-1093665"></a>

## Sequencer::FSequencerSpawnableColumn::GetSpawnableIcon

Source/Editor/Sequencer/Private/SequencerSpawnableColumn.cpp, строка 61 · function

```
const FSlateBrush * Sequencer::FSequencerSpawnableColumn::GetSpawnableIcon(FSceneOutlinerTreeItemRef TreeItem) const
```

AST · строки 61–81

```
63 Объявляет — static const FSlateBrush* SpawnedBrush = FAppStyle::Get().GetBrush("Sequencer.SpawnableIconOverlay");
64 Объявляет — static const FSlateBrush* ReplaceableBrush = FAppStyle::Get().GetBrush("Sequencer.ReplaceableIconOverlay");
65 Объявляет — static const FSlateBrush* NoSpawnedBrush = FAppStyle::Get().GetBrush("NoBrush");
67 Объявляет — bool bIsSpawned = false;
68 Объявляет — bool bIsPreviewActor = false;
70 Объявляет — static const FName SequencerActorTag(TEXT("SequencerActor"));
71 Объявляет — static const FName SequencerPreviewActorTag(TEXT("SequencerPreviewActor"));
72 Если (const FActorTreeItem* ActorItem = (*TreeItem).CastTo<FActorTreeItem>())
74   Объявляет — AActor* Actor = ActorItem->Actor.Get();
75   Записывает в bIsSpawned значение Actor && Actor->ActorHasTag(SequencerActorTag)
76   Записывает в bIsPreviewActor значение Actor && Actor->ActorHasTag(SequencerPreviewActorTag)
80 Возвращает bIsPreviewActor ? ReplaceableBrush : bIsSpawned ? SpawnedBrush : NoSpawnedBrush
```

<a id="sym-1093666"></a>

## Sequencer::FSequencerSpawnableColumn::FSequencerSpawnableColumn

Source/Editor/Sequencer/Private/SequencerSpawnableColumn.h, строка 27 · function

```
Sequencer::FSequencerSpawnableColumn::FSequencerSpawnableColumn()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1093667"></a>

## Sequencer::FSequencerSpawnableColumn::FSequencerSpawnableColumn

Source/Editor/Sequencer/Private/SequencerSpawnableColumn.h, строка 28 · function

```
Sequencer::FSequencerSpawnableColumn::FSequencerSpawnableColumn(ISceneOutliner & InSceneOutliner)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1093668"></a>

## Sequencer::FSequencerSpawnableColumn::GetID

Source/Editor/Sequencer/Private/SequencerSpawnableColumn.h, строка 30 · prototype

```
FName Sequencer::FSequencerSpawnableColumn::GetID()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093661)

<a id="sym-1093669"></a>

## Sequencer::FSequencerSpawnableColumn::GetColumnID

Source/Editor/Sequencer/Private/SequencerSpawnableColumn.h, строка 32 · prototype

```
FName Sequencer::FSequencerSpawnableColumn::GetColumnID()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093662)

<a id="sym-1093670"></a>

## Sequencer::FSequencerSpawnableColumn::ConstructHeaderRowColumn

Source/Editor/Sequencer/Private/SequencerSpawnableColumn.h, строка 34 · prototype

```
SHeaderRow::FColumn::FArguments Sequencer::FSequencerSpawnableColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093663)

<a id="sym-1093671"></a>

## Sequencer::FSequencerSpawnableColumn::ConstructRowWidget

Source/Editor/Sequencer/Private/SequencerSpawnableColumn.h, строка 36 · prototype

```
const TSharedRef<SWidget> Sequencer::FSequencerSpawnableColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093664)

<a id="sym-1093672"></a>

## Sequencer::FSequencerSpawnableColumn::GetSpawnableIcon

Source/Editor/Sequencer/Private/SequencerSpawnableColumn.h, строка 38 · prototype

```
const FSlateBrush * Sequencer::FSequencerSpawnableColumn::GetSpawnableIcon(FSceneOutlinerTreeItemRef TreeItem) const
```

[Разбор связанной реализации](symbols-1094.md#sym-1093665)

<a id="sym-1093673"></a>

## FSequencerTimeChangedHandler::~FSequencerTimeChangedHandler

Source/Editor/Sequencer/Private/SequencerTimeChangeUndoRedoProxy.cpp, строка 13 · function

```
FSequencerTimeChangedHandler::~FSequencerTimeChangedHandler()
```

AST · строки 13–19

```
15 Если (OnActivateSequenceChangedHandle.IsValid() && WeakSequencer.IsValid())
17   Вызывает WeakSequencer.Pin()->OnActivateSequence().Remove(OnActivateSequenceChangedHandle)
```

<a id="sym-1093674"></a>

## FSequencerTimeChangedHandler::SetSequencer

Source/Editor/Sequencer/Private/SequencerTimeChangeUndoRedoProxy.cpp, строка 21 · function

```
void FSequencerTimeChangedHandler::SetSequencer(TSharedRef<FSequencer> InSequencer)
```

AST · строки 21–30

```
23 Записывает в WeakSequencer значение InSequencer
24 Если (UndoRedoProxy)
26   Записывает в UndoRedoProxy->WeakSequencer значение InSequencer
28 Записывает в OnActivateSequenceChangedHandle значение InSequencer->OnActivateSequence().AddRaw(this, &FSequencerTimeChangedHandler::OnActivateSequenceChanged)
29 Вызывает OnActivateSequenceChanged(InSequencer->GetFocusedTemplateID())
```

<a id="sym-1093675"></a>

## FSequencerTimeChangedHandler::OnActivateSequenceChanged

Source/Editor/Sequencer/Private/SequencerTimeChangeUndoRedoProxy.cpp, строка 32 · function

```
void FSequencerTimeChangedHandler::OnActivateSequenceChanged(FMovieSceneSequenceIDRef ID)
```

AST · строки 32–47

```
34 Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
36   Если (SequencerPtr->GetFocusedMovieSceneSequence() && SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene())
38     Объявляет — using namespace UE::MovieScene;
39     Если (UndoRedoProxy)
41       Записывает в UndoRedoProxy->bTimeWasSet значение false
43     Вызывает MovieSceneModified.Unlink()
44     Вызывает SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene()->UMovieSceneSignedObject::EventHandlers.Link(MovieSceneModified, this)
```

<a id="sym-1093676"></a>

## FSequencerTimeChangedHandler::OnModifiedIndirectly

Source/Editor/Sequencer/Private/SequencerTimeChangeUndoRedoProxy.cpp, строка 49 · function

```
void FSequencerTimeChangedHandler::OnModifiedIndirectly(UMovieSceneSignedObject * Object)
```

AST · строки 49–70

```
51 Если (UndoRedoProxy == nullptr)
53   Завершает вызов без значения
55 Если (Object->IsA<UMovieSceneSection>() && UndoRedoProxy->WeakSequencer.IsValid())
57   Объявляет — FQualifiedFrameTime InTime = UndoRedoProxy->WeakSequencer.Pin()->GetGlobalTime();
59   Если (UndoRedoProxy->bTimeWasSet)
61     Если (!GIsTransacting && (InTime.Time != UndoRedoProxy->Time.Time || InTime.Rate != UndoRedoProxy->Time.Rate))
63       Объявляет — const FScopedTransaction Transaction(LOCTEXT("TimeChanged", "Time Changed"));
64       Вызывает UndoRedoProxy->Modify()
67   Записывает в UndoRedoProxy->bTimeWasSet значение true
68   Записывает в UndoRedoProxy->Time значение InTime
```

<a id="sym-1093677"></a>

## USequencerTimeChangeUndoRedoProxy::PostEditUndo

Source/Editor/Sequencer/Private/SequencerTimeChangeUndoRedoProxy.cpp, строка 72 · function

```
void USequencerTimeChangeUndoRedoProxy::PostEditUndo()
```

AST · строки 72–78

```
74 Если (WeakSequencer.IsValid())
76   Вызывает WeakSequencer.Pin()->SetGlobalTime(Time.Time, true)
```

<a id="sym-1093678"></a>

## USequencerTimeChangeUndoRedoProxy::USequencerTimeChangeUndoRedoProxy

Source/Editor/Sequencer/Private/SequencerTimeChangeUndoRedoProxy.h, строка 23 · function

```
USequencerTimeChangeUndoRedoProxy::USequencerTimeChangeUndoRedoProxy()
```

AST · строки 23–23

```
23 Инициализирует — :bTimeWasSet(false), WeakSequencer(nullptr)
23 Пустое тело функции.
```

<a id="sym-1093679"></a>

## USequencerTimeChangeUndoRedoProxy::~USequencerTimeChangeUndoRedoProxy

Source/Editor/Sequencer/Private/SequencerTimeChangeUndoRedoProxy.h, строка 24 · prototype

```
USequencerTimeChangeUndoRedoProxy::~USequencerTimeChangeUndoRedoProxy()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1093680"></a>

## USequencerTimeChangeUndoRedoProxy::PostEditUndo

Source/Editor/Sequencer/Private/SequencerTimeChangeUndoRedoProxy.h, строка 27 · prototype

```
void USequencerTimeChangeUndoRedoProxy::PostEditUndo()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093677)

Комментарий исходника

```
~ UObject
```

<a id="sym-1093681"></a>

## FSequencerTimeChangedHandler::FSequencerTimeChangedHandler

Source/Editor/Sequencer/Private/SequencerTimeChangeUndoRedoProxy.h, строка 44 · function

```
FSequencerTimeChangedHandler::FSequencerTimeChangedHandler()
```

AST · строки 44–44

```
44 Инициализирует — : UndoRedoProxy(nullptr), WeakSequencer(nullptr)
44 Пустое тело функции.
```

<a id="sym-1093682"></a>

## FSequencerTimeChangedHandler::~FSequencerTimeChangedHandler

Source/Editor/Sequencer/Private/SequencerTimeChangeUndoRedoProxy.h, строка 45 · prototype

```
FSequencerTimeChangedHandler::~FSequencerTimeChangedHandler()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093673)

<a id="sym-1093683"></a>

## FSequencerTimeChangedHandler::OnModifiedIndirectly

Source/Editor/Sequencer/Private/SequencerTimeChangeUndoRedoProxy.h, строка 48 · prototype

```
void FSequencerTimeChangedHandler::OnModifiedIndirectly(UMovieSceneSignedObject *)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093676)

Комментарий исходника

```
~ ISignedObjectEventHandler Interface
```

<a id="sym-1093684"></a>

## FSequencerTimeChangedHandler::SetSequencer

Source/Editor/Sequencer/Private/SequencerTimeChangeUndoRedoProxy.h, строка 50 · prototype

```
void FSequencerTimeChangedHandler::SetSequencer(TSharedRef<FSequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093674)

<a id="sym-1093685"></a>

## FSequencerTimeChangedHandler::OnActivateSequenceChanged

Source/Editor/Sequencer/Private/SequencerTimeChangeUndoRedoProxy.h, строка 51 · prototype

```
void FSequencerTimeChangedHandler::OnActivateSequenceChanged(FMovieSceneSequenceIDRef ID)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093675)

<a id="sym-1093686"></a>

## FSequencerTimeSliderController::FSequencerTimeSliderController

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 84 · function

```
FSequencerTimeSliderController::FSequencerTimeSliderController(const FTimeSliderArgs & InArgs,TWeakPtr<FSequencer> InWeakSequencer)
```

AST · строки 84–108

```
85 Инициализирует — : WeakSequencer(InWeakSequencer) , TimeSliderArgs(InArgs) , DistanceDragged(0.0f) , MouseDragType(DRAG_NONE) , bMouseDownInRegion(false) , bPanning(false) , HoverMarkIndex(INDEX_NONE)
93 Записывает в ScrubFillBrush значение FAppStyle::GetBrush(TEXT("Sequencer.Timeline.ScrubFill"))
94 Записывает в FrameBlockScrubHandleDownBrush значение FAppStyle::GetBrush(TEXT("Sequencer.Timeline.FrameBlockScrubHandle"))
95 Записывает в VanillaScrubHandleDownBrush значение FAppStyle::GetBrush(TEXT("Sequencer.Timeline.ScrubHandle"))
97 Записывает в FontMeasureService значение FSlateApplication::Get().GetRenderer()->GetFontMeasureService().ToSharedPtr()
98 Записывает в SmallLayoutFont значение FCoreStyle::GetDefaultFontStyle("Regular", 10)
99 Записывает в SmallBoldLayoutFont значение FCoreStyle::GetDefaultFontStyle("Bold", 10)
101 Записывает в ContextMenuSuppression значение 0
103 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
104 Если (Sequencer.IsValid())
106   Вызывает Sequencer->OnGlobalTimeChanged().AddRaw(this, &FSequencerTimeSliderController::SetIsEvaluating)
```

<a id="sym-1093687"></a>

## FSequencerTimeSliderController::~FSequencerTimeSliderController

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 110 · function

```
FSequencerTimeSliderController::~FSequencerTimeSliderController()
```

AST · строки 110–117

```
112 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
113 Если (Sequencer.IsValid())
115   Вызывает Sequencer->OnGlobalTimeChanged().RemoveAll(this)
```

<a id="sym-1093688"></a>

## FSequencerTimeSliderController::SnapSequencerTime

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 119 · function

```
FFrameTime FSequencerTimeSliderController::SnapSequencerTime(FFrameTime InTime) const
```

AST · строки 119–152

```
121 Объявляет — using namespace UE::Sequencer;
123 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
124 Если (!Sequencer.IsValid())
126   Возвращает InTime
129 Если (Sequencer->GetSequencerSettings()->GetForceWholeFrames())
131   Если (Sequencer->GetScrubStyle() == ESequencerScrubberStyle::FrameBlock)
134     Записывает в InTime значение ConvertFrameTime(ConvertFrameTime(InTime, GetTickResolution(), GetDisplayRate()).FloorToFrame(), GetDisplayRate(), GetTickResolution())
136   Иначе
139     Записывает в InTime значение FFrameRate::Snap(InTime, GetTickResolution(), GetDisplayRate())
142 Если (Sequencer->GetSequencerSettings()->GetIsSnapEnabled())
144   Объявляет — TViewModelPtr<IClockExtension> Clock = Sequencer->GetViewModel()->GetRootSequenceModel().ImplicitCast();
145   Если (Clock.IsValid() && Clock->SupportsSnapping() && Clock->ShouldSnapFrameTime())
147     Записывает в InTime значение Clock->SnapFrameTime(InTime)
151 Возвращает InTime
```

<a id="sym-1093689"></a>

## FSequencerTimeSliderController::ComputeScrubTimeFromMouse

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 154 · function

```
FFrameTime FSequencerTimeSliderController::ComputeScrubTimeFromMouse(const FGeometry & Geometry,const FPointerEvent & MouseEvent,FScrubRangeToScreen RangeToScreen) const
```

AST · строки 154–176

```
156 Объявляет — FVector2D ScreenSpacePosition = MouseEvent.GetScreenSpacePosition();
157 Объявляет — FVector2D CursorPos = Geometry.AbsoluteToLocal( ScreenSpacePosition );
158 Объявляет — double MouseSeconds = RangeToScreen.LocalXToInput( CursorPos.X );
159 Объявляет — FFrameTime ScrubTime = MouseSeconds * GetTickResolution();
161 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
162 Если (!Sequencer.IsValid())
164   Возвращает ScrubTime
167 Записывает в ScrubTime значение SnapSequencerTime(ScrubTime)
169 Если (Sequencer->GetSequencerSettings()->GetIsSnapEnabled() || MouseEvent.IsShiftDown())
172   Записывает в ScrubTime значение SnapTimeToNearestKey(MouseEvent, RangeToScreen, CursorPos.X, ScrubTime)
175 Возвращает ScrubTime
```

<a id="sym-1093690"></a>

## FSequencerTimeSliderController::ComputeFrameTimeFromMouse

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 178 · function

```
FFrameTime FSequencerTimeSliderController::ComputeFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition,FScrubRangeToScreen RangeToScreen,bool CheckSnapping) const
```

AST · строки 178–199

```
180 Объявляет — FVector2D CursorPos = Geometry.AbsoluteToLocal( ScreenSpacePosition );
181 Объявляет — double MouseValue = RangeToScreen.LocalXToInput( CursorPos.X );
183 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
184 Если (!Sequencer.IsValid())
186   Возвращает MouseValue * GetTickResolution()
189 Если (CheckSnapping && Sequencer->GetSequencerSettings()->GetForceWholeFrames())
191   Объявляет — FFrameNumber SnappedFrameNumber = (MouseValue * GetDisplayRate()).FloorToFrame();
192   Объявляет — FQualifiedFrameTime RoundedPlayFrame = FQualifiedFrameTime(SnappedFrameNumber, GetDisplayRate());
193   Возвращает RoundedPlayFrame.ConvertTo(GetTickResolution())
195 Иначе
197   Возвращает MouseValue * GetTickResolution()
```

<a id="sym-1093691"></a>

## FSequencerTimeSliderController::GetHitTestScrubPixelMetrics

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 201 · function

```
FSequencerTimeSliderController::FScrubberMetrics FSequencerTimeSliderController::GetHitTestScrubPixelMetrics(const FScrubRangeToScreen & RangeToScreen) const
```

AST · строки 201–205

```
203 Объявляет — static const float DragToleranceSlateUnits = 2.f, MouseTolerance = 2.f;
204 Возвращает GetScrubPixelMetrics(FQualifiedFrameTime(TimeSliderArgs.ScrubPosition.Get(), GetTickResolution()), RangeToScreen, DragToleranceSlateUnits + MouseTolerance)
```

<a id="sym-1093692"></a>

## FSequencerTimeSliderController::GetScrubPixelMetrics

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 207 · function

```
FSequencerTimeSliderController::FScrubberMetrics FSequencerTimeSliderController::GetScrubPixelMetrics(const FQualifiedFrameTime & ScrubTime,const FScrubRangeToScreen & RangeToScreen,float DilationPixels) const
```

AST · строки 207–259

```
209 Объявляет — static constexpr float MinScrubSize = 14.f;
210 Объявляет — static constexpr float HalfMinScrubSize = MinScrubSize * .5f;
212 Объявляет — const FFrameRate DisplayRate = GetDisplayRate();
213 Объявляет — const FFrameNumber Frame = ScrubTime.ConvertTo(DisplayRate).FloorToFrame();
215 Объявляет — float FrameStartPixel = RangeToScreen.InputToLocalX(Frame / DisplayRate);
216 Объявляет — float FrameEndPixel = RangeToScreen.InputToLocalX((Frame + 1) / DisplayRate) - 1.f;
218 Объявляет — float RoundedStartPixel = FMath::RoundToInt(FrameStartPixel);
219 Обновляет FrameEndPixel операцией -= с (FrameStartPixel - RoundedStartPixel)
221 Записывает в FrameStartPixel значение RoundedStartPixel
222 Записывает в FrameEndPixel значение FMath::Max(FrameEndPixel, FrameStartPixel + 1)
226 Объявляет — FScrubberMetrics Metrics;
227 Записывает в Metrics.FrameExtentsPx значение TRange<float>( FrameStartPixel - DilationPixels, FrameEndPixel + DilationPixels )
233 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
234 Записывает в Metrics.Style значение Sequencer.IsValid() ? Sequencer->GetScrubStyle() : ESequencerScrubberStyle::Vanilla
239 Записывает в Metrics.bDrawExtents значение Metrics.Style == ESequencerScrubberStyle::FrameBlock
242 Если (Metrics.Style == ESequencerScrubberStyle::Vanilla || FrameEndPixel - FrameStartPixel < MinScrubSize)
245   Записывает в Metrics.Style значение ESequencerScrubberStyle::Vanilla
247   Объявляет — const float ScrubPixel = RangeToScreen.InputToLocalX(ScrubTime.AsSeconds());
248   Записывает в Metrics.HandleRangePx значение TRange<float>( ScrubPixel - HalfMinScrubSize - DilationPixels, ScrubPixel + HalfMinScrubSize + DilationPixels )
253 Иначе
255   Записывает в Metrics.HandleRangePx значение Metrics.FrameExtentsPx
258 Возвращает Metrics
```

<a id="sym-1093693"></a>

## FSequencerTimeSliderController::DrawTicks

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 261 · function

```
void FSequencerTimeSliderController::DrawTicks(FSlateWindowElementList & OutDrawElements,const TRange<double> & ViewRange,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

AST · строки 261–279

```
263 Объявляет — using namespace UE::Sequencer;
265 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
266 Если (!Sequencer.IsValid())
268   Завершает вызов без значения
271 Объявляет — TViewModelPtr<IClockExtension> Clock = Sequencer->GetViewModel()->GetRootSequenceModel().ImplicitCast();
273 Если (Clock && Clock->DrawTicks(Sequencer, OutDrawElements, ViewRange, RangeToScreen, InArgs))
275   Завершает вызов без значения
278 Вызывает DrawLinearTicks(OutDrawElements, ViewRange, RangeToScreen, InArgs)
```

<a id="sym-1093694"></a>

## FSequencerTimeSliderController::DrawLinearTicks

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 281 · function

```
void FSequencerTimeSliderController::DrawLinearTicks(FSlateWindowElementList & OutDrawElements,const TRange<double> & ViewRange,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

AST · строки 281–374

```
283 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
284 Если (!Sequencer.IsValid())
286   Завершает вызов без значения
289 Объявляет — FFrameRate TickResolution = GetTickResolution();
290 Объявляет — FFrameRate DisplayRate = GetDisplayRate();
291 Объявляет — FPaintGeometry PaintGeometry = InArgs.AllottedGeometry.ToPaintGeometry();
292 Объявляет — FSlateFontInfo TickFrameFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
294 Объявляет — double MajorGridStep = 0.0;
295 Объявляет — int32 MinorDivisions = 0;
296 Если (!Sequencer->GetGridMetrics(InArgs.AllottedGeometry.Size.X, ViewRange.GetLowerBoundValue(), ViewRange.GetUpperBoundValue(), MajorGridStep, MinorDivisions))
298   Завершает вызов без значения
301 Если (InArgs.bOnlyDrawMajorTicks)
303   Записывает в MinorDivisions значение 0
306 Объявляет — TArray<FVector2D> LinePoints;
307 Вызывает LinePoints.SetNumUninitialized(2)
309 Объявляет — const bool bAntiAliasLines = false;
311 Объявляет — const double FirstMajorLine = FMath::FloorToDouble(ViewRange.GetLowerBoundValue() / MajorGridStep) * MajorGridStep;
312 Объявляет — const double LastMajorLine = FMath::CeilToDouble(ViewRange.GetUpperBoundValue() / MajorGridStep) * MajorGridStep;
314 Объявляет — const float FlooredScrubPx = RangeToScreen.InputToLocalX(ConvertFrameTime(TimeSliderArgs.ScrubPosition.Get(), TickResolution, GetDisplayRate()).FloorToFrame() / DisplayRate);
316 Объявляет — TSharedPtr<INumericTypeInterface<double>> NumericTypeInterface = Sequencer->GetNumericTypeInterface();
318 Цикл — for (double CurrentMajorLine = FirstMajorLine; CurrentMajorLine < LastMajorLine; CurrentMajorLine += MajorGridStep)
320   Объявляет — float MajorLinePx = RangeToScreen.InputToLocalX( CurrentMajorLine );
322   Записывает в LinePoints[0] значение FVector2D( MajorLinePx, InArgs.TickOffset )
323   Записывает в LinePoints[1] значение FVector2D( MajorLinePx, InArgs.TickOffset + InArgs.MajorTickHeight )
326   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, PaintGeometry, LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
336   Если (!InArgs.bOnlyDrawMajorTicks && !FMath::IsNearlyEqual(MajorLinePx, FlooredScrubPx, 3.f))
338     Объявляет — FString FrameString = NumericTypeInterface->ToString((CurrentMajorLine * TickResolution).RoundToFrame().Value);
341     Объявляет — FVector2D TextOffset( MajorLinePx + 5.f, InArgs.bMirrorLabels ? 1.f : FMath::Abs( InArgs.AllottedGeometry.Size.Y - (InArgs.MajorTickHeight+3.f) ) );
342     Вызывает FSlateDrawElement::MakeText( OutDrawElements, InArgs.StartLayer+1, InArgs.AllottedGeometry.ToPaintGeometry( InArgs.AllottedGeometry.Size, FSlateLayoutTransform(TextOffset) ), FrameString, TickFrameFont, InArgs.DrawEffects, InArgs.TickColor*0.65f )
353   Цикл — for (int32 Step = 1; Step < MinorDivisions; ++Step)
356     Объявляет — const float MinorTickHeight = ( (MinorDivisions % 2 == 0) && (Step % (MinorDivisions/2)) == 0 ) ? 6.0f : 2.0f;
357     Объявляет — const float MinorLinePx = RangeToScreen.InputToLocalX( CurrentMajorLine + Step*MajorGridStep/MinorDivisions );
359     Записывает в LinePoints[0] значение FVector2D(MinorLinePx, InArgs.bMirrorLabels ? 0.0f : FMath::Abs( InArgs.AllottedGeometry.Size.Y - MinorTickHeight ) )
360     Записывает в LinePoints[1] значение FVector2D(MinorLinePx, LinePoints[0].Y + MinorTickHeight)
363     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, PaintGeometry, LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
```

<a id="sym-1093695"></a>

## FSequencerTimeSliderController::DrawHorizontalTrackSeparatorLines

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 376 · function

```
void FSequencerTimeSliderController::DrawHorizontalTrackSeparatorLines(FSlateWindowElementList & OutDrawElements,FDrawTickArgs & InArgs) const
```

AST · строки 376–452

```
378 Объявляет — using namespace UE::Sequencer;
380 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
381 Если (!Sequencer.IsValid())
383   Завершает вызов без значения
386 Объявляет — const TSharedPtr<SSequencer> SequencerWidget = Sequencer->GetUnderlyingSequencerWidget();
387 Если (!SequencerWidget.IsValid())
389   Завершает вызов без значения
392 Объявляет — const TSharedPtr<SOutlinerView> TreeViewWidget = SequencerWidget->GetTreeView();
393 Если (!TreeViewWidget.IsValid())
395   Завершает вызов без значения
398 Объявляет — const TSharedPtr<SOutlinerView> OutlinerViewWidget = Sequencer->GetOutlinerViewWidget();
399 Если (!OutlinerViewWidget.IsValid())
401   Завершает вызов без значения
404 Объявляет — TArray<TViewModelPtr<IOutlinerExtension>> VisibleItems;
405 Вызывает OutlinerViewWidget->GetVisibleItems(VisibleItems)
407 Перебор — for (const TViewModelPtr<IOutlinerExtension>& Item : VisibleItems)
409   Объявляет — FViewModelPtr ItemModel = Item.AsModel();
411   Если (!ItemModel.IsValid() || ItemModel->IsA<FOutlinerSpacer>())
413     Переходит к следующей итерации — continue;
417   Объявляет — const TViewModelPtr<IGeometryExtension> GeometryExtension = ItemModel->CastThisShared<IGeometryExtension>();
418   Если (!GeometryExtension.IsValid())
420     Переходит к следующей итерации — continue;
423   Если (const TSharedPtr<FViewModel> NextSibling = ItemModel->GetNextSibling())
425     Объявляет — const TViewModelPtr<IGeometryExtension> NextSiblingGeometry = NextSibling->CastThisShared<IGeometryExtension>();
426     Если (!NextSiblingGeometry.IsValid())
428       Переходит к следующей итерации — continue;
433   Объявляет — const FVirtualGeometry ItemGeometry = GeometryExtension->GetVirtualGeometry();
434   Объявляет — const float ItemBottom = TreeViewWidget->VirtualToPhysical(ItemGeometry.GetTop() + ItemGeometry.GetNestedHeight());
437   Объявляет — TArray<FVector2D> LinePoints;
438   Вызывает LinePoints.AddUninitialized(2)
439   Записывает в LinePoints[0] значение FVector2D(0.f, ItemBottom)
440   Записывает в LinePoints[1] значение FVector2D(InArgs.AllottedGeometry.Size.X, ItemBottom)
442   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry(), LinePoints, InArgs.DrawEffects, InArgs.TickColor, false )
```

<a id="sym-1093696"></a>

## FSequencerTimeSliderController::DrawScalingAnchors

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 454 · function

```
int32 FSequencerTimeSliderController::DrawScalingAnchors(const FGeometry & AllottedGeometry,const FScrubRangeToScreen & RangeToScreen,FSlateWindowElementList & OutDrawElements,int32 LayerId,const ESlateDrawEffect & DrawEffects) const
```

AST · строки 454–502

```
456 Объявляет — UMovieSceneScalingAnchors* Anchors = WeakSequencer.Pin()->GetFocusedMovieSceneSequence()->GetMovieScene()->FindDecoration<UMovieSceneScalingAnchors>();
457 Если (!Anchors || !WeakSequencer.Pin()->GetSequencerSettings()->GetShowScalingAnchors())
459   Возвращает LayerId
462 Объявляет — TArray<FVector2f> LinePoints;
463 Перебор — for (const TPair<FGuid, FMovieSceneScalingAnchor>& Pair : Anchors->GetCurrentAnchors())
465   Объявляет — const double StartSeconds = Pair.Value.Position / GetTickResolution();
466   Объявляет — const float StartLinePos = RangeToScreen.InputToLocalX(StartSeconds);
468   Вызывает LinePoints.Reset(2)
469   Вызывает LinePoints.Emplace(FVector2f(StartLinePos, 0.0f))
470   Вызывает LinePoints.Emplace(FVector2f(StartLinePos, FMath::FloorToFloat(AllottedGeometry.Size.Y)))
472   Вызывает FSlateDrawElement::MakeDashedLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), MoveTemp(LinePoints), DrawEffects, FLinearColor::Yellow.CopyWithNewOpacity(0.25f) )
481   Если (Pair.Value.Duration > 0)
483     Объявляет — const double EndSeconds = (Pair.Value.Position + Pair.Value.Duration) / GetTickResolution();
484     Объявляет — const float EndLinePos = RangeToScreen.InputToLocalX(EndSeconds);
486     Вызывает LinePoints.Reset(2)
487     Вызывает LinePoints.Emplace(FVector2f(EndLinePos, 0.0f))
488     Вызывает LinePoints.Emplace(FVector2f(EndLinePos, FMath::FloorToFloat(AllottedGeometry.Size.Y)))
490     Вызывает FSlateDrawElement::MakeDashedLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), MoveTemp(LinePoints), DrawEffects, FLinearColor::Yellow.CopyWithNewOpacity(0.25f) )
501 Возвращает LayerId + 1
```

<a id="sym-1093697"></a>

## FSequencerTimeSliderController::DrawMarkedFrames

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 504 · function

```
int32 FSequencerTimeSliderController::DrawMarkedFrames(const FGeometry & InGeometry,const FScrubRangeToScreen & InRangeToScreen,FSlateWindowElementList & OutDrawElements,int32 LayerId,const ESlateDrawEffect & InDrawEffects,bool bInDrawLabels) const
```

AST · строки 504–628

```
511 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
512 Если (!Sequencer.IsValid())
514   Возвращает LayerId
517 Объявляет — const USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
518 Если (!SequencerSettings)
520   Возвращает LayerId
523 Если (!SequencerSettings->GetShowMarkedFrames())
525   Возвращает LayerId
528 Объявляет — using namespace UE::Sequencer;
530 Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = TimeSliderArgs.MarkedFrames.Get();
531 Объявляет — const TArray<FMovieSceneMarkedFrame>& GlobalMarkedFrames = TimeSliderArgs.GlobalMarkedFrames.Get();
532 Если (MarkedFrames.Num() < 1 && GlobalMarkedFrames.Num() < 1)
534   Возвращает LayerId
537 Объявляет — const FMarkedFrameSelection& SelectedMarkedFrames = Sequencer->GetViewModel()->GetSelection()->MarkedFrames;
538 Объявляет — const FLinearColor DefaultMarkedFrameColor = SequencerSettings->GetMarkedFrameColor();
540 Объявляет — auto DrawFrameMarkers = ([=, this](const TArray<FMovieSceneMarkedFrame>& InMarkedFrames, FSlateWindowElementList& DrawElements, bool bIsGlobal) { for (int32 MarkIndex = 0; MarkIndex < InMarkedFrames.Num(); ++MarkIndex) { const FMovieSceneMarkedFrame& MarkedFrame(InMarkedFrames[MarkIndex]); double Seconds = MarkedFrame.FrameNumber / GetTickResolution(); const bool bIsHovered = (!bIsGlobal && HoverMarkIndex == MarkIndex); const bool bIsSelected = (!bIsGlobal && SelectedMarkedFrames.IsSelected(MarkIndex)); // Get a selected color that's the marked frame color but at full opacity, full brightness, and a bit desaturated if it's // already bright to begin with. const FLinearColor MarkedFrameColor = MarkedFrame.bUseCustomColor ? MarkedFrame.CustomColor : DefaultMarkedFrameColor; const FLinearColor MarkedFrameColorHSV = MarkedFrameColor.CopyWithNewOpacity(1.f).LinearRGBToHSV(); const FLinearColor SelectedColor = FLinearColor::LerpUsingHSV( MarkedFrameColorHSV, FLinearColor( MarkedFrameColorHSV.R, MarkedFrameColorHSV.G * (1.f - MarkedFrameColorHSV.B), 1.f), 0.5f) .HSVToLinearRGB(); const FLinearColor DrawColor = bIsGlobal ? MarkedFrameColor.Desaturate(0.25f) : (bIsSelected ? SelectedColor : MarkedFrameColor); const float LinePos = InRangeToScreen.InputToLocalX(Seconds); TArray<FVector2D> LinePoints; LinePoints.AddUninitialized(2); LinePoints[0] = FVector2D(LinePos, 0.0f); LinePoints[1] = FVector2D(LinePos, FMath::FloorToFloat(InGeometry.Size.Y)); FSlateDrawElement::MakeLines( DrawElements, LayerId + 1, InGeometry.ToPaintGeometry(), LinePoints, InDrawEffects, DrawColor, false, (bIsHovered || bIsSelected) ? 2.f : 1.f ); FString LabelString = MarkedFrame.Label; if (bInDrawLabels && !LabelString.IsEmpty()) { // Draw the label next to the marked frame line bool bDrawLeft; FVector2D TextPosition, TextSize; GetMarkLabelGeometry(InGeometry, InRangeToScreen, MarkedFrame, TextPosition, TextSize, bDrawLeft); const FSlateBrush* LabelBrush = bDrawLeft ? FAppStyle::GetBrush(TEXT("Sequencer.MarkedFrame.LabelLeft")) : FAppStyle::GetBrush(TEXT("Sequencer.MarkedFrame.LabelRight")); if (bIsHovered || bIsSelected) { FSlateDrawElement::MakeBox( DrawElements, LayerId + 1, InGeometry.ToPaintGeometry( TextSize + ScrubConstants::MarkLabelBoxMargin + ScrubConstants::MarkLabelBoxWideMargin, FSlateLayoutTransform(FVector2D(LinePos, 0.f))), LabelBrush, InDrawEffects, DrawColor.CopyWithNewOpacity(0.3f) ); } FSlateDrawElement::MakeText( DrawElements, LayerId + 1, InGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextPosition)), LabelString, (bIsHovered || bIsSelected) ? SmallBoldLayoutFont : SmallLayoutFont, InDrawEffects, DrawColor ); } } });
624 Вызывает DrawFrameMarkers(GlobalMarkedFrames, OutDrawElements, true)
625 Вызывает DrawFrameMarkers(MarkedFrames, OutDrawElements, false)
627 Возвращает LayerId + 1
```

<a id="sym-1093698"></a>

## FSequencerTimeSliderController::DrawMarkedFrames::__anon1c5e4cf10102

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 542 · function

```
FSequencerTimeSliderController::DrawMarkedFrames::__anon1c5e4cf10102(const TArray<FMovieSceneMarkedFrame>& InMarkedFrames, FSlateWindowElementList& DrawElements, bool bIsGlobal)
```

Лямбда AST · строки 542–622

```
540 Захват лямбды — [=, this]
543 Цикл — for (int32 MarkIndex = 0; MarkIndex < InMarkedFrames.Num(); ++MarkIndex)
545   Объявляет — const FMovieSceneMarkedFrame& MarkedFrame(InMarkedFrames[MarkIndex]);
546   Объявляет — double Seconds = MarkedFrame.FrameNumber / GetTickResolution();
548   Объявляет — const bool bIsHovered = (!bIsGlobal && HoverMarkIndex == MarkIndex);
549   Объявляет — const bool bIsSelected = (!bIsGlobal && SelectedMarkedFrames.IsSelected(MarkIndex));
553   Объявляет — const FLinearColor MarkedFrameColor = MarkedFrame.bUseCustomColor ? MarkedFrame.CustomColor : DefaultMarkedFrameColor;
554   Объявляет — const FLinearColor MarkedFrameColorHSV = MarkedFrameColor.CopyWithNewOpacity(1.f).LinearRGBToHSV();
555   Объявляет — const FLinearColor SelectedColor = FLinearColor::LerpUsingHSV( MarkedFrameColorHSV, FLinearColor( MarkedFrameColorHSV.R, MarkedFrameColorHSV.G * (1.f - MarkedFrameColorHSV.B), 1.f), 0.5f) .HSVToLinearRGB();
564   Объявляет — const FLinearColor DrawColor = bIsGlobal ? MarkedFrameColor.Desaturate(0.25f) : (bIsSelected ? SelectedColor : MarkedFrameColor);
567   Объявляет — const float LinePos = InRangeToScreen.InputToLocalX(Seconds);
569   Объявляет — TArray<FVector2D> LinePoints;
570   Вызывает LinePoints.AddUninitialized(2)
571   Записывает в LinePoints[0] значение FVector2D(LinePos, 0.0f)
572   Записывает в LinePoints[1] значение FVector2D(LinePos, FMath::FloorToFloat(InGeometry.Size.Y))
574   Вызывает FSlateDrawElement::MakeLines( DrawElements, LayerId + 1, InGeometry.ToPaintGeometry(), LinePoints, InDrawEffects, DrawColor, false, (bIsHovered || bIsSelected) ? 2.f : 1.f )
585   Объявляет — FString LabelString = MarkedFrame.Label;
586   Если (bInDrawLabels && !LabelString.IsEmpty())
589     Объявляет — bool bDrawLeft;
590     Объявляет — FVector2D TextPosition, TextSize;
591     Вызывает GetMarkLabelGeometry(InGeometry, InRangeToScreen, MarkedFrame, TextPosition, TextSize, bDrawLeft)
593     Объявляет — const FSlateBrush* LabelBrush = bDrawLeft ? FAppStyle::GetBrush(TEXT("Sequencer.MarkedFrame.LabelLeft")) : FAppStyle::GetBrush(TEXT("Sequencer.MarkedFrame.LabelRight"));
597     Если (bIsHovered || bIsSelected)
599       Вызывает FSlateDrawElement::MakeBox( DrawElements, LayerId + 1, InGeometry.ToPaintGeometry( TextSize + ScrubConstants::MarkLabelBoxMargin + ScrubConstants::MarkLabelBoxWideMargin, FSlateLayoutTransform(FVector2D(LinePos, 0.f))), LabelBrush, InDrawEffects, DrawColor.CopyWithNewOpacity(0.3f) )
611     Вызывает FSlateDrawElement::MakeText( DrawElements, LayerId + 1, InGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextPosition)), LabelString, (bIsHovered || bIsSelected) ? SmallBoldLayoutFont : SmallLayoutFont, InDrawEffects, DrawColor )
```

<a id="sym-1093699"></a>

## FSequencerTimeSliderController::DrawVerticalFrames

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 630 · function

```
int32 FSequencerTimeSliderController::DrawVerticalFrames(const FGeometry & AllottedGeometry,const FScrubRangeToScreen & RangeToScreen,FSlateWindowElementList & OutDrawElements,int32 LayerId,const ESlateDrawEffect & DrawEffects) const
```

AST · строки 630–660

```
632 Объявляет — TSet<FFrameNumber> VerticalFrames = TimeSliderArgs.VerticalFrames.Get();
633 Если (VerticalFrames.Num() < 1)
635   Возвращает LayerId
638 Перебор — for (FFrameNumber TickFrame : VerticalFrames)
640   Объявляет — double Seconds = TickFrame / GetTickResolution();
642   Объявляет — const float LinePos = RangeToScreen.InputToLocalX(Seconds);
643   Объявляет — TArray<FVector2D> LinePoints;
644   Вызывает LinePoints.AddUninitialized(2)
645   Записывает в LinePoints[0] значение FVector2D(LinePos, 0.0f)
646   Записывает в LinePoints[1] значение FVector2D(LinePos, FMath::FloorToFloat(AllottedGeometry.Size.Y))
648   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, FLinearColor(0.7f, 0.7f, 0.f, 0.4f), false )
659 Возвращает LayerId + 1
```

<a id="sym-1093700"></a>

## FSequencerTimeSliderController::OnPaintTimeSlider

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 662 · function

```
int32 FSequencerTimeSliderController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 662–860

```
664 Объявляет — using namespace UE::Sequencer;
666 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
667 Если (!Sequencer.IsValid())
669   Возвращает LayerId
672 Объявляет — const bool bEnabled = bParentEnabled;
673 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
675 Объявляет — TRange<double> LocalViewRange = GetViewRange();
676 Объявляет — const float LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
677 Объявляет — const float LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
678 Объявляет — const float LocalSequenceLength = LocalViewRangeMax-LocalViewRangeMin;
680 Объявляет — FVector2D Scale = FVector2D(1.0f,1.0f);
681 Если ( LocalSequenceLength > 0)
683   Объявляет — FScrubRangeToScreen RangeToScreen( LocalViewRange, AllottedGeometry.Size );
686   Объявляет — float MajorTickHeight = 9.0f;
688   Объявляет — TViewModelPtr<IClockExtension> Clock = Sequencer->GetViewModel()->GetRootSequenceModel().ImplicitCast();
689   Если (Clock)
691     Записывает в MajorTickHeight значение Clock->GetCustomMajorTickSize(Sequencer)
694   Объявляет — FDrawTickArgs Args;
696   Записывает в Args.AllottedGeometry значение AllottedGeometry
697   Записывает в Args.bMirrorLabels значение bMirrorLabels
698   Записывает в Args.bOnlyDrawMajorTicks значение false
699   Записывает в Args.TickColor значение FLinearColor::White
700   Записывает в Args.CullingRect значение MyCullingRect
701   Записывает в Args.DrawEffects значение DrawEffects
702   Записывает в Args.StartLayer значение LayerId
703   Записывает в Args.TickOffset значение bMirrorLabels ? 0.0f : FMath::Abs( AllottedGeometry.Size.Y - MajorTickHeight )
704   Записывает в Args.MajorTickHeight значение MajorTickHeight
707   Вызывает DrawTicks( OutDrawElements, LocalViewRange, RangeToScreen, Args )
710   Объявляет — FPaintPlaybackRangeArgs PlaybackRangeArgs( bMirrorLabels ? FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_L") : FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Top_L"), bMirrorLabels ? FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_R") : FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Top_R"), 6.f );
716   Записывает в LayerId значение DrawPlaybackRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PlaybackRangeArgs)
717   Записывает в LayerId значение DrawSubSequenceRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PlaybackRangeArgs)
719   Записывает в PlaybackRangeArgs.SolidFillOpacity значение 0.05f
720   Записывает в LayerId значение DrawSelectionRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PlaybackRangeArgs)
723   Объявляет — FQualifiedFrameTime ScrubPosition = FQualifiedFrameTime(TimeSliderArgs.ScrubPosition.Get(), GetTickResolution());
724   Объявляет — FScrubberMetrics ScrubMetrics = GetScrubPixelMetrics(ScrubPosition, RangeToScreen);
725   Объявляет — const float HandleStart = ScrubMetrics.HandleRangePx.GetLowerBoundValue();
726   Объявляет — const float HandleEnd = ScrubMetrics.HandleRangePx.GetUpperBoundValue();
728   Объявляет — const int32 ArrowLayer = LayerId + 2;
729   Объявляет — FPaintGeometry MyGeometry = AllottedGeometry.ToPaintGeometry( FVector2f( HandleEnd - HandleStart, AllottedGeometry.Size.Y-1.f ), FSlateLayoutTransform(FVector2f( HandleStart, 1.f )) );
733   Объявляет — FTimeWarpTrackExtension* TimeWarpExtension = Sequencer->GetViewModel()->GetRootSequenceModel()->GetSharedData()->CastDynamic<FTimeWarpTrackExtension>();
734   Объявляет — const FTimeWarpTrackModel* ActiveTimeWarpTrack = TimeWarpExtension ? TimeWarpExtension->GetActiveTimeWarpTrack() : nullptr;
736   Объявляет — const bool bIsWarped = (Sequencer->GetSequencerSettings()->GetTimeWarpDisplayMode() == ESequencerTimeWarpDisplay::WarpedTime && ActiveTimeWarpTrack != nullptr);
737   Объявляет — FLinearColor ScrubColor = bIsWarped ? FStyleColors::AccentOrange.GetSpecifiedColor() : FStyleColors::AccentRed.GetSpecifiedColor();
741   Если (!bIsEvaluating)
743     Записывает в ScrubColor значение FStyleColors::AccentYellow.GetSpecifiedColor().CopyWithNewOpacity(.7f)
746   Объявляет — const FSlateBrush* Brush = ScrubMetrics.Style == ESequencerScrubberStyle::Vanilla ? VanillaScrubHandleDownBrush : FrameBlockScrubHandleDownBrush;
750   Если (bMirrorLabels)
752     Объявляет — FSlateRenderTransform FlipTransform(FScale2f(1.f, -1.f), FVector2f(0.f, AllottedGeometry.Size.Y));
753     Вызывает MyGeometry.SetRenderTransform( Concatenate( FlipTransform, MyGeometry.GetAccumulatedRenderTransform() ) )
760   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ArrowLayer, MyGeometry, Brush, DrawEffects, ScrubColor )
769   Записывает в LayerId значение DrawMarkedFrames(AllottedGeometry, RangeToScreen, OutDrawElements, LayerId, DrawEffects, true)
773   Объявляет — TArray<FMovieSceneSequenceID> ParentChain = TimeSliderArgs.ScrubPositionParentChain.Get();
774   Объявляет — const bool bValidScrubPosition = TimeSliderArgs.ScrubPositionParent.Get() != MovieSceneSequenceID::Invalid && ParentChain.Contains(TimeSliderArgs.ScrubPositionParent.Get()) && TimeSliderArgs.ScrubPositionParent.Get() != Sequencer->GetFocusedTemplateID();
775   Объявляет — const FString ScrubPositionString = bValidScrubPosition ? FString::Format(TEXT("{0} : "), { TimeSliderArgs.ScrubPositionText.Get() }) : FString();
776   Объявляет — const FString LocalFrameString = Sequencer->GetNumericTypeInterface()->ToString(ScrubPosition.Time.GetFrame().Value);
777   Объявляет — const FString FullString = !ScrubPositionString.IsEmpty() ? FString::Join(TArray<FString>() = { ScrubPositionString, LocalFrameString }, TEXT(" ")) : LocalFrameString;
779   Объявляет — const FVector2D ScrubPositionTextSize = FontMeasureService->Measure(ScrubPositionString, SmallLayoutFont);
780   Объявляет — const FVector2D LocalFrameTextSize = FontMeasureService->Measure(LocalFrameString, SmallLayoutFont);
781   Объявляет — const FVector2D FullTextSize = FontMeasureService->Measure(FullString, SmallLayoutFont);
784   Объявляет — static const float TextOffsetPx = 2.f;
785   Объявляет — const bool bDrawLeft = (AllottedGeometry.Size.X - HandleEnd) < (FullTextSize.X + 14.f) - TextOffsetPx;
787   Объявляет — float TextPosition = bDrawLeft ? HandleStart - FullTextSize.X - TextOffsetPx : HandleEnd + TextOffsetPx;
788   Объявляет — FVector2D TextOffset = FVector2D(TextPosition, Args.bMirrorLabels ? Args.AllottedGeometry.Size.Y - FullTextSize.Y : 0.f);
789   Если (!ScrubPositionString.IsEmpty())
791     Объявляет — FLinearColor TextColor = FLinearColor::Yellow;
793     Вызывает FSlateDrawElement::MakeText( OutDrawElements, Args.StartLayer + 1, Args.AllottedGeometry.ToPaintGeometry(FullTextSize, FSlateLayoutTransform(TextOffset)), ScrubPositionString, SmallLayoutFont, Args.DrawEffects, TextColor )
803     Записывает в TextPosition значение TextPosition + ScrubPositionTextSize.X
804     Записывает в TextOffset значение FVector2D(TextPosition, Args.bMirrorLabels ? Args.AllottedGeometry.Size.Y - FullTextSize.Y : 0.f)
807   Вызывает FSlateDrawElement::MakeText( OutDrawElements, Args.StartLayer+1, Args.AllottedGeometry.ToPaintGeometry(LocalFrameTextSize, FSlateLayoutTransform(TextOffset) ), LocalFrameString, SmallLayoutFont, Args.DrawEffects, Args.TickColor )
818   Если (MouseDragType == DRAG_SETTING_RANGE && MouseDownPosition.IsSet() && LastMousePosition.IsSet())
820     Объявляет — FFrameRate Resolution = GetTickResolution();
821     Объявляет — FFrameTime MouseDownTime[2];
823     Объявляет — FScrubRangeToScreen MouseDownRange(GetViewRange(), MouseDownGeometry.Size);
824     Записывает в MouseDownTime[0] значение ComputeFrameTimeFromMouse(MouseDownGeometry, MouseDownPosition.GetValue(), MouseDownRange)
825     Записывает в MouseDownTime[1] значение ComputeFrameTimeFromMouse(MouseDownGeometry, LastMousePosition.GetValue(), MouseDownRange)
827     Объявляет — float MouseStartPosX = RangeToScreen.InputToLocalX(MouseDownTime[0] / Resolution);
828     Объявляет — float MouseEndPosX = RangeToScreen.InputToLocalX(MouseDownTime[1] / Resolution);
830     Объявляет — float RangePosX = MouseStartPosX < MouseEndPosX ? MouseStartPosX : MouseEndPosX;
831     Объявляет — float RangeSizeX = FMath::Abs(MouseStartPosX - MouseEndPosX);
833     Объявляет — FPaintGeometry PaintGeom = AllottedGeometry.ToPaintGeometry( FVector2f(RangeSizeX, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(RangePosX, 0.f)) );
835     Если (bMirrorLabels)
837       Объявляет — FSlateRenderTransform FlipTransform(FScale2f(1.f, -1.f), FVector2f(0.f, AllottedGeometry.Size.Y));
838       Вызывает PaintGeom.SetRenderTransform( Concatenate( FlipTransform, PaintGeom.GetAccumulatedRenderTransform() ) )
846     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+1, PaintGeom, VanillaScrubHandleDownBrush, DrawEffects, MouseStartPosX < MouseEndPosX ? FLinearColor(0.5f, 0.5f, 0.5f) : FLinearColor(0.25f, 0.3f, 0.3f) )
856   Возвращает ArrowLayer
859 Возвращает LayerId
```

<a id="sym-1093701"></a>

## FSequencerTimeSliderController::DrawSelectionRange

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 862 · function

```
int32 FSequencerTimeSliderController::DrawSelectionRange(const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & InRangeToScreen,const FPaintPlaybackRangeArgs & InRangeArgs) const
```

AST · строки 862–924

```
869 Объявляет — const TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / GetTickResolution();
870 Если (SelectionRange.IsEmpty())
872   Возвращает LayerId
875 Объявляет — const float SelectionRangeL = InRangeToScreen.InputToLocalX(SelectionRange.GetLowerBoundValue());
876 Объявляет — const float SelectionRangeR = InRangeToScreen.InputToLocalX(SelectionRange.GetUpperBoundValue()) - 1.f;
878 Объявляет — const FLinearColor DrawColor = FAppStyle::GetSlateColor(TEXT("SelectionColor")).GetColor(FWidgetStyle());
879 Объявляет — const float SelectionWidth = FMath::Max(0.f, SelectionRangeR - SelectionRangeL);
881 Если (InRangeArgs.SolidFillOpacity > 0.f && SelectionWidth > 0.f)
883   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, InGeometry.ToPaintGeometry( FVector2f(SelectionWidth, InGeometry.Size.Y), FSlateLayoutTransform(FVector2f(SelectionRangeL, 0.f)) ), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, DrawColor.CopyWithNewOpacity(InRangeArgs.SolidFillOpacity) )
896 Объявляет — const float BrushWidth = FMath::Max(1.f, InRangeArgs.BrushWidth);
897 Объявляет — const float EndBrushX = FMath::Max(SelectionRangeL, SelectionRangeR - BrushWidth);
899 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, InGeometry.ToPaintGeometry( FVector2f(BrushWidth, InGeometry.Size.Y), FSlateLayoutTransform(FVector2f(SelectionRangeL, 0.f)) ), InRangeArgs.StartBrush, ESlateDrawEffect::None, DrawColor )
911 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, InGeometry.ToPaintGeometry( FVector2f(BrushWidth, InGeometry.Size.Y), FSlateLayoutTransform(FVector2f(EndBrushX, 0.f)) ), InRangeArgs.EndBrush, ESlateDrawEffect::None, DrawColor )
923 Возвращает LayerId + 1
```

<a id="sym-1093702"></a>

## FSequencerTimeSliderController::DrawPlaybackRange

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 926 · function

```
int32 FSequencerTimeSliderController::DrawPlaybackRange(const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & InRangeToScreen,const FPaintPlaybackRangeArgs & InRangeArgs) const
```

AST · строки 926–936

```
933 Объявляет — const int32 NewLayerId = DrawPlaybackRangeMarkers(InGeometry, InCullingRect, OutDrawElements, LayerId, InRangeToScreen, InRangeArgs);
934 Вызывает DrawPlaybackRangeExcludedRegions(InGeometry, InCullingRect, OutDrawElements, LayerId, InRangeToScreen, InRangeArgs)
935 Возвращает NewLayerId
```

<a id="sym-1093703"></a>

## FSequencerTimeSliderController::DrawPlaybackRangeMarkers

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 938 · function

```
int32 FSequencerTimeSliderController::DrawPlaybackRangeMarkers(const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & InRangeToScreen,const FPaintPlaybackRangeArgs & InRangeArgs) const
```

AST · строки 938–1008

```
945 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
946 Если (!Sequencer.IsValid())
948   Возвращает LayerId
951 Объявляет — const USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
952 Если (!SequencerSettings)
954   Возвращает LayerId
957 Если (!TimeSliderArgs.PlaybackRange.IsSet())
959   Возвращает LayerId
962 Объявляет — const TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
963 Объявляет — const FFrameRate TickResolution = GetTickResolution();
965 Объявляет — float PlaybackRangeL = InRangeToScreen.InputToLocalX(PlaybackRange.GetLowerBoundValue() / TickResolution);
966 Объявляет — float PlaybackRangeR = InRangeToScreen.InputToLocalX(PlaybackRange.GetUpperBoundValue() / TickResolution) - 1.f;
968 Объявляет — const float BrushWidth = FMath::Max(1.f, InRangeArgs.BrushWidth);
969 Объявляет — const float EndBrushX = FMath::Max(PlaybackRangeL, PlaybackRangeR - BrushWidth);
971 Объявляет — const FLinearColor PlaybackRangeStartColor = SequencerSettings->GetPlaybackRangeStartColor();
972 Объявляет — const FLinearColor PlaybackRangeEndColor = SequencerSettings->GetPlaybackRangeEndColor();
973 Объявляет — const uint8 OpacityBlend = TimeSliderArgs.SubSequenceRange.Get().IsSet() ? 128 : 255;
976 Если (PlaybackRangeL >= 0.f && PlaybackRangeL <= InGeometry.Size.X)
978   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, InGeometry.ToPaintGeometry( FVector2f(BrushWidth, InGeometry.Size.Y), FSlateLayoutTransform(FVector2f(PlaybackRangeL, 0.f)) ), InRangeArgs.StartBrush, ESlateDrawEffect::None, PlaybackRangeStartColor.CopyWithNewOpacity(OpacityBlend) )
992 Если (EndBrushX >= 0.f && EndBrushX <= InGeometry.Size.X)
994   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, InGeometry.ToPaintGeometry( FVector2f(BrushWidth, InGeometry.Size.Y), FSlateLayoutTransform(FVector2f(EndBrushX, 0.f)) ), InRangeArgs.EndBrush, ESlateDrawEffect::None, PlaybackRangeEndColor.CopyWithNewOpacity(OpacityBlend) )
1007 Возвращает LayerId + 1
```

<a id="sym-1093704"></a>

## FSequencerTimeSliderController::DrawPlaybackRangeExcludedRegions

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1010 · function

```
int32 FSequencerTimeSliderController::DrawPlaybackRangeExcludedRegions(const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & InRangeToScreen,const FPaintPlaybackRangeArgs & InRangeArgs) const
```

AST · строки 1010–1070

```
1017 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1018 Если (!Sequencer.IsValid())
1020   Возвращает LayerId
1023 Объявляет — const USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
1024 Если (!SequencerSettings)
1026   Возвращает LayerId
1029 Если (!TimeSliderArgs.PlaybackRange.IsSet())
1031   Возвращает LayerId
1034 Объявляет — const TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
1035 Объявляет — const FFrameRate TickResolution = GetTickResolution();
1037 Объявляет — const float PlaybackRangeL = InRangeToScreen.InputToLocalX(PlaybackRange.GetLowerBoundValue() / TickResolution);
1038 Объявляет — const float PlaybackRangeR = InRangeToScreen.InputToLocalX(PlaybackRange.GetUpperBoundValue() / TickResolution) - 1.f;
1039 Объявляет — const uint8 OpacityBlend = TimeSliderArgs.SubSequenceRange.Get().IsSet() ? 128 : 255;
1042 Объявляет — const float LeftExcludedRange = FMath::Max(0.f, PlaybackRangeL);
1043 Объявляет — const float RightExcludedRange = FMath::Max(0.f, InGeometry.Size.X - PlaybackRangeR);
1045 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, InGeometry.ToPaintGeometry( FVector2f(LeftExcludedRange, InGeometry.Size.Y), FSlateLayoutTransform() ), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(.3f * OpacityBlend / 255.f) )
1057 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, InGeometry.ToPaintGeometry( FVector2f(RightExcludedRange, InGeometry.Size.Y), FSlateLayoutTransform(FVector2f(PlaybackRangeR, 0.f)) ), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(.3f * OpacityBlend / 255.f) )
1069 Возвращает LayerId + 1
```

<a id="sym-1093705"></a>

## FSequencerTimeSliderController::DrawSubSequenceRange

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1072 · function

```
int32 FSequencerTimeSliderController::DrawSubSequenceRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

AST · строки 1072–1078

```
1074 Объявляет — const int32 NewLayerId = DrawSubSequenceRangeMarkers(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, Args);
1075 Вызывает DrawSubSequenceRangeExcludedRegions(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, Args)
1076 Вызывает DrawSubSequenceRangeHashMarks(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, Args)
1077 Возвращает NewLayerId
```

<a id="sym-1093706"></a>

## FSequencerTimeSliderController::DrawSubSequenceRangeMarkers

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1080 · function

```
int32 FSequencerTimeSliderController::DrawSubSequenceRangeMarkers(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

AST с фрагментами · строки 1080–1130

```
1082 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1083 Если (!Sequencer.IsValid())
1085   Возвращает LayerId
1088 Объявляет — TOptional<TRange<FFrameNumber>> RangeValue;
1089 Записывает в RangeValue значение TimeSliderArgs.SubSequenceRange.Get(RangeValue)
1091 Если (!RangeValue.IsSet() || RangeValue->IsEmpty())
1093   Возвращает LayerId
1096 Объявляет — const FFrameRate Resolution = GetTickResolution();
1097 Объявляет — const FFrameNumber LowerFrame = RangeValue.GetValue().GetLowerBoundValue();
1098 Объявляет — const FFrameNumber UpperFrame = RangeValue.GetValue().GetUpperBoundValue();
1100 Объявляет — const float SubSequenceRangeL = RangeToScreen.InputToLocalX(LowerFrame / Resolution) - 1;
1101 Объявляет — const float SubSequenceRangeR = RangeToScreen.InputToLocalX(UpperFrame / Resolution) + 1;
1103 Объявляет — static const FSlateBrush* LineBrushL(FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_L"));
1104 Объявляет — static const FSlateBrush* LineBrushR(FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_R"));
1106 Объявляет — const FLinearColor PlaybackRangeStartColor = Sequencer->GetSequencerSettings()->GetPlaybackRangeStartColor();
1107 Объявляет — const FLinearColor PlaybackRangeEndColor = Sequencer->GetSequencerSettings()->GetPlaybackRangeEndColor();
1109 Объявляет — FColor GreenTint(32, 128, 32);
1110 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(SubSequenceRangeL, 0.f))), LineBrushL, ESlateDrawEffect::None, PlaybackRangeStartColor )
1119 Объявляет — FColor RedTint(192, 48, 48);
1120 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(SubSequenceRangeR - Args.BrushWidth, 0.f))), LineBrushR, ESlateDrawEffect::None, PlaybackRangeEndColor )
1129 Возвращает LayerId + 1
```

<a id="sym-1093707"></a>

## FSequencerTimeSliderController::DrawSubSequenceRangeExcludedRegions

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1132 · function

```
int32 FSequencerTimeSliderController::DrawSubSequenceRangeExcludedRegions(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

AST · строки 1132–1175

```
1134 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1135 Если (!Sequencer.IsValid())
1137   Возвращает LayerId
1140 Объявляет — TOptional<TRange<FFrameNumber>> RangeValue;
1141 Записывает в RangeValue значение TimeSliderArgs.SubSequenceRange.Get(RangeValue)
1143 Если (!RangeValue.IsSet() || RangeValue->IsEmpty())
1145   Возвращает LayerId
1148 Объявляет — const FFrameRate Resolution = GetTickResolution();
1149 Объявляет — const FFrameNumber LowerFrame = RangeValue.GetValue().GetLowerBoundValue();
1150 Объявляет — const FFrameNumber UpperFrame = RangeValue.GetValue().GetUpperBoundValue();
1152 Объявляет — const float SubSequenceRangeL = RangeToScreen.InputToLocalX(LowerFrame / Resolution) - 1;
1153 Объявляет — const float SubSequenceRangeR = RangeToScreen.InputToLocalX(UpperFrame / Resolution) + 1;
1156 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(FVector2f(SubSequenceRangeL, AllottedGeometry.Size.Y), FSlateLayoutTransform()), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.3f) )
1165 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(FVector2f(AllottedGeometry.Size.X - SubSequenceRangeR, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(SubSequenceRangeR, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.3f) )
1174 Возвращает LayerId + 1
```

<a id="sym-1093708"></a>

## FSequencerTimeSliderController::DrawSubSequenceRangeHashMarks

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1177 · function

```
int32 FSequencerTimeSliderController::DrawSubSequenceRangeHashMarks(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

AST · строки 1177–1223

```
1179 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1180 Если (!Sequencer.IsValid())
1182   Возвращает LayerId
1185 Объявляет — TOptional<TRange<FFrameNumber>> RangeValue;
1186 Записывает в RangeValue значение TimeSliderArgs.SubSequenceRange.Get(RangeValue)
1188 Если (!RangeValue.IsSet() || RangeValue->IsEmpty())
1190   Возвращает LayerId
1193 Объявляет — const FFrameRate Resolution = GetTickResolution();
1194 Объявляет — const FFrameNumber LowerFrame = RangeValue.GetValue().GetLowerBoundValue();
1195 Объявляет — const FFrameNumber UpperFrame = RangeValue.GetValue().GetUpperBoundValue();
1197 Объявляет — const float SubSequenceRangeL = RangeToScreen.InputToLocalX(LowerFrame / Resolution) - 1;
1198 Объявляет — const float SubSequenceRangeR = RangeToScreen.InputToLocalX(UpperFrame / Resolution) + 1;
1200 Объявляет — const FLinearColor PlaybackRangeStartColor = Sequencer->GetSequencerSettings()->GetPlaybackRangeStartColor();
1201 Объявляет — const FLinearColor PlaybackRangeEndColor = Sequencer->GetSequencerSettings()->GetPlaybackRangeEndColor();
1204 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(FVector2f(16.f, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(SubSequenceRangeL - 16.f, 0.f))), FAppStyle::GetBrush("Sequencer.Timeline.SubSequenceRangeHashL"), ESlateDrawEffect::None, PlaybackRangeStartColor )
1213 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(FVector2f(16.f, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(SubSequenceRangeR, 0.f))), FAppStyle::GetBrush("Sequencer.Timeline.SubSequenceRangeHashR"), ESlateDrawEffect::None, PlaybackRangeEndColor )
1222 Возвращает LayerId + 1
```

<a id="sym-1093709"></a>

## FSequencerTimeSliderController::EndAnyInProgressTransactionalDrag

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1225 · function

```
void FSequencerTimeSliderController::EndAnyInProgressTransactionalDrag()
```

AST · строки 1225–1253

```
1232 Выбор ветви — switch (MouseDragType)
1234   Ветка DRAG_PLAYBACK_START
1235   Ветка DRAG_PLAYBACK_END
1236     Вызывает TimeSliderArgs.OnPlaybackRangeEndDrag.ExecuteIfBound()
1237     Выходит из ближайшего цикла или switch — break;
1238   Ветка DRAG_SELECTION_START
1239   Ветка DRAG_SELECTION_END
1240     Вызывает TimeSliderArgs.OnSelectionRangeEndDrag.ExecuteIfBound()
1241     Выходит из ближайшего цикла или switch — break;
1242   Ветка DRAG_MARK
1243     Вызывает TimeSliderArgs.OnMarkEndDrag.ExecuteIfBound()
1244     Выходит из ближайшего цикла или switch — break;
1245   Ветка default
1246     Завершает вызов без значения
1251 Записывает в MouseDragType значение DRAG_NONE
1252 Записывает в bMouseDownInRegion значение false
```

<a id="sym-1093710"></a>

## FSequencerTimeSliderController::ResetMouseDown

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1255 · function

```
void FSequencerTimeSliderController::ResetMouseDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 1255–1275

```
1260 Вызывает EndAnyInProgressTransactionalDrag()
1262 Объявляет — const FVector2D PointerPosition = InPointerEvent.GetScreenSpacePosition();
1264 Записывает в MouseDragType значение DRAG_NONE
1265 Записывает в DistanceDragged значение 0
1266 Записывает в MouseDownPlaybackRange значение TimeSliderArgs.PlaybackRange.Get()
1267 Записывает в MouseDownSelectionRange значение TimeSliderArgs.SelectionRange.Get()
1268 Записывает в MouseDownPosition значение PointerPosition
1269 Записывает в LastMousePosition значение PointerPosition
1270 Записывает в MouseDownGeometry значение InGeometry
1272 Объявляет — const FVector2D LocalPointerPosition = MouseDownGeometry.AbsoluteToLocal(PointerPosition);
1273 Записывает в bMouseDownInRegion значение LocalPointerPosition.Y >= 0 && LocalPointerPosition.Y < MouseDownGeometry.GetLocalSize().Y
```

<a id="sym-1093711"></a>

## FSequencerTimeSliderController::OnMouseButtonDown

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1277 · function

```
FReply FSequencerTimeSliderController::OnMouseButtonDown(SWidget & WidgetOwner,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 1277–1282

```
1279 Вызывает ResetMouseDown(InGeometry, InPointerEvent)
1281 Возвращает FReply::Unhandled()
```

<a id="sym-1093712"></a>

## FSequencerTimeSliderController::OnMouseButtonUp_ContextMenu

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1284 · function

```
FReply FSequencerTimeSliderController::OnMouseButtonUp_ContextMenu(SWidget & WidgetOwner,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 1284–1323

```
1286 Объявляет — const FKey EffectingButton = InPointerEvent.GetEffectingButton();
1287 Если (EffectingButton != EKeys::RightMouseButton)
1289   Возвращает FReply::Unhandled()
1292 Если (!bPanning)
1295   Если (ContextMenuSuppression == 0 && DistanceDragged == 0.f)
1297     Если (const TSharedPtr<SWidget> MenuContent = OpenContextMenu(InGeometry, InPointerEvent))
1299       Объявляет — const TSharedRef<SWidget> MenuContentRef = MenuContent.ToSharedRef();
1300       Объявляет — const FVector2D PointerPosition = InPointerEvent.GetScreenSpacePosition();
1302       Вызывает FSlateApplication::Get().PushMenu( WidgetOwner.AsShared(), InPointerEvent.GetEventPath() ? *InPointerEvent.GetEventPath() : FWidgetPath(), MenuContentRef, PointerPosition, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
1310       Возвращает FReply::Handled() .SetUserFocus(MenuContentRef, EFocusCause::SetDirectly) .ReleaseMouseCapture()
1317   Возвращает FReply::Unhandled().ReleaseMouseCapture()
1320 Вызывает ResetMouseInput()
1322 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-1093713"></a>

## FSequencerTimeSliderController::OnMouseButtonUp_MouseDragType

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1325 · function

```
FReply FSequencerTimeSliderController::OnMouseButtonUp_MouseDragType(SWidget & WidgetOwner,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,const FScrubRangeToScreen & InRangeToScreen,const FFrameTime & InMouseTime)
```

AST · строки 1325–1425

```
1334 Если (MouseDragType == DRAG_SETTING_RANGE && MouseDownPosition.IsSet())
1337   Объявляет — const FFrameTime MouseDownStart = ComputeFrameTimeFromMouse(InGeometry, MouseDownPosition.GetValue(), InRangeToScreen);
1339   Объявляет — const bool bCanZoomIn = InMouseTime > MouseDownStart;
1340   Объявляет — const bool bCanZoomOut = ViewRangeStack.Num() > 0;
1341   Если (bCanZoomIn || bCanZoomOut)
1343     Объявляет — TRange<double> ViewRange = GetViewRange();
1344     Если (!bCanZoomIn)
1346       Записывает в ViewRange значение ViewRangeStack.Pop()
1349     Если (bCanZoomIn)
1352       Вызывает ViewRangeStack.Add(ViewRange)
1354       Объявляет — const FFrameRate TickResolution = GetTickResolution();
1355       Записывает в ViewRange значение TRange<double>(MouseDownStart.FrameNumber / TickResolution, InMouseTime.FrameNumber / TickResolution)
1358     Вызывает TimeSliderArgs.OnViewRangeChanged.ExecuteIfBound(ViewRange, EViewRangeInterpolation::Immediate)
1359     Если (!TimeSliderArgs.ViewRange.IsBound())
1362       Вызывает TimeSliderArgs.ViewRange.Set(ViewRange)
1366 Иначе
1366   Если (bMouseDownInRegion && MouseDragType != DRAG_PLAYBACK_START && MouseDragType != DRAG_PLAYBACK_END && MouseDragType != DRAG_SELECTION_START && MouseDragType != DRAG_SELECTION_END && MouseDragType != DRAG_MARK && MouseDragType != DRAG_SETTING_RANGE)
1374     Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1375     Объявляет — const bool bHandleMiddleMouseButton = InPointerEvent.GetEffectingButton() == EKeys::MiddleMouseButton && WidgetOwner.HasMouseCapture();
1377     Если (HoverMarkIndex == INDEX_NONE)
1379       Объявляет — FFrameTime ScrubTime = InMouseTime;
1381       Если (MouseDragType == DRAG_SCRUBBING_TIME)
1383         Записывает в ScrubTime значение ComputeScrubTimeFromMouse(InGeometry, InPointerEvent, InRangeToScreen)
1385       Иначе
1387         Объявляет — const FVector2D PointerPosition = InPointerEvent.GetScreenSpacePosition();
1388         Записывает в ScrubTime значение SnapTimeToNearestKey(InPointerEvent, InRangeToScreen, PointerPosition.X, ScrubTime)
1391       Если (Sequencer.IsValid())
1393         Вызывает Sequencer->GetViewModel()->GetSelection()->MarkedFrames.Empty()
1397       Вызывает CommitScrubPosition(ScrubTime, /*bIsScrubbing=*/false, /*bEvaluate*/!bHandleMiddleMouseButton)
1400       Вызывает TimeSliderArgs.OnEndScrubberMovement.ExecuteIfBound()
1402     Иначе
1402       Если (Sequencer.IsValid())
1405         Вызывает HandleDragMark_NoDragType(HoverMarkIndex)
1407         Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
1408         Объявляет — const bool bSnapPlayTimeToMark = ModifierKeys.AreModifersDown(EModifierKey::Shift);
1409         Если (bSnapPlayTimeToMark || Sequencer->GetSequencerSettings()->GetSnapPlayTimeToPressedKey())
1411           Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = TimeSliderArgs.MarkedFrames.Get();
1412           Объявляет — const FFrameNumber MarkTime = MarkedFrames[HoverMarkIndex].FrameNumber;
1415           Вызывает CommitScrubPosition(MarkTime, /*bIsScrubbing=*/false, /*bEvaluate*/!bHandleMiddleMouseButton)
1420 Записывает в MouseDragType значение DRAG_NONE
1421 Записывает в DistanceDragged значение 0.f
1422 Вызывает ResetMouseInput()
1424 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-1093714"></a>

## FSequencerTimeSliderController::OnMouseButtonUp

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1427 · function

```
FReply FSequencerTimeSliderController::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 1427–1462

```
1429 Объявляет — const bool bHandleLeftMouseButton = InPointerEvent.GetEffectingButton() == EKeys::LeftMouseButton && OwnerWidget.HasMouseCapture();
1430 Объявляет — const bool bHandleRightMouseButton = InPointerEvent.GetEffectingButton() == EKeys::RightMouseButton && OwnerWidget.HasMouseCapture() && TimeSliderArgs.AllowZoom;
1431 Объявляет — const bool bHandleMiddleMouseButton = InPointerEvent.GetEffectingButton() == EKeys::MiddleMouseButton && OwnerWidget.HasMouseCapture();
1433 Объявляет — const FScrubRangeToScreen RangeToScreen = FScrubRangeToScreen(GetViewRange(), InGeometry.Size);
1434 Объявляет — const FFrameTime MouseTime = ComputeFrameTimeFromMouse(InGeometry, InPointerEvent.GetScreenSpacePosition(), RangeToScreen);
1442 Вызывает EndAnyInProgressTransactionalDrag()
1444 Объявляет — FReply OutReply = OnMouseButtonUp_ContextMenu(OwnerWidget, InGeometry, InPointerEvent);
1445 Если (OutReply.IsEventHandled())
1447   Возвращает OutReply
1450 Если (bHandleLeftMouseButton || bHandleMiddleMouseButton)
1452   Записывает в OutReply значение OnMouseButtonUp_MouseDragType(OwnerWidget, InGeometry, InPointerEvent, RangeToScreen, MouseTime)
1453   Если (OutReply.IsEventHandled())
1455     Возвращает OutReply
1459 Вызывает ResetMouseInput()
1461 Возвращает FReply::Unhandled()
```

<a id="sym-1093715"></a>

## FSequencerTimeSliderController::OnMouseButtonDoubleClick

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1464 · function

```
FReply FSequencerTimeSliderController::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 1464–1479

```
1466 Записывает в MouseDragType значение DRAG_NONE
1467 Записывает в DistanceDragged значение 0.f
1469 Если (HoverMarkIndex != INDEX_NONE)
1472   Объявляет — const bool bHandleMiddleMouseButton = InPointerEvent.GetEffectingButton() == EKeys::MiddleMouseButton && OwnerWidget.HasMouseCapture();
1473   Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = TimeSliderArgs.MarkedFrames.Get();
1474   Объявляет — const FFrameNumber MarkTime = MarkedFrames[HoverMarkIndex].FrameNumber;
1475   Вызывает CommitScrubPosition(MarkTime, /*bIsScrubbing=*/false, /*bEvaluate*/!bHandleMiddleMouseButton)
1478 Возвращает FReply::Unhandled()
```

<a id="sym-1093716"></a>

## FSequencerTimeSliderController::ComputeHeight

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1481 · function

```
double FSequencerTimeSliderController::ComputeHeight() const
```

AST · строки 1481–1495

```
1483 Объявляет — using namespace UE::Sequencer;
1485 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1486 Если (Sequencer.IsValid())
1488   Объявляет — TViewModelPtr<IClockExtension> Clock = Sequencer->GetViewModel()->GetRootSequenceModel().ImplicitCast();
1489   Если (Clock)
1491     Возвращает Clock->GetDesiredTimeSliderHeight(Sequencer)
1494 Возвращает 22.0
```

<a id="sym-1093717"></a>

## FSequencerTimeSliderController::OnMouseMove

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1497 · function

```
FReply FSequencerTimeSliderController::OnMouseMove(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

Возвращает результат OnMouseMoveImpl с аргументами OwnerWidget, InGeometry, InPointerEvent, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1497–1500

```
1499 Возвращает OnMouseMoveImpl(OwnerWidget, InGeometry, InPointerEvent, false)
```

<a id="sym-1093718"></a>

## FSequencerTimeSliderController::OnTimeSliderMouseMove

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1502 · function

```
FReply FSequencerTimeSliderController::OnTimeSliderMouseMove(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

Возвращает результат OnMouseMoveImpl с аргументами OwnerWidget, InGeometry, InPointerEvent, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1502–1505

```
1504 Возвращает OnMouseMoveImpl(OwnerWidget, InGeometry, InPointerEvent, true)
```

<a id="sym-1093719"></a>

## FSequencerTimeSliderController::OnMouseMoveImpl

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1507 · function

```
FReply FSequencerTimeSliderController::OnMouseMoveImpl(SWidget & WidgetOwner,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,const bool bInFromTimeSlider)
```

AST · строки 1507–1552

```
1512 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1513 Если (!Sequencer.IsValid())
1515   Возвращает FReply::Unhandled()
1518 Объявляет — const bool bHandleLeftMouseButton = InPointerEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
1519 Объявляет — const bool bHandleRightMouseButton = InPointerEvent.IsMouseButtonDown(EKeys::RightMouseButton) && TimeSliderArgs.AllowZoom;
1520 Объявляет — const bool bHandleMiddleMouseButton = InPointerEvent.IsMouseButtonDown(EKeys::MiddleMouseButton);
1522 Объявляет — const bool bLockedMarkedFrames = TimeSliderArgs.AreMarkedFramesLocked.Get();
1524 Записывает в HoverMarkIndex значение INDEX_NONE
1525 Объявляет — int32 DragMarkIndex = INDEX_NONE;
1527 Если (bHandleRightMouseButton)
1529   Вызывает OnMouseMove_RightMouseDown(InGeometry, InPointerEvent, *Sequencer->GetSequencerSettings())
1531 Иначе
1531   Если ((bHandleLeftMouseButton || bHandleMiddleMouseButton) && MouseDownPosition.IsSet())
1533     Объявляет — const TRange<double> LocalViewRange = GetViewRange();
1534     Объявляет — const FScrubRangeToScreen RangeToScreen(LocalViewRange, InGeometry.Size);
1535     Вызывает OnMouseMove_LeftAndMiddleMouseDown(InGeometry, InPointerEvent, bInFromTimeSlider, RangeToScreen, *Sequencer->GetSequencerSettings())
1537   Иначе
1537     Если (bInFromTimeSlider && !bLockedMarkedFrames && DragMarkIndex == INDEX_NONE)
1540       Объявляет — const TRange<double> LocalViewRange = GetViewRange();
1541       Объявляет — const FScrubRangeToScreen RangeToScreen(LocalViewRange, InGeometry.Size);
1542       Объявляет — const FVector2D LocalMousePosition = InGeometry.AbsoluteToLocal(InPointerEvent.GetScreenSpacePosition());
1543       Вызывает HitTestMark(InGeometry, RangeToScreen, LocalMousePosition.X, bInFromTimeSlider, &HoverMarkIndex)
1546 Если (DistanceDragged != 0.f && (bHandleLeftMouseButton || bHandleRightMouseButton))
1548   Возвращает FReply::Handled().CaptureMouse(WidgetOwner.AsShared())
1551 Возвращает FReply::Handled()
```

<a id="sym-1093720"></a>

## FSequencerTimeSliderController::OnMouseMove_LeftAndMiddleMouseDown

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1554 · function

```
FReply FSequencerTimeSliderController::OnMouseMove_LeftAndMiddleMouseDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,const bool bInFromTimeSlider,const FScrubRangeToScreen & InRangeToScreen,const USequencerSettings & InSequencerSettings)
```

AST · строки 1554–1740

```
1560 Объявляет — const bool bHandleLeftMouseButton = InPointerEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
1561 Объявляет — const bool bHandleRightMouseButton = InPointerEvent.IsMouseButtonDown(EKeys::RightMouseButton) && TimeSliderArgs.AllowZoom;
1562 Объявляет — const bool bHandleMiddleMouseButton = InPointerEvent.IsMouseButtonDown(EKeys::MiddleMouseButton);
1564 Обновляет DistanceDragged операцией += с FMath::Abs(InPointerEvent.GetCursorDelta().X)
1567 Если (MouseDragType == DRAG_NONE && DistanceDragged > 0.f/*FSlateApplication::Get().GetDragTriggerDistance()*/ && (bHandleLeftMouseButton || bHandleMiddleMouseButton) && UE::CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport))
1572   Записывает в MouseDragType значение DRAG_SCRUBBING_TIME
1573   Вызывает TimeSliderArgs.OnBeginScrubberMovement.ExecuteIfBound()
1576 Если (MouseDragType == DRAG_NONE && DistanceDragged > 0.f/*FSlateApplication::Get().GetDragTriggerDistance()*/)
1579   Объявляет — const FFrameTime MouseDownFree = ComputeFrameTimeFromMouse(InGeometry , MouseDownPosition.GetValue(), InRangeToScreen, false);
1583   Объявляет — const FFrameRate TickResolution = GetTickResolution();
1584   Объявляет — const bool bLockedPlayRange = TimeSliderArgs.IsPlaybackRangeLocked.Get();
1585   Объявляет — const float MouseDownPixel = InRangeToScreen.InputToLocalX(MouseDownFree / TickResolution);
1586   Объявляет — const bool bHitScrubber = GetHitTestScrubPixelMetrics(InRangeToScreen).HandleRangePx.Contains(MouseDownPixel);
1588   Объявляет — const TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / TickResolution;
1589   Объявляет — const TRange<double> PlaybackRange = TimeSliderArgs.PlaybackRange.Get() / TickResolution;
1591   Объявляет — int32 HitMarkIndex = INDEX_NONE;
1594   Если (!bHandleMiddleMouseButton && !bHitScrubber && !SelectionRange.IsEmpty() && HitTestRangeEnd(InRangeToScreen, SelectionRange, MouseDownPixel))
1600     Записывает в MouseDragType значение DRAG_SELECTION_END
1601     Вызывает TimeSliderArgs.OnSelectionRangeBeginDrag.ExecuteIfBound()
1603   Иначе
1603     Если (!bHandleMiddleMouseButton && !bHitScrubber && !SelectionRange.IsEmpty() && HitTestRangeStart(InRangeToScreen, SelectionRange, MouseDownPixel))
1609       Записывает в MouseDragType значение DRAG_SELECTION_START
1610       Вызывает TimeSliderArgs.OnSelectionRangeBeginDrag.ExecuteIfBound()
1612     Иначе
1612       Если (!bHandleMiddleMouseButton && !bHitScrubber && !bLockedPlayRange && HitTestRangeEnd(InRangeToScreen, PlaybackRange, MouseDownPixel))
1618         Записывает в MouseDragType значение DRAG_PLAYBACK_END
1619         Вызывает TimeSliderArgs.OnPlaybackRangeBeginDrag.ExecuteIfBound()
1621       Иначе
1621         Если (!bHandleMiddleMouseButton && !bHitScrubber && !bLockedPlayRange && HitTestRangeStart(InRangeToScreen, PlaybackRange, MouseDownPixel))
1627           Записывает в MouseDragType значение DRAG_PLAYBACK_START
1628           Вызывает TimeSliderArgs.OnPlaybackRangeBeginDrag.ExecuteIfBound()
1630         Иначе
1630           Если (!bHandleMiddleMouseButton && !bHitScrubber && !TimeSliderArgs.AreMarkedFramesLocked.Get() && HitTestMark(InGeometry, InRangeToScreen, MouseDownPixel, bInFromTimeSlider, &HitMarkIndex))
1635             Записывает в MouseDragType значение DRAG_MARK
1637             Вызывает HandleDragMark_NoDragType(HitMarkIndex)
1639             Вызывает TimeSliderArgs.OnMarkBeginDrag.ExecuteIfBound()
1641           Иначе
1641             Если (FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Control) && bHandleMiddleMouseButton == false)
1643               Записывает в MouseDragType значение DRAG_SETTING_RANGE
1645             Иначе
1645               Если (bMouseDownInRegion)
1647                 Записывает в MouseDragType значение DRAG_SCRUBBING_TIME
1648                 Вызывает TimeSliderArgs.OnBeginScrubberMovement.ExecuteIfBound()
1653 Если (MouseDragType != DRAG_NONE)
1655   Объявляет — const FVector2D ReportedMousePosition = InPointerEvent.GetScreenSpacePosition();
1656   Объявляет — const FVector2D PreviousMousePosition = LastMousePosition.Get(ReportedMousePosition);
1657   Объявляет — const FVector2D CursorDelta = InPointerEvent.GetCursorDelta();
1659   Объявляет — FVector2D CurrentMousePosition = ReportedMousePosition;
1660   Если (!CursorDelta.IsNearlyZero() && (ReportedMousePosition - PreviousMousePosition).IsNearlyZero())
1663     Записывает в CurrentMousePosition значение PreviousMousePosition + CursorDelta
1666   Объявляет — const FFrameTime MouseEndTime = ComputeFrameTimeFromMouse(InGeometry, CurrentMousePosition, InRangeToScreen);
1667   Объявляет — const FFrameTime MouseStartTime = ComputeFrameTimeFromMouse(InGeometry, MouseDownPosition.GetValue(), InRangeToScreen);
1668   Объявляет — const FFrameNumber DiffFrame = MouseEndTime.FrameNumber - MouseStartTime.FrameNumber;
1671   Если (MouseDragType == DRAG_PLAYBACK_START)
1673     Если (InPointerEvent.IsShiftDown())
1675       Вызывает SetPlaybackRangeStart(MouseDownPlaybackRange.GetLowerBoundValue() + DiffFrame)
1676       Вызывает SetPlaybackRangeEnd(MouseDownPlaybackRange.GetUpperBoundValue() + DiffFrame)
1678     Иначе
1680       Вызывает SetPlaybackRangeStart(MouseEndTime.FrameNumber)
1684   Иначе
1684     Если (MouseDragType == DRAG_PLAYBACK_END)
1686       Если (InPointerEvent.IsShiftDown())
1688         Вызывает SetPlaybackRangeStart(MouseDownPlaybackRange.GetLowerBoundValue() + DiffFrame)
1689         Вызывает SetPlaybackRangeEnd(MouseDownPlaybackRange.GetUpperBoundValue() + DiffFrame)
1691       Иначе
1693         Вызывает SetPlaybackRangeEnd(MouseEndTime.FrameNumber)
1697     Иначе
1697       Если (MouseDragType == DRAG_SELECTION_START)
1699         Если (InPointerEvent.IsShiftDown())
1701           Вызывает SetSelectionRangeStart(MouseDownSelectionRange.GetLowerBoundValue() + DiffFrame)
1702           Вызывает SetSelectionRangeEnd(MouseDownSelectionRange.GetUpperBoundValue() + DiffFrame)
1704         Иначе
1706           Вызывает SetSelectionRangeStart(MouseEndTime.FrameNumber)
1710       Иначе
1710         Если (MouseDragType == DRAG_SELECTION_END)
1712           Если (InPointerEvent.IsShiftDown())
1714             Вызывает SetSelectionRangeStart(MouseDownSelectionRange.GetLowerBoundValue() + DiffFrame)
1715             Вызывает SetSelectionRangeEnd(MouseDownSelectionRange.GetUpperBoundValue() + DiffFrame)
1717           Иначе
1719             Вызывает SetSelectionRangeEnd(MouseEndTime.FrameNumber)
1722         Иначе
1722           Если (MouseDragType == DRAG_MARK)
1724             Объявляет — const FFrameTime LastMouseTime = ComputeFrameTimeFromMouse(InGeometry, PreviousMousePosition, InRangeToScreen);
1725             Объявляет — const FFrameNumber LastDiffFrame = MouseEndTime.FrameNumber - LastMouseTime.FrameNumber;
1726             Вызывает HandleDragMark(LastDiffFrame)
1728           Иначе
1728             Если (MouseDragType == DRAG_SCRUBBING_TIME)
1730               Объявляет — const FFrameTime ScrubTime = ComputeScrubTimeFromMouse(InGeometry, InPointerEvent, InRangeToScreen);
1733               Вызывает CommitScrubPosition(ScrubTime, /*bIsScrubbing=*/true, /*bEvaluate=*/!bHandleMiddleMouseButton)
1736   Записывает в LastMousePosition значение CurrentMousePosition
1739 Возвращает FReply::Unhandled()
```

<a id="sym-1093721"></a>

## FSequencerTimeSliderController::OnMouseMove_RightMouseDown

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1742 · function

```
FReply FSequencerTimeSliderController::OnMouseMove_RightMouseDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,const USequencerSettings & InSequencerSettings)
```

AST · строки 1742–1795

```
1746 Обновляет DistanceDragged операцией += с FMath::Abs(InPointerEvent.GetCursorDelta().X)
1748 Если (!bPanning)
1750   Если (DistanceDragged > 0.f/*FSlateApplication::Get().GetDragTriggerDistance()*/)
1752     Записывает в bPanning значение true
1755 Иначе
1755   Если (InPointerEvent.IsShiftDown() && InPointerEvent.IsAltDown())
1757     Объявляет — const FVector2D PointerPosition = InPointerEvent.GetScreenSpacePosition();
1758     Объявляет — const FFrameRate TickResolution = GetTickResolution();
1760     Объявляет — float MouseFractionX = InGeometry.AbsoluteToLocal(PointerPosition).X / InGeometry.GetLocalSize().X;
1763     Если (InSequencerSettings.GetZoomPosition() == ESequencerZoomPosition::SZP_CurrentTime)
1765       Объявляет — const double ScrubPosition = TimeSliderArgs.ScrubPosition.Get() / TickResolution;
1766       Если (GetViewRange().Contains(ScrubPosition))
1768         Объявляет — FScrubRangeToScreen RangeToScreen(GetViewRange(), InGeometry.Size);
1769         Объявляет — const float TimePosition = RangeToScreen.InputToLocalX(ScrubPosition);
1770         Записывает в MouseFractionX значение TimePosition / InGeometry.GetLocalSize().X
1774     Объявляет — const float ZoomDelta = -0.01f * InPointerEvent.GetCursorDelta().X;
1775     Вызывает ZoomByDelta(ZoomDelta, MouseFractionX)
1777   Иначе
1779     Объявляет — const TRange<double> LocalViewRange = GetViewRange();
1780     Объявляет — const double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
1781     Объявляет — const double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
1783     Объявляет — const FScrubRangeToScreen ScaleInfo(LocalViewRange, InGeometry.Size);
1784     Объявляет — const FVector2D ScreenDelta = InPointerEvent.GetCursorDelta();
1785     Объявляет — const FVector2D InputDelta = FVector2D(ScreenDelta.X / ScaleInfo.PixelsPerInput, 0.);
1787     Объявляет — double NewViewOutputMin = LocalViewRangeMin - InputDelta.X;
1788     Объявляет — double NewViewOutputMax = LocalViewRangeMax - InputDelta.X;
1790     Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
1791     Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Immediate)
1794 Возвращает FReply::Handled()
```

<a id="sym-1093722"></a>

## FSequencerTimeSliderController::CommitScrubPosition

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1797 · function

```
void FSequencerTimeSliderController::CommitScrubPosition(FFrameTime NewValue,bool bIsScrubbing,bool bEvaluate)
```

AST · строки 1797–1841

```
1799 Объявляет — using namespace UE::Sequencer;
1801 Записывает в bIsEvaluating значение bEvaluate
1804 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1805 Если (!Sequencer.IsValid())
1807   Завершает вызов без значения
1810 Объявляет — const bool bIsWarped = Sequencer->GetSequencerSettings()->GetTimeWarpDisplayMode() == ESequencerTimeWarpDisplay::WarpedTime;
1811 Объявляет — FTimeDomainOverride TimeDomainOverride = Sequencer->OverrideTimeDomain(bIsWarped ? ETimeDomain::Warped : ETimeDomain::Unwarped);
1813 Вызывает Sequencer->SnapSequencerTime(NewValue)
1815 Если (bIsScrubbing)
1817   Объявляет — FAnimatedRange ViewRange = GetViewRange();
1819   Объявляет — FFrameRate DisplayRate = Sequencer->GetFocusedDisplayRate();
1820   Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
1822   Объявляет — FFrameTime LowerBound = (ViewRange.GetLowerBoundValue() * TickResolution).CeilToFrame();
1823   Объявляет — FFrameTime UpperBound = (ViewRange.GetUpperBoundValue() * TickResolution).FloorToFrame();
1825   Если (Sequencer->GetSequencerSettings()->GetForceWholeFrames())
1827     Записывает в LowerBound значение FFrameRate::Snap(LowerBound, TickResolution, DisplayRate)
1828     Записывает в UpperBound значение FFrameRate::Snap(UpperBound, TickResolution, DisplayRate)
1831   Записывает в NewValue значение FMath::Clamp(NewValue, LowerBound, UpperBound)
1835 Если ( !TimeSliderArgs.ScrubPosition.IsBound() )
1837   Вызывает TimeSliderArgs.ScrubPosition.Set( NewValue )
1840 Вызывает TimeSliderArgs.OnScrubPositionChanged.ExecuteIfBound( NewValue, bIsScrubbing, bEvaluate)
```

<a id="sym-1093723"></a>

## FSequencerTimeSliderController::OnMouseWheel

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1843 · function

```
FReply FSequencerTimeSliderController::OnMouseWheel(SWidget & OwnerWidget,const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 1843–1875

```
1845 Если (TimeSliderArgs.AllowZoom && InPointerEvent.IsControlDown())
1847   Объявляет — float MouseFractionX = InGeometry.AbsoluteToLocal(InPointerEvent.GetScreenSpacePosition()).X / InGeometry.GetLocalSize().X;
1850   Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1851   Если (Sequencer.IsValid() && Sequencer->GetSequencerSettings()->GetZoomPosition() == ESequencerZoomPosition::SZP_CurrentTime)
1853     Объявляет — const double ScrubPosition = TimeSliderArgs.ScrubPosition.Get() / GetTickResolution();
1854     Если (GetViewRange().Contains(ScrubPosition))
1856       Объявляет — FScrubRangeToScreen RangeToScreen(GetViewRange(), InGeometry.Size);
1857       Объявляет — float TimePosition = RangeToScreen.InputToLocalX(ScrubPosition);
1858       Записывает в MouseFractionX значение TimePosition / InGeometry.GetLocalSize().X
1862   Объявляет — const float ZoomDelta = -0.2f * InPointerEvent.GetWheelDelta();
1863   Если (ZoomByDelta(ZoomDelta, MouseFractionX))
1865     Возвращает FReply::Handled()
1868 Иначе
1868   Если (InPointerEvent.IsShiftDown())
1870     Вызывает PanByDelta(-InPointerEvent.GetWheelDelta())
1871     Возвращает FReply::Handled()
1874 Возвращает FReply::Unhandled()
```

<a id="sym-1093724"></a>

## FSequencerTimeSliderController::OnCursorQuery

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1877 · function

```
FCursorReply FSequencerTimeSliderController::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 1877–1923

```
1879 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1880 Если (!Sequencer.IsValid())
1882   Возвращает FCursorReply::Unhandled()
1885 Объявляет — FScrubRangeToScreen RangeToScreen(GetViewRange(), MyGeometry.Size);
1887 Объявляет — const bool bReadOnly = Sequencer->IsReadOnly();
1888 Объявляет — const FFrameRate TickResolution = GetTickResolution();
1889 Объявляет — const bool bLockedPlayRange = TimeSliderArgs.IsPlaybackRangeLocked.Get();
1890 Объявляет — const bool bLockedMarkedFrames = TimeSliderArgs.AreMarkedFramesLocked.Get();
1891 Объявляет — const float HitTestPixel = MyGeometry.AbsoluteToLocal(CursorEvent.GetScreenSpacePosition()).X;
1892 Объявляет — const bool bHitScrubber = GetHitTestScrubPixelMetrics(RangeToScreen).HandleRangePx.Contains(HitTestPixel);
1894 Объявляет — TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / TickResolution;
1895 Объявляет — TRange<double> PlaybackRange = TimeSliderArgs.PlaybackRange.Get() / TickResolution;
1897 Если (MouseDragType == DRAG_SCRUBBING_TIME || UE::CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport))
1900   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
1904 Если ((MouseDragType == DRAG_PLAYBACK_END) || (MouseDragType == DRAG_PLAYBACK_START) || (MouseDragType == DRAG_SELECTION_START) || (MouseDragType == DRAG_SELECTION_END) || (!bLockedPlayRange && !bHitScrubber && HitTestRangeStart(RangeToScreen, PlaybackRange, HitTestPixel)) || (!bLockedPlayRange && !bHitScrubber && HitTestRangeEnd( RangeToScreen, PlaybackRange, HitTestPixel)) || (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeStart(RangeToScreen, SelectionRange, HitTestPixel)) || (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeEnd( RangeToScreen, SelectionRange, HitTestPixel)))
1913   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
1916 Объявляет — const bool bFromTimeSlider = true;
1917 Если (MouseDragType == DRAG_MARK || (!bLockedMarkedFrames && !bHitScrubber && HitTestMark(MyGeometry, RangeToScreen, HitTestPixel, bFromTimeSlider)))
1919   Возвращает FCursorReply::Cursor(EMouseCursor::CardinalCross)
1922 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1093725"></a>

## FSequencerTimeSliderController::OnPaintViewArea

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 1925 · function

```
int32 FSequencerTimeSliderController::OnPaintViewArea(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,const FPaintViewAreaArgs & Args) const
```

AST · строки 1925–2168

```
1927 Объявляет — using namespace UE::MovieScene;
1928 Объявляет — using namespace UE::Sequencer;
1930 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
1931 Если (!Sequencer.IsValid())
1933   Возвращает LayerId
1936 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
1938 Объявляет — TRange<double> LocalViewRange = GetViewRange();
1939 Объявляет — FScrubRangeToScreen RangeToScreen( LocalViewRange, AllottedGeometry.Size );
1941 Если (Args.PlaybackRangeArgs.IsSet())
1943   Объявляет — FPaintPlaybackRangeArgs PaintArgs = Args.PlaybackRangeArgs.GetValue();
1944   Записывает в LayerId значение DrawPlaybackRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PaintArgs)
1945   Записывает в LayerId значение DrawSubSequenceRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PaintArgs)
1946   Записывает в PaintArgs.SolidFillOpacity значение 0.f
1947   Записывает в LayerId значение DrawSelectionRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PaintArgs)
1950 Если ( Args.bDisplayTickLines )
1952   Объявляет — static FLinearColor TickColor(0.f, 0.f, 0.f, 0.3f);
1955   Объявляет — FDrawTickArgs DrawTickArgs;
1957   Записывает в DrawTickArgs.AllottedGeometry значение AllottedGeometry
1958   Записывает в DrawTickArgs.bMirrorLabels значение false
1959   Записывает в DrawTickArgs.bOnlyDrawMajorTicks значение true
1960   Записывает в DrawTickArgs.TickColor значение TickColor
1961   Записывает в DrawTickArgs.CullingRect значение MyCullingRect
1962   Записывает в DrawTickArgs.DrawEffects значение DrawEffects
1964   Записывает в DrawTickArgs.StartLayer значение LayerId-1
1966   Записывает в DrawTickArgs.TickOffset значение 0.0f
1967   Записывает в DrawTickArgs.MajorTickHeight значение AllottedGeometry.Size.Y
1970   Вызывает DrawTicks( OutDrawElements, LocalViewRange, RangeToScreen, DrawTickArgs )
1972   Объявляет — const USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
1973   Если (SequencerSettings && SequencerSettings->ShouldDrawHorizontalTrackSeparatorLines())
1975     Вызывает DrawHorizontalTrackSeparatorLines(OutDrawElements, DrawTickArgs)
1979 Если (Args.bDisplayMarkedFrames)
1981   Записывает в LayerId значение DrawMarkedFrames(AllottedGeometry, RangeToScreen, OutDrawElements, LayerId, DrawEffects, false)
1984 Записывает в LayerId значение DrawScalingAnchors(AllottedGeometry, RangeToScreen, OutDrawElements, LayerId, DrawEffects)
1986 Записывает в LayerId значение DrawVerticalFrames(AllottedGeometry, RangeToScreen, OutDrawElements, LayerId, DrawEffects)
1988 Объявляет — FTimeWarpTrackExtension* TimeWarpExtension = Sequencer->GetViewModel()->GetRootSequenceModel()->GetSharedData()->CastDynamic<FTimeWarpTrackExtension>();
1989 Объявляет — const FTimeWarpTrackModel* ActiveTimeWarpTrack = TimeWarpExtension ? TimeWarpExtension->GetActiveTimeWarpTrack() : nullptr;
1991 Объявляет — FLinearColor TimeWarpColor = FStyleColors::AccentOrange.GetSpecifiedColor();
1994 Если (ActiveTimeWarpTrack == nullptr || Sequencer->GetSequencerSettings()->GetTimeWarpDisplayMode() != ESequencerTimeWarpDisplay::Both)
1996   Объявляет — const bool bIsWarped = (Sequencer->GetSequencerSettings()->GetTimeWarpDisplayMode() == ESequencerTimeWarpDisplay::WarpedTime && ActiveTimeWarpTrack != nullptr);
1997   Объявляет — FLinearColor ScrubColor = bIsWarped ? TimeWarpColor : FLinearColor::White;
1999   Объявляет — FQualifiedFrameTime ScrubPosition = FQualifiedFrameTime(TimeSliderArgs.ScrubPosition.Get(), GetTickResolution());
2000   Объявляет — FScrubberMetrics ScrubMetrics = GetScrubPixelMetrics(ScrubPosition, RangeToScreen);
2002   Если (ScrubMetrics.bDrawExtents)
2004     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry( FVector2f(ScrubMetrics.FrameExtentsPx.Size<float>(), AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(ScrubMetrics.FrameExtentsPx.GetLowerBoundValue(), 0.f))), ScrubFillBrush, DrawEffects, ScrubColor.CopyWithNewOpacity(0.5f) )
2016   Если (Args.bDisplayScrubPosition)
2018     Объявляет — const float ScrubPixelX = RangeToScreen.InputToLocalX(ScrubPosition.AsSeconds());
2020     Объявляет — TArray<FVector2f> LinePoints;
2021     Вызывает LinePoints.AddUninitialized(2)
2022     Записывает в LinePoints[0] значение FVector2f( ScrubPixelX, 0.f )
2023     Записывает в LinePoints[1] значение FVector2f( ScrubPixelX, AllottedGeometry.Size.Y )
2026     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, ScrubColor, false )
2037 Иначе
2041   Объявляет — FVirtualGeometry Geometry = ActiveTimeWarpTrack->GetVirtualGeometry();
2042   Объявляет — const float UnwarpedScrubVerticalClip = Sequencer->GetUnderlyingSequencerWidget()->GetPinnedTreeView()->VirtualToPhysical(Geometry.GetTop() + Geometry.GetNestedHeight());
2044   Объявляет — FQualifiedFrameTime UnwarpedScrubPosition = Sequencer->GetUnwarpedLocalTime();
2046   Объявляет — FQualifiedFrameTime WarpedScrubPosition = Sequencer->GetLocalTime();
2047   Объявляет — FScrubberMetrics UnwarpedScrubMetrics = GetScrubPixelMetrics(UnwarpedScrubPosition, RangeToScreen);
2048   Объявляет — FScrubberMetrics WarpedScrubMetrics = GetScrubPixelMetrics(WarpedScrubPosition, RangeToScreen);
2050   Если (UnwarpedScrubMetrics.bDrawExtents)
2053     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry( FVector2f(UnwarpedScrubMetrics.FrameExtentsPx.Size<float>(), UnwarpedScrubVerticalClip - 1.f), FSlateLayoutTransform(FVector2f(UnwarpedScrubMetrics.FrameExtentsPx.GetLowerBoundValue(), 0.f))), ScrubFillBrush, DrawEffects, FLinearColor::White.CopyWithNewOpacity(0.5f) )
2065     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry( FVector2f(WarpedScrubMetrics.FrameExtentsPx.Size<float>(), AllottedGeometry.Size.Y - UnwarpedScrubVerticalClip), FSlateLayoutTransform(FVector2f(WarpedScrubMetrics.FrameExtentsPx.GetLowerBoundValue(), UnwarpedScrubVerticalClip))), ScrubFillBrush, DrawEffects, TimeWarpColor.CopyWithNewOpacity(0.75f) )
2077   Если (Args.bDisplayScrubPosition)
2079     Объявляет — const float UnwarpedScrubPixelX = RangeToScreen.InputToLocalX(UnwarpedScrubPosition.AsSeconds());
2080     Объявляет — const float WarpedScrubPixelX = RangeToScreen.InputToLocalX(WarpedScrubPosition.AsSeconds());
2081     Объявляет — const float OriginPixelX = RangeToScreen.InputToLocalX(0.f);
2083     Объявляет — TArray<FVector2f> LinePoints;
2084     Вызывает LinePoints.AddUninitialized(2)
2085     Записывает в LinePoints[0] значение FVector2f( UnwarpedScrubPixelX, 0.f )
2086     Записывает в LinePoints[1] значение FVector2f( UnwarpedScrubPixelX, UnwarpedScrubVerticalClip-1.f )
2089     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, FLinearColor(1.f, 1.f, 1.f, .5f), false )
2099     Записывает в LinePoints[0] значение FVector2f( WarpedScrubPixelX, UnwarpedScrubVerticalClip )
2100     Записывает в LinePoints[1] значение FVector2f( WarpedScrubPixelX, AllottedGeometry.Size.Y )
2103     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId+1, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, TimeWarpColor, false )
2114     Если (GSequencerShowTimeWarpScrubberLink)
2116       Объявляет — const float StartLine = WarpedScrubPixelX < UnwarpedScrubPixelX ? WarpedScrubPixelX : UnwarpedScrubPixelX;
2117       Объявляет — const float EndLine = WarpedScrubPixelX < UnwarpedScrubPixelX ? UnwarpedScrubPixelX : WarpedScrubPixelX;
2119       Объявляет — const float HalfPos = (EndLine + StartLine)*.5f;
2122       Записывает в LinePoints[0] значение FVector2f( StartLine, UnwarpedScrubVerticalClip-1.f )
2123       Записывает в LinePoints[1] значение FVector2f( FMath::Max(HalfPos - 10.f, StartLine), UnwarpedScrubVerticalClip-1.f )
2125       Вызывает FSlateDrawElement::MakeDashedLines( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), CopyTemp(LinePoints), DrawEffects, FColor(212, 147, 20), 2.f, 5.f, StartLine - OriginPixelX )
2137       Записывает в LinePoints[0] значение FVector2f( FMath::Min(HalfPos + 10.f, EndLine), UnwarpedScrubVerticalClip-1.f )
2138       Записывает в LinePoints[1] значение FVector2f( EndLine, UnwarpedScrubVerticalClip-1.f )
2140       Вызывает FSlateDrawElement::MakeDashedLines( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), CopyTemp(LinePoints), DrawEffects, FColor(212, 147, 20), 2.f, 5.f, StartLine - OriginPixelX )
2152       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry( FVector2f(12.f, 12.f), FSlateLayoutTransform(FVector2f( HalfPos-6.f, UnwarpedScrubVerticalClip-6.f )) ), FAppStyle::GetBrush( TEXT( "Sequencer.Tracks.TimeWarp" ) ), DrawEffects, TimeWarpColor.CopyWithNewOpacity(0.75f) )
2167 Возвращает LayerId
```

<a id="sym-1093726"></a>

## FSequencerTimeSliderController::SetStoppedPosition

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2170 · function

```
void FSequencerTimeSliderController::SetStoppedPosition(FFrameTime InTime)
```

AST · строки 2170–2176

```
2172 Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
2174   Вызывает SequencerPtr->SetLocalTimeDirectly(InTime)
```

<a id="sym-1093727"></a>

## FSequencerTimeSliderController::SetPlaybackStatus

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2178 · function

```
void FSequencerTimeSliderController::SetPlaybackStatus(ETimeSliderPlaybackStatus InStatus)
```

AST · строки 2178–2222

```
2180 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
2181 Если (!Sequencer.IsValid())
2183   Завершает вызов без значения
2186 Выбор ветви — switch (InStatus)
2188   Ветка ETimeSliderPlaybackStatus::Jumping
2190     Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Jumping)
2191     Выходит из ближайшего цикла или switch — break;
2193   Ветка ETimeSliderPlaybackStatus::Paused
2195     Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Paused)
2196     Выходит из ближайшего цикла или switch — break;
2198   Ветка ETimeSliderPlaybackStatus::Playing
2200     Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
2201     Выходит из ближайшего цикла или switch — break;
2203   Ветка ETimeSliderPlaybackStatus::Scrubbing
2205     Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Scrubbing)
2206     Выходит из ближайшего цикла или switch — break;
2208   Ветка ETimeSliderPlaybackStatus::Stepping
2210     Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Stepping)
2211     Выходит из ближайшего цикла или switch — break;
2213   Ветка default
2214   Ветка ETimeSliderPlaybackStatus::Stopped
2218     Вызывает Sequencer->Pause()
2219     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1093728"></a>

## FSequencerTimeSliderController::GetPlaybackStatus

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2224 · function

```
ETimeSliderPlaybackStatus FSequencerTimeSliderController::GetPlaybackStatus() const
```

AST · строки 2224–2250

```
2226 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
2227 Если (!Sequencer.IsValid())
2229   Возвращает ETimeSliderPlaybackStatus::Stopped
2232 Объявляет — const EMovieScenePlayerStatus::Type Status = Sequencer->GetPlaybackStatus();
2233 Выбор ветви — switch (Status)
2235   Ветка EMovieScenePlayerStatus::Jumping
2236     Возвращает ETimeSliderPlaybackStatus::Jumping
2237   Ветка EMovieScenePlayerStatus::Paused
2238     Возвращает ETimeSliderPlaybackStatus::Paused
2239   Ветка EMovieScenePlayerStatus::Playing
2240     Возвращает ETimeSliderPlaybackStatus::Playing
2241   Ветка EMovieScenePlayerStatus::Scrubbing
2242     Возвращает ETimeSliderPlaybackStatus::Scrubbing
2243   Ветка EMovieScenePlayerStatus::Stepping
2244     Возвращает ETimeSliderPlaybackStatus::Stepping
2245   Ветка EMovieScenePlayerStatus::Stopped
2246     Возвращает ETimeSliderPlaybackStatus::Stopped
2249 Возвращает ETimeSliderPlaybackStatus::Stopped
```

<a id="sym-1093729"></a>

## FSequencerTimeSliderController::OpenContextMenu

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2252 · function

```
TSharedPtr<SWidget> FSequencerTimeSliderController::OpenContextMenu(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST с фрагментами · строки 2252–2650

```
2254 Объявляет — using namespace UE::Sequencer;
2256 Операция — class SMarkedFramePropertyWidget : public SCompoundWidget, public FNotifyHook { public: UMovieScene* MovieSceneToModify; TSharedPtr<IStructureDetailsView> DetailsView; TWeakPtr<FSequencer> WeakSequencer; SLATE_BEGIN_ARGS(SMarkedFramePropertyWidget){} SLATE_END_ARGS() void Construct(const FArguments& InArgs, UMovieScene* InMovieScene, int32 InMarkedFrameIndex, TWeakPtr<FSequencer> InWeakSequencer) { MovieSceneToModify = InMovieScene; WeakSequencer = InWeakSequencer; FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor"); FDetailsViewArgs DetailsViewArgs; DetailsViewArgs.bAllowSearch = false; DetailsViewArgs.bShowScrollBar = false; DetailsViewArgs.NameAreaSettings = FDetailsViewArgs::HideNameArea; DetailsViewArgs.NotifyHook = this; FStructureDetailsViewArgs StructureDetailsViewArgs; StructureDetailsViewArgs.bShowObjects = true; StructureDetailsViewArgs.bShowAssets = true; StructureDetailsViewArgs.bShowClasses = true; StructureDetailsViewArgs.bShowInterfaces = true; TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FMovieSceneMarkedFrame::StaticStruct(), (uint8 *)&InMovieScene->GetMarkedFrames()[InMarkedFrameIndex]); DetailsView = PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureDetailsViewArgs, nullptr); DetailsView->GetDetailsView()->RegisterInstancedCustomPropertyTypeLayout("FrameNumber", FOnGetPropertyTypeCustomizationInstance::CreateSP(WeakSequencer.Pin().ToSharedRef(), &FSequencer::MakeFrameNumberDetailsCustomization)); DetailsView->SetStructureData(StructOnScope); ChildSlot [ DetailsView->GetWidget().ToSharedRef() ]; } virtual void NotifyPreChange( FProperty* PropertyAboutToChange ) override { MovieSceneToModify->Modify(); } virtual void NotifyPreChange( class FEditPropertyChain* PropertyAboutToChange ) override { MovieSceneToModify->Modify(); } }
2308 Объявляет — static const FName MenuName("Sequencer.TimelineMenu");
2309 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
2311   Объявляет — UToolMenu* TimelineMenu = UToolMenus::Get()->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu);
2312   Записывает в TimelineMenu->bSearchable значение false
2313   Записывает в TimelineMenu->bShouldCloseWindowAfterMenuSelection значение true
2315   Вызывает TimelineMenu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* const InMenu) { USequencerTimeSliderControllerMenuContext* Context = InMenu->FindContext<USequencerTimeSliderControllerMenuContext>(); if (!Context) { return; } TSharedPtr<FSequencerTimeSliderController> TimeSliderController = Context->WeakTimeSliderController.Pin(); if (!TimeSliderController.IsValid()) { return; } TSharedPtr<FSequencer> Sequencer = TimeSliderController->WeakSequencer.Pin(); if (!Sequencer.IsValid()) { return; } const bool bReadOnly = Sequencer->IsReadOnly(); const FGeometry& MyGeometry = Context->Geometry; const FPointerEvent& MouseEvent = Context->PointerEvent; const FFrameNumber& FrameNumber = Context->FrameNumber; FScrubRangeToScreen RangeToScreen = FScrubRangeToScreen(TimeSliderController->GetViewRange(), MyGeometry.Size); const float MousePixel = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X; FText CurrentTimeText = FText::FromString(Sequencer->GetNumericTypeInterface()->ToString(FrameNumber.Value)); // SequencerPlaybackRangeMenu { FToolMenuSection& Section = InMenu->AddSection("SequencerPlaybackRangeMenu", FText::Format(LOCTEXT("PlaybackRangeTextFormat", "Playback Range ({0}):"), CurrentTimeText)); TRange<FFrameNumber> PlaybackRange = TimeSliderController->TimeSliderArgs.PlaybackRange.Get(); TOptional<TRange<FFrameNumber>> SubSequenceRange = TimeSliderController->TimeSliderArgs.SubSequenceRange.Get(); Section.AddMenuEntry( "SetPlaybackStart", LOCTEXT("SetPlaybackStart", "Set Start Time"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController, FrameNumber] { TimeSliderController->SetPlaybackRangeStart(FrameNumber); }), FCanExecuteAction::CreateLambda([TimeSliderController, FrameNumber, PlaybackRange] { return !TimeSliderController->TimeSliderArgs.IsPlaybackRangeLocked.Get() && FrameNumber < UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange); }) ) ); Section.AddMenuEntry( "SetPlaybackEnd", LOCTEXT("SetPlaybackEnd", "Set End Time"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController, FrameNumber] { TimeSliderController->SetPlaybackRangeEnd(FrameNumber); }), FCanExecuteAction::CreateLambda([TimeSliderController, FrameNumber, PlaybackRange] { return !TimeSliderController->TimeSliderArgs.IsPlaybackRangeLocked.Get() && FrameNumber >= UE::MovieScene::DiscreteInclusiveLower(PlaybackRange); }) ) ); Section.AddMenuEntry( "ConformToSubsequenceRange", LOCTEXT("ConformToSubsequenceRange", "Conform to Range"), LOCTEXT("ConformToSubsequenceRangeTooltip", "Conform the start and end time to the extents of the subsequence range"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController, SubSequenceRange] { TimeSliderController->SetPlaybackRangeStart(SubSequenceRange.GetValue().GetLowerBoundValue()); TimeSliderController->SetPlaybackRangeEnd(SubSequenceRange.GetValue().GetUpperBoundValue()); }), FCanExecuteAction::CreateLambda([TimeSliderController, SubSequenceRange] { return !TimeSliderController->TimeSliderArgs.IsPlaybackRangeLocked.Get() && SubSequenceRange.IsSet(); }) ) ); Section.AddMenuEntry( "ToggleLocked", LOCTEXT("ToggleLocked", "Locked"), LOCTEXT("ToggleLockedTooltip", "Lock/Unlock the playback range"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController] { TimeSliderController->TimeSliderArgs.OnTogglePlaybackRangeLocked.ExecuteIfBound(); }), FCanExecuteAction::CreateLambda([bReadOnly]{ return !bReadOnly; }), FIsActionChecked::CreateLambda([TimeSliderController] { return TimeSliderController->TimeSliderArgs.IsPlaybackRangeLocked.Get(); }) ), EUserInterfaceActionType::ToggleButton ); } // SequencerSelectionRangeMenu { TRange<FFrameNumber> SelectionRange = TimeSliderController->TimeSliderArgs.SelectionRange.Get(); FToolMenuSection& Section = InMenu->AddSection("SequencerSelectionRangeMenu", FText::Format(LOCTEXT("SelectionRangeTextFormat", "Selection Range ({0}):"), CurrentTimeText)); Section.AddMenuEntry( "SetSelectionStart", LOCTEXT("SetSelectionStart", "Set Selection Start"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController, FrameNumber] { TimeSliderController->SetSelectionRangeStart(FrameNumber); }), FCanExecuteAction::CreateLambda([SelectionRange, FrameNumber] { return SelectionRange.IsEmpty() || FrameNumber < UE::MovieScene::DiscreteExclusiveUpper(SelectionRange); }) ) ); Section.AddMenuEntry( "SetSelectionEnd", LOCTEXT("SetSelectionEnd", "Set Selection End"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController, FrameNumber] { TimeSliderController->SetSelectionRangeEnd(FrameNumber); }), FCanExecuteAction::CreateLambda([SelectionRange, FrameNumber] { return SelectionRange.IsEmpty() || FrameNumber >= UE::MovieScene::DiscreteInclusiveLower(SelectionRange); }) ) ); Section.AddMenuEntry( "ClearSelectionRange", LOCTEXT("ClearSelectionRange", "Clear Selection Range"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController] { TimeSliderController->TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>::Empty()); }), FCanExecuteAction::CreateLambda([SelectionRange] { return !SelectionRange.IsEmpty(); }) ) ); } // SequencerParentChainMenu { UMovieSceneCompiledDataManager* CompiledDataManager = Sequencer->GetEvaluationTemplate().GetCompiledDataManager(); const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(Sequencer->GetEvaluationTemplate().GetCompiledDataID()); if (Hierarchy) { FToolMenuSection& Section = InMenu->AddSection("SequencerParentChainMenu", LOCTEXT("TimeSpace", "Time Space")); TArray<FMovieSceneSequenceID> ParentChain = TimeSliderController->TimeSliderArgs.ScrubPositionParentChain.Get(); for (FMovieSceneSequenceID ParentID : ParentChain) { FText ParentText = Sequencer->GetRootMovieSceneSequence()->GetDisplayName(); for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData()) { if (Pair.Key == ParentID && Pair.Value.GetSequence()) { ParentText = Pair.Value.GetSequence()->GetDisplayName(); break; } } Section.AddMenuEntry( FName(*ParentText.ToString()), ParentText, FText::Format(LOCTEXT("DisplayTimeSpace", "Display time in the space of {0}"), ParentText), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController, ParentID] { TimeSliderController->TimeSliderArgs.OnScrubPositionParentChanged.ExecuteIfBound(ParentID); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([TimeSliderController, ParentID] { return TimeSliderController->TimeSliderArgs.ScrubPositionParent.Get() == MovieSceneSequenceID::Invalid ? ParentID == TimeSliderController->TimeSliderArgs.ScrubPositionParentChain.Get().Last() : TimeSliderController->TimeSliderArgs.ScrubPositionParent.Get() == ParentID; }) ), EUserInterfaceActionType::RadioButton ); } } } // SequencerMarkMenu { FToolMenuSection& Section = InMenu->AddSection("SequencerMarkMenu", FText::Format(LOCTEXT("MarkTextFormat", "Mark ({0}):"), CurrentTimeText)); UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene(); bool bHasMarks = MovieScene->GetMarkedFrames().Num() > 0; int32 MarkedIndex = INDEX_NONE; const bool bTestLabelBox = true; TimeSliderController->HitTestMark(MyGeometry, RangeToScreen, MousePixel, bTestLabelBox, &MarkedIndex); FSequencerSelection& SequencerSelection = Sequencer->GetSelection(); TWeakPtr<FSequencer> WeakSequencer = Sequencer.ToWeakPtr(); if (MarkedIndex != INDEX_NONE) { const bool bIsSelected = SequencerSelection.MarkedFrames.IsSelected(MarkedIndex); if (!bIsSelected) { SequencerSelection.MarkedFrames.Empty(); SequencerSelection.MarkedFrames.Select(MarkedIndex); } Section.AddSubMenu(TEXT("MarkProperties"), LOCTEXT("MarkPropertiesLabel", "Properties"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([TimeSliderController, MovieScene, MarkedIndex, WeakSequencer](UToolMenu* InSubMenu) { const bool bLockedMarkedFrames = TimeSliderController->TimeSliderArgs.AreMarkedFramesLocked.Get(); TSharedRef<SMarkedFramePropertyWidget> Widget = SNew(SMarkedFramePropertyWidget, MovieScene, MarkedIndex, WeakSequencer); Widget->SetEnabled(!bLockedMarkedFrames); InSubMenu->AddMenuEntry("MarkPropertiesSection", FToolMenuEntry::InitWidget(NAME_None, Widget, FText::GetEmpty(), false)); }) ); } Section.AddMenuEntry( "AddMark", LOCTEXT("AddMarkAtPlayhead", "Add Mark at Playhead"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [TimeSliderController] { TimeSliderController->AddMarkAtFrame(TimeSliderController->TimeSliderArgs.ScrubPosition.Get().FloorToFrame()); }), FCanExecuteAction::CreateLambda([TimeSliderController, MarkedIndex] { return !TimeSliderController->TimeSliderArgs.AreMarkedFramesLocked.Get() && MarkedIndex == INDEX_NONE; })) ); Section.AddMenuEntry( "DeleteMark", LOCTEXT("DeleteSelectedMarks", "Delete Selected Marks"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController] { TimeSliderController->DeleteSelectedMarks(); }), FCanExecuteAction::CreateLambda([TimeSliderController, WeakSequencer] { TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin(); return !TimeSliderController->TimeSliderArgs.AreMarkedFramesLocked.Get() && Sequencer && Sequencer->GetSelection().MarkedFrames.Num() > 0; })) ); Section.AddMenuEntry( "DeleteAllMarks", LOCTEXT("DeleteAllMarks", "Delete All Marks"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController] { TimeSliderController->DeleteAllMarks(); }), FCanExecuteAction::CreateLambda([TimeSliderController, bHasMarks] { return !TimeSliderController->TimeSliderArgs.AreMarkedFramesLocked.Get() && bHasMarks; })) ); Section.AddMenuEntry( "ToggleLockedMarks", LOCTEXT("ToggleLockedMarks", "Locked"), LOCTEXT("ToggleLockedMarksTooltip", "Lock/Unlock all marked frames"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController] { TimeSliderController->TimeSliderArgs.OnToggleMarkedFramesLocked.ExecuteIfBound(); }), FCanExecuteAction::CreateLambda([bReadOnly]{ return !bReadOnly; }), FIsActionChecked::CreateLambda([TimeSliderController] { return TimeSliderController->TimeSliderArgs.AreMarkedFramesLocked.Get(); })), EUserInterfaceActionType::ToggleButton ); } }))
2633 Объявляет — USequencerTimeSliderControllerMenuContext* TimeSliderContext = NewObject<USequencerTimeSliderControllerMenuContext>();
2634 Записывает в TimeSliderContext->WeakTimeSliderController значение AsWeak()
2635 Записывает в TimeSliderContext->Geometry значение InGeometry
2636 Записывает в TimeSliderContext->PointerEvent значение InPointerEvent
2637 Записывает в TimeSliderContext->FrameNumber значение ComputeFrameTimeFromMouse( InGeometry, InPointerEvent.GetScreenSpacePosition(), FScrubRangeToScreen(GetViewRange(), InGeometry.Size) ).FrameNumber
2643 Объявляет — USequencerToolMenuContext* SequencerContext = NewObject<USequencerToolMenuContext>();
2644 Записывает в SequencerContext->WeakSequencer значение WeakSequencer
2646 Объявляет — FToolMenuContext MenuContext;
2647 Вызывает MenuContext.AddObject(TimeSliderContext)
2648 Вызывает MenuContext.AddObject(SequencerContext)
2649 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, MenuContext)
```

<a id="sym-1093730"></a>

## FSequencerTimeSliderController::OpenContextMenu::SMarkedFramePropertyWidget::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2263 · function

```
FSequencerTimeSliderController::OpenContextMenu::SMarkedFramePropertyWidget::SLATE_BEGIN_ARGS(SMarkedFramePropertyWidget)
```

AST · строки 2263–2263

```
2263 Пустое тело функции.
```

<a id="sym-1093731"></a>

## FSequencerTimeSliderController::OpenContextMenu::SMarkedFramePropertyWidget::SLATE_END_ARGS

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2264 · function

```
FSequencerTimeSliderController::OpenContextMenu::SMarkedFramePropertyWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 2264–2295

```
2268 Записывает в MovieSceneToModify значение InMovieScene
2269 Записывает в WeakSequencer значение InWeakSequencer
2271 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
2272 Объявляет — FDetailsViewArgs DetailsViewArgs;
2273 Записывает в DetailsViewArgs.bAllowSearch значение false
2274 Записывает в DetailsViewArgs.bShowScrollBar значение false
2275 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
2276 Записывает в DetailsViewArgs.NotifyHook значение this
2278 Объявляет — FStructureDetailsViewArgs StructureDetailsViewArgs;
2279 Записывает в StructureDetailsViewArgs.bShowObjects значение true
2280 Записывает в StructureDetailsViewArgs.bShowAssets значение true
2281 Записывает в StructureDetailsViewArgs.bShowClasses значение true
2282 Записывает в StructureDetailsViewArgs.bShowInterfaces значение true
2284 Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FMovieSceneMarkedFrame::StaticStruct(), (uint8 *)&InMovieScene->GetMarkedFrames()[InMarkedFrameIndex]);
2286 Записывает в DetailsView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureDetailsViewArgs, nullptr)
2287 Вызывает DetailsView->GetDetailsView()->RegisterInstancedCustomPropertyTypeLayout("FrameNumber", FOnGetPropertyTypeCustomizationInstance::CreateSP(WeakSequencer.Pin().ToSharedRef(), &FSequencer::MakeFrameNumberDetailsCustomization))
2289 Вызывает DetailsView->SetStructureData(StructOnScope)
2291 Операция — ChildSlot [ DetailsView->GetWidget().ToSharedRef() ]
```

<a id="sym-1093732"></a>

## FSequencerTimeSliderController::OpenContextMenu::SMarkedFramePropertyWidget::NotifyPreChange

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2297 · function

```
void FSequencerTimeSliderController::OpenContextMenu::SMarkedFramePropertyWidget::NotifyPreChange(FProperty * PropertyAboutToChange)
```

Передаёт управление MovieSceneToModify->Modify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2297–2300

```
2299 Вызывает MovieSceneToModify->Modify()
```

<a id="sym-1093733"></a>

## FSequencerTimeSliderController::OpenContextMenu::SMarkedFramePropertyWidget::NotifyPreChange

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2302 · function

```
void FSequencerTimeSliderController::OpenContextMenu::SMarkedFramePropertyWidget::NotifyPreChange(class FEditPropertyChain * PropertyAboutToChange)
```

Передаёт управление MovieSceneToModify->Modify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2302–2305

```
2304 Вызывает MovieSceneToModify->Modify()
```

<a id="sym-1093734"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2316 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202(UToolMenu* const InMenu)
```

Лямбда AST · строки 2316–2630

```
2315 Захват лямбды — []
2317 Объявляет — USequencerTimeSliderControllerMenuContext* Context = InMenu->FindContext<USequencerTimeSliderControllerMenuContext>();
2318 Если (!Context)
2320   Завершает вызов без значения
2323 Объявляет — TSharedPtr<FSequencerTimeSliderController> TimeSliderController = Context->WeakTimeSliderController.Pin();
2324 Если (!TimeSliderController.IsValid())
2326   Завершает вызов без значения
2329 Объявляет — TSharedPtr<FSequencer> Sequencer = TimeSliderController->WeakSequencer.Pin();
2330 Если (!Sequencer.IsValid())
2332   Завершает вызов без значения
2335 Объявляет — const bool bReadOnly = Sequencer->IsReadOnly();
2336 Объявляет — const FGeometry& MyGeometry = Context->Geometry;
2337 Объявляет — const FPointerEvent& MouseEvent = Context->PointerEvent;
2338 Объявляет — const FFrameNumber& FrameNumber = Context->FrameNumber;
2340 Объявляет — FScrubRangeToScreen RangeToScreen = FScrubRangeToScreen(TimeSliderController->GetViewRange(), MyGeometry.Size);
2341 Объявляет — const float MousePixel = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X;
2343 Объявляет — FText CurrentTimeText = FText::FromString(Sequencer->GetNumericTypeInterface()->ToString(FrameNumber.Value));
2346 Объявляет — FToolMenuSection& Section = InMenu->AddSection("SequencerPlaybackRangeMenu", FText::Format(LOCTEXT("PlaybackRangeTextFormat", "Playback Range ({0}):"), CurrentTimeText));
2348 Объявляет — TRange<FFrameNumber> PlaybackRange = TimeSliderController->TimeSliderArgs.PlaybackRange.Get();
2349 Объявляет — TOptional<TRange<FFrameNumber>> SubSequenceRange = TimeSliderController->TimeSliderArgs.SubSequenceRange.Get();
2351 Вызывает Section.AddMenuEntry( "SetPlaybackStart", LOCTEXT("SetPlaybackStart", "Set Start Time"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController, FrameNumber] { TimeSliderController->SetPlaybackRangeStart(FrameNumber); }), FCanExecuteAction::CreateLambda([TimeSliderController, FrameNumber, PlaybackRange] { return !TimeSliderController->TimeSliderArgs.IsPlaybackRangeLocked.Get() && FrameNumber < UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange); }) ) )
2368 Вызывает Section.AddMenuEntry( "SetPlaybackEnd", LOCTEXT("SetPlaybackEnd", "Set End Time"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController, FrameNumber] { TimeSliderController->SetPlaybackRangeEnd(FrameNumber); }), FCanExecuteAction::CreateLambda([TimeSliderController, FrameNumber, PlaybackRange] { return !TimeSliderController->TimeSliderArgs.IsPlaybackRangeLocked.Get() && FrameNumber >= UE::MovieScene::DiscreteInclusiveLower(PlaybackRange); }) ) )
2385 Вызывает Section.AddMenuEntry( "ConformToSubsequenceRange", LOCTEXT("ConformToSubsequenceRange", "Conform to Range"), LOCTEXT("ConformToSubsequenceRangeTooltip", "Conform the start and end time to the extents of the subsequence range"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController, SubSequenceRange] { TimeSliderController->SetPlaybackRangeStart(SubSequenceRange.GetValue().GetLowerBoundValue()); TimeSliderController->SetPlaybackRangeEnd(SubSequenceRange.GetValue().GetUpperBoundValue()); }), FCanExecuteAction::CreateLambda([TimeSliderController, SubSequenceRange] { return !TimeSliderController->TimeSliderArgs.IsPlaybackRangeLocked.Get() && SubSequenceRange.IsSet(); }) ) )
2403 Вызывает Section.AddMenuEntry( "ToggleLocked", LOCTEXT("ToggleLocked", "Locked"), LOCTEXT("ToggleLockedTooltip", "Lock/Unlock the playback range"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController] { TimeSliderController->TimeSliderArgs.OnTogglePlaybackRangeLocked.ExecuteIfBound(); }), FCanExecuteAction::CreateLambda([bReadOnly]{ return !bReadOnly; }), FIsActionChecked::CreateLambda([TimeSliderController] { return TimeSliderController->TimeSliderArgs.IsPlaybackRangeLocked.Get(); }) ), EUserInterfaceActionType::ToggleButton )
2425 Объявляет — TRange<FFrameNumber> SelectionRange = TimeSliderController->TimeSliderArgs.SelectionRange.Get();
2426 Объявляет — FToolMenuSection& Section = InMenu->AddSection("SequencerSelectionRangeMenu", FText::Format(LOCTEXT("SelectionRangeTextFormat", "Selection Range ({0}):"), CurrentTimeText));
2428 Вызывает Section.AddMenuEntry( "SetSelectionStart", LOCTEXT("SetSelectionStart", "Set Selection Start"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController, FrameNumber] { TimeSliderController->SetSelectionRangeStart(FrameNumber); }), FCanExecuteAction::CreateLambda([SelectionRange, FrameNumber] { return SelectionRange.IsEmpty() || FrameNumber < UE::MovieScene::DiscreteExclusiveUpper(SelectionRange); }) ) )
2445 Вызывает Section.AddMenuEntry( "SetSelectionEnd", LOCTEXT("SetSelectionEnd", "Set Selection End"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController, FrameNumber] { TimeSliderController->SetSelectionRangeEnd(FrameNumber); }), FCanExecuteAction::CreateLambda([SelectionRange, FrameNumber] { return SelectionRange.IsEmpty() || FrameNumber >= UE::MovieScene::DiscreteInclusiveLower(SelectionRange); }) ) )
2462 Вызывает Section.AddMenuEntry( "ClearSelectionRange", LOCTEXT("ClearSelectionRange", "Clear Selection Range"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController] { TimeSliderController->TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>::Empty()); }), FCanExecuteAction::CreateLambda([SelectionRange] { return !SelectionRange.IsEmpty(); }) ) )
2482 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = Sequencer->GetEvaluationTemplate().GetCompiledDataManager();
2483 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(Sequencer->GetEvaluationTemplate().GetCompiledDataID());
2485 Если (Hierarchy)
2487   Объявляет — FToolMenuSection& Section = InMenu->AddSection("SequencerParentChainMenu", LOCTEXT("TimeSpace", "Time Space"));
2489   Объявляет — TArray<FMovieSceneSequenceID> ParentChain = TimeSliderController->TimeSliderArgs.ScrubPositionParentChain.Get();
2490   Перебор — for (FMovieSceneSequenceID ParentID : ParentChain)
2492     Объявляет — FText ParentText = Sequencer->GetRootMovieSceneSequence()->GetDisplayName();
2494     Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
2496       Если (Pair.Key == ParentID && Pair.Value.GetSequence())
2498         Записывает в ParentText значение Pair.Value.GetSequence()->GetDisplayName()
2499         Выходит из ближайшего цикла или switch — break;
2503     Вызывает Section.AddMenuEntry( FName(*ParentText.ToString()), ParentText, FText::Format(LOCTEXT("DisplayTimeSpace", "Display time in the space of {0}"), ParentText), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController, ParentID] { TimeSliderController->TimeSliderArgs.OnScrubPositionParentChanged.ExecuteIfBound(ParentID); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([TimeSliderController, ParentID] { return TimeSliderController->TimeSliderArgs.ScrubPositionParent.Get() == MovieSceneSequenceID::Invalid ? ParentID == TimeSliderController->TimeSliderArgs.ScrubPositionParentChain.Get().Last() : TimeSliderController->TimeSliderArgs.ScrubPositionParent.Get() == ParentID; }) ), EUserInterfaceActionType::RadioButton )
2529 Объявляет — FToolMenuSection& Section = InMenu->AddSection("SequencerMarkMenu", FText::Format(LOCTEXT("MarkTextFormat", "Mark ({0}):"), CurrentTimeText));
2531 Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
2532 Объявляет — bool bHasMarks = MovieScene->GetMarkedFrames().Num() > 0;
2534 Объявляет — int32 MarkedIndex = INDEX_NONE;
2535 Объявляет — const bool bTestLabelBox = true;
2536 Вызывает TimeSliderController->HitTestMark(MyGeometry, RangeToScreen, MousePixel, bTestLabelBox, &MarkedIndex)
2538 Объявляет — FSequencerSelection& SequencerSelection = Sequencer->GetSelection();
2539 Объявляет — TWeakPtr<FSequencer> WeakSequencer = Sequencer.ToWeakPtr();
2541 Если (MarkedIndex != INDEX_NONE)
2543   Объявляет — const bool bIsSelected = SequencerSelection.MarkedFrames.IsSelected(MarkedIndex);
2544   Если (!bIsSelected)
2546     Вызывает SequencerSelection.MarkedFrames.Empty()
2547     Вызывает SequencerSelection.MarkedFrames.Select(MarkedIndex)
2550   Вызывает Section.AddSubMenu(TEXT("MarkProperties"), LOCTEXT("MarkPropertiesLabel", "Properties"), FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([TimeSliderController, MovieScene, MarkedIndex, WeakSequencer](UToolMenu* InSubMenu) { const bool bLockedMarkedFrames = TimeSliderController->TimeSliderArgs.AreMarkedFramesLocked.Get(); TSharedRef<SMarkedFramePropertyWidget> Widget = SNew(SMarkedFramePropertyWidget, MovieScene, MarkedIndex, WeakSequencer); Widget->SetEnabled(!bLockedMarkedFrames); InSubMenu->AddMenuEntry("MarkPropertiesSection", FToolMenuEntry::InitWidget(NAME_None, Widget, FText::GetEmpty(), false)); }) )
2561 Вызывает Section.AddMenuEntry( "AddMark", LOCTEXT("AddMarkAtPlayhead", "Add Mark at Playhead"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [TimeSliderController] { TimeSliderController->AddMarkAtFrame(TimeSliderController->TimeSliderArgs.ScrubPosition.Get().FloorToFrame()); }), FCanExecuteAction::CreateLambda([TimeSliderController, MarkedIndex] { return !TimeSliderController->TimeSliderArgs.AreMarkedFramesLocked.Get() && MarkedIndex == INDEX_NONE; })) )
2577 Вызывает Section.AddMenuEntry( "DeleteMark", LOCTEXT("DeleteSelectedMarks", "Delete Selected Marks"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController] { TimeSliderController->DeleteSelectedMarks(); }), FCanExecuteAction::CreateLambda([TimeSliderController, WeakSequencer] { TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin(); return !TimeSliderController->TimeSliderArgs.AreMarkedFramesLocked.Get() && Sequencer && Sequencer->GetSelection().MarkedFrames.Num() > 0; })) )
2596 Вызывает Section.AddMenuEntry( "DeleteAllMarks", LOCTEXT("DeleteAllMarks", "Delete All Marks"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController] { TimeSliderController->DeleteAllMarks(); }), FCanExecuteAction::CreateLambda([TimeSliderController, bHasMarks] { return !TimeSliderController->TimeSliderArgs.AreMarkedFramesLocked.Get() && bHasMarks; })) )
2612 Вызывает Section.AddMenuEntry( "ToggleLockedMarks", LOCTEXT("ToggleLockedMarks", "Locked"), LOCTEXT("ToggleLockedMarksTooltip", "Lock/Unlock all marked frames"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([TimeSliderController] { TimeSliderController->TimeSliderArgs.OnToggleMarkedFramesLocked.ExecuteIfBound(); }), FCanExecuteAction::CreateLambda([bReadOnly]{ return !bReadOnly; }), FIsActionChecked::CreateLambda([TimeSliderController] { return TimeSliderController->TimeSliderArgs.AreMarkedFramesLocked.Get(); })), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-1093735"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10302

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2358 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10302
```

Лямбда AST · строки 2358–2360

```
2357 Захват лямбды — [TimeSliderController, FrameNumber]
2359 Вызывает TimeSliderController->SetPlaybackRangeStart(FrameNumber)
```

<a id="sym-1093736"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10402

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2362 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10402
```

Лямбда AST · строки 2362–2364

```
2361 Захват лямбды — [TimeSliderController, FrameNumber, PlaybackRange]
2363 Возвращает !TimeSliderController->TimeSliderArgs.IsPlaybackRangeLocked.Get() && FrameNumber < UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange)
```

<a id="sym-1093737"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10502

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2375 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10502
```

Лямбда AST · строки 2375–2377

```
2374 Захват лямбды — [TimeSliderController, FrameNumber]
2376 Вызывает TimeSliderController->SetPlaybackRangeEnd(FrameNumber)
```

<a id="sym-1093738"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10602

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2379 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10602
```

Лямбда AST · строки 2379–2381

```
2378 Захват лямбды — [TimeSliderController, FrameNumber, PlaybackRange]
2380 Возвращает !TimeSliderController->TimeSliderArgs.IsPlaybackRangeLocked.Get() && FrameNumber >= UE::MovieScene::DiscreteInclusiveLower(PlaybackRange)
```

<a id="sym-1093739"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10702

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2392 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10702
```

Лямбда AST · строки 2392–2395

```
2391 Захват лямбды — [TimeSliderController, SubSequenceRange]
2393 Вызывает TimeSliderController->SetPlaybackRangeStart(SubSequenceRange.GetValue().GetLowerBoundValue())
2394 Вызывает TimeSliderController->SetPlaybackRangeEnd(SubSequenceRange.GetValue().GetUpperBoundValue())
```

<a id="sym-1093740"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10802

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2397 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10802
```

Лямбда AST · строки 2397–2399

```
2396 Захват лямбды — [TimeSliderController, SubSequenceRange]
2398 Возвращает !TimeSliderController->TimeSliderArgs.IsPlaybackRangeLocked.Get() && SubSequenceRange.IsSet()
```

<a id="sym-1093741"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10902

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2410 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10902
```

Лямбда AST · строки 2410–2412

```
2409 Захват лямбды — [TimeSliderController]
2411 Вызывает TimeSliderController->TimeSliderArgs.OnTogglePlaybackRangeLocked.ExecuteIfBound()
```

<a id="sym-1093742"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10a02

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2413 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10a02
```

Лямбда AST · строки 2413–2413

```
2413 Захват лямбды — [bReadOnly]
2413 Возвращает !bReadOnly
```

<a id="sym-1093743"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10b02

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2415 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10b02
```

Лямбда AST · строки 2415–2417

```
2414 Захват лямбды — [TimeSliderController]
2416 Возвращает TimeSliderController->TimeSliderArgs.IsPlaybackRangeLocked.Get()
```

<a id="sym-1093744"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10c02

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2435 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10c02
```

Лямбда AST · строки 2435–2437

```
2434 Захват лямбды — [TimeSliderController, FrameNumber]
2436 Вызывает TimeSliderController->SetSelectionRangeStart(FrameNumber)
```

<a id="sym-1093745"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10d02

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2439 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10d02
```

Лямбда AST · строки 2439–2441

```
2438 Захват лямбды — [SelectionRange, FrameNumber]
2440 Возвращает SelectionRange.IsEmpty() || FrameNumber < UE::MovieScene::DiscreteExclusiveUpper(SelectionRange)
```

<a id="sym-1093746"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10e02

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2452 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10e02
```

Лямбда AST · строки 2452–2454

```
2451 Захват лямбды — [TimeSliderController, FrameNumber]
2453 Вызывает TimeSliderController->SetSelectionRangeEnd(FrameNumber)
```

<a id="sym-1093747"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10f02

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2456 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf10f02
```

Лямбда AST · строки 2456–2458

```
2455 Захват лямбды — [SelectionRange, FrameNumber]
2457 Возвращает SelectionRange.IsEmpty() || FrameNumber >= UE::MovieScene::DiscreteInclusiveLower(SelectionRange)
```

<a id="sym-1093748"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11002

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2469 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11002
```

Лямбда AST · строки 2469–2471

```
2468 Захват лямбды — [TimeSliderController]
2470 Вызывает TimeSliderController->TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>::Empty())
```

<a id="sym-1093749"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11102

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2473 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11102
```

Лямбда AST · строки 2473–2475

```
2472 Захват лямбды — [SelectionRange]
2474 Возвращает !SelectionRange.IsEmpty()
```

<a id="sym-1093750"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11202

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2510 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11202
```

Лямбда AST · строки 2510–2512

```
2509 Захват лямбды — [TimeSliderController, ParentID]
2511 Вызывает TimeSliderController->TimeSliderArgs.OnScrubPositionParentChanged.ExecuteIfBound(ParentID)
```

<a id="sym-1093751"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11302

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2515 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11302
```

Лямбда AST · строки 2515–2519

```
2514 Захват лямбды — [TimeSliderController, ParentID]
2516 Возвращает TimeSliderController->TimeSliderArgs.ScrubPositionParent.Get() == MovieSceneSequenceID::Invalid ? ParentID == TimeSliderController->TimeSliderArgs.ScrubPositionParentChain.Get().Last() : TimeSliderController->TimeSliderArgs.ScrubPositionParent.Get() == ParentID
```

<a id="sym-1093752"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11402

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2552 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11402(UToolMenu* InSubMenu)
```

Лямбда AST · строки 2552–2557

```
2551 Захват лямбды — [TimeSliderController, MovieScene, MarkedIndex, WeakSequencer]
2553 Объявляет — const bool bLockedMarkedFrames = TimeSliderController->TimeSliderArgs.AreMarkedFramesLocked.Get();
2554 Объявляет — TSharedRef<SMarkedFramePropertyWidget> Widget = SNew(SMarkedFramePropertyWidget, MovieScene, MarkedIndex, WeakSequencer);
2555 Вызывает Widget->SetEnabled(!bLockedMarkedFrames)
2556 Вызывает InSubMenu->AddMenuEntry("MarkPropertiesSection", FToolMenuEntry::InitWidget(NAME_None, Widget, FText::GetEmpty(), false))
```

<a id="sym-1093753"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11502

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2568 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11502
```

Лямбда AST · строки 2568–2570

```
2567 Захват лямбды — [TimeSliderController]
2569 Вызывает TimeSliderController->AddMarkAtFrame(TimeSliderController->TimeSliderArgs.ScrubPosition.Get().FloorToFrame())
```

<a id="sym-1093754"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11602

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2572 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11602
```

Лямбда AST · строки 2572–2574

```
2571 Захват лямбды — [TimeSliderController, MarkedIndex]
2573 Возвращает !TimeSliderController->TimeSliderArgs.AreMarkedFramesLocked.Get() && MarkedIndex == INDEX_NONE
```

<a id="sym-1093755"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11702

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2584 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11702
```

Лямбда AST · строки 2584–2586

```
2583 Захват лямбды — [TimeSliderController]
2585 Вызывает TimeSliderController->DeleteSelectedMarks()
```

<a id="sym-1093756"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11802

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2588 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11802
```

Лямбда AST · строки 2588–2593

```
2587 Захват лямбды — [TimeSliderController, WeakSequencer]
2589 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
2591 Возвращает !TimeSliderController->TimeSliderArgs.AreMarkedFramesLocked.Get() && Sequencer && Sequencer->GetSelection().MarkedFrames.Num() > 0
```

<a id="sym-1093757"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11902

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2603 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11902
```

Лямбда AST · строки 2603–2605

```
2602 Захват лямбды — [TimeSliderController]
2604 Вызывает TimeSliderController->DeleteAllMarks()
```

<a id="sym-1093758"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11a02

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2607 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11a02
```

Лямбда AST · строки 2607–2609

```
2606 Захват лямбды — [TimeSliderController, bHasMarks]
2608 Возвращает !TimeSliderController->TimeSliderArgs.AreMarkedFramesLocked.Get() && bHasMarks
```

<a id="sym-1093759"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11b02

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2619 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11b02
```

Лямбда AST · строки 2619–2621

```
2618 Захват лямбды — [TimeSliderController]
2620 Вызывает TimeSliderController->TimeSliderArgs.OnToggleMarkedFramesLocked.ExecuteIfBound()
```

<a id="sym-1093760"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11c02

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2622 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11c02
```

Лямбда AST · строки 2622–2622

```
2622 Захват лямбды — [bReadOnly]
2622 Возвращает !bReadOnly
```

<a id="sym-1093761"></a>

## FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11d02

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2624 · function

```
FSequencerTimeSliderController::OpenContextMenu::__anon1c5e4cf10202::__anon1c5e4cf11d02
```

Лямбда AST · строки 2624–2626

```
2623 Захват лямбды — [TimeSliderController]
2625 Возвращает TimeSliderController->TimeSliderArgs.AreMarkedFramesLocked.Get()
```

<a id="sym-1093762"></a>

## FSequencerTimeSliderController::ClampViewRange

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2652 · function

```
void FSequencerTimeSliderController::ClampViewRange(double & NewRangeMin,double & NewRangeMax)
```

AST · строки 2652–2673

```
2654 Объявляет — bool bNeedsClampSet = false;
2655 Объявляет — double NewClampRangeMin = TimeSliderArgs.ClampRange.Get().GetLowerBoundValue();
2656 Если ( NewRangeMin < TimeSliderArgs.ClampRange.Get().GetLowerBoundValue() )
2658   Записывает в NewClampRangeMin значение NewRangeMin
2659   Записывает в bNeedsClampSet значение true
2662 Объявляет — double NewClampRangeMax = TimeSliderArgs.ClampRange.Get().GetUpperBoundValue();
2663 Если ( NewRangeMax > TimeSliderArgs.ClampRange.Get().GetUpperBoundValue() )
2665   Записывает в NewClampRangeMax значение NewRangeMax
2666   Записывает в bNeedsClampSet значение true
2669 Если (bNeedsClampSet)
2671   Вызывает SetClampRange(NewClampRangeMin, NewClampRangeMax)
```

<a id="sym-1093763"></a>

## FSequencerTimeSliderController::SetViewRange

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2675 · function

```
void FSequencerTimeSliderController::SetViewRange(double NewRangeMin,double NewRangeMax,EViewRangeInterpolation Interpolation)
```

AST · строки 2675–2711

```
2680 Если (NewRangeMin == 0.f || NewRangeMax == 0.f)
2682   Завершает вызов без значения
2686 Объявляет — double MinVisibleTimeRange = FFrameNumber(1) / GetTickResolution();
2687 Объявляет — TRange<double> ExistingViewRange = GetViewRange();
2688 Объявляет — TRange<double> ExistingClampRange = TimeSliderArgs.ClampRange.Get();
2690 Если (NewRangeMax == ExistingViewRange.GetUpperBoundValue())
2692   Если (NewRangeMin > NewRangeMax - MinVisibleTimeRange)
2694     Записывает в NewRangeMin значение NewRangeMax - MinVisibleTimeRange
2697 Иначе
2697   Если (NewRangeMax < NewRangeMin + MinVisibleTimeRange)
2699     Записывает в NewRangeMax значение NewRangeMin + MinVisibleTimeRange
2703 Объявляет — const TRange<double> NewRange = TRange<double>::Intersection(TRange<double>(NewRangeMin, NewRangeMax), ExistingClampRange);
2704 Вызывает TimeSliderArgs.OnViewRangeChanged.ExecuteIfBound( NewRange, Interpolation )
2706 Если ( !TimeSliderArgs.ViewRange.IsBound() )
2709   Вызывает TimeSliderArgs.ViewRange.Set( NewRange )
```

<a id="sym-1093764"></a>

## FSequencerTimeSliderController::SetClampRange

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2713 · function

```
void FSequencerTimeSliderController::SetClampRange(double NewRangeMin,double NewRangeMax)
```

AST · строки 2713–2724

```
2715 Объявляет — const TRange<double> NewRange(NewRangeMin, NewRangeMax);
2717 Вызывает TimeSliderArgs.OnClampRangeChanged.ExecuteIfBound(NewRange)
2719 Если ( !TimeSliderArgs.ClampRange.IsBound() )
2722   Вызывает TimeSliderArgs.ClampRange.Set(NewRange)
```

<a id="sym-1093765"></a>

## FSequencerTimeSliderController::SetPlayRange

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2726 · function

```
void FSequencerTimeSliderController::SetPlayRange(FFrameNumber RangeStart,int32 RangeDuration)
```

AST · строки 2726–2739

```
2728 Вызывает check(RangeDuration >= 0)
2730 Объявляет — const TRange<FFrameNumber> NewRange(RangeStart, RangeStart + RangeDuration);
2732 Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(NewRange)
2734 Если ( !TimeSliderArgs.PlaybackRange.IsBound() )
2737   Вызывает TimeSliderArgs.PlaybackRange.Set(NewRange)
```

<a id="sym-1093766"></a>

## FSequencerTimeSliderController::SetSelectionRange

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2741 · function

```
void FSequencerTimeSliderController::SetSelectionRange(const TRange<FFrameNumber> & NewRange)
```

Передаёт управление TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound с аргументами NewRange. Сам вызов записан как отдельная инструкция.

AST · строки 2741–2744

```
2743 Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(NewRange)
```

<a id="sym-1093767"></a>

## FSequencerTimeSliderController::ZoomByDelta

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2746 · function

```
bool FSequencerTimeSliderController::ZoomByDelta(float InDelta,float MousePositionFraction)
```

AST · строки 2746–2765

```
2748 Объявляет — TRange<double> LocalViewRange = GetViewRange().GetAnimationTarget();
2749 Объявляет — double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
2750 Объявляет — double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
2751 Объявляет — const double OutputViewSize = LocalViewRangeMax - LocalViewRangeMin;
2752 Объявляет — const double OutputChange = OutputViewSize * InDelta;
2754 Объявляет — double NewViewOutputMin = LocalViewRangeMin - (OutputChange * MousePositionFraction);
2755 Объявляет — double NewViewOutputMax = LocalViewRangeMax + (OutputChange * (1.f - MousePositionFraction));
2757 Если ( NewViewOutputMin < NewViewOutputMax )
2759   Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
2760   Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Animated)
2761   Возвращает true
2764 Возвращает false
```

<a id="sym-1093768"></a>

## FSequencerTimeSliderController::PanByDelta

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2767 · function

```
void FSequencerTimeSliderController::PanByDelta(float InDelta)
```

AST · строки 2767–2782

```
2769 Объявляет — TRange<double> LocalViewRange = GetViewRange().GetAnimationTarget();
2771 Объявляет — double CurrentMin = LocalViewRange.GetLowerBoundValue();
2772 Объявляет — double CurrentMax = LocalViewRange.GetUpperBoundValue();
2775 Обновляет InDelta операцией *= с ScrubConstants::ScrollPanFraction * (CurrentMax - CurrentMin)
2777 Объявляет — double NewViewOutputMin = CurrentMin + InDelta;
2778 Объявляет — double NewViewOutputMax = CurrentMax + InDelta;
2780 Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
2781 Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Animated)
```

<a id="sym-1093769"></a>

## FSequencerTimeSliderController::HitTestRangeStart

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2785 · function

```
bool FSequencerTimeSliderController::HitTestRangeStart(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

AST · строки 2785–2793

```
2787 Объявляет — static float BrushSizeInStateUnits = 6.f, DragToleranceSlateUnits = 2.f, MouseTolerance = 2.f;
2788 Объявляет — const float RangeStartPixel = RangeToScreen.InputToLocalX(Range.GetLowerBoundValue());
2791 Возвращает HitPixel >= RangeStartPixel - MouseTolerance - DragToleranceSlateUnits && HitPixel <= RangeStartPixel + MouseTolerance + BrushSizeInStateUnits + DragToleranceSlateUnits
```

<a id="sym-1093770"></a>

## FSequencerTimeSliderController::HitTestRangeEnd

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2795 · function

```
bool FSequencerTimeSliderController::HitTestRangeEnd(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

AST · строки 2795–2803

```
2797 Объявляет — static float BrushSizeInStateUnits = 6.f, DragToleranceSlateUnits = 2.f, MouseTolerance = 2.f;
2798 Объявляет — const float RangeEndPixel = RangeToScreen.InputToLocalX(Range.GetUpperBoundValue());
2801 Возвращает HitPixel >= RangeEndPixel - MouseTolerance - BrushSizeInStateUnits - DragToleranceSlateUnits && HitPixel <= RangeEndPixel + MouseTolerance + DragToleranceSlateUnits
```

<a id="sym-1093771"></a>

## FSequencerTimeSliderController::HitTestMark

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2805 · function

```
bool FSequencerTimeSliderController::HitTestMark(const FGeometry & AllottedGeometry,const FScrubRangeToScreen & RangeToScreen,float HitPixel,bool bTestLabelBox,int32 * OutMarkIndex,FFrameNumber * OutMarkFrameNumber) const
```

AST · строки 2805–2875

```
2807 Если (OutMarkIndex)
2809   Записывает в *OutMarkIndex значение INDEX_NONE
2811 Если (OutMarkFrameNumber)
2813   Записывает в *OutMarkFrameNumber значение 0
2816 Если (!WeakSequencer.Pin()->GetSequencerSettings()->GetShowMarkedFrames())
2818   Возвращает false
2821 Объявляет — const TArray<FMovieSceneMarkedFrame> & MarkedFrames = TimeSliderArgs.MarkedFrames.Get();
2822 Если (MarkedFrames.Num() < 1)
2824   Возвращает false
2827 Объявляет — static float BrushSizeInStateUnits = 3.f, DragToleranceSlateUnits = 2.f, MouseTolerance = 2.f;
2829 Цикл — for (int32 MarkIndex = 0; MarkIndex < MarkedFrames.Num(); ++MarkIndex)
2831   Объявляет — double Seconds = MarkedFrames[MarkIndex].FrameNumber / GetTickResolution();
2833   Объявляет — float MarkPixel = RangeToScreen.InputToLocalX(Seconds);
2836   Если ((HitPixel >= MarkPixel - MouseTolerance - DragToleranceSlateUnits && HitPixel <= MarkPixel + MouseTolerance + BrushSizeInStateUnits + DragToleranceSlateUnits) || (HitPixel >= MarkPixel - MouseTolerance - BrushSizeInStateUnits - DragToleranceSlateUnits && HitPixel <= MarkPixel + MouseTolerance + DragToleranceSlateUnits))
2841     Если (OutMarkIndex)
2843       Записывает в *OutMarkIndex значение MarkIndex
2845     Если (OutMarkFrameNumber)
2847       Записывает в *OutMarkFrameNumber значение MarkedFrames[MarkIndex].FrameNumber
2849     Возвращает true
2853   Если (bTestLabelBox)
2855     Объявляет — FVector2D TextPosition, TextSize;
2856     Объявляет — bool bDrawLeft;
2857     Вызывает GetMarkLabelGeometry(AllottedGeometry, RangeToScreen, MarkedFrames[MarkIndex], TextPosition, TextSize, bDrawLeft)
2858     Объявляет — FVector2D TextBoxSize = TextSize + ScrubConstants::MarkLabelBoxMargin + ScrubConstants::MarkLabelBoxWideMargin;
2859     Если (HitPixel >= MarkPixel && HitPixel <= MarkPixel + TextBoxSize.X)
2861       Если (OutMarkIndex)
2863         Записывает в *OutMarkIndex значение MarkIndex
2865       Если (OutMarkFrameNumber)
2867         Записывает в *OutMarkFrameNumber значение MarkedFrames[MarkIndex].FrameNumber
2869       Возвращает true
2874 Возвращает false
```

<a id="sym-1093772"></a>

## FSequencerTimeSliderController::GetMarkLabelGeometry

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2877 · function

```
void FSequencerTimeSliderController::GetMarkLabelGeometry(const FGeometry & AllottedGeometry,const FScrubRangeToScreen & RangeToScreen,const FMovieSceneMarkedFrame & MarkedFrame,FVector2D & OutPosition,FVector2D & OutSize,bool & bIsDrawLeft) const
```

AST · строки 2877–2894

```
2879 Объявляет — double Seconds = MarkedFrame.FrameNumber / GetTickResolution();
2880 Объявляет — float MarkPixel = RangeToScreen.InputToLocalX(Seconds);
2882 Объявляет — const FString& LabelString = MarkedFrame.Label;
2883 Объявляет — FVector2D TextSize = FontMeasureService->Measure(LabelString, SmallLayoutFont);
2886 Объявляет — bool bDrawLeft = (AllottedGeometry.Size.X - MarkPixel) < (TextSize.X + ScrubConstants::MarkLabelBoxMargin + ScrubConstants::MarkLabelBoxWideMargin);
2887 Объявляет — float TextPosition = bDrawLeft ? MarkPixel - TextSize.X - ScrubConstants::MarkLabelBoxMargin : MarkPixel + ScrubConstants::MarkLabelBoxMargin;
2891 Записывает в OutPosition значение FVector2D(TextPosition, 0)
2892 Записывает в OutSize значение TextSize
2893 Записывает в bIsDrawLeft значение bDrawLeft
```

<a id="sym-1093773"></a>

## FSequencerTimeSliderController::SnapTimeToNearestKey

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2896 · function

```
FFrameTime FSequencerTimeSliderController::SnapTimeToNearestKey(const FPointerEvent & MouseEvent,const FScrubRangeToScreen & RangeToScreen,float CursorPos,FFrameTime InTime) const
```

AST · строки 2896–2936

```
2898 Объявляет — using namespace UE::Sequencer;
2900 Если (!WeakSequencer.IsValid())
2902   Возвращает InTime
2905 Если (TimeSliderArgs.OnGetNearestKey.IsBound())
2907   Объявляет — ENearestKeyOption NearestKeyOption = ENearestKeyOption::NKO_None;
2909   Если (WeakSequencer.Pin()->GetSequencerSettings()->GetSnapPlayTimeToKeys() || MouseEvent.IsShiftDown())
2911     Вызывает EnumAddFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchKeys)
2914   Если (WeakSequencer.Pin()->GetSequencerSettings()->GetSnapPlayTimeToSections() || MouseEvent.IsShiftDown())
2916     Вызывает EnumAddFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchSections)
2919   Если (WeakSequencer.Pin()->GetSequencerSettings()->GetSnapPlayTimeToMarkers() || MouseEvent.IsShiftDown())
2921     Вызывает EnumAddFlags(NearestKeyOption, ENearestKeyOption::NKO_SearchMarkers)
2924   Объявляет — FFrameNumber NearestKey = TimeSliderArgs.OnGetNearestKey.Execute(InTime, NearestKeyOption);
2926   Объявляет — float LocalKeyPos = RangeToScreen.InputToLocalX( NearestKey / GetTickResolution() );
2927   Объявляет — static float MouseTolerance = 20.f;
2929   Если (FMath::IsNearlyEqual(LocalKeyPos, CursorPos, MouseTolerance))
2931     Возвращает NearestKey
2935 Возвращает InTime
```

<a id="sym-1093774"></a>

## FSequencerTimeSliderController::SetPlaybackRangeStart

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2938 · function

```
void FSequencerTimeSliderController::SetPlaybackRangeStart(FFrameNumber NewStart)
```

AST · строки 2938–2948

```
2940 Объявляет — TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
2942 Записывает в NewStart значение SnapSequencerTime(NewStart).FrameNumber
2944 Если (NewStart <= UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange))
2946   Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, PlaybackRange.GetUpperBound()))
```

<a id="sym-1093775"></a>

## FSequencerTimeSliderController::SetPlaybackRangeEnd

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2950 · function

```
void FSequencerTimeSliderController::SetPlaybackRangeEnd(FFrameNumber NewEnd)
```

AST · строки 2950–2960

```
2952 Объявляет — TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
2954 Записывает в NewEnd значение SnapSequencerTime(NewEnd).FrameNumber
2956 Если (NewEnd >= UE::MovieScene::DiscreteInclusiveLower(PlaybackRange))
2958   Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(PlaybackRange.GetLowerBound(), TRangeBound<FFrameNumber>::Exclusive(NewEnd)))
```

<a id="sym-1093776"></a>

## FSequencerTimeSliderController::SetSelectionRangeStart

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2962 · function

```
void FSequencerTimeSliderController::SetSelectionRangeStart(FFrameNumber NewStart)
```

AST · строки 2962–2976

```
2964 Объявляет — TRange<FFrameNumber> SelectionRange = TimeSliderArgs.SelectionRange.Get();
2966 Записывает в NewStart значение SnapSequencerTime(NewStart).FrameNumber
2968 Если (SelectionRange.IsEmpty())
2970   Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, NewStart + 1))
2972 Иначе
2972   Если (NewStart <= UE::MovieScene::DiscreteExclusiveUpper(SelectionRange))
2974     Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, SelectionRange.GetUpperBound()))
```

<a id="sym-1093777"></a>

## FSequencerTimeSliderController::SetSelectionRangeEnd

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2978 · function

```
void FSequencerTimeSliderController::SetSelectionRangeEnd(FFrameNumber NewEnd)
```

AST · строки 2978–2992

```
2980 Объявляет — TRange<FFrameNumber> SelectionRange = TimeSliderArgs.SelectionRange.Get();
2982 Записывает в NewEnd значение SnapSequencerTime(NewEnd).FrameNumber
2984 Если (SelectionRange.IsEmpty())
2986   Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewEnd - 1, NewEnd))
2988 Иначе
2988   Если (NewEnd >= UE::MovieScene::DiscreteInclusiveLower(SelectionRange))
2990     Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(SelectionRange.GetLowerBound(), TRangeBound<FFrameNumber>::Exclusive(NewEnd)))
```

<a id="sym-1093778"></a>

## FSequencerTimeSliderController::HandleDragMark_NoDragType

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 2994 · function

```
void FSequencerTimeSliderController::HandleDragMark_NoDragType(const int32 InMarkIndex)
```

AST · строки 2994–3026

```
2996 Объявляет — using namespace UE::Sequencer;
2998 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
2999 Если (!Sequencer->GetSequencerSettings()->GetShowMarkedFrames())
3001   Завершает вызов без значения
3004 Объявляет — FSequencerSelection& SequencerSelection = Sequencer->GetSelection();
3006 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
3007 Объявляет — const bool bToggleSelection = ModifierKeys.AreModifersDown(EModifierKey::Control) || ModifierKeys.AreModifersDown(EModifierKey::Shift);
3010 Если (!bToggleSelection)
3012   Если (!SequencerSelection.MarkedFrames.IsSelected(InMarkIndex))
3014     Вызывает SequencerSelection.Empty()
3015     Вызывает SequencerSelection.MarkedFrames.Select(InMarkIndex)
3018 Иначе
3018   Если (!SequencerSelection.MarkedFrames.IsSelected(InMarkIndex))
3020     Вызывает SequencerSelection.MarkedFrames.Select(InMarkIndex)
3022   Иначе
3024     Вызывает SequencerSelection.MarkedFrames.Deselect(InMarkIndex)
```

<a id="sym-1093779"></a>

## FSequencerTimeSliderController::HandleDragMark

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 3028 · function

```
void FSequencerTimeSliderController::HandleDragMark(const FFrameNumber & InLastDiffFrame)
```

AST · строки 3028–3060

```
3030 Объявляет — using namespace UE::Sequencer;
3032 Если (InLastDiffFrame == 0)
3034   Завершает вызов без значения
3037 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
3038 Если (!Sequencer.IsValid())
3040   Завершает вызов без значения
3043 Объявляет — FSequencerSelection& SequencerSelection = Sequencer->GetSelection();
3044 Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = TimeSliderArgs.MarkedFrames.Get();
3046 Цикл — for (int32 MarkIndex = 0; MarkIndex < MarkedFrames.Num(); ++MarkIndex)
3048   Если (SequencerSelection.MarkedFrames.IsSelected(MarkIndex))
3050     Вызывает SetMarkAtFrame(MarkIndex, MarkedFrames[MarkIndex].FrameNumber + InLastDiffFrame)
3054 Объявляет — TSet<FSequencerSelectedKey> SelectedKeys;
3055 Вызывает FSequencerSelectedKey::AppendKeySelection(SelectedKeys, SequencerSelection.KeySelection)
3056 Если (!SelectedKeys.IsEmpty())
3058   Вызывает KeyHelperUtils::TransformKeySelection(*Sequencer, SelectedKeys, InLastDiffFrame, 1.f, false)
```

<a id="sym-1093780"></a>

## FSequencerTimeSliderController::ClearMarkSelection

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 3062 · function

```
void FSequencerTimeSliderController::ClearMarkSelection()
```

AST · строки 3062–3068

```
3064 Если (const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin())
3066   Вызывает Sequencer->GetSelection().MarkedFrames.Empty()
```

<a id="sym-1093781"></a>

## FSequencerTimeSliderController::GetMarkFrameNumber

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 3070 · function

```
TOptional<FFrameNumber> FSequencerTimeSliderController::GetMarkFrameNumber(const int32 InMarkIndex) const
```

AST · строки 3070–3076

```
3072 Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = TimeSliderArgs.MarkedFrames.Get();
3073 Возвращает MarkedFrames.IsValidIndex(InMarkIndex) ? TOptional<FFrameNumber>(MarkedFrames[InMarkIndex].FrameNumber) : TOptional<FFrameNumber>()
```

<a id="sym-1093782"></a>

## FSequencerTimeSliderController::AddMarkAtFrame

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 3078 · function

```
void FSequencerTimeSliderController::AddMarkAtFrame(const FFrameNumber InFrameNumber)
```

Передаёт управление TimeSliderArgs.OnAddMarkedFrame.ExecuteIfBound с аргументами InFrameNumber. Сам вызов записан как отдельная инструкция.

AST · строки 3078–3081

```
3080 Вызывает TimeSliderArgs.OnAddMarkedFrame.ExecuteIfBound(InFrameNumber)
```

<a id="sym-1093783"></a>

## FSequencerTimeSliderController::SetMarkAtFrame

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 3083 · function

```
void FSequencerTimeSliderController::SetMarkAtFrame(const int32 InMarkIndex,const FFrameNumber InFrameNumber)
```

Передаёт управление TimeSliderArgs.OnSetMarkedFrame.ExecuteIfBound с аргументами InMarkIndex, InFrameNumber. Сам вызов записан как отдельная инструкция.

AST · строки 3083–3086

```
3085 Вызывает TimeSliderArgs.OnSetMarkedFrame.ExecuteIfBound(InMarkIndex, InFrameNumber)
```

<a id="sym-1093784"></a>

## FSequencerTimeSliderController::DeleteSelectedMarks

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 3088 · function

```
void FSequencerTimeSliderController::DeleteSelectedMarks()
```

AST · строки 3088–3137

```
3090 Объявляет — using namespace UE::Sequencer;
3092 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
3093 Если (!Sequencer.IsValid())
3095   Завершает вызов без значения
3098 Объявляет — UMovieSceneSequence* FocusedMovieSequence = Sequencer->GetFocusedMovieSceneSequence();
3099 Если (!FocusedMovieSequence)
3101   Завершает вызов без значения
3104 Объявляет — UMovieScene* FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
3105 Если (!FocusedMovieScene)
3107   Завершает вызов без значения
3110 Если (FocusedMovieScene->IsReadOnly())
3112   Вызывает FSequencerUtilities::ShowReadOnlyError()
3113   Завершает вызов без значения
3116 Объявляет — FMarkedFrameSelection& MarkedFrameSelection = Sequencer->GetSelection().MarkedFrames;
3117 Если (MarkedFrameSelection.Num() == 0)
3119   Завершает вызов без значения
3123 Объявляет — TArray<int32> SortedIndices = MarkedFrameSelection.GetSelected().Array();
3124 Вызывает SortedIndices.Sort([](int32 A, int32 B) { return A > B; })
3126 Объявляет — FScopedTransaction DeleteSelectedMarkedFramesTransaction(NSLOCTEXT("FSequencerTimeSliderController", "DeleteSelectedMarkedFrames_Transaction", "Delete Selected Marked Frames"));
3128 Вызывает FocusedMovieScene->Modify()
3129 Перебор — for (int32 Index : SortedIndices)
3131   Вызывает FocusedMovieScene->DeleteMarkedFrame(Index)
3134 Вызывает MarkedFrameSelection.Empty()
3136 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1093785"></a>

## FSequencerTimeSliderController::DeleteSelectedMarks::__anon1c5e4cf11e02

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 3124 · function

```
FSequencerTimeSliderController::DeleteSelectedMarks::__anon1c5e4cf11e02(int32 A, int32 B)
```

Лямбда AST · строки 3124–3124

```
3124 Захват лямбды — []
3124 Возвращает A > B
```

<a id="sym-1093786"></a>

## FSequencerTimeSliderController::DeleteAllMarks

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 3139 · function

```
void FSequencerTimeSliderController::DeleteAllMarks()
```

Передаёт управление TimeSliderArgs.OnDeleteAllMarkedFrames.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3139–3142

```
3141 Вызывает TimeSliderArgs.OnDeleteAllMarkedFrames.ExecuteIfBound()
```

<a id="sym-1093787"></a>

## FSequencerTimeSliderController::GetSequencer

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 3144 · function

```
TSharedPtr<ISequencer> FSequencerTimeSliderController::GetSequencer() const
```

Возвращает результат WeakSequencer.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3144–3147

```
3146 Возвращает WeakSequencer.Pin()
```

<a id="sym-1093788"></a>

## FSequencerTimeSliderController::ResetMouseInput

Source/Editor/Sequencer/Private/SequencerTimeSliderController.cpp, строка 3149 · function

```
void FSequencerTimeSliderController::ResetMouseInput()
```

AST · строки 3149–3155

```
3151 Записывает в bPanning значение false
3152 Записывает в bMouseDownInRegion значение false
3153 Вызывает MouseDownPosition.Reset()
3154 Вызывает LastMousePosition.Reset()
```

<a id="sym-1093789"></a>

## FMovieScenePasteSectionsParams::AddTarget

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 106 · function

```
void FMovieScenePasteSectionsParams::AddTarget(UMovieSceneTrack * Track,int32 RowIndex,UMovieSceneDecorationContainerObject * DecorationContainer,UObject * PreferredDecoration)
```

AST · строки 106–119

```
112 Вызывает Tracks.Add(Track)
113 Вызывает TrackRowIndices.Add(RowIndex)
115 Если (DecorationContainer || PreferredDecoration)
117   Вызывает DecorationTargets.Add({DecorationContainer, PreferredDecoration})
```

<a id="sym-1093790"></a>

## ConformPastedTimeWarpGetterOuter

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 132 · function

```
void ConformPastedTimeWarpGetterOuter(UMovieSceneSection * Section)
```

AST · строки 132–151

```
134 Объявляет — FMovieSceneTimeWarpVariant* Variant = Section ? Section->GetTimeWarp() : nullptr;
135 Если (!Variant || Variant->GetType() != EMovieSceneTimeWarpType::Custom)
137   Завершает вызов без значения
140 Объявляет — UMovieSceneTimeWarpGetter* Getter = Variant->AsCustom();
141 Объявляет — UObject* GetterOuter = Getter ? Getter->GetOuter() : nullptr;
142 Если (!GetterOuter || GetterOuter->HasAnyFlags(RF_Public))
144   Завершает вызов без значения
147 Если (UMovieSceneSequence* Sequence = Section->GetTypedOuter<UMovieSceneSequence>())
149   Вызывает Getter->Rename(nullptr, Sequence, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
```

<a id="sym-1093791"></a>

## ResetCopiedTracksFlags

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 153 · function

```
void ResetCopiedTracksFlags(UMovieSceneTrack * Track)
```

AST · строки 153–169

```
155 Вызывает Track->ClearFlags(RF_Transient)
157 Вызывает ForEachObjectWithOuter(Track, [](UObject* InObject) { if (!InObject->GetClass() || !InObject->GetClass()->HasAnyClassFlags(CLASS_Transient)) { InObject->ClearFlags(RF_Transient); } })
165 Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
167   Вызывает Section->PostPaste()
```

<a id="sym-1093792"></a>

## ResetCopiedTracksFlags::__anon28fb10f70102

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 157 · function

```
ResetCopiedTracksFlags::__anon28fb10f70102(UObject* InObject)
```

Лямбда AST · строки 157–163

```
157 Захват лямбды — []
159 Если (!InObject->GetClass() || !InObject->GetClass()->HasAnyClassFlags(CLASS_Transient))
161   Вызывает InObject->ClearFlags(RF_Transient)
```

<a id="sym-1093793"></a>

## UE::Sequencer::Private::FCreateBindingParentOverrideKey::FCreateBindingParentOverrideKey

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 180 · function

```
UE::Sequencer::Private::FCreateBindingParentOverrideKey::FCreateBindingParentOverrideKey(const ISequencer & InSequencer,const UObject & InObject)
```

AST · строки 180–183

```
181 Инициализирует — : Sequencer(&InSequencer) , Object(&InObject)
183 Пустое тело функции.
```

<a id="sym-1093794"></a>

## UE::Sequencer::Private::operator ==

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 185 · function

```
bool UE::Sequencer::Private::operator ==(const FCreateBindingParentOverrideKey & InA,const FCreateBindingParentOverrideKey & InB)
```

AST · строки 185–188

```
187 Возвращает InA.Sequencer == InB.Sequencer && InA.Object == InB.Object
```

<a id="sym-1093795"></a>

## UE::Sequencer::Private::GetTypeHash

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 190 · function

```
uint32 UE::Sequencer::Private::GetTypeHash(const FCreateBindingParentOverrideKey & InKey)
```

AST · строки 190–193

```
192 Возвращает HashCombine(GetTypeHash(InKey.Sequencer), GetTypeHash(InKey.Object))
```

<a id="sym-1093796"></a>

## UE::Sequencer::Private::GetCreateBindingParentOverrides

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 196 · function

```
TMap<FCreateBindingParentOverrideKey,FGuid> & UE::Sequencer::Private::GetCreateBindingParentOverrides()
```

Границы Ctags · строки 196–200

```
198 Объявляет — static TMap<FCreateBindingParentOverrideKey, FGuid> ParentOverrides;
199 Возвращает ParentOverrides
```

<a id="sym-1093797"></a>

## UE::Sequencer::Private::SetCreateBindingParentOverride

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 202 · function

```
void UE::Sequencer::Private::SetCreateBindingParentOverride(const ISequencer & InSequencer,const UObject & InObject,const FGuid & InParentBinding)
```

AST · строки 202–208

```
204 Если (InParentBinding.IsValid())
206   Вызывает GetCreateBindingParentOverrides().Add(FCreateBindingParentOverrideKey(InSequencer, InObject), InParentBinding)
```

<a id="sym-1093798"></a>

## UE::Sequencer::Private::TakeCreateBindingParentOverride

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 210 · function

```
FGuid UE::Sequencer::Private::TakeCreateBindingParentOverride(const ISequencer & InSequencer,const UObject & InObject)
```

AST · строки 210–220

```
212 Объявляет — const FCreateBindingParentOverrideKey Key(InSequencer, InObject);
213 Объявляет — FGuid OutParentBinding;
214 Если (FGuid* ParentBinding = GetCreateBindingParentOverrides().Find(Key))
216   Записывает в OutParentBinding значение *ParentBinding
217   Вызывает GetCreateBindingParentOverrides().Remove(Key)
219 Возвращает OutParentBinding
```

<a id="sym-1093799"></a>

## UE::Sequencer::IteratePathToObject

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 223 · function

```
bool UE::Sequencer::IteratePathToObject(UObject * CurrentObject,TFunctionRef<void (UObject *,const IObjectSchema &)> InCallback)
```

AST · строки 223–247

```
225 Объявляет — static ISequencerModule& Module = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
226 Если (!CurrentObject)
228   Возвращает false
231 Объявляет — TSharedPtr<IObjectSchema> Schema = Module.FindObjectSchema(CurrentObject);
232 Если (Schema)
234   Записывает в CurrentObject значение Schema->GetRedirectedBoundObject(CurrentObject)
237   Объявляет — UObject* ParentObject = Schema->GetParentObject(CurrentObject);
238   Если (ParentObject && !IteratePathToObject(ParentObject, InCallback))
240     Возвращает false
243   Вызывает InCallback(CurrentObject, *Schema)
244   Возвращает true
246 Возвращает false
```

<a id="sym-1093800"></a>

## UE::Sequencer::GetPathToObject

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 250 · function

```
bool UE::Sequencer::GetPathToObject(UObject * InObject,TArray<UObject * > & OutObjectPath)
```

AST · строки 250–256

```
252 Возвращает IteratePathToObject(InObject, [&](UObject* CurrentObject, const IObjectSchema& Schema) { OutObjectPath.Add(CurrentObject); })
```

<a id="sym-1093801"></a>

## UE::Sequencer::GetPathToObject::__anon28fb10f70202

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 253 · function

```
UE::Sequencer::GetPathToObject::__anon28fb10f70202(UObject* CurrentObject, const IObjectSchema& Schema)
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [&]
254 Вызывает OutObjectPath.Add(CurrentObject)
```

<a id="sym-1093802"></a>

## FSequencerUtilities::MakeAddButton

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 260 · function

```
TSharedRef<SWidget> FSequencerUtilities::MakeAddButton(FText HoverText,FOnGetContent MenuContent,const TAttribute<bool> & HoverState,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 260–264

```
262 Объявляет — TAttribute<bool> IsEnabled = MakeAttributeLambda([InSequencer]() -> bool { return InSequencer.IsValid() ? !InSequencer.Pin()->IsReadOnly() : false; });
263 Возвращает UE::Sequencer::MakeAddButton(HoverText, MenuContent, HoverState, IsEnabled)
```

<a id="sym-1093803"></a>

## FSequencerUtilities::MakeAddButton::__anon28fb10f70302

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 262 · function

```
bool FSequencerUtilities::MakeAddButton::__anon28fb10f70302()
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [InSequencer]
262 Возвращает InSequencer.IsValid() ? !InSequencer.Pin()->IsReadOnly() : false
```

<a id="sym-1093804"></a>

## FSequencerUtilities::MakeAddButton

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 266 · function

```
TSharedRef<SWidget> FSequencerUtilities::MakeAddButton(FText HoverText,FOnClicked OnClicked,const TAttribute<bool> & HoverState,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 266–270

```
268 Объявляет — TAttribute<bool> IsEnabled = MakeAttributeLambda([InSequencer]() -> bool { return InSequencer.IsValid() ? !InSequencer.Pin()->IsReadOnly() : false; });
269 Возвращает UE::Sequencer::MakeAddButton(HoverText, OnClicked, HoverState, IsEnabled)
```

<a id="sym-1093805"></a>

## FSequencerUtilities::MakeAddButton::__anon28fb10f70402

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 268 · function

```
bool FSequencerUtilities::MakeAddButton::__anon28fb10f70402()
```

Лямбда AST · строки 268–268

```
268 Захват лямбды — [InSequencer]
268 Возвращает InSequencer.IsValid() ? !InSequencer.Pin()->IsReadOnly() : false
```

<a id="sym-1093806"></a>

## FSequencerUtilities::MakeTimeWarpMenuEntry

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 272 · function

```
void FSequencerUtilities::MakeTimeWarpMenuEntry(FMenuBuilder & MenuBuilder,UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::FViewModel> WeakViewModel)
```

AST · строки 272–321

```
274 Объявляет — using namespace UE::Sequencer;
276 Объявляет — TViewModelPtr<ISectionOwnerExtension> SectionOwner = WeakViewModel.ImplicitPin();
277 Если (!SectionOwner)
279   Завершает вызов без значения
282 Объявляет — TOptional<UClass*> CommonClass;
283 Перебор — for (const TViewModelPtr<FSectionModel>& SectionModel : SectionOwner->GetSectionModels().IterateSubList<FSectionModel>())
285   Объявляет — UMovieSceneSection* Section = SectionModel->GetSection();
286   Если (!Section)
288     Переходит к следующей итерации — continue;
291   Объявляет — FMovieSceneTimeWarpVariant* Variant = Section->GetTimeWarp();
292   Объявляет — UMovieSceneTimeWarpGetter* Getter = Variant && Variant->GetType() == EMovieSceneTimeWarpType::Custom ? Variant->AsCustom() : nullptr;
296   Если (Getter)
298     Если (!CommonClass)
300       Записывает в CommonClass значение Getter->GetClass()
302     Иначе
302       Если (CommonClass.GetValue() != Getter->GetClass())
304         Записывает в CommonClass значение nullptr
309 Объявляет — FText TimeWarpLabel = CommonClass.IsSet() ? LOCTEXT("ReplaceTimeWarp_Label", "Replace Time Warp") : LOCTEXT("AddTimeWarp_Label", "Add Time Warp");
312 Объявляет — FText TimeWarpToolTip = CommonClass.IsSet() ? LOCTEXT("ReplaceTimeWarp_ToolTip", "Replaces the Time Warp implementation with a different kind") : LOCTEXT("AddTimeWarp_ToolTip", "Add Time Warp");
316 Вызывает MenuBuilder.AddSubMenu( TimeWarpLabel, TimeWarpToolTip, FNewMenuDelegate::CreateStatic(PopulateTimeWarpChannelSubMenu, SectionOwner.AsWeak()) )
```

<a id="sym-1093807"></a>

## FSequencerUtilities::PopulateTimeWarpSubMenu

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 323 · function

```
void FSequencerUtilities::PopulateTimeWarpSubMenu(FMenuBuilder & MenuBuilder,TFunction<void (TSubclassOf<UMovieSceneTimeWarpGetter>)> OnTimeWarpPicked)
```

AST · строки 323–372

```
325 Объявляет — using namespace UE::Sequencer;
327 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
329 Объявляет — TSet<FTopLevelAssetPath> AllTimeWarpClasses;
331 Объявляет — FTopLevelAssetPath TargetClassPath(UMovieSceneTimeWarpGetter::StaticClass());
332 Вызывает AssetRegistryModule.Get().GetDerivedClassNames({ TargetClassPath }, TSet<FTopLevelAssetPath>(), AllTimeWarpClasses)
333 Вызывает AllTimeWarpClasses.Remove(TargetClassPath)
336 Если (AllTimeWarpClasses.Num() == 0)
338   Вызывает MenuBuilder.AddWidget(SNew(STextBlock).Text(LOCTEXT("NoTimeWarpTypesError", "No Time Warp implementations found")), FText(), true)
339   Завершает вызов без значения
342 Объявляет — auto HandleTimeWarpSelection = [OnTimeWarpPicked](FTopLevelAssetPath ClassPath) { UClass* Class = FSoftClassPath(ClassPath.ToString()).TryLoadClass<UMovieSceneTimeWarpGetter>(); if (Class) { OnTimeWarpPicked(Class); } };
351 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("TimeWarpCategoryLabel", "Time Warp Types:"))
353 Перебор — for (const FTopLevelAssetPath& ClassPath : AllTimeWarpClasses)
355   Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(ClassPath.ToString()));
357   Объявляет — const UClass* IconClass = FClassIconFinder::GetIconClassForAssetData(AssetData);
358   Объявляет — const UClass* Class = Cast<const UClass>(AssetData.FastGetAsset());
360   Если (!Class->HasMetaData("Hidden"))
362     Вызывает MenuBuilder.AddMenuEntry( Class ? Class->GetDisplayNameText() : FText::FromName(ClassPath.GetAssetName()), Class ? Class->GetToolTipText() : FText(), FSlateIconFinder::FindIconForClass(IconClass), FUIAction(FExecuteAction::CreateLambda(HandleTimeWarpSelection, ClassPath)) )
371 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1093808"></a>

## FSequencerUtilities::PopulateTimeWarpSubMenu::__anon28fb10f70502

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 343 · function

```
FSequencerUtilities::PopulateTimeWarpSubMenu::__anon28fb10f70502(FTopLevelAssetPath ClassPath)
```

Лямбда AST · строки 343–349

```
342 Захват лямбды — [OnTimeWarpPicked]
344 Объявляет — UClass* Class = FSoftClassPath(ClassPath.ToString()).TryLoadClass<UMovieSceneTimeWarpGetter>();
345 Если (Class)
347   Вызывает OnTimeWarpPicked(Class)
```

<a id="sym-1093809"></a>

## FSequencerUtilities::PopulateTimeWarpChannelSubMenu

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 374 · function

```
void FSequencerUtilities::PopulateTimeWarpChannelSubMenu(FMenuBuilder & MenuBuilder,UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::ITrackExtension> WeakTrackModel)
```

AST · строки 374–379

```
376 Объявляет — using namespace UE::Sequencer;
377 Объявляет — TViewModelPtr<ISectionOwnerExtension> SectionOwner = WeakTrackModel.ImplicitPin();
378 Возвращает PopulateTimeWarpChannelSubMenu(MenuBuilder, SectionOwner.AsWeak())
```

<a id="sym-1093810"></a>

## FSequencerUtilities::PopulateTimeWarpChannelSubMenu

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 381 · function

```
void FSequencerUtilities::PopulateTimeWarpChannelSubMenu(FMenuBuilder & MenuBuilder,UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::ISectionOwnerExtension> WeakSectionOwner)
```

AST · строки 381–430

```
383 Объявляет — using namespace UE::Sequencer;
385 Объявляет — auto HandleTimeWarpSelection = [WeakSectionOwner](TSubclassOf<UMovieSceneTimeWarpGetter> Class) { TViewModelPtr<ISectionOwnerExtension> SectionOwner = WeakSectionOwner.Pin(); if (!SectionOwner) { return; } // Snapshot the section list: the mutation loop below may re-enter the section owner's // layout and re-parent these models, which must not happen while iterating them. TArray<TSharedPtr<FSectionModel>> SectionsToModify; for (const TViewModelPtr<FSectionModel>& SectionModel : SectionOwner->GetSectionModels().IterateSubList<FSectionModel>()) { SectionsToModify.Add(SectionModel); } FScopedTransaction Transaction(LOCTEXT("ChangeTimeWarpType", "Changed Time Warp type")); for (const TSharedPtr<FSectionModel>& SectionModel : SectionsToModify) { UMovieSceneSection* Section = SectionModel ? SectionModel->GetSection() : nullptr; FMovieSceneTimeWarpVariant* Variant = Section ? Section->GetTimeWarp() : nullptr; if (Variant) { Section->Modify(); UObject* GetterOuter = Section->GetTypedOuter<UMovieSceneSequence>(); UMovieSceneTimeWarpGetter* Getter = NewObject<UMovieSceneTimeWarpGetter>(GetterOuter ? GetterOuter : Section, Class.Get(), NAME_None, RF_Transactional); Getter->InitializeDefaults(Section); Variant->Set(Getter); Section->InvalidateChannelProxy(); TViewModelPtr<IOutlinerExtension> Outliner = SectionOwner.ImplicitCast(); if (Outliner && !Outliner->IsExpanded()) { Outliner->SetExpansion(true); } } } };
429 Вызывает PopulateTimeWarpSubMenu(MenuBuilder, HandleTimeWarpSelection)
```

<a id="sym-1093811"></a>

## FSequencerUtilities::PopulateTimeWarpChannelSubMenu::__anon28fb10f70602

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 386 · function

```
FSequencerUtilities::PopulateTimeWarpChannelSubMenu::__anon28fb10f70602(TSubclassOf<UMovieSceneTimeWarpGetter> Class)
```

Лямбда AST · строки 386–427

```
385 Захват лямбды — [WeakSectionOwner]
387 Объявляет — TViewModelPtr<ISectionOwnerExtension> SectionOwner = WeakSectionOwner.Pin();
388 Если (!SectionOwner)
390   Завершает вызов без значения
395 Объявляет — TArray<TSharedPtr<FSectionModel>> SectionsToModify;
396 Перебор — for (const TViewModelPtr<FSectionModel>& SectionModel : SectionOwner->GetSectionModels().IterateSubList<FSectionModel>())
398   Вызывает SectionsToModify.Add(SectionModel)
401 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeTimeWarpType", "Changed Time Warp type"));
403 Перебор — for (const TSharedPtr<FSectionModel>& SectionModel : SectionsToModify)
405   Объявляет — UMovieSceneSection* Section = SectionModel ? SectionModel->GetSection() : nullptr;
406   Объявляет — FMovieSceneTimeWarpVariant* Variant = Section ? Section->GetTimeWarp() : nullptr;
408   Если (Variant)
410     Вызывает Section->Modify()
412     Объявляет — UObject* GetterOuter = Section->GetTypedOuter<UMovieSceneSequence>();
413     Объявляет — UMovieSceneTimeWarpGetter* Getter = NewObject<UMovieSceneTimeWarpGetter>(GetterOuter ? GetterOuter : Section, Class.Get(), NAME_None, RF_Transactional);
414     Вызывает Getter->InitializeDefaults(Section)
416     Вызывает Variant->Set(Getter)
418     Вызывает Section->InvalidateChannelProxy()
420     Объявляет — TViewModelPtr<IOutlinerExtension> Outliner = SectionOwner.ImplicitCast();
421     Если (Outliner && !Outliner->IsExpanded())
423       Вызывает Outliner->SetExpansion(true)
```

<a id="sym-1093812"></a>

## FSequencerUtilities::CreateNewSection

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 432 · function

```
void FSequencerUtilities::CreateNewSection(UMovieSceneTrack * InTrack,TWeakPtr<ISequencer> InSequencer,int32 InRowIndex,EMovieSceneBlendType InBlendType)
```

AST · строки 432–478

```
434 Объявляет — TSharedPtr<ISequencer> Sequencer = InSequencer.Pin();
435 Если (!Sequencer.IsValid())
437   Завершает вызов без значения
440 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddSectionTransactionText", "Add Section"));
441 Если (UMovieSceneSection* NewSection = InTrack->CreateNewSection())
443   Объявляет — int32 OverlapPriority = 0;
444   Перебор — for (UMovieSceneSection* Section : InTrack->GetAllSections())
446     Записывает в OverlapPriority значение FMath::Max(Section->GetOverlapPriority() + 1, OverlapPriority)
449     Если (Section != NewSection && Section->GetRowIndex() >= InRowIndex)
451       Вызывает Section->SetRowIndex(Section->GetRowIndex() + 1)
455   Вызывает InTrack->Modify()
457   Если (Sequencer->GetInfiniteKeyAreas())
459     Вызывает NewSection->SetRange(TRange<FFrameNumber>::All())
462   Вызывает NewSection->SetOverlapPriority(OverlapPriority)
463   Вызывает NewSection->SetRowIndex(InRowIndex)
464   Вызывает NewSection->SetBlendType(InBlendType)
466   Вызывает InTrack->AddSection(*NewSection)
467   Вызывает InTrack->UpdateEasing()
469   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
470   Вызывает Sequencer->EmptySelection()
471   Вызывает Sequencer->SelectSection(NewSection)
472   Вызывает Sequencer->ThrobSectionSelection()
474 Иначе
476   Вызывает Transaction.Cancel()
```

<a id="sym-1093813"></a>

## FSequencerUtilities::PopulateMenu_CreateNewSection

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 480 · function

```
void FSequencerUtilities::PopulateMenu_CreateNewSection(FMenuBuilder & MenuBuilder,int32 RowIndex,UMovieSceneTrack * Track,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 480–584

```
482 Если (!Track)
484   Завершает вызов без значения
487 Объявляет — auto CreateNewSection = [Track, InSequencer, RowIndex](EMovieSceneBlendType BlendType) { TSharedPtr<ISequencer> Sequencer = InSequencer.IsValid() ? InSequencer.Pin() : nullptr; if (!Sequencer) { return; } FQualifiedFrameTime CurrentTime = Sequencer->GetLocalTime(); FFrameNumber PlaybackEnd = UE::MovieScene::DiscreteExclusiveUpper(Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange()); int32 SpecifiedRowIndex = RowIndex; FScopedTransaction Transaction(LOCTEXT("AddSectionTransactionText", "Add Section")); if (UMovieSceneSection* NewSection = Track->CreateNewSection()) { int32 OverlapPriority = 0; TMap<int32, int32> NewToOldRowIndices; //if creating with an override force the row index to be last if (Track->GetSupportedBlendTypes().Contains(EMovieSceneBlendType::Override)) { SpecifiedRowIndex = Track->GetMaxRowIndex() + 1; } for (UMovieSceneSection* Section : Track->GetAllSections()) { OverlapPriority = FMath::Max(Section->GetOverlapPriority() + 1, OverlapPriority); // Move existing sections on the same row or beyond so that they don't overlap with the new section if (Section != NewSection && Section->GetRowIndex() >= SpecifiedRowIndex) { int32 OldRowIndex = Section->GetRowIndex(); int32 NewRowIndex = Section->GetRowIndex() + 1; NewToOldRowIndices.FindOrAdd(NewRowIndex, OldRowIndex); Section->Modify(); Section->SetRowIndex(NewRowIndex); } } Track->Modify(); Track->OnRowIndicesChanged(NewToOldRowIndices); if (Sequencer->GetInfiniteKeyAreas() && NewSection->GetSupportsInfiniteRange()) { NewSection->SetRange(TRange<FFrameNumber>::All()); } else { FFrameNumber NewSectionRangeEnd = PlaybackEnd; if (PlaybackEnd <= CurrentTime.Time.FrameNumber) { const FAnimatedRange ViewRange = Sequencer->GetViewRange(); const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution(); NewSectionRangeEnd = (ViewRange.GetUpperBoundValue() * TickResolution).FloorToFrame(); } NewSection->SetRange(TRange<FFrameNumber>(CurrentTime.Time.FrameNumber, NewSectionRangeEnd)); } NewSection->SetOverlapPriority(OverlapPriority); NewSection->SetRowIndex(SpecifiedRowIndex); NewSection->SetBlendType(BlendType); Track->AddSection(*NewSection); Track->UpdateEasing(); if (UMovieSceneNameableTrack* NameableTrack = Cast<UMovieSceneNameableTrack>(Track)) { NameableTrack->SetTrackRowDisplayName(FText::GetEmpty(), SpecifiedRowIndex); } Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded); } else { Transaction.Cancel(); } };
566 Объявляет — FText NameOverride = Track->GetSupportedBlendTypes().Num() == 1 ? LOCTEXT("AddSectionText", "Add New Section") : FText();
567 Объявляет — FText TooltipOverride = Track->GetSupportedBlendTypes().Num() == 1 ? LOCTEXT("AddSectionToolTip", "Adds a new section") : FText();
569 Объявляет — const UEnum* MovieSceneBlendType = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/MovieScene.EMovieSceneBlendType"));
570 Перебор — for (EMovieSceneBlendType BlendType : Track->GetSupportedBlendTypes())
572   Объявляет — FText DisplayName = MovieSceneBlendType->GetDisplayNameTextByValue((int64)BlendType);
573   Объявляет — FName EnumValueName = MovieSceneBlendType->GetNameByValue((int64)BlendType);
574   Вызывает MenuBuilder.AddMenuEntry( NameOverride.IsEmpty() ? DisplayName : NameOverride, TooltipOverride.IsEmpty() ? FText::Format(LOCTEXT("AddSectionFormatToolTip", "Adds a new {0} section"), DisplayName) : TooltipOverride, FSlateIcon(FAppStyle::GetAppStyleSetName(), EnumValueName), FUIAction( FExecuteAction::CreateLambda(CreateNewSection, BlendType), FCanExecuteAction::CreateLambda([InSequencer] { return InSequencer.IsValid() && !InSequencer.Pin()->IsReadOnly(); }) ) )
```

<a id="sym-1093814"></a>

## FSequencerUtilities::PopulateMenu_CreateNewSection::__anon28fb10f70702

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 488 · function

```
FSequencerUtilities::PopulateMenu_CreateNewSection::__anon28fb10f70702(EMovieSceneBlendType BlendType)
```

Лямбда AST · строки 488–564

```
487 Захват лямбды — [Track, InSequencer, RowIndex]
489 Объявляет — TSharedPtr<ISequencer> Sequencer = InSequencer.IsValid() ? InSequencer.Pin() : nullptr;
490 Если (!Sequencer)
492   Завершает вызов без значения
495 Объявляет — FQualifiedFrameTime CurrentTime = Sequencer->GetLocalTime();
496 Объявляет — FFrameNumber PlaybackEnd = UE::MovieScene::DiscreteExclusiveUpper(Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange());
498 Объявляет — int32 SpecifiedRowIndex = RowIndex;
500 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddSectionTransactionText", "Add Section"));
501 Если (UMovieSceneSection* NewSection = Track->CreateNewSection())
503   Объявляет — int32 OverlapPriority = 0;
504   Объявляет — TMap<int32, int32> NewToOldRowIndices;
506   Если (Track->GetSupportedBlendTypes().Contains(EMovieSceneBlendType::Override))
508     Записывает в SpecifiedRowIndex значение Track->GetMaxRowIndex() + 1
510   Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
512     Записывает в OverlapPriority значение FMath::Max(Section->GetOverlapPriority() + 1, OverlapPriority)
515     Если (Section != NewSection && Section->GetRowIndex() >= SpecifiedRowIndex)
517       Объявляет — int32 OldRowIndex = Section->GetRowIndex();
518       Объявляет — int32 NewRowIndex = Section->GetRowIndex() + 1;
519       Вызывает NewToOldRowIndices.FindOrAdd(NewRowIndex, OldRowIndex)
520       Вызывает Section->Modify()
521       Вызывает Section->SetRowIndex(NewRowIndex)
525   Вызывает Track->Modify()
527   Вызывает Track->OnRowIndicesChanged(NewToOldRowIndices)
529   Если (Sequencer->GetInfiniteKeyAreas() && NewSection->GetSupportsInfiniteRange())
531     Вызывает NewSection->SetRange(TRange<FFrameNumber>::All())
533   Иначе
535     Объявляет — FFrameNumber NewSectionRangeEnd = PlaybackEnd;
536     Если (PlaybackEnd <= CurrentTime.Time.FrameNumber)
538       Объявляет — const FAnimatedRange ViewRange = Sequencer->GetViewRange();
539       Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
540       Записывает в NewSectionRangeEnd значение (ViewRange.GetUpperBoundValue() * TickResolution).FloorToFrame()
543     Вызывает NewSection->SetRange(TRange<FFrameNumber>(CurrentTime.Time.FrameNumber, NewSectionRangeEnd))
546   Вызывает NewSection->SetOverlapPriority(OverlapPriority)
547   Вызывает NewSection->SetRowIndex(SpecifiedRowIndex)
548   Вызывает NewSection->SetBlendType(BlendType)
550   Вызывает Track->AddSection(*NewSection)
551   Вызывает Track->UpdateEasing()
553   Если (UMovieSceneNameableTrack* NameableTrack = Cast<UMovieSceneNameableTrack>(Track))
555     Вызывает NameableTrack->SetTrackRowDisplayName(FText::GetEmpty(), SpecifiedRowIndex)
558   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
560 Иначе
562   Вызывает Transaction.Cancel()
```

<a id="sym-1093815"></a>

## FSequencerUtilities::PopulateMenu_CreateNewSection::__anon28fb10f70802

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 580 · function

```
FSequencerUtilities::PopulateMenu_CreateNewSection::__anon28fb10f70802
```

Лямбда AST · строки 580–580

```
580 Захват лямбды — [InSequencer]
580 Возвращает InSequencer.IsValid() && !InSequencer.Pin()->IsReadOnly()
```

<a id="sym-1093816"></a>

## FSequencerUtilities::PopulateMenu_BlenderSubMenu

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 586 · function

```
void FSequencerUtilities::PopulateMenu_BlenderSubMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 586–632

```
588 Объявляет — IMovieSceneBlenderSystemSupport* BlenderSystemSupport = Cast<IMovieSceneBlenderSystemSupport>(Track);
590 Вызывает check(BlenderSystemSupport)
592 Объявляет — TArray<TSubclassOf<UMovieSceneBlenderSystem>> BlenderTypes;
593 Вызывает BlenderSystemSupport->GetSupportedBlenderSystems(BlenderTypes)
596 Вызывает BlenderTypes.Remove(TSubclassOf<UMovieSceneBlenderSystem>())
599 Вызывает Algo::Sort(BlenderTypes, [](TSubclassOf<UMovieSceneBlenderSystem> A, TSubclassOf<UMovieSceneBlenderSystem> B) { return A->GetDisplayNameText().CompareTo(B->GetDisplayNameText()) < 0; } )
606 Вызывает MenuBuilder.BeginSection(TEXT("Blending"), LOCTEXT("BlendingMenuSection", "Blending"))
608 Перебор — for (TSubclassOf<UMovieSceneBlenderSystem> SystemClass : BlenderTypes)
610   Вызывает MenuBuilder.AddMenuEntry( SystemClass->GetDisplayNameText(), SystemClass->GetToolTipText(), FSlateIconFinder::FindIconForClass(SystemClass.Get()), FUIAction( FExecuteAction::CreateLambda([Track, BlenderSystemSupport, SystemClass]{ FScopedTransaction Transaction(FText::Format(LOCTEXT("ChangeBlenderType", "Change blender to '{0}'"), SystemClass.Get()->GetDisplayNameText())); Track->Modify(); BlenderSystemSupport->SetBlenderSystem(SystemClass); }), FCanExecuteAction::CreateLambda([InSequencer] { return InSequencer.IsValid() && !InSequencer.Pin()->IsReadOnly(); }), FIsActionChecked::CreateLambda([BlenderSystemSupport, SystemClass] { return BlenderSystemSupport->GetBlenderSystem() == SystemClass; })), NAME_None, EUserInterfaceActionType::RadioButton )
631 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1093817"></a>

## FSequencerUtilities::PopulateMenu_BlenderSubMenu::__anon28fb10f70902

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 601 · function

```
FSequencerUtilities::PopulateMenu_BlenderSubMenu::__anon28fb10f70902(TSubclassOf<UMovieSceneBlenderSystem> A, TSubclassOf<UMovieSceneBlenderSystem> B)
```

Лямбда AST · строки 601–603

```
600 Захват лямбды — []
602 Возвращает A->GetDisplayNameText().CompareTo(B->GetDisplayNameText()) < 0
```

<a id="sym-1093818"></a>

## FSequencerUtilities::PopulateMenu_BlenderSubMenu::__anon28fb10f70a02

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 615 · function

```
FSequencerUtilities::PopulateMenu_BlenderSubMenu::__anon28fb10f70a02
```

Лямбда AST · строки 615–620

```
615 Захват лямбды — [Track, BlenderSystemSupport, SystemClass]
616 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ChangeBlenderType", "Change blender to '{0}'"), SystemClass.Get()->GetDisplayNameText()));
618 Вызывает Track->Modify()
619 Вызывает BlenderSystemSupport->SetBlenderSystem(SystemClass)
```

<a id="sym-1093819"></a>

## FSequencerUtilities::PopulateMenu_BlenderSubMenu::__anon28fb10f70b02

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 621 · function

```
FSequencerUtilities::PopulateMenu_BlenderSubMenu::__anon28fb10f70b02
```

Лямбда AST · строки 621–621

```
621 Захват лямбды — [InSequencer]
621 Возвращает InSequencer.IsValid() && !InSequencer.Pin()->IsReadOnly()
```

<a id="sym-1093820"></a>

## FSequencerUtilities::PopulateMenu_BlenderSubMenu::__anon28fb10f70c02

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 623 · function

```
FSequencerUtilities::PopulateMenu_BlenderSubMenu::__anon28fb10f70c02
```

Лямбда AST · строки 623–625

```
622 Захват лямбды — [BlenderSystemSupport, SystemClass]
624 Возвращает BlenderSystemSupport->GetBlenderSystem() == SystemClass
```

<a id="sym-1093821"></a>

## FSequencerUtilities::PopulateMenu_SetBlendType

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 634 · function

```
void FSequencerUtilities::PopulateMenu_SetBlendType(FMenuBuilder & MenuBuilder,UMovieSceneSection * Section,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 634–637

```
636 Вызывает PopulateMenu_SetBlendType(MenuBuilder, TArray<TWeakObjectPtr<UMovieSceneSection>>({ Section }), InSequencer)
```

<a id="sym-1093822"></a>

## FSequencerUtilities::PopulateMenu_SetBlendType

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 639 · function

```
void FSequencerUtilities::PopulateMenu_SetBlendType(FMenuBuilder & MenuBuilder,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InSections,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 639–756

```
641 Объявляет — using namespace UE::MovieScene;
642 Объявляет — using namespace UE::Sequencer;
644 Объявляет — auto Execute = [InSections, InSequencer](EMovieSceneBlendType BlendType) { FScopedTransaction Transaction(LOCTEXT("SetBlendType", "Set Blend Type")); for (TWeakObjectPtr<UMovieSceneSection> WeakSection : InSections) { if (UMovieSceneSection* Section = WeakSection.Get()) { Section->Modify(); Section->SetBlendType(BlendType); } } TSharedPtr<FSequencer> Sequencer = StaticCastSharedPtr<FSequencer>(InSequencer.Pin()); if (Sequencer.IsValid()) { // If the blend type is changed to additive or relative, restore the state of the objects boud to this section before evaluating again. // This allows the additive or relative to evaluate based on the initial values of the object, rather than the current animated values. if (BlendType == EMovieSceneBlendType::Additive || BlendType == EMovieSceneBlendType::Relative) { TSet<UObject*> ObjectsToRestore; TSharedRef<FSequencerNodeTree> SequencerNodeTree = Sequencer->GetNodeTree(); for (TWeakObjectPtr<UMovieSceneSection> WeakSection : InSections) { if (UMovieSceneSection* Section = WeakSection.Get()) { TSharedPtr<FSectionModel> SectionHandle = SequencerNodeTree->GetSectionModel(Section); if (!SectionHandle) { continue; } TSharedPtr<IObjectBindingExtension> ParentObjectBindingNode = SectionHandle->FindAncestorOfType<IObjectBindingExtension>(); if (!ParentObjectBindingNode.IsValid()) { continue; } for (TWeakObjectPtr<> BoundObject : Sequencer->FindObjectsInCurrentSequence(ParentObjectBindingNode->GetObjectGuid())) { if (AActor* BoundActor = Cast<AActor>(BoundObject)) { for (UActorComponent* Component : TInlineComponentArray<UActorComponent*>(BoundActor)) { if (Component) { ObjectsToRestore.Add(Component); } } } ObjectsToRestore.Add(BoundObject.Get()); } } } for (UObject* ObjectToRestore : ObjectsToRestore) { Sequencer->PreAnimatedState.RestorePreAnimatedState(*ObjectToRestore); } } Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged); } };
709 Объявляет — const UEnum* MovieSceneBlendType = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/MovieScene.EMovieSceneBlendType"));
710 Цикл — for (int32 NameIndex = 0; NameIndex < MovieSceneBlendType->NumEnums() - 1; ++NameIndex)
712   Объявляет — EMovieSceneBlendType BlendType = (EMovieSceneBlendType)MovieSceneBlendType->GetValueByIndex(NameIndex);
715   Объявляет — bool bAnySupported = false;
716   Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : InSections)
718     Объявляет — UMovieSceneSection* Section = WeakSection.Get();
719     Если (Section && Section->GetSupportedBlendTypes().Contains(BlendType))
721       Записывает в bAnySupported значение true
722       Выходит из ближайшего цикла или switch — break;
726   Если (!bAnySupported)
728     Переходит к следующей итерации — continue;
731   Объявляет — FName EnumValueName = MovieSceneBlendType->GetNameByIndex(NameIndex);
732   Вызывает MenuBuilder.AddMenuEntry( MovieSceneBlendType->GetDisplayNameTextByIndex(NameIndex), MovieSceneBlendType->GetToolTipTextByIndex(NameIndex), FSlateIcon(FAppStyle::GetAppStyleSetName(), EnumValueName), FUIAction( FExecuteAction::CreateLambda(Execute, BlendType), FCanExecuteAction::CreateLambda([InSequencer] { return InSequencer.IsValid() && !InSequencer.Pin()->IsReadOnly(); }), FIsActionChecked::CreateLambda([InSections, BlendType] { int32 NumActiveBlendTypes = 0; for (TWeakObjectPtr<UMovieSceneSection> WeakSection : InSections) { UMovieSceneSection* Section = WeakSection.Get(); if (Section && Section->GetBlendType() == BlendType) { ++NumActiveBlendTypes; } } return NumActiveBlendTypes == InSections.Num(); })), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-1093823"></a>

## FSequencerUtilities::PopulateMenu_SetBlendType::__anon28fb10f70d02

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 645 · function

```
FSequencerUtilities::PopulateMenu_SetBlendType::__anon28fb10f70d02(EMovieSceneBlendType BlendType)
```

Лямбда AST · строки 645–707

```
644 Захват лямбды — [InSections, InSequencer]
646 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBlendType", "Set Blend Type"));
647 Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : InSections)
649   Если (UMovieSceneSection* Section = WeakSection.Get())
651     Вызывает Section->Modify()
652     Вызывает Section->SetBlendType(BlendType)
656 Объявляет — TSharedPtr<FSequencer> Sequencer = StaticCastSharedPtr<FSequencer>(InSequencer.Pin());
657 Если (Sequencer.IsValid())
661   Если (BlendType == EMovieSceneBlendType::Additive || BlendType == EMovieSceneBlendType::Relative)
663     Объявляет — TSet<UObject*> ObjectsToRestore;
664     Объявляет — TSharedRef<FSequencerNodeTree> SequencerNodeTree = Sequencer->GetNodeTree();
665     Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : InSections)
667       Если (UMovieSceneSection* Section = WeakSection.Get())
669         Объявляет — TSharedPtr<FSectionModel> SectionHandle = SequencerNodeTree->GetSectionModel(Section);
670         Если (!SectionHandle)
672           Переходит к следующей итерации — continue;
675         Объявляет — TSharedPtr<IObjectBindingExtension> ParentObjectBindingNode = SectionHandle->FindAncestorOfType<IObjectBindingExtension>();
676         Если (!ParentObjectBindingNode.IsValid())
678           Переходит к следующей итерации — continue;
681         Перебор — for (TWeakObjectPtr<> BoundObject : Sequencer->FindObjectsInCurrentSequence(ParentObjectBindingNode->GetObjectGuid()))
683           Если (AActor* BoundActor = Cast<AActor>(BoundObject))
685             Перебор — for (UActorComponent* Component : TInlineComponentArray<UActorComponent*>(BoundActor))
687               Если (Component)
689                 Вызывает ObjectsToRestore.Add(Component)
694           Вызывает ObjectsToRestore.Add(BoundObject.Get())
699     Перебор — for (UObject* ObjectToRestore : ObjectsToRestore)
701       Вызывает Sequencer->PreAnimatedState.RestorePreAnimatedState(*ObjectToRestore)
705   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1093824"></a>

## FSequencerUtilities::PopulateMenu_SetBlendType::__anon28fb10f70e02

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 738 · function

```
FSequencerUtilities::PopulateMenu_SetBlendType::__anon28fb10f70e02
```

Лямбда AST · строки 738–738

```
738 Захват лямбды — [InSequencer]
738 Возвращает InSequencer.IsValid() && !InSequencer.Pin()->IsReadOnly()
```

<a id="sym-1093825"></a>

## FSequencerUtilities::PopulateMenu_SetBlendType::__anon28fb10f70f02

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 740 · function

```
FSequencerUtilities::PopulateMenu_SetBlendType::__anon28fb10f70f02
```

Лямбда AST · строки 740–751

```
739 Захват лямбды — [InSections, BlendType]
741 Объявляет — int32 NumActiveBlendTypes = 0;
742 Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : InSections)
744   Объявляет — UMovieSceneSection* Section = WeakSection.Get();
745   Если (Section && Section->GetBlendType() == BlendType)
747     Операция — ++NumActiveBlendTypes
750 Возвращает NumActiveBlendTypes == InSections.Num()
```

<a id="sym-1093826"></a>

## FSequencerUtilities::GetUniqueName

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 758 · function

```
FName FSequencerUtilities::GetUniqueName(FName CandidateName,const TArray<FName> & ExistingNames)
```

AST · строки 758–781

```
760 Если (!ExistingNames.Contains(CandidateName))
762   Возвращает CandidateName
765 Объявляет — FString CandidateNameString = CandidateName.ToString();
766 Объявляет — FString BaseNameString = CandidateNameString;
767 Если ( CandidateNameString.Len() >= 3 && CandidateNameString.Right(3).IsNumeric() )
769   Записывает в BaseNameString значение CandidateNameString.Left( CandidateNameString.Len() - 3 )
772 Объявляет — FName UniqueName = FName(*BaseNameString);
773 Объявляет — int32 NameIndex = 1;
774 Цикл с условием — while ( ExistingNames.Contains( UniqueName ) )
776   Записывает в UniqueName значение FName( *FString::Printf(TEXT("%s%i"), *BaseNameString, NameIndex ) )
777   Операция — NameIndex++
780 Возвращает UniqueName
```

<a id="sym-1093827"></a>

## FSequencerUtilities::GetAssociatedLevelSequenceMapPackages

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 783 · function

```
TArray<FString> FSequencerUtilities::GetAssociatedLevelSequenceMapPackages(const ULevelSequence * InSequence)
```

AST · строки 783–792

```
785 Если (!InSequence)
787   Возвращает TArray<FString>()
790 Объявляет — const FName LSMapPathName = *InSequence->GetOutermost()->GetPathName();
791 Возвращает GetAssociatedLevelSequenceMapPackages(LSMapPathName)
```

<a id="sym-1093828"></a>

## FSequencerUtilities::GetAssociatedLevelSequenceMapPackages

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 794 · function

```
TArray<FString> FSequencerUtilities::GetAssociatedLevelSequenceMapPackages(FName LevelSequencePackageName)
```

AST · строки 794–817

```
796 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
798 Объявляет — TArray<FString> AssociatedMaps;
799 Объявляет — TArray<FAssetIdentifier> AssociatedAssets;
802 Вызывает AssetRegistryModule.Get().GetReferencers(LevelSequencePackageName, AssociatedAssets)
803 Вызывает AssetRegistryModule.Get().GetDependencies(LevelSequencePackageName, AssociatedAssets)
805 Перебор — for (FAssetIdentifier& AssociatedMap : AssociatedAssets)
807   Объявляет — FString MapFilePath;
808   Объявляет — FString LevelPath = AssociatedMap.PackageName.ToString();
809   Если (FEditorFileUtils::IsMapPackageAsset(LevelPath, MapFilePath))
811     Вызывает AssociatedMaps.AddUnique(LevelPath)
815 Вызывает AssociatedMaps.Sort([](const FString& One, const FString& Two) { return FPaths::GetBaseFilename(One) < FPaths::GetBaseFilename(Two); })
816 Возвращает AssociatedMaps
```

<a id="sym-1093829"></a>

## FSequencerUtilities::GetAssociatedLevelSequenceMapPackages::__anon28fb10f71002

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 815 · function

```
FSequencerUtilities::GetAssociatedLevelSequenceMapPackages::__anon28fb10f71002(const FString& One, const FString& Two)
```

Лямбда AST · строки 815–815

```
815 Захват лямбды — []
815 Возвращает FPaths::GetBaseFilename(One) < FPaths::GetBaseFilename(Two)
```

<a id="sym-1093830"></a>

## UpdateFolderBindingID

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 820 · function

```
bool UpdateFolderBindingID(UMovieSceneFolder * Folder,FGuid OldGuid,FGuid NewGuid)
```

AST · строки 820–841

```
822 Перебор — for (FGuid ChildGuid : Folder->GetChildObjectBindings())
824   Если (ChildGuid == OldGuid)
826     Вызывает Folder->AddChildObjectBinding(NewGuid)
827     Вызывает Folder->RemoveChildObjectBinding(OldGuid)
828     Возвращает true
832 Перебор — for (UMovieSceneFolder* ChildFolder : Folder->GetChildFolders())
834   Если (UpdateFolderBindingID(ChildFolder, OldGuid, NewGuid))
836     Возвращает true
840 Возвращает false
```

<a id="sym-1093831"></a>

## ExpandMultiplePossessableBindings

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 844 · function

```
TArray<FGuid> ExpandMultiplePossessableBindings(TSharedRef<ISequencer> Sequencer,FGuid PossessableGuid)
```

AST · строки 844–957

```
846 Объявляет — TArray<FGuid> NewPossessableGuids;
848 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
849 Если (!Sequence)
851   Возвращает NewPossessableGuids
854 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
855 Если (!MovieScene)
857   Возвращает NewPossessableGuids
861 Объявляет — TArray<TWeakObjectPtr<>> FoundObjects;
862 Перебор — for (TWeakObjectPtr<> BoundObject : Sequencer->FindBoundObjects(PossessableGuid, Sequencer->GetFocusedTemplateID()))
864   Вызывает FoundObjects.Insert(BoundObject, 0)
867 Если (FoundObjects.Num() < 2)
870   Вызывает NewPossessableGuids.Add(PossessableGuid)
871   Возвращает NewPossessableGuids
874 Вызывает Sequence->Modify()
875 Вызывает MovieScene->Modify()
877 Объявляет — FMovieSceneBinding* PossessableBinding = MovieScene->FindBinding(PossessableGuid);
880 Объявляет — TArray<FGuid> ChildPossessableGuids;
881 Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
883   Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
884   Если (Possessable.GetParent() == PossessableGuid)
886     Вызывает ChildPossessableGuids.Add(Possessable.GetGuid())
890 Объявляет — TArray<UMovieSceneTrack* > Tracks = PossessableBinding->StealTracks(MovieScene);
893 Если (MovieScene->RemovePossessable(PossessableGuid))
895   Вызывает Sequence->UnbindPossessableObjects(PossessableGuid)
898 Перебор — for (TWeakObjectPtr<> FoundObjectPtr : FoundObjects)
900   Объявляет — UObject* FoundObject = FoundObjectPtr.Get();
901   Если (!FoundObject)
903     Переходит к следующей итерации — continue;
906   Вызывает FoundObject->Modify()
908   Объявляет — UObject* BindingContext = Sequencer->GetPlaybackContext();
911   Объявляет — UObject* ParentObject = Sequence->GetParentObject(FoundObject);
912   Если (ParentObject)
914     Записывает в BindingContext значение ParentObject
918   Объявляет — AActor* PossessedActor = Cast<AActor>(FoundObject);
919   Объявляет — const FGuid NewPossessableGuid = MovieScene->AddPossessable(PossessedActor != nullptr ? PossessedActor->GetActorLabel() : FoundObject->GetName(), FoundObject->GetClass());
920   Объявляет — FMovieScenePossessable* NewPossessable = MovieScene->FindPossessable(NewPossessableGuid);
921   Если (NewPossessable)
923     Объявляет — FMovieSceneBinding* NewPossessableBinding = MovieScene->FindBinding(NewPossessableGuid);
925     Если (ParentObject)
927       Объявляет — FGuid ParentGuid = Sequencer->FindObjectId(*ParentObject, Sequencer->GetFocusedTemplateID());
928       Вызывает NewPossessable->SetParent(ParentGuid, MovieScene)
931     Если (!NewPossessable->BindSpawnableObject(Sequencer->GetFocusedTemplateID(), FoundObject, Sequencer->GetSharedPlaybackState()))
933       Вызывает Sequence->BindPossessableObject(NewPossessableGuid, *FoundObject, BindingContext)
934       Вызывает NewPossessable->FixupPossessedObjectClass(Sequence, BindingContext)
937     Вызывает NewPossessableGuids.Add(NewPossessableGuid)
940     Перебор — for (UMovieSceneTrack* Track : Tracks)
942       Объявляет — UMovieSceneTrack* DuplicatedTrack = Cast<UMovieSceneTrack>(StaticDuplicateObject(Track, MovieScene));
943       Вызывает NewPossessableBinding->AddTrack(*DuplicatedTrack, MovieScene)
949 Перебор — for (FGuid ChildPossessableGuid : ChildPossessableGuids)
951   Вызывает ExpandMultiplePossessableBindings(Sequencer, ChildPossessableGuid)
954 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
956 Возвращает NewPossessableGuids
```

<a id="sym-1093832"></a>

## NewCameraAdded

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 959 · function

```
void NewCameraAdded(TSharedRef<ISequencer> Sequencer,ACameraActor * NewCamera,FGuid CameraGuid)
```

AST · строки 959–973

```
961 Если (Sequencer->OnCameraAddedToSequencer().IsBound() && !Sequencer->OnCameraAddedToSequencer().Execute(NewCamera, CameraGuid))
963   Завершает вызов без значения
966 Вызывает MovieSceneToolHelpers::LockCameraActorToViewport(Sequencer, NewCamera)
968 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
969 Если (Sequence && Sequence->IsTrackSupported(UMovieSceneCameraCutTrack::StaticClass()) == ETrackSupport::Supported)
971   Вызывает MovieSceneToolHelpers::CreateCameraCutSectionForCamera(Sequence->GetMovieScene(), CameraGuid, Sequencer->GetLocalTime().Time.FloorToFrame())
```

<a id="sym-1093833"></a>

## AddSpawnable

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 975 · function

```
FGuid AddSpawnable(TSharedRef<ISequencer> Sequencer,UObject & Object,UActorFactory * ActorFactory=nullptr,FName SpawnableName=NAME_None)
```

AST · строки 975–1012

```
977 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
978 Если (!Sequence->AllowsSpawnableObjects())
980   Возвращает FGuid()
985 Объявляет — UMovieScene* OwnerMovieScene = Sequence->GetMovieScene();
987 Объявляет — TValueOrError<FNewSpawnable, FText> Result = Sequencer->GetSpawnRegister().CreateNewSpawnableType(Object, *OwnerMovieScene, ActorFactory);
988 Если (!Result.IsValid())
990   Объявляет — FNotificationInfo Info(Result.GetError());
991   Записывает в Info.ExpireDuration значение 3.0f
992   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
993   Возвращает FGuid()
996 Объявляет — FNewSpawnable& NewSpawnable = Result.GetValue();
998 Если (SpawnableName == NAME_None)
1000   Записывает в NewSpawnable.Name значение MovieSceneHelpers::MakeUniqueSpawnableName(OwnerMovieScene, NewSpawnable.Name)
1002 Иначе
1004   Записывает в NewSpawnable.Name значение SpawnableName.ToString()
1007 Объявляет — FGuid NewGuid = OwnerMovieScene->AddSpawnable(NewSpawnable.Name, *NewSpawnable.ObjectTemplate);
1009 Вызывает Sequencer->ForceEvaluate()
1011 Возвращает NewGuid
```

<a id="sym-1093834"></a>

## FSequencerUtilities::MakeNewSpawnable

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1014 · function

```
FGuid FSequencerUtilities::MakeNewSpawnable(TSharedRef<ISequencer> Sequencer,UObject & Object,UActorFactory * ActorFactory,bool bSetupDefaults,FName SpawnableName)
```

AST · строки 1014–1061

```
1016 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1017 Если (!Sequence)
1019   Возвращает FGuid()
1022 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1023 Если (!MovieScene)
1025   Возвращает FGuid()
1028 Если (MovieScene->IsReadOnly())
1030   Вызывает ShowReadOnlyError()
1031   Возвращает FGuid()
1034 Если (!Sequence->AllowsSpawnableObjects())
1036   Вызывает ShowSpawnableNotAllowedError()
1037   Возвращает FGuid()
1040 Объявляет — FGuid NewGuid = AddSpawnable(Sequencer, Object, ActorFactory, SpawnableName);
1041 Если (!NewGuid.IsValid())
1043   Возвращает FGuid()
1047 Объявляет — UObject* SpawnedObject = Sequencer->GetSpawnRegister().SpawnObject(NewGuid, *MovieScene, Sequencer->GetFocusedTemplateID(), Sequencer.Get());
1049 Если (bSetupDefaults)
1051   Объявляет — FTransformData TransformData;
1052   Вызывает Sequencer->GetSpawnRegister().SetupDefaultsForSpawnable(SpawnedObject, NewGuid, TransformData, Sequencer, Sequencer->GetSequencerSettings())
1055 Если (ACameraActor* NewCamera = Cast<ACameraActor>(SpawnedObject))
1057   Вызывает NewCameraAdded(Sequencer, NewCamera, NewGuid)
1060 Возвращает NewGuid
```

<a id="sym-1093835"></a>

## FSequencerUtilities::CreateCamera

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1063 · function

```
FGuid FSequencerUtilities::CreateCamera(TSharedRef<ISequencer> Sequencer,const bool bSpawnable,ACineCameraActor * & OutActor)
```

AST · строки 1063–1161

```
1065 Объявляет — FGuid CameraGuid;
1067 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1068 Если (!Sequence)
1070   Возвращает CameraGuid
1073 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1074 Если (!MovieScene)
1076   Возвращает CameraGuid
1079 Если (MovieScene->IsReadOnly())
1081   Вызывает ShowReadOnlyError()
1082   Возвращает CameraGuid
1085 Объявляет — UObject* PlaybackContext = Sequencer->GetPlaybackContext();
1086 Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
1087 Если (!World)
1089   Возвращает CameraGuid
1092 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateCamera", "Create Camera"));
1094 Объявляет — FActorSpawnParameters SpawnParams;
1095 Если (bSpawnable)
1098   Обновляет SpawnParams.ObjectFlags операцией &= с ~RF_Transactional
1102 Записывает в OutActor значение World->SpawnActor<ACineCameraActor>(SpawnParams)
1103 Если (!OutActor)
1105   Возвращает CameraGuid
1108 Если (GCurrentLevelEditingViewportClient)
1110   Вызывает OutActor->SetActorLocation(GCurrentLevelEditingViewportClient->GetViewLocation(), false)
1111   Вызывает OutActor->SetActorRotation(GCurrentLevelEditingViewportClient->GetViewRotation())
1115 Вызывает FActorLabelUtilities::SetActorLabelUnique(OutActor, ACineCameraActor::StaticClass()->GetName())
1117 Записывает в CameraGuid значение CreateBinding(Sequencer, *OutActor)
1119 Объявляет — TSubclassOf<UMovieSceneCustomBinding> CustomBindingClass = bSpawnable ? UMovieSceneSpawnableActorBinding::StaticClass() : UMovieSceneReplaceableActorBinding::StaticClass();
1121 Объявляет — const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences();
1123 Если (BindingReferences)
1125   Перебор — for (const FMovieSceneBindingReference& Reference : BindingReferences->GetReferences(CameraGuid))
1127     Перебор — for (const TSubclassOf<UMovieSceneCustomBinding>& SupportedCustomBindingType : Sequencer->GetSupportedCustomBindingTypes())
1129       Если (SupportedCustomBindingType && SupportedCustomBindingType->IsChildOf(CustomBindingClass) && SupportedCustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->SupportsConversionFromBinding(Reference, OutActor))
1132         Объявляет — FMovieScenePossessable* NewPossessable = FSequencerUtilities::ConvertToCustomBinding(Sequencer->AsShared(), CameraGuid, CustomBindingClass);
1134         Если (NewPossessable)
1136           Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer->FindBoundObjects(NewPossessable->GetGuid(), Sequencer->GetFocusedTemplateID()))
1138             Объявляет — ACineCameraActor* SpawnedActor = Cast<ACineCameraActor>(WeakObject.Get());
1139             Если (SpawnedActor)
1141               Записывает в OutActor значение SpawnedActor
1145           Записывает в CameraGuid значение NewPossessable->GetGuid()
1147         Выходит из ближайшего цикла или switch — break;
1153 Если (!CameraGuid.IsValid())
1155   Возвращает CameraGuid
1158 Вызывает NewCameraAdded(Sequencer, OutActor, CameraGuid)
1160 Возвращает CameraGuid
```

<a id="sym-1093836"></a>

## FSequencerUtilities::CreateCameraWithRig

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1163 · function

```
FGuid FSequencerUtilities::CreateCameraWithRig(TSharedRef<ISequencer> Sequencer,AActor * Actor,const bool bSpawnable,ACineCameraActor * & OutActor)
```

AST · строки 1163–1286

```
1165 Объявляет — FGuid CameraGuid;
1167 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1168 Если (!Sequence)
1170   Возвращает CameraGuid
1173 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1174 Если (!MovieScene)
1176   Возвращает CameraGuid
1179 Если (MovieScene->IsReadOnly())
1181   Вызывает ShowReadOnlyError()
1182   Возвращает CameraGuid
1185 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateCameraWithRig", "Create Camera with Rig"));
1187 Объявляет — ACameraRig_Rail* RailActor = nullptr;
1188 Если (Actor->GetClass() == ACameraRig_Rail::StaticClass())
1190   Записывает в RailActor значение Cast<ACameraRig_Rail>(Actor)
1194 Объявляет — UObject* PlaybackContext = Sequencer->GetPlaybackContext();
1195 Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
1196 Если (!World)
1198   Возвращает CameraGuid
1201 Записывает в OutActor значение World->SpawnActor<ACineCameraActor>()
1203 Объявляет — FString NewCameraName = MovieSceneHelpers::MakeUniqueSpawnableName(MovieScene, FName::NameToDisplayString(ACineCameraActor::StaticClass()->GetFName().ToString(), false));
1204 Объявляет — UE::Sequencer::FCreateBindingParams CreateBindingParams;
1205 Записывает в CreateBindingParams.BindingNameOverride значение NewCameraName
1206 Записывает в CreateBindingParams.bSpawnable значение bSpawnable
1208 Записывает в CameraGuid значение CreateBinding(Sequencer, *OutActor, CreateBindingParams)
1210 Если (RailActor)
1212   Вызывает OutActor->SetActorRotation(FRotator(0.f, -90.f, 0.f))
1215 Объявляет — TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
1217 Если (bSpawnable)
1219   Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer->FindBoundObjects(CameraGuid, Sequencer->GetFocusedTemplateID()))
1221     Записывает в OutActor значение Cast<ACineCameraActor>(WeakObject.Get())
1222     Если (OutActor)
1224       Выходит из ближайшего цикла или switch — break;
1228   Вызывает OutActor->SetActorLabel(NewCameraName, false)
1231   Объявляет — UMovieScene3DAttachTrack* AttachTrack = Cast<UMovieScene3DAttachTrack>(MovieScene->AddTrack(UMovieScene3DAttachTrack::StaticClass(), CameraGuid));
1233   Объявляет — FGuid NewGuid = Sequencer->FindObjectId(*Actor, Sequencer->GetFocusedTemplateID());
1234   Объявляет — FMovieSceneObjectBindingID AttachBindingID = UE::MovieScene::FRelativeObjectBindingID(NewGuid);
1235   Объявляет — FFrameNumber StartTime = UE::MovieScene::DiscreteInclusiveLower(PlaybackRange);
1236   Объявляет — FFrameNumber Duration = UE::MovieScene::DiscreteSize(PlaybackRange);
1238   Вызывает AttachTrack->AddConstraint(StartTime, Duration.Value, NAME_None, NAME_None, AttachBindingID)
1240 Иначе
1242   Вызывает FActorLabelUtilities::SetActorLabelUnique(OutActor, ACineCameraActor::StaticClass()->GetName())
1245   Вызывает OutActor->AttachToActor(Actor, FAttachmentTransformRules::KeepRelativeTransform)
1248 Если (RailActor)
1251   Если (RailActor->GetRailSplineComponent()->GetNumberOfSplinePoints() == 2)
1253     Объявляет — FVector SplinePoint1 = RailActor->GetRailSplineComponent()->GetLocationAtSplinePoint(0, ESplineCoordinateSpace::Local);
1254     Объявляет — FVector SplinePoint2 = RailActor->GetRailSplineComponent()->GetLocationAtSplinePoint(1, ESplineCoordinateSpace::Local);
1255     Объявляет — FVector SplineDirection = SplinePoint2 - SplinePoint1;
1256     Вызывает SplineDirection.Normalize()
1258     Объявляет — float DefaultRailDistance = 650.f;
1259     Записывает в SplinePoint2 значение SplinePoint1 + SplineDirection * DefaultRailDistance
1260     Вызывает RailActor->GetRailSplineComponent()->SetLocationAtSplinePoint(1, SplinePoint2, ESplineCoordinateSpace::Local)
1261     Записывает в RailActor->GetRailSplineComponent()->bSplineHasBeenEdited значение true
1265   Объявляет — FPropertyPath PropertyPath;
1266   Вызывает PropertyPath.AddProperty(FPropertyInfo(RailActor->GetClass()->FindPropertyByName(TEXT("CurrentPositionOnRail"))))
1268   Объявляет — FKeyPropertyParams KeyPropertyParams(TArrayBuilder<UObject*>().Add(RailActor), PropertyPath, ESequencerKeyMode::ManualKeyForced);
1270   Объявляет — FFrameTime OriginalTime = Sequencer->GetLocalTime().Time;
1272   Вызывает Sequencer->SetLocalTimeDirectly(UE::MovieScene::DiscreteInclusiveLower(PlaybackRange))
1273   Записывает в RailActor->CurrentPositionOnRail значение 0.f
1274   Вызывает Sequencer->KeyProperty(KeyPropertyParams)
1276   Вызывает Sequencer->SetLocalTimeDirectly(UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange) - 1)
1277   Записывает в RailActor->CurrentPositionOnRail значение 1.f
1278   Вызывает Sequencer->KeyProperty(KeyPropertyParams)
1280   Вызывает Sequencer->SetLocalTimeDirectly(OriginalTime)
1283 Вызывает NewCameraAdded(Sequencer, OutActor, CameraGuid)
1285 Возвращает CameraGuid
```

<a id="sym-1093837"></a>

## FSequencerUtilities::AddActors

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1288 · function

```
TArray<FGuid> FSequencerUtilities::AddActors(TSharedRef<ISequencer> Sequencer,const TArray<TWeakObjectPtr<AActor>> & InActors)
```

AST · строки 1288–1332

```
1290 Объявляет — TArray<FGuid> PossessableGuids;
1292 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1293 Если (!Sequence)
1295   Возвращает PossessableGuids
1298 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1299 Если (!MovieScene)
1301   Возвращает PossessableGuids
1304 Если (MovieScene->IsReadOnly())
1306   Вызывает ShowReadOnlyError()
1307   Возвращает PossessableGuids
1310 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddActors", "Add Actors"));
1311 Вызывает Sequence->Modify()
1313 Перебор — for (TWeakObjectPtr<AActor> WeakActor : InActors)
1315   Если (AActor* Actor = WeakActor.Get())
1317     Объявляет — FGuid ExistingGuid = Sequencer->FindObjectId(*Actor, Sequencer->GetFocusedTemplateID());
1318     Если (!ExistingGuid.IsValid())
1320       Объявляет — FGuid PossessableGuid = CreateBinding(Sequencer, *Actor);
1321       Вызывает PossessableGuids.Add(PossessableGuid)
1323       Если (ACameraActor* CameraActor = Cast<ACameraActor>(Actor))
1325         Вызывает NewCameraAdded(Sequencer, CameraActor, PossessableGuid)
1331 Возвращает PossessableGuids
```

<a id="sym-1093838"></a>

## FSequencerUtilities::ConvertToSpawnable

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1334 · function

```
TArray<FMovieSceneSpawnable * > FSequencerUtilities::ConvertToSpawnable(TSharedRef<ISequencer> Sequencer,FGuid PossessableGuid)
```

AST · строки 1334–1440

```
1336 Объявляет — TArray<FMovieSceneSpawnable*> CreatedSpawnables;
1338 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1339 Если (!Sequence)
1341   Возвращает CreatedSpawnables
1344 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1345 Если (!MovieScene)
1347   Возвращает CreatedSpawnables
1350 Если (MovieScene->IsReadOnly() || !Sequence->AllowsSpawnableObjects())
1352   Вызывает ShowReadOnlyError()
1353   Возвращает CreatedSpawnables
1356 Объявляет — TArrayView<TWeakObjectPtr<>> FoundObjects = Sequencer->FindBoundObjects(PossessableGuid, Sequencer->GetFocusedTemplateID());
1358 Если (FoundObjects.Num() == 0)
1360   Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(PossessableGuid);
1362   Вызывает UE_LOGF(LogSequencer, Error, "Failed to convert %ls to spawnable because there are no objects bound to it", Possessable ? *Possessable->GetName() : TEXT(""))
1364 Иначе
1364   Если (FoundObjects.Num() > 1)
1367     Объявляет — TArray<FGuid> ExpandedPossessableGuids = ExpandMultiplePossessableBindings(Sequencer, PossessableGuid);
1368     Перебор — for (FGuid NewPossessableGuid : ExpandedPossessableGuids)
1370       Вызывает CreatedSpawnables.Append(ConvertToSpawnable(Sequencer, NewPossessableGuid))
1373     Вызывает Sequencer->ForceEvaluate()
1375   Иначе
1377     Объявляет — UObject* FoundObject = FoundObjects[0].Get();
1378     Если (!FoundObject)
1380       Возвращает CreatedSpawnables
1383     Вызывает Sequence->Modify()
1384     Вызывает MovieScene->Modify()
1387     Объявляет — UMovieSceneFolder* ParentFolder = nullptr;
1388     Перебор — for (UMovieSceneFolder* Folder : MovieScene->GetRootFolders())
1390       Записывает в ParentFolder значение Folder->FindFolderContaining(PossessableGuid)
1391       Если (ParentFolder != nullptr)
1393         Выходит из ближайшего цикла или switch — break;
1397     Объявляет — FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(AddSpawnable(Sequencer, *FoundObject));
1398     Если (Spawnable)
1400       Объявляет — FGuid SpawnableGuid = Spawnable->GetGuid();
1401       Вызывает CreatedSpawnables.Add(Spawnable)
1404       Вызывает MovieScene->MoveBindingContents(PossessableGuid, SpawnableGuid)
1406       Объявляет — FMovieSceneBinding* PossessableBinding = MovieScene->FindBinding(PossessableGuid);
1407       Вызывает check(PossessableBinding)
1409       Перебор — for (UMovieSceneFolder* Folder : MovieScene->GetRootFolders())
1411         Если (UpdateFolderBindingID(Folder, PossessableGuid, SpawnableGuid))
1413           Выходит из ближайшего цикла или switch — break;
1417       Объявляет — int32 SortingOrder = PossessableBinding->GetSortingOrder();
1419       Если (MovieScene->RemovePossessable(PossessableGuid))
1421         Вызывает Sequence->UnbindPossessableObjects(PossessableGuid)
1423         Объявляет — FMovieSceneBinding* SpawnableBinding = MovieScene->FindBinding(SpawnableGuid);
1424         Вызывает check(SpawnableBinding)
1426         Вызывает SpawnableBinding->SetSortingOrder(SortingOrder)
1429       Объявляет — TOptional<FTransformData> TransformData;
1430       Вызывает Sequencer->GetSpawnRegister().HandleConvertPossessableToSpawnable(FoundObject, *Sequencer, TransformData)
1431       Вызывает Sequencer->GetSpawnRegister().SetupDefaultsForSpawnable(nullptr, Spawnable->GetGuid(), TransformData, Sequencer, Sequencer->GetSequencerSettings())
1433       Вызывает UpdateBindingIDs(Sequencer, PossessableGuid, Spawnable->GetGuid())
1435       Вызывает Sequencer->ForceEvaluate()
1439 Возвращает CreatedSpawnables
```

<a id="sym-1093839"></a>

## FSequencerUtilities::ConvertToPossessable

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1442 · function

```
FMovieScenePossessable * FSequencerUtilities::ConvertToPossessable(TSharedRef<ISequencer> Sequencer,FGuid BindingGuid,int32 BindingIndex)
```

AST · строки 1442–1659

```
1444 Объявляет — FMovieScenePossessable* CreatedPossessable = nullptr;
1446 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1447 Если (!Sequence)
1449   Возвращает CreatedPossessable
1452 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1453 Если (!MovieScene)
1455   Возвращает CreatedPossessable
1458 Если (MovieScene->IsReadOnly())
1460   Вызывает ShowReadOnlyError()
1461   Возвращает CreatedPossessable
1464 Объявляет — const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences();
1466 Объявляет — FMovieScenePossessable* ExistingPossessable = MovieScene->FindPossessable(BindingGuid);
1467 Если (ExistingPossessable && BindingReferences)
1469   Если (const FMovieSceneBindingReference* ExistingReference = BindingReferences->GetReference(BindingGuid, BindingIndex))
1471     Если (!ExistingReference->CustomBinding)
1474       Возвращает ExistingPossessable
1480 Объявляет — TArray<UObject*> BoundObjects = MovieSceneHelpers::GetBoundObjects(Sequencer->GetFocusedTemplateID(), BindingGuid, Sequencer->GetSharedPlaybackState(), BindingIndex);
1481 Объявляет — UObject* ObjectToConvert = BoundObjects.Num() > 0 ? BoundObjects[0] : nullptr;
1484 Объявляет — bool bConvertFromSpawnable = MovieSceneHelpers::IsBoundToSpawnable(Sequence, BindingGuid, Sequencer->GetSharedPlaybackState(), BindingIndex);
1485 Если (bConvertFromSpawnable && MovieSceneHelpers::SupportsObjectTemplate(Sequence, BindingGuid, Sequencer->GetSharedPlaybackState(), BindingIndex))
1487   Записывает в ObjectToConvert значение MovieSceneHelpers::GetObjectTemplate(Sequence, BindingGuid, Sequencer->GetSharedPlaybackState(), BindingIndex)
1490 Объявляет — AActor* SpawnableActorTemplate = Cast<AActor>(ObjectToConvert);
1492 Объявляет — TMap<TWeakObjectPtr<AActor>, FTransform> AttachedChildTransforms;
1493 Объявляет — FTransform DefaultTransform = SpawnableActorTemplate ? SpawnableActorTemplate->GetActorTransform() : FTransform();
1496 Объявляет — AActor* Actor = Cast<AActor>(ObjectToConvert);
1497 Если (Actor)
1499   Если (Actor->GetRootComponent())
1501     Записывает в DefaultTransform значение Actor->GetRootComponent()->GetRelativeTransform()
1506   Объявляет — TArray<AActor*> AttachedActors;
1507   Вызывает Actor->GetAttachedActors(AttachedActors)
1508   Перебор — for (AActor* ChildActor : AttachedActors)
1510     Если (ChildActor && ChildActor->GetRootComponent())
1513       Объявляет — FGuid ExistingID = Sequencer->FindObjectId(*ChildActor, Sequencer->GetFocusedTemplateID());
1514       Если (ExistingID.IsValid())
1516         Вызывает AttachedChildTransforms.Add(ChildActor)
1517         Записывает в AttachedChildTransforms[ChildActor] значение ChildActor->GetRootComponent()->GetRelativeTransform()
1523 Объявляет — FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(BindingGuid);
1525 Объявляет — UObject* PossessedObject = nullptr;
1526 Если (Actor)
1528   Объявляет — FActorSpawnParameters SpawnInfo;
1529   Записывает в SpawnInfo.bDeferConstruction значение true
1530   Записывает в SpawnInfo.Template значение SpawnableActorTemplate
1532   Объявляет — UObject* PlaybackContext = Sequencer->GetPlaybackContext();
1533   Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
1534   Если (World)
1536     Объявляет — AActor* PossessedActor = World->SpawnActor(Actor->GetClass(), &DefaultTransform, SpawnInfo);
1538     Если (!PossessedActor)
1540       Возвращает nullptr
1543     Объявляет — FString ActorLabel = Actor->GetActorLabel();
1544     Если (Spawnable)
1546       Записывает в ActorLabel значение Spawnable->GetName()
1548     Иначе
1548       Если (ExistingPossessable)
1550         Если (BindingReferences)
1553           Если (BindingReferences->GetReferences(BindingGuid).Num() == 1)
1555             Записывает в ActorLabel значение ExistingPossessable->GetName()
1560     Вызывает PossessedActor->SetActorLabel(ActorLabel)
1562     Объявляет — const bool bIsDefaultTransform = true;
1563     Вызывает PossessedActor->FinishSpawning(DefaultTransform, bIsDefaultTransform)
1566     Вызывает PossessedActor->SetActorTransform(DefaultTransform)
1568     Записывает в PossessedObject значение PossessedActor
1572 Вызывает Sequence->Modify()
1573 Вызывает MovieScene->Modify()
1575 Объявляет — UE::Sequencer::FCreateBindingParams CreateBindingParams;
1576 Записывает в CreateBindingParams.ReplacementGuid значение BindingGuid
1577 Записывает в CreateBindingParams.BindingIndex значение BindingIndex
1578 Записывает в CreateBindingParams.bAllowCustomBinding значение false
1579 Записывает в CreateBindingParams.bAllowEmptyBinding значение PossessedObject == nullptr
1582 Объявляет — FGuid NewPossessableGuid = CreateOrReplaceBinding(Sequencer, Sequence, PossessedObject, CreateBindingParams);
1584 Объявляет — TArrayView<const FMovieSceneBindingReference> References = BindingReferences ? BindingReferences->GetReferences(BindingGuid) : TArrayView<const FMovieSceneBindingReference>();
1585 Объявляет — bool bAnySpawnablesLeft = Algo::AnyOf(References, [](const FMovieSceneBindingReference& BindingReference) { return BindingReference.CustomBinding && BindingReference.CustomBinding->IsA<UMovieSceneSpawnableBindingBase>(); });
1588 Если (bConvertFromSpawnable && !bAnySpawnablesLeft)
1591   Объявляет — UMovieSceneSpawnTrack* SpawnTrack = Cast<UMovieSceneSpawnTrack>(MovieScene->FindTrack(UMovieSceneSpawnTrack::StaticClass(), BindingGuid, NAME_None));
1592   Если (SpawnTrack)
1594     Вызывает MovieScene->RemoveTrack(*SpawnTrack)
1599 Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(NewPossessableGuid);
1600 Если (Spawnable)
1603   Вызывает MovieScene->MoveBindingContents(BindingGuid, NewPossessableGuid)
1605   Объявляет — FMovieSceneBinding* SpawnableBinding = MovieScene->FindBinding(BindingGuid);
1606   Вызывает check(SpawnableBinding)
1608   Перебор — for (UMovieSceneFolder* Folder : MovieScene->GetRootFolders())
1610     Если (UpdateFolderBindingID(Folder, Spawnable->GetGuid(), Possessable->GetGuid()))
1612       Выходит из ближайшего цикла или switch — break;
1615   Объявляет — int32 SortingOrder = SpawnableBinding->GetSortingOrder();
1618   Если (MovieScene->RemoveSpawnable(BindingGuid))
1620     Вызывает UpdateBindingIDs(Sequencer, BindingGuid, NewPossessableGuid)
1622     Объявляет — FMovieSceneBinding* PossessableBinding = MovieScene->FindBinding(NewPossessableGuid);
1623     Вызывает check(PossessableBinding)
1625     Вызывает PossessableBinding->SetSortingOrder(SortingOrder)
1630 Если (bConvertFromSpawnable)
1632   Вызывает Sequencer->GetSpawnRegister().DestroySpawnedObject(BindingGuid, Sequencer->GetFocusedTemplateID(), Sequencer->GetSharedPlaybackState(), BindingIndex)
1635 Если (AActor* PossessedActor = Cast<AActor>(PossessedObject))
1637   Объявляет — static const FName SequencerActorTag(TEXT("SequencerActor"));
1638   Объявляет — static const FName SequencerPreviewActorTag(TEXT("SequencerPreviewActor"));
1639   Вызывает PossessedActor->Tags.Remove(SequencerActorTag)
1640   Вызывает PossessedActor->Tags.Remove(SequencerPreviewActorTag)
1642   Вызывает GEditor->SelectActor(PossessedActor, false, true)
1644   Перебор — for (TPair<TWeakObjectPtr<AActor>, FTransform> AttachedChildTransform : AttachedChildTransforms)
1646     Если (AActor* AttachedChild = AttachedChildTransform.Key.Get())
1648       Если (AttachedChild->GetRootComponent())
1650         Вызывает AttachedChild->GetRootComponent()->SetRelativeTransform(AttachedChildTransform.Value)
1656 Вызывает Sequencer->ForceEvaluate()
1658 Возвращает Possessable
```

<a id="sym-1093840"></a>

## FSequencerUtilities::ConvertToPossessable::__anon28fb10f71102

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1585 · function

```
FSequencerUtilities::ConvertToPossessable::__anon28fb10f71102(const FMovieSceneBindingReference& BindingReference)
```

Лямбда AST · строки 1585–1585

```
1585 Захват лямбды — []
1585 Возвращает BindingReference.CustomBinding && BindingReference.CustomBinding->IsA<UMovieSceneSpawnableBindingBase>()
```

<a id="sym-1093841"></a>

## FSequencerUtilities::ConvertToCustomBinding

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1661 · function

```
FMovieScenePossessable * FSequencerUtilities::ConvertToCustomBinding(TSharedRef<ISequencer> Sequencer,FGuid BindingGuid,TSubclassOf<UMovieSceneCustomBinding> CustomBindingType,int32 BindingIndex)
```

AST · строки 1661–1836

```
1663 Объявляет — FMovieScenePossessable* CreatedPossessable = nullptr;
1665 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
1666 Если (!Sequence)
1668   Возвращает CreatedPossessable
1671 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1672 Если (!MovieScene)
1674   Возвращает CreatedPossessable
1677 Если (MovieScene->IsReadOnly())
1679   Вызывает ShowReadOnlyError()
1680   Возвращает CreatedPossessable
1683 Объявляет — const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences();
1684 Если (!BindingReferences)
1687   Возвращает CreatedPossessable
1690 Если (!CustomBindingType)
1692   Возвращает CreatedPossessable
1695 Объявляет — TArray<UObject*> BoundObjects = MovieSceneHelpers::GetBoundObjects(Sequencer->GetFocusedTemplateID(), BindingGuid, Sequencer->GetSharedPlaybackState(), BindingIndex);
1696 Объявляет — UObject* ObjectToConvert = BoundObjects.Num() > 0 ? BoundObjects[0] : nullptr;
1698 Объявляет — bool bConvertFromSpawnable = false;
1701 Объявляет — FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(BindingGuid);
1702 Объявляет — const FMovieSceneBindingReference* PreviousBindingReference = BindingReferences->GetReference(BindingGuid, BindingIndex);
1703 Объявляет — const UMovieSceneCustomBinding* PreviousCustomBinding = nullptr;
1704 Если (Spawnable)
1706   Записывает в ObjectToConvert значение Spawnable->GetObjectTemplate()
1707   Записывает в bConvertFromSpawnable значение true
1709 Иначе
1709   Если (PreviousBindingReference)
1711     Если (const UMovieSceneCustomBinding* CustomBinding = PreviousBindingReference->CustomBinding)
1713       Записывает в PreviousCustomBinding значение CustomBinding
1714       Записывает в bConvertFromSpawnable значение PreviousCustomBinding->WillSpawnObject(Sequencer->GetSharedPlaybackState())
1718 Объявляет — bool bConvertFromPossessable = !bConvertFromSpawnable && !BindingReferences->GetCustomBinding(BindingGuid, BindingIndex);
1720 Объявляет — UMovieSceneCustomBinding* NewCustomBinding = nullptr;
1721 Если (PreviousBindingReference)
1723   Записывает в NewCustomBinding значение CustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->CreateCustomBindingFromBinding(*PreviousBindingReference, ObjectToConvert, *MovieScene)
1725 Иначе
1727   Записывает в NewCustomBinding значение CustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->CreateNewCustomBinding(ObjectToConvert, *MovieScene)
1730 Если (!NewCustomBinding)
1732   Возвращает CreatedPossessable
1735 Вызывает Sequence->Modify()
1736 Вызывает MovieScene->Modify()
1739 Объявляет — UE::Sequencer::FCreateBindingParams CreateBindingParams;
1740 Записывает в CreateBindingParams.ReplacementGuid значение BindingGuid
1741 Записывает в CreateBindingParams.BindingIndex значение BindingIndex
1742 Записывает в CreateBindingParams.BindingNameOverride значение NewCustomBinding->GetDesiredBindingName()
1743 Записывает в CreateBindingParams.CustomBinding значение NewCustomBinding
1744 Записывает в CreateBindingParams.bSetupDefaults значение false
1745 Записывает в CreateBindingParams.bAllowEmptyBinding значение !ObjectToConvert
1748 Объявляет — FGuid NewPossessableGuid = CreateOrReplaceBinding(Sequencer, ObjectToConvert, CreateBindingParams);
1750 Объявляет — TArrayView<const FMovieSceneBindingReference> BindingReferencesForGuid = BindingReferences->GetReferences(BindingGuid);
1751 Объявляет — bool bAnySpawnablesLeft = Algo::AnyOf(BindingReferencesForGuid, [](const FMovieSceneBindingReference& BindingReference) { return BindingReference.CustomBinding && BindingReference.CustomBinding->IsA<UMovieSceneSpawnableBindingBase>(); });
1752 Объявляет — bool bAnyReplaceablesLeft = Algo::AnyOf(BindingReferencesForGuid, [](const FMovieSceneBindingReference& BindingReference) { return BindingReference.CustomBinding && BindingReference.CustomBinding->IsA<UMovieSceneReplaceableBindingBase>(); });
1755 Если (PreviousCustomBinding && PreviousCustomBinding->IsA<UMovieSceneSpawnableBindingBase>() && !bAnySpawnablesLeft)
1758   Объявляет — UMovieSceneSpawnTrack* SpawnTrack = Cast<UMovieSceneSpawnTrack>(MovieScene->FindTrack(UMovieSceneSpawnTrack::StaticClass(), BindingGuid, NAME_None));
1759   Если (SpawnTrack)
1761     Вызывает MovieScene->RemoveTrack(*SpawnTrack)
1764 Иначе
1764   Если (PreviousCustomBinding && PreviousCustomBinding->IsA<UMovieSceneReplaceableBindingBase>() && !bAnyReplaceablesLeft)
1767     Объявляет — UMovieSceneBindingLifetimeTrack* BindingLifetimeTrack = Cast<UMovieSceneBindingLifetimeTrack>(MovieScene->FindTrack(UMovieSceneBindingLifetimeTrack::StaticClass(), BindingGuid, NAME_None));
1768     Если (BindingLifetimeTrack)
1770       Вызывает MovieScene->RemoveTrack(*BindingLifetimeTrack)
1774 Записывает в CreatedPossessable значение MovieScene->FindPossessable(NewPossessableGuid)
1777 Если (Spawnable)
1780   Вызывает MovieScene->MoveBindingContents(BindingGuid, NewPossessableGuid)
1782   Объявляет — FMovieSceneBinding* SpawnableBinding = MovieScene->FindBinding(BindingGuid);
1783   Вызывает check(SpawnableBinding)
1785   Перебор — for (UMovieSceneFolder* Folder : MovieScene->GetRootFolders())
1787     Если (UpdateFolderBindingID(Folder, Spawnable->GetGuid(), NewPossessableGuid))
1789       Выходит из ближайшего цикла или switch — break;
1793   Объявляет — int32 SortingOrder = SpawnableBinding->GetSortingOrder();
1796   Если (MovieScene->RemoveSpawnable(BindingGuid))
1798     Объявляет — FMovieSceneBinding* PossessableBinding = MovieScene->FindBinding(NewPossessableGuid);
1799     Вызывает check(PossessableBinding)
1801     Вызывает PossessableBinding->SetSortingOrder(SortingOrder)
1804   Вызывает UpdateBindingIDs(Sequencer, BindingGuid, NewPossessableGuid)
1806   Вызывает Sequencer->ForceEvaluate()
1809 Объявляет — TOptional<FTransformData> TransformData;
1810 Если (bConvertFromSpawnable)
1812   Вызывает Sequencer->GetSpawnRegister().DestroySpawnedObject(BindingGuid, Sequencer->GetFocusedTemplateID(), Sequencer->GetSharedPlaybackState(), BindingIndex)
1814 Иначе
1814   Если (bConvertFromPossessable && NewCustomBinding->WillSpawnObject(Sequencer->GetSharedPlaybackState()))
1817     Вызывает Sequencer->GetSpawnRegister().HandleConvertPossessableToSpawnable(ObjectToConvert, *Sequencer, TransformData)
1821 Если (NewCustomBinding->WillSpawnObject(Sequencer->GetSharedPlaybackState()))
1828   Вызывает NewCustomBinding->SetupDefaults(nullptr, NewPossessableGuid, *MovieScene)
1830   Вызывает Sequencer->GetSpawnRegister().SetupDefaultsForSpawnable(nullptr, NewPossessableGuid, TransformData, Sequencer, Sequencer->GetSequencerSettings())
1835 Возвращает CreatedPossessable
```

<a id="sym-1093842"></a>

## FSequencerUtilities::ConvertToCustomBinding::__anon28fb10f71202

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1751 · function

```
FSequencerUtilities::ConvertToCustomBinding::__anon28fb10f71202(const FMovieSceneBindingReference& BindingReference)
```

Лямбда AST · строки 1751–1751

```
1751 Захват лямбды — []
1751 Возвращает BindingReference.CustomBinding && BindingReference.CustomBinding->IsA<UMovieSceneSpawnableBindingBase>()
```

<a id="sym-1093843"></a>

## FSequencerUtilities::ConvertToCustomBinding::__anon28fb10f71302

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1752 · function

```
FSequencerUtilities::ConvertToCustomBinding::__anon28fb10f71302(const FMovieSceneBindingReference& BindingReference)
```

Лямбда AST · строки 1752–1752

```
1752 Захват лямбды — []
1752 Возвращает BindingReference.CustomBinding && BindingReference.CustomBinding->IsA<UMovieSceneReplaceableBindingBase>()
```

<a id="sym-1093844"></a>

## ExportObjectsToText

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1838 · function

```
void ExportObjectsToText(const TArray<UObject * > & ObjectsToExport,FString & ExportedText)
```

AST · строки 1838–1872

```
1840 Если (ObjectsToExport.Num() == 0)
1842   Завершает вызов без значения
1846 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
1848 Объявляет — FStringOutputDevice Archive;
1849 Объявляет — const FExportObjectInnerContext Context;
1852 Объявляет — UObject* LastOuter = nullptr;
1854 Перебор — for (UObject* ObjectToExport : ObjectsToExport)
1856   Если (ObjectToExport)
1859     Объявляет — UObject* ThisOuter = ObjectToExport->GetOuter();
1860     Если (LastOuter != nullptr && ThisOuter != LastOuter)
1862       Вызывает UE_LOGF(LogSequencer, Error, "Cannot copy objects from different outers. Only copying from %ls", *LastOuter->GetName())
1863       Переходит к следующей итерации — continue;
1865     Записывает в LastOuter значение ThisOuter
1867     Вызывает UExporter::ExportToOutputDevice(&Context, ObjectToExport, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, ThisOuter)
1871 Записывает в ExportedText значение Archive
```

<a id="sym-1093845"></a>

## GatherChildFolders

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1880 · function

```
void GatherChildFolders(UMovieSceneFolder * ParentFolder,TArray<UObject * > & Objects)
```

AST · строки 1880–1891

```
1882 Перебор — for (UMovieSceneFolder* ChildFolder : ParentFolder->GetChildFolders())
1884   Если (ChildFolder)
1886     Вызывает Objects.AddUnique(ChildFolder)
1888     Вызывает GatherChildFolders(ChildFolder, Objects)
```

<a id="sym-1093846"></a>

## FSequencerUtilities::CopyFolders

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1893 · function

```
void FSequencerUtilities::CopyFolders(const TArray<UMovieSceneFolder * > & Folders,FString & ExportedText)
```

AST · строки 1893–1904

```
1895 Объявляет — TArray<UObject*> Objects;
1896 Перебор — for (UMovieSceneFolder* Folder : Folders)
1898   Вызывает Objects.AddUnique(Folder)
1900   Вызывает GatherChildFolders(Folder, Objects)
1903 Вызывает ExportObjectsToText(Objects, /*out*/ ExportedText)
```

<a id="sym-1093847"></a>

## GatherChildBindings

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1906 · function

```
void GatherChildBindings(UMovieSceneSequence * Sequence,const FGuid & ObjectBinding,TArray<FMovieSceneBindingProxy> & Bindings)
```

AST · строки 1906–1920

```
1908 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1910 Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
1912   Объявляет — const FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
1913   Если (Possessable.GetParent() == ObjectBinding)
1915     Вызывает Bindings.AddUnique(FMovieSceneBindingProxy(Possessable.GetGuid(), Sequence))
1917     Вызывает GatherChildBindings(Sequence, Possessable.GetGuid(), Bindings)
```

<a id="sym-1093848"></a>

## GatherFolderContents

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1922 · function

```
void GatherFolderContents(UMovieSceneFolder * Folder,TArray<UMovieSceneFolder * > & Folders,TArray<UMovieSceneTrack * > & Tracks,TArray<FMovieSceneBindingProxy> & Bindings)
```

AST · строки 1922–1954

```
1924 Если (!Folder)
1926   Завершает вызов без значения
1929 Вызывает Folders.AddUnique(Folder)
1931 Объявляет — UMovieScene* MovieScene = CastChecked<UMovieScene>(Folder->GetOuter());
1933 Объявляет — UMovieSceneSequence* Sequence = CastChecked<UMovieSceneSequence>(MovieScene->GetOuter());
1935 Перебор — for (const FGuid& ObjectBinding : Folder->GetChildObjectBindings())
1937   Вызывает Bindings.AddUnique(FMovieSceneBindingProxy(ObjectBinding, Sequence))
1939   Вызывает GatherChildBindings(Sequence, ObjectBinding, Bindings)
1942 Перебор — for (UMovieSceneTrack* ChildTrack : Folder->GetChildTracks())
1944   Вызывает Tracks.AddUnique(ChildTrack)
1947 Перебор — for (UMovieSceneFolder* ChildFolder : Folder->GetChildFolders())
1949   Если (ChildFolder)
1951     Вызывает GatherFolderContents(ChildFolder, Folders, Tracks, Bindings)
```

<a id="sym-1093849"></a>

## FSequencerUtilities::CopyFolders

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1956 · function

```
void FSequencerUtilities::CopyFolders(TSharedRef<ISequencer> Sequencer,const TArray<UMovieSceneFolder * > & InFolders,FString & FoldersExportedText,FString & TracksExportedText,FString & ObjectsExportedText)
```

AST · строки 1956–1977

```
1958 Объявляет — TArray<UMovieSceneFolder*> Folders;
1959 Объявляет — TArray<UMovieSceneTrack*> Tracks;
1960 Объявляет — TArray<FMovieSceneBindingProxy> Bindings;
1962 Перебор — for (UMovieSceneFolder* Folder : InFolders)
1964   Вызывает GatherFolderContents(Folder, Folders, Tracks, Bindings)
1967 Вызывает CopyTracks(Tracks, Folders, TracksExportedText)
1968 Вызывает CopyBindings(Sequencer, Bindings, Folders, ObjectsExportedText)
1970 Объявляет — TArray<UObject*> Objects;
1971 Перебор — for (UMovieSceneFolder* Folder : Folders)
1973   Вызывает Objects.Add(Folder)
1976 Вызывает ExportObjectsToText(Objects, /*out*/ FoldersExportedText)
```

<a id="sym-1093850"></a>

## FFolderObjectTextFactory::FFolderObjectTextFactory

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1982 · function

```
FFolderObjectTextFactory::FFolderObjectTextFactory()
```

AST · строки 1982–1985

```
1983 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
1984 Пустое тело функции.
```

<a id="sym-1093851"></a>

## FFolderObjectTextFactory::CanCreateClass

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1988 · function

```
bool FFolderObjectTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

AST · строки 1988–1995

```
1990 Если (InObjectClass->IsChildOf(UMovieSceneFolder::StaticClass()))
1992   Возвращает true
1994 Возвращает false
```

<a id="sym-1093852"></a>

## FFolderObjectTextFactory::ProcessConstructedObject

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 1998 · function

```
void FFolderObjectTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 1998–2003

```
2000 Вызывает check(NewObject)
2002 Вызывает NewFolders.Add(Cast<UMovieSceneFolder>(NewObject))
```

<a id="sym-1093853"></a>

## ImportFoldersFromText

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2009 · function

```
void ImportFoldersFromText(const FString & TextToImport,TArray<UMovieSceneFolder * > & ImportedFolders)
```

AST · строки 2009–2022

```
2011 Объявляет — UPackage* TempPackage = NewObject<UPackage>(nullptr, TEXT("/Engine/Sequencer/Editor/Transient"), RF_Transient);
2012 Вызывает TempPackage->AddToRoot()
2015 Объявляет — FFolderObjectTextFactory Factory;
2016 Вызывает Factory.ProcessBuffer(TempPackage, RF_Transactional, TextToImport)
2018 Записывает в ImportedFolders значение Factory.NewFolders
2021 Вызывает TempPackage->RemoveFromRoot()
```

<a id="sym-1093854"></a>

## FSequencerUtilities::PasteFolders

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2024 · function

```
bool FSequencerUtilities::PasteFolders(const FString & TextToImport,FMovieScenePasteFoldersParams PasteFoldersParams,TArray<UMovieSceneFolder * > & OutFolders,TArray<FNotificationInfo> & OutErrors)
```

AST · строки 2024–2086

```
2026 Если (!PasteFoldersParams.Sequence)
2028   Возвращает false
2031 Объявляет — UMovieScene* MovieScene = PasteFoldersParams.Sequence->GetMovieScene();
2032 Если (!MovieScene)
2034   Возвращает false
2037 Объявляет — TArray<UMovieSceneFolder*> ImportedFolders;
2038 Вызывает ImportFoldersFromText(TextToImport, ImportedFolders)
2040 Если (ImportedFolders.Num() == 0)
2042   Возвращает false
2045 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteFolders", "Paste Folders"));
2047 Вызывает MovieScene->Modify()
2049 Перебор — for (UMovieSceneFolder* CopiedFolder : ImportedFolders)
2051   Вызывает CopiedFolder->Rename(nullptr, MovieScene)
2053   Вызывает OutFolders.Add(CopiedFolder)
2056   Вызывает CopiedFolder->ClearChildTracks()
2057   Вызывает CopiedFolder->ClearChildObjectBindings()
2059   Объявляет — bool bHasParent = false;
2060   Перебор — for (UMovieSceneFolder* ImportedParentFolder : ImportedFolders)
2062     Если (ImportedParentFolder != CopiedFolder)
2064       Если (ImportedParentFolder->GetChildFolders().Contains(CopiedFolder))
2066         Записывает в bHasParent значение true
2067         Выходит из ближайшего цикла или switch — break;
2072   Если (!bHasParent)
2074     Если (PasteFoldersParams.ParentFolder)
2076       Вызывает PasteFoldersParams.ParentFolder->AddChildFolder(CopiedFolder)
2078     Иначе
2080       Вызывает MovieScene->AddRootFolder(CopiedFolder)
2085 Возвращает true
```

<a id="sym-1093855"></a>

## FSequencerUtilities::CanPasteFolders

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2088 · function

```
bool FSequencerUtilities::CanPasteFolders(const FString & TextToImport)
```

AST · строки 2088–2092

```
2090 Объявляет — FFolderObjectTextFactory FolderFactory;
2091 Возвращает FolderFactory.CanCreateObjectsFromText(TextToImport)
```

<a id="sym-1093856"></a>

## FSequencerUtilities::CopyTracks

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2100 · function

```
void FSequencerUtilities::CopyTracks(const TArray<UMovieSceneTrack * > & Tracks,const TArray<UMovieSceneFolder * > & Folders,FString & ExportedText)
```

AST · строки 2100–2160

```
2102 Объявляет — TArray<UObject*> Objects;
2103 Объявляет — TMap<UObject*, UObject*> SourceToDuplicate;
2104 Объявляет — TArray<UMovieSceneTrack*> DuplicatesToRemap;
2105 Перебор — for (UMovieSceneTrack* Track : Tracks)
2107   Объявляет — UMovieScene* MovieScene = Track->GetTypedOuter<UMovieScene>();
2109   Объявляет — UMovieSceneCopyableTrack* CopyableTrack = NewObject<UMovieSceneCopyableTrack>(GetTransientPackage(), UMovieSceneCopyableTrack::StaticClass(), NAME_None, RF_Transient);
2110   Вызывает Objects.Add(CopyableTrack)
2112   Объявляет — UMovieSceneTrack* DuplicatedTrack = Cast<UMovieSceneTrack>(StaticDuplicateObject(Track, CopyableTrack));
2113   Записывает в CopyableTrack->Track значение DuplicatedTrack
2114   Записывает в CopyableTrack->bIsRootTrack значение MovieScene->ContainsTrack(*Track)
2115   Записывает в CopyableTrack->bIsCameraCutTrack значение Track->IsA<UMovieSceneCameraCutTrack>()
2117   Вызывает SourceToDuplicate.Add(Track, DuplicatedTrack)
2118   Вызывает DuplicatesToRemap.Add(DuplicatedTrack)
2125   Если (UMovieSceneCommonAnimationTrack* CommonTrack = Cast<UMovieSceneCommonAnimationTrack>(Track))
2127     Объявляет — TArray<TObjectPtr<UMovieSceneTrack>> ChildTracks;
2128     Вызывает CommonTrack->GetAllChildTracks(ChildTracks)
2129     Перебор — for (UMovieSceneTrack* ChildTrack : ChildTracks)
2131       Если (ChildTrack)
2133         Объявляет — UMovieSceneTrack* DuplicatedChild = Cast<UMovieSceneTrack>(StaticDuplicateObject(ChildTrack, DuplicatedTrack));
2134         Вызывает SourceToDuplicate.Add(ChildTrack, DuplicatedChild)
2135         Вызывает DuplicatesToRemap.Add(DuplicatedChild)
2140   Объявляет — UMovieSceneFolder* Folder = nullptr;
2141   Перебор — for (UMovieSceneFolder* RootFolder : MovieScene->GetRootFolders())
2143     Записывает в Folder значение RootFolder->FindFolderContaining(Track)
2144     Если (Folder && Folders.Contains(Folder))
2146       Вызывает UMovieSceneFolder::CalculateFolderPath(Folder, Folders, CopyableTrack->FolderPath)
2147       Выходит из ближайшего цикла или switch — break;
2154 Перебор — for (UMovieSceneTrack* Duplicate : DuplicatesToRemap)
2156   Объявляет — FArchiveReplaceObjectRef<UObject> ReplaceTrackRefs(Duplicate, SourceToDuplicate);
2159 Вызывает ExportObjectsToText(Objects, /*out*/ ExportedText)
```

<a id="sym-1093857"></a>

## FTrackObjectTextFactory::FTrackObjectTextFactory

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2165 · function

```
FTrackObjectTextFactory::FTrackObjectTextFactory()
```

AST · строки 2165–2168

```
2166 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
2167 Пустое тело функции.
```

<a id="sym-1093858"></a>

## FTrackObjectTextFactory::CanCreateClass

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2171 · function

```
bool FTrackObjectTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

AST · строки 2171–2178

```
2173 Если (InObjectClass->IsChildOf(UMovieSceneCopyableTrack::StaticClass()))
2175   Возвращает true
2177 Возвращает false
```

<a id="sym-1093859"></a>

## FTrackObjectTextFactory::ProcessConstructedObject

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2181 · function

```
void FTrackObjectTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 2181–2186

```
2183 Вызывает check(NewObject)
2185 Вызывает NewTracks.Add(Cast<UMovieSceneCopyableTrack>(NewObject))
```

<a id="sym-1093860"></a>

## ImportTracksFromText

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2192 · function

```
void ImportTracksFromText(const FString & TextToImport,TArray<UMovieSceneCopyableTrack * > & ImportedTracks)
```

AST · строки 2192–2205

```
2194 Объявляет — UPackage* TempPackage = NewObject<UPackage>(nullptr, TEXT("/Engine/Sequencer/Editor/Transient"), RF_Transient);
2195 Вызывает TempPackage->AddToRoot()
2198 Объявляет — FTrackObjectTextFactory Factory;
2199 Вызывает Factory.ProcessBuffer(TempPackage, RF_Transactional, TextToImport)
2201 Записывает в ImportedTracks значение Factory.NewTracks
2204 Вызывает TempPackage->RemoveFromRoot()
```

<a id="sym-1093861"></a>

## FSequencerUtilities::PasteTracks

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2207 · function

```
bool FSequencerUtilities::PasteTracks(const FString & TextToImport,FMovieScenePasteTracksParams PasteTracksParams,TArray<UMovieSceneTrack * > & OutTracks,TArray<FNotificationInfo> & OutErrors)
```

AST · строки 2207–2367

```
2209 Объявляет — TArray<UMovieSceneCopyableTrack*> ImportedTracks;
2210 Вызывает ImportTracksFromText(TextToImport, ImportedTracks)
2212 Если (ImportedTracks.Num() == 0)
2214   Возвращает false
2217 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteTracks", "Paste Tracks"));
2219 Объявляет — int32 NumRootOrCameraCutTracks = 0;
2220 Объявляет — int32 NumTracks = 0;
2222 Перебор — for (UMovieSceneCopyableTrack* CopyableTrack : ImportedTracks)
2224   Если (CopyableTrack->bIsRootTrack || CopyableTrack->bIsCameraCutTrack)
2226     Операция — ++NumRootOrCameraCutTracks
2228   Иначе
2230     Операция — ++NumTracks
2234 Объявляет — int32 NumTracksPasted = 0;
2235 Объявляет — int32 NumRootOrCameraCutTracksPasted = 0;
2237 Перебор — for (const FMovieSceneBindingProxy& ObjectBinding : PasteTracksParams.Bindings)
2239   Объявляет — TArray<UMovieSceneCopyableTrack*> NewTracks;
2240   Вызывает ImportTracksFromText(TextToImport, NewTracks)
2242   Объявляет — UMovieScene* MovieScene = ObjectBinding.GetMovieScene();
2243   Если (!MovieScene)
2245     Переходит к следующей итерации — continue;
2248   Перебор — for (UMovieSceneCopyableTrack* CopyableTrack : NewTracks)
2250     Если (!CopyableTrack->bIsRootTrack && !CopyableTrack->bIsCameraCutTrack)
2252       Объявляет — UMovieSceneTrack* NewTrack = CopyableTrack->Track;
2253       Вызывает ResetCopiedTracksFlags(NewTrack)
2256       Если (const FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectBinding.BindingID))
2258         Перебор — for (UMovieSceneTrack* Track : Binding->GetTracks())
2260           Если (Track->GetClass() == NewTrack->GetClass() && Track->GetTrackName() == NewTrack->GetTrackName() && Track->GetDisplayName().IdenticalTo(NewTrack->GetDisplayName()))
2263             Вызывает MovieScene->RemoveTrack(*Track)
2264             Выходит из ближайшего цикла или switch — break;
2269       Если (!MovieScene->AddGivenTrack(NewTrack, ObjectBinding.BindingID))
2271         Переходит к следующей итерации — continue;
2273       Иначе
2275         Вызывает OutTracks.Add(NewTrack)
2276         Операция — ++NumTracksPasted
2282         Если (UMovieSceneCommonAnimationTrack* CommonTrack = Cast<UMovieSceneCommonAnimationTrack>(NewTrack))
2284           Объявляет — TArray<TObjectPtr<UMovieSceneTrack>> ChildTracks;
2285           Вызывает CommonTrack->GetAllChildTracks(ChildTracks)
2286           Перебор — for (UMovieSceneTrack* ChildTrack : ChildTracks)
2288             Если (ChildTrack)
2290               Вызывает ResetCopiedTracksFlags(ChildTrack)
2291               Вызывает MovieScene->AddGivenTrack(ChildTrack, ObjectBinding.BindingID)
2300 Объявляет — UMovieScene* MovieScene = PasteTracksParams.Sequence ? PasteTracksParams.Sequence->GetMovieScene() : nullptr;
2301 Если (MovieScene)
2304   Перебор — for (UMovieSceneCopyableTrack* CopyableTrack : ImportedTracks)
2306     Если (CopyableTrack->bIsRootTrack || CopyableTrack->bIsCameraCutTrack)
2308       Объявляет — UMovieSceneTrack* NewTrack = CopyableTrack->Track;
2309       Вызывает ResetCopiedTracksFlags(NewTrack)
2311       Объявляет — UMovieSceneFolder* ParentFolder = PasteTracksParams.ParentFolder;
2313       Если (CopyableTrack->FolderPath.Num() > 0)
2315         Записывает в ParentFolder значение UMovieSceneFolder::GetFolderWithPath(CopyableTrack->FolderPath, PasteTracksParams.Folders, ParentFolder ? ParentFolder->GetChildFolders() : MovieScene->GetRootFolders())
2318       Если (NewTrack->IsA(UMovieSceneCameraCutTrack::StaticClass()))
2320         Вызывает MovieScene->SetCameraCutTrack(NewTrack)
2321         Если (ParentFolder != nullptr)
2323           Вызывает ParentFolder->AddChildTrack(NewTrack)
2326         Операция — ++NumRootOrCameraCutTracksPasted
2328       Иначе
2330         Если (MovieScene->AddGivenTrack(NewTrack))
2332           Если (ParentFolder != nullptr)
2334             Вызывает ParentFolder->AddChildTrack(NewTrack)
2338         Операция — ++NumRootOrCameraCutTracksPasted
2341       Вызывает OutTracks.Add(NewTrack)
2346 Перебор — for (UMovieSceneTrack* PastedTrack : OutTracks)
2348   Перебор — for (UMovieSceneSection* Section : PastedTrack->GetAllSections())
2350     Вызывает ConformPastedTimeWarpGetterOuter(Section)
2354 Если (NumRootOrCameraCutTracksPasted < NumRootOrCameraCutTracks)
2356   Объявляет — FNotificationInfo Info(LOCTEXT("PasteTracks_NoTracks", "Can't paste track. Root track could not be pasted"));
2357   Вызывает OutErrors.Add(Info)
2360 Если (NumTracksPasted < NumTracks)
2362   Объявляет — FNotificationInfo Info(LOCTEXT("PasteTracks_NoSelectedObjects", "Can't paste track. No selected objects to paste tracks onto"));
2363   Вызывает OutErrors.Add(Info)
2366 Возвращает (NumRootOrCameraCutTracksPasted + NumTracksPasted) > 0
```

<a id="sym-1093862"></a>

## FSequencerUtilities::CanPasteTracks

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2369 · function

```
bool FSequencerUtilities::CanPasteTracks(const FString & TextToImport)
```

AST · строки 2369–2373

```
2371 Объявляет — FTrackObjectTextFactory TrackFactory;
2372 Возвращает TrackFactory.CanCreateObjectsFromText(TextToImport)
```

<a id="sym-1093863"></a>

## FSequencerUtilities::CopySections

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2381 · function

```
void FSequencerUtilities::CopySections(const TArray<UMovieSceneSection * > & Sections,FString & ExportedText)
```

AST · строки 2381–2390

```
2383 Объявляет — TArray<UObject*> Objects;
2384 Перебор — for (UMovieSceneSection* Section : Sections)
2386   Вызывает Objects.Add(Section)
2389 Вызывает ExportObjectsToText(Objects, /*out*/ ExportedText)
```

<a id="sym-1093864"></a>

## FSectionObjectTextFactory::FSectionObjectTextFactory

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2395 · function

```
FSectionObjectTextFactory::FSectionObjectTextFactory()
```

AST · строки 2395–2398

```
2396 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
2397 Пустое тело функции.
```

<a id="sym-1093865"></a>

## FSectionObjectTextFactory::CanCreateClass

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2401 · function

```
bool FSectionObjectTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

AST · строки 2401–2408

```
2403 Если (InObjectClass->IsChildOf(UMovieSceneSection::StaticClass()))
2405   Возвращает true
2407 Возвращает false
```

<a id="sym-1093866"></a>

## FSectionObjectTextFactory::ProcessConstructedObject

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2411 · function

```
void FSectionObjectTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 2411–2416

```
2413 Вызывает check(NewObject)
2415 Вызывает NewSections.Add(Cast<UMovieSceneSection>(NewObject))
```

<a id="sym-1093867"></a>

## ImportSectionsFromText

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2422 · function

```
void ImportSectionsFromText(const FString & TextToImport,TArray<UMovieSceneSection * > & ImportedSections)
```

AST · строки 2422–2435

```
2424 Объявляет — UPackage* TempPackage = NewObject<UPackage>(nullptr, TEXT("/Engine/Sequencer/Editor/Transient"), RF_Transient);
2425 Вызывает TempPackage->AddToRoot()
2428 Объявляет — FSectionObjectTextFactory Factory;
2429 Вызывает Factory.ProcessBuffer(TempPackage, RF_Transactional, TextToImport)
2431 Записывает в ImportedSections значение Factory.NewSections
2434 Вызывает TempPackage->RemoveFromRoot()
```

<a id="sym-1093868"></a>

## FSequencerUtilities::PasteSections

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2437 · function

```
bool FSequencerUtilities::PasteSections(const FString & TextToImport,FMovieScenePasteSectionsParams PasteSectionsParams,TArray<UMovieSceneSection * > & OutSections,TArray<FNotificationInfo> & OutErrors)
```

AST · строки 2437–2825

```
2440 Объявляет — TArray<UMovieSceneCopyableTrack*> ImportedTracks;
2441 Вызывает ImportTracksFromText(TextToImport, ImportedTracks)
2443 Объявляет — TArray<UMovieSceneSection*> ImportedSections;
2444 Перебор — for (UMovieSceneCopyableTrack* CopyableTrack : ImportedTracks)
2446   Перебор — for (UMovieSceneSection* CopyableSection : CopyableTrack->Track->GetAllSections())
2448     Вызывает ImportedSections.Add(CopyableSection)
2453 Если (ImportedSections.Num() == 0)
2455   Вызывает ImportSectionsFromText(TextToImport, ImportedSections)
2458 Если (ImportedSections.Num() == 0)
2460   Возвращает false
2463 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteSections", "Paste Sections"));
2465 Объявляет — TOptional<FFrameNumber> FirstFrame;
2466 Перебор — for (UMovieSceneSection* Section : ImportedSections)
2468   Если (Section->HasStartFrame())
2470     Если (FirstFrame.IsSet())
2472       Если (FirstFrame.GetValue() > Section->GetInclusiveStartFrame())
2474         Записывает в FirstFrame значение Section->GetInclusiveStartFrame()
2477     Иначе
2479       Записывает в FirstFrame значение Section->GetInclusiveStartFrame()
2484 Объявляет — TArray<int32> SectionIndicesImported;
2495 Операция — struct FDecorationHostInfo { UClass* DecorationClass = nullptr; TSubclassOf<UMovieSceneSection> HostedSectionClass; }
2500 Объявляет — TArray<FDecorationHostInfo> AllDecorationHosts;
2502 Объявляет — TSet<UClass*> RegisteredDecorationClasses;
2503 Вызывает IMovieSceneModule::Get().GetAllRegisteredDecorationClasses(RegisteredDecorationClasses)
2504 Перебор — for (UClass* TestClass : RegisteredDecorationClasses)
2506   Если (!TestClass || !TestClass->ImplementsInterface(UMovieSceneSectionProviderDecoration::StaticClass()))
2508     Переходит к следующей итерации — continue;
2510   Объявляет — IMovieSceneSectionProviderDecoration* Provider = Cast<IMovieSceneSectionProviderDecoration>(TestClass->GetDefaultObject());
2511   Если (!Provider || !Provider->SupportsMultipleSections())
2513     Переходит к следующей итерации — continue;
2515   Объявляет — TSubclassOf<UMovieSceneSection> Hosted = Provider->GetHostedSectionClass();
2516   Если (!*Hosted)
2518     Переходит к следующей итерации — continue;
2520   Вызывает AllDecorationHosts.Add({TestClass, Hosted})
2524 Объявляет — auto IsDecorationHostedSectionClass = [&](UClass* SectionClass) -> bool { for (const FDecorationHostInfo& Host : AllDecorationHosts) { if (SectionClass->IsChildOf(*Host.HostedSectionClass)) { return true; } } return false; };
2539 Объявляет — TArray<FMovieScenePasteDecorationTarget> ResolvedDecorationTargets = PasteSectionsParams.DecorationTargets;
2540 Цикл — for (int32 Index = 0; Index < PasteSectionsParams.Tracks.Num(); ++Index)
2542   Объявляет — UMovieSceneTrack* Track = PasteSectionsParams.Tracks[Index];
2543   Если (!Track)
2545     Переходит к следующей итерации — continue;
2548   Объявляет — int32 TargetRowIndex = INDEX_NONE;
2549   Если (PasteSectionsParams.TrackRowIndices.Num() == PasteSectionsParams.Tracks.Num())
2551     Записывает в TargetRowIndex значение PasteSectionsParams.TrackRowIndices[Index]
2553   Иначе
2553     Если (PasteSectionsParams.TrackRowIndices.Num() == 1)
2555       Записывает в TargetRowIndex значение PasteSectionsParams.TrackRowIndices[0]
2558   Если (UMovieSceneDecorationContainerObject* RowContainer = Track->GetDecorationContainerForRow(TargetRowIndex))
2560     Объявляет — const bool bAlreadyPresent = ResolvedDecorationTargets.ContainsByPredicate( [RowContainer](const FMovieScenePasteDecorationTarget& Target) { return Target.Container == RowContainer; });
2562     Если (!bAlreadyPresent)
2564       Вызывает ResolvedDecorationTargets.Add({RowContainer, nullptr})
2569 Объявляет — TArray<UMovieSceneSection*> RoutedToDecoration;
2570 Объявляет — TArray<UMovieSceneSection*> HostedButOrphaned;
2571 Перебор — for (UMovieSceneSection* Section : ImportedSections)
2573   Объявляет — UClass* SectionClass = Section->GetClass();
2574   Если (!IsDecorationHostedSectionClass(SectionClass))
2576     Переходит к следующей итерации — continue;
2579   Объявляет — UObject* HostDecoration = nullptr;
2580   Объявляет — UMovieSceneDecorationContainerObject* HostContainer = nullptr;
2581   Объявляет — UClass* MatchedDecorationClass = nullptr;
2584   Перебор — for (const FMovieScenePasteDecorationTarget& Target : ResolvedDecorationTargets)
2586     Если (!Target.PreferredDecoration)
2588       Переходит к следующей итерации — continue;
2590     Объявляет — IMovieSceneSectionProviderDecoration* Provider = Cast<IMovieSceneSectionProviderDecoration>(Target.PreferredDecoration.Get());
2591     Если (!Provider)
2593       Переходит к следующей итерации — continue;
2595     Объявляет — TSubclassOf<UMovieSceneSection> Hosted = Provider->GetHostedSectionClass();
2596     Если (!*Hosted)
2598       Переходит к следующей итерации — continue;
2600     Если (SectionClass->IsChildOf(*Hosted))
2602       Записывает в HostDecoration значение Target.PreferredDecoration.Get()
2603       Записывает в HostContainer значение Target.Container.Get()
2604       Записывает в MatchedDecorationClass значение Target.PreferredDecoration->GetClass()
2605       Выходит из ближайшего цикла или switch — break;
2610   Если (!HostDecoration)
2612     Перебор — for (const FMovieScenePasteDecorationTarget& Target : ResolvedDecorationTargets)
2614       Если (!Target.Container)
2616         Переходит к следующей итерации — continue;
2619       Объявляет — TSet<UClass*> CompatibleDecorations;
2620       Вызывает IMovieSceneModule::Get().GetCompatibleDecorationsForContainer(Target.Container.Get(), CompatibleDecorations)
2621       Перебор — for (UClass* DecorationClass : CompatibleDecorations)
2623         Если (!DecorationClass || !DecorationClass->ImplementsInterface(UMovieSceneSectionProviderDecoration::StaticClass()))
2625           Переходит к следующей итерации — continue;
2627         Объявляет — IMovieSceneSectionProviderDecoration* CDO = Cast<IMovieSceneSectionProviderDecoration>(DecorationClass->GetDefaultObject());
2628         Если (!CDO || !CDO->SupportsMultipleSections())
2630           Переходит к следующей итерации — continue;
2632         Объявляет — TSubclassOf<UMovieSceneSection> Hosted = CDO->GetHostedSectionClass();
2633         Если (!*Hosted)
2635           Переходит к следующей итерации — continue;
2637         Если (SectionClass->IsChildOf(*Hosted))
2639           Записывает в HostContainer значение Target.Container.Get()
2640           Записывает в MatchedDecorationClass значение DecorationClass
2641           Выходит из ближайшего цикла или switch — break;
2645       Если (HostContainer)
2647         Выходит из ближайшего цикла или switch — break;
2652   Если (!HostDecoration && !HostContainer)
2654     Вызывает HostedButOrphaned.Add(Section)
2655     Переходит к следующей итерации — continue;
2658   Если (!HostDecoration)
2660     Вызывает check(HostContainer && MatchedDecorationClass)
2661     Записывает в HostDecoration значение HostContainer->FindDecoration(MatchedDecorationClass)
2662     Если (!HostDecoration)
2664       Вызывает HostContainer->Modify()
2665       Записывает в HostDecoration значение HostContainer->GetOrCreateDecoration(MatchedDecorationClass)
2669   Объявляет — IMovieSceneSectionProviderDecoration* HostProvider = Cast<IMovieSceneSectionProviderDecoration>(HostDecoration);
2670   Если (!HostProvider)
2672     Вызывает HostedButOrphaned.Add(Section)
2673     Переходит к следующей итерации — continue;
2676   Вызывает Section->ClearFlags(RF_Transient)
2677   Вызывает Section->PostPaste()
2678   Если (!Section->Rename(nullptr, HostDecoration, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch))
2680     Вызывает HostedButOrphaned.Add(Section)
2681     Переходит к следующей итерации — continue;
2686   Если (Section->HasStartFrame() && FirstFrame.IsSet())
2688     Объявляет — FFrameNumber NewStartFrame = PasteSectionsParams.Time.FrameNumber + (Section->GetInclusiveStartFrame() - FirstFrame.GetValue());
2689     Объявляет — FFrameNumber Delta = NewStartFrame - Section->GetInclusiveStartFrame();
2690     Если (Delta != 0)
2692       Вызывает Section->MoveSection(Delta)
2696   Вызывает HostProvider->AddSection(Section)
2698   Вызывает RoutedToDecoration.Add(Section)
2699   Вызывает OutSections.Add(Section)
2702 Перебор — for (UMovieSceneSection* Section : RoutedToDecoration)
2704   Вызывает ImportedSections.Remove(Section)
2706 Перебор — for (UMovieSceneSection* Section : HostedButOrphaned)
2708   Вызывает UE_LOGF(LogSequencer, Error, "Could not paste section of type %ls: no compatible decoration host on the paste target.", *Section->GetClass()->GetName())
2710   Вызывает ImportedSections.Remove(Section)
2713 Цикл — for (int32 Index = 0; Index < PasteSectionsParams.Tracks.Num(); ++Index)
2715   Объявляет — UMovieSceneTrack* Track = PasteSectionsParams.Tracks[Index];
2716   Если (!Track)
2718     Переходит к следующей итерации — continue;
2721   Объявляет — const bool bAllowOverlap = Track->SupportsMultipleRows() || Track->GetSupportedBlendTypes().Num() > 0;
2723   Цикл — for (int32 SectionIndex = 0; SectionIndex < ImportedSections.Num(); ++SectionIndex)
2725     Объявляет — UMovieSceneSection* Section = ImportedSections[SectionIndex];
2726     Если (!Track->SupportsType(Section->GetClass()))
2728       Переходит к следующей итерации — continue;
2731     Объявляет — int32 RowIndex = Section->GetRowIndex();
2735     Если (PasteSectionsParams.TrackRowIndices.Num() == 1)
2737       Если (PasteSectionsParams.TrackRowIndices[0] != INDEX_NONE)
2739         Записывает в RowIndex значение PasteSectionsParams.TrackRowIndices[0]
2742     Иначе
2742       Если (Index < PasteSectionsParams.TrackRowIndices.Num())
2744         Объявляет — const int32 OverrideRowIndex = PasteSectionsParams.TrackRowIndices[Index];
2745         Если (OverrideRowIndex != INDEX_NONE && OverrideRowIndex != Section->GetRowIndex())
2747           Переходит к следующей итерации — continue;
2751     Вызывает Track->Modify()
2753     Вызывает Section->ClearFlags(RF_Transient)
2754     Вызывает Section->PostPaste()
2755     Вызывает Section->Rename(nullptr, Track)
2757     Если (Track->SupportsMultipleRows())
2759       Вызывает Section->SetRowIndex(RowIndex)
2761     Иначе
2761       Если (!Section->HasStartFrame() && !Section->HasEndFrame())
2764         Вызывает Track->RemoveAllAnimationData()
2767     Вызывает Track->AddSection(*Section)
2768     Если (Section->HasStartFrame())
2770       Объявляет — FFrameNumber NewStartFrame = PasteSectionsParams.Time.FrameNumber + (Section->GetInclusiveStartFrame() - FirstFrame.GetValue());
2771       Объявляет — FFrameNumber Delta = NewStartFrame - Section->GetInclusiveStartFrame();
2772       Если (Delta != 0)
2774         Вызывает Section->MoveSection(Delta)
2775         Объявляет — FMovieSceneSectionMovedParams MovedParams(EPropertyChangeType::ValueSet);
2776         Вызывает Track->OnSectionMoved(*Section, MovedParams)
2780     Если (!bAllowOverlap)
2782       Если (Section->OverlapsWithSections(Track->GetAllSections()))
2784         Вызывает Track->RemoveSection(*Section)
2785         Вызывает UE_LOGF(LogSequencer, Error, "Could not paste section because it overlaps with existing sections and this track type does not allow overlaps")
2786         Переходит к следующей итерации — continue;
2790     Вызывает SectionIndicesImported.AddUnique(SectionIndex)
2791     Вызывает OutSections.Add(Section)
2795   Вызывает Track->FixRowIndices()
2798   Перебор — for (UMovieSceneSection* OutSection : OutSections)
2800     Вызывает ImportedSections.Remove(OutSection)
2804 Перебор — for (UMovieSceneSection* Section : OutSections)
2806   Вызывает ConformPastedTimeWarpGetterOuter(Section)
2809 Цикл — for (int32 SectionIndex = 0; SectionIndex < ImportedSections.Num(); ++SectionIndex)
2811   Если (!SectionIndicesImported.Contains(SectionIndex))
2813     Вызывает UE_LOGF(LogSequencer, Error, "Could not paste section of type %ls", *ImportedSections[SectionIndex]->GetClass()->GetName())
2817 Если (SectionIndicesImported.Num() == 0 && RoutedToDecoration.Num() == 0)
2819   Объявляет — FNotificationInfo Info(LOCTEXT("PasteSections_NothingPasted", "Can't paste section. No matching section types found."));
2820   Вызывает OutErrors.Add(Info)
2821   Возвращает false
2824 Возвращает true
```

<a id="sym-1093869"></a>

## FSequencerUtilities::PasteSections::__anon28fb10f71402

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2525 · function

```
bool FSequencerUtilities::PasteSections::__anon28fb10f71402(UClass* SectionClass)
```

Лямбда AST · строки 2525–2534

```
2524 Захват лямбды — [&]
2526 Перебор — for (const FDecorationHostInfo& Host : AllDecorationHosts)
2528   Если (SectionClass->IsChildOf(*Host.HostedSectionClass))
2530     Возвращает true
2533 Возвращает false
```

<a id="sym-1093870"></a>

## FSequencerUtilities::PasteSections::__anon28fb10f71502

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2561 · function

```
FSequencerUtilities::PasteSections::__anon28fb10f71502(const FMovieScenePasteDecorationTarget& Target)
```

Лямбда AST · строки 2561–2561

```
2561 Захват лямбды — [RowContainer]
2561 Возвращает Target.Container == RowContainer
```

<a id="sym-1093871"></a>

## FSequencerUtilities::CanPasteSections

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2827 · function

```
bool FSequencerUtilities::CanPasteSections(const FString & TextToImport)
```

AST · строки 2827–2831

```
2829 Объявляет — FSectionObjectTextFactory SectionFactory;
2830 Возвращает SectionFactory.CanCreateObjectsFromText(TextToImport)
```

<a id="sym-1093872"></a>

## FSequencerUtilities::CopyDecorations

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2839 · function

```
void FSequencerUtilities::CopyDecorations(const TArray<UObject * > & Decorations,FString & ExportedText)
```

AST · строки 2839–2851

```
2841 Объявляет — TArray<UObject*> Objects;
2842 Перебор — for (UObject* Decoration : Decorations)
2844   Если (Decoration)
2846     Вызывает Objects.Add(Decoration)
2850 Вызывает ExportObjectsToText(Objects, /*out*/ ExportedText)
```

<a id="sym-1093873"></a>

## FDecorationObjectTextFactory::FDecorationObjectTextFactory

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2856 · function

```
FDecorationObjectTextFactory::FDecorationObjectTextFactory()
```

AST · строки 2856–2859

```
2857 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
2858 Пустое тело функции.
```

<a id="sym-1093874"></a>

## FDecorationObjectTextFactory::CanCreateClass

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2861 · function

```
bool FDecorationObjectTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

AST · строки 2861–2868

```
2867 Возвращает InObjectClass->ImplementsInterface(UMovieSceneSectionProviderDecoration::StaticClass())
```

<a id="sym-1093875"></a>

## FDecorationObjectTextFactory::ProcessConstructedObject

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2870 · function

```
void FDecorationObjectTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 2870–2874

```
2872 Вызывает check(NewObject)
2873 Вызывает NewDecorations.Add(NewObject)
```

<a id="sym-1093876"></a>

## ImportDecorationsFromText

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2880 · function

```
void ImportDecorationsFromText(const FString & TextToImport,TArray<UObject * > & ImportedDecorations)
```

AST · строки 2880–2891

```
2882 Объявляет — UPackage* TempPackage = NewObject<UPackage>(nullptr, TEXT("/Engine/Sequencer/Editor/Transient"), RF_Transient);
2883 Вызывает TempPackage->AddToRoot()
2885 Объявляет — FDecorationObjectTextFactory Factory;
2886 Вызывает Factory.ProcessBuffer(TempPackage, RF_Transactional, TextToImport)
2888 Записывает в ImportedDecorations значение Factory.NewDecorations
2890 Вызывает TempPackage->RemoveFromRoot()
```

<a id="sym-1093877"></a>

## FSequencerUtilities::PasteDecorations

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2893 · function

```
bool FSequencerUtilities::PasteDecorations(const FString & TextToImport,FMovieScenePasteDecorationsParams PasteDecorationsParams,TArray<UObject * > & OutDecorations,TArray<FNotificationInfo> & OutErrors)
```

AST · строки 2893–2991

```
2895 Объявляет — TArray<UObject*> SourceDecorations;
2896 Вызывает ImportDecorationsFromText(TextToImport, SourceDecorations)
2897 Если (SourceDecorations.Num() == 0)
2899   Возвращает false
2902 Если (PasteDecorationsParams.Containers.Num() == 0)
2904   Объявляет — FNotificationInfo Info(LOCTEXT("PasteDecorations_NoTargets", "Can't paste decoration. No selected target to paste onto."));
2905   Вызывает OutErrors.Add(Info)
2906   Возвращает false
2909 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteDecorations", "Paste Decorations"));
2911 Объявляет — int32 NumPasted = 0;
2912 Объявляет — int32 NumIncompatible = 0;
2913 Объявляет — int32 NumDuplicates = 0;
2915 Перебор — for (UMovieSceneDecorationContainerObject* Container : PasteDecorationsParams.Containers)
2917   Если (!Container)
2919     Переходит к следующей итерации — continue;
2922   Объявляет — TSet<UClass*> CompatibleDecorations;
2923   Вызывает IMovieSceneModule::Get().GetCompatibleDecorationsForContainer(Container, CompatibleDecorations)
2925   Перебор — for (UObject* SourceDecoration : SourceDecorations)
2927     Если (!SourceDecoration)
2929       Переходит к следующей итерации — continue;
2932     Объявляет — UClass* DecorationClass = SourceDecoration->GetClass();
2933     Если (!CompatibleDecorations.Contains(DecorationClass))
2935       Операция — ++NumIncompatible
2936       Переходит к следующей итерации — continue;
2940     Если (Container->FindDecoration(DecorationClass) != nullptr)
2942       Операция — ++NumDuplicates
2943       Переходит к следующей итерации — continue;
2946     Вызывает Container->Modify()
2947     Объявляет — UObject* NewDecoration = StaticDuplicateObject(SourceDecoration, Container);
2948     Вызывает NewDecoration->ClearFlags(RF_Transient)
2949     Вызывает ForEachObjectWithOuter(NewDecoration, [](UObject* InObject) { if (!InObject->GetClass() || !InObject->GetClass()->HasAnyClassFlags(CLASS_Transient)) { InObject->ClearFlags(RF_Transient); } })
2956     Если (IMovieSceneSectionProviderDecoration* Provider = Cast<IMovieSceneSectionProviderDecoration>(NewDecoration))
2958       Перебор — for (UMovieSceneSection* Section : Provider->GetSections())
2960         Если (Section)
2962           Вызывает Section->PostPaste()
2967     Вызывает Container->AddDecoration(NewDecoration)
2969     Вызывает OutDecorations.Add(NewDecoration)
2970     Операция — ++NumPasted
2974 Если (NumPasted == 0)
2976   Объявляет — FText Reason;
2977   Если (NumDuplicates > 0 && NumIncompatible == 0)
2979     Записывает в Reason значение LOCTEXT("PasteDecorations_AlreadyExists", "Can't paste decoration. Target already has a decoration of that type.")
2981   Иначе
2983     Записывает в Reason значение LOCTEXT("PasteDecorations_Incompatible", "Can't paste decoration. Target does not support that decoration type.")
2985   Объявляет — FNotificationInfo Info(Reason);
2986   Вызывает OutErrors.Add(Info)
2987   Возвращает false
2990 Возвращает true
```

<a id="sym-1093878"></a>

## FSequencerUtilities::PasteDecorations::__anon28fb10f71602

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2949 · function

```
FSequencerUtilities::PasteDecorations::__anon28fb10f71602(UObject* InObject)
```

Лямбда AST · строки 2949–2954

```
2949 Захват лямбды — []
2950 Если (!InObject->GetClass() || !InObject->GetClass()->HasAnyClassFlags(CLASS_Transient))
2952   Вызывает InObject->ClearFlags(RF_Transient)
```

<a id="sym-1093879"></a>

## FSequencerUtilities::CanPasteDecorations

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 2993 · function

```
bool FSequencerUtilities::CanPasteDecorations(const FString & TextToImport)
```

AST · строки 2993–2997

```
2995 Объявляет — FDecorationObjectTextFactory Factory;
2996 Возвращает Factory.CanCreateObjectsFromText(TextToImport)
```

<a id="sym-1093880"></a>

## ExportObjectBindingsToText

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 3005 · function

```
void ExportObjectBindingsToText(const TArray<UMovieSceneCopyableBinding * > & ObjectsToExport,FOutputDevice & Archive,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 3005–3126

```
3008 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
3010 Объявляет — const FExportObjectInnerContext Context;
3013 Объявляет — UObject* LastOuter = nullptr;
3015 Перебор — for (UMovieSceneCopyableBinding* ObjectToExport : ObjectsToExport)
3017   Если (!ObjectToExport)
3019     Переходит к следующей итерации — continue;
3023   Объявляет — UObject* ThisOuter = ObjectToExport->GetOuter();
3024   Вызывает check((LastOuter == ThisOuter) || (LastOuter == nullptr))
3025   Записывает в LastOuter значение ThisOuter
3030   Объявляет — TArray<UMovieSceneTrack*> OldTracks = ObjectToExport->Binding.StealTracks(nullptr);
3032   Объявляет — TArray<UObject*, TInlineAllocator<1>> OldObjectTemplates;
3033   Объявляет — TArray<UMovieSceneCustomBinding*, TInlineAllocator<1>> OldCustomBindings;
3034   Объявляет — TMap<int32, UMovieSceneSpawnableBindingBase*> OldPreviewSpawnables;
3035   Если (ObjectToExport->Spawnable.GetGuid().IsValid())
3037     Вызывает OldObjectTemplates.Add(ObjectToExport->Spawnable.GetObjectTemplate())
3038     Вызывает ObjectToExport->Spawnable.SetObjectTemplate(nullptr)
3040   Иначе
3043     Цикл — for (int32 CustomBindingIndex = 0; CustomBindingIndex < ObjectToExport->CustomBindings.Num(); ++CustomBindingIndex)
3045       Объявляет — UMovieSceneCustomBinding* CustomBinding = ObjectToExport->CustomBindings[CustomBindingIndex];
3046       Если (UMovieSceneSpawnableBindingBase* SpawnableBinding = Cast<UMovieSceneSpawnableBindingBase>(CustomBinding))
3048         Если (SpawnableBinding->SupportsObjectTemplates())
3050           Вызывает OldObjectTemplates.Add(SpawnableBinding->GetObjectTemplate())
3051           Вызывает SpawnableBinding->SetObjectTemplate(nullptr)
3054       Иначе
3054         Если (UMovieSceneReplaceableBindingBase * ReplaceableBinding = Cast<UMovieSceneReplaceableBindingBase>(CustomBinding))
3057           Если (ReplaceableBinding->PreviewSpawnable)
3059             Вызывает OldPreviewSpawnables.Add(CustomBindingIndex, ReplaceableBinding->PreviewSpawnable)
3061             Вызывает ObjectToExport->PreviewSpawnableBindings.Add(CustomBindingIndex+1)
3062             Записывает в ReplaceableBinding->PreviewSpawnable значение nullptr
3065       Вызывает OldCustomBindings.Add(CustomBinding)
3067     Вызывает ObjectToExport->CustomBindings.Empty()
3070   Записывает в ObjectToExport->NumCustomBindings значение OldCustomBindings.Num()
3071   Записывает в ObjectToExport->NumSpawnableObjectTemplates значение OldObjectTemplates.Num()
3073   Вызывает UExporter::ExportToOutputDevice(&Context, ObjectToExport, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, ThisOuter)
3076   Вызывает ObjectToExport->Binding.SetTracks(MoveTemp(OldTracks), nullptr)
3078   Вызывает ObjectToExport->CustomBindings.Append(OldCustomBindings)
3080   Перебор — for (UMovieSceneCustomBinding* CustomBinding : ObjectToExport->CustomBindings)
3082     Если (CustomBinding)
3084       Вызывает UExporter::ExportToOutputDevice(&Context, CustomBinding, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited)
3089   Перебор — for (const TPair<int32, UMovieSceneSpawnableBindingBase*>& PreviewSpawnable : OldPreviewSpawnables)
3091     Если (UMovieSceneReplaceableBindingBase* ReplaceableBinding = Cast<UMovieSceneReplaceableBindingBase>(ObjectToExport->CustomBindings[PreviewSpawnable.Key].Get()))
3093       Записывает в ReplaceableBinding->PreviewSpawnable значение PreviewSpawnable.Value
3097   Объявляет — int32 ObjectTemplateIndex = 0;
3098   Если (ObjectToExport->Spawnable.GetGuid().IsValid())
3100     Вызывает ObjectToExport->Spawnable.SetObjectTemplate(OldObjectTemplates[ObjectTemplateIndex++])
3102   Иначе
3104     Перебор — for (UMovieSceneCustomBinding* CustomBinding : ObjectToExport->CustomBindings)
3106       Если (UMovieSceneSpawnableBindingBase* SpawnableBinding = CustomBinding->AsSpawnable(SharedPlaybackState))
3109         Если (SpawnableBinding->SupportsObjectTemplates() && !SpawnableBinding->GetObjectTemplate())
3111           Вызывает SpawnableBinding->SetObjectTemplate(OldObjectTemplates[ObjectTemplateIndex++])
3118   Перебор — for (UObject* ObjectTemplate : ObjectToExport->SpawnableObjectTemplates)
3120     Если (ObjectTemplate)
3122       Вызывает UExporter::ExportToOutputDevice(&Context, ObjectTemplate, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited)
```

<a id="sym-1093881"></a>

## FSequencerUtilities::CopyBindings

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 3128 · function

```
void FSequencerUtilities::CopyBindings(TSharedRef<ISequencer> Sequencer,const TArray<FMovieSceneBindingProxy> & Bindings,const TArray<UMovieSceneFolder * > & InFolders,FString & ExportedText)
```

AST · строки 3128–3133

```
3130 Объявляет — FStringOutputDevice Archive;
3131 Вызывает CopyBindings(Sequencer, Bindings, InFolders, (FOutputDevice&)Archive)
3132 Записывает в ExportedText значение Archive
```

<a id="sym-1093882"></a>

## FSequencerUtilities::CopyBindings

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 3135 · function

```
void FSequencerUtilities::CopyBindings(TSharedRef<ISequencer> Sequencer,const TArray<FMovieSceneBindingProxy> & Bindings,const TArray<UMovieSceneFolder * > & InFolders,FOutputDevice & Ar)
```

AST · строки 3135–3266

```
3137 Объявляет — UObject* PlaybackContext = Sequencer->GetPlaybackContext();
3138 Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
3140 Объявляет — TArray<UMovieSceneCopyableBinding*> Objects;
3141 Перебор — for (const FMovieSceneBindingProxy& ObjectBinding : Bindings)
3143   Объявляет — UMovieSceneCopyableBinding* CopyableBinding = NewObject<UMovieSceneCopyableBinding>(GetTransientPackage(), UMovieSceneCopyableBinding::StaticClass(), NAME_None, RF_Transient);
3144   Вызывает Objects.Add(CopyableBinding)
3146   Объявляет — UMovieScene* MovieScene = ObjectBinding.GetMovieScene();
3147   Если (!MovieScene)
3149     Переходит к следующей итерации — continue;
3152   Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectBinding.BindingID);
3153   Если (Possessable)
3155     Записывает в CopyableBinding->Possessable значение *Possessable
3158     Если (FMovieSceneBindingReferences* BindingReferences = ObjectBinding.Sequence->GetBindingReferences())
3160       Объявляет — int32 BindingIndex = 0;
3161       Перебор — for (const FMovieSceneBindingReference& BindingReference : BindingReferences->GetReferences(ObjectBinding.BindingID))
3163         Если (UMovieSceneCustomBinding* CustomBinding = BindingReference.CustomBinding)
3165           Вызывает CopyableBinding->CustomBindings.Add(CustomBinding)
3167           Если (UMovieSceneSpawnableBindingBase* SpawnableBinding = CustomBinding->AsSpawnable(Sequencer->GetSharedPlaybackState()))
3169             Если (SpawnableBinding->SupportsObjectTemplates())
3173               Вызывает CopyableBinding->SpawnableObjectTemplates.Add(SpawnableBinding->GetObjectTemplate())
3177             Если (SpawnableBinding != CustomBinding)
3179               Вызывает CopyableBinding->CustomBindings.Add(SpawnableBinding)
3183         Иначе
3185           Объявляет — TArray<UObject*> BoundObjects = MovieSceneHelpers::GetBoundObjects(Sequencer->GetFocusedTemplateID(), ObjectBinding.BindingID, Sequencer->GetSharedPlaybackState(), BindingIndex);
3186           Если (BoundObjects.Num() > 0)
3188             Вызывает CopyableBinding->BoundObjectNames.Add(BoundObjects[0]->GetPathName(World))
3192         Операция — BindingIndex++
3195     Иначе
3199       Перебор — for (TWeakObjectPtr<> RuntimeObject : Sequencer->FindBoundObjects(CopyableBinding->Possessable.GetGuid(), Sequencer->GetFocusedTemplateID()))
3201         Вызывает CopyableBinding->BoundObjectNames.Add(RuntimeObject->GetPathName(World))
3205   Иначе
3207     Объявляет — FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(ObjectBinding.BindingID);
3208     Если (Spawnable)
3210       Записывает в CopyableBinding->Spawnable значение *Spawnable
3214       Вызывает CopyableBinding->SpawnableObjectTemplates.Add(Spawnable->GetObjectTemplate())
3218   Объявляет — const FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectBinding.BindingID);
3219   Если (Binding)
3221     Записывает в CopyableBinding->Binding значение *Binding
3223     Объявляет — TMap<UObject*, UObject*> SourceToDuplicate;
3224     Перебор — for (UMovieSceneTrack* Track : Binding->GetTracks())
3228       Объявляет — UMovieSceneTrack* DuplicatedTrack = Cast<UMovieSceneTrack>(StaticDuplicateObject(Track, CopyableBinding));
3230       Вызывает SourceToDuplicate.Add(Track, DuplicatedTrack)
3231       Вызывает CopyableBinding->Tracks.Add(DuplicatedTrack)
3239     Перебор — for (const TPair<UObject*, UObject*>& Pair : SourceToDuplicate)
3241       Объявляет — FArchiveReplaceObjectRef<UObject> ReplaceTrackRefs(Pair.Value, SourceToDuplicate);
3245   Объявляет — UMovieSceneFolder* Folder = nullptr;
3246   Перебор — for (UMovieSceneFolder* RootFolder : MovieScene->GetRootFolders())
3248     Записывает в Folder значение RootFolder->FindFolderContaining(ObjectBinding.BindingID)
3249     Если (Folder && InFolders.Contains(Folder))
3251       Вызывает UMovieSceneFolder::CalculateFolderPath(Folder, InFolders, CopyableBinding->FolderPath)
3252       Выходит из ближайшего цикла или switch — break;
3256   Перебор — for (TPair<FName, FMovieSceneObjectBindingIDs> TaggedBinding : Sequencer->GetRootMovieSceneSequence()->GetMovieScene()->AllTaggedBindings())
3258     Если (TaggedBinding.Value.IDs.Contains(FMovieSceneObjectBindingID(UE::MovieScene::FFixedObjectBindingID(ObjectBinding.BindingID, Sequencer->GetFocusedTemplateID()))))
3260       Вызывает CopyableBinding->Tags.Add(TaggedBinding.Key)
3265 Вызывает ExportObjectBindingsToText(Objects, /*out*/ Ar, Sequencer->GetSharedPlaybackState())
```

<a id="sym-1093883"></a>

## FObjectBindingTextFactory::FObjectBindingTextFactory

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 3271 · function

```
FObjectBindingTextFactory::FObjectBindingTextFactory(ISequencer & InSequencer)
```

AST · строки 3271–3275

```
3272 Инициализирует — : FCustomizableTextObjectFactory(GWarn) , Sequencer(&InSequencer)
3274 Пустое тело функции.
```

<a id="sym-1093884"></a>

## FObjectBindingTextFactory::CanCreateClass

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 3278 · function

```
bool FObjectBindingTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

AST · строки 3278–3292

```
3280 Если (InObjectClass->IsChildOf<UMovieSceneCopyableBinding>())
3282   Возвращает true
3284 Иначе
3284   Если (InObjectClass->IsChildOf<UMovieSceneCustomBinding>())
3286     Возвращает true
3288   Иначе
3290     Возвращает Sequencer->GetSpawnRegister().CanSpawnObject(InObjectClass)
```

<a id="sym-1093885"></a>

## FObjectBindingTextFactory::ProcessConstructedObject

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 3295 · function

```
void FObjectBindingTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 3295–3312

```
3297 Вызывает check(NewObject)
3299 Если (NewObject->IsA<UMovieSceneCopyableBinding>())
3301   Объявляет — UMovieSceneCopyableBinding* CopyableBinding = Cast<UMovieSceneCopyableBinding>(NewObject);
3302   Вызывает NewCopyableBindings.Add(CopyableBinding)
3304 Иначе
3304   Если (NewObject->IsA<UMovieSceneCustomBinding>())
3306     Вызывает NewCustomBindings.Add(Cast<UMovieSceneCustomBinding>(NewObject))
3308   Иначе
3310     Вызывает NewSpawnableObjectTemplates.Add(NewObject)
```

<a id="sym-1093886"></a>

## ImportObjectBindingsFromText

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 3323 · function

```
void ImportObjectBindingsFromText(ISequencer & InSequencer,const FString & TextToImport,TArray<UMovieSceneCopyableBinding * > & ImportedObjects)
```

AST · строки 3323–3370

```
3325 Объявляет — UPackage* TempPackage = NewObject<UPackage>(nullptr, TEXT("/Engine/Sequencer/Editor/Transient"), RF_Transient);
3326 Вызывает TempPackage->AddToRoot()
3329 Объявляет — FObjectBindingTextFactory Factory(InSequencer);
3330 Вызывает Factory.ProcessBuffer(TempPackage, RF_Transactional, TextToImport)
3331 Записывает в ImportedObjects значение Factory.NewCopyableBindings
3336 Объявляет — int32 SpawnableObjectTemplateIndex = 0;
3337 Объявляет — int32 CustomBindingIndex = 0;
3338 Перебор — for (auto ImportedObject : ImportedObjects)
3340   Если (ImportedObject->Spawnable.GetGuid().IsValid())
3343     Вызывает ImportedObject->SpawnableObjectTemplates.Add(Factory.NewSpawnableObjectTemplates[SpawnableObjectTemplateIndex++])
3345   Иначе
3345     Если (CustomBindingIndex < Factory.NewCustomBindings.Num())
3347       Цикл — for(int32 Index = 0; Index < ImportedObject->NumCustomBindings; ++Index)
3349         Вызывает ImportedObject->CustomBindings.Add(Factory.NewCustomBindings[CustomBindingIndex++])
3352       Если (ImportedObject->CustomBindings.Num() > 0 && SpawnableObjectTemplateIndex < Factory.NewSpawnableObjectTemplates.Num())
3354         Перебор — for (UMovieSceneCustomBinding* CustomBinding : ImportedObject->CustomBindings)
3356           Если (UMovieSceneSpawnableBindingBase* SpawnableBinding = Cast<UMovieSceneSpawnableBindingBase>(CustomBinding))
3358             Если (SpawnableBinding->SupportsObjectTemplates())
3360               Вызывает ImportedObject->SpawnableObjectTemplates.Add(Factory.NewSpawnableObjectTemplates[SpawnableObjectTemplateIndex++])
3369 Вызывает TempPackage->RemoveFromRoot()
```

<a id="sym-1093887"></a>

## TryCreateCustomBinding

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 3372 · function

```
FGuid TryCreateCustomBinding(TSharedPtr<ISequencer> Sequencer,UObject * CustomBindingObject,AActor * FactoryCreatedActor,FMovieSceneBindingReferences * BindingReferences,const UE::Sequencer::FCreateBindingParams & InParams,UMovieScene * OwnerMovieScene,bool bSpawnable,bool bReplaceable)
```

AST · строки 3372–3518

```
3374 Объявляет — UMovieSceneCustomBinding * NewCustomBinding = nullptr;
3377 Если (CustomBindingObject && FactoryCreatedActor && CustomBindingObject->IsA<UClass>())
3379   Записывает в CustomBindingObject значение FactoryCreatedActor
3380   Записывает в FactoryCreatedActor значение nullptr
3383 Если (InParams.CustomBinding)
3385   Объявляет — const FMovieSceneBindingReference* PreviousBindingReference = BindingReferences ? BindingReferences->GetReference(InParams.ReplacementGuid, InParams.BindingIndex) : nullptr;
3387   Если (CustomBindingObject == nullptr || InParams.CustomBinding->SupportsBindingCreationFromObject(CustomBindingObject) || (PreviousBindingReference && InParams.CustomBinding->SupportsConversionFromBinding(*PreviousBindingReference, CustomBindingObject)))
3391     Записывает в NewCustomBinding значение InParams.CustomBinding
3394 Иначе
3396   Объявляет — TArrayView<const TSubclassOf<UMovieSceneCustomBinding>> PrioritySortedCustomBindingTypes;
3397   Если (Sequencer)
3399     Записывает в PrioritySortedCustomBindingTypes значение Sequencer->GetSupportedCustomBindingTypes()
3401   Иначе
3403     Объявляет — static TArray<const TSubclassOf<UMovieSceneCustomBinding>> CachedCustomBindingTypes;
3404     Объявляет — static bool CustomBindingTypesCached = false;
3405     Если (!CustomBindingTypesCached)
3407       Записывает в CustomBindingTypesCached значение true
3408       Вызывает MovieSceneHelpers::GetPrioritySortedCustomBindingTypes(CachedCustomBindingTypes)
3410     Записывает в PrioritySortedCustomBindingTypes значение CachedCustomBindingTypes
3413   Перебор — for (const TSubclassOf<UMovieSceneCustomBinding>& CustomBindingType : PrioritySortedCustomBindingTypes)
3418     Объявляет — const bool bIsCustomSpawnableBinding = CustomBindingType->IsChildOf<UMovieSceneSpawnableBindingBase>();
3419     Объявляет — const bool bIsCustomReplaceableBinding = CustomBindingType->IsChildOf<UMovieSceneReplaceableBindingBase>();
3420     Если ((bSpawnable && bIsCustomSpawnableBinding) || (bReplaceable && bIsCustomReplaceableBinding) || (!bSpawnable && !bReplaceable && !bIsCustomSpawnableBinding && !bIsCustomReplaceableBinding))
3424       Если (UMovieSceneCustomBinding* CustomBindingCDO = CustomBindingType ? CustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>() : nullptr)
3426         Если (CustomBindingObject && CustomBindingCDO->SupportsBindingCreationFromObject(CustomBindingObject))
3429           Записывает в NewCustomBinding значение CustomBindingCDO->CreateNewCustomBinding(CustomBindingObject, *OwnerMovieScene)
3430           Если (NewCustomBinding)
3432             Выходит из ближайшего цикла или switch — break;
3436         Если (!NewCustomBinding && FactoryCreatedActor && CustomBindingCDO->SupportsBindingCreationFromObject(FactoryCreatedActor))
3439           Записывает в NewCustomBinding значение CustomBindingCDO->CreateNewCustomBinding(FactoryCreatedActor, *OwnerMovieScene)
3440           Если (NewCustomBinding)
3442             Выходит из ближайшего цикла или switch — break;
3450 Если (NewCustomBinding)
3452   Объявляет — FString DesiredBindingName = NewCustomBinding->GetDesiredBindingName();
3453   Объявляет — FString CurrentName = DesiredBindingName.IsEmpty() ? (InParams.BindingNameOverride.IsEmpty() && CustomBindingObject ? FName::NameToDisplayString(CustomBindingObject->GetName(), false) : InParams.BindingNameOverride) : DesiredBindingName;
3456   Записывает в CurrentName значение MovieSceneHelpers::MakeUniqueBindingName(OwnerMovieScene, CurrentName)
3458   Объявляет — FMovieScenePossessable* NewPossessable = nullptr;
3459   Объявляет — FGuid NewID;
3460   Если (InParams.ReplacementGuid.IsValid())
3462     Записывает в NewID значение InParams.ReplacementGuid
3463     Записывает в NewPossessable значение OwnerMovieScene->FindPossessable(InParams.ReplacementGuid)
3465   Если (!NewPossessable)
3468     Записывает в NewID значение OwnerMovieScene->AddPossessable(CurrentName, NewCustomBinding->GetBoundObjectClass())
3469     Записывает в NewPossessable значение OwnerMovieScene->FindPossessable(NewID)
3473   Если (BindingReferences)
3475     Вызывает BindingReferences->AddOrReplaceBinding(NewID, NewCustomBinding, InParams.BindingIndex)
3478   Объявляет — UObject* SpawnedObject = nullptr;
3481   Если (Sequencer)
3483     Если (NewCustomBinding->WillSpawnObject(Sequencer->GetSharedPlaybackState()))
3486       Записывает в SpawnedObject значение Sequencer->GetSpawnRegister().SpawnObject(NewID, *OwnerMovieScene, Sequencer->GetFocusedTemplateID(), Sequencer->GetSharedPlaybackState(), 0)
3491   Вызывает NewCustomBinding->SetupDefaults(SpawnedObject, NewID, *OwnerMovieScene)
3493   Если (Sequencer)
3495     Если (InParams.bSetupDefaults)
3497       Объявляет — FTransformData TransformData;
3498       Вызывает Sequencer->GetSpawnRegister().SetupDefaultsForSpawnable(SpawnedObject, NewID, TransformData, Sequencer.ToSharedRef(), Sequencer->GetSequencerSettings())
3500     Вызывает Sequencer->GetEvaluationState()->Invalidate(NewID, Sequencer->GetFocusedTemplateID())
3501     Вызывает Sequencer->ForceEvaluate()
3504     Если (InParams.bSetupDefaults)
3506       Если (AActor* Actor = Cast<AActor>(SpawnedObject))
3508         Вызывает Sequencer->OnActorAddedToSequencer().Broadcast(Actor, NewID)
3511       Вызывает Sequencer->OnAddBinding(NewID, OwnerMovieScene)
3515   Возвращает NewID
3517 Возвращает FGuid()
```

<a id="sym-1093888"></a>

## CreateGenericBinding

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 3520 · function

```
FGuid CreateGenericBinding(TSharedPtr<ISequencer> Sequencer,UMovieSceneSequence * OwnerSequence,UObject * InObject,FMovieSceneBindingReferences * BindingReferences,const UE::Sequencer::FCreateBindingParams & InParams)
```

AST · строки 3520–3794

```
3522 Если (!OwnerSequence)
3524   Возвращает FGuid()
3527 Объявляет — using namespace UE::Sequencer;
3529 Объявляет — UMovieScene* OwnerMovieScene = OwnerSequence->GetMovieScene();
3530 Объявляет — const FGuid ParentBindingOverride = (Sequencer && InObject) ? Private::TakeCreateBindingParentOverride(*Sequencer, *InObject) : FGuid();
3533 Объявляет — ISequencerModule& Module = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
3534 Объявляет — bool bSpawnable = InParams.bSpawnable && OwnerSequence->AllowsSpawnableObjects();
3535 Объявляет — bool bAllowCustom = InParams.bAllowCustomBinding && OwnerSequence->AllowsCustomBindings();
3536 Объявляет — bool bReplaceable = InParams.bReplaceable && bAllowCustom;
3537 Объявляет — FGuid NewBindingID;
3540 Если (bAllowCustom)
3543   Объявляет — AActor* FactoryCreatedActorInstance = nullptr;
3545   Объявляет — UWorld* World = nullptr;
3546   Если (Sequencer)
3548     Объявляет — UObject* PlaybackContext = Sequencer->GetPlaybackContext();
3549     Записывает в World значение PlaybackContext ? PlaybackContext->GetWorld() : nullptr
3551   Иначе
3553     Записывает в World значение GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient->GetWorld() : nullptr
3556   Если (InObject && !InObject->IsA<AActor>())
3560     Объявляет — const UClass* InClass = Cast<UClass>(InObject);
3561     Если (InClass && InClass->ClassGeneratedBy)
3563       Записывает в InObject значение InClass->ClassGeneratedBy
3567     Объявляет — UActorFactory* FactoryToUse = InParams.ActorFactory ? InParams.ActorFactory.Get() : FActorFactoryAssetProxy::GetFactoryForAssetObject(InObject);
3569     Если (FactoryToUse)
3571       Объявляет — FText ErrorMessage;
3572       Если (FactoryToUse->CanCreateActorFrom(FAssetData(InObject), ErrorMessage))
3574         Если (World)
3576           Объявляет — const FName ActorName = MakeUniqueObjectName(World->PersistentLevel, FactoryToUse->NewActorClass->StaticClass(), *InParams.BindingNameOverride);
3578           Объявляет — FActorSpawnParameters SpawnParams;
3579           Записывает в SpawnParams.ObjectFlags значение RF_Transient | RF_Transactional
3580           Записывает в SpawnParams.Name значение ActorName
3582           Записывает в FactoryCreatedActorInstance значение FactoryToUse->CreateActor(InObject, World->PersistentLevel, FTransform(), SpawnParams)
3583           Если (FactoryCreatedActorInstance)
3585             Вызывает FactoryCreatedActorInstance->SetActorLabel(MovieSceneHelpers::MakeUniqueBindingName(OwnerMovieScene, FName::NameToDisplayString(InObject->GetName(), false)))
3586             Записывает в FactoryCreatedActorInstance->bIsEditorPreviewActor значение false
3592   Записывает в NewBindingID значение TryCreateCustomBinding(Sequencer, InObject, FactoryCreatedActorInstance, BindingReferences, InParams, OwnerMovieScene, bSpawnable, bReplaceable)
3593   Если (FactoryCreatedActorInstance && World)
3595     Объявляет — const bool bNetForce = false;
3596     Объявляет — const bool bShouldModifyLevel = false;
3597     Вызывает World->DestroyActor(FactoryCreatedActorInstance, bNetForce, bShouldModifyLevel)
3598     Записывает в FactoryCreatedActorInstance значение nullptr
3600   Если (NewBindingID.IsValid())
3602     Возвращает NewBindingID
3606 Если (!InObject && !InParams.bAllowEmptyBinding)
3608   Возвращает FGuid()
3613 Если (!BindingReferences)
3615   Если (InObject && bSpawnable && Sequencer)
3617     Записывает в NewBindingID значение FSequencerUtilities::MakeNewSpawnable(Sequencer.ToSharedRef(), *InObject, InParams.ActorFactory)
3618     Если (NewBindingID.IsValid())
3620       Возвращает NewBindingID
3630 Объявляет — TArray<TPair<UObject*, const IObjectSchema*>> ObjectsToPossess;
3631 Объявляет — auto Iterator = [&ObjectsToPossess, &InParams](UObject* CurrentObject, const IObjectSchema& Schema) { ObjectsToPossess.Add(MakeTuple(CurrentObject, &Schema)); };
3636 Если (!InObject)
3638   Вызывает ObjectsToPossess.Add(MakeTuple(InObject, nullptr))
3640 Иначе
3640   Если (!IteratePathToObject(InObject, Iterator))
3642     Возвращает FGuid()
3647 Если (ObjectsToPossess.Num() == 0)
3651   Возвращает FGuid()
3654 Объявляет — const bool bParentContextsAreSignificant = OwnerSequence->AreParentContextsSignificant();
3657 Объявляет — UObject* Context = Sequencer ? Sequencer->GetPlaybackContext() : nullptr;
3659 Объявляет — FGuid ParentID;
3660 Объявляет — int32 StartObjectIndex = 0;
3661 Объявляет — bool bUsingParentBinding = false;
3663 Если (ParentBindingOverride.IsValid() && ObjectsToPossess.Num() > 0)
3665   Объявляет — const bool bParentBindingExists = OwnerMovieScene->FindPossessable(ParentBindingOverride) != nullptr || OwnerMovieScene->FindSpawnable(ParentBindingOverride) != nullptr;
3667   Если (bParentBindingExists)
3669     Записывает в ParentID значение ParentBindingOverride
3670     Записывает в StartObjectIndex значение ObjectsToPossess.Num() - 1
3671     Записывает в bUsingParentBinding значение true
3673     Если (bParentContextsAreSignificant && StartObjectIndex > 0)
3675       Записывает в Context значение ObjectsToPossess[StartObjectIndex - 1].Key
3680 Цикл — for (int32 Index = StartObjectIndex; Index < ObjectsToPossess.Num(); ++Index)
3682   Объявляет — UObject* CurrentObject = ObjectsToPossess[Index].Key;
3683   Объявляет — const IObjectSchema* Schema = ObjectsToPossess[Index].Value;
3686   Если (Sequencer && !bUsingParentBinding && !InParams.ReplacementGuid.IsValid() && CurrentObject)
3688     Объявляет — FGuid ObjectGuid = Sequencer->FindCachedObjectId(*CurrentObject, Sequencer->GetFocusedTemplateID());
3691     Если (ObjectGuid.IsValid())
3693       Записывает в ParentID значение ObjectGuid
3694       Если (bParentContextsAreSignificant)
3696         Записывает в Context значение CurrentObject
3698       Переходит к следующей итерации — continue;
3704   Объявляет — FMovieScenePossessable* NewPossessable = nullptr;
3705   Объявляет — FGuid NewID;
3706   Если (InParams.ReplacementGuid.IsValid() && !ParentID.IsValid())
3708     Записывает в NewID значение InParams.ReplacementGuid
3709     Записывает в NewPossessable значение OwnerMovieScene->FindPossessable(InParams.ReplacementGuid)
3711   Если (!NewPossessable)
3713     Объявляет — FString CurrentName = (Index == ObjectsToPossess.Num()-1 && InParams.BindingNameOverride.Len() != 0) ? InParams.BindingNameOverride : CurrentObject ? Schema->GetPrettyName(CurrentObject).ToString() : TEXT("EmptyBinding");
3716     Объявляет — UClass* CurrentClass = CurrentObject ? CurrentObject->GetClass() : nullptr;
3718     Записывает в NewID значение OwnerMovieScene->AddPossessable(CurrentName, CurrentClass)
3719     Записывает в NewPossessable значение OwnerMovieScene->FindPossessable(NewID)
3723   Если (InParams.ReplacementGuid.IsValid() || (Sequencer && (!CurrentObject || !NewPossessable->BindSpawnableObject(Sequencer->GetFocusedTemplateID(), CurrentObject, Sequencer->GetSharedPlaybackState()))))
3726     Объявляет — FUniversalObjectLocator Locator;
3727     Если (CurrentObject && (!OwnerSequence->MakeLocatorForObject(CurrentObject, Context, Locator) || Locator.IsEmpty()))
3730       Возвращает FGuid()
3733     Если (InParams.ReplacementGuid.IsValid() && !ParentID.IsValid())
3735       Если (BindingReferences)
3737         Вызывает BindingReferences->AddOrReplaceBinding(NewID, MoveTemp(Locator), InParams.BindingIndex)
3739       Если (Sequencer)
3741         Вызывает Sequencer->GetEvaluationState()->Invalidate(NewID, Sequencer->GetFocusedTemplateID())
3744     Иначе
3746       Если (BindingReferences)
3748         Вызывает BindingReferences->AddBinding(NewID, MoveTemp(Locator))
3753     Вызывает NewPossessable->FixupPossessedObjectClass(OwnerSequence, Context)
3756   Если (ParentID.IsValid())
3758     Вызывает NewPossessable->SetParent(ParentID, OwnerMovieScene)
3760     Объявляет — FMovieSceneSpawnable* ParentSpawnable = OwnerMovieScene->FindSpawnable(ParentID);
3761     Если (ParentSpawnable)
3763       Вызывает ParentSpawnable->AddChildPossessable(NewID)
3767   Записывает в ParentID значение NewID
3768   Если (Sequencer)
3770     Если (AActor* Actor = Cast<AActor>(CurrentObject))
3772       Вызывает Sequencer->OnActorAddedToSequencer().Broadcast(Actor, NewID)
3777   Если (Index == ObjectsToPossess.Num()-1)
3779     Если (Sequencer)
3781       Вызывает Sequencer->OnAddBinding(NewID, OwnerMovieScene)
3783     Возвращает NewID
3786   Если (bParentContextsAreSignificant)
3788     Записывает в Context значение CurrentObject
3793 Возвращает FGuid()
```

<a id="sym-1093889"></a>

## CreateGenericBinding::__anon28fb10f71702

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 3632 · function

```
CreateGenericBinding::__anon28fb10f71702(UObject* CurrentObject, const IObjectSchema& Schema)
```

Лямбда AST · строки 3632–3634

```
3631 Захват лямбды — [&ObjectsToPossess, &InParams]
3633 Вызывает ObjectsToPossess.Add(MakeTuple(CurrentObject, &Schema))
```

<a id="sym-1093890"></a>

## FSequencerUtilities::PasteBindings

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 3796 · function

```
bool FSequencerUtilities::PasteBindings(const FString & TextToImport,TSharedRef<ISequencer> Sequencer,FMovieScenePasteBindingsParams PasteBindingsParams,TArray<FMovieSceneBindingProxy> & OutBindings,TArray<FNotificationInfo> & OutErrors)
```

AST · строки 3796–4243

```
3798 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
3799 Если (!Sequence)
3801   Возвращает false
3804 Объявляет — FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences();
3806 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
3807 Если (!MovieScene)
3809   Возвращает false
3812 Объявляет — UMovieScene* RootMovieScene = Sequencer->GetRootMovieSceneSequence()->GetMovieScene();
3814 Объявляет — UObject* PlaybackContext = Sequencer->GetPlaybackContext();
3815 Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
3817 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteBindings", "Paste Bindings"));
3819 Объявляет — TMap<FGuid, FGuid> OldToNewGuidMap;
3820 Объявляет — TArray<FGuid> PossessableGuids;
3821 Объявляет — TArray<FGuid> SpawnableGuids;
3822 Объявляет — TMap<FGuid, UMovieSceneFolder*> GuidToFolderMap;
3824 Объявляет — TArray<FMovieSceneBinding> BindingsPasted;
3826 Объявляет — const int NumTargets = FMath::Max(1, PasteBindingsParams.Bindings.Num());
3828 Цикл — for (int32 TargetIndex = 0; TargetIndex < NumTargets; ++TargetIndex)
3830   Объявляет — TArray<UMovieSceneCopyableBinding*> ImportedBindings;
3831   Вызывает ImportObjectBindingsFromText(Sequencer.Get(), TextToImport, ImportedBindings)
3833   Если (ImportedBindings.Num() == 0)
3835     Возвращает false
3838   Объявляет — TArray<UObject*> SectionSubObjects;
3839   Перебор — for (UMovieSceneCopyableBinding* CopyableBinding : ImportedBindings)
3842     Перебор — for (UMovieSceneTrack* CopiedTrack : CopyableBinding->Tracks)
3844       Вызывает ResetCopiedTracksFlags(CopiedTrack)
3847     Объявляет — UMovieSceneFolder* ParentFolder = PasteBindingsParams.ParentFolder;
3849     Если (CopyableBinding->FolderPath.Num() > 0)
3851       Записывает в ParentFolder значение UMovieSceneFolder::GetFolderWithPath(CopyableBinding->FolderPath, PasteBindingsParams.Folders, ParentFolder ? ParentFolder->GetChildFolders() : MovieScene->GetRootFolders())
3854     Если (CopyableBinding->Possessable.GetGuid().IsValid())
3865       Объявляет — FGuid NewGuid;
3866       Если (!CopyableBinding->CustomBindings.IsEmpty())
3868         Если (BindingReferences)
3870           Объявляет — int32 SpawnableBindingIndex = 0;
3871           Объявляет — UMovieSceneCustomBinding* PreviousBinding = nullptr;
3872           Цикл — for(int32 BindingIndex = 0; BindingIndex < CopyableBinding->CustomBindings.Num(); ++BindingIndex)
3874             Объявляет — UMovieSceneCustomBinding* CustomBinding = CopyableBinding->CustomBindings[BindingIndex];
3875             Если (CustomBinding)
3877               Объявляет — UMovieSceneCustomBinding* NewCustomBinding = Cast<UMovieSceneCustomBinding>(StaticDuplicateObject(CustomBinding, MovieScene));
3880               Если (UMovieSceneSpawnableBindingBase* SpawnableBinding = Cast<UMovieSceneSpawnableBindingBase>(NewCustomBinding))
3882                 Если (CopyableBinding->SpawnableObjectTemplates.IsValidIndex(SpawnableBindingIndex))
3884                   Объявляет — UObject* SpawnableObjectTemplate = CopyableBinding->SpawnableObjectTemplates[SpawnableBindingIndex++];
3885                   Если (SpawnableObjectTemplate)
3887                     Объявляет — UObject* NewObjectTemplate = StaticDuplicateObject(SpawnableObjectTemplate, MovieScene);
3888                     Вызывает SpawnableBinding->SetObjectTemplate(NewObjectTemplate)
3893                 Если (CopyableBinding->PreviewSpawnableBindings.Contains(BindingIndex))
3895                   Если (UMovieSceneReplaceableBindingBase* PreviousReplaceableBinding = Cast<UMovieSceneReplaceableBindingBase>(PreviousBinding))
3897                     Записывает в PreviousReplaceableBinding->PreviewSpawnable значение SpawnableBinding
3898                     Записывает в PreviousBinding значение NewCustomBinding
3899                     Переходит к следующей итерации — continue;
3905               Объявляет — UE::Sequencer::FCreateBindingParams CreateBindingParams;
3906               Записывает в CreateBindingParams.ReplacementGuid значение NewGuid
3907               Записывает в CreateBindingParams.BindingIndex значение BindingIndex
3908               Записывает в CreateBindingParams.bAllowCustomBinding значение true
3909               Записывает в CreateBindingParams.CustomBinding значение NewCustomBinding
3910               Записывает в CreateBindingParams.bSetupDefaults значение false
3911               Записывает в CreateBindingParams.BindingNameOverride значение CopyableBinding->Possessable.GetName()
3912               Записывает в NewGuid значение CreateGenericBinding(Sequencer, Sequence, nullptr, BindingReferences, CreateBindingParams)
3914               Записывает в PreviousBinding значение NewCustomBinding
3919       Иначе
3921         Записывает в NewGuid значение MovieScene->AddPossessable(CopyableBinding->Possessable.GetName(), (UClass*)CopyableBinding->Possessable.GetLoadedPossessedObjectClass())
3922         Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(NewGuid);
3923         Вызывает Possessable->SetParent(CopyableBinding->Possessable.GetParent(), MovieScene)
3926       Объявляет — FMovieSceneBinding* NewBinding = MovieScene->FindBinding(NewGuid);
3927       Вызывает NewBinding->SetTracks(TArray<UMovieSceneTrack*>(CopyableBinding->Tracks), nullptr)
3928       Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(NewGuid);
3931       Перебор — for (UMovieSceneTrack* Track : NewBinding->GetTracks())
3933         Вызывает ResetCopiedTracksFlags(Track)
3937       Вызывает MovieScene->ReplaceBinding(NewGuid, *NewBinding)
3939       Вызывает OldToNewGuidMap.Add(CopyableBinding->Possessable.GetGuid(), NewGuid)
3941       Вызывает BindingsPasted.Add(*NewBinding)
3943       Вызывает PossessableGuids.Add(NewGuid)
3945       Если (ParentFolder)
3947         Вызывает GuidToFolderMap.Add(NewGuid, ParentFolder)
3950       Если (CopyableBinding->Tags.Num() > 0)
3952         Вызывает RootMovieScene->Modify()
3954         Перебор — for (const FName& Tag : CopyableBinding->Tags)
3956           Вызывает RootMovieScene->TagBinding(Tag, UE::MovieScene::FFixedObjectBindingID(NewGuid, Sequencer->GetFocusedTemplateID()))
3961       Объявляет — TArray<UObject*> ObjectsToBind;
3963       Объявляет — UObject* ResolutionContext = FindResolutionContext(Sequencer , *MovieScene->GetTypedOuter<UMovieSceneSequence>() , *MovieScene , Possessable->GetParent() , Sequencer->GetPlaybackContext());
3969       Если (World)
3972         Перебор — for (const TPair<FName, TObjectPtr<AActor>>& PastedActorPair : PasteBindingsParams.PastedActors)
3974           Перебор — for (FString& BoundObjectName : CopyableBinding->BoundObjectNames)
3976             Если (BoundObjectName == PastedActorPair.Key)
3978               Записывает в BoundObjectName значение PastedActorPair.Value->GetPathName(World)
3983         Цикл — for (TActorIterator<AActor> ActorItr(World); ActorItr; ++ActorItr)
3985           Объявляет — AActor* Actor = *ActorItr;
3986           Если (Actor && CopyableBinding->BoundObjectNames.Contains(Actor->GetPathName(World)))
3989             Если (!PasteBindingsParams.bDuplicateExistingActors && Sequencer->FindObjectId(*Actor, Sequencer->GetFocusedTemplateID()).IsValid())
3991               Переходит к следующей итерации — continue;
3994             Вызывает ObjectsToBind.Add(Actor)
3995             Вызывает CopyableBinding->BoundObjectNames.Remove(Actor->GetPathName(World))
4000       Объявляет — bool bSetParent = false;
4001       Если (const UClass* PossessedObjectClass = CopyableBinding->Possessable.GetPossessedObjectClass())
4003         Если (!PossessedObjectClass->IsChildOf(AActor::StaticClass()))
4006           Записывает в bSetParent значение true
4009       Иначе
4009         Если (ObjectsToBind.IsEmpty())
4012           Записывает в bSetParent значение true
4015       Если (bSetParent)
4017         Если (TargetIndex < PasteBindingsParams.Bindings.Num())
4019           Вызывает Possessable->SetParent(PasteBindingsParams.Bindings[TargetIndex].BindingID, MovieScene)
4023       Если (ObjectsToBind.Num() != 0)
4025         Если (PasteBindingsParams.bDuplicateExistingActors)
4027           Вызывает GEditor->SelectNone(false, true)
4028           Объявляет — TArray<UObject*> SelectedObjects;
4029           Перебор — for (UObject* ObjectToBind : ObjectsToBind)
4031             Если (AActor* Actor = Cast<AActor>(ObjectToBind))
4033               Вызывает GEditor->SelectActor(Actor, true, false, false)
4034               Вызывает SelectedObjects.Add(Actor)
4039           Вызывает GEditor->edactDuplicateSelected(World->GetCurrentLevel(), false)
4044           Вызывает FPlatformApplicationMisc::ClipboardCopy(*TextToImport)
4046           Вызывает ObjectsToBind.RemoveAll([&SelectedObjects](UObject* Object) { return SelectedObjects.Contains(Object);})
4047           Объявляет — USelection* ActorSelection = GEditor->GetSelectedActors();
4048           Цикл — for (FSelectionIterator Iter(*ActorSelection); Iter; ++Iter)
4050             Объявляет — AActor* Actor = Cast<AActor>(*Iter);
4051             Если (Actor)
4053               Вызывает ObjectsToBind.Add(Actor)
4055               Вызывает CopyableBinding->BoundObjectNames.Add(Actor->GetPathName(ResolutionContext))
4061         Если (ObjectsToBind.Num())
4063           Вызывает AddObjectsToBinding(Sequencer, ObjectsToBind, FMovieSceneBindingProxy(NewGuid, Sequence), ResolutionContext)
4067     Иначе
4067       Если (CopyableBinding->Spawnable.GetGuid().IsValid() && !CopyableBinding->SpawnableObjectTemplates.IsEmpty())
4076         Объявляет — FGuid NewGuid = MakeNewSpawnable(Sequencer, *CopyableBinding->SpawnableObjectTemplates[0], nullptr, false, FName(*CopyableBinding->Spawnable.GetName()));
4077         Объявляет — FMovieSceneBinding* NewBinding = MovieScene->FindBinding(NewGuid);
4078         Вызывает NewBinding->SetTracks(TArray<UMovieSceneTrack*>(CopyableBinding->Tracks), nullptr)
4079         Объявляет — FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(NewGuid);
4082         Вызывает Spawnable->SetName(CopyableBinding->Spawnable.GetName())
4085         Перебор — for (auto Track : NewBinding->GetTracks())
4087           Вызывает ResetCopiedTracksFlags(Track)
4091         Вызывает MovieScene->ReplaceBinding(NewGuid, *NewBinding)
4093         Вызывает OldToNewGuidMap.Add(CopyableBinding->Spawnable.GetGuid(), NewGuid)
4095         Вызывает BindingsPasted.Add(*NewBinding)
4097         Вызывает SpawnableGuids.Add(NewGuid)
4099         Если (ParentFolder)
4101           Вызывает GuidToFolderMap.Add(NewGuid, ParentFolder)
4104         Если (CopyableBinding->Tags.Num() > 0)
4106           Вызывает RootMovieScene->Modify()
4108           Перебор — for (const FName& Tag : CopyableBinding->Tags)
4110             Вызывает RootMovieScene->TagBinding(Tag, UE::MovieScene::FFixedObjectBindingID(NewGuid, Sequencer->GetFocusedTemplateID()))
4118 Перебор — for (auto PossessableGuid : PossessableGuids)
4120   Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(PossessableGuid);
4121   Если (Possessable && OldToNewGuidMap.Contains(Possessable->GetParent()) && PossessableGuid != OldToNewGuidMap[Possessable->GetParent()])
4123     Вызывает Possessable->SetParent(OldToNewGuidMap[Possessable->GetParent()], MovieScene)
4128 Перебор — for (auto PossessableGuid : PossessableGuids)
4130   Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(PossessableGuid);
4131   Если (Possessable && !Possessable->GetParent().IsValid())
4133     Если (GuidToFolderMap.Contains(PossessableGuid))
4135       Вызывает GuidToFolderMap[PossessableGuid]->AddChildObjectBinding(PossessableGuid)
4139 Перебор — for (auto SpawnableGuid : SpawnableGuids)
4141   Объявляет — FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(SpawnableGuid);
4142   Если (Spawnable)
4144     Если (GuidToFolderMap.Contains(SpawnableGuid))
4146       Вызывает GuidToFolderMap[SpawnableGuid]->AddChildObjectBinding(SpawnableGuid)
4151 Вызывает Sequencer->OnMovieSceneBindingsPasted().Broadcast(BindingsPasted)
4154 Вызывает Sequencer->ForceEvaluate()
4157 Цикл — for (int32 PossessableGuidIndex = 0; PossessableGuidIndex < PossessableGuids.Num(); ++PossessableGuidIndex)
4159   Объявляет — FGuid PossessableGuid = PossessableGuids[PossessableGuidIndex];
4162   Если (Sequencer->FindBoundObjects(PossessableGuid, Sequencer->GetFocusedTemplateID()).Num() == 0)
4164     Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(PossessableGuid);
4165     Если (Possessable)
4167       Объявляет — FGuid ParentGuid = Possessable->GetParent();
4168       Объявляет — bool bBound = false;
4169       Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer->FindBoundObjects(ParentGuid, Sequencer->GetFocusedTemplateID()))
4171         Если (AActor* SpawnedActor = Cast<AActor>(WeakObject.Get()))
4173           Перебор — for (UActorComponent* Component : SpawnedActor->GetComponents())
4175             Если (Component->GetName() == Possessable->GetName())
4177               Вызывает Sequence->BindPossessableObject(PossessableGuid, *Component, SpawnedActor)
4178               Записывает в bBound значение true
4179               Выходит из ближайшего цикла или switch — break;
4186       Объявляет — FMovieScenePossessable* PossessableParent = MovieScene->FindPossessable(ParentGuid);
4187       Объявляет — FMovieSceneSpawnable* SpawnableParent = MovieScene->FindSpawnable(ParentGuid);
4188       Если (!PossessableParent && !SpawnableParent)
4190         Вызывает Possessable->SetParent(FGuid(), MovieScene)
4192       Иначе
4192         Если (SpawnableParent)
4194           Вызывает SpawnableParent->AddChildPossessable(PossessableGuid)
4201 Объявляет — TSet<UMovieSceneSection*> Sections;
4202 Перебор — for (auto BindingPasted : BindingsPasted)
4204   Если (FMovieSceneBinding* Binding = MovieScene->FindBinding(BindingPasted.GetObjectGuid()))
4206     Перебор — for (UMovieSceneTrack* Track : Binding->GetTracks())
4208       Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
4210         Вызывает Sections.Add(Section)
4216 Если (Sections.Num() != 0)
4218   Объявляет — FMovieSceneSequenceIDRef FocusedGuid = Sequencer->GetFocusedTemplateID();
4220   Объявляет — TMap<UE::MovieScene::FFixedObjectBindingID, UE::MovieScene::FFixedObjectBindingID> OldFixedToNewFixedMap;
4222   Объявляет — TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState = Sequencer->GetSharedPlaybackState();
4224   Перебор — for (TPair<FGuid, FGuid> GuidPair : OldToNewGuidMap)
4226     Вызывает OldFixedToNewFixedMap.Add(UE::MovieScene::FFixedObjectBindingID(GuidPair.Key, FocusedGuid), UE::MovieScene::FFixedObjectBindingID(GuidPair.Value, FocusedGuid))
4229   Перебор — for (UMovieSceneSection* Section : Sections)
4231     Вызывает Section->OnBindingIDsUpdated(OldFixedToNewFixedMap, FocusedGuid, SharedPlaybackState)
4235 Перебор — for (auto BindingPasted : BindingsPasted)
4237   Вызывает OutBindings.Add(FMovieSceneBindingProxy(BindingPasted.GetObjectGuid(), Sequence))
4239   Вызывает Sequencer->OnAddBinding(BindingPasted.GetObjectGuid(), MovieScene)
4242 Возвращает true
```

<a id="sym-1093891"></a>

## FSequencerUtilities::PasteBindings::__anon28fb10f71802

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4046 · function

```
FSequencerUtilities::PasteBindings::__anon28fb10f71802(UObject* Object)
```

Лямбда AST · строки 4046–4046

```
4046 Захват лямбды — [&SelectedObjects]
4046 Возвращает SelectedObjects.Contains(Object)
```

<a id="sym-1093892"></a>

## FSequencerUtilities::CanPasteBindings

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4245 · function

```
bool FSequencerUtilities::CanPasteBindings(TSharedRef<ISequencer> Sequencer,const FString & TextToImport)
```

AST · строки 4245–4249

```
4247 Объявляет — FObjectBindingTextFactory ObjectBindingFactory(Sequencer.Get());
4248 Возвращает ObjectBindingFactory.CanCreateObjectsFromText(TextToImport)
```

<a id="sym-1093893"></a>

## FSequencerUtilities::GetPasteBindingsObjectNames

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4251 · function

```
TArray<FString> FSequencerUtilities::GetPasteBindingsObjectNames(TSharedRef<ISequencer> Sequencer,const FString & TextToImport)
```

AST · строки 4251–4270

```
4253 Объявляет — TArray<FString> ObjectNames;
4255 Объявляет — TArray<UMovieSceneCopyableBinding*> ImportedBindings;
4256 Вызывает ImportObjectBindingsFromText(Sequencer.Get(), TextToImport, ImportedBindings)
4258 Перебор — for (UMovieSceneCopyableBinding* CopyableBinding : ImportedBindings)
4260   Если (CopyableBinding)
4262     Перебор — for (const FString& BoundObjectName : CopyableBinding->BoundObjectNames)
4264       Вызывает ObjectNames.Add(BoundObjectName)
4269 Возвращает ObjectNames
```

<a id="sym-1093894"></a>

## CreateImplementationDefinedBinding

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4272 · function

```
FGuid CreateImplementationDefinedBinding(TSharedRef<ISequencer> Sequencer,UObject & InObject,const UE::Sequencer::FCreateBindingParams & InParams)
```

AST · строки 4272–4344

```
4274 Объявляет — UMovieSceneSequence* OwnerSequence = Sequencer->GetFocusedMovieSceneSequence();
4275 Объявляет — UMovieScene* OwnerMovieScene = OwnerSequence->GetMovieScene();
4277 Объявляет — AActor* Actor = Cast<AActor>(&InObject);
4279 Объявляет — FString Name = InParams.BindingNameOverride.Len() > 0 ? InParams.BindingNameOverride : (Actor != nullptr ? Actor->GetActorLabel() : InObject.GetName());
4283 Объявляет — FGuid PossessableGuid = OwnerMovieScene->AddPossessable(Name, InObject.GetClass());
4286 Объявляет — UObject* ParentObject = OwnerSequence->GetParentObject(&InObject);
4287 Объявляет — UObject* BindingContext = Sequencer->GetPlaybackContext();
4289 Объявляет — AActor* ParentActorAdded = nullptr;
4290 Объявляет — FGuid ParentGuid;
4292 Если (ParentObject)
4295   Записывает в ParentGuid значение Sequencer->GetHandleToObject(ParentObject, false)
4296   Если (!ParentGuid.IsValid())
4298     Записывает в ParentGuid значение Sequencer->GetHandleToObject(ParentObject)
4299     Записывает в ParentActorAdded значение Cast<AActor>(ParentObject)
4302   Если (OwnerSequence->AreParentContextsSignificant())
4304     Записывает в BindingContext значение ParentObject
4308   Если (ParentGuid.IsValid())
4310     Объявляет — FMovieScenePossessable* ChildPossessable = OwnerMovieScene->FindPossessable(PossessableGuid);
4311     Если (ensure(ChildPossessable))
4313       Вызывает ChildPossessable->SetParent(ParentGuid, OwnerMovieScene)
4316     Объявляет — FMovieSceneSpawnable* ParentSpawnable = OwnerMovieScene->FindSpawnable(ParentGuid);
4317     Если (ParentSpawnable)
4319       Вызывает ParentSpawnable->AddChildPossessable(PossessableGuid)
4324 Объявляет — FMovieScenePossessable* NewPossessable = OwnerMovieScene->FindPossessable(PossessableGuid);
4325 Если (!NewPossessable->BindSpawnableObject(Sequencer->GetFocusedTemplateID(), &InObject, Sequencer->GetSharedPlaybackState()))
4327   Вызывает OwnerSequence->BindPossessableObject(PossessableGuid, InObject, BindingContext)
4331 Если (ParentActorAdded && ParentGuid.IsValid())
4333   Вызывает Sequencer->OnActorAddedToSequencer().Broadcast(ParentActorAdded, ParentGuid)
4336 Вызывает Sequencer->OnAddBinding(PossessableGuid, OwnerMovieScene)
4338 Если (Actor)
4340   Вызывает Sequencer->OnActorAddedToSequencer().Broadcast(Actor, PossessableGuid)
4343 Возвращает PossessableGuid
```

<a id="sym-1093895"></a>

## FSequencerUtilities::FindResolutionContext

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4346 · function

```
UObject * FSequencerUtilities::FindResolutionContext(TSharedRef<ISequencer> InSequencer,UMovieSceneSequence & InSequence,UMovieScene & InMovieScene,const FGuid & InParentGuid,UObject * InPlaybackContext)
```

AST · строки 4346–4386

```
4352 Если (!InPlaybackContext || !InParentGuid.IsValid() || !InSequence.AreParentContextsSignificant())
4354   Возвращает InPlaybackContext
4357 Объявляет — UObject* ResolutionContext = nullptr;
4360 Если (FMovieScenePossessable* const ParentPossessable = InMovieScene.FindPossessable(InParentGuid))
4362   Записывает в ResolutionContext значение FSequencerUtilities::FindResolutionContext(InSequencer , InSequence , InMovieScene , ParentPossessable->GetParent() , InPlaybackContext)
4369 Если (!ResolutionContext)
4371   Записывает в ResolutionContext значение InPlaybackContext
4374 Объявляет — TArray<UObject*, TInlineAllocator<1>> FoundObjects;
4375 Перебор — for (TWeakObjectPtr<> WeakObj : InSequencer->FindBoundObjects(InParentGuid, InSequencer->GetFocusedTemplateID()))
4377   Вызывает FoundObjects.Add(WeakObj.Get())
4380 Если (FoundObjects.IsEmpty())
4382   Возвращает ResolutionContext
4385 Возвращает FoundObjects[0] ? FoundObjects[0] : ResolutionContext
```

<a id="sym-1093896"></a>

## FSequencerUtilities::CreateBinding

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4388 · function

```
FGuid FSequencerUtilities::CreateBinding(TSharedRef<ISequencer> Sequencer,UObject & InObject,const UE::Sequencer::FCreateBindingParams & InParams)
```

AST · строки 4388–4391

```
4390 Возвращает CreateOrReplaceBinding(Sequencer.ToSharedPtr(), Sequencer->GetFocusedMovieSceneSequence(), &InObject, InParams)
```

<a id="sym-1093897"></a>

## FSequencerUtilities::CreateOrReplaceBinding

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4393 · function

```
FGuid FSequencerUtilities::CreateOrReplaceBinding(TSharedRef<ISequencer> Sequencer,UObject * InObject,const UE::Sequencer::FCreateBindingParams & InParams)
```

AST · строки 4393–4396

```
4395 Возвращает CreateOrReplaceBinding(Sequencer.ToSharedPtr(), Sequencer->GetFocusedMovieSceneSequence(), InObject, InParams)
```

<a id="sym-1093898"></a>

## FSequencerUtilities::CreateOrReplaceBinding

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4398 · function

```
FGuid FSequencerUtilities::CreateOrReplaceBinding(TSharedPtr<ISequencer> Sequencer,UMovieSceneSequence * OwnerSequence,UObject * InObject,const UE::Sequencer::FCreateBindingParams & InParams)
```

AST · строки 4398–4481

```
4400 Если (!OwnerSequence)
4401   Возвращает FGuid()
4403 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateBinding", "Create New Binding"));
4405 Объявляет — UMovieScene* OwnerMovieScene = OwnerSequence->GetMovieScene();
4407 Вызывает OwnerSequence->Modify()
4408 Вызывает OwnerMovieScene->Modify()
4410 Объявляет — FGuid BindingGuid;
4411 Объявляет — FMovieSceneBindingReferences* BindingReferences = OwnerSequence->GetBindingReferences();
4412 Если (BindingReferences)
4414   Записывает в BindingGuid значение CreateGenericBinding(Sequencer, OwnerSequence, InObject, BindingReferences, InParams)
4416 Иначе
4416   Если (Sequencer && InParams.bSpawnable && InObject)
4419     Записывает в BindingGuid значение MakeNewSpawnable(Sequencer.ToSharedRef(), *InObject, InParams.ActorFactory.Get())
4421   Иначе
4421     Если (Sequencer && InObject)
4423       Записывает в BindingGuid значение CreateImplementationDefinedBinding(Sequencer.ToSharedRef(), *InObject, InParams)
4426 Если (!BindingGuid.IsValid())
4428   Возвращает FGuid()
4431 Если (InParams.DesiredFolder != NAME_None)
4434   Объявляет — FGuid RootObjectGuid = BindingGuid;
4435   Цикл с условием — while (true)
4438     Объявляет — FMovieScenePossessable* Possessable = OwnerMovieScene->FindPossessable(RootObjectGuid);
4439     Если (!Possessable || !Possessable->GetParent().IsValid())
4441       Выходит из ближайшего цикла или switch — break;
4443     Записывает в RootObjectGuid значение Possessable->GetParent()
4446   Объявляет — UMovieSceneFolder* DestinationFolder = nullptr;
4447   Перебор — for (UMovieSceneFolder* Folder : OwnerMovieScene->GetRootFolders())
4449     Если (Folder->GetFolderName() == InParams.DesiredFolder)
4451       Записывает в DestinationFolder значение Folder
4452       Выходит из ближайшего цикла или switch — break;
4457   Если (DestinationFolder == nullptr)
4459     Записывает в DestinationFolder значение NewObject<UMovieSceneFolder>(OwnerMovieScene, NAME_None, RF_Transactional)
4460     Вызывает DestinationFolder->SetFolderName(InParams.DesiredFolder)
4462     Вызывает OwnerMovieScene->AddRootFolder(DestinationFolder)
4463     Вызывает DestinationFolder->AddChildObjectBinding(RootObjectGuid)
4465   Иначе
4467     Вызывает DestinationFolder->AddChildObjectBinding(RootObjectGuid)
4471 Если (Sequencer)
4473   Если (ACameraActor* NewCamera = Cast<ACameraActor>(InObject))
4475     Вызывает NewCameraAdded(Sequencer.ToSharedRef(), NewCamera, BindingGuid)
4478   Вызывает Sequencer->OnAddBinding(BindingGuid, OwnerMovieScene)
4480 Возвращает BindingGuid
```

<a id="sym-1093899"></a>

## FSequencerUtilities::UpdateBindingIDs

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4484 · function

```
void FSequencerUtilities::UpdateBindingIDs(TSharedRef<ISequencer> Sequencer,FGuid OldGuid,FGuid NewGuid)
```

AST · строки 4484–4536

```
4486 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = FindObject<UMovieSceneCompiledDataManager>(GetTransientPackage(), TEXT("SequencerCompiledDataManager"));
4487 Если (!CompiledDataManager)
4489   Записывает в CompiledDataManager значение NewObject<UMovieSceneCompiledDataManager>(GetTransientPackage(), "SequencerCompiledDataManager")
4492 Если (!CompiledDataManager)
4494   Завершает вызов без значения
4497 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(Sequencer->GetEvaluationTemplate().GetCompiledDataID());
4499 Объявляет — FMovieSceneSequenceIDRef FocusedGuid = Sequencer->GetFocusedTemplateID();
4501 Объявляет — TMap<UE::MovieScene::FFixedObjectBindingID, UE::MovieScene::FFixedObjectBindingID> OldFixedToNewFixedMap;
4502 Вызывает OldFixedToNewFixedMap.Add(UE::MovieScene::FFixedObjectBindingID(OldGuid, FocusedGuid), UE::MovieScene::FFixedObjectBindingID(NewGuid, FocusedGuid))
4504 Объявляет — TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState = Sequencer->GetSharedPlaybackState();
4506 Если (UMovieScene* MovieScene = Sequencer->GetRootMovieSceneSequence()->GetMovieScene())
4508   Перебор — for (UMovieSceneSection* Section : MovieScene->GetAllSections())
4510     Если (Section)
4512       Вызывает Section->OnBindingIDsUpdated(OldFixedToNewFixedMap, Sequencer->GetRootTemplateID(), SharedPlaybackState)
4517 Если (Hierarchy)
4519   Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
4521     Если (UMovieSceneSequence* Sequence = Pair.Value.GetSequence())
4523       Если (UMovieScene* MovieScene = Sequence->GetMovieScene())
4525         Перебор — for (UMovieSceneSection* Section : MovieScene->GetAllSections())
4527           Если (Section)
4529             Вызывает Section->OnBindingIDsUpdated(OldFixedToNewFixedMap, Pair.Key, SharedPlaybackState)
```

<a id="sym-1093900"></a>

## FSequencerUtilities::AssignActor

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4538 · function

```
FGuid FSequencerUtilities::AssignActor(TSharedRef<ISequencer> Sequencer,AActor * Actor,FGuid InObjectBinding)
```

AST · строки 4538–4722

```
4540 Если (Actor == nullptr)
4542   Возвращает FGuid()
4545 Объявляет — UMovieSceneSequence* OwnerSequence = Sequencer->GetFocusedMovieSceneSequence();
4546 Объявляет — UMovieScene* OwnerMovieScene = OwnerSequence->GetMovieScene();
4548 Если (OwnerMovieScene->IsReadOnly())
4550   Вызывает ShowReadOnlyError()
4551   Возвращает FGuid()
4554 Объявляет — FScopedTransaction AssignActor(LOCTEXT("AssignActor", "Assign Actor"));
4556 Вызывает Actor->Modify()
4557 Вызывает OwnerSequence->Modify()
4558 Вызывает OwnerMovieScene->Modify()
4560 Объявляет — TArrayView<TWeakObjectPtr<>> RuntimeObjects = Sequencer->FindObjectsInCurrentSequence(InObjectBinding);
4562 Объявляет — UObject* RuntimeObject = RuntimeObjects.Num() ? RuntimeObjects[0].Get() : nullptr;
4565 Объявляет — FMovieScenePossessable NewPossessableActor;
4566 Объявляет — FGuid NewGuid;
4569 Объявляет — FGuid ParentGuid = Sequencer->FindObjectId(*Actor, Sequencer->GetFocusedTemplateID());
4570 Объявляет — FString NewActorLabel = Actor->GetActorLabel();
4571 Если (ParentGuid.IsValid())
4573   Вызывает OwnerMovieScene->RemovePossessable(ParentGuid)
4574   Вызывает OwnerSequence->UnbindPossessableObjects(ParentGuid)
4578 Записывает в NewPossessableActor значение FMovieScenePossessable(NewActorLabel, Actor->GetClass())
4579 Записывает в NewGuid значение NewPossessableActor.GetGuid()
4580 Если (!NewPossessableActor.BindSpawnableObject(Sequencer->GetFocusedTemplateID(), Actor, Sequencer->GetSharedPlaybackState()))
4582   Вызывает OwnerSequence->BindPossessableObject(NewPossessableActor.GetGuid(), *Actor, Sequencer->GetPlaybackContext())
4588 Объявляет — auto UpdateComponent = [&](FGuid OldComponentGuid, UActorComponent* NewComponent, TArray<FGuid>& NewComponentGuids) { FMovieSceneSequenceIDRef FocusedGuid = Sequencer->GetFocusedTemplateID(); // Get the object guid to assign, remove the binding if it already exists FGuid NewComponentGuid = Sequencer->FindObjectId(*NewComponent, FocusedGuid); if (NewComponentGuid.IsValid()) { OwnerMovieScene->RemovePossessable(NewComponentGuid); OwnerSequence->UnbindPossessableObjects(NewComponentGuid); } // Add this object FMovieScenePossessable NewPossessable(NewComponent->GetName(), NewComponent->GetClass()); OwnerSequence->BindPossessableObject(NewPossessable.GetGuid(), *NewComponent, Actor); // Replace OwnerMovieScene->ReplacePossessable(OldComponentGuid, NewPossessable); OwnerSequence->UnbindPossessableObjects(OldComponentGuid); FMovieSceneEvaluationState* State = Sequencer->GetEvaluationState(); State->Invalidate(OldComponentGuid, FocusedGuid); State->Invalidate(NewPossessable.GetGuid(), FocusedGuid); NewComponentGuids.Add(NewPossessable.GetGuid()); };
4615 Объявляет — TArray<FGuid> NewComponentGuids;
4618 Объявляет — AActor* ActorToReplace = Cast<AActor>(RuntimeObject);
4619 Если (ActorToReplace != nullptr && ActorToReplace->IsActorBeingDestroyed() == false)
4621   Перебор — for (UActorComponent* ComponentToReplace : ActorToReplace->GetComponents())
4623     Если (ComponentToReplace != nullptr)
4625       Объявляет — FGuid ComponentGuid = Sequencer->FindObjectId(*ComponentToReplace, Sequencer->GetFocusedTemplateID());
4626       Если (ComponentGuid.IsValid())
4628         Объявляет — bool bComponentWasUpdated = false;
4629         Перебор — for (UActorComponent* NewComponent : Actor->GetComponents())
4631           Если (NewComponent->GetFullName(Actor) == ComponentToReplace->GetFullName(ActorToReplace))
4633             Вызывает UpdateComponent(ComponentGuid, NewComponent, NewComponentGuids)
4634             Записывает в bComponentWasUpdated значение true
4639         Если (!bComponentWasUpdated)
4641           Объявляет — FMovieScenePossessable* ThisPossessable = OwnerMovieScene->FindPossessable(ComponentGuid);
4642           Вызывает ThisPossessable->SetParent(FGuid(), OwnerMovieScene)
4648 Иначе
4650   Объявляет — TMap<FString, UActorComponent*> ComponentNameToComponent;
4651   Перебор — for (UActorComponent* Component : Actor->GetComponents())
4653     Вызывает ComponentNameToComponent.Add(Component->GetName(), Component)
4656   Объявляет — TMap<FGuid, UActorComponent*> ComponentsToUpdate;
4657   Цикл — for (int32 i = 0; i < OwnerMovieScene->GetPossessableCount(); i++)
4659     Объявляет — FMovieScenePossessable& OldPossessable = OwnerMovieScene->GetPossessable(i);
4660     Если (OldPossessable.GetParent() == InObjectBinding)
4662       Объявляет — UActorComponent** ComponentPtr = ComponentNameToComponent.Find(OldPossessable.GetName());
4663       Если (ComponentPtr != nullptr)
4665         Вызывает ComponentsToUpdate.Add(OldPossessable.GetGuid(), *ComponentPtr)
4670   Перебор — for (TPair<FGuid, UActorComponent*> ComponentToUpdate : ComponentsToUpdate)
4672     Вызывает UpdateComponent(ComponentToUpdate.Key, ComponentToUpdate.Value, NewComponentGuids)
4677 Вызывает OwnerMovieScene->ReplacePossessable(InObjectBinding, NewPossessableActor)
4678 Вызывает OwnerSequence->UnbindPossessableObjects(InObjectBinding)
4680 Объявляет — FMovieSceneEvaluationState* State = Sequencer->GetEvaluationState();
4681 Вызывает State->Invalidate(InObjectBinding, Sequencer->GetFocusedTemplateID())
4682 Вызывает State->Invalidate(NewPossessableActor.GetGuid(), Sequencer->GetFocusedTemplateID())
4684 Перебор — for (const FGuid& NewComponentGuid : NewComponentGuids)
4686   Объявляет — FMovieScenePossessable* ThisPossessable = OwnerMovieScene->FindPossessable(NewComponentGuid);
4687   Если (ensure(ThisPossessable))
4689     Вызывает ThisPossessable->SetParent(NewGuid, OwnerMovieScene)
4694 Объявляет — TArray<UMovieSceneFolder*> FoldersToCheck;
4695 Перебор — for (UMovieSceneFolder* Folder : Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene()->GetRootFolders())
4697   Вызывает FoldersToCheck.Add(Folder)
4699 Объявляет — bool bFolderFound = false;
4700 Цикл с условием — while (FoldersToCheck.Num() > 0 && bFolderFound == false)
4702   Объявляет — UMovieSceneFolder* Folder = FoldersToCheck[0];
4703   Вызывает FoldersToCheck.RemoveAt(0)
4704   Если (Folder->GetChildObjectBindings().Contains(InObjectBinding))
4706     Вызывает Folder->RemoveChildObjectBinding(InObjectBinding)
4707     Вызывает Folder->AddChildObjectBinding(NewGuid)
4708     Записывает в bFolderFound значение true
4711   Перебор — for (UMovieSceneFolder* ChildFolder : Folder->GetChildFolders())
4713     Вызывает FoldersToCheck.Add(ChildFolder)
4717 Вызывает Sequencer->RestorePreAnimatedState()
4719 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
4721 Возвращает NewGuid
```

<a id="sym-1093901"></a>

## FSequencerUtilities::AssignActor::__anon28fb10f71902

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4589 · function

```
FSequencerUtilities::AssignActor::__anon28fb10f71902(FGuid OldComponentGuid, UActorComponent* NewComponent, TArray<FGuid>& NewComponentGuids)
```

Лямбда AST · строки 4589–4613

```
4588 Захват лямбды — [&]
4590 Объявляет — FMovieSceneSequenceIDRef FocusedGuid = Sequencer->GetFocusedTemplateID();
4593 Объявляет — FGuid NewComponentGuid = Sequencer->FindObjectId(*NewComponent, FocusedGuid);
4594 Если (NewComponentGuid.IsValid())
4596   Вызывает OwnerMovieScene->RemovePossessable(NewComponentGuid)
4597   Вызывает OwnerSequence->UnbindPossessableObjects(NewComponentGuid)
4601 Объявляет — FMovieScenePossessable NewPossessable(NewComponent->GetName(), NewComponent->GetClass());
4602 Вызывает OwnerSequence->BindPossessableObject(NewPossessable.GetGuid(), *NewComponent, Actor)
4605 Вызывает OwnerMovieScene->ReplacePossessable(OldComponentGuid, NewPossessable)
4606 Вызывает OwnerSequence->UnbindPossessableObjects(OldComponentGuid)
4608 Объявляет — FMovieSceneEvaluationState* State = Sequencer->GetEvaluationState();
4609 Вызывает State->Invalidate(OldComponentGuid, FocusedGuid)
4610 Вызывает State->Invalidate(NewPossessable.GetGuid(), FocusedGuid)
4612 Вызывает NewComponentGuids.Add(NewPossessable.GetGuid())
```

<a id="sym-1093902"></a>

## FSequencerUtilities::AddActorsToBinding

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4724 · function

```
void FSequencerUtilities::AddActorsToBinding(TSharedRef<ISequencer> Sequencer,const TArray<AActor * > & Actors,const FMovieSceneBindingProxy & ObjectBinding)
```

AST · строки 4724–4731

```
4726 Объявляет — FScopedTransaction AddActorsToBinding(LOCTEXT("AddActorsToBinding", "Add Actors to Binding"));
4728 Объявляет — TArray<UObject*> ObjectsToAdd;
4729 Вызывает Algo::Transform(Actors, ObjectsToAdd, [](AActor* Actor) { return Actor;})
4730 Вызывает AddObjectsToBinding(Sequencer, ObjectsToAdd, ObjectBinding, Sequencer->GetPlaybackContext())
```

<a id="sym-1093903"></a>

## FSequencerUtilities::AddActorsToBinding::__anon28fb10f71a02

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4729 · function

```
FSequencerUtilities::AddActorsToBinding::__anon28fb10f71a02(AActor* Actor)
```

Лямбда AST · строки 4729–4729

```
4729 Захват лямбды — []
4729 Возвращает Actor
```

<a id="sym-1093904"></a>

## FSequencerUtilities::AddObjectsToBinding

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4733 · function

```
void FSequencerUtilities::AddObjectsToBinding(TSharedRef<ISequencer> InSequencer,const TArray<UObject * > & InObjectsToAdd,const FMovieSceneBindingProxy & InObjectBinding,UObject * InResolutionContext)
```

AST · строки 4733–4863

```
4735 Объявляет — UMovieSceneSequence* Sequence = InObjectBinding.Sequence;
4736 Если (!Sequence)
4738   Завершает вызов без значения
4741 Объявляет — UMovieScene* const MovieScene = Sequence->GetMovieScene();
4742 Если (!MovieScene || InObjectsToAdd.IsEmpty())
4744   Завершает вызов без значения
4747 Объявляет — UClass* ObjectClass = nullptr;
4748 Объявляет — int32 ValidObjectCount = 0;
4750 Объявляет — FGuid Guid = InObjectBinding.BindingID;
4752 Объявляет — TArrayView<TWeakObjectPtr<>> ObjectsInCurrentSequence = InSequencer->FindObjectsInCurrentSequence(Guid);
4754 Перебор — for (TWeakObjectPtr<> Ptr : ObjectsInCurrentSequence)
4756   Если (const UObject* Object = Cast<AActor>(Ptr.Get()))
4758     Записывает в ObjectClass значение Object->GetClass()
4759     Операция — ++ValidObjectCount
4763 Вызывает Sequence->Modify()
4764 Вызывает MovieScene->Modify()
4766 Объявляет — TArray<UObject*> AddedObjects;
4767 Вызывает AddedObjects.Reserve(InObjectsToAdd.Num())
4769 Перебор — for (UObject* ObjectToAdd : InObjectsToAdd)
4772   Если (!ObjectToAdd || ObjectsInCurrentSequence.Contains(ObjectToAdd))
4774     Переходит к следующей итерации — continue;
4778   Если (ObjectClass && !UClass::FindCommonBase(ObjectToAdd->GetClass(), ObjectClass))
4780     Переходит к следующей итерации — continue;
4784   Если (!ObjectClass)
4786     Записывает в ObjectClass значение ObjectToAdd->GetClass()
4789   Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(Guid);
4790   Если (!ensureAlways(Possessable))
4792     Переходит к следующей итерации — continue;
4795   Вызывает ObjectToAdd->Modify()
4796   Если (!Possessable->BindSpawnableObject(InSequencer->GetFocusedTemplateID(), ObjectToAdd, InSequencer->GetSharedPlaybackState()))
4798     Вызывает Sequence->BindPossessableObject(Guid, *ObjectToAdd, InResolutionContext)
4802   Объявляет — FGuid AddedGuid = InSequencer->GetHandleToObject(ObjectToAdd, false);
4803   Если (AddedGuid.IsValid())
4805     Вызывает AddedObjects.Add(ObjectToAdd)
4806     Переходит к следующей итерации — continue;
4810   Если (ObjectClass == nullptr || UClass::FindCommonBase(ObjectToAdd->GetClass(), ObjectClass) != nullptr)
4812     Если (ObjectClass == nullptr)
4814       Записывает в ObjectClass значение ObjectToAdd->GetClass()
4817     Вызывает ObjectToAdd->Modify()
4818     Если (!MovieScene->FindPossessable(Guid)->BindSpawnableObject(InSequencer->GetFocusedTemplateID(), ObjectToAdd, InSequencer->GetSharedPlaybackState()))
4820       Вызывает Sequence->BindPossessableObject(Guid, *ObjectToAdd, InResolutionContext)
4822     Вызывает AddedObjects.Add(ObjectToAdd)
4824   Иначе
4826     Объявляет — const FText NotificationText = FText::Format(LOCTEXT("UnableToAssignObject", "Cannot assign object {0}. Expected class {1}"), FText::FromString(ObjectToAdd->GetPathName()), FText::FromString(ObjectClass->GetName()));
4827     Объявляет — FNotificationInfo Info(NotificationText);
4828     Записывает в Info.ExpireDuration значение 3.f
4829     Записывает в Info.bUseLargeFont значение false
4830     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
4835 Если (ValidObjectCount + AddedObjects.Num() > 0)
4837   Объявляет — FMovieScenePossessable* const Possessable = MovieScene->FindPossessable(Guid);
4838   Если (Possessable && ObjectClass)
4841     Если (ValidObjectCount + AddedObjects.Num() > 1)
4843       Вызывает Possessable->SetName(FString::Printf(TEXT("%s (%d)") , *ObjectClass->GetName() , ValidObjectCount + AddedObjects.Num()))
4847     Иначе
4847       Если (!AddedObjects.IsEmpty())
4849         Объявляет — FString PossessableName = AddedObjects[0]->GetName();
4850         Если (AActor* const Actor = Cast<AActor>(AddedObjects[0]))
4852           Записывает в PossessableName значение Actor->GetActorLabel()
4854         Вызывает Possessable->SetName(PossessableName)
4856     Вызывает Possessable->SetPossessedObjectClass(ObjectClass)
4860 Вызывает InSequencer->RestorePreAnimatedState()
4862 Вызывает InSequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1093905"></a>

## FSequencerUtilities::ReplaceBindingWithActors

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4865 · function

```
void FSequencerUtilities::ReplaceBindingWithActors(TSharedRef<ISequencer> Sequencer,const TArray<AActor * > & Actors,const FMovieSceneBindingProxy & ObjectBinding)
```

AST · строки 4865–4894

```
4867 Объявляет — FScopedTransaction ReplaceBindingWithActors(LOCTEXT("ReplaceBindingWithActors", "Replace Binding with Actors"));
4869 Объявляет — FGuid Guid = ObjectBinding.BindingID;
4870 Объявляет — TArray<AActor*> ExistingActors;
4871 Перебор — for (TWeakObjectPtr<> Ptr : Sequencer->FindObjectsInCurrentSequence(Guid))
4873   Если (AActor* Actor = Cast<AActor>(Ptr.Get()))
4875     Если (!Actors.Contains(Actor))
4877       Вызывает ExistingActors.Add(Actor)
4882 Вызывает RemoveActorsFromBinding(Sequencer, ExistingActors, ObjectBinding)
4884 Объявляет — TArray<AActor*> NewActors;
4885 Перебор — for (AActor* NewActor : Actors)
4887   Если (!ExistingActors.Contains(NewActor))
4889     Вызывает NewActors.Add(NewActor)
4893 Вызывает AddActorsToBinding(Sequencer, NewActors, ObjectBinding)
```

<a id="sym-1093906"></a>

## FSequencerUtilities::RemoveActorsFromBinding

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4896 · function

```
void FSequencerUtilities::RemoveActorsFromBinding(TSharedRef<ISequencer> Sequencer,const TArray<AActor * > & Actors,const FMovieSceneBindingProxy & ObjectBinding)
```

AST · строки 4896–4976

```
4898 Если (!Actors.Num())
4900   Завершает вызов без значения
4903 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
4904 Если (!Sequence)
4906   Завершает вызов без значения
4909 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
4910 Если (!MovieScene)
4912   Завершает вызов без значения
4915 Объявляет — UClass* ActorClass = nullptr;
4916 Объявляет — int32 NumRuntimeObjects = 0;
4918 Объявляет — FGuid Guid = ObjectBinding.BindingID;
4919 Перебор — for (TWeakObjectPtr<> Ptr : Sequencer->FindObjectsInCurrentSequence(Guid))
4921   Если (const AActor* Actor = Cast<AActor>(Ptr.Get()))
4923     Записывает в ActorClass значение Actor->GetClass()
4924     Операция — ++NumRuntimeObjects
4928 Объявляет — FScopedTransaction RemoveSelectedFromBinding(LOCTEXT("RemoveSelectedFromBinding", "Remove Selected from Binding"));
4930 Объявляет — TArray<UObject*> ObjectsToRemove;
4931 Перебор — for (AActor* ActorToRemove : Actors)
4934   Перебор — for (UActorComponent* Component : TInlineComponentArray<UActorComponent*>(ActorToRemove))
4936     Если (Component)
4938       Вызывает Sequencer->PreAnimatedState.RestorePreAnimatedState(*Component)
4943   Вызывает Sequencer->PreAnimatedState.RestorePreAnimatedState(*ActorToRemove)
4945   Вызывает ActorToRemove->Modify()
4947   Вызывает ObjectsToRemove.Add(ActorToRemove)
4950 Вызывает Sequence->Modify()
4951 Вызывает MovieScene->Modify()
4954 Вызывает Sequence->UnbindObjects(Guid, ObjectsToRemove, Sequencer->GetPlaybackContext())
4957 Если (NumRuntimeObjects - ObjectsToRemove.Num() > 0)
4959   Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(Guid);
4960   Если (Possessable && ActorClass != nullptr)
4962     Если (NumRuntimeObjects - ObjectsToRemove.Num() > 1)
4964       Объявляет — FString NewLabel = ActorClass->GetName() + FString::Printf(TEXT(" (%d)"), NumRuntimeObjects - ObjectsToRemove.Num());
4966       Вызывает Possessable->SetName(NewLabel)
4968     Иначе
4968       Если (ObjectsToRemove.Num() > 0 && Actors.Num() > 0)
4970         Вызывает Possessable->SetName(Actors[0]->GetActorLabel())
4975 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1093907"></a>

## FSequencerUtilities::RemoveAllBindings

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 4978 · function

```
void FSequencerUtilities::RemoveAllBindings(TSharedRef<ISequencer> Sequencer,const FMovieSceneBindingProxy & ObjectBinding)
```

AST · строки 4978–4998

```
4980 Объявляет — UMovieSceneSequence* Sequence = ObjectBinding.Sequence;
4981 Объявляет — UMovieScene* MovieScene = ObjectBinding.GetMovieScene();
4982 Если (!Sequence || !MovieScene)
4984   Завершает вызов без значения
4987 Объявляет — FScopedTransaction RemoveAllBindings(LOCTEXT("RemoveAllBindings", "Remove All Bound Objects"));
4989 Вызывает Sequence->Modify()
4990 Вызывает MovieScene->Modify()
4992 Объявляет — FGuid Guid = ObjectBinding.BindingID;
4993 Вызывает Sequence->UnbindPossessableObjects(Guid)
4995 Вызывает Sequencer->RestorePreAnimatedState()
4997 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1093908"></a>

## FSequencerUtilities::RemoveInvalidBindings

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5000 · function

```
void FSequencerUtilities::RemoveInvalidBindings(TSharedRef<ISequencer> Sequencer,const FMovieSceneBindingProxy & ObjectBinding)
```

AST · строки 5000–5048

```
5002 Объявляет — UMovieSceneSequence* Sequence = ObjectBinding.Sequence;
5003 Объявляет — UMovieScene* MovieScene = ObjectBinding.GetMovieScene();
5004 Если (!Sequence || !MovieScene)
5006   Завершает вызов без значения
5009 Объявляет — FScopedTransaction RemoveInvalidBindings(LOCTEXT("RemoveMissing", "Remove Missing Objects"));
5011 Вызывает Sequence->Modify()
5012 Вызывает MovieScene->Modify()
5014 Объявляет — FGuid Guid = ObjectBinding.BindingID;
5015 Вызывает Sequence->UnbindInvalidObjects(Guid, Sequencer->GetPlaybackContext())
5018 Объявляет — UClass* ActorClass = nullptr;
5020 Объявляет — TArray<AActor*> ValidActors;
5021 Перебор — for (TWeakObjectPtr<> Ptr : Sequencer->FindObjectsInCurrentSequence(Guid))
5023   Если (AActor* Actor = Cast<AActor>(Ptr.Get()))
5025     Записывает в ActorClass значение Actor->GetClass()
5026     Вызывает ValidActors.Add(Actor)
5030 Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(Guid);
5031 Если (Possessable && ActorClass != nullptr && ValidActors.Num() != 0)
5033   Если (ValidActors.Num() > 1)
5035     Объявляет — FString NewLabel = ActorClass->GetName() + FString::Printf(TEXT(" (%d)"), ValidActors.Num());
5037     Вызывает Possessable->SetName(NewLabel)
5039   Иначе
5041     Вызывает Possessable->SetName(ValidActors[0]->GetActorLabel())
5045 Вызывает Sequencer->RestorePreAnimatedState()
5047 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1093909"></a>

## CalculateFramesPerGuid

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5058 · function

```
void CalculateFramesPerGuid(TSharedRef<ISequencer> Sequencer,const FBakingAnimationKeySettings & InSettings,TMap<FGuid,FBakeData> & OutBakeDataMap,TSortedMap<FFrameNumber,FFrameNumber> & OutFrameMap)
```

AST · строки 5058–5104

```
5060 Вызывает OutFrameMap.Reset()
5061 Объявляет — TArray<FFrameNumber> Frames;
5063 Вызывает MovieSceneToolHelpers::CalculateFramesBetween(Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene(), InSettings.StartFrame, InSettings.EndFrame, InSettings.FrameIncrement, Frames)
5064 Если (InSettings.BakingKeySettings == EBakingKeySettings::AllFrames)
5066   Перебор — for (FFrameNumber& Frame : Frames)
5068     Вызывает OutFrameMap.Add(Frame, Frame)
5070   Перебор — for (TPair<FGuid, FBakeData>& BakeData : OutBakeDataMap)
5072     Вызывает BakeData.Value.KeyTimes.Reset()
5073     Записывает в BakeData.Value.KeyTimes значение OutFrameMap
5076 Иначе
5078   Перебор — for (TPair<FGuid, FBakeData>& BakeData : OutBakeDataMap)
5080     Объявляет — FActorForWorldTransforms ActorForWorldTransforms;
5081     Объявляет — FGuid Guid = BakeData.Key;
5083     Перебор — for (TWeakObjectPtr<> RuntimeObject : Sequencer->FindObjectsInCurrentSequence(Guid))
5085       Объявляет — UActorComponent* ActorComponent = nullptr;
5086       Объявляет — AActor* Actor = Cast<AActor>(RuntimeObject.Get());
5087       Если (!Actor)
5089         Записывает в ActorComponent значение Cast<UActorComponent>(RuntimeObject.Get())
5090         Если (ActorComponent)
5092           Записывает в Actor значение ActorComponent->GetOwner()
5095       Записывает в ActorForWorldTransforms.Actor значение Actor
5096       Записывает в ActorForWorldTransforms.Component значение Cast<USceneComponent>(ActorComponent)
5097       Вызывает BakeData.Value.KeyTimes.Reset()
5098       Вызывает MovieSceneToolHelpers::GetActorsAndParentsKeyFrames(&Sequencer.Get(), ActorForWorldTransforms, InSettings.StartFrame, InSettings.EndFrame, BakeData.Value.KeyTimes)
5100       Вызывает OutFrameMap.Append(BakeData.Value.KeyTimes)
```

<a id="sym-1093910"></a>

## FSequencerUtilities::BakeTransform

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5106 · function

```
bool FSequencerUtilities::BakeTransform(TSharedRef<ISequencer> Sequencer,const TArray<FMovieSceneBindingProxy> & ObjectBindings,const FBakingAnimationKeySettings & InSettings)
```

AST · строки 5106–5493

```
5108 Объявляет — UMovieScene* FocusedMovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
5109 Если (!FocusedMovieScene)
5111   Вызывает UE_LOGF(LogSequencer, Warning, "Bake Transform failed.")
5112   Возвращает false
5115 Если (FocusedMovieScene->IsReadOnly())
5117   Вызывает UE_LOGF(LogSequencer, Warning, "Bake Transform failed.")
5118   Вызывает FSequencerUtilities::ShowReadOnlyError()
5119   Возвращает false
5122 Если (ObjectBindings.Num() == 0)
5124   Вызывает UE_LOGF(LogSequencer, Warning, "Bake Transform failed.")
5125   Возвращает false
5128 Объявляет — FScopedTransaction BakeTransform(LOCTEXT("BakeTransform", "Bake Transform"));
5130 Вызывает FocusedMovieScene->Modify()
5132 Объявляет — FQualifiedFrameTime ResetTime = Sequencer->GetLocalTime();
5134 Объявляет — FFrameRate TickResolution = FocusedMovieScene->GetTickResolution();
5135 Объявляет — FFrameRate DisplayRate = FocusedMovieScene->GetDisplayRate();
5137 Объявляет — TSortedMap<FFrameNumber, FFrameNumber> TotalFrameMap;
5138 Объявляет — TMap<FGuid, FBakeData> BakeDataMap;
5139 Перебор — for (const FMovieSceneBindingProxy& ObjectBinding : ObjectBindings)
5141   Вызывает BakeDataMap.Add(ObjectBinding.BindingID)
5143 Вызывает CalculateFramesPerGuid(Sequencer, InSettings, BakeDataMap, TotalFrameMap)
5145 Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = Sequencer->GetFocusedMovieSceneSequenceTransform().Inverse();
5147 Объявляет — TArray<FFrameNumber> AllFrames;
5148 Вызывает TotalFrameMap.GenerateKeyArray(AllFrames)
5150 Объявляет — UWorld* PlaybackContext = Sequencer->GetPlaybackContext()->GetWorld();
5151 Вызывает ensure(PlaybackContext)
5152 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(PlaybackContext);
5154 Объявляет — TArray<FFrameNumber> RemappedTimes;
5155 Перебор — for (FFrameNumber KeyTime : AllFrames)
5157   Объявляет — TOptional<FFrameTime> NewGlobalTime = LocalToRootTransform.TryTransformTime(KeyTime);
5158   Если (!NewGlobalTime)
5160     Переходит к следующей итерации — continue;
5163   Вызывает Sequencer->SetGlobalTime(NewGlobalTime.GetValue())
5164   Вызывает Controller.EvaluateAllConstraints()
5166   Если (InSettings.bTimeWarp)
5168     Объявляет — FQualifiedFrameTime RemappedTime = Sequencer->GetUnwarpedLocalTime();
5169     Вызывает RemappedTimes.Add(RemappedTime.Time.FrameNumber)
5171   Иначе
5173     Вызывает RemappedTimes.Add(KeyTime)
5176   Перебор — for (const FMovieSceneBindingProxy& ObjectBinding : ObjectBindings)
5178     Объявляет — FGuid Guid = ObjectBinding.BindingID;
5180     Перебор — for (TWeakObjectPtr<> RuntimeObject : Sequencer->FindObjectsInCurrentSequence(Guid))
5182       Объявляет — const FFrameNumber* Number = BakeDataMap[Guid].KeyTimes.FindKey(KeyTime);
5183       Если (Number == nullptr)
5185         Переходит к следующей итерации — continue;
5187       Объявляет — AActor* Actor = Cast<AActor>(RuntimeObject.Get());
5188       Если (!Actor)
5190         Объявляет — UActorComponent* ActorComponent = Cast<UActorComponent>(RuntimeObject.Get());
5191         Если (ActorComponent)
5193           Записывает в Actor значение ActorComponent->GetOwner()
5197       Если (!Actor)
5199         Переходит к следующей итерации — continue;
5202       Объявляет — UCameraComponent* CameraComponent = MovieSceneHelpers::CameraComponentFromRuntimeObject(RuntimeObject.Get());
5205       Объявляет — USceneComponent* Parent = nullptr;
5206       Если (CameraComponent)
5208         Записывает в Parent значение CameraComponent->GetAttachParent()
5210       Иначе
5210         Если (Actor->GetRootComponent())
5212           Записывает в Parent значение Actor->GetRootComponent()->GetAttachParent()
5216       Цикл с условием — while (Parent && Parent->GetOwner())
5218         Вызывает Parent->GetOwner()->Tick(0.03f)
5219         Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Parent))
5221           Вызывает SkeletalMeshComponent->TickAnimation(0.f, false)
5223           Вызывает SkeletalMeshComponent->RefreshBoneTransforms()
5224           Вызывает SkeletalMeshComponent->RefreshFollowerComponents()
5225           Вызывает SkeletalMeshComponent->UpdateComponentToWorld()
5226           Вызывает SkeletalMeshComponent->FinalizeBoneTransform()
5227           Вызывает SkeletalMeshComponent->MarkRenderTransformDirty()
5228           Вызывает SkeletalMeshComponent->MarkRenderDynamicDataDirty()
5230         Записывает в Parent значение Parent->GetAttachParent()
5233       Если (CameraComponent)
5235         Объявляет — FTransform AdditiveOffset;
5236         Объявляет — float AdditiveFOVOffset;
5237         Вызывает CameraComponent->GetAdditiveOffset(AdditiveOffset, AdditiveFOVOffset)
5239         Объявляет — FTransform Transform(Actor->GetActorRotation(), Actor->GetActorLocation());
5240         Объявляет — FTransform TransformWithAdditiveOffset = AdditiveOffset * Transform;
5241         Объявляет — FVector LocalTranslation = TransformWithAdditiveOffset.GetTranslation();
5242         Объявляет — FRotator LocalRotation = TransformWithAdditiveOffset.GetRotation().Rotator();
5244         Вызывает BakeDataMap[Guid].Locations.Add(LocalTranslation)
5245         Вызывает BakeDataMap[Guid].Rotations.Add(LocalRotation)
5246         Вызывает BakeDataMap[Guid].Scales.Add(FVector::OneVector)
5248       Иначе
5250         Вызывает BakeDataMap[Guid].Locations.Add(Actor->GetActorLocation())
5251         Вызывает BakeDataMap[Guid].Rotations.Add(Actor->GetActorRotation())
5252         Вызывает BakeDataMap[Guid].Scales.Add(Actor->GetActorScale())
5259 Объявляет — const bool bDisableSectionsAfterBaking = Sequencer->GetSequencerSettings()->GetDisableSectionsAfterBaking();
5261 Перебор — for (TPair<FGuid, FBakeData>& BakeData : BakeDataMap)
5263   Объявляет — FGuid Guid = BakeData.Key;
5264   Объявляет — TArray<FFrameNumber> KeyTimes = RemappedTimes;
5267   Объявляет — AActor* AttachParentActor = nullptr;
5268   Перебор — for (UMovieSceneTrack* Track : FocusedMovieScene->FindTracks(UMovieScene3DConstraintTrack::StaticClass(), Guid))
5270     Если (UMovieScene3DConstraintTrack* ConstraintTrack = Cast<UMovieScene3DConstraintTrack>(Track))
5272       Перебор — for (UMovieSceneSection* ConstraintSection : ConstraintTrack->GetAllSections())
5274         Объявляет — FMovieSceneObjectBindingID ConstraintBindingID = (Cast<UMovieScene3DConstraintSection>(ConstraintSection))->GetConstraintBindingID();
5275         Если (auto BoundObjectsView = ConstraintBindingID.ResolveBoundObjects(Sequencer->GetFocusedTemplateID(), *Sequencer); BoundObjectsView.Num() > 0)
5277           Объявляет — TWeakObjectPtr<> ParentObject = BoundObjectsView[0];
5278           Записывает в AttachParentActor значение Cast<AActor>(ParentObject.Get())
5282       Если (bDisableSectionsAfterBaking)
5284         Вызывает MovieSceneHelpers::DisableTrack(ConstraintTrack)
5286       Иначе
5288         Вызывает FocusedMovieScene->RemoveTrack(*ConstraintTrack)
5294   Перебор — for (UMovieSceneTrack* Track : FocusedMovieScene->FindTracks(UMovieScene3DTransformTrack::StaticClass(), Guid))
5296     Если (UMovieScene3DTransformTrack* TransformTrack = Cast<UMovieScene3DTransformTrack>(Track))
5298       Если (bDisableSectionsAfterBaking)
5300         Вызывает MovieSceneHelpers::DisableTrack(TransformTrack)
5302       Иначе
5304         Вызывает FocusedMovieScene->RemoveTrack(*TransformTrack)
5310   Перебор — for (UMovieSceneTrack* Track : FocusedMovieScene->FindTracks(UMovieSceneCameraShakeTrack::StaticClass(), Guid))
5312     Если (UMovieSceneCameraShakeTrack* CameraShakeTrack = Cast<UMovieSceneCameraShakeTrack>(Track))
5314       Если (bDisableSectionsAfterBaking)
5316         Вызывает MovieSceneHelpers::DisableTrack(CameraShakeTrack)
5318       Иначе
5320         Вызывает FocusedMovieScene->RemoveTrack(*CameraShakeTrack)
5326   Вызывает Sequencer->SetLocalTimeDirectly(ResetTime.Time)
5327   Вызывает Sequencer->ForceEvaluate()
5329   Объявляет — FVector DefaultLocation = FVector::ZeroVector;
5330   Объявляет — FVector DefaultRotation = FVector::ZeroVector;
5331   Объявляет — FVector DefaultScale = FVector::OneVector;
5333   Перебор — for (TWeakObjectPtr<> RuntimeObject : Sequencer->FindObjectsInCurrentSequence(Guid))
5335     Объявляет — AActor* Actor = Cast<AActor>(RuntimeObject.Get());
5336     Если (!Actor)
5338       Объявляет — UActorComponent* ActorComponent = Cast<UActorComponent>(RuntimeObject.Get());
5339       Если (ActorComponent)
5341         Записывает в Actor значение ActorComponent->GetOwner()
5345     Если (!Actor)
5347       Переходит к следующей итерации — continue;
5350     Записывает в DefaultLocation значение Actor->GetActorLocation()
5351     Записывает в DefaultRotation значение Actor->GetActorRotation().Euler()
5352     Записывает в DefaultScale значение Actor->GetActorScale()
5355     Вызывает Actor->DetachFromActor(FDetachmentTransformRules::KeepRelativeTransform)
5359   Объявляет — UMovieScene3DTransformTrack* TransformTrack = Cast<UMovieScene3DTransformTrack>(FocusedMovieScene->AddTrack(UMovieScene3DTransformTrack::StaticClass(), Guid));
5361   Если (TransformTrack)
5363     Объявляет — UMovieScene3DTransformSection* TransformSection = CastChecked<UMovieScene3DTransformSection>(TransformTrack->CreateNewSection());
5364     Вызывает TransformTrack->AddSection(*TransformSection)
5366     Вызывает TransformSection->SetRange(TRange<FFrameNumber>::All())
5368     Объявляет — TArrayView<FMovieSceneDoubleChannel*> DoubleChannels = TransformSection->GetChannelProxy().GetChannels<FMovieSceneDoubleChannel>();
5369     Вызывает DoubleChannels[0]->SetDefault(DefaultLocation.X)
5370     Вызывает DoubleChannels[1]->SetDefault(DefaultLocation.Y)
5371     Вызывает DoubleChannels[2]->SetDefault(DefaultLocation.Z)
5372     Вызывает DoubleChannels[3]->SetDefault(DefaultRotation.X)
5373     Вызывает DoubleChannels[4]->SetDefault(DefaultRotation.Y)
5374     Вызывает DoubleChannels[5]->SetDefault(DefaultRotation.Z)
5375     Вызывает DoubleChannels[6]->SetDefault(DefaultScale.X)
5376     Вызывает DoubleChannels[7]->SetDefault(DefaultScale.Y)
5377     Вызывает DoubleChannels[8]->SetDefault(DefaultScale.Z)
5379     Объявляет — TArray<FVector> LocalTranslations, LocalRotations, LocalScales;
5380     Вызывает LocalTranslations.SetNum(KeyTimes.Num())
5381     Вызывает LocalRotations.SetNum(KeyTimes.Num())
5382     Вызывает LocalScales.SetNum(KeyTimes.Num())
5384     Цикл — for (int32 Counter = 0; Counter < KeyTimes.Num(); ++Counter)
5386       Объявляет — FVector LocalTranslation = DefaultLocation;
5387       Объявляет — FVector LocalScale = DefaultScale;
5388       Объявляет — FRotator LocalRotation = DefaultRotation.Rotation();
5390       Если (Counter < BakeData.Value.Locations.Num())
5392         Записывает в LocalTranslation значение BakeData.Value.Locations[Counter]
5394       Если (Counter < BakeData.Value.Rotations.Num())
5396         Записывает в LocalRotation значение BakeData.Value.Rotations[Counter]
5398       Если (Counter < BakeData.Value.Scales.Num())
5400         Записывает в LocalScale значение BakeData.Value.Scales[Counter]
5403       Объявляет — FTransform LocalTransform(LocalRotation, LocalTranslation, LocalScale);
5404       Записывает в LocalTranslations[Counter] значение LocalTransform.GetTranslation()
5405       Записывает в LocalRotations[Counter] значение LocalTransform.GetRotation().Euler()
5406       Записывает в LocalScales[Counter] значение LocalTransform.GetScale3D()
5410     Цикл — for (int32 Counter = 0; Counter < LocalRotations.Num() - 1; ++Counter)
5412       Вызывает FMath::WindRelativeAnglesDegrees(LocalRotations[Counter].X, LocalRotations[Counter + 1].X)
5413       Вызывает FMath::WindRelativeAnglesDegrees(LocalRotations[Counter].Y, LocalRotations[Counter + 1].Y)
5414       Вызывает FMath::WindRelativeAnglesDegrees(LocalRotations[Counter].Z, LocalRotations[Counter + 1].Z)
5416     Если (InSettings.BakingKeySettings == EBakingKeySettings::KeysOnly)
5418       Объявляет — const EMovieSceneKeyInterpolation KeyInterpolation = Sequencer->GetSequencerSettings()->GetKeyInterpolation();
5420       Цикл — for (int32 Counter = 0; Counter < KeyTimes.Num(); ++Counter)
5422         Объявляет — int ChannelIndex = 0;
5423         Объявляет — FFrameNumber KeyTime = KeyTimes[Counter];
5425         Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = DoubleChannels[ChannelIndex++]->GetData();
5426         Вызывает MovieSceneToolHelpers::SetOrAddKey(ChannelData, KeyTime, LocalTranslations[Counter].X)
5429         Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = DoubleChannels[ChannelIndex++]->GetData();
5430         Вызывает MovieSceneToolHelpers::SetOrAddKey(ChannelData, KeyTime, LocalTranslations[Counter].Y)
5433         Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = DoubleChannels[ChannelIndex++]->GetData();
5434         Вызывает MovieSceneToolHelpers::SetOrAddKey(ChannelData, KeyTime, LocalTranslations[Counter].Z)
5437         Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = DoubleChannels[ChannelIndex++]->GetData();
5438         Вызывает MovieSceneToolHelpers::SetOrAddKey(ChannelData, KeyTime, LocalRotations[Counter].X)
5441         Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = DoubleChannels[ChannelIndex++]->GetData();
5442         Вызывает MovieSceneToolHelpers::SetOrAddKey(ChannelData, KeyTime, LocalRotations[Counter].Y)
5446         Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = DoubleChannels[ChannelIndex++]->GetData();
5447         Вызывает MovieSceneToolHelpers::SetOrAddKey(ChannelData, KeyTime, LocalRotations[Counter].Z)
5450         Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = DoubleChannels[ChannelIndex++]->GetData();
5451         Вызывает MovieSceneToolHelpers::SetOrAddKey(ChannelData, KeyTime, LocalScales[Counter].X)
5454         Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = DoubleChannels[ChannelIndex++]->GetData();
5455         Вызывает MovieSceneToolHelpers::SetOrAddKey(ChannelData, KeyTime, LocalScales[Counter].Y)
5458         Объявляет — TMovieSceneChannelData<FMovieSceneDoubleValue> ChannelData = DoubleChannels[ChannelIndex++]->GetData();
5459         Вызывает MovieSceneToolHelpers::SetOrAddKey(ChannelData, KeyTime, LocalScales[Counter].Z)
5463     Иначе
5465       Цикл — for (int32 Counter = 0; Counter < KeyTimes.Num(); ++Counter)
5467         Объявляет — FFrameNumber KeyTime = KeyTimes[Counter];
5468         Вызывает DoubleChannels[0]->AddLinearKey(KeyTime, LocalTranslations[Counter].X)
5469         Вызывает DoubleChannels[1]->AddLinearKey(KeyTime, LocalTranslations[Counter].Y)
5470         Вызывает DoubleChannels[2]->AddLinearKey(KeyTime, LocalTranslations[Counter].Z)
5471         Вызывает DoubleChannels[3]->AddLinearKey(KeyTime, LocalRotations[Counter].X)
5472         Вызывает DoubleChannels[4]->AddLinearKey(KeyTime, LocalRotations[Counter].Y)
5473         Вызывает DoubleChannels[5]->AddLinearKey(KeyTime, LocalRotations[Counter].Z)
5474         Вызывает DoubleChannels[6]->AddLinearKey(KeyTime, LocalScales[Counter].X)
5475         Вызывает DoubleChannels[7]->AddLinearKey(KeyTime, LocalScales[Counter].Y)
5476         Вызывает DoubleChannels[8]->AddLinearKey(KeyTime, LocalScales[Counter].Z)
5478       Если (InSettings.bReduceKeys == true)
5480         Объявляет — FKeyDataOptimizationParams Param;
5481         Записывает в Param.bAutoSetInterpolation значение true
5482         Записывает в Param.Tolerance значение InSettings.Tolerance
5483         Объявляет — TRange<FFrameNumber> Range(InSettings.StartFrame, InSettings.EndFrame);
5484         Записывает в Param.Range значение Range
5485         Вызывает MovieSceneToolHelpers::OptimizeSection(Param, TransformSection)
5491 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
5492 Возвращает true
```

<a id="sym-1093911"></a>

## FSequencerUtilities::ShowReadOnlyError

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5495 · function

```
void FSequencerUtilities::ShowReadOnlyError()
```

AST · строки 5495–5500

```
5497 Объявляет — FNotificationInfo Info(LOCTEXT("SequenceReadOnly", "Sequence is read only."));
5498 Записывает в Info.ExpireDuration значение 5.0f
5499 Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-1093912"></a>

## FSequencerUtilities::ShowSpawnableNotAllowedError

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5502 · function

```
void FSequencerUtilities::ShowSpawnableNotAllowedError()
```

AST · строки 5502–5507

```
5504 Объявляет — FNotificationInfo Info(LOCTEXT("SequenceSpawnableNotAllowed", "Spawnable object is not allowed for Sequence."));
5505 Записывает в Info.ExpireDuration значение 5.0f
5506 Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-1093913"></a>

## FSequencerUtilities::SaveCurrentMovieSceneAs

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5509 · function

```
void FSequencerUtilities::SaveCurrentMovieSceneAs(TSharedRef<ISequencer> Sequencer)
```

AST · строки 5509–5512

```
5511 Вызывает StaticCastSharedPtr<FSequencer>(Sequencer.ToSharedPtr())->SaveCurrentMovieSceneAs()
```

<a id="sym-1093914"></a>

## FSequencerUtilities::SynchronizeExternalSelectionWithSequencerSelection

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5514 · function

```
void FSequencerUtilities::SynchronizeExternalSelectionWithSequencerSelection(TSharedRef<ISequencer> Sequencer)
```

AST · строки 5514–5517

```
5516 Вызывает StaticCastSharedPtr<FSequencer>(Sequencer.ToSharedPtr())->SynchronizeExternalSelectionWithSequencerSelection()
```

<a id="sym-1093915"></a>

## FSequencerUtilities::GetTimeBounds

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5519 · function

```
TRange<FFrameNumber> FSequencerUtilities::GetTimeBounds(TSharedRef<ISequencer> Sequencer)
```

AST · строки 5519–5522

```
5521 Возвращает StaticCastSharedPtr<FSequencer>(Sequencer.ToSharedPtr())->GetTimeBounds()
```

<a id="sym-1093916"></a>

## FSequencerUtilities::AddChangeClassMenu

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5524 · function

```
void FSequencerUtilities::AddChangeClassMenu(FMenuBuilder & MenuBuilder,TSharedRef<ISequencer> Sequencer,const TArray<FSequencerChangeBindingInfo> & Bindings,TFunction<void ()> OnBindingChanged)
```

AST · строки 5524–5606

```
5526 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
5527 Если (!Sequence)
5529   Завершает вызов без значения
5531 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
5533 Объявляет — FClassViewerInitializationOptions Options;
5534 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
5535 Записывает в Options.bIsPlaceableOnly значение true
5537 Перебор — for (const FSequencerChangeBindingInfo& Binding : Bindings)
5539   Объявляет — FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(Binding.BindingID);
5540   Если (Spawnable)
5542     Записывает в Options.bIsActorsOnly значение true
5544   Иначе
5544     Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
5546       Объявляет — TArrayView<const FMovieSceneBindingReference> BindingReferencesList = BindingReferences->GetReferences(Binding.BindingID);
5547       Если (BindingReferencesList.IsValidIndex(Binding.BindingIndex) && BindingReferencesList[Binding.BindingIndex].CustomBinding && BindingReferencesList[Binding.BindingIndex].CustomBinding->WillSpawnObject(Sequencer->GetSharedPlaybackState()))
5550         Операция — class FCustomBindingClassFilter : public IClassViewerFilter { public: bool IsClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const UClass* InClass, TSharedRef< FClassViewerFilterFuncs > InFilterFuncs) override { return CustomBinding && InClass && CustomBinding->SupportsBindingCreationFromObject(InClass->GetDefaultObject()); } virtual bool IsUnloadedClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const TSharedRef< const IUnloadedBlueprintData > InClass, TSharedRef< FClassViewerFilterFuncs > InFilterFuncs) override { if (const UClass* ClassWithin = InClass->GetClassWithin()) { return IsClassAllowed(InInitOptions, ClassWithin, InFilterFuncs); } return false; } TObjectPtr<UMovieSceneCustomBinding> CustomBinding; }
5570         Объявляет — TSharedRef<FCustomBindingClassFilter> ClassFilter = MakeShared<FCustomBindingClassFilter>();
5571         Записывает в ClassFilter->CustomBinding значение BindingReferencesList[0].CustomBinding
5572         Вызывает Options.ClassFilters.Add(ClassFilter)
5574       Иначе
5576         Завершает вызов без значения
5579     Иначе
5581       Завершает вызов без значения
5584   Объявляет — const UClass* ClassForObjectBinding = MovieSceneHelpers::GetBoundObjectClass(Sequence, Binding.BindingID, Binding.BindingIndex);
5585   Если (ClassForObjectBinding)
5587     Записывает в Options.ViewerTitleString значение FText::FromString(TEXT("Change from: ") + ClassForObjectBinding->GetFName().ToString())
5589   Иначе
5591     Записывает в Options.ViewerTitleString значение FText::FromString(TEXT("Change from: (empty)"))
5595 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
5597 Вызывает MenuBuilder.AddWidget( SNew(SBox) .MinDesiredWidth(300.0f) .MaxDesiredHeight(400.0f) [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateLambda([Sequencer, Bindings, OnBindingChanged](UClass* Class) { FSequencerUtilities::HandleTemplateActorClassPicked(Class, Sequencer, Bindings, OnBindingChanged); })) ], FText(), true, false )
```

<a id="sym-1093917"></a>

## FSequencerUtilities::AddChangeClassMenu::FCustomBindingClassFilter::IsClassAllowed

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5553 · function

```
bool FSequencerUtilities::AddChangeClassMenu::FCustomBindingClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 5553–5556

```
5555 Возвращает CustomBinding && InClass && CustomBinding->SupportsBindingCreationFromObject(InClass->GetDefaultObject())
```

<a id="sym-1093918"></a>

## FSequencerUtilities::AddChangeClassMenu::FCustomBindingClassFilter::IsUnloadedClassAllowed

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5558 · function

```
bool FSequencerUtilities::AddChangeClassMenu::FCustomBindingClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 5558–5565

```
5560 Если (const UClass* ClassWithin = InClass->GetClassWithin())
5562   Возвращает IsClassAllowed(InInitOptions, ClassWithin, InFilterFuncs)
5564 Возвращает false
```

<a id="sym-1093919"></a>

## FSequencerUtilities::AddChangeClassMenu::__anon28fb10f71b02

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5602 · function

```
FSequencerUtilities::AddChangeClassMenu::__anon28fb10f71b02(UClass* Class)
```

Лямбда AST · строки 5602–5602

```
5602 Захват лямбды — [Sequencer, Bindings, OnBindingChanged]
5602 Вызывает FSequencerUtilities::HandleTemplateActorClassPicked(Class, Sequencer, Bindings, OnBindingChanged)
```

<a id="sym-1093920"></a>

## UpdatePossessedClasses

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5608 · function

```
void UpdatePossessedClasses(UMovieScene * MovieScene,FMovieSceneSequenceIDRef SequenceID,const FMovieSceneSequenceHierarchy * Hierarchy,FGuid ObjectBindingID,UClass * ChosenClass)
```

AST · строки 5608–5640

```
5610 Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
5612   Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
5613   Объявляет — const bool bIsSelf = Possessable.GetGuid() == ObjectBindingID;
5614   Объявляет — const bool bTracksSpawnable = Possessable.GetSpawnableObjectBindingID().GetGuid() == ObjectBindingID;
5615   Если ((bIsSelf || bTracksSpawnable) && Possessable.GetPossessedObjectClass() != ChosenClass)
5617     Вызывает MovieScene->Modify()
5619     Вызывает Possessable.SetPossessedObjectClass(ChosenClass)
5623 Если (const FMovieSceneSequenceHierarchyNode* Node = Hierarchy->FindNode(SequenceID))
5625   Перебор — for (FMovieSceneSequenceIDRef ChildID : Node->Children)
5627     Объявляет — const FMovieSceneSubSequenceData* SubData = Hierarchy->FindSubData(ChildID);
5628     Если (SubData)
5630       Объявляет — UMovieSceneSequence* SubSequence = SubData->GetSequence();
5631       Объявляет — UMovieScene* SubMovieScene = SubSequence ? SubSequence->GetMovieScene() : nullptr;
5633       Если (SubMovieScene)
5635         Вызывает UpdatePossessedClasses(SubMovieScene, ChildID, Hierarchy, ObjectBindingID, ChosenClass)
```

<a id="sym-1093921"></a>

## FSequencerUtilities::HandleTemplateActorClassPicked

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5642 · function

```
void FSequencerUtilities::HandleTemplateActorClassPicked(UClass * ChosenClass,TSharedRef<ISequencer> Sequencer,const TArray<FSequencerChangeBindingInfo> & Bindings,TFunction<void ()> OnBindingChanged)
```

AST · строки 5642–5671

```
5644 Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
5646 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeClass", "Change Class"));
5648 Вызывает MovieScene->Modify()
5650 Объявляет — TValueOrError<FNewSpawnable, FText> Result = Sequencer->GetSpawnRegister().CreateNewSpawnableType(*ChosenClass, *MovieScene, nullptr);
5651 Если (Result.IsValid())
5653   Объявляет — FMovieSceneRootEvaluationTemplateInstance& RootInstance = Sequencer->GetEvaluationTemplate();
5654   Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = RootInstance.GetCompiledDataManager()->FindHierarchy(RootInstance.GetCompiledDataID());
5656   Перебор — for (const FSequencerChangeBindingInfo& Binding : Bindings)
5658     Вызывает UpdatePossessedClasses(Sequencer->GetRootMovieSceneSequence()->GetMovieScene(), MovieSceneSequenceID::Root, Hierarchy, Binding.BindingID, ChosenClass)
5660     Вызывает MovieSceneHelpers::SetObjectTemplate(Sequencer->GetFocusedMovieSceneSequence(), Binding.BindingID, Result.GetValue().ObjectTemplate, Sequencer->GetSharedPlaybackState(), Binding.BindingIndex)
5662     Вызывает Sequencer->GetSpawnRegister().DestroySpawnedObject(Binding.BindingID, Sequencer->GetFocusedTemplateID(), Sequencer->GetSharedPlaybackState(), Binding.BindingIndex)
5664   Вызывает Sequencer->ForceEvaluate()
5667 Если (OnBindingChanged)
5669   Вызывает OnBindingChanged()
```

<a id="sym-1093922"></a>

## FSequencerUtilities::CanConvertToPossessable

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5673 · function

```
bool FSequencerUtilities::CanConvertToPossessable(TSharedRef<ISequencer> Sequencer,FGuid BindingGuid,int32 BindingIndex)
```

AST · строки 5673–5695

```
5675 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
5676 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
5677 Если (!MovieScene)
5679   Возвращает false
5682 Если (FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(BindingGuid))
5684   Возвращает true
5686 Иначе
5686   Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
5688     Объявляет — TArrayView<const FMovieSceneBindingReference> BindingReferencesList = BindingReferences->GetReferences(BindingGuid);
5689     Если (BindingReferencesList.IsValidIndex(BindingIndex) && BindingReferencesList[BindingIndex].CustomBinding != nullptr)
5691       Возвращает true
5694 Возвращает false
```

<a id="sym-1093923"></a>

## FSequencerUtilities::CanConvertToCustomBinding

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5697 · function

```
bool FSequencerUtilities::CanConvertToCustomBinding(TSharedRef<ISequencer> Sequencer,FGuid BindingGuid,TSubclassOf<UMovieSceneCustomBinding> CustomBindingType,int32 BindingIndex)
```

AST · строки 5697–5741

```
5699 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
5700 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
5701 Если (!MovieScene)
5703   Возвращает false
5705 Если (FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(BindingGuid))
5707   Если (UObject* CurrentBoundObject = Spawnable->GetObjectTemplate())
5709     Возвращает CustomBindingType && CustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->SupportsBindingCreationFromObject(CurrentBoundObject)
5712 Иначе
5712   Если (FMovieScenePossessable* Possessable = MovieScene->FindPossessable(BindingGuid))
5714     Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
5716       Объявляет — UObject* ResolutionContext = MovieSceneHelpers::GetResolutionContext(Sequence, BindingGuid, Sequencer->GetFocusedTemplateID(), Sequencer->GetSharedPlaybackState());
5718       Объявляет — TArrayView<const FMovieSceneBindingReference> BindingReferencesList = Sequencer->GetFocusedMovieSceneSequence()->GetBindingReferences()->GetReferences(BindingGuid);
5720       Если (const FMovieSceneBindingReference* CurrentBindingReference = BindingReferences->GetReference(BindingGuid, BindingIndex))
5722         Объявляет — UE::UniversalObjectLocator::FResolveParams LocatorResolveParams(ResolutionContext);
5723         Объявляет — FMovieSceneBindingResolveParams BindingResolveParams{ Sequence, BindingGuid, Sequencer->GetFocusedTemplateID(), ResolutionContext };
5724         Объявляет — TArray<UObject*, TInlineAllocator<1>> CurrentBoundObjects;
5725         Вызывает BindingReferences->ResolveSingleBinding(BindingResolveParams, BindingIndex, LocatorResolveParams, Sequencer->GetSharedPlaybackState(), CurrentBoundObjects)
5727         Перебор — for (UObject* CurrentBoundObject : CurrentBoundObjects)
5729           Если (CustomBindingType && (!CurrentBindingReference->CustomBinding || CurrentBindingReference->CustomBinding->GetClass() != CustomBindingType) && CustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->SupportsConversionFromBinding(*CurrentBindingReference, CurrentBoundObject))
5734             Возвращает true
5740 Возвращает false
```

<a id="sym-1093924"></a>

## FSequencerUtilities::GetMovieSceneSequence

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5743 · function

```
UMovieSceneSequence * FSequencerUtilities::GetMovieSceneSequence(TSharedPtr<ISequencer> & InSequencer,const FMovieSceneSequenceID & SequenceID)
```

AST · строки 5743–5751

```
5745 Если (MovieSceneSequenceID::Root != SequenceID)
5747   Объявляет — UMovieSceneSubSection* SubSection = InSequencer->FindSubSection(SequenceID);
5748   Возвращает SubSection ? SubSection->GetSequence() : nullptr
5750 Возвращает InSequencer->GetRootMovieSceneSequence()
```

<a id="sym-1093925"></a>

## FSequencerUtilities::SnapSectionsToTimelineUsingSourceTimecode

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5753 · function

```
void FSequencerUtilities::SnapSectionsToTimelineUsingSourceTimecode(TSharedRef<ISequencer> Sequencer,const TArray<UMovieSceneSection * > & Sections)
```

AST · строки 5753–5807

```
5755 Объявляет — const UMovieScene* FocusedMovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
5756 Если (!FocusedMovieScene)
5758   Завершает вызов без значения
5761 Если (FocusedMovieScene->IsReadOnly())
5763   Вызывает ShowReadOnlyError()
5764   Завершает вызов без значения
5767 Объявляет — FScopedTransaction SnapSectionsToTimelineUsingSourceTimecodeTransaction(LOCTEXT("SnapSectionsToTimelineUsingSourceTimecode_Transaction", "Snap Sections to Timeline using Source Timecode"));
5768 Объявляет — bool bAnythingChanged = false;
5770 Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
5771 Объявляет — const FFrameRate DisplayRate = Sequencer->GetFocusedDisplayRate();
5773 Перебор — for (UMovieSceneSection* Section : Sections)
5775   Если (!Section || !Section->HasStartFrame())
5777     Переходит к следующей итерации — continue;
5780   Объявляет — const FTimecode SectionSourceTimecode = Section->TimecodeSource.Timecode;
5781   Если (SectionSourceTimecode == FTimecode())
5784     Переходит к следующей итерации — continue;
5787   Объявляет — const FFrameNumber SectionSourceStartFrameNumber = SectionSourceTimecode.ToFrameNumber(DisplayRate);
5791   Объявляет — const FFrameNumber SectionOffsetFrames = Section->GetOffsetTime().Get(FFrameTime()).FloorToFrame();
5792   Объявляет — const FFrameNumber TargetFrameNumber = SectionSourceStartFrameNumber + SectionOffsetFrames;
5794   Объявляет — const FFrameNumber SectionCurrentStartFrameNumber = Section->GetInclusiveStartFrame();
5796   Объявляет — const FFrameNumber Delta = -(SectionCurrentStartFrameNumber - ConvertFrameTime(TargetFrameNumber, DisplayRate, TickResolution).GetFrame().Value);
5798   Вызывает Section->MoveSection(Delta)
5800   Обновляет bAnythingChanged операцией |= с (Delta.Value != 0)
5803 Если (bAnythingChanged)
5805   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1093926"></a>

## FSequencerUtilities::SyncSectionsUsingSourceTimecode

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5809 · function

```
void FSequencerUtilities::SyncSectionsUsingSourceTimecode(TSharedRef<ISequencer> Sequencer,const TArray<UMovieSceneSection * > & Sections)
```

AST · строки 5809–5871

```
5811 Объявляет — const UMovieScene* FocusedMovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
5812 Если (!FocusedMovieScene)
5814   Завершает вызов без значения
5817 Если (FocusedMovieScene->IsReadOnly())
5819   Вызывает ShowReadOnlyError()
5820   Завершает вызов без значения
5825 Объявляет — TArray<UMovieSceneSection*> SectionsToSync;
5826 Перебор — for (UMovieSceneSection* Section : Sections)
5828   Если (Section && Section->HasStartFrame())
5830     Вызывает SectionsToSync.Add(Section)
5834 Если (SectionsToSync.Num() < 2)
5836   Завершает вызов без значения
5839 Объявляет — FScopedTransaction SyncSectionsUsingSourceTimecodeTransaction(LOCTEXT("SyncSectionsUsingSourceTimecode_Transaction", "Sync Sections Using Source Timecode"));
5840 Объявляет — bool bAnythingChanged = false;
5842 Объявляет — const FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
5843 Объявляет — const FFrameRate DisplayRate = Sequencer->GetFocusedDisplayRate();
5845 Объявляет — const UMovieSceneSection* FirstSection = SectionsToSync[0];
5846 Объявляет — const FFrameNumber FirstSectionSourceTimecode = FirstSection->TimecodeSource.Timecode.ToFrameNumber(DisplayRate);
5848 Объявляет — const FFrameNumber FirstSectionCurrentStartFrame = FirstSection->GetInclusiveStartFrame();
5849 Объявляет — const FFrameNumber FirstSectionOffsetFrames = FirstSection->GetOffsetTime().Get(FFrameTime()).FloorToFrame();
5850 Вызывает SectionsToSync.RemoveAt(0)
5852 Перебор — for (UMovieSceneSection* Section : SectionsToSync)
5854   Объявляет — const FFrameNumber SectionSourceTimecode = Section->TimecodeSource.Timecode.ToFrameNumber(DisplayRate);
5855   Объявляет — const FFrameNumber SectionCurrentStartFrame = Section->GetInclusiveStartFrame();
5856   Объявляет — const FFrameNumber SectionOffsetFrames = Section->GetOffsetTime().Get(FFrameTime()).FloorToFrame();
5858   Объявляет — const FFrameNumber TimecodeDelta = ConvertFrameTime(SectionSourceTimecode - FirstSectionSourceTimecode, DisplayRate, TickResolution).GetFrame().Value;
5859   Объявляет — const FFrameNumber CurrentDelta = (SectionCurrentStartFrame - SectionOffsetFrames) - (FirstSectionCurrentStartFrame - FirstSectionOffsetFrames);
5860   Объявляет — const FFrameNumber Delta = -CurrentDelta + TimecodeDelta;
5862   Вызывает Section->MoveSection(Delta)
5864   Обновляет bAnythingChanged операцией |= с (Delta.Value != 0)
5867 Если (bAnythingChanged)
5869   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1093927"></a>

## FSequencerUtilities::FixActorReferences

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5873 · function

```
void FSequencerUtilities::FixActorReferences(TSharedRef<ISequencer> Sequencer)
```

AST · строки 5873–5971

```
5875 Объявляет — UObject* PlaybackContext = Sequencer->GetPlaybackContext();
5876 Если (!PlaybackContext)
5878   Завершает вызов без значения
5881 Объявляет — UWorld* World = PlaybackContext->GetWorld();
5882 Если (!World)
5884   Завершает вызов без значения
5887 Объявляет — UMovieSceneSequence* FocusedSequence = Sequencer->GetFocusedMovieSceneSequence();
5888 Если (!FocusedSequence)
5890   Завершает вызов без значения
5893 Объявляет — UMovieScene* FocusedMovieScene = FocusedSequence->GetMovieScene();
5894 Если (!FocusedMovieScene)
5896   Завершает вызов без значения
5899 Если (FocusedMovieScene->IsReadOnly())
5901   Вызывает ShowReadOnlyError()
5902   Завершает вызов без значения
5905 Объявляет — FScopedTransaction FixActorReferencesTransaction(LOCTEXT("FixActorReferences", "Fix Actor References"));
5907 Объявляет — TMap<FString, AActor*> ActorNameToActorMap;
5909 Цикл — for (TActorIterator<AActor> ActorItr(World); ActorItr; ++ActorItr)
5912   Объявляет — AActor* Actor = *ActorItr;
5913   Вызывает ActorNameToActorMap.Add(Actor->GetActorLabel(), Actor)
5917 Объявляет — TArray<FMovieScenePossessable> ActorsPossessablesToFix;
5918 Цикл — for (int32 i = 0; i < FocusedMovieScene->GetPossessableCount(); i++)
5920   Объявляет — FMovieScenePossessable& Possessable = FocusedMovieScene->GetPossessable(i);
5922   Если (Possessable.GetParent().IsValid() == false)
5924     Объявляет — bool bAnyValidBindings = false;
5925     Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer->FindBoundObjects(Possessable.GetGuid(), Sequencer->GetFocusedTemplateID()))
5927       Если (WeakObject.IsValid())
5929         Записывает в bAnyValidBindings значение true
5930         Выходит из ближайшего цикла или switch — break;
5934     Если (!bAnyValidBindings)
5936       Вызывает ActorsPossessablesToFix.Add(Possessable)
5942 Объявляет — TMap<FGuid, FGuid> OldGuidToNewGuidMap;
5943 Перебор — for (const FMovieScenePossessable& ActorPossessableToFix : ActorsPossessablesToFix)
5945   Объявляет — AActor* ActorPtr = ActorNameToActorMap.FindRef(ActorPossessableToFix.GetName());
5946   Если (ActorPtr != nullptr)
5948     Объявляет — FGuid OldGuid = ActorPossessableToFix.GetGuid();
5952     Объявляет — FGuid ExistingGuid = Sequencer->FindObjectId(*ActorPtr, Sequencer->GetFocusedTemplateID());
5954     Объявляет — FGuid NewGuid = AssignActor(Sequencer, ActorPtr, ActorPossessableToFix.GetGuid());
5956     Вызывает OldGuidToNewGuidMap.Add(OldGuid, NewGuid)
5958     Если (ExistingGuid.IsValid())
5960       Вызывает OldGuidToNewGuidMap.Add(ExistingGuid, NewGuid)
5965 Перебор — for (TPair<FGuid, FGuid> GuidPair : OldGuidToNewGuidMap)
5967   Вызывает UpdateBindingIDs(Sequencer, GuidPair.Key, GuidPair.Value)
5970 Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1093928"></a>

## FOpenSequencerWatcher::DoStartup

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5973 · function

```
void FOpenSequencerWatcher::DoStartup(TFunction<void ()> StartupComplete)
```

AST · строки 5973–5992

```
5975 Объявляет — auto RegisterWatcher = [this, StartupCompleteFunc = MoveTemp(StartupComplete)]() { ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer"); SequencerModule.RegisterOnSequencerCreated( FOnSequencerCreated::FDelegate::CreateRaw(this, &FOpenSequencerWatcher::OnSequencerCreated)); StartupCompleteFunc(); };
5984 Если (GEngine)
5986   Вызывает RegisterWatcher()
5988 Иначе
5990   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddLambda(RegisterWatcher)
```

<a id="sym-1093929"></a>

## FOpenSequencerWatcher::DoStartup::__anon28fb10f71c02

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5976 · function

```
FOpenSequencerWatcher::DoStartup::__anon28fb10f71c02()
```

Лямбда AST · строки 5976–5982

```
5975 Захват лямбды — [this, StartupCompleteFunc = MoveTemp(StartupComplete)]
5977 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
5978 Вызывает SequencerModule.RegisterOnSequencerCreated( FOnSequencerCreated::FDelegate::CreateRaw(this, &FOpenSequencerWatcher::OnSequencerCreated))
5981 Вызывает StartupCompleteFunc()
```

<a id="sym-1093930"></a>

## FOpenSequencerWatcher::OnSequencerCreated

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 5994 · function

```
void FOpenSequencerWatcher::OnSequencerCreated(TSharedRef<ISequencer> InSequencer)
```

AST · строки 5994–6000

```
5996 Объявляет — FOpenSequencerData OpenSequencer;
5997 Записывает в OpenSequencer.WeakSequencer значение TWeakPtr<ISequencer>(InSequencer)
5998 Записывает в OpenSequencer.OnCloseEventHandle значение InSequencer->OnCloseEvent().AddRaw(this, &FOpenSequencerWatcher::OnSequencerClosed)
5999 Вызывает OpenSequencers.Add(MoveTemp(OpenSequencer))
```

<a id="sym-1093931"></a>

## FOpenSequencerWatcher::OnSequencerClosed

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 6002 · function

```
void FOpenSequencerWatcher::OnSequencerClosed(TSharedRef<ISequencer> InSequencer)
```

AST · строки 6002–6008

```
6004 Вызывает OpenSequencers.RemoveAll([SequencerObject=&InSequencer.Get()](const FOpenSequencerData& Data) { return Data.WeakSequencer.HasSameObject(SequencerObject); })
```

<a id="sym-1093932"></a>

## FOpenSequencerWatcher::OnSequencerClosed::__anon28fb10f71d02

Source/Editor/Sequencer/Private/SequencerUtilities.cpp, строка 6005 · function

```
FOpenSequencerWatcher::OnSequencerClosed::__anon28fb10f71d02(const FOpenSequencerData& Data)
```

Лямбда AST · строки 6005–6007

```
6004 Захват лямбды — [SequencerObject=&InSequencer.Get()]
6006 Возвращает Data.WeakSequencer.HasSameObject(SequencerObject)
```

<a id="sym-1093933"></a>

## UE::Sequencer::SimpleView::GetSequencerFromTimeline

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 21 · function

```
TSharedPtr<FSequencer> UE::Sequencer::SimpleView::GetSequencerFromTimeline(const TWeakPtr<FSimpleViewTimeline> & InWeakTimeline)
```

AST · строки 21–25

```
23 Объявляет — const TSharedPtr<FSimpleViewTimeline> Timeline = InWeakTimeline.Pin();
24 Возвращает Timeline.IsValid() ? Timeline->GetSequencer() : nullptr
```

<a id="sym-1093934"></a>

## UE::Sequencer::SimpleView::GetTimelineFromContext

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 27 · function

```
TSharedPtr<FSimpleViewTimeline> UE::Sequencer::SimpleView::GetTimelineFromContext(UToolableTimelineMenuContext * const InContext)
```

AST · строки 27–30

```
29 Возвращает InContext ? StaticCastSharedPtr<FSimpleViewTimeline>(InContext->WeakTimeline.Pin()) : nullptr
```

<a id="sym-1093935"></a>

## UE::Sequencer::SimpleView::ExecuteSimpleViewAction

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 32 · function

```
void UE::Sequencer::SimpleView::ExecuteSimpleViewAction(const TWeakPtr<FSimpleViewTimeline> InWeakTimeline,const TSharedRef<FUICommandInfo> InAction)
```

AST · строки 32–39

```
35 Если (const TSharedPtr<FSimpleViewTimeline> Timeline = InWeakTimeline.Pin())
37   Вызывает Timeline->GetCommandList()->ExecuteAction(InAction)
```

<a id="sym-1093936"></a>

## UE::Sequencer::SimpleView::CanExecuteSimpleViewAction

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 41 · function

```
bool UE::Sequencer::SimpleView::CanExecuteSimpleViewAction(const TWeakPtr<FSimpleViewTimeline> InWeakTimeline,const TArray<TSharedPtr<FUICommandInfo>> InActions)
```

AST · строки 41–60

```
44 Объявляет — const TSharedPtr<FSimpleViewTimeline> Timeline = InWeakTimeline.Pin();
45 Если (!Timeline.IsValid())
47   Возвращает false
50 Перебор — for (const TSharedPtr<FUICommandInfo>& Action : InActions)
52   Если (Action.IsValid() && Timeline->GetCommandList()->CanExecuteAction(Action.ToSharedRef()))
55     Возвращает true
59 Возвращает false
```

<a id="sym-1093937"></a>

## UE::Sequencer::SimpleView::GetIconForTimelineKeyDisplay

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 62 · function

```
FSlateIcon UE::Sequencer::SimpleView::GetIconForTimelineKeyDisplay(const TWeakPtr<FSimpleViewTimeline> InWeakTimeline)
```

AST · строки 62–81

```
64 Объявляет — const TSharedPtr<FSimpleViewTimeline> Timeline = InWeakTimeline.Pin();
65 Если (!Timeline.IsValid())
67   Возвращает FSlateIcon()
70 Выбор ветви — switch (Timeline->GetKeyDisplay())
72   Ветка ETimelineKeyDisplay::SelectedAndPinned
73     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.SimpleView.KeyDisplay.SelectedAndPinned"))
74   Ветка ETimelineKeyDisplay::Selected
75     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.SimpleView.KeyDisplay.Selected"))
76   Ветка ETimelineKeyDisplay::All
77     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.SimpleView.KeyDisplay.All"))
78   Ветка default
79     Возвращает FSlateIcon()
```

<a id="sym-1093938"></a>

## UE::Sequencer::SimpleView::MakeKeyDisplayMenu

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 83 · function

```
TSharedRef<SWidget> UE::Sequencer::SimpleView::MakeKeyDisplayMenu(const FToolMenuContext & InContext)
```

AST · строки 83–124

```
85 Объявляет — const TSharedPtr<FSimpleViewTimeline> Timeline = GetTimelineFromContext(InContext.FindContext<UToolableTimelineMenuContext>());
86 Если (!Timeline.IsValid())
88   Возвращает SNullWidget::NullWidget
91 Если (!UToolMenus::Get()->IsMenuRegistered(FSequencerToolbarExtension::KeyDisplayMenuName))
93   Объявляет — UToolMenu* const NewMenu = UToolMenus::Get()->RegisterMenu(FSequencerToolbarExtension::KeyDisplayMenuName);
94   Вызывает check(NewMenu)
96   Объявляет — FToolMenuSection& Section = NewMenu->FindOrAddSection(TEXT("KeyDisplay"), LOCTEXT("KeyDisplaySection", "Key Display"));
98   Объявляет — const FToolableTimelineCommands& TimelineCommands = FToolableTimelineCommands::Get();
100   Вызывает Section.AddMenuEntry( TimelineCommands.SetKeyDisplay_SelectedAndPinned, TimelineCommands.SetKeyDisplay_SelectedAndPinned->GetLabel(), TimelineCommands.SetKeyDisplay_SelectedAndPinned->GetDescription(), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.SimpleView.KeyDisplay.SelectedAndPinned")) )
107   Вызывает Section.AddMenuEntry( TimelineCommands.SetKeyDisplay_Selected, TimelineCommands.SetKeyDisplay_Selected->GetLabel(), TimelineCommands.SetKeyDisplay_Selected->GetDescription(), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.SimpleView.KeyDisplay.Selected")) )
114   Вызывает Section.AddMenuEntry( TimelineCommands.SetKeyDisplay_All, TimelineCommands.SetKeyDisplay_All->GetLabel(), TimelineCommands.SetKeyDisplay_All->GetDescription(), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.SimpleView.KeyDisplay.All")) )
122 Объявляет — const FToolMenuContext MenuContext(Timeline->GetCommandList());
123 Возвращает UToolMenus::Get()->GenerateWidget(FSequencerToolbarExtension::KeyDisplayMenuName, MenuContext)
```

<a id="sym-1093939"></a>

## UE::Sequencer::SimpleView::CreateKeyDisplaySection

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 126 · function

```
void UE::Sequencer::SimpleView::CreateKeyDisplaySection(FToolMenuSection & InSection,const UToolableTimelineMenuContext & InContext)
```

AST · строки 126–149

```
128 Объявляет — const TSharedPtr<FSimpleViewTimeline> Timeline = StaticCastSharedPtr<FSimpleViewTimeline>(InContext.WeakTimeline.Pin());
129 Если (!Timeline.IsValid())
131   Завершает вызов без значения
134 Объявляет — const TWeakPtr<FSimpleViewTimeline> WeakTimeline = Timeline;
136 Объявляет — FToolMenuEntry ComboButtonEntry = FToolMenuEntry::InitComboButton(TEXT("KeyDisplayOptions") , FUIAction() , FNewToolMenuWidget::CreateStatic(&MakeKeyDisplayMenu) , LOCTEXT("KeyDisplaySection_Label", "Key Display") , LOCTEXT("KeyDisplaySection_Tooltip", "Options for what keys get displayed in the timeline") , TAttribute<FSlateIcon>::CreateStatic(&GetIconForTimelineKeyDisplay, WeakTimeline) );
143 Записывает в ComboButtonEntry.StyleNameOverride значение GSequencerToolbarStyleName
144 Записывает в ComboButtonEntry.InsertPosition значение FToolMenuInsert(NAME_None, EToolMenuInsertType::First)
145 Записывает в ComboButtonEntry.StyleNameOverride значение GSequencerToolbarStyleName
146 Записывает в ComboButtonEntry.InsertPosition значение FToolMenuInsert(NAME_None, EToolMenuInsertType::First)
147 Записывает в ComboButtonEntry.Visibility значение TAttribute<EVisibility>::CreateStatic(&Utils::GetSimpleViewVisibility, WeakTimeline)
148 Вызывает InSection.AddEntry(ComboButtonEntry)
```

<a id="sym-1093940"></a>

## UE::Sequencer::SimpleView::CreateKeyTranslateSection

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 151 · function

```
void UE::Sequencer::SimpleView::CreateKeyTranslateSection(FToolMenuSection & InSection,const UToolableTimelineMenuContext & InContext)
```

AST · строки 151–203

```
153 Объявляет — const TSharedPtr<FSimpleViewTimeline> Timeline = StaticCastSharedPtr<FSimpleViewTimeline>(InContext.WeakTimeline.Pin());
154 Если (!Timeline.IsValid())
156   Завершает вызов без значения
159 Объявляет — const TSharedPtr<FSequencer> Sequencer = Timeline->GetSequencer();
160 Если (!Sequencer.IsValid())
162   Завершает вызов без значения
165 Объявляет — const TWeakPtr<FSimpleViewTimeline> WeakTimeline = Timeline;
167 Объявляет — const FSimpleViewCommands& SimpleViewCommands = FSimpleViewCommands::Get();
169 Объявляет — const TSharedRef<SValueStepper> ValueWidget = SNew(SValueStepper) .NumericTypeInterface(Sequencer->GetNumericTypeInterface()) .MinFractionalDigits(0) .IsVisible_Lambda([WeakTimeline]() { const TSharedPtr<FSimpleViewTimeline> Timeline = WeakTimeline.Pin(); return Timeline.IsValid() && Utils::IsInSimpleView(WeakTimeline); }) .ValueTooltipText(LOCTEXT("KeyTranslate_Tooltip", "Frame offset for translating selected keys")) .LeftButtonIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.KeyTransform.TranslateLeft"))) .LeftButtonTooltipText(SimpleViewCommands.TranslateKeyLeft->GetDescription()) .OnLeftButtonClick(FSimpleDelegate::CreateStatic(&ExecuteSimpleViewAction , WeakTimeline, SimpleViewCommands.TranslateKeyLeft.ToSharedRef())) .RightButtonIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.KeyTransform.TranslateRight"))) .RightButtonTooltipText(SimpleViewCommands.TranslateKeyRight->GetDescription()) .OnRightButtonClick(FSimpleDelegate::CreateStatic(&ExecuteSimpleViewAction , WeakTimeline, SimpleViewCommands.TranslateKeyRight.ToSharedRef())) .InitialValue(Timeline->GetKeyTranslateDelta()) .OnValueCommitted_Lambda([WeakTimeline](const double InValue) { if (const TSharedPtr<FSimpleViewTimeline> Timeline = WeakTimeline.Pin()) { Timeline->SetKeyTranslateDelta(InValue); } });
195 Объявляет — FToolMenuEntry ValueEntry = FToolMenuEntry::InitWidget(TEXT("TranslateDelta") , ValueWidget, LOCTEXT("KeyTranslate_Label", "Key Translate"));
197 Записывает в ValueEntry.StyleNameOverride значение GSequencerToolbarStyleName
198 Записывает в ValueEntry.InsertPosition значение FToolMenuInsert(NAME_None, EToolMenuInsertType::First)
199 Записывает в ValueEntry.Visibility значение TAttribute<EVisibility>::CreateStatic(&Utils::GetSimpleViewVisibility, WeakTimeline)
200 Записывает в ValueEntry.WidgetData.StyleParams.VerticalAlignment значение VAlign_Center
201 Записывает в ValueEntry.WidgetData.bNoPadding значение true
202 Вызывает InSection.AddEntry(ValueEntry)
```

<a id="sym-1093941"></a>

## UE::Sequencer::SimpleView::CreateKeyTranslateSection::__anond063ddd60102

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 173 · function

```
UE::Sequencer::SimpleView::CreateKeyTranslateSection::__anond063ddd60102()
```

Лямбда AST · строки 173–176

```
172 Захват лямбды — [WeakTimeline]
174 Объявляет — const TSharedPtr<FSimpleViewTimeline> Timeline = WeakTimeline.Pin();
175 Возвращает Timeline.IsValid() && Utils::IsInSimpleView(WeakTimeline)
```

<a id="sym-1093942"></a>

## UE::Sequencer::SimpleView::CreateKeyTranslateSection::__anond063ddd60202

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 188 · function

```
UE::Sequencer::SimpleView::CreateKeyTranslateSection::__anond063ddd60202(const double InValue)
```

Лямбда AST · строки 188–193

```
187 Захват лямбды — [WeakTimeline]
189 Если (const TSharedPtr<FSimpleViewTimeline> Timeline = WeakTimeline.Pin())
191   Вызывает Timeline->SetKeyTranslateDelta(InValue)
```

<a id="sym-1093943"></a>

## UE::Sequencer::SimpleView::CreateKeyScaleSection

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 205 · function

```
void UE::Sequencer::SimpleView::CreateKeyScaleSection(FToolMenuSection & InSection,const UToolableTimelineMenuContext & InContext)
```

AST · строки 205–255

```
207 Объявляет — const TSharedPtr<FSimpleViewTimeline> Timeline = StaticCastSharedPtr<FSimpleViewTimeline>(InContext.WeakTimeline.Pin());
208 Если (!Timeline.IsValid())
210   Завершает вызов без значения
213 Объявляет — const TWeakPtr<FSimpleViewTimeline> WeakTimeline = Timeline;
215 Объявляет — const FSimpleViewCommands& SimpleViewCommands = FSimpleViewCommands::Get();
217 Объявляет — const TSharedRef<SValueStepper> ValueWidget = SNew(SValueStepper) .MinFractionalDigits(2) .IsEnabled_Lambda([WeakTimeline]() { const TSharedPtr<FSimpleViewTimeline> Timeline = WeakTimeline.Pin(); return Timeline.IsValid() && Utils::IsSimpleViewToolMenuVisible(WeakTimeline); }) .IsVisible_Lambda([WeakTimeline]() { const TSharedPtr<FSimpleViewTimeline> Timeline = WeakTimeline.Pin(); return Timeline.IsValid() && Utils::IsInSimpleView(WeakTimeline); }) .ValueTooltipText(LOCTEXT("KeyScaleValue_Tooltip", "Scale factor for scaling selected keys")) .LeftButtonIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.KeyTransform.ScaleMultiply"))) .LeftButtonTooltipText(SimpleViewCommands.ScaleKeyMultiply->GetDescription()) .OnLeftButtonClick(FSimpleDelegate::CreateStatic(&ExecuteSimpleViewAction , WeakTimeline, SimpleViewCommands.ScaleKeyMultiply.ToSharedRef())) .RightButtonIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.KeyTransform.ScaleDivide"))) .RightButtonTooltipText(SimpleViewCommands.ScaleKeyDivide->GetDescription()) .OnRightButtonClick(FSimpleDelegate::CreateStatic(&ExecuteSimpleViewAction , WeakTimeline, SimpleViewCommands.ScaleKeyDivide.ToSharedRef())) .InitialValue(Timeline->GetKeyScaleFactor()) .OnValueCommitted_Lambda([WeakTimeline](const double InValue) { if (const TSharedPtr<FSimpleViewTimeline> Timeline = WeakTimeline.Pin()) { Timeline->SetKeyScaleFactor(InValue); } });
247 Объявляет — FToolMenuEntry ValueEntry = FToolMenuEntry::InitWidget(TEXT("ScaleFactor") , ValueWidget, LOCTEXT("KeyScale_Label", "Key Scale"));
249 Записывает в ValueEntry.StyleNameOverride значение GSequencerToolbarStyleName
250 Записывает в ValueEntry.InsertPosition значение FToolMenuInsert(TEXT("TranslateDelta"), EToolMenuInsertType::After)
251 Записывает в ValueEntry.Visibility значение TAttribute<EVisibility>::CreateStatic(&Utils::GetSimpleViewVisibility, WeakTimeline)
252 Записывает в ValueEntry.WidgetData.StyleParams.VerticalAlignment значение VAlign_Center
253 Записывает в ValueEntry.WidgetData.bNoPadding значение true
254 Вызывает InSection.AddEntry(ValueEntry)
```

<a id="sym-1093944"></a>

## UE::Sequencer::SimpleView::CreateKeyScaleSection::__anond063ddd60302

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 220 · function

```
UE::Sequencer::SimpleView::CreateKeyScaleSection::__anond063ddd60302()
```

Лямбда AST · строки 220–223

```
219 Захват лямбды — [WeakTimeline]
221 Объявляет — const TSharedPtr<FSimpleViewTimeline> Timeline = WeakTimeline.Pin();
222 Возвращает Timeline.IsValid() && Utils::IsSimpleViewToolMenuVisible(WeakTimeline)
```

<a id="sym-1093945"></a>

## UE::Sequencer::SimpleView::CreateKeyScaleSection::__anond063ddd60402

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 225 · function

```
UE::Sequencer::SimpleView::CreateKeyScaleSection::__anond063ddd60402()
```

Лямбда AST · строки 225–228

```
224 Захват лямбды — [WeakTimeline]
226 Объявляет — const TSharedPtr<FSimpleViewTimeline> Timeline = WeakTimeline.Pin();
227 Возвращает Timeline.IsValid() && Utils::IsInSimpleView(WeakTimeline)
```

<a id="sym-1093946"></a>

## UE::Sequencer::SimpleView::CreateKeyScaleSection::__anond063ddd60502

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 240 · function

```
UE::Sequencer::SimpleView::CreateKeyScaleSection::__anond063ddd60502(const double InValue)
```

Лямбда AST · строки 240–245

```
239 Захват лямбды — [WeakTimeline]
241 Если (const TSharedPtr<FSimpleViewTimeline> Timeline = WeakTimeline.Pin())
243   Вызывает Timeline->SetKeyScaleFactor(InValue)
```

<a id="sym-1093947"></a>

## UE::Sequencer::SimpleView::BuildSimpleViewSection

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 257 · function

```
void UE::Sequencer::SimpleView::BuildSimpleViewSection(FToolMenuSection & InSection)
```

AST · строки 257–268

```
259 Объявляет — UToolableTimelineMenuContext* const SimpleViewContext = InSection.FindContext<UToolableTimelineMenuContext>();
260 Если (!SimpleViewContext)
262   Завершает вызов без значения
265 Вызывает CreateKeyDisplaySection(InSection, *SimpleViewContext)
266 Вызывает CreateKeyTranslateSection(InSection, *SimpleViewContext)
267 Вызывает CreateKeyScaleSection(InSection, *SimpleViewContext)
```

<a id="sym-1093948"></a>

## UE::Sequencer::SimpleView::FSequencerToolbarExtension::AddExtension

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 275 · function

```
void UE::Sequencer::SimpleView::FSequencerToolbarExtension::AddExtension()
```

AST · строки 275–295

```
277 Объявляет — UToolMenus* const ToolMenus = Utils::GetToolMenusSafe();
278 Если (!ToolMenus)
280   Завершает вызов без значения
283 Объявляет — FToolMenuOwnerScoped ScopeOwner(SimpleViewOwner);
285 Объявляет — UToolMenu* const ToolMenu = ToolMenus->ExtendMenu(SequencerToolbarMenuName);
286 Если (!ToolMenu)
288   Завершает вызов без значения
291 Объявляет — FToolMenuSection& Section = ToolMenu->FindOrAddSection(SimpleViewSectionName, LOCTEXT("SimpleViewSection", "Simple View"));
293 Вызывает Section.AddDynamicEntry(TEXT("SimpleViewToolbarEntries"), FNewToolMenuSectionDelegate::CreateStatic(&BuildSimpleViewSection))
```

<a id="sym-1093949"></a>

## UE::Sequencer::SimpleView::FSequencerToolbarExtension::RemoveExtension

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.cpp, строка 297 · function

```
void UE::Sequencer::SimpleView::FSequencerToolbarExtension::RemoveExtension()
```

AST · строки 297–306

```
299 Объявляет — UToolMenus* const ToolMenus = Utils::GetToolMenusSafe();
300 Если (!ToolMenus)
302   Завершает вызов без значения
305 Вызывает ToolMenus->UnregisterOwnerByName(SimpleViewOwner)
```

<a id="sym-1093950"></a>

## UE::Sequencer::SimpleView::FSequencerToolbarExtension::AddExtension

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.h, строка 19 · prototype

```
void UE::Sequencer::SimpleView::FSequencerToolbarExtension::AddExtension()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093948)

<a id="sym-1093951"></a>

## UE::Sequencer::SimpleView::FSequencerToolbarExtension::RemoveExtension

Source/Editor/Sequencer/Private/SimpleView/Menus/SequencerToolbarExtension.h, строка 20 · prototype

```
void UE::Sequencer::SimpleView::FSequencerToolbarExtension::RemoveExtension()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093949)

<a id="sym-1093952"></a>

## UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::GetToolSelectionRangeMenuName

Source/Editor/Sequencer/Private/SimpleView/Menus/ToolableTimelineMenuExtension.cpp, строка 26 · function

```
FName UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::GetToolSelectionRangeMenuName()
```

AST · строки 26–30

```
28 Объявляет — const FString MenuName = ToolableTimeline::FToolableTimelineMenu::MenuName.ToString() + TEXT(".SelectionRange");
29 Возвращает *MenuName
```

<a id="sym-1093953"></a>

## UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::AddExtension

Source/Editor/Sequencer/Private/SimpleView/Menus/ToolableTimelineMenuExtension.cpp, строка 32 · function

```
void UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::AddExtension(const TSharedRef<FSimpleViewTimeline> & InTimeline)
```

AST · строки 32–106

```
34 Объявляет — UToolMenus* const ToolMenus = Utils::GetToolMenusSafe();
35 Если (!ToolMenus)
37   Завершает вызов без значения
40 Объявляет — FToolMenuOwnerScoped ScopeOwner(SimpleViewSelectionRangeMenuOwner);
42 Объявляет — UToolMenu* const ToolMenu = ToolMenus->ExtendMenu(ToolableTimeline::FToolableTimelineMenu::MenuName);
43 Если (!ToolMenu)
45   Завершает вызов без значения
48 Объявляет — const TWeakPtr<FSimpleViewTimeline> WeakTimeline = InTimeline;
50 Объявляет — auto GetSequencer = [WeakTimeline]() -> TSharedPtr<FSequencer> { const TSharedPtr<FSimpleViewTimeline> Timeline = WeakTimeline.Pin(); return Timeline.IsValid() ? Timeline->GetSequencer() : nullptr; };
56 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
57 Если (!Sequencer.IsValid())
59   Завершает вызов без значения
62 Объявляет — const FSequencerCommands& SequencerCommands = FSequencerCommands::Get();
64 Объявляет — FToolMenuSection& MiscSection = ToolMenu->FindOrAddSection(ToggleSectionName , LOCTEXT("SimpleViewSection", "Sequencer / Timeline"));
67 Вызывает MiscSection.AddEntry(FToolMenuEntry::InitSubMenu(TEXT("SimpleViewSettings") , LOCTEXT("SimpleViewSettings_Label", "Simple View Settings") , LOCTEXT("SimpleViewSettings_Tooltip", "Settings for the Sequencer Simple View") , FNewToolMenuDelegate::CreateLambda([](UToolMenu* const InMenu) { UToolableTimeSliderControllerMenuContext* const MenuContext = InMenu->FindContext<UToolableTimeSliderControllerMenuContext>(); if (!MenuContext) { return; } const TSharedPtr<ToolableTimeline::FToolableTimeline> Timeline = MenuContext->WeakTimeline.Pin(); if (!Timeline.IsValid()) { return; } const TSharedRef<SBox> SettingsWidget = SNew(SBox) .MinDesiredWidth(300) [ CreateSettingsDetailsView(Timeline.ToSharedRef()) ]; InMenu->AddSection(TEXT("SimpleViewSettings"), LOCTEXT("SimpleViewSettings", "Simple View Settings")); InMenu->AddMenuEntry(TEXT("SimpleViewSettings") , FToolMenuEntry::InitWidget(TEXT("SimpleViewSettings") , SettingsWidget , FText::GetEmpty())); }) , FUIAction() , EUserInterfaceActionType::None , false , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Settings"))))
101 Вызывает MiscSection.AddMenuEntryWithCommandList(SequencerCommands.ToggleSimpleView , Sequencer->GetCommandBindings() , SequencerCommands.ToggleSimpleView->GetLabel() , SequencerCommands.ToggleSimpleView->GetDescription() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.SimpleView.ToggleToFullView")))
```

<a id="sym-1093954"></a>

## UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::AddExtension::__anon4c676b960102

Source/Editor/Sequencer/Private/SimpleView/Menus/ToolableTimelineMenuExtension.cpp, строка 51 · function

```
TSharedPtr<FSequencer> UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::AddExtension::__anon4c676b960102()
```

Лямбда AST · строки 51–54

```
50 Захват лямбды — [WeakTimeline]
52 Объявляет — const TSharedPtr<FSimpleViewTimeline> Timeline = WeakTimeline.Pin();
53 Возвращает Timeline.IsValid() ? Timeline->GetSequencer() : nullptr
```

<a id="sym-1093955"></a>

## UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::AddExtension::__anon4c676b960202

Source/Editor/Sequencer/Private/SimpleView/Menus/ToolableTimelineMenuExtension.cpp, строка 71 · function

```
UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::AddExtension::__anon4c676b960202(UToolMenu* const InMenu)
```

Лямбда AST · строки 71–95

```
70 Захват лямбды — []
72 Объявляет — UToolableTimeSliderControllerMenuContext* const MenuContext = InMenu->FindContext<UToolableTimeSliderControllerMenuContext>();
73 Если (!MenuContext)
75   Завершает вызов без значения
78 Объявляет — const TSharedPtr<ToolableTimeline::FToolableTimeline> Timeline = MenuContext->WeakTimeline.Pin();
79 Если (!Timeline.IsValid())
81   Завершает вызов без значения
84 Объявляет — const TSharedRef<SBox> SettingsWidget = SNew(SBox) .MinDesiredWidth(300) [ CreateSettingsDetailsView(Timeline.ToSharedRef()) ];
90 Вызывает InMenu->AddSection(TEXT("SimpleViewSettings"), LOCTEXT("SimpleViewSettings", "Simple View Settings"))
91 Вызывает InMenu->AddMenuEntry(TEXT("SimpleViewSettings") , FToolMenuEntry::InitWidget(TEXT("SimpleViewSettings") , SettingsWidget , FText::GetEmpty()))
```

<a id="sym-1093956"></a>

## UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::RemoveExtension

Source/Editor/Sequencer/Private/SimpleView/Menus/ToolableTimelineMenuExtension.cpp, строка 108 · function

```
void UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::RemoveExtension()
```

AST · строки 108–117

```
110 Объявляет — UToolMenus* const ToolMenus = Utils::GetToolMenusSafe();
111 Если (!ToolMenus)
113   Завершает вызов без значения
116 Вызывает ToolMenus->UnregisterOwnerByName(SimpleViewSelectionRangeMenuOwner)
```

<a id="sym-1093957"></a>

## UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::CreateSettingsDetailsView

Source/Editor/Sequencer/Private/SimpleView/Menus/ToolableTimelineMenuExtension.cpp, строка 119 · function

```
TSharedRef<IDetailsView> UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::CreateSettingsDetailsView(const TSharedRef<ToolableTimeline::FToolableTimeline> & InTimeline)
```

AST · строки 119–139

```
121 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
123 Объявляет — FDetailsViewArgs DetailsViewArgs;
124 Записывает в DetailsViewArgs.bHideSelectionTip значение true
125 Записывает в DetailsViewArgs.bLockable значение false
126 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
127 Записывает в DetailsViewArgs.ColumnWidth значение .3f
128 Записывает в DetailsViewArgs.bAllowSearch значение false
129 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
131 Объявляет — const TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
132 Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(FToolableTimelineInstanceSettings::StaticStruct()->GetFName() , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::MakeInstance))
135 Объявляет — USequencerSimpleViewSettings* const SimpleViewSettings = GetMutableDefault<USequencerSimpleViewSettings>();
136 Вызывает DetailsView->SetObject(SimpleViewSettings)
138 Возвращает DetailsView
```

<a id="sym-1093958"></a>

## UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::GetToolSelectionRangeMenuName

Source/Editor/Sequencer/Private/SimpleView/Menus/ToolableTimelineMenuExtension.h, строка 26 · prototype

```
FName UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::GetToolSelectionRangeMenuName()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093952)

<a id="sym-1093959"></a>

## UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::AddExtension

Source/Editor/Sequencer/Private/SimpleView/Menus/ToolableTimelineMenuExtension.h, строка 28 · prototype

```
void UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::AddExtension(const TSharedRef<FSimpleViewTimeline> & InTimeline)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093953)

<a id="sym-1093960"></a>

## UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::RemoveExtension

Source/Editor/Sequencer/Private/SimpleView/Menus/ToolableTimelineMenuExtension.h, строка 29 · prototype

```
void UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::RemoveExtension()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093956)

<a id="sym-1093961"></a>

## UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::CreateSettingsDetailsView

Source/Editor/Sequencer/Private/SimpleView/Menus/ToolableTimelineMenuExtension.h, строка 32 · prototype

```
TSharedRef<IDetailsView> UE::Sequencer::SimpleView::FToolableTimelineMenuExtension::CreateSettingsDetailsView(const TSharedRef<ToolableTimeline::FToolableTimeline> & InTimeline)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093957)

<a id="sym-1093962"></a>

## UE::Sequencer::SimpleView::FPollGateThrottle::FPollGateThrottle

Source/Editor/Sequencer/Private/SimpleView/PollGateThrottle.h, строка 17 · function

```
UE::Sequencer::SimpleView::FPollGateThrottle::FPollGateThrottle(const double InHertz=DefaultPollRateHertz)
```

AST · строки 17–19

```
18 Инициализирует — : ApplyIntervalSeconds(InHertz > 0.0 ? (1.0 / InHertz) : 0.0)
19 Пустое тело функции.
```

<a id="sym-1093963"></a>

## UE::Sequencer::SimpleView::FPollGateThrottle::Reset

Source/Editor/Sequencer/Private/SimpleView/PollGateThrottle.h, строка 21 · function

```
void UE::Sequencer::SimpleView::FPollGateThrottle::Reset()
```

AST · строки 21–28

```
23 Записывает в LastApplySeconds значение 0.0
24 Записывает в LastActivitySeconds значение 0.0
26 Записывает в bHasAppliedOnce значение false
27 Записывает в bIdleFlushConsumed значение false
```

<a id="sym-1093964"></a>

## UE::Sequencer::SimpleView::FPollGateThrottle::NotifyActivity

Source/Editor/Sequencer/Private/SimpleView/PollGateThrottle.h, строка 30 · function

```
void UE::Sequencer::SimpleView::FPollGateThrottle::NotifyActivity() const
```

AST · строки 30–37

```
32 Объявляет — const double NowSeconds = FPlatformTime::Seconds();
33 Записывает в LastActivitySeconds значение NowSeconds
36 Записывает в bIdleFlushConsumed значение false
```

<a id="sym-1093965"></a>

## UE::Sequencer::SimpleView::FPollGateThrottle::ShouldApply

Source/Editor/Sequencer/Private/SimpleView/PollGateThrottle.h, строка 40 · function

```
bool UE::Sequencer::SimpleView::FPollGateThrottle::ShouldApply() const
```

AST · строки 40–71

```
42 Объявляет — const double NowSeconds = FPlatformTime::Seconds();
45 Если (!bHasAppliedOnce)
47   Записывает в bHasAppliedOnce значение true
48   Записывает в LastApplySeconds значение NowSeconds
49   Возвращает true
53 Если (ApplyIntervalSeconds <= 0.0 || (NowSeconds - LastApplySeconds) >= ApplyIntervalSeconds)
56   Записывает в LastApplySeconds значение NowSeconds
57   Возвращает true
61 Если (!bIdleFlushConsumed && LastActivitySeconds > 0.0 && (NowSeconds - LastActivitySeconds) >= ApplyIntervalSeconds)
65   Записывает в LastApplySeconds значение NowSeconds
66   Записывает в bIdleFlushConsumed значение true
67   Возвращает true
70 Возвращает false
```

<a id="sym-1093966"></a>

## UE::Sequencer::SimpleView::FPollGateThrottle::HasAppliedOnce

Source/Editor/Sequencer/Private/SimpleView/PollGateThrottle.h, строка 73 · function

```
bool UE::Sequencer::SimpleView::FPollGateThrottle::HasAppliedOnce() const
```

AST · строки 73–76

```
75 Возвращает bHasAppliedOnce
```

<a id="sym-1093967"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::GetRegisteredChannelFilters

Source/Editor/Sequencer/Private/SimpleView/SequencerSimpleViewExtender.cpp, строка 8 · function

```
TArray<ToolableTimeline::FRegisteredChannelFilter> & UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::GetRegisteredChannelFilters()
```

Границы Ctags · строки 8–12

```
10 Объявляет — static TArray<ToolableTimeline::FRegisteredChannelFilter> RegisteredFilters;
11 Возвращает RegisteredFilters
```

<a id="sym-1093968"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::OnChannelFiltersChanged

Source/Editor/Sequencer/Private/SimpleView/SequencerSimpleViewExtender.cpp, строка 14 · function

```
FSimpleMulticastDelegate & UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::OnChannelFiltersChanged()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FSimpleMulticastDelegate ChannelFiltersChangedDelegate;
17 Возвращает ChannelFiltersChangedDelegate
```

<a id="sym-1093969"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::OnAdditionalSelectedModelsChanged

Source/Editor/Sequencer/Private/SimpleView/SequencerSimpleViewExtender.cpp, строка 20 · function

```
FSimpleMulticastDelegate & UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::OnAdditionalSelectedModelsChanged()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static FSimpleMulticastDelegate AdditionalSelectedModelsChangedDelegate;
23 Возвращает AdditionalSelectedModelsChangedDelegate
```

<a id="sym-1093970"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::RegisterChannelFilter

Source/Editor/Sequencer/Private/SimpleView/SequencerSimpleViewExtender.cpp, строка 26 · function

```
FDelegateHandle UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::RegisterChannelFilter(ToolableTimeline::FChannelFilterFunction && InFilter)
```

AST · строки 26–35

```
28 Объявляет — ToolableTimeline::FRegisteredChannelFilter& Entry = GetRegisteredChannelFilters().AddDefaulted_GetRef();
29 Записывает в Entry.Handle значение FDelegateHandle(FDelegateHandle::GenerateNewHandle)
30 Записывает в Entry.FilterFunction значение MoveTemp(InFilter)
32 Вызывает OnChannelFiltersChanged().Broadcast()
34 Возвращает Entry.Handle
```

<a id="sym-1093971"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::UnregisterChannelFilter

Source/Editor/Sequencer/Private/SimpleView/SequencerSimpleViewExtender.cpp, строка 37 · function

```
void UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::UnregisterChannelFilter(const FDelegateHandle & InDelegateHandle)
```

AST · строки 37–46

```
39 Вызывает GetRegisteredChannelFilters().RemoveAll([&InDelegateHandle] (const ToolableTimeline::FRegisteredChannelFilter& InFilter) { return InFilter.Handle == InDelegateHandle; })
45 Вызывает OnChannelFiltersChanged().Broadcast()
```

<a id="sym-1093972"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::UnregisterChannelFilter::__anon5c646c130102

Source/Editor/Sequencer/Private/SimpleView/SequencerSimpleViewExtender.cpp, строка 41 · function

```
UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::UnregisterChannelFilter::__anon5c646c130102(const ToolableTimeline::FRegisteredChannelFilter& InFilter)
```

Лямбда AST · строки 41–43

```
39 Захват лямбды — [&InDelegateHandle]
42 Возвращает InFilter.Handle == InDelegateHandle
```

<a id="sym-1093973"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::RegisterAdditionalSelectedModels

Source/Editor/Sequencer/Private/SimpleView/SequencerSimpleViewExtender.cpp, строка 48 · function

```
FDelegateHandle UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::RegisterAdditionalSelectedModels(FOnEnumerateAdditionalSimpleViewSelectedModels::FDelegate && InDelegate)
```

AST · строки 48–56

```
50 Объявляет — const FDelegateHandle DelegateHandle(FDelegateHandle::GenerateNewHandle);
51 Вызывает GetRegisteredAdditionalSelectedModels().Add(DelegateHandle, MoveTemp(InDelegate))
53 Вызывает OnAdditionalSelectedModelsChanged().Broadcast()
55 Возвращает DelegateHandle
```

<a id="sym-1093974"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::UnregisterAdditionalSelectedModels

Source/Editor/Sequencer/Private/SimpleView/SequencerSimpleViewExtender.cpp, строка 58 · function

```
void UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::UnregisterAdditionalSelectedModels(const FDelegateHandle & InDelegateHandle)
```

AST · строки 58–63

```
60 Вызывает GetRegisteredAdditionalSelectedModels().Remove(InDelegateHandle)
62 Вызывает OnAdditionalSelectedModelsChanged().Broadcast()
```

<a id="sym-1093975"></a>

## UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::GetRegisteredAdditionalSelectedModels

Source/Editor/Sequencer/Private/SimpleView/SequencerSimpleViewExtender.cpp, строка 65 · function

```
TMap<FDelegateHandle,FOnEnumerateAdditionalSimpleViewSelectedModels::FDelegate> & UE::Sequencer::SimpleView::FSequencerSimpleViewExtender::GetRegisteredAdditionalSelectedModels()
```

Границы Ctags · строки 65–69

```
67 Объявляет — static TMap<FDelegateHandle, FOnEnumerateAdditionalSimpleViewSelectedModels::FDelegate> RegisteredAdditionalSelectedModels;
68 Возвращает RegisteredAdditionalSelectedModels
```

<a id="sym-1093976"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/Sequencer/Private/SimpleView/SimpleViewCommands.cpp, строка 9 · function

```
UE_DEFINE_TCOMMANDS(FSimpleViewCommands)
```

Границы Ctags с фрагментами · строки 9–48

```
13 Вызывает UI_COMMAND(ToggleToolbarVisible , "Toggle Toolbar" , "Toggle the visibility of the toolbar" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Shift, EKeys::BackSpace))
19 Вызывает UI_COMMAND(Tool_DeleteAnchor , "Remove Anchor" , "Remove the anchor for the currently active tool" , EUserInterfaceActionType::Button , FInputChord(EKeys::Delete))
25 Вызывает UI_COMMAND(TranslateKeyLeft , "Translate Key(s) Left" , "Translate selected keys to the left by the frame offset" , EUserInterfaceActionType::Button , FInputChord())
31 Вызывает UI_COMMAND(TranslateKeyRight , "Translate Key(s) Right" , "Translate selected keys to the right by the frame offset" , EUserInterfaceActionType::Button , FInputChord())
37 Вызывает UI_COMMAND(ScaleKeyDivide , "Transform Key(s) Divide" , "Scale selected keys by dividing their time offset from the current scrub time pivot point" , EUserInterfaceActionType::Button , FInputChord())
43 Вызывает UI_COMMAND(ScaleKeyMultiply , "Transform Key(s) Multiply" , "Scale selected keys by multiplying their time offset from the current scrub time pivot point" , EUserInterfaceActionType::Button , FInputChord())
```

<a id="sym-1093977"></a>

## FSimpleViewCommands::FSimpleViewCommands

Source/Editor/Sequencer/Private/SimpleView/SimpleViewCommands.h, строка 17 · function

```
FSimpleViewCommands::FSimpleViewCommands()
```

AST · строки 17–22

```
18 Инициализирует — : TCommands<FSimpleViewCommands>(TEXT("SimpleViewEditor"), NSLOCTEXT("Contexts", "SimpleViewEditor", "Simple View Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
22 Пустое тело функции.
```

<a id="sym-1093978"></a>

## FSimpleViewCommands::RegisterCommands

Source/Editor/Sequencer/Private/SimpleView/SimpleViewCommands.h, строка 24 · prototype

```
void FSimpleViewCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1093979"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::FSimpleViewTabAutosizeHelper

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.cpp, строка 16 · function

```
UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::FSimpleViewTabAutosizeHelper(FSimpleViewTimeline & InTimeline)
```

AST · строки 16–19

```
17 Инициализирует — : Timeline(InTimeline)
18 Пустое тело функции.
```

<a id="sym-1093980"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::~FSimpleViewTabAutosizeHelper

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.cpp, строка 21 · function

```
UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::~FSimpleViewTabAutosizeHelper()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1093981"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::GetSequencerTabManager

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.cpp, строка 25 · function

```
TSharedPtr<FTabManager> UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::GetSequencerTabManager(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 25–32

```
27 Если (const TSharedPtr<IToolkitHost> ToolkitHost = InSequencer->GetToolkitHost())
29   Возвращает ToolkitHost->GetTabManager()
31 Возвращает nullptr
```

<a id="sym-1093982"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::FindSequencerTab

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.cpp, строка 34 · function

```
TSharedPtr<SDockTab> UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::FindSequencerTab(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 34–38

```
36 Объявляет — const TSharedPtr<FTabManager> TabManager = GetSequencerTabManager(InSequencer);
37 Возвращает TabManager.IsValid() ? TabManager->FindExistingLiveTab(ToolableTimeline::FToolableTimeline::SequencerTabId) : nullptr
```

<a id="sym-1093983"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::IsTabFloating

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.cpp, строка 40 · function

```
bool UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::IsTabFloating(const TSharedRef<SDockTab> & InDockTab)
```

AST · строки 40–60

```
42 Если (!FSlateApplication::IsInitialized())
44   Возвращает false
47 Объявляет — static const FName MainFrameModuleName = TEXT("MainFrame");
48 Объявляет — const IMainFrameModule* const MainFrame = FModuleManager::GetModulePtr<IMainFrameModule>(MainFrameModuleName);
49 Если (!MainFrame)
51   Возвращает false
54 Объявляет — const TSharedPtr<SWindow> MainParentWindow = MainFrame->GetParentWindow();
55 Объявляет — const TSharedPtr<SWindow> TabParentWindow = FSlateApplication::Get().FindWidgetWindow(InDockTab);
57 Объявляет — const bool bFloating = MainParentWindow.IsValid() && TabParentWindow.IsValid() && (MainParentWindow != TabParentWindow);
59 Возвращает bFloating
```

<a id="sym-1093984"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::SetParentDockTabStackTabWellHiddenIfOnlyTab

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.cpp, строка 62 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::SetParentDockTabStackTabWellHiddenIfOnlyTab(const TSharedRef<SDockTab> & InDockTab,const bool bInHidden)
```

AST · строки 62–75

```
64 Объявляет — const TSharedPtr<SDockingTabStack> ParentDockTabStack = InDockTab->GetParentDockTabStack();
65 Если (!ParentDockTabStack.IsValid())
67   Завершает вызов без значения
70 Объявляет — const TSlotlessChildren<SDockTab>& Tabs = ParentDockTabStack->GetTabs();
71 Если (Tabs.Num() == 1 && Tabs[0] == InDockTab)
73   Вызывает InDockTab->SetParentDockTabStackTabWellHidden(bInHidden)
```

<a id="sym-1093985"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::RegisterAutoSizeTimer

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.cpp, строка 77 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::RegisterAutoSizeTimer(const TSharedRef<SDockTab> & InDockTab)
```

AST · строки 77–89

```
79 Если (SetupWindowTimerHandle.IsValid())
81   Вызывает InDockTab->UnRegisterActiveTimer(SetupWindowTimerHandle.ToSharedRef())
82   Вызывает SetupWindowTimerHandle.Reset()
85 Объявляет — const TWeakPtr<SDockTab> WeakTab = InDockTab;
87 Записывает в SetupWindowTimerHandle значение InDockTab->RegisterActiveTimer(0.0f , FWidgetActiveTimerDelegate::CreateRaw(this, &FSimpleViewTabAutosizeHelper::HandleAutosizeTimer, WeakTab))
```

<a id="sym-1093986"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::UnregisterAutoSizeTimer

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.cpp, строка 91 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::UnregisterAutoSizeTimer(const TSharedRef<SDockTab> & InDockTab)
```

AST · строки 91–101

```
93 Если (!SetupWindowTimerHandle.IsValid())
95   Завершает вызов без значения
98 Вызывает InDockTab->UnRegisterActiveTimer(SetupWindowTimerHandle.ToSharedRef())
100 Вызывает SetupWindowTimerHandle.Reset()
```

<a id="sym-1093987"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::HandleAutosizeTimer

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.cpp, строка 103 · function

```
EActiveTimerReturnType UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::HandleAutosizeTimer(const double InCurrentTime,const float InDeltaTime,const TWeakPtr<SDockTab> InWeakTab)
```

AST · строки 103–156

```
106 Объявляет — const TSharedPtr<SDockTab> ExistingTab = InWeakTab.Pin();
107 Если (!ExistingTab.IsValid())
109   Вызывает SetupWindowTimerHandle.Reset()
110   Возвращает EActiveTimerReturnType::Stop
114 Объявляет — const bool bTabFloating = IsTabFloating(ExistingTab.ToSharedRef());
115 Если (bTabFloating)
119   Объявляет — const TSharedPtr<SWindow> Window = ExistingTab->GetParentWindow();
120   Если (!Window.IsValid() || !Window->GetNativeWindow().IsValid())
123     Возвращает EActiveTimerReturnType::Continue
126   Объявляет — const bool bIsVisible = Window->IsVisible();
127   Объявляет — const FVector2D SizeInScreen = Window->GetSizeInScreen();
128   Объявляет — const bool bHasNonZeroSize = SizeInScreen.X > 1.f && SizeInScreen.Y > 1.f;
129   Если (!bIsVisible || !bHasNonZeroSize)
131     Возвращает EActiveTimerReturnType::Continue
138   Вызывает Window->SetSizingRule(ESizingRule::Autosized)
139   Вызывает Window->SlatePrepass(FSlateApplicationBase::Get().GetApplicationScale())
140   Вызывает Window->Resize(Window->GetDesiredSize())
141   Вызывает Window->SetSizingRule(ESizingRule::UserSized)
143 Иначе
145   Вызывает ExistingTab->SetAutosizePolicy(EDockTabAutosizePolicy::VerticalOnly)
147   Вызывает ExistingTab->Invalidate(EInvalidateWidgetReason::Layout)
148   Вызывает ExistingTab->SlatePrepass(FSlateApplicationBase::Get().GetApplicationScale())
151 Вызывает RegisterResetAutosizeTimer(ExistingTab.ToSharedRef(), !bTabFloating)
153 Вызывает SetupWindowTimerHandle.Reset()
155 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1093988"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::HandleTabRelocated

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.cpp, строка 158 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::HandleTabRelocated()
```

AST · строки 158–174

```
160 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline.GetSequencer();
161 Если (!Sequencer.IsValid() || !Sequencer->IsSimpleView())
163   Завершает вызов без значения
166 Объявляет — const TSharedPtr<SDockTab> ExistingTab = FindSequencerTab(Sequencer.ToSharedRef());
167 Если (!ExistingTab.IsValid())
169   Завершает вызов без значения
172 Вызывает RegisterAutoSizeTimer(ExistingTab.ToSharedRef())
```

<a id="sym-1093989"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::HandleTabActivated

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.cpp, строка 176 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::HandleTabActivated(const TSharedRef<SDockTab> InDockTab,const ETabActivationCause InActivationCause)
```

AST · строки 176–188

```
178 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline.GetSequencer();
179 Если (!Sequencer.IsValid() || !Sequencer->IsSimpleView())
181   Завершает вызов без значения
186 Вызывает RegisterAutoSizeTimer(InDockTab)
```

<a id="sym-1093990"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::AutoSize

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.cpp, строка 190 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::AutoSize(const TSharedRef<SDockTab> & InDockTab)
```

AST · строки 190–204

```
192 Если (IsTabFloating(InDockTab))
194   Вызывает RegisterAutoSizeTimer(InDockTab)
196 Иначе
198   Вызывает UnregisterAutoSizeTimer(InDockTab)
199   Вызывает UnregisterResetAutosizeTimer(InDockTab)
201   Вызывает InDockTab->SetAutosizePolicy(EDockTabAutosizePolicy::None)
202   Вызывает InDockTab->Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1093991"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::RegisterResetAutosizeTimer

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.cpp, строка 206 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::RegisterResetAutosizeTimer(const TSharedRef<SDockTab> & InDockTab,const bool bInAutosize)
```

AST · строки 206–226

```
208 Вызывает UnregisterResetAutosizeTimer(InDockTab)
210 Объявляет — const TWeakPtr<SDockTab> WeakTab = InDockTab;
211 Записывает в ResetAutosizeTimerHandle значение InDockTab->RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateLambda([this, WeakTab, bInAutosize](double, float) { if (const TSharedPtr<SDockTab> Tab = WeakTab.Pin()) { const EDockTabAutosizePolicy AutosizePolicy = bInAutosize ? EDockTabAutosizePolicy::VerticalOnly : EDockTabAutosizePolicy::None; Tab->SetAutosizePolicy(AutosizePolicy); Tab->Invalidate(EInvalidateWidgetReason::Layout); UnregisterResetAutosizeTimer(Tab.ToSharedRef()); } return EActiveTimerReturnType::Stop; }))
```

<a id="sym-1093992"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::RegisterResetAutosizeTimer::__anonf37d70f40102

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.cpp, строка 213 · function

```
UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::RegisterResetAutosizeTimer::__anonf37d70f40102(double, float)
```

Лямбда AST · строки 213–225

```
212 Захват лямбды — [this, WeakTab, bInAutosize]
214 Если (const TSharedPtr<SDockTab> Tab = WeakTab.Pin())
216   Объявляет — const EDockTabAutosizePolicy AutosizePolicy = bInAutosize ? EDockTabAutosizePolicy::VerticalOnly : EDockTabAutosizePolicy::None;
218   Вызывает Tab->SetAutosizePolicy(AutosizePolicy)
219   Вызывает Tab->Invalidate(EInvalidateWidgetReason::Layout)
221   Вызывает UnregisterResetAutosizeTimer(Tab.ToSharedRef())
224 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1093993"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::UnregisterResetAutosizeTimer

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.cpp, строка 228 · function

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::UnregisterResetAutosizeTimer(const TSharedRef<SDockTab> & InDockTab)
```

AST · строки 228–238

```
230 Если (!ResetAutosizeTimerHandle.IsValid())
232   Завершает вызов без значения
235 Вызывает InDockTab->UnRegisterActiveTimer(ResetAutosizeTimerHandle.ToSharedRef())
237 Вызывает ResetAutosizeTimerHandle.Reset()
```

<a id="sym-1093994"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::GetSequencerTabManager

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.h, строка 28 · prototype

```
TSharedPtr<FTabManager> UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::GetSequencerTabManager(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093981)

<a id="sym-1093995"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::FindSequencerTab

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.h, строка 29 · prototype

```
TSharedPtr<SDockTab> UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::FindSequencerTab(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093982)

<a id="sym-1093996"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::IsTabFloating

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.h, строка 31 · prototype

```
bool UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::IsTabFloating(const TSharedRef<SDockTab> & InDockTab)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093983)

<a id="sym-1093997"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::SetParentDockTabStackTabWellHiddenIfOnlyTab

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.h, строка 33 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::SetParentDockTabStackTabWellHiddenIfOnlyTab(const TSharedRef<SDockTab> & InDockTab,const bool bInHidden)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093984)

<a id="sym-1093998"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::FSimpleViewTabAutosizeHelper

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.h, строка 35 · prototype

```
UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::FSimpleViewTabAutosizeHelper(FSimpleViewTimeline & InTimeline)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093979)

<a id="sym-1093999"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::~FSimpleViewTabAutosizeHelper

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.h, строка 36 · prototype

```
UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::~FSimpleViewTabAutosizeHelper()
```

[Разбор связанной реализации](symbols-1094.md#sym-1093980)

<a id="sym-1094000"></a>

## UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::RegisterAutoSizeTimer

Source/Editor/Sequencer/Private/SimpleView/SimpleViewTabAutosizeHelper.h, строка 38 · prototype

```
void UE::Sequencer::SimpleView::FSimpleViewTabAutosizeHelper::RegisterAutoSizeTimer(const TSharedRef<SDockTab> & InDockTab)
```

[Разбор связанной реализации](symbols-1094.md#sym-1093985)

