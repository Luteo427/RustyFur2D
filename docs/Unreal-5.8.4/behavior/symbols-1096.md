# Записи 1095001–1096000

[По модулям](README.md) · [Предыдущий том](symbols-1095.md) · [Следующий том](symbols-1097.md)

<a id="sym-1095001"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::SetTransformKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1358 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::SetTransformKey(const EMovieSceneTransformChannel InChannel)
```

AST · строки 1358–1414

```
1360 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
1361 Если (!Sequencer.IsValid() || Sequencer->IsReadOnly())
1363   Завершает вызов без значения
1366 Объявляет — const bool bCanKeySelectedActors = ShouldKeySelectedActorsForDisplayMode(*this);
1367 Объявляет — const bool bUseSelectedActorKeyingPath = bCanKeySelectedActors && (GetKeyDisplay() == ETimelineKeyDisplay::Selected || HasSelectedUnboundObjectsForAddKey(*this));
1370 Если (bUseSelectedActorKeyingPath)
1372   Вызывает Sequencer->AddTransformKeysForSelectedObjectsInternal(InChannel)
1373   Завершает вызов без значения
1376 Объявляет — const TSet<TWeakViewModelPtr<FChannelModel>> ChannelModels = GetDisplayModeChannelModelsToKey(*this, !bUseSelectedActorKeyingPath);
1377 Если (!ChannelModels.IsEmpty())
1379   Объявляет — const TSet<TWeakViewModelPtr<FChannelModel>> TransformChannelModels = KeyHelperUtils::GetTransformChannelModels(ChannelModels, InChannel);
1380   Объявляет — const TSet<FGuid> TargetObjectBindingGuids = TransformChannelModels.IsEmpty() ? ToolableTimelineClipboard::GetObjectBindingGuidsFromChannelModels(ChannelModels) : TSet<FGuid>();
1383   Если (!TransformChannelModels.IsEmpty() || !TargetObjectBindingGuids.IsEmpty())
1385     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetTransformKey_Transaction", "Set Transform Key"));
1387     Если (!TransformChannelModels.IsEmpty())
1389       Объявляет — const FFrameNumber KeyTime = Sequencer->GetLocalTime().Time.FrameNumber;
1390       Вызывает FAddKeyOperation::FromChannelModels(TransformChannelModels).Commit(KeyTime, *Sequencer)
1392     Иначе
1394       Перебор — for (const FGuid& ObjectBindingGuid : TargetObjectBindingGuids)
1396         Перебор — for (const TWeakObjectPtr<>& WeakObject : Sequencer->FindObjectsInCurrentSequence(ObjectBindingGuid))
1398           Если (UObject* const Object = WeakObject.Get())
1400             Вызывает MovieSceneToolHelpers::AddTransformKeysForObject(Object, InChannel)
1407   Завершает вызов без значения
1410 Если (bCanKeySelectedActors)
1412   Вызывает Sequencer->AddTransformKeysForSelectedObjectsInternal(InChannel)
```

<a id="sym-1095002"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSetTransformKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1416 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSetTransformKey(const EMovieSceneTransformChannel InChannel) const
```

AST · строки 1416–1444

```
1418 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
1419 Если (!Sequencer.IsValid() || Sequencer->IsReadOnly())
1421   Возвращает false
1424 Объявляет — const bool bCanKeySelectedActors = ShouldKeySelectedActorsForDisplayMode(*this);
1425 Объявляет — const bool bUseSelectedActorKeyingPath = bCanKeySelectedActors && (GetKeyDisplay() == ETimelineKeyDisplay::Selected || HasSelectedUnboundObjectsForAddKey(*this));
1427 Объявляет — const bool bCanAddSelectedActorTransformKey = bCanKeySelectedActors && Sequencer->CanAddTransformKeysForSelectedObjectsInternal(InChannel);
1430 Если (bUseSelectedActorKeyingPath && bCanAddSelectedActorTransformKey)
1432   Возвращает true
1435 Объявляет — const TSet<TWeakViewModelPtr<FChannelModel>> KeyableChannelModels = GetDisplayModeChannelModelsToKey(*this, !bUseSelectedActorKeyingPath);
1436 Объявляет — const TSet<TWeakViewModelPtr<FChannelModel>> TransformChannelModels = KeyHelperUtils::GetTransformChannelModels(KeyableChannelModels, InChannel);
1437 Если (KeyHelperUtils::HasKeyableChannelModels(TransformChannelModels))
1439   Возвращает true
1442 Объявляет — const TSet<FGuid> ObjectBindingGuids = ToolableTimelineClipboard::GetObjectBindingGuidsFromChannelModels(KeyableChannelModels);
1443 Возвращает !ObjectBindingGuids.IsEmpty() || bCanAddSelectedActorTransformKey
```

<a id="sym-1095003"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::DeleteTransformKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1446 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::DeleteTransformKey(const EMovieSceneTransformChannel InChannel)
```

AST · строки 1446–1474

```
1448 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
1449 Если (!Sequencer.IsValid())
1451   Завершает вызов без значения
1454 Объявляет — const TSet<TWeakViewModelPtr<FChannelModel>> KeyableChannelModels = GetChannelModelsToKey(*this);
1455 Если (KeyableChannelModels.IsEmpty())
1457   Завершает вызов без значения
1460 Объявляет — const TSet<TWeakViewModelPtr<FChannelModel>> TransformChannelModels = KeyHelperUtils::GetTransformChannelModels(KeyableChannelModels, InChannel);
1461 Если (TransformChannelModels.IsEmpty())
1463   Завершает вызов без значения
1466 Объявляет — const FFrameNumber KeyTime = Sequencer->GetLocalTime().Time.FrameNumber;
1467 Если (!KeyHelperUtils::HasKeysAtTime(TransformChannelModels, KeyTime))
1469   Завершает вызов без значения
1472 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteTransformKey_Transaction", "Delete Transform Key"));
1473 Вызывает KeyHelperUtils::DeleteKeysAtTime(*Sequencer, TransformChannelModels, KeyTime)
```

<a id="sym-1095004"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanDeleteTransformKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1476 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanDeleteTransformKey(const EMovieSceneTransformChannel InChannel) const
```

AST · строки 1476–1491

```
1478 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
1479 Если (!Sequencer.IsValid() || Sequencer->IsReadOnly())
1481   Возвращает false
1484 Объявляет — const TSet<TWeakViewModelPtr<FChannelModel>> TransformChannelModels = KeyHelperUtils::GetTransformChannelModels(GetChannelModelsToKey(*this), InChannel);
1485 Если (TransformChannelModels.IsEmpty())
1487   Возвращает false
1490 Возвращает KeyHelperUtils::HasKeysAtTime(TransformChannelModels, Sequencer->GetLocalTime().Time.FrameNumber)
```

<a id="sym-1095005"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::FlattenTangents

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1493 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::FlattenTangents()
```

AST · строки 1493–1496

```
1495 Вызывает ExecuteCurveEditorAction(FCurveEditorCommands::Get().FlattenTangents)
```

<a id="sym-1095006"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanFlattenTangents

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1498 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanFlattenTangents() const
```

Возвращает результат HasToolRangeKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1498–1501

```
1500 Возвращает HasToolRangeKeys()
```

<a id="sym-1095007"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::StraightenTangents

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1503 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::StraightenTangents()
```

AST · строки 1503–1506

```
1505 Вызывает ExecuteCurveEditorAction(FCurveEditorCommands::Get().StraightenTangents)
```

<a id="sym-1095008"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanStraightenTangents

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1508 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanStraightenTangents() const
```

Возвращает результат HasToolRangeKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1508–1511

```
1510 Возвращает HasToolRangeKeys()
```

<a id="sym-1095009"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::SmartSnapKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1513 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::SmartSnapKeys()
```

AST · строки 1513–1516

```
1515 Вызывает ExecuteCurveEditorAction(FCurveEditorCommands::Get().SmartSnapKeys)
```

<a id="sym-1095010"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSmartSnapKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1518 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSmartSnapKeys() const
```

Возвращает результат HasToolRangeKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1518–1521

```
1520 Возвращает HasToolRangeKeys()
```

<a id="sym-1095011"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::SetSelectionRangeFromToolRange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1523 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::SetSelectionRangeFromToolRange()
```

AST · строки 1523–1536

```
1525 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
1526 Если (!Sequencer.IsValid())
1528   Завершает вызов без значения
1531 Объявляет — const TSharedPtr<FToolableTimelineBaseTool> ActiveTool = GetActiveTool();
1532 Если (ActiveTool.IsValid() && ActiveTool->HasValidToolRange())
1534   Вызывает Sequencer->SetSelectionRange(ActiveTool->GetToolRange())
```

<a id="sym-1095012"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSetSelectionRangeFromToolRange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1538 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSetSelectionRangeFromToolRange() const
```

AST · строки 1538–1542

```
1540 Объявляет — const TSharedPtr<FToolableTimelineBaseTool> ActiveTool = GetActiveTool();
1541 Возвращает ActiveTool.IsValid() && ActiveTool->HasValidToolRange()
```

<a id="sym-1095013"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::Internal_DeleteSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1544 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::Internal_DeleteSelectedKeys()
```

AST · строки 1544–1685

```
1546 Объявляет — const TSharedPtr<FSequencer> Sequencer = GetSequencer();
1547 Если (!Sequencer.IsValid())
1549   Возвращает false
1552 Объявляет — const FFrameNumber CurrentTime = Sequencer->GetLocalTime().Time.FloorToFrame();
1553 Объявляет — TSet<UObject*> ModifiedObjects;
1554 Объявляет — bool bAnythingRemoved = false;
1556 Объявляет — const TSet<FSequencerSelectedKey>& SelectedKeys = GetKeySelection().GetSelectedKeys();
1557 Если (!SelectedKeys.IsEmpty())
1559   Объявляет — TMap<TSharedPtr<FChannelModel>, TArray<FKeyHandle>> KeysByChannel;
1561   Перебор — for (const FSequencerSelectedKey& SelectedKey : SelectedKeys)
1563     Объявляет — const TSharedPtr<FChannelModel> ChannelModel = SelectedKey.WeakChannel.Pin();
1564     Если (!ChannelModel.IsValid())
1566       Переходит к следующей итерации — continue;
1569     Вызывает KeysByChannel.FindOrAdd(ChannelModel).Add(SelectedKey.KeyHandle)
1572   Перебор — for (const TPair<TSharedPtr<FChannelModel>, TArray<FKeyHandle>>& Pair : KeysByChannel)
1574     Объявляет — const TSharedPtr<FChannelModel>& ChannelModel = Pair.Key;
1575     Если (!ChannelModel.IsValid())
1577       Переходит к следующей итерации — continue;
1580     Объявляет — UMovieSceneSection* const Section = ChannelModel->GetSection();
1581     Если (!Section || Section->IsReadOnly())
1583       Переходит к следующей итерации — continue;
1586     Объявляет — const TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea();
1587     Если (!KeyArea.IsValid() || Pair.Value.IsEmpty())
1589       Переходит к следующей итерации — continue;
1592     Объявляет — UObject* Owner = ChannelModel->GetOwningObject();
1593     Если (!Owner)
1595       Записывает в Owner значение Section
1598     Если (Owner && !ModifiedObjects.Contains(Owner))
1600       Вызывает Owner->Modify()
1601       Вызывает ModifiedObjects.Add(Owner)
1604     Вызывает KeyArea->DeleteKeys(Pair.Value, CurrentTime)
1605     Записывает в bAnythingRemoved значение true
1608   Если (bAnythingRemoved)
1610     Вызывает TimeSliderController->InvalidateKeyRendererCache()
1613   Возвращает bAnythingRemoved
1616 Объявляет — const TRange<FFrameNumber> DeleteRange = TimeSliderController->GetScrubWholeFrameRange();
1618 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : GetChannelModels())
1620   Объявляет — const TSharedPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
1621   Если (!ChannelModel.IsValid())
1623     Переходит к следующей итерации — continue;
1626   Объявляет — UMovieSceneSection* const Section = ChannelModel->GetSection();
1627   Если (!Section || Section->IsReadOnly())
1629     Переходит к следующей итерации — continue;
1632   Объявляет — const TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea();
1633   Если (!KeyArea.IsValid())
1635     Переходит к следующей итерации — continue;
1638   Объявляет — TArray<FKeyHandle> KeyHandles;
1639   Вызывает KeyArea->GetKeyHandles(KeyHandles, DeleteRange)
1640   Если (KeyHandles.IsEmpty())
1642     Переходит к следующей итерации — continue;
1645   Объявляет — TArray<FFrameNumber> KeyTimes;
1646   Вызывает KeyTimes.SetNumUninitialized(KeyHandles.Num())
1647   Вызывает KeyArea->GetKeyTimes(KeyHandles, KeyTimes)
1649   Объявляет — TArray<FKeyHandle> MatchingKeyHandles;
1650   Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyHandles.Num(); ++KeyIndex)
1652     Если (KeyTimes[KeyIndex] == CurrentTime)
1654       Вызывает MatchingKeyHandles.Add(KeyHandles[KeyIndex])
1658   Если (MatchingKeyHandles.IsEmpty())
1660     Переходит к следующей итерации — continue;
1663   Объявляет — UObject* Owner = ChannelModel->GetOwningObject();
1664   Если (!Owner)
1666     Записывает в Owner значение Section
1669   Если (Owner && !ModifiedObjects.Contains(Owner))
1671     Вызывает Owner->Modify()
1672     Вызывает ModifiedObjects.Add(Owner)
1675   Вызывает KeyArea->DeleteKeys(MatchingKeyHandles, CurrentTime)
1676   Записывает в bAnythingRemoved значение true
1679 Если (bAnythingRemoved)
1681   Вызывает TimeSliderController->InvalidateKeyRendererCache()
1684 Возвращает bAnythingRemoved
```

<a id="sym-1095014"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ShouldRecacheChannelsForDataChange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.cpp, строка 1687 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::ShouldRecacheChannelsForDataChange(const EMovieSceneDataChangeType InChangeType) const
```

AST · строки 1687–1715

```
1689 Выбор ветви — switch (InChangeType)
1691   Ветка EMovieSceneDataChangeType::TrackValueChanged
1692   Ветка EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately
1693     Если (!ChannelFilters.IsEmpty())
1695       Возвращает true
1698     Если (const TSharedPtr<FSequencer> Sequencer = GetSequencer())
1700       Возвращает Sequencer->GetFilterBar()->ShouldUpdateOnTrackValueChanged()
1703     Возвращает false
1705   Ветка EMovieSceneDataChangeType::MovieSceneStructureItemAdded
1706   Ветка EMovieSceneDataChangeType::MovieSceneStructureItemRemoved
1707   Ветка EMovieSceneDataChangeType::MovieSceneStructureItemsChanged
1708   Ветка EMovieSceneDataChangeType::ActiveMovieSceneChanged
1709   Ветка EMovieSceneDataChangeType::RefreshAllImmediately
1710   Ветка EMovieSceneDataChangeType::Unknown
1711   Ветка EMovieSceneDataChangeType::RefreshTree
1712   Ветка default
1713     Возвращает true
```

<a id="sym-1095015"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::FPrivateToken::FPrivateToken

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 59 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimeline::FPrivateToken::FPrivateToken(const TWeakPtr<FSequencer> & InWeakSequencer,const FTimeSliderArgs & InTimeSliderArgs,const FTimeRangeArgs & InTimeRangeArgs)
```

AST · строки 59–65

```
62 Инициализирует — : WeakSequencer(InWeakSequencer) , TimeSliderArgs(InTimeSliderArgs) , TimeRangeArgs(InTimeRangeArgs)
65 Пустое тело функции.
```

<a id="sym-1095016"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 75 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimeline::DECLARE_MULTICAST_DELEGATE_OneParam(FOnChannelModelsChanged,const TSet<TWeakViewModelPtr<FChannelModel>> &)
```

Границы Ctags · строки 75–87

```
82 Объявляет — const TSharedRef<TToolType> NewInstance = MakeShared<TToolType>( FPrivateToken(InWeakSequencer, InTimeSliderArgs, InTimeRangeArgs) );
85 Вызывает NewInstance->Initialize()
86 Возвращает NewInstance
```

<a id="sym-1095017"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::FToolableTimeline

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 89 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimeline::FToolableTimeline(const FPrivateToken & InToken)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094942)

<a id="sym-1095018"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::~FToolableTimeline

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 90 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimeline::~FToolableTimeline()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094943)

<a id="sym-1095019"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::Initialize

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 92 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::Initialize()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094944)

<a id="sym-1095020"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::Shutdown

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 93 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::Shutdown()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094948)

<a id="sym-1095021"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::BindCommands

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 95 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::BindCommands()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094949)

<a id="sym-1095022"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::UnbindCommands

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 96 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::UnbindCommands()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094950)

<a id="sym-1095023"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GenerateWidget

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 98 · prototype

```
TSharedRef<SWidget> UE::Sequencer::ToolableTimeline::FToolableTimeline::GenerateWidget()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094961)

<a id="sym-1095024"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::FindToolFactory

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 106 · function

```
TSharedPtr<TToolType> UE::Sequencer::ToolableTimeline::FToolableTimeline::FindToolFactory()
```

AST · строки 106–116

```
108 Перебор — for (const TSharedRef<IToolableTimelineToolFactory>& Factory : ToolFactories)
110   Если (Factory->GetIdentifier() == TToolType::StaticToolId)
112     Возвращает StaticCastSharedRef<TToolType>(Factory)
115 Возвращает nullptr
```

<a id="sym-1095025"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::HasToolFactory

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 125 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::HasToolFactory()
```

AST · строки 125–128

```
127 Возвращает FindToolFactory<TToolType>().IsValid()
```

<a id="sym-1095026"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::AddToolFactory

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 143 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::AddToolFactory()
```

AST · строки 143–159

```
145 Если (!HasToolFactory<TToolType>())
147   Объявляет — const TSharedRef<TToolType> NewFactory = MakeShared<TToolType>();
148   Объявляет — const int32 NumAdded = ToolFactories.Add(NewFactory);
150   Вызывает ToolFactories.Sort([](const TSharedRef<IToolableTimelineToolFactory>& InA , const TSharedRef<IToolableTimelineToolFactory>& InB) { return InA->GetPriority() < InB->GetPriority(); })
156   Возвращает NumAdded > 0
158 Возвращает false
```

<a id="sym-1095027"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::AddToolFactory::__anon837089160102

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 152 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimeline::AddToolFactory::__anon837089160102(const TSharedRef<IToolableTimelineToolFactory>& InA , const TSharedRef<IToolableTimelineToolFactory>& InB)
```

Лямбда AST · строки 152–154

```
150 Захват лямбды — []
153 Возвращает InA->GetPriority() < InB->GetPriority()
```

<a id="sym-1095028"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::RemoveToolFactory

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 172 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::RemoveToolFactory()
```

AST · строки 172–180

```
174 Если (const TSharedPtr<IToolableTimelineToolFactory> Factory = FindToolFactory<TToolType>())
176   Объявляет — const int32 NumRemoved = ToolFactories.Remove(Factory.ToSharedRef());
177   Возвращает NumRemoved > 0
179 Возвращает false
```

<a id="sym-1095029"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::NotifyToolActivated

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 182 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::NotifyToolActivated()
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1095030"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::NotifyToolDeactivated

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 183 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::NotifyToolDeactivated()
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-1095031"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetChannelFilters

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 185 · prototype

```
TArray<FRegisteredChannelFilter> & UE::Sequencer::ToolableTimeline::FToolableTimeline::GetChannelFilters()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094952)

<a id="sym-1095032"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetChannelFilters

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 186 · prototype

```
const TArray<FRegisteredChannelFilter> & UE::Sequencer::ToolableTimeline::FToolableTimeline::GetChannelFilters() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094953)

<a id="sym-1095033"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::AddChannelFilter

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 187 · prototype

```
FDelegateHandle UE::Sequencer::ToolableTimeline::FToolableTimeline::AddChannelFilter(FChannelFilterFunction & InFilterFunction)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094954)

<a id="sym-1095034"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::RemoveChannelFilter

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 188 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::RemoveChannelFilter(const FDelegateHandle & InDelegateHandle)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094955)

<a id="sym-1095035"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::PassesChannelFilters

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 189 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::PassesChannelFilters(const FChannelModel & InChannelModel) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094957)

<a id="sym-1095036"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetSequencer

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 191 · prototype

```
TSharedPtr<FSequencer> UE::Sequencer::ToolableTimeline::FToolableTimeline::GetSequencer() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094958)

<a id="sym-1095037"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetSequencerSettings

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 192 · prototype

```
USequencerSettings * UE::Sequencer::ToolableTimeline::FToolableTimeline::GetSequencerSettings() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094959)

<a id="sym-1095038"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetTabManager

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 193 · prototype

```
TSharedPtr<FTabManager> UE::Sequencer::ToolableTimeline::FToolableTimeline::GetTabManager() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094960)

<a id="sym-1095039"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetTimeRangeArgs

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 195 · function

```
FTimeRangeArgs & UE::Sequencer::ToolableTimeline::FToolableTimeline::GetTimeRangeArgs()
```

Границы Ctags · строки 195–195

```
195 Возвращает TimeRangeArgs
```

<a id="sym-1095040"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetCommandList

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 197 · function

```
TSharedRef<FUICommandList> UE::Sequencer::ToolableTimeline::FToolableTimeline::GetCommandList() const
```

AST · строки 197–197

```
197 Возвращает CommandList
```

<a id="sym-1095041"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetTimelineSettings

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 199 · function

```
UToolableTimelineSettings & UE::Sequencer::ToolableTimeline::FToolableTimeline::GetTimelineSettings() const
```

Границы Ctags · строки 199–199

```
199 Возвращает *TimelineSettings.Get()
```

<a id="sym-1095042"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetTimeSliderController

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 201 · function

```
TSharedRef<FToolableTimeSliderController> UE::Sequencer::ToolableTimeline::FToolableTimeline::GetTimeSliderController() const
```

AST · строки 201–201

```
201 Возвращает TimeSliderController
```

<a id="sym-1095043"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetTrackAreaViewModel

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 202 · function

```
TSharedRef<FTrackAreaViewModel> UE::Sequencer::ToolableTimeline::FToolableTimeline::GetTrackAreaViewModel() const
```

AST · строки 202–202

```
202 Возвращает TrackAreaViewModel
```

<a id="sym-1095044"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetWidget

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 204 · prototype

```
TSharedPtr<SToolableTimeline> UE::Sequencer::ToolableTimeline::FToolableTimeline::GetWidget() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094962)

<a id="sym-1095045"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetKeyDisplay

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 206 · prototype

```
ETimelineKeyDisplay UE::Sequencer::ToolableTimeline::FToolableTimeline::GetKeyDisplay() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094967)

<a id="sym-1095046"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::IsKeyDisplay

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 207 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::IsKeyDisplay(const ETimelineKeyDisplay InKeyDisplay) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094968)

<a id="sym-1095047"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::SetKeyDisplay

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 208 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::SetKeyDisplay(const ETimelineKeyDisplay InKeyDisplay)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094969)

<a id="sym-1095048"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ZoomToFit

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 210 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::ZoomToFit()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094971)

<a id="sym-1095049"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ScrubToFrame

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 211 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::ScrubToFrame()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094972)

<a id="sym-1095050"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::DeactivateActiveTool

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 212 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::DeactivateActiveTool()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094973)

<a id="sym-1095051"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::RequestRecacheChannels

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 214 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::RequestRecacheChannels()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094974)

<a id="sym-1095052"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetActiveTool

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 216 · prototype

```
TSharedPtr<FToolableTimelineBaseTool> UE::Sequencer::ToolableTimeline::FToolableTimeline::GetActiveTool() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094975)

<a id="sym-1095053"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ActiveToolAs

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 219 · function

```
TSharedPtr<TToolType> UE::Sequencer::ToolableTimeline::FToolableTimeline::ActiveToolAs() const
```

AST · строки 219–222

```
221 Возвращает StaticCastSharedPtr<TToolType>(GetActiveTool())
```

<a id="sym-1095054"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetChannelModels

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 224 · prototype

```
const TSet<TWeakViewModelPtr<FChannelModel>> & UE::Sequencer::ToolableTimeline::FToolableTimeline::GetChannelModels() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094976)

<a id="sym-1095055"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetChannelModelsSerialNumber

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 226 · function

```
uint32 UE::Sequencer::ToolableTimeline::FToolableTimeline::GetChannelModelsSerialNumber() const
```

AST · строки 226–226

```
226 Возвращает ChannelModelsSerialNumber
```

<a id="sym-1095056"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::OnChannelModelsChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 228 · function

```
FOnChannelModelsChanged & UE::Sequencer::ToolableTimeline::FToolableTimeline::OnChannelModelsChanged()
```

Границы Ctags · строки 228–228

```
228 Возвращает ChannelModelsChangedEvent
```

<a id="sym-1095057"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetScrubRangeKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 230 · prototype

```
TSet<FSequencerSelectedKey> UE::Sequencer::ToolableTimeline::FToolableTimeline::GetScrubRangeKeys() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094978)

<a id="sym-1095058"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetKeySelection

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 232 · function

```
FToolableTimelineKeySelection & UE::Sequencer::ToolableTimeline::FToolableTimeline::GetKeySelection()
```

Границы Ctags · строки 232–232

```
232 Возвращает KeySelection
```

<a id="sym-1095059"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetKeySelection

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 233 · function

```
const FToolableTimelineKeySelection & UE::Sequencer::ToolableTimeline::FToolableTimeline::GetKeySelection() const
```

Границы Ctags · строки 233–233

```
233 Возвращает KeySelection
```

<a id="sym-1095060"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::SyncSelectionToSequencerAndCurveEditor

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 235 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::SyncSelectionToSequencerAndCurveEditor()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094977)

<a id="sym-1095061"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CenterFrameOnScreen

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 243 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::CenterFrameOnScreen(const double InNewValue,const bool bInCenterScrubPosition=false)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094979)

Комментарий исходника

```
Centers a frame on the screen to ensure it is properly visible within the viewport.

@param InNewValue Frame to be centered on the screen
@param bInCenterScrubPosition Optionally centers the scrub position as well
```

<a id="sym-1095062"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::SelectAllKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 245 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::SelectAllKeys()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094988)

<a id="sym-1095063"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteSetKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 247 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteSetKeyCommand()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094989)

<a id="sym-1095064"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteSetKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 248 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteSetKeyCommand() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094990)

<a id="sym-1095065"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteTransformKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 250 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteTransformKeyCommand()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094991)

<a id="sym-1095066"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteTransformKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 251 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteTransformKeyCommand(const EMovieSceneTransformChannel InChannel)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094992)

<a id="sym-1095067"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteTransformKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 253 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteTransformKeyCommand() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094993)

<a id="sym-1095068"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteTransformKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 254 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteTransformKeyCommand(const EMovieSceneTransformChannel InChannel) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094994)

<a id="sym-1095069"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteDeleteTransformKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 256 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteDeleteTransformKeyCommand(const EMovieSceneTransformChannel InChannel)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094995)

<a id="sym-1095070"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteDeleteTransformKeyCommand

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 257 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanExecuteDeleteTransformKeyCommand(const EMovieSceneTransformChannel InChannel) const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094996)

<a id="sym-1095071"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::RecacheChannelModels

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 262 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::RecacheChannelModels()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094951)

<a id="sym-1095072"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::GetAllChannelKeyTimes

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 273 · prototype

```
TArray<FFrameNumber> UE::Sequencer::ToolableTimeline::FToolableTimeline::GetAllChannelKeyTimes() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094970)

Комментарий исходника

```
Retrieves all unique key times for every cached channel associated with the timeline.

This method iterates through all cached channels, collects key times from valid key areas,
ensures uniqueness, and sorts the key times. The result includes all key times from
available channels.

@return An array of sorted, unique frame numbers representing all key times within the timeline's channels.
```

<a id="sym-1095073"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteCurveEditorAction

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 282 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::ExecuteCurveEditorAction(const TSharedPtr<const FUICommandInfo> & InCommand)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094997)

Комментарий исходника

```
Sync curve editor selection to the tool range and executes a curve editor action
corresponding to the provided UI command.

@param InCommand A shared pointer to the UI command information to execute.
@return True if the command was executed successfully; false otherwise.
```

<a id="sym-1095074"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::HasToolRangeKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 284 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::HasToolRangeKeys() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094998)

<a id="sym-1095075"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CutSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 286 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::CutSelectedKeys()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094980)

<a id="sym-1095076"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanCutSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 287 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanCutSelectedKeys() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094981)

<a id="sym-1095077"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CopySelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 289 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::CopySelectedKeys()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094982)

<a id="sym-1095078"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanCopySelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 290 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanCopySelectedKeys() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094983)

<a id="sym-1095079"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::PasteSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 292 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::PasteSelectedKeys()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094984)

<a id="sym-1095080"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanPasteSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 293 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanPasteSelectedKeys() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094985)

<a id="sym-1095081"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::DeleteSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 295 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::DeleteSelectedKeys()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094986)

<a id="sym-1095082"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanDeleteSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 296 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanDeleteSelectedKeys() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1094987)

<a id="sym-1095083"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::SetKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 298 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::SetKey()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094999)

<a id="sym-1095084"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSetKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 299 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSetKey() const
```

[Разбор связанной реализации](symbols-1095.md#sym-1095000)

<a id="sym-1095085"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::SetTransformKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 301 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::SetTransformKey(const EMovieSceneTransformChannel InChannel=EMovieSceneTransformChannel::All)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095001)

<a id="sym-1095086"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSetTransformKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 302 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSetTransformKey(const EMovieSceneTransformChannel InChannel=EMovieSceneTransformChannel::All) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095002)

<a id="sym-1095087"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::DeleteTransformKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 304 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::DeleteTransformKey(const EMovieSceneTransformChannel InChannel)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095003)

<a id="sym-1095088"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanDeleteTransformKey

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 305 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanDeleteTransformKey(const EMovieSceneTransformChannel InChannel) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095004)

<a id="sym-1095089"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::FlattenTangents

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 307 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::FlattenTangents()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095005)

<a id="sym-1095090"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanFlattenTangents

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 308 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanFlattenTangents() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095006)

<a id="sym-1095091"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::StraightenTangents

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 310 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::StraightenTangents()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095007)

<a id="sym-1095092"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanStraightenTangents

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 311 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanStraightenTangents() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095008)

<a id="sym-1095093"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::SmartSnapKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 313 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::SmartSnapKeys()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095009)

<a id="sym-1095094"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSmartSnapKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 314 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSmartSnapKeys() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095010)

<a id="sym-1095095"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::SetSelectionRangeFromToolRange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 316 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::SetSelectionRangeFromToolRange()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095011)

<a id="sym-1095096"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSetSelectionRangeFromToolRange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 317 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::CanSetSelectionRangeFromToolRange() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095012)

<a id="sym-1095097"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::Internal_DeleteSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 319 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::Internal_DeleteSelectedKeys()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095013)

<a id="sym-1095098"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::ShouldRecacheChannelsForDataChange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 321 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimeline::ShouldRecacheChannelsForDataChange(const EMovieSceneDataChangeType InChangeType) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095014)

<a id="sym-1095099"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::HandleMovieSceneDataChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 377 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::HandleMovieSceneDataChanged(const EMovieSceneDataChangeType InChangeType)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094963)

<a id="sym-1095100"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::HandleChannelChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 379 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::HandleChannelChanged(const TArray<FFrameNumber> & InFrames,const FMovieSceneChannelMetaData * InMetaData,UMovieSceneSection * InSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1095101"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::HandlePinStateChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 381 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::HandlePinStateChanged(const TViewModelPtr<IPinnableExtension> & InPinnableExtension,const bool bInPinned)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094964)

<a id="sym-1095102"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::HandleTimelineSettingsChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 383 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::HandleTimelineSettingsChanged(UObject * const InObject,FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-1095.md#sym-1094965)

<a id="sym-1095103"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimeline::HandleOutlinerSelectionChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimeline.h, строка 385 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimeline::HandleOutlinerSelectionChanged()
```

[Разбор связанной реализации](symbols-1095.md#sym-1094966)

<a id="sym-1095104"></a>

## UE::Sequencer::ToolableTimelineClipboard::FToolableTimelineChannelClipboardIdentifier::operator ==

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 17 · function

```
bool UE::Sequencer::ToolableTimelineClipboard::FToolableTimelineChannelClipboardIdentifier::operator ==(const FToolableTimelineChannelClipboardIdentifier & InOther) const
```

AST · строки 17–24

```
19 Возвращает Section == InOther.Section && OwningObject == InOther.OwningObject && ObjectBindingGuid == InOther.ObjectBindingGuid && TrackClassName == InOther.TrackClassName && ChannelName == InOther.ChannelName
```

<a id="sym-1095105"></a>

## UE::Sequencer::ToolableTimelineClipboard::FToolableTimelineClipboard::IsEmpty

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 26 · function

```
bool UE::Sequencer::ToolableTimelineClipboard::FToolableTimelineClipboard::IsEmpty() const
```

Возвращает результат Entries.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает Entries.IsEmpty()
```

<a id="sym-1095106"></a>

## UE::Sequencer::ToolableTimelineClipboard::TryMakeClipboardChannelContext

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 39 · function

```
bool UE::Sequencer::ToolableTimelineClipboard::TryMakeClipboardChannelContext(const TSharedPtr<FChannelModel> & InChannelModel,const bool bInRequireWritableSection,FClipboardChannelContext & OutContext)
```

AST · строки 39–64

```
42 Если (!InChannelModel.IsValid())
44   Возвращает false
47 Объявляет — UMovieSceneSection* const Section = InChannelModel->GetSection();
48 Если (!Section || (bInRequireWritableSection && Section->IsReadOnly()))
50   Возвращает false
53 Объявляет — const TSharedPtr<IKeyArea> KeyArea = InChannelModel->GetKeyArea();
54 Если (!KeyArea.IsValid())
56   Возвращает false
59 Записывает в OutContext.ChannelModel значение InChannelModel
60 Записывает в OutContext.Section значение Section
61 Записывает в OutContext.KeyArea значение KeyArea
63 Возвращает true
```

<a id="sym-1095107"></a>

## UE::Sequencer::ToolableTimelineClipboard::EnumerateClipboardChannels

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 67 · function

```
void UE::Sequencer::ToolableTimelineClipboard::EnumerateClipboardChannels(const ToolableTimeline::FToolableTimeline & InTimeline,const bool bInRequireWritableSection,TCallback && InCallback)
```

AST · строки 67–78

```
70 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : InTimeline.GetChannelModels())
72   Объявляет — FClipboardChannelContext Context;
73   Если (TryMakeClipboardChannelContext(WeakChannelModel.Pin(), bInRequireWritableSection, Context))
75     Вызывает InCallback(Context)
```

<a id="sym-1095108"></a>

## UE::Sequencer::ToolableTimelineClipboard::EnumerateKeysByChannel

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 81 · function

```
void UE::Sequencer::ToolableTimelineClipboard::EnumerateKeysByChannel(const TMap<TSharedPtr<FChannelModel>,TArray<FKeyHandle>> & InKeysByChannel,TCallback && InCallback)
```

AST · строки 81–99

```
83 Перебор — for (const TPair<TSharedPtr<FChannelModel>, TArray<FKeyHandle>>& Pair : InKeysByChannel)
85   Объявляет — const TSharedPtr<FChannelModel>& ChannelModel = Pair.Key;
86   Если (!ChannelModel.IsValid())
88     Переходит к следующей итерации — continue;
91   Объявляет — const TArray<FKeyHandle>& KeyHandles = Pair.Value;
92   Если (KeyHandles.IsEmpty())
94     Переходит к следующей итерации — continue;
97   Вызывает InCallback(ChannelModel, KeyHandles)
```

<a id="sym-1095109"></a>

## UE::Sequencer::ToolableTimelineClipboard::GetSelectedKeysByChannel

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 101 · function

```
TMap<TSharedPtr<FChannelModel>,TArray<FKeyHandle>> UE::Sequencer::ToolableTimelineClipboard::GetSelectedKeysByChannel(const ToolableTimeline::FToolableTimeline & InTimeline)
```

AST · строки 101–117

```
103 Объявляет — TMap<TSharedPtr<FChannelModel>, TArray<FKeyHandle>> OutKeysByChannel;
105 Перебор — for (const FSequencerSelectedKey& SelectedKey : InTimeline.GetKeySelection().GetSelectedKeys())
107   Объявляет — const TSharedPtr<FChannelModel> ChannelModel = SelectedKey.WeakChannel.Pin();
108   Если (!ChannelModel.IsValid())
110     Переходит к следующей итерации — continue;
113   Вызывает OutKeysByChannel.FindOrAdd(ChannelModel).Add(SelectedKey.KeyHandle)
116 Возвращает OutKeysByChannel
```

<a id="sym-1095110"></a>

## UE::Sequencer::ToolableTimelineClipboard::GetChannelTrack

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 119 · function

```
UMovieSceneTrack * UE::Sequencer::ToolableTimelineClipboard::GetChannelTrack(const FChannelModel & InChannelModel)
```

AST · строки 119–132

```
121 Если (const TViewModelPtr<ITrackExtension> TrackModel = InChannelModel.FindAncestorOfType<ITrackExtension>(true))
123   Возвращает TrackModel->GetTrack()
126 Если (const UMovieSceneSection* const Section = InChannelModel.GetSection())
128   Возвращает Section->GetTypedOuter<UMovieSceneTrack>()
131 Возвращает nullptr
```

<a id="sym-1095111"></a>

## UE::Sequencer::ToolableTimelineClipboard::BuildChannelClipboardIdentifier

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 134 · function

```
FToolableTimelineChannelClipboardIdentifier UE::Sequencer::ToolableTimelineClipboard::BuildChannelClipboardIdentifier(const FChannelModel & InChannelModel)
```

AST · строки 134–149

```
136 Объявляет — FToolableTimelineChannelClipboardIdentifier Identifier;
137 Записывает в Identifier.Section значение InChannelModel.GetSection()
138 Записывает в Identifier.OwningObject значение InChannelModel.GetOwningObject()
139 Записывает в Identifier.ObjectBindingGuid значение GetObjectBindingGuid(InChannelModel)
140 Записывает в Identifier.ChannelName значение InChannelModel.GetKeyArea().IsValid() ? InChannelModel.GetKeyArea()->GetName() : NAME_None
143 Если (const UMovieSceneTrack* Track = GetChannelTrack(InChannelModel))
145   Записывает в Identifier.TrackClassName значение Track->GetClass()->GetFName()
148 Возвращает Identifier
```

<a id="sym-1095112"></a>

## UE::Sequencer::ToolableTimelineClipboard::DoesClipboardIdentifierMatchChannel

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 151 · function

```
bool UE::Sequencer::ToolableTimelineClipboard::DoesClipboardIdentifierMatchChannel(const FToolableTimelineChannelClipboardIdentifier & InIdentifier,const FChannelModel & InChannelModel)
```

AST · строки 151–154

```
153 Возвращает InIdentifier == BuildChannelClipboardIdentifier(InChannelModel)
```

<a id="sym-1095113"></a>

## UE::Sequencer::ToolableTimelineClipboard::GetScrubFrameKeysByChannel

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 156 · function

```
TMap<TSharedPtr<FChannelModel>,TArray<FKeyHandle>> UE::Sequencer::ToolableTimelineClipboard::GetScrubFrameKeysByChannel(const ToolableTimeline::FToolableTimeline & InTimeline)
```

AST · строки 156–175

```
158 Объявляет — const TRange<FFrameNumber> ScrubRange = InTimeline.GetTimeSliderController()->GetScrubWholeFrameRange();
160 Объявляет — TMap<TSharedPtr<FChannelModel>, TArray<FKeyHandle>> OutKeysByChannel;
162 Вызывает EnumerateClipboardChannels(InTimeline, false , [&OutKeysByChannel, &ScrubRange](const FClipboardChannelContext& InContext) { TArray<FKeyHandle> KeyHandles; InContext.KeyArea->GetKeyHandles(KeyHandles, ScrubRange); if (!KeyHandles.IsEmpty()) { OutKeysByChannel.Add(InContext.ChannelModel, MoveTemp(KeyHandles)); } })
174 Возвращает OutKeysByChannel
```

<a id="sym-1095114"></a>

## UE::Sequencer::ToolableTimelineClipboard::GetScrubFrameKeysByChannel::__anonf1aa2f210102

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 164 · function

```
UE::Sequencer::ToolableTimelineClipboard::GetScrubFrameKeysByChannel::__anonf1aa2f210102(const FClipboardChannelContext& InContext)
```

Лямбда AST · строки 164–172

```
163 Захват лямбды — [&OutKeysByChannel, &ScrubRange]
165 Объявляет — TArray<FKeyHandle> KeyHandles;
166 Вызывает InContext.KeyArea->GetKeyHandles(KeyHandles, ScrubRange)
168 Если (!KeyHandles.IsEmpty())
170   Вызывает OutKeysByChannel.Add(InContext.ChannelModel, MoveTemp(KeyHandles))
```

<a id="sym-1095115"></a>

## UE::Sequencer::ToolableTimelineClipboard::GetKeysByChannelForClipboardOperation

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 177 · function

```
TMap<TSharedPtr<FChannelModel>,TArray<FKeyHandle>> UE::Sequencer::ToolableTimelineClipboard::GetKeysByChannelForClipboardOperation(const ToolableTimeline::FToolableTimeline & InTimeline)
```

AST · строки 177–183

```
179 Объявляет — const TSet<FSequencerSelectedKey>& SelectedKeys = InTimeline.GetKeySelection().GetSelectedKeys();
180 Возвращает SelectedKeys.IsEmpty() ? GetScrubFrameKeysByChannel(InTimeline) : GetSelectedKeysByChannel(InTimeline)
```

<a id="sym-1095116"></a>

## UE::Sequencer::ToolableTimelineClipboard::FindCopyRelativeTime

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 185 · function

```
TOptional<FFrameNumber> UE::Sequencer::ToolableTimelineClipboard::FindCopyRelativeTime(const TMap<TSharedPtr<FChannelModel>,TArray<FKeyHandle>> & InKeysByChannel)
```

AST · строки 185–211

```
187 Объявляет — TOptional<FFrameNumber> CopyRelativeTo;
189 Вызывает EnumerateKeysByChannel(InKeysByChannel, [&CopyRelativeTo] (const TSharedPtr<FChannelModel>& InChannelModel, const TArray<FKeyHandle>& InKeyHandles) { const TSharedPtr<IKeyArea> KeyArea = InChannelModel->GetKeyArea(); if (!KeyArea.IsValid()) { return; } TArray<FFrameNumber> KeyTimes; KeyTimes.SetNumUninitialized(InKeyHandles.Num()); KeyArea->GetKeyTimes(InKeyHandles, KeyTimes); for (const FFrameNumber KeyTime : KeyTimes) { CopyRelativeTo = CopyRelativeTo.IsSet() ? TOptional<FFrameNumber>(FMath::Min(CopyRelativeTo.GetValue(), KeyTime)) : TOptional<FFrameNumber>(KeyTime); } })
210 Возвращает CopyRelativeTo
```

<a id="sym-1095117"></a>

## UE::Sequencer::ToolableTimelineClipboard::FindCopyRelativeTime::__anonf1aa2f210202

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 191 · function

```
UE::Sequencer::ToolableTimelineClipboard::FindCopyRelativeTime::__anonf1aa2f210202(const TSharedPtr<FChannelModel>& InChannelModel, const TArray<FKeyHandle>& InKeyHandles)
```

Лямбда AST · строки 191–208

```
189 Захват лямбды — [&CopyRelativeTo]
192 Объявляет — const TSharedPtr<IKeyArea> KeyArea = InChannelModel->GetKeyArea();
193 Если (!KeyArea.IsValid())
195   Завершает вызов без значения
198 Объявляет — TArray<FFrameNumber> KeyTimes;
199 Вызывает KeyTimes.SetNumUninitialized(InKeyHandles.Num())
200 Вызывает KeyArea->GetKeyTimes(InKeyHandles, KeyTimes)
202 Перебор — for (const FFrameNumber KeyTime : KeyTimes)
204   Записывает в CopyRelativeTo значение CopyRelativeTo.IsSet() ? TOptional<FFrameNumber>(FMath::Min(CopyRelativeTo.GetValue(), KeyTime)) : TOptional<FFrameNumber>(KeyTime)
```

<a id="sym-1095118"></a>

## UE::Sequencer::ToolableTimelineClipboard::FindSingleKeyTrack

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 213 · function

```
const FMovieSceneClipboardKeyTrack * UE::Sequencer::ToolableTimelineClipboard::FindSingleKeyTrack(const FMovieSceneClipboard & InClipboard)
```

AST · строки 213–231

```
215 Объявляет — const FMovieSceneClipboardKeyTrack* KeyTrack = nullptr;
217 Перебор — for (const TArray<FMovieSceneClipboardKeyTrack>& Group : InClipboard.GetKeyTrackGroups())
219   Перебор — for (const FMovieSceneClipboardKeyTrack& Track : Group)
221     Если (KeyTrack)
223       Возвращает nullptr
226     Записывает в KeyTrack значение &Track
230 Возвращает KeyTrack
```

<a id="sym-1095119"></a>

## UE::Sequencer::ToolableTimelineClipboard::GetObjectBindingGuid

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 233 · function

```
TOptional<FGuid> UE::Sequencer::ToolableTimelineClipboard::GetObjectBindingGuid(const FChannelModel & InChannelModel)
```

AST · строки 233–237

```
235 Объявляет — const TViewModelPtr<IObjectBindingExtension> ObjectBinding = InChannelModel.FindAncestorOfType<IObjectBindingExtension>(true);
236 Возвращает ObjectBinding.IsValid() ? ObjectBinding->GetObjectGuid() : TOptional<FGuid>()
```

<a id="sym-1095120"></a>

## UE::Sequencer::ToolableTimelineClipboard::GetObjectBindingGuidsFromChannelModels

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 239 · function

```
TSet<FGuid> UE::Sequencer::ToolableTimelineClipboard::GetObjectBindingGuidsFromChannelModels(const TSet<TWeakViewModelPtr<FChannelModel>> & InChannelModels)
```

AST · строки 239–258

```
241 Объявляет — TSet<FGuid> OutObjectBindingGuids;
243 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : InChannelModels)
245   Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
246   Если (!ChannelModel.IsValid())
248     Переходит к следующей итерации — continue;
251   Если (const TOptional<FGuid> ObjectBindingGuid = GetObjectBindingGuid(*ChannelModel))
253     Вызывает OutObjectBindingGuids.Add(ObjectBindingGuid.GetValue())
257 Возвращает OutObjectBindingGuids
```

<a id="sym-1095121"></a>

## UE::Sequencer::ToolableTimelineClipboard::HasAnyKeysForClipboardOperation

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 260 · function

```
bool UE::Sequencer::ToolableTimelineClipboard::HasAnyKeysForClipboardOperation(const ToolableTimeline::FToolableTimeline & InTimeline)
```

AST · строки 260–286

```
262 Если (InTimeline.GetKeySelection().HasAnySelectedKeys())
264   Возвращает true
267 Объявляет — const TRange<FFrameNumber> KeyRange = InTimeline.GetTimeSliderController()->GetScrubWholeFrameRange();
269 Объявляет — bool bHasAnyKeys = false;
271 Вызывает EnumerateClipboardChannels(InTimeline, false , [&bHasAnyKeys, &KeyRange](const FClipboardChannelContext& InContext) { if (bHasAnyKeys) { return; } TArray<FKeyHandle> KeyHandles; InContext.KeyArea->GetKeyHandles(KeyHandles, KeyRange); bHasAnyKeys = !KeyHandles.IsEmpty(); })
285 Возвращает bHasAnyKeys
```

<a id="sym-1095122"></a>

## UE::Sequencer::ToolableTimelineClipboard::HasAnyKeysForClipboardOperation::__anonf1aa2f210302

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 273 · function

```
UE::Sequencer::ToolableTimelineClipboard::HasAnyKeysForClipboardOperation::__anonf1aa2f210302(const FClipboardChannelContext& InContext)
```

Лямбда AST · строки 273–283

```
272 Захват лямбды — [&bHasAnyKeys, &KeyRange]
274 Если (bHasAnyKeys)
276   Завершает вызов без значения
279 Объявляет — TArray<FKeyHandle> KeyHandles;
280 Вызывает InContext.KeyArea->GetKeyHandles(KeyHandles, KeyRange)
282 Записывает в bHasAnyKeys значение !KeyHandles.IsEmpty()
```

<a id="sym-1095123"></a>

## UE::Sequencer::ToolableTimelineClipboard::BuildClipboardFromTimelineKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 288 · function

```
TSharedPtr<FToolableTimelineClipboard> UE::Sequencer::ToolableTimelineClipboard::BuildClipboardFromTimelineKeys(const ToolableTimeline::FToolableTimeline & InTimeline,const FSequencer & InSequencer)
```

AST · строки 288–332

```
291 Объявляет — const TMap<TSharedPtr<FChannelModel>, TArray<FKeyHandle>> KeysByChannel = GetKeysByChannelForClipboardOperation(InTimeline);
292 Если (KeysByChannel.IsEmpty())
294   Возвращает nullptr
297 Объявляет — const TOptional<FFrameNumber> CopyRelativeTo = FindCopyRelativeTime(KeysByChannel);
298 Если (!CopyRelativeTo.IsSet())
300   Возвращает nullptr
303 Объявляет — const TSharedPtr<FToolableTimelineClipboard> Clipboard = MakeShared<FToolableTimelineClipboard>();
305 Вызывает EnumerateKeysByChannel(KeysByChannel, [&Clipboard, &CopyRelativeTo, &InSequencer] (const TSharedPtr<FChannelModel>& InChannelModel, const TArray<FKeyHandle>& InKeyHandles) { const TSharedPtr<IKeyArea> KeyArea = InChannelModel->GetKeyArea(); if (!KeyArea.IsValid()) { return; } FMovieSceneClipboardBuilder Builder; KeyArea->CopyKeys(Builder, InKeyHandles); FMovieSceneClipboard ChannelClipboard = Builder.Commit(CopyRelativeTo); if (ChannelClipboard.GetKeyTrackGroups().Num() == 0) { return; } ChannelClipboard.GetEnvironment().TickResolution = InSequencer.GetFocusedTickResolution(); ChannelClipboard.GetEnvironment().TimeTransform = InSequencer.GetFocusedMovieSceneSequenceTransform().LinearTransform; FToolableTimelineClipboardEntry& Entry = Clipboard->Entries.AddDefaulted_GetRef(); Entry.Identifier = BuildChannelClipboardIdentifier(*InChannelModel); Entry.Clipboard = MoveTemp(ChannelClipboard); })
331 Возвращает Clipboard->IsEmpty() ? nullptr : Clipboard
```

<a id="sym-1095124"></a>

## UE::Sequencer::ToolableTimelineClipboard::BuildClipboardFromTimelineKeys::__anonf1aa2f210402

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 307 · function

```
UE::Sequencer::ToolableTimelineClipboard::BuildClipboardFromTimelineKeys::__anonf1aa2f210402(const TSharedPtr<FChannelModel>& InChannelModel, const TArray<FKeyHandle>& InKeyHandles)
```

Лямбда AST · строки 307–329

```
305 Захват лямбды — [&Clipboard, &CopyRelativeTo, &InSequencer]
308 Объявляет — const TSharedPtr<IKeyArea> KeyArea = InChannelModel->GetKeyArea();
309 Если (!KeyArea.IsValid())
311   Завершает вызов без значения
314 Объявляет — FMovieSceneClipboardBuilder Builder;
315 Вызывает KeyArea->CopyKeys(Builder, InKeyHandles)
317 Объявляет — FMovieSceneClipboard ChannelClipboard = Builder.Commit(CopyRelativeTo);
318 Если (ChannelClipboard.GetKeyTrackGroups().Num() == 0)
320   Завершает вызов без значения
323 Записывает в ChannelClipboard.GetEnvironment().TickResolution значение InSequencer.GetFocusedTickResolution()
324 Записывает в ChannelClipboard.GetEnvironment().TimeTransform значение InSequencer.GetFocusedMovieSceneSequenceTransform().LinearTransform
326 Объявляет — FToolableTimelineClipboardEntry& Entry = Clipboard->Entries.AddDefaulted_GetRef();
327 Записывает в Entry.Identifier значение BuildChannelClipboardIdentifier(*InChannelModel)
328 Записывает в Entry.Clipboard значение MoveTemp(ChannelClipboard)
```

<a id="sym-1095125"></a>

## UE::Sequencer::ToolableTimelineClipboard::BuildCandidateChannelsByName

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 334 · function

```
TMultiMap<FName,TSharedPtr<FChannelModel>> UE::Sequencer::ToolableTimelineClipboard::BuildCandidateChannelsByName(const ToolableTimeline::FToolableTimeline & InTimeline)
```

AST · строки 334–345

```
336 Объявляет — TMultiMap<FName, TSharedPtr<FChannelModel>> ChannelsByName;
338 Вызывает EnumerateClipboardChannels(InTimeline, true , [&ChannelsByName](const FClipboardChannelContext& InContext) { ChannelsByName.Add(InContext.KeyArea->GetName(), InContext.ChannelModel); })
344 Возвращает ChannelsByName
```

<a id="sym-1095126"></a>

## UE::Sequencer::ToolableTimelineClipboard::BuildCandidateChannelsByName::__anonf1aa2f210502

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 340 · function

```
UE::Sequencer::ToolableTimelineClipboard::BuildCandidateChannelsByName::__anonf1aa2f210502(const FClipboardChannelContext& InContext)
```

Лямбда AST · строки 340–342

```
339 Захват лямбды — [&ChannelsByName]
341 Вызывает ChannelsByName.Add(InContext.KeyArea->GetName(), InContext.ChannelModel)
```

<a id="sym-1095127"></a>

## UE::Sequencer::ToolableTimelineClipboard::FindMatchingDestinationChannel

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 347 · function

```
TSharedPtr<FChannelModel> UE::Sequencer::ToolableTimelineClipboard::FindMatchingDestinationChannel(const TMultiMap<FName,TSharedPtr<FChannelModel>> & InChannelsByName,const FToolableTimelineClipboardEntry & InEntry)
```

AST · строки 347–360

```
350 Объявляет — TArray<TSharedPtr<FChannelModel>> CandidateChannels;
351 Вызывает InChannelsByName.MultiFind(InEntry.Identifier.ChannelName, CandidateChannels)
353 Объявляет — const TSharedPtr<FChannelModel>* const MatchingChannel = CandidateChannels.FindByPredicate( [&InEntry](const TSharedPtr<FChannelModel>& CandidateChannel) { return CandidateChannel.IsValid() && DoesClipboardIdentifierMatchChannel(InEntry.Identifier, *CandidateChannel); });
359 Возвращает MatchingChannel ? *MatchingChannel : nullptr
```

<a id="sym-1095128"></a>

## UE::Sequencer::ToolableTimelineClipboard::FindMatchingDestinationChannel::__anonf1aa2f210602

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 355 · function

```
UE::Sequencer::ToolableTimelineClipboard::FindMatchingDestinationChannel::__anonf1aa2f210602(const TSharedPtr<FChannelModel>& CandidateChannel)
```

Лямбда AST · строки 355–357

```
354 Захват лямбды — [&InEntry]
356 Возвращает CandidateChannel.IsValid() && DoesClipboardIdentifierMatchChannel(InEntry.Identifier, *CandidateChannel)
```

<a id="sym-1095129"></a>

## UE::Sequencer::ToolableTimelineClipboard::CanPasteClipboardIntoCachedChannels

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 362 · function

```
bool UE::Sequencer::ToolableTimelineClipboard::CanPasteClipboardIntoCachedChannels(const ToolableTimeline::FToolableTimeline & InTimeline,const FToolableTimelineClipboard & InClipboard)
```

AST · строки 362–379

```
364 Если (InClipboard.IsEmpty())
366   Возвращает false
369 Объявляет — const TMultiMap<FName, TSharedPtr<FChannelModel>> ChannelsByName = BuildCandidateChannelsByName(InTimeline);
370 Перебор — for (const FToolableTimelineClipboardEntry& Entry : InClipboard.Entries)
372   Если (FindMatchingDestinationChannel(ChannelsByName, Entry).IsValid() && FindSingleKeyTrack(Entry.Clipboard))
374     Возвращает true
378 Возвращает false
```

<a id="sym-1095130"></a>

## UE::Sequencer::ToolableTimelineClipboard::PasteClipboardIntoCachedChannels

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 381 · function

```
bool UE::Sequencer::ToolableTimelineClipboard::PasteClipboardIntoCachedChannels(ToolableTimeline::FToolableTimeline & InTimeline,FSequencer & InSequencer,const FToolableTimelineClipboard & InClipboard)
```

AST · строки 381–438

```
383 Объявляет — TSet<FSequencerSelectedKey> PastedKeys;
384 Объявляет — const TMultiMap<FName, TSharedPtr<FChannelModel>> ChannelsByName = BuildCandidateChannelsByName(InTimeline);
386 Объявляет — FSequencerPasteEnvironment PasteEnvironment;
387 Записывает в PasteEnvironment.TickResolution значение InSequencer.GetFocusedTickResolution()
388 Записывает в PasteEnvironment.CardinalTime значение InSequencer.GetLocalTime().Time
389 Записывает в PasteEnvironment.TimeTransform значение InSequencer.GetFocusedMovieSceneSequenceTransform().LinearTransform
390 Записывает в PasteEnvironment.OnKeyPasted значение [&PastedKeys](const FKeyHandle InHandle, const TSharedPtr<FChannelModel>& InChannel) { if (InChannel.IsValid()) { if (UMovieSceneSection* const Section = InChannel->GetSection()) { PastedKeys.Add(FSequencerSelectedKey(*Section, InChannel, InHandle)); } } }
401 Объявляет — bool bAnythingPasted = false;
403 Перебор — for (const FToolableTimelineClipboardEntry& Entry : InClipboard.Entries)
405   Объявляет — const TSharedPtr<FChannelModel> MatchingChannel = FindMatchingDestinationChannel(ChannelsByName, Entry);
406   Если (!MatchingChannel.IsValid())
408     Переходит к следующей итерации — continue;
411   Объявляет — const TSharedPtr<IKeyArea> KeyArea = MatchingChannel->GetKeyArea();
412   Если (!KeyArea.IsValid())
414     Переходит к следующей итерации — continue;
417   Объявляет — const FMovieSceneClipboardKeyTrack* const SourceKeyTrack = FindSingleKeyTrack(Entry.Clipboard);
418   Если (!SourceKeyTrack)
420     Переходит к следующей итерации — continue;
423   Объявляет — const TArray<FKeyHandle> NewlyPastedKeys = KeyArea->PasteKeys(*SourceKeyTrack, Entry.Clipboard.GetEnvironment(), PasteEnvironment);
424   Если (NewlyPastedKeys.IsEmpty())
426     Переходит к следующей итерации — continue;
429   Записывает в bAnythingPasted значение true
432 Если (bAnythingPasted)
434   Вызывает InTimeline.GetKeySelection().SetSelectedKeys(PastedKeys, true)
437 Возвращает bAnythingPasted
```

<a id="sym-1095131"></a>

## UE::Sequencer::ToolableTimelineClipboard::PasteClipboardIntoCachedChannels::__anonf1aa2f210702

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.cpp, строка 391 · function

```
UE::Sequencer::ToolableTimelineClipboard::PasteClipboardIntoCachedChannels::__anonf1aa2f210702(const FKeyHandle InHandle, const TSharedPtr<FChannelModel>& InChannel)
```

Лямбда AST · строки 391–399

```
390 Захват лямбды — [&PastedKeys]
392 Если (InChannel.IsValid())
394   Если (UMovieSceneSection* const Section = InChannel->GetSection())
396     Вызывает PastedKeys.Add(FSequencerSelectedKey(*Section, InChannel, InHandle))
```

<a id="sym-1095132"></a>

## UE::Sequencer::ToolableTimelineClipboard::FToolableTimelineChannelClipboardIdentifier::operator ==

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.h, строка 43 · prototype

```
bool UE::Sequencer::ToolableTimelineClipboard::FToolableTimelineChannelClipboardIdentifier::operator ==(const FToolableTimelineChannelClipboardIdentifier & InOther) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095104)

<a id="sym-1095133"></a>

## UE::Sequencer::ToolableTimelineClipboard::FToolableTimelineClipboard::IsEmpty

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.h, строка 58 · prototype

```
bool UE::Sequencer::ToolableTimelineClipboard::FToolableTimelineClipboard::IsEmpty() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095105)

<a id="sym-1095134"></a>

## UE::Sequencer::ToolableTimelineClipboard::GetObjectBindingGuid

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.h, строка 67 · prototype

```
TOptional<FGuid> UE::Sequencer::ToolableTimelineClipboard::GetObjectBindingGuid(const FChannelModel & InChannelModel)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095119)

Комментарий исходника

```
Resolves the nearest object binding GUID that owns the supplied channel model.

@param InChannelModel Channel model to inspect.
@return The owning object binding GUID if one exists.
```

<a id="sym-1095135"></a>

## UE::Sequencer::ToolableTimelineClipboard::GetObjectBindingGuidsFromChannelModels

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.h, строка 76 · prototype

```
TSet<FGuid> UE::Sequencer::ToolableTimelineClipboard::GetObjectBindingGuidsFromChannelModels(const TSet<TWeakViewModelPtr<FChannelModel>> & InChannelModels)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095120)

Комментарий исходника

```
Collects object binding GUIDs for a set of channel models.
Invalid channel models and channels without object bindings are skipped.

@param InChannelModels Channel models to inspect.
@return Set of resolved object binding GUIDs.
```

<a id="sym-1095136"></a>

## UE::Sequencer::ToolableTimelineClipboard::HasAnyKeysForClipboardOperation

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.h, строка 86 · prototype

```
bool UE::Sequencer::ToolableTimelineClipboard::HasAnyKeysForClipboardOperation(const ToolableTimeline::FToolableTimeline & InTimeline)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095121)

Комментарий исходника

```
Checks whether the current toolable timeline clipboard source set contains any keys.
If the timeline has selected keys, this checks that selection. Otherwise, it checks whether the
current cached channel set contains any keys on the scrub head frame.

@param InTimeline Timeline whose current clipboard source set should be inspected.
@return True if a copy/cut/delete operation would have any keys to operate on.
```

<a id="sym-1095137"></a>

## UE::Sequencer::ToolableTimelineClipboard::BuildClipboardFromTimelineKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.h, строка 98 · prototype

```
TSharedPtr<FToolableTimelineClipboard> UE::Sequencer::ToolableTimelineClipboard::BuildClipboardFromTimelineKeys(const ToolableTimeline::FToolableTimeline & InTimeline,const FSequencer & InSequencer)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095123)

Комментарий исходника

```
Builds a cache-driven clipboard from the timeline's current clipboard source keys.

Selected keys are copied when present. Otherwise, keys are copied from the scrub head frame
in the current cached channel set.

@param InTimeline Timeline providing the source keys and channel cache.
@param InSequencer Sequencer used to supply clipboard timing environment data.
@return A populated clipboard, or nullptr if there were no copyable keys.
```

<a id="sym-1095138"></a>

## UE::Sequencer::ToolableTimelineClipboard::CanPasteClipboardIntoCachedChannels

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.h, строка 108 · prototype

```
bool UE::Sequencer::ToolableTimelineClipboard::CanPasteClipboardIntoCachedChannels(const ToolableTimeline::FToolableTimeline & InTimeline,const FToolableTimelineClipboard & InClipboard)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095129)

Комментарий исходника

```
Returns whether any clipboard entry can resolve to one of the current cached channels.

@param InTimeline Timeline providing the destination cached channels.
@param InClipboard Clipboard payload to test.
@return True if at least one entry has a valid destination channel match.
```

<a id="sym-1095139"></a>

## UE::Sequencer::ToolableTimelineClipboard::PasteClipboardIntoCachedChannels

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineClipboard.h, строка 120 · prototype

```
bool UE::Sequencer::ToolableTimelineClipboard::PasteClipboardIntoCachedChannels(ToolableTimeline::FToolableTimeline & InTimeline,FSequencer & InSequencer,const FToolableTimelineClipboard & InClipboard)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095130)

Комментарий исходника

```
Pastes a toolable timeline clipboard back into the current cached channels.
Clipboard entries are matched back to cached channels by identifier, then pasted through each
matching key area. Any newly pasted keys are reselected in the timeline on success.

@param InTimeline Timeline providing the destination cached channels and key selection.
@param InSequencer Sequencer used to supply paste timing environment data.
@param InClipboard Clipboard payload to paste.
@return True if any clipboard entry pasted successfully.
```

<a id="sym-1095140"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineCommands.cpp, строка 9 · function

```
UE_DEFINE_TCOMMANDS(FToolableTimelineCommands)
```

Границы Ctags с фрагментами · строки 9–55

```
13 Вызывает UI_COMMAND(SetKeyDisplay_SelectedAndPinned , "Selected And Pinned" , "Show keys for selected and pinned objects on the timeline" , EUserInterfaceActionType::RadioButton , FInputChord(EKeys::One))
19 Вызывает UI_COMMAND(SetKeyDisplay_Selected , "Selected" , "Show keys for selected objects on the timeline" , EUserInterfaceActionType::RadioButton , FInputChord(EKeys::Two))
25 Вызывает UI_COMMAND(SetKeyDisplay_All , "All" , "Show all keys for all objects on the timeline" , EUserInterfaceActionType::RadioButton , FInputChord(EKeys::Three))
31 Вызывает UI_COMMAND(ZoomToFit , "Zoom to Fit" , "If keys are selected, fits the Sequencer view range to the keys. " "If no keys are selected, sets the view range to include all keys." , EUserInterfaceActionType::Button , FInputChord(EKeys::F))
38 Вызывает UI_COMMAND(GoToFrame , "Go To Frame" , "Scrubs immediately to a specified frame and centers it on the timeline" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Control, EKeys::Enter))
44 Вызывает UI_COMMAND(DeactivateActiveTool , "Deactivate Tool" , "Deactivates the currently active tool" , EUserInterfaceActionType::Button , FInputChord(EKeys::Escape))
50 Вызывает UI_COMMAND(SetSelectionRangeFromToolRange , "Set Selection Range from Tool Range" , "Sets the Sequencer selection range from the active tool range" , EUserInterfaceActionType::Button , FInputChord())
```

<a id="sym-1095141"></a>

## FToolableTimelineCommands::FToolableTimelineCommands

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineCommands.h, строка 17 · function

```
FToolableTimelineCommands::FToolableTimelineCommands()
```

AST · строки 17–22

```
18 Инициализирует — : TCommands<FToolableTimelineCommands>(TEXT("ToolableTimelineEditor"), NSLOCTEXT("Contexts", "ToolableTimelineEditor", "Toolable Timeline Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
22 Пустое тело функции.
```

<a id="sym-1095142"></a>

## FToolableTimelineCommands::RegisterCommands

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineCommands.h, строка 24 · prototype

```
void FToolableTimelineCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1095143"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::~FToolableTimelineInstanceSettingsCustomization

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.cpp, строка 32 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::~FToolableTimelineInstanceSettingsCustomization()
```

AST · строки 32–35

```
34 Вызывает InstanceSettingsCustomization::CVarEnableSimpleViewHiddenConfig->OnChangedDelegate().Remove(ViewHiddenConfigCVarChangedHandle)
```

<a id="sym-1095144"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::MakeInstance

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.cpp, строка 37 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::MakeInstance()
```

AST · строки 37–40

```
39 Возвращает MakeShared<FToolableTimelineInstanceSettingsCustomization>()
```

<a id="sym-1095145"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CustomizeHeader

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.cpp, строка 42 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 42–45

```
44 Пустое тело функции.
```

<a id="sym-1095146"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CustomizeChildren

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.cpp, строка 47 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 47–154

```
50 Записывает в StructHandle значение InPropertyHandle
52 Если (!ViewHiddenConfigCVarChangedHandle.IsValid())
54   Записывает в ViewHiddenConfigCVarChangedHandle значение InstanceSettingsCustomization::CVarEnableSimpleViewHiddenConfig->OnChangedDelegate().AddSP(this , &FToolableTimelineInstanceSettingsCustomization::HandleHiddenConfigToggled)
58 Записывает в PropertyUtilities значение CustomizationUtils.GetPropertyUtilities()
60 Объявляет — const TWeakPtr<FToolableTimelineInstanceSettingsCustomization> ThisWeak = SharedThis(this);
61 Объявляет — const FText TooltipText = LOCTEXT("ResetToDefault", "Reset To Default");
63 Операция — StructBuilder.AddCustomRow(TooltipText) .WholeRowContent() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .IsEnabled(this, &FToolableTimelineInstanceSettingsCustomization::CanStructResetToDefaults) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f, 0.f) [ SNew(SButton) .IsFocusable(false) .ToolTipText(TooltipText) .ContentPadding(0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([ThisWeak]() { if (const TSharedPtr<FToolableTimelineInstanceSettingsCustomization> This = ThisWeak.Pin()) { This->StructResetToDefaults(); return FReply::Handled(); } return FReply::Unhandled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ResetToDefaults", "Reset To Defaults")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("PropertyWindow.DiffersFromDefault"))) ] ] ] ]
115 Объявляет — uint32 NumChildren;
116 Вызывает InPropertyHandle->GetNumChildren(NumChildren)
119 Объявляет — TMap<FName, IDetailGroup*> CategoryGroups;
121 Цикл — for (uint32 i = 0; i < NumChildren; ++i)
123   Объявляет — const TSharedRef<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(i).ToSharedRef();
125   Если (!InstanceSettingsCustomization::CVarEnableSimpleViewHiddenConfig.GetValueOnAnyThread() && ChildHandle->HasMetaData(TEXT("HiddenConfig")))
128     Переходит к следующей итерации — continue;
132   Объявляет — const FString CategoryString = ChildHandle->GetProperty()->GetMetaData(TEXT("Category"));
133   Объявляет — const FName CategoryName = CategoryString.IsEmpty() ? FName(TEXT("General")) : *CategoryString;
136   Объявляет — IDetailGroup* Group = nullptr;
138   Если (CategoryGroups.Contains(CategoryName))
140     Записывает в Group значение CategoryGroups[CategoryName]
142   Иначе
144     Записывает в Group значение &StructBuilder.AddGroup(CategoryName, FText::FromName(CategoryName), true)
145     Вызывает CategoryGroups.Add(CategoryName, Group)
148   Вызывает Group->AddPropertyRow(ChildHandle) .OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(this, &FToolableTimelineInstanceSettingsCustomization::CanPropertyResetToDefault), FResetToDefaultHandler::CreateSP(this, &FToolableTimelineInstanceSettingsCustomization::ResetPropertyToDefault)) )
```

<a id="sym-1095147"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CustomizeChildren::__anon40d4aab00102

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.cpp, строка 83 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CustomizeChildren::__anon40d4aab00102()
```

Лямбда AST · строки 83–90

```
82 Захват лямбды — [ThisWeak]
84 Если (const TSharedPtr<FToolableTimelineInstanceSettingsCustomization> This = ThisWeak.Pin())
86   Вызывает This->StructResetToDefaults()
87   Возвращает FReply::Handled()
89 Возвращает FReply::Unhandled()
```

<a id="sym-1095148"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CanStructResetToDefaults

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.cpp, строка 156 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CanStructResetToDefaults() const
```

AST · строки 156–184

```
158 Если (!StructHandle.IsValid())
160   Возвращает false
163 Объявляет — const FStructProperty* const StructProperty = CastField<FStructProperty>(StructHandle->GetProperty());
164 Если (!StructProperty || !StructProperty->Struct)
166   Возвращает false
169 Объявляет — const UToolableTimelineDefaultSettings* const DefaultSettings = GetDefault<UToolableTimelineDefaultSettings>();
170 Объявляет — const void* const DefaultStructPtr = &DefaultSettings->Settings;
172 Объявляет — TArray<void*> RawData;
173 Вызывает StructHandle->AccessRawData(RawData)
175 Перебор — for (void* const RawDataPtr : RawData)
177   Если (RawDataPtr && !StructProperty->Struct->CompareScriptStruct(RawDataPtr, DefaultStructPtr, 0))
179     Возвращает true
183 Возвращает false
```

<a id="sym-1095149"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::StructResetToDefaults

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.cpp, строка 186 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::StructResetToDefaults()
```

AST · строки 186–217

```
188 Если (!StructHandle.IsValid())
190   Завершает вызов без значения
193 Объявляет — const FStructProperty* const StructProperty = CastField<FStructProperty>(StructHandle->GetProperty());
194 Если (!StructProperty || !StructProperty->Struct)
196   Завершает вызов без значения
199 Объявляет — const UToolableTimelineDefaultSettings* const DefaultSettings = GetDefault<UToolableTimelineDefaultSettings>();
200 Объявляет — const void* const DefaultStructPtr = &DefaultSettings->Settings;
202 Объявляет — TArray<void*> RawData;
203 Вызывает StructHandle->AccessRawData(RawData)
205 Вызывает StructHandle->NotifyPreChange()
207 Перебор — for (void* const RawDataPtr : RawData)
209   Если (RawDataPtr)
211     Вызывает StructProperty->Struct->CopyScriptStruct(RawDataPtr, DefaultStructPtr)
215 Вызывает StructHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
216 Вызывает StructHandle->NotifyFinishedChangingProperties()
```

<a id="sym-1095150"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CanPropertyResetToDefault

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.cpp, строка 219 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CanPropertyResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

AST · строки 219–243

```
221 Объявляет — FProperty* const ChildProperty = InPropertyHandle->GetProperty();
222 Если (!ChildProperty)
224   Возвращает false
227 Объявляет — const UToolableTimelineDefaultSettings* const DefaultSettings = GetDefault<UToolableTimelineDefaultSettings>();
228 Объявляет — uint8* const DefaultSettingsPtr = reinterpret_cast<uint8*>(const_cast<FToolableTimelineInstanceSettings*>(&DefaultSettings->Settings));
229 Объявляет — uint8* const DefaultValueAddr = DefaultSettingsPtr + ChildProperty->GetOffset_ForInternal();
231 Объявляет — TArray<void*> RawData;
232 Вызывает InPropertyHandle->AccessRawData(RawData)
234 Перебор — for (void* const RawDataPtr : RawData)
236   Если (RawDataPtr && !ChildProperty->Identical(RawDataPtr, DefaultValueAddr))
238     Возвращает true
242 Возвращает false
```

<a id="sym-1095151"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::ResetPropertyToDefault

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.cpp, строка 245 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::ResetPropertyToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 245–272

```
247 Объявляет — FProperty* const ChildProperty = InPropertyHandle->GetProperty();
248 Если (!ChildProperty)
250   Завершает вызов без значения
253 Объявляет — const UToolableTimelineDefaultSettings* const DefaultSettings = GetDefault<UToolableTimelineDefaultSettings>();
254 Объявляет — uint8* const DefaultSettingsPtr = reinterpret_cast<uint8*>(const_cast<FToolableTimelineInstanceSettings*>(&DefaultSettings->Settings));
255 Объявляет — uint8* const DefaultValueAddr = DefaultSettingsPtr + ChildProperty->GetOffset_ForInternal();
257 Объявляет — TArray<void*> RawData;
258 Вызывает InPropertyHandle->AccessRawData(RawData)
260 Вызывает StructHandle->NotifyPreChange()
262 Перебор — for (void* const RawDataPtr : RawData)
264   Если (RawDataPtr)
266     Вызывает ChildProperty->CopySingleValue(RawDataPtr, DefaultValueAddr)
270 Вызывает StructHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
271 Вызывает StructHandle->NotifyFinishedChangingProperties()
```

<a id="sym-1095152"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::HandleHiddenConfigToggled

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.cpp, строка 274 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::HandleHiddenConfigToggled(IConsoleVariable * const InConsoleVariable)
```

AST · строки 274–280

```
276 Если (PropertyUtilities.IsValid())
278   Вызывает PropertyUtilities->RequestForceRefresh()
```

<a id="sym-1095153"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::MakeInstance

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.h, строка 15 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095144)

<a id="sym-1095154"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CustomizeHeader

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.h, строка 20 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095145)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-1095155"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CustomizeChildren

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.h, строка 22 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095146)

<a id="sym-1095156"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CanStructResetToDefaults

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.h, строка 27 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CanStructResetToDefaults() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095148)

<a id="sym-1095157"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::StructResetToDefaults

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.h, строка 28 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::StructResetToDefaults()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095149)

<a id="sym-1095158"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CanPropertyResetToDefault

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.h, строка 30 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::CanPropertyResetToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095150)

<a id="sym-1095159"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::ResetPropertyToDefault

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.h, строка 31 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::ResetPropertyToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095151)

<a id="sym-1095160"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::HandleHiddenConfigToggled

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineInstanceSettingsCustomization.h, строка 33 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineInstanceSettingsCustomization::HandleHiddenConfigToggled(IConsoleVariable * const InConsoleVariable)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095152)

<a id="sym-1095161"></a>

## UE::Sequencer::ToolableTimeline::BuildCurveModelToChannelModelMap

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 16 · function

```
FToolableTimelineKeySelection::FCurveModelToChannelModelMap UE::Sequencer::ToolableTimeline::BuildCurveModelToChannelModelMap(const FToolableTimeline & InTimeline,FCurveEditor & InCurveEditor)
```

AST · строки 16–60

```
18 Объявляет — FToolableTimelineKeySelection::FCurveModelToChannelModelMap OutCurveModelToChannelModel;
19 Вызывает OutCurveModelToChannelModel.Reserve(InCurveEditor.GetCurves().Num())
21 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : InTimeline.GetChannelModels())
23   Объявляет — const TSharedPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
24   Если (!ChannelModel.IsValid())
26     Переходит к следующей итерации — continue;
29   Объявляет — const TViewModelPtr<IOutlinerExtension> LinkedOutlinerItem = ChannelModel->GetLinkedOutlinerItem();
30   Если (!LinkedOutlinerItem)
32     Переходит к следующей итерации — continue;
35   Объявляет — const TViewModelPtr<ICurveEditorTreeItemExtension> CurveEditorItem = LinkedOutlinerItem.ImplicitCast();
36   Если (!CurveEditorItem)
38     Переходит к следующей итерации — continue;
41   Объявляет — const FCurveEditorTreeItemID CurveEditorItemID = CurveEditorItem->GetCurveEditorItemID();
42   Если (!CurveEditorItemID.IsValid())
44     Переходит к следующей итерации — continue;
47   Объявляет — const FCurveEditorTreeItem* TreeItem = InCurveEditor.FindTreeItem(CurveEditorItemID);
48   Если (!TreeItem)
50     Переходит к следующей итерации — continue;
53   Перебор — for (const FCurveModelID CurveModelID : TreeItem->GetCurves())
55     Вызывает OutCurveModelToChannelModel.Add(CurveModelID, ChannelModel)
59 Возвращает OutCurveModelToChannelModel
```

<a id="sym-1095162"></a>

## UE::Sequencer::ToolableTimeline::BuildSelectedKeysFromCurveEditorSelection

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 62 · function

```
TSet<FSequencerSelectedKey> UE::Sequencer::ToolableTimeline::BuildSelectedKeysFromCurveEditorSelection(const TMap<FCurveModelID,FKeyHandleSet> & InSelectedCurveKeys,const FToolableTimelineKeySelection::FCurveModelToChannelModelMap & InCurveModelToChannelModel)
```

AST · строки 62–93

```
65 Объявляет — TSet<FSequencerSelectedKey> OutKeys;
67 Объявляет — int32 NumSelectedKeys = 0;
68 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : InSelectedCurveKeys)
70   Обновляет NumSelectedKeys операцией += с Pair.Value.Num()
72 Вызывает OutKeys.Reserve(NumSelectedKeys)
74 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : InSelectedCurveKeys)
76   Объявляет — const TSharedPtr<FChannelModel>* ChannelModel = InCurveModelToChannelModel.Find(Pair.Key);
77   Если (!ChannelModel || !ChannelModel->IsValid())
79     Переходит к следующей итерации — continue;
82   Перебор — for (const FKeyHandle KeyHandle : Pair.Value.AsArray())
84     Объявляет — FSequencerSelectedKey SelectedKey;
85     Записывает в SelectedKey.WeakChannel значение *ChannelModel
86     Записывает в SelectedKey.Section значение (*ChannelModel)->GetSection()
87     Записывает в SelectedKey.KeyHandle значение KeyHandle
88     Вызывает OutKeys.Add(SelectedKey)
92 Возвращает OutKeys
```

<a id="sym-1095163"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::AreSelectedKeySetsEqual

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 95 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::AreSelectedKeySetsEqual(const TSet<FSequencerSelectedKey> & InA,const TSet<FSequencerSelectedKey> & InB)
```

AST · строки 95–98

```
97 Возвращает InA.Num() == InB.Num() && InA.Includes(InB)
```

<a id="sym-1095164"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::FToolableTimelineKeySelection

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 100 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::FToolableTimelineKeySelection(FToolableTimeline & InTimeline)
```

AST · строки 100–103

```
101 Инициализирует — : Timeline(InTimeline)
102 Пустое тело функции.
```

<a id="sym-1095165"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::~FToolableTimelineKeySelection

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 105 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::~FToolableTimelineKeySelection()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает Shutdown()
```

<a id="sym-1095166"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::Initialize

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 110 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::Initialize()
```

AST · строки 110–119

```
112 Если (const TSharedPtr<FSequencer> Sequencer = Timeline.GetSequencer())
114   Объявляет — FSequencerSelection& SequencerSelection = Sequencer->GetSelection();
115   Записывает в SequencerKeySelectionChangedDelegate значение SequencerSelection.KeySelection.OnChanged.AddRaw(this, &FToolableTimelineKeySelection::HandleSequencerKeySelectionChanged)
117   Вызывает EnsureCurveEditorSelectionDelegateBound(Utils::GetSequencerCurveEditor(*Sequencer))
```

<a id="sym-1095167"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::Shutdown

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 121 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::Shutdown()
```

AST · строки 121–131

```
123 Вызывает UnbindCurveEditorSelectionDelegate()
125 Если (const TSharedPtr<FSequencer> Sequencer = Timeline.GetSequencer())
127   Объявляет — FSequencerSelection& SequencerSelection = Sequencer->GetSelection();
128   Вызывает SequencerSelection.KeySelection.OnChanged.Remove(SequencerKeySelectionChangedDelegate)
129   Вызывает SequencerKeySelectionChangedDelegate.Reset()
```

<a id="sym-1095168"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::EnsureCurveEditorSelectionDelegateBound

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 133 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::EnsureCurveEditorSelectionDelegateBound(const TSharedPtr<FCurveEditor> & InCurveEditor)
```

AST · строки 133–152

```
135 Если (!InCurveEditor.IsValid())
137   Вызывает UnbindCurveEditorSelectionDelegate()
138   Завершает вызов без значения
141 Если (WeakCurveEditor.Pin() == InCurveEditor && CurveEditorKeySelectionChangedDelegate.IsValid())
143   Завершает вызов без значения
146 Вызывает UnbindCurveEditorSelectionDelegate()
148 Записывает в CurveEditorKeySelectionChangedDelegate значение InCurveEditor->GetSelection().OnSelectionChanged().AddRaw(this , &FToolableTimelineKeySelection::HandleCurveEditorKeySelectionChanged)
151 Записывает в WeakCurveEditor значение InCurveEditor
```

<a id="sym-1095169"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::UnbindCurveEditorSelectionDelegate

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 154 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::UnbindCurveEditorSelectionDelegate()
```

AST · строки 154–163

```
156 Если (const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin())
158   Вызывает CurveEditor->GetSelection().OnSelectionChanged().Remove(CurveEditorKeySelectionChangedDelegate)
161 Вызывает CurveEditorKeySelectionChangedDelegate.Reset()
162 Вызывает WeakCurveEditor.Reset()
```

<a id="sym-1095170"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HandleSequencerKeySelectionChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 165 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HandleSequencerKeySelectionChanged()
```

AST · строки 165–185

```
167 Если (bSyncDisabled || !IsSimpleView())
169   Завершает вызов без значения
172 Объявляет — TGuardValue<bool> Guard(bSyncDisabled, true);
174 Объявляет — const TSet<FSequencerSelectedKey> NewSelectedKeys = BuildSelectedKeysFromSequencer();
176 Если (AreSelectedKeySetsEqual(NewSelectedKeys, SelectedKeys))
178   Завершает вызов без значения
181 Записывает в SelectedKeys значение NewSelectedKeys
183 Вызывает ResetHoveredKeysAndSelectionPreview()
184 Вызывает SyncKeySelectionToCurveEditor()
```

<a id="sym-1095171"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HandleCurveEditorKeySelectionChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 187 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HandleCurveEditorKeySelectionChanged()
```

AST · строки 187–214

```
189 Если (bSyncDisabled || bIgnoreCurveEditorSelectionChanged || !IsSimpleView())
191   Завершает вызов без значения
194 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline.GetSequencer();
195 Если (!Sequencer.IsValid())
197   Завершает вызов без значения
200 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = Utils::GetSequencerCurveEditor(*Sequencer);
201 Если (!CurveEditor.IsValid() || !CurveEditor->IsBroadcasting())
203   Завершает вызов без значения
206 Объявляет — TGuardValue<bool> Guard(bSyncDisabled, true);
208 Если (!ApplySelectedKeysFromCurveEditor(BuildSelectedKeysFromCurveEditor()))
210   Завершает вызов без значения
213 Вызывает SyncKeySelectionToSequencer()
```

<a id="sym-1095172"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ApplySelectedKeysFromCurveEditor

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 216 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ApplySelectedKeysFromCurveEditor(const TSet<FSequencerSelectedKey> & InSelectedKeys)
```

AST · строки 216–234

```
218 Объявляет — const bool bSelectedChanged = !AreSelectedKeySetsEqual(SelectedKeys, InSelectedKeys);
219 Объявляет — const bool bHoveredChanged = !HoveredKeys.IsEmpty();
220 Объявляет — const bool bPreviewChanged = !SelectionPreview.IsEmpty();
222 Если (!bSelectedChanged && !bHoveredChanged && !bPreviewChanged)
224   Возвращает false
227 Записывает в SelectedKeys значение InSelectedKeys
228 Вызывает HoveredKeys.Reset()
229 Вызывает SelectionPreview.Reset()
231 Вызывает Timeline.GetTimeSliderController()->InvalidateKeyRendererKeyState()
233 Возвращает true
```

<a id="sym-1095173"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::BuildSelectedKeysFromSequencer

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 236 · function

```
TSet<FSequencerSelectedKey> UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::BuildSelectedKeysFromSequencer() const
```

AST · строки 236–263

```
238 Объявляет — TSet<FSequencerSelectedKey> OutKeys;
240 Объявляет — const TSharedPtr<FSequencer> Sequencer = Timeline.GetSequencer();
241 Если (!Sequencer.IsValid())
243   Возвращает OutKeys
246 Объявляет — const FKeySelection& SequencerKeySelection = Sequencer->GetSelection().KeySelection;
248 Вызывает OutKeys.Reserve(SequencerKeySelection.Num())
250 Перебор — for (const FKeyHandle KeyHandle : SequencerKeySelection)
252   Если (const TViewModelPtr<FChannelModel> KeyModel = SequencerKeySelection.GetModelForKey(KeyHandle))
254     Объявляет — FSequencerSelectedKey SelectedKey;
255     Записывает в SelectedKey.WeakChannel значение KeyModel
256     Записывает в SelectedKey.Section значение KeyModel->GetSection()
257     Записывает в SelectedKey.KeyHandle значение KeyHandle
258     Вызывает OutKeys.Add(SelectedKey)
262 Возвращает OutKeys
```

<a id="sym-1095174"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::BuildSelectedKeysFromCurveEditor

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 265 · function

```
TSet<FSequencerSelectedKey> UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::BuildSelectedKeysFromCurveEditor() const
```

AST · строки 265–283

```
267 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline.GetSequencer();
268 Если (!Sequencer.IsValid())
270   Возвращает {}
273 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = Utils::GetSequencerCurveEditor(*Sequencer);
274 Если (!CurveEditor.IsValid())
276   Возвращает {}
279 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& AllSelectedCurveKeys = CurveEditor->GetSelection().GetAll();
280 Объявляет — const FCurveModelToChannelModelMap& CurveModelToChannelModel = GetCurveModelToChannelModelMap(*CurveEditor);
282 Возвращает BuildSelectedKeysFromCurveEditorSelection(AllSelectedCurveKeys, CurveModelToChannelModel)
```

<a id="sym-1095175"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetCurveModelToChannelModelMap

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 285 · function

```
const FToolableTimelineKeySelection::FCurveModelToChannelModelMap & UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetCurveModelToChannelModelMap(FCurveEditor & InCurveEditor) const
```

Границы Ctags · строки 285–303

```
287 Объявляет — const uint32 ActiveCurvesSerialNumber = InCurveEditor.GetActiveCurvesSerialNumber();
288 Объявляет — const uint32 ChannelModelsSerialNumber = Timeline.GetChannelModelsSerialNumber();
290 Объявляет — const bool bNeedsRebuild = CachedCurveEditor != &InCurveEditor || CachedCurveEditorActiveCurvesSerialNumber != ActiveCurvesSerialNumber || CachedChannelModelsSerialNumber != ChannelModelsSerialNumber;
294 Если (bNeedsRebuild)
296   Записывает в CachedCurveModelToChannelModelMap значение BuildCurveModelToChannelModelMap(Timeline, InCurveEditor)
297   Записывает в CachedCurveEditor значение &InCurveEditor
298   Записывает в CachedCurveEditorActiveCurvesSerialNumber значение ActiveCurvesSerialNumber
299   Записывает в CachedChannelModelsSerialNumber значение ChannelModelsSerialNumber
302 Возвращает CachedCurveModelToChannelModelMap
```

<a id="sym-1095176"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsSelectionPreviewEqual

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 305 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsSelectionPreviewEqual(const TMap<FSequencerSelectedKey,ESelectionPreviewState> & InPreview) const
```

AST · строки 305–322

```
307 Если (SelectionPreview.Num() != InPreview.Num())
309   Возвращает false
312 Перебор — for (const TPair<FSequencerSelectedKey, ESelectionPreviewState>& Pair : SelectionPreview)
314   Объявляет — const ESelectionPreviewState* OtherState = InPreview.Find(Pair.Key);
315   Если (!OtherState || *OtherState != Pair.Value)
317     Возвращает false
321 Возвращает true
```

<a id="sym-1095177"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HasAnySelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 324 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HasAnySelectedKeys() const
```

AST · строки 324–327

```
326 Возвращает !SelectedKeys.IsEmpty()
```

<a id="sym-1095178"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 329 · function

```
const TSet<FSequencerSelectedKey> & UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetSelectedKeys() const
```

Границы Ctags · строки 329–332

```
331 Возвращает SelectedKeys
```

<a id="sym-1095179"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 334 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearSelectedKeys(const bool bInSync)
```

AST · строки 334–351

```
336 Если (SelectedKeys.IsEmpty())
338   Возвращает false
341 Вызывает SelectedKeys.Reset()
343 Вызывает Timeline.GetTimeSliderController()->InvalidateKeyRendererKeyState()
345 Если (bInSync)
347   Вызывает SyncSelectionToSequencerAndCurveEditor()
350 Возвращает true
```

<a id="sym-1095180"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 353 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetSelectedKeys(const TSet<FSequencerSelectedKey> & InKeys,const bool bInSync)
```

AST · строки 353–370

```
355 Если (AreSelectedKeySetsEqual(SelectedKeys, InKeys))
357   Возвращает false
360 Записывает в SelectedKeys значение InKeys
362 Вызывает Timeline.GetTimeSliderController()->InvalidateKeyRendererKeyState()
364 Если (bInSync)
366   Вызывает SyncSelectionToSequencerAndCurveEditor()
369 Возвращает true
```

<a id="sym-1095181"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::AddSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 372 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::AddSelectedKeys(const TSet<FSequencerSelectedKey> & InKeys,const bool bInSync)
```

AST · строки 372–394

```
374 Объявляет — const int32 OldNum = SelectedKeys.Num();
376 Перебор — for (const FSequencerSelectedKey& Key : InKeys)
378   Вызывает SelectedKeys.Add(Key)
381 Если (SelectedKeys.Num() == OldNum)
383   Возвращает false
386 Вызывает Timeline.GetTimeSliderController()->InvalidateKeyRendererKeyState()
388 Если (bInSync)
390   Вызывает SyncSelectionToSequencerAndCurveEditor()
393 Возвращает true
```

<a id="sym-1095182"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HasAnyHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 396 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HasAnyHoveredKeys() const
```

AST · строки 396–399

```
398 Возвращает !HoveredKeys.IsEmpty()
```

<a id="sym-1095183"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 401 · function

```
const TSet<FSequencerSelectedKey> & UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetHoveredKeys() const
```

Границы Ctags · строки 401–404

```
403 Возвращает HoveredKeys
```

<a id="sym-1095184"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 406 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearHoveredKeys(const bool bInSync)
```

AST · строки 406–423

```
408 Если (HoveredKeys.IsEmpty())
410   Возвращает false
413 Вызывает HoveredKeys.Reset()
415 Вызывает Timeline.GetTimeSliderController()->InvalidateKeyRendererKeyState()
417 Если (bInSync)
419   Вызывает SyncSelectionToSequencerAndCurveEditor()
422 Возвращает true
```

<a id="sym-1095185"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 425 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetHoveredKeys(const TSet<FSequencerSelectedKey> & InKeys)
```

AST · строки 425–437

```
427 Если (AreSelectedKeySetsEqual(HoveredKeys, InKeys))
429   Возвращает false
432 Записывает в HoveredKeys значение InKeys
434 Вызывает Timeline.GetTimeSliderController()->InvalidateKeyRendererKeyState()
436 Возвращает true
```

<a id="sym-1095186"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearSelectedAndHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 439 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearSelectedAndHoveredKeys(const bool bInSync)
```

AST · строки 439–462

```
441 Объявляет — const bool bSelectedChanged = !SelectedKeys.IsEmpty();
442 Объявляет — const bool bHoveredChanged = !HoveredKeys.IsEmpty();
443 Объявляет — const bool bPreviewChanged = !SelectionPreview.IsEmpty();
445 Если (!bSelectedChanged && !bHoveredChanged && !bPreviewChanged)
447   Возвращает false
450 Вызывает SelectedKeys.Reset()
451 Вызывает HoveredKeys.Reset()
452 Вызывает SelectionPreview.Reset()
454 Вызывает Timeline.GetTimeSliderController()->InvalidateKeyRendererKeyState()
456 Если (bInSync)
458   Вызывает SyncSelectionToSequencerAndCurveEditor()
461 Возвращает true
```

<a id="sym-1095187"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetSelectedAndHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 464 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetSelectedAndHoveredKeys(const TSet<FSequencerSelectedKey> & InSelectedKeys,const bool bInSync)
```

AST · строки 464–487

```
466 Объявляет — const bool bSelectedChanged = !AreSelectedKeySetsEqual(SelectedKeys, InSelectedKeys);
467 Объявляет — const bool bHoveredChanged = !AreSelectedKeySetsEqual(HoveredKeys, InSelectedKeys);
468 Объявляет — const bool bPreviewChanged = !SelectionPreview.IsEmpty();
470 Если (!bSelectedChanged && !bHoveredChanged && !bPreviewChanged)
472   Возвращает false
475 Записывает в SelectedKeys значение InSelectedKeys
476 Записывает в HoveredKeys значение InSelectedKeys
477 Вызывает SelectionPreview.Reset()
479 Вызывает Timeline.GetTimeSliderController()->InvalidateKeyRendererKeyState()
481 Если (bInSync)
483   Вызывает SyncSelectionToSequencerAndCurveEditor()
486 Возвращает true
```

<a id="sym-1095188"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HasAnyPreviewSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 489 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HasAnyPreviewSelectedKeys() const
```

AST · строки 489–492

```
491 Возвращает !SelectionPreview.IsEmpty()
```

<a id="sym-1095189"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetSelectionPreview

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 494 · function

```
const TMap<FSequencerSelectedKey,ESelectionPreviewState> & UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetSelectionPreview() const
```

Границы Ctags · строки 494–497

```
496 Возвращает SelectionPreview
```

<a id="sym-1095190"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearSelectionPreview

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 499 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearSelectionPreview()
```

AST · строки 499–511

```
501 Если (SelectionPreview.IsEmpty())
503   Возвращает false
506 Вызывает SelectionPreview.Reset()
508 Вызывает Timeline.GetTimeSliderController()->InvalidateKeyRendererKeyState()
510 Возвращает true
```

<a id="sym-1095191"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetSelectionPreview

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 513 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetSelectionPreview(const TMap<FSequencerSelectedKey,ESelectionPreviewState> & InPreview)
```

AST · строки 513–525

```
515 Если (IsSelectionPreviewEqual(InPreview))
517   Возвращает false
520 Записывает в SelectionPreview значение InPreview
522 Вызывает Timeline.GetTimeSliderController()->InvalidateKeyRendererKeyState()
524 Возвращает true
```

<a id="sym-1095192"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ResetHoveredKeysAndSelectionPreview

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 527 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ResetHoveredKeysAndSelectionPreview()
```

AST · строки 527–543

```
529 Объявляет — const bool bHoveredChanged = !HoveredKeys.IsEmpty();
530 Объявляет — const bool bPreviewChanged = !SelectionPreview.IsEmpty();
532 Если (!bHoveredChanged && !bPreviewChanged)
534   Возвращает false
537 Вызывает HoveredKeys.Reset()
538 Вызывает SelectionPreview.Reset()
540 Вызывает Timeline.GetTimeSliderController()->InvalidateKeyRendererKeyState()
542 Возвращает true
```

<a id="sym-1095193"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeySelected

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 545 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeySelected(const FSequencerSelectedKey & InKey) const
```

Возвращает результат SelectedKeys.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–548

```
547 Возвращает SelectedKeys.Contains(InKey)
```

<a id="sym-1095194"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeySelected

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 550 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeySelected(const TViewModelPtr<IKeyExtension> & InOwner,const FKeyHandle InKey) const
```

AST · строки 550–566

```
552 Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = InOwner.ImplicitCast();
553 Если (!ChannelModel.IsValid())
555   Возвращает false
558 Объявляет — UMovieSceneSection* const Section = ChannelModel->GetSection();
559 Если (!Section)
561   Возвращает false
564 Объявляет — const FSequencerSelectedKey SelectedKey(*Section, ChannelModel, InKey);
565 Возвращает SelectedKeys.Contains(SelectedKey)
```

<a id="sym-1095195"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeyHovered

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 568 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeyHovered(const FSequencerSelectedKey & InKey) const
```

Возвращает результат HoveredKeys.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–571

```
570 Возвращает HoveredKeys.Contains(InKey)
```

<a id="sym-1095196"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeyHovered

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 573 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeyHovered(const TViewModelPtr<IKeyExtension> & InOwner,const FKeyHandle InKey) const
```

AST · строки 573–589

```
575 Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = InOwner.ImplicitCast();
576 Если (!ChannelModel.IsValid())
578   Возвращает false
581 Объявляет — UMovieSceneSection* const Section = ChannelModel->GetSection();
582 Если (!Section)
584   Возвращает false
587 Объявляет — const FSequencerSelectedKey SelectedKey(*Section, ChannelModel, InKey);
588 Возвращает HoveredKeys.Contains(SelectedKey)
```

<a id="sym-1095197"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetKeyPreviewSelectionState

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 591 · function

```
ESelectionPreviewState UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetKeyPreviewSelectionState(const FSequencerSelectedKey & InKey) const
```

AST · строки 591–595

```
593 Объявляет — const ESelectionPreviewState* KeySelectionPreview = SelectionPreview.Find(InKey);
594 Возвращает KeySelectionPreview ? *KeySelectionPreview : ESelectionPreviewState::Undefined
```

<a id="sym-1095198"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetPreviewSelectionState

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 597 · function

```
EKeySelectionPreviewState UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetPreviewSelectionState(const TViewModelPtr<IKeyExtension> & InOwner,const FKeyHandle InKey) const
```

AST · строки 597–619

```
599 Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = InOwner.ImplicitCast();
600 Если (!ChannelModel.IsValid())
602   Возвращает EKeySelectionPreviewState::Undefined
605 Объявляет — UMovieSceneSection* const Section = ChannelModel->GetSection();
606 Если (!Section)
608   Возвращает EKeySelectionPreviewState::Undefined
611 Объявляет — const ESelectionPreviewState KeyPreviewSelectionState = GetKeyPreviewSelectionState(FSequencerSelectedKey(*Section, ChannelModel, InKey));
612 Выбор ветви — switch(KeyPreviewSelectionState)
614   Ветка default
615   Ветка ESelectionPreviewState::Undefined
615     Возвращает EKeySelectionPreviewState::Undefined
616   Ветка ESelectionPreviewState::Selected
616     Возвращает EKeySelectionPreviewState::Selected
617   Ветка ESelectionPreviewState::NotSelected
617     Возвращает EKeySelectionPreviewState::NotSelected
```

<a id="sym-1095199"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SelectKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 621 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SelectKeys(const TSet<FSequencerSelectedKey> & InKeys,const bool bInAddToSelection)
```

AST · строки 621–651

```
623 Объявляет — bool bSelectionChanged = false;
625 Если (InKeys.IsEmpty())
627   Обновляет bSelectionChanged операцией |= с ClearSelectedKeys(false)
628   Обновляет bSelectionChanged операцией |= с ClearHoveredKeys(false)
629   Обновляет bSelectionChanged операцией |= с ClearSelectionPreview()
631 Иначе
633   Если (bInAddToSelection)
635     Обновляет bSelectionChanged операцией |= с AddSelectedKeys(InKeys, false)
637   Иначе
639     Обновляет bSelectionChanged операцией |= с SetSelectedKeys(InKeys, false)
642   Обновляет bSelectionChanged операцией |= с SetHoveredKeys(InKeys)
645 Если (bSelectionChanged)
647   Вызывает Timeline.SyncSelectionToSequencerAndCurveEditor()
650 Возвращает bSelectionChanged
```

<a id="sym-1095200"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SelectKeysUnderMouse

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 653 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SelectKeysUnderMouse(const FMouseInputData & InMouseInput,const bool bInAddToSelection)
```

AST · строки 653–661

```
655 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = InMouseInput.Timeline->GetTimeSliderController();
657 Объявляет — TSet<FSequencerSelectedKey> KeysUnderMouse;
658 Вызывает TimeSliderController->GetKeysUnderMouse(InMouseInput, InMouseInput.PointerEvent.GetScreenSpacePosition(), KeysUnderMouse)
660 Возвращает SelectKeys(KeysUnderMouse, bInAddToSelection)
```

<a id="sym-1095201"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::RefreshSelectedKeysFromCurveEditor

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 663 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::RefreshSelectedKeysFromCurveEditor()
```

AST · строки 663–672

```
665 Если (!IsSimpleView())
667   Возвращает false
670 Объявляет — const TSet<FSequencerSelectedKey> CurveEditorSelectedKeys = BuildSelectedKeysFromCurveEditor();
671 Возвращает ApplySelectedKeysFromCurveEditor(CurveEditorSelectedKeys)
```

<a id="sym-1095202"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SyncKeySelectionToSequencer

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 674 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SyncKeySelectionToSequencer()
```

AST · строки 674–701

```
676 Если (!IsSimpleView())
678   Завершает вызов без значения
681 Объявляет — TGuardValue<bool> Guard(bSyncDisabled, true);
683 Объявляет — const TSharedPtr<FSequencer> Sequencer = Timeline.GetSequencer();
684 Если (!Sequencer.IsValid())
686   Завершает вызов без значения
689 Объявляет — FKeySelection& KeySelection = Sequencer->GetSelection().KeySelection;
696 Если (KeySelection.Num() > 0)
698   Объявляет — const FSelectionEventSuppressor SuppressEvents(&Sequencer->GetSelection());
699   Вызывает KeySelection.Empty()
```

<a id="sym-1095203"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SyncKeySelectionToCurveEditor

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 703 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SyncKeySelectionToCurveEditor()
```

AST с фрагментами · строки 703–773

```
705 Если (!IsSimpleView())
707   Завершает вызов без значения
710 Объявляет — TGuardValue<bool> Guard(bSyncDisabled, true);
712 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline.GetSequencer();
713 Если (!Sequencer.IsValid())
715   Завершает вызов без значения
718 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = Utils::GetSequencerCurveEditor(*Sequencer);
719 Если (!CurveEditor.IsValid())
721   Вызывает UnbindCurveEditorSelectionDelegate()
722   Завершает вызов без значения
726 Вызывает EnsureCurveEditorSelectionDelegateBound(CurveEditor)
728 Объявляет — TMap<TSharedPtr<FChannelModel>, TArray<FKeyHandle>> SelectedKeysByChannel;
729 Вызывает SelectedKeysByChannel.Reserve(SelectedKeys.Num())
731 Перебор — for (const FSequencerSelectedKey& SelectedKey : SelectedKeys)
733   Объявляет — const TSharedPtr<FChannelModel> ChannelModel = SelectedKey.WeakChannel.Pin();
734   Если (!ChannelModel.IsValid())
736     Переходит к следующей итерации — continue;
739   Вызывает SelectedKeysByChannel.FindOrAdd(ChannelModel).Add(SelectedKey.KeyHandle)
742 Объявляет — FCurveEditorSelection& CurveEditorSelection = CurveEditor->GetSelection();
746 Вызывает CurveEditor->SuspendBroadcast()
747 Операция — ON_SCOPE_EXIT { CurveEditor->ResumeBroadcast(); }
752 Объявляет — const FScopedIgnoreCurveEditorSelectionChanged IgnoreCurveEditorSelectionChanged(*this);
754 Объявляет — TMap<FCurveModelID, TArray<FKeyHandle>> SelectedHandlesByCurveModel;
755 Объявляет — const FCurveModelToChannelModelMap& CurveModelToChannelModel = GetCurveModelToChannelModelMap(*CurveEditor);
756 Перебор — for (const TPair<FCurveModelID, TSharedPtr<FChannelModel>>& Pair : CurveModelToChannelModel)
758   Если (!Pair.Value.IsValid())
760     Переходит к следующей итерации — continue;
763   Объявляет — const TArray<FKeyHandle>* SelectedHandles = SelectedKeysByChannel.Find(Pair.Value);
764   Если (!SelectedHandles)
766     Переходит к следующей итерации — continue;
769   Вызывает SelectedHandlesByCurveModel.Add(Pair.Key, *SelectedHandles)
772 Вызывает CurveEditorSelection.Replace(SelectedHandlesByCurveModel, ECurvePointType::Key)
```

<a id="sym-1095204"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SyncSelectionToSequencerAndCurveEditor

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 775 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SyncSelectionToSequencerAndCurveEditor()
```

AST · строки 775–786

```
777 Если (bSyncDisabled || !IsSimpleView())
779   Завершает вызов без значения
782 Объявляет — TGuardValue<bool> Guard(bSyncDisabled, true);
784 Вызывает SyncKeySelectionToSequencer()
785 Вызывает SyncKeySelectionToCurveEditor()
```

<a id="sym-1095205"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsSimpleView

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.cpp, строка 788 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsSimpleView() const
```

AST · строки 788–792

```
790 Объявляет — const TSharedPtr<FSequencer> Sequencer = Timeline.GetSequencer();
791 Возвращает Sequencer.IsValid() && Sequencer->IsSimpleView()
```

<a id="sym-1095206"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::AreSelectedKeySetsEqual

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 29 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::AreSelectedKeySetsEqual(const TSet<FSequencerSelectedKey> & InA,const TSet<FSequencerSelectedKey> & InB)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095163)

<a id="sym-1095207"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::FToolableTimelineKeySelection

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 31 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::FToolableTimelineKeySelection(FToolableTimeline & InTimeline)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095164)

<a id="sym-1095208"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::Initialize

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 34 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::Initialize()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095166)

<a id="sym-1095209"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::Shutdown

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 36 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::Shutdown()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095167)

<a id="sym-1095210"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 38 · prototype

```
const TSet<FSequencerSelectedKey> & UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetSelectedKeys() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095178)

<a id="sym-1095211"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 39 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearSelectedKeys(const bool bInSync=true)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095179)

<a id="sym-1095212"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 40 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetSelectedKeys(const TSet<FSequencerSelectedKey> & InKeys,const bool bInSync=true)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095180)

<a id="sym-1095213"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::AddSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 41 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::AddSelectedKeys(const TSet<FSequencerSelectedKey> & InKeys,const bool bInSync=true)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095181)

<a id="sym-1095214"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 43 · prototype

```
const TSet<FSequencerSelectedKey> & UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetHoveredKeys() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095183)

<a id="sym-1095215"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 44 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearHoveredKeys(const bool bInSync=true)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095184)

<a id="sym-1095216"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 45 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetHoveredKeys(const TSet<FSequencerSelectedKey> & InKeys)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095185)

<a id="sym-1095217"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearSelectedAndHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 47 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearSelectedAndHoveredKeys(const bool bInSync=true)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095186)

<a id="sym-1095218"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetSelectedAndHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 48 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetSelectedAndHoveredKeys(const TSet<FSequencerSelectedKey> & InSelectedKeys,const bool bInSync=true)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095187)

<a id="sym-1095219"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetSelectionPreview

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 50 · prototype

```
const TMap<FSequencerSelectedKey,ESelectionPreviewState> & UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetSelectionPreview() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095189)

<a id="sym-1095220"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearSelectionPreview

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 51 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ClearSelectionPreview()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095190)

<a id="sym-1095221"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetSelectionPreview

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 52 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SetSelectionPreview(const TMap<FSequencerSelectedKey,ESelectionPreviewState> & InPreview)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095191)

<a id="sym-1095222"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ResetHoveredKeysAndSelectionPreview

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 54 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ResetHoveredKeysAndSelectionPreview()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095192)

<a id="sym-1095223"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeySelected

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 56 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeySelected(const FSequencerSelectedKey & InKey) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095193)

<a id="sym-1095224"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeyHovered

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 57 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeyHovered(const FSequencerSelectedKey & InKey) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095195)

<a id="sym-1095225"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetKeyPreviewSelectionState

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 59 · prototype

```
ESelectionPreviewState UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetKeyPreviewSelectionState(const FSequencerSelectedKey & InKey) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095197)

<a id="sym-1095226"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SelectKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 61 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SelectKeys(const TSet<FSequencerSelectedKey> & InKeys,const bool bInAddToSelection=false)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095199)

<a id="sym-1095227"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SelectKeysUnderMouse

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 62 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SelectKeysUnderMouse(const FMouseInputData & InMouseInput,const bool bInAddToSelection=false)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095200)

<a id="sym-1095228"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::RefreshSelectedKeysFromCurveEditor

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 64 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::RefreshSelectedKeysFromCurveEditor()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095201)

<a id="sym-1095229"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SyncSelectionToSequencerAndCurveEditor

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 66 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SyncSelectionToSequencerAndCurveEditor()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095204)

<a id="sym-1095230"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HasAnySelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 70 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HasAnySelectedKeys() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095177)

<a id="sym-1095231"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HasAnyPreviewSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 71 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HasAnyPreviewSelectedKeys() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095188)

<a id="sym-1095232"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HasAnyHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 72 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HasAnyHoveredKeys() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095182)

<a id="sym-1095233"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeySelected

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 74 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeySelected(const TViewModelPtr<IKeyExtension> & InOwner,const FKeyHandle InKey) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095194)

<a id="sym-1095234"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeyHovered

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 75 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsKeyHovered(const TViewModelPtr<IKeyExtension> & InOwner,const FKeyHandle InKey) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095196)

<a id="sym-1095235"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetPreviewSelectionState

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 77 · prototype

```
EKeySelectionPreviewState UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetPreviewSelectionState(const TViewModelPtr<IKeyExtension> & InOwner,const FKeyHandle InKey) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095198)

<a id="sym-1095236"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::FScopedIgnoreCurveEditorSelectionChanged::FScopedIgnoreCurveEditorSelectionChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 85 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::FScopedIgnoreCurveEditorSelectionChanged::FScopedIgnoreCurveEditorSelectionChanged(FToolableTimelineKeySelection & InOwner)
```

AST · строки 85–90

```
86 Инициализирует — : Owner(InOwner)
88 Операция — ++Owner.IgnoreCurveEditorSelectionChangedCount
89 Записывает в Owner.bIgnoreCurveEditorSelectionChanged значение true
```

<a id="sym-1095237"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::FScopedIgnoreCurveEditorSelectionChanged::~FScopedIgnoreCurveEditorSelectionChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 92 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::FScopedIgnoreCurveEditorSelectionChanged::~FScopedIgnoreCurveEditorSelectionChanged()
```

AST · строки 92–101

```
94 Объявляет — const int32 NewCount = --Owner.IgnoreCurveEditorSelectionChangedCount;
95 Вызывает check(NewCount >= 0)
97 Если (NewCount == 0)
99   Записывает в Owner.bIgnoreCurveEditorSelectionChanged значение false
```

<a id="sym-1095238"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::EnsureCurveEditorSelectionDelegateBound

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 107 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::EnsureCurveEditorSelectionDelegateBound(const TSharedPtr<FCurveEditor> & InCurveEditor)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095168)

<a id="sym-1095239"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::UnbindCurveEditorSelectionDelegate

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 108 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::UnbindCurveEditorSelectionDelegate()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095169)

<a id="sym-1095240"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HandleSequencerKeySelectionChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 110 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HandleSequencerKeySelectionChanged()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095170)

<a id="sym-1095241"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HandleCurveEditorKeySelectionChanged

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 111 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::HandleCurveEditorKeySelectionChanged()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095171)

<a id="sym-1095242"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ApplySelectedKeysFromCurveEditor

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 113 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::ApplySelectedKeysFromCurveEditor(const TSet<FSequencerSelectedKey> & InSelectedKeys)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095172)

<a id="sym-1095243"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::BuildSelectedKeysFromSequencer

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 115 · prototype

```
TSet<FSequencerSelectedKey> UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::BuildSelectedKeysFromSequencer() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095173)

<a id="sym-1095244"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::BuildSelectedKeysFromCurveEditor

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 116 · prototype

```
TSet<FSequencerSelectedKey> UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::BuildSelectedKeysFromCurveEditor() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095174)

<a id="sym-1095245"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetCurveModelToChannelModelMap

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 118 · prototype

```
const FCurveModelToChannelModelMap & UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::GetCurveModelToChannelModelMap(FCurveEditor & InCurveEditor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1095246"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsSelectionPreviewEqual

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 120 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsSelectionPreviewEqual(const TMap<FSequencerSelectedKey,ESelectionPreviewState> & InPreview) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095176)

<a id="sym-1095247"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SyncKeySelectionToSequencer

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 122 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SyncKeySelectionToSequencer()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095202)

<a id="sym-1095248"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SyncKeySelectionToCurveEditor

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 123 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::SyncKeySelectionToCurveEditor()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095203)

<a id="sym-1095249"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsSimpleView

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineKeySelection.h, строка 125 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeySelection::IsSimpleView() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095205)

<a id="sym-1095250"></a>

## UE::Sequencer::ToolableTimeline::Utils::KeyRendererResultToSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.cpp, строка 24 · function

```
TSet<FSequencerSelectedKey> UE::Sequencer::ToolableTimeline::Utils::KeyRendererResultToSelectedKeys(const TArrayView<const FKeyRenderer::FKeysForModel> & InKeys)
```

AST · строки 24–71

```
26 Объявляет — TSet<FSequencerSelectedKey> OutSelectedKeys;
28 Если (InKeys.IsEmpty())
30   Возвращает OutSelectedKeys
34 Объявляет — int32 TotalKeys = 0;
35 Перебор — for (const FKeyRenderer::FKeysForModel& Result : InKeys)
37   Обновляет TotalKeys операцией += с Result.Keys.Num()
40 Вызывает OutSelectedKeys.Reserve(TotalKeys)
42 Перебор — for (const FKeyRenderer::FKeysForModel& Result : InKeys)
44   Если (Result.Keys.IsEmpty())
46     Переходит к следующей итерации — continue;
49   Объявляет — const TViewModelPtr<FChannelModel> Channel = Result.Model.ImplicitCast();
50   Если (!Channel.IsValid())
52     Переходит к следующей итерации — continue;
55   Объявляет — UMovieSceneSection* const InSectionObject = Channel->GetSection();
56   Если (!InSectionObject)
58     Переходит к следующей итерации — continue;
61   Перебор — for (const FKeyHandle Key : Result.Keys)
63     Если (Key.IsValid())
65       Вызывает OutSelectedKeys.Emplace(FSequencerSelectedKey(*InSectionObject, Channel, Key))
70 Возвращает OutSelectedKeys
```

<a id="sym-1095251"></a>

## UE::Sequencer::ToolableTimeline::Utils::GetFirstKeyTime

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.cpp, строка 73 · function

```
TOptional<FFrameTime> UE::Sequencer::ToolableTimeline::Utils::GetFirstKeyTime(const TSet<FSequencerSelectedKey> & InKeys)
```

AST · строки 73–102

```
75 Если (InKeys.IsEmpty())
77   Возвращает TOptional<FFrameTime>()
80 Объявляет — const FSequencerSelectedKey FirstKey = InKeys.Array()[0];
82 Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = FirstKey.WeakChannel.Pin();
83 Если (!ChannelModel.IsValid())
85   Возвращает TOptional<FFrameTime>()
88 Объявляет — const TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea();
89 Если (!KeyArea.IsValid())
91   Возвращает TOptional<FFrameTime>()
94 Объявляет — TArray<FKeyHandle> KeyHandles;
95 Вызывает KeyHandles.Add(FirstKey.KeyHandle)
97 Объявляет — TArray<FFrameNumber> KeyTimes;
98 Вызывает KeyTimes.SetNumUninitialized(1)
99 Вызывает KeyArea->GetKeyTimes(KeyHandles, KeyTimes)
101 Возвращает FFrameTime(KeyTimes[0])
```

<a id="sym-1095252"></a>

## UE::Sequencer::ToolableTimeline::Utils::GetMinMaxKeyRange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.cpp, строка 104 · function

```
bool UE::Sequencer::ToolableTimeline::Utils::GetMinMaxKeyRange(const TArray<FFrameNumber> & InKeyTimes,TRange<FFrameNumber> & OutRange)
```

AST · строки 104–123

```
106 Если (InKeyTimes.IsEmpty())
108   Возвращает false
111 Объявляет — FFrameNumber MinTime = InKeyTimes[0];
112 Объявляет — FFrameNumber MaxTime = InKeyTimes[0];
114 Перебор — for (const FFrameNumber& Time : InKeyTimes)
116   Записывает в MinTime значение FMath::Min(MinTime, Time)
117   Записывает в MaxTime значение FMath::Max(MaxTime, Time)
120 Записывает в OutRange значение TRange<FFrameNumber>(MinTime, MaxTime)
122 Возвращает MinTime != MaxTime
```

<a id="sym-1095253"></a>

## UE::Sequencer::ToolableTimeline::Utils::GetSequencerCurveEditor

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.cpp, строка 125 · function

```
TSharedPtr<FCurveEditor> UE::Sequencer::ToolableTimeline::Utils::GetSequencerCurveEditor(const ISequencer & InSequencer)
```

AST · строки 125–129

```
127 Объявляет — const FCurveEditorExtension* const CurveEditorExtension = InSequencer.GetViewModel()->CastDynamic<FCurveEditorExtension>();
128 Возвращает CurveEditorExtension ? CurveEditorExtension->GetCurveEditor() : nullptr
```

<a id="sym-1095254"></a>

## UE::Sequencer::ToolableTimeline::Utils::NormalizeRange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.cpp, строка 131 · function

```
TRange<FFrameNumber> UE::Sequencer::ToolableTimeline::Utils::NormalizeRange(const TRange<FFrameNumber> & InRange)
```

AST · строки 131–164

```
133 Объявляет — FFrameNumber StartInclusive;
134 Объявляет — FFrameNumber EndExclusive;
136 Если (!InRange.GetLowerBound().IsOpen())
138   Записывает в StartInclusive значение InRange.GetLowerBoundValue()
139   Если (InRange.GetLowerBound().IsExclusive())
141     Записывает в StartInclusive значение StartInclusive + 1
145 Если (!InRange.GetUpperBound().IsOpen())
147   Записывает в EndExclusive значение InRange.GetUpperBoundValue()
148   Если (InRange.GetUpperBound().IsInclusive())
150     Записывает в EndExclusive значение EndExclusive + 1
153 Иначе
155   Записывает в EndExclusive значение StartInclusive + 1
158 Если (EndExclusive <= StartInclusive)
160   Записывает в EndExclusive значение StartInclusive + 1
163 Возвращает TRange<FFrameNumber>(StartInclusive, EndExclusive)
```

<a id="sym-1095255"></a>

## UE::Sequencer::ToolableTimeline::Utils::TickFrameToString

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.cpp, строка 166 · function

```
FString UE::Sequencer::ToolableTimeline::Utils::TickFrameToString(const ISequencer & InSequencer,const FFrameNumber & InFrame,const bool bInRemoveLeadingZeros,const bool bInUnsigned)
```

AST · строки 166–178

```
169 Объявляет — const TSharedPtr<INumericTypeInterface<double>> NumericTypeInterface = InSequencer.GetNumericTypeInterface();
170 Если (!NumericTypeInterface.IsValid())
172   Возвращает FString()
175 Объявляет — const FString TickFrameString = NumericTypeInterface->ToString(InFrame.Value);
177 Возвращает CleanTickFrameString(InSequencer, TickFrameString, bInRemoveLeadingZeros, bInUnsigned)
```

<a id="sym-1095256"></a>

## UE::Sequencer::ToolableTimeline::Utils::CleanTickFrameString

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.cpp, строка 180 · function

```
FString UE::Sequencer::ToolableTimeline::Utils::CleanTickFrameString(const ISequencer & InSequencer,const FString & InString,const bool bInRemoveLeadingZeros,const bool bInUnsigned)
```

AST · строки 180–203

```
183 Объявляет — FString OutString = InString;
185 Объявляет — const bool bIsNegative = !bInUnsigned && OutString.StartsWith(TEXT("-"));
187 Вызывает OutString.ReplaceInline(TEXT("*"), TEXT(""))
188 Вызывает OutString.ReplaceInline(TEXT(" "), TEXT(""))
189 Вызывает OutString.ReplaceInline(TEXT("-"), TEXT(""))
191 Объявляет — const USequencerSettings* const SequencerSettings = InSequencer.GetSequencerSettings();
192 Если (SequencerSettings && bInRemoveLeadingZeros)
194   Вызывает RemoveFrameStringLeadingZeros(InSequencer, OutString)
197 Если (bIsNegative)
199   Вызывает OutString.InsertAt(0, TEXT("-"))
202 Возвращает OutString
```

<a id="sym-1095257"></a>

## UE::Sequencer::ToolableTimeline::Utils::RemoveFrameStringLeadingZeros

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.cpp, строка 205 · function

```
bool UE::Sequencer::ToolableTimeline::Utils::RemoveFrameStringLeadingZeros(const ISequencer & InSequencer,FString & InOutString)
```

AST · строки 205–255

```
207 Объявляет — const TSharedPtr<INumericTypeInterface<double>> NumericTypeInterface = InSequencer.GetNumericTypeInterface();
208 Если (!NumericTypeInterface.IsValid())
210   Возвращает false
213 Объявляет — const USequencerSettings* const SequencerSettings = InSequencer.GetSequencerSettings();
214 Если (!SequencerSettings)
216   Возвращает false
219 Объявляет — bool bChanged = false;
221 Выбор ветви — switch (SequencerSettings->GetTimeDisplayFormat())
223   Ветка EFrameNumberDisplayFormats::DropFrameTimecode
224   Ветка EFrameNumberDisplayFormats::NonDropFrameTimecode
226     Объявляет — FString Stripped = InOutString;
227     Обновляет bChanged операцией |= с Stripped.ReplaceInline(TEXT("["), TEXT("")) > 0
228     Обновляет bChanged операцией |= с Stripped.ReplaceInline(TEXT("]"), TEXT("")) > 0
230     Объявляет — TArray<FString> Parts;
231     Вызывает Stripped.ParseIntoArray(Parts, TEXT(":"), false)
233     Цикл с условием — while (Parts.Num() > 1 && Parts[0] == TEXT("00"))
235       Вызывает Parts.RemoveAt(0)
236       Записывает в bChanged значение true
239     Записывает в Stripped значение FString::Join(Parts, TEXT(":"))
240     Записывает в InOutString значение TEXT("[") + Stripped + TEXT("]")
242     Выходит из ближайшего цикла или switch — break;
243   Ветка default
244   Ветка EFrameNumberDisplayFormats::Frames
245     Цикл с условием — while (InOutString.StartsWith(TEXT("0")) && InOutString.Len() > 1)
247       Обновляет bChanged операцией |= с InOutString.RemoveFromStart(TEXT("0"))
249     Выходит из ближайшего цикла или switch — break;
250   Ветка EFrameNumberDisplayFormats::Seconds
251     Выходит из ближайшего цикла или switch — break;
254 Возвращает bChanged
```

<a id="sym-1095258"></a>

## UE::Sequencer::ToolableTimeline::Utils::MakeTickRangeFromDisplayFrame

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.cpp, строка 257 · function

```
TRange<FFrameNumber> UE::Sequencer::ToolableTimeline::Utils::MakeTickRangeFromDisplayFrame(const FFrameNumber InDisplayFrame,const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution)
```

AST · строки 257–270

```
260 Объявляет — const FFrameTime StartTick = FFrameRate::TransformTime(FFrameTime(InDisplayFrame) , InDisplayRate, InTickResolution);
263 Объявляет — const FFrameTime EndExclusiveTick = FFrameRate::TransformTime(FFrameTime(InDisplayFrame + 1) , InDisplayRate, InTickResolution);
266 Возвращает TRange<FFrameNumber>( TRangeBound<FFrameNumber>::Inclusive(StartTick.FloorToFrame()), TRangeBound<FFrameNumber>::Exclusive(EndExclusiveTick.CeilToFrame()) )
```

<a id="sym-1095259"></a>

## UE::Sequencer::ToolableTimeline::Utils::GetAllCurveModelKeyHandles

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.cpp, строка 272 · function

```
TSet<FKeyHandle> UE::Sequencer::ToolableTimeline::Utils::GetAllCurveModelKeyHandles(FCurveModel & InCurveModel)
```

AST · строки 272–284

```
274 Объявляет — TArray<FKeyHandle> KeyHandles;
275 Вызывает InCurveModel.GetAllKeys(KeyHandles)
277 Объявляет — TSet<FKeyHandle> Result;
278 Перебор — for (const FKeyHandle KeyHandle : KeyHandles)
280   Вызывает Result.Add(KeyHandle)
283 Возвращает Result
```

<a id="sym-1095260"></a>

## UE::Sequencer::ToolableTimeline::Utils::GetAllChannelKeyHandles

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.cpp, строка 286 · function

```
TSet<FKeyHandle> UE::Sequencer::ToolableTimeline::Utils::GetAllChannelKeyHandles(FMovieSceneChannel & InChannel)
```

AST · строки 286–298

```
288 Объявляет — TArray<FKeyHandle> KeyHandles;
289 Вызывает InChannel.GetKeys(TRange<FFrameNumber>::All(), nullptr, &KeyHandles)
291 Объявляет — TSet<FKeyHandle> Result;
292 Перебор — for (const FKeyHandle KeyHandle : KeyHandles)
294   Вызывает Result.Add(KeyHandle)
297 Возвращает Result
```

<a id="sym-1095261"></a>

## UE::Sequencer::ToolableTimeline::Utils::AreKeyHandleSetsEqual

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.cpp, строка 300 · function

```
bool UE::Sequencer::ToolableTimeline::Utils::AreKeyHandleSetsEqual(const TSet<FKeyHandle> & InA,const TSet<FKeyHandle> & InB)
```

AST · строки 300–316

```
302 Если (InA.Num() != InB.Num())
304   Возвращает false
307 Перебор — for (const FKeyHandle KeyHandle : InA)
309   Если (!InB.Contains(KeyHandle))
311     Возвращает false
315 Возвращает true
```

<a id="sym-1095262"></a>

## UE::Sequencer::ToolableTimeline::Utils::ShouldUseControlModifierToMoveKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.cpp, строка 318 · function

```
bool UE::Sequencer::ToolableTimeline::Utils::ShouldUseControlModifierToMoveKeys()
```

AST · строки 318–322

```
320 Объявляет — const UToolableTimelineSettings* const Settings = GetDefault<UToolableTimelineSettings>();
321 Возвращает !Settings || Settings->Settings.bUseControlModifierToMoveKeys
```

<a id="sym-1095263"></a>

## UE::Sequencer::ToolableTimeline::Utils::KeyRendererResultToSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.h, строка 27 · prototype

```
TSet<FSequencerSelectedKey> UE::Sequencer::ToolableTimeline::Utils::KeyRendererResultToSelectedKeys(const TArrayView<const FKeyRenderer::FKeysForModel> & InKeys)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095250)

Комментарий исходника

```
Convert a SequencerCore FKeyRenderer hittest query to FSequencerSelectedKeys
```

<a id="sym-1095264"></a>

## UE::Sequencer::ToolableTimeline::Utils::GetFirstKeyTime

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.h, строка 30 · prototype

```
TOptional<FFrameTime> UE::Sequencer::ToolableTimeline::Utils::GetFirstKeyTime(const TSet<FSequencerSelectedKey> & InKeys)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095251)

Комментарий исходника

```
@return Time of the first key in a set of selected keys
```

<a id="sym-1095265"></a>

## UE::Sequencer::ToolableTimeline::Utils::GetMinMaxKeyRange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.h, строка 40 · prototype

```
bool UE::Sequencer::ToolableTimeline::Utils::GetMinMaxKeyRange(const TArray<FFrameNumber> & InKeyTimes,TRange<FFrameNumber> & OutRange)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095252)

Комментарий исходника

```
Determines the minimum and maximum key times from a given array of key times.

@param InKeyTimes The array of key times to process.
@param OutRange Reference to a variable that will be set to the range of key times.

@return True if the minimum and maximum times are different, false otherwise.
```

<a id="sym-1095266"></a>

## UE::Sequencer::ToolableTimeline::Utils::GetSequencerCurveEditor

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.h, строка 43 · prototype

```
TSharedPtr<FCurveEditor> UE::Sequencer::ToolableTimeline::Utils::GetSequencerCurveEditor(const ISequencer & InSequencer)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095253)

Комментарий исходника

```
Attempts to the the curve editor instance for a sequencer instance
```

<a id="sym-1095267"></a>

## UE::Sequencer::ToolableTimeline::Utils::NormalizeRange

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.h, строка 46 · prototype

```
TRange<FFrameNumber> UE::Sequencer::ToolableTimeline::Utils::NormalizeRange(const TRange<FFrameNumber> & InRange)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095254)

Комментарий исходника

```
Makes sure exclusive and inclusive frames are adjusted accordingly
```

<a id="sym-1095268"></a>

## UE::Sequencer::ToolableTimeline::Utils::TickFrameToString

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.h, строка 59 · prototype

```
FString UE::Sequencer::ToolableTimeline::Utils::TickFrameToString(const ISequencer & InSequencer,const FFrameNumber & InFrame,const bool bInRemoveLeadingZeros,const bool bInUnsigned)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095255)

Комментарий исходника

```
Converts a sequencer tick frame number to its string representation based on the provided formatting options.

@param InSequencer The sequencer instance providing context for numeric type interface and settings.
@param InFrame The frame number to be converted to a string.
@param bInRemoveLeadingZeros If true, leading zeros will be removed from the resulting string.
@param bInUnsigned If true, the resulting string will be treated as an unsigned value (no negative sign).

@return A string representation of the frame number, formatted according to the specified options.
        Returns an empty string if the numeric type interface is invalid.
```

<a id="sym-1095269"></a>

## UE::Sequencer::ToolableTimeline::Utils::CleanTickFrameString

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.h, строка 72 · prototype

```
FString UE::Sequencer::ToolableTimeline::Utils::CleanTickFrameString(const ISequencer & InSequencer,const FString & InString,const bool bInRemoveLeadingZeros,const bool bInUnsigned)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095256)

Комментарий исходника

```
Cleans and modifies a tick frame string by removing unwanted characters and optionally removing leading zeros.

@param InSequencer A reference to the sequencer instance that provides settings for formatting the string.
@param InString The input string representing a tick frame.
@param bInRemoveLeadingZeros A boolean indicating whether to remove leading zeros from the string.
@param bInUnsigned A boolean specifying whether the number should be treated as unsigned.

@return The cleaned and formatted tick frame string.
```

<a id="sym-1095270"></a>

## UE::Sequencer::ToolableTimeline::Utils::RemoveFrameStringLeadingZeros

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.h, строка 83 · prototype

```
bool UE::Sequencer::ToolableTimeline::Utils::RemoveFrameStringLeadingZeros(const ISequencer & InSequencer,FString & InOutString)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095257)

Комментарий исходника

```
Removes leading zeros from a string representation of a frame, based on the sequencer's time display format settings.

@param InSequencer Reference to the sequencer containing settings and numeric type interfaces.
@param InOutString The string to be processed. Leading zeros are removed and the string is updated in place.

@return True if the string was modified, false otherwise.
```

<a id="sym-1095271"></a>

## UE::Sequencer::ToolableTimeline::Utils::MakeTickRangeFromDisplayFrame

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.h, строка 95 · prototype

```
TRange<FFrameNumber> UE::Sequencer::ToolableTimeline::Utils::MakeTickRangeFromDisplayFrame(const FFrameNumber InDisplayFrame,const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095258)

Комментарий исходника

```
Generates a tick range that corresponds to a specific display frame.

@param InDisplayFrame The frame number in the display rate to generate the tick range for.
@param InDisplayRate The display frame rate used to interpret the display frame.
@param InTickResolution The tick resolution frame rate to which the display frame is transformed.

@return The tick range in terms of frame numbers at the specified tick resolution, spanning from
        the inclusive start of the target frame to the exclusive end of the next frame.
```

<a id="sym-1095272"></a>

## UE::Sequencer::ToolableTimeline::Utils::ShouldUseControlModifierToMoveKeys

Source/Editor/Sequencer/Private/ToolableTimeline/ToolableTimelineUtils.h, строка 98 · prototype

```
bool UE::Sequencer::ToolableTimeline::Utils::ShouldUseControlModifierToMoveKeys()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095262)

<a id="sym-1095273"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineToolFactory::~IToolableTimelineToolFactory

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/Factories/IToolableTimelineToolFactory.h, строка 20 · prototype

```
UE::Sequencer::ToolableTimeline::IToolableTimelineToolFactory::~IToolableTimelineToolFactory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1095274"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineToolFactory::GetIdentifier

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/Factories/IToolableTimelineToolFactory.h, строка 28 · prototype

```
FName UE::Sequencer::ToolableTimeline::IToolableTimelineToolFactory::GetIdentifier() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095275"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineToolFactory::GetPriority

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/Factories/IToolableTimelineToolFactory.h, строка 37 · prototype

```
float UE::Sequencer::ToolableTimeline::IToolableTimelineToolFactory::GetPriority() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095276"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineToolFactory::RequiresDragThresholdToActivate

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/Factories/IToolableTimelineToolFactory.h, строка 40 · function

```
bool UE::Sequencer::ToolableTimeline::IToolableTimelineToolFactory::RequiresDragThresholdToActivate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-1095277"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineToolFactory::WantsToActivate

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/Factories/IToolableTimelineToolFactory.h, строка 49 · prototype

```
bool UE::Sequencer::ToolableTimeline::IToolableTimelineToolFactory::WantsToActivate(const FMouseInputData & InMouseInput,const bool bInMouseHitKeyFrame) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095278"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineToolFactory::WantsToActivateOnDoubleClick

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/Factories/IToolableTimelineToolFactory.h, строка 58 · function

```
bool UE::Sequencer::ToolableTimeline::IToolableTimelineToolFactory::WantsToActivateOnDoubleClick(const FMouseInputData & InMouseInput,const bool bInMouseHitKeyFrame) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-1095279"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineToolFactory::CreateTool

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/Factories/IToolableTimelineToolFactory.h, строка 69 · prototype

```
TSharedRef<FToolableTimelineBaseTool> UE::Sequencer::ToolableTimeline::IToolableTimelineToolFactory::CreateTool(FToolableTimeline & InTimeline) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095280"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::~IToolableTimelineEditTool

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 26 · prototype

```
UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::~IToolableTimelineEditTool()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1095281"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::operator ==

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 28 · function

```
bool UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::operator ==(const IToolableTimelineEditTool & InOther) const
```

AST · строки 28–31

```
30 Возвращает GetIdentifier().IsEqual(InOther.GetIdentifier())
```

<a id="sym-1095282"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::GetIdentifier

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 34 · prototype

```
FName UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::GetIdentifier() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095283"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::GetLabel

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 37 · prototype

```
FText UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::GetLabel() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095284"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::GetDescription

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 40 · prototype

```
FText UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::GetDescription() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095285"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::BindCommands

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 46 · function

```
void UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::BindCommands(const TSharedRef<FUICommandList> & InCommandBindings)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1095286"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::UnbindCommands

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 51 · function

```
void UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::UnbindCommands(const TSharedRef<FUICommandList> & InCommandBindings)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1095287"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::NotifyToolActivated

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 57 · function

```
void UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::NotifyToolActivated(const FMouseInputData & InMouseInput,const FFrameTime & InInputTickTime)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1095288"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::NotifyToolDeactivated

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 63 · function

```
void UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::NotifyToolDeactivated()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1095289"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::IsCloseRequested

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 66 · prototype

```
bool UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::IsCloseRequested() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095290"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::RequestClose

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 72 · prototype

```
void UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::RequestClose(const bool bInClose=true)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095291"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::OnToolClosed

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 77 · function

```
FSimpleMulticastDelegate & UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::OnToolClosed()
```

Границы Ctags · строки 77–77

```
77 Возвращает OnCloseDelegate
```

<a id="sym-1095292"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::WantsDeferredDragThresholdActivation

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 80 · function

```
bool UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::WantsDeferredDragThresholdActivation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-1095293"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::WantsPriorityOverControllerHit

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 88 · function

```
bool UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::WantsPriorityOverControllerHit(const FMouseInputData & InMouseInput) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–91

```
90 Возвращает false
```

<a id="sym-1095294"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::WantsInputPrepass

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 100 · prototype

```
bool UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::WantsInputPrepass(const FMouseInputData & InMouseInput) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095295"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::Paint

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 103 · prototype

```
int32 UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::Paint(FMouseDrawInputData & MouseDrawInput) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095296"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::GetToolRange

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 106 · prototype

```
TRange<FFrameNumber> UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::GetToolRange() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095297"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::GetToolRangeKeys

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 109 · prototype

```
TSet<FSequencerSelectedKey> UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::GetToolRangeKeys() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095298"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::GetDragIndicatorTickRange

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 112 · function

```
TRange<FFrameTime> UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::GetDragIndicatorTickRange(const FMouseInputData & InMouseInput) const
```

AST · строки 112–115

```
114 Возвращает TRange<FFrameTime>()
```

<a id="sym-1095299"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::ShouldHideScrubberOnActivation

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 118 · function

```
bool UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::ShouldHideScrubberOnActivation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–118

```
118 Возвращает true
```

<a id="sym-1095300"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::ShouldShowDragRangeIndicator

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 121 · function

```
bool UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::ShouldShowDragRangeIndicator() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–121

```
121 Возвращает false
```

<a id="sym-1095301"></a>

## UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::ShouldDeactivateOnOutlinerSelectionChanged

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/IToolableTimelineEditTool.h, строка 124 · function

```
bool UE::Sequencer::ToolableTimeline::IToolableTimelineEditTool::ShouldDeactivateOnOutlinerSelectionChanged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–124

```
124 Возвращает false
```

<a id="sym-1095302"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::FToolableTimelineBaseTool

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.cpp, строка 14 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::FToolableTimelineBaseTool(const TSharedRef<FToolableTimeline> & InTimeline)
```

AST · строки 14–17

```
15 Инициализирует — : WeakTimeline(InTimeline)
16 Пустое тело функции.
```

<a id="sym-1095303"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::NotifyToolActivated

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.cpp, строка 19 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::NotifyToolActivated(const FMouseInputData & InMouseInput,const FFrameTime & InInputTickTime)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1095304"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::NotifyToolDeactivated

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.cpp, строка 23 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::NotifyToolDeactivated()
```

AST · строки 23–28

```
25 Объявляет — FToolableTimelineKeySelection& TimelineKeySelection = GetTimelineKeySelection();
26 Вызывает TimelineKeySelection.ResetHoveredKeysAndSelectionPreview()
27 Вызывает TimelineKeySelection.ClearSelectedKeys()
```

<a id="sym-1095305"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::IsCloseRequested

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.cpp, строка 30 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::IsCloseRequested() const
```

AST · строки 30–33

```
32 Возвращает bCloseRequested
```

<a id="sym-1095306"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::RequestClose

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.cpp, строка 35 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::RequestClose(const bool bInClose)
```

Выполняет присваивание bCloseRequested из bInClose. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в bCloseRequested значение bInClose
```

<a id="sym-1095307"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::GetToolRangeKeys

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.cpp, строка 40 · function

```
TSet<FSequencerSelectedKey> UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::GetToolRangeKeys() const
```

AST · строки 40–84

```
42 Объявляет — const TSharedRef<FToolableTimeline> Timeline = GetTimelineChecked();
43 Объявляет — const TRange<FFrameNumber> ToolRange = GetToolRange();
45 Объявляет — TSet<FSequencerSelectedKey> OutKeys;
47 Объявляет — const TSet<TWeakViewModelPtr<FChannelModel>>& ChannelModels = Timeline->GetChannelModels();
48 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannelModel : ChannelModels)
50   Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = WeakChannelModel.Pin();
51   Если (!ChannelModel.IsValid())
53     Переходит к следующей итерации — continue;
56   Объявляет — const TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea();
57   Если (!KeyArea.IsValid())
59     Переходит к следующей итерации — continue;
62   Объявляет — UMovieSceneSection* const Section = ChannelModel->GetSection();
63   Если (!Section)
65     Переходит к следующей итерации — continue;
68   Объявляет — FMovieSceneChannel* const Channel = ChannelModel->GetChannel();
69   Если (!Channel)
71     Переходит к следующей итерации — continue;
74   Объявляет — TArray<FKeyHandle> ChannelKeyHandles;
75   Вызывает Channel->GetKeys(ToolRange, nullptr, &ChannelKeyHandles)
77   Перебор — for (const FKeyHandle KeyHandle : ChannelKeyHandles)
79     Вызывает OutKeys.Add(FSequencerSelectedKey(*Section, ChannelModel, KeyHandle))
83 Возвращает OutKeys
```

<a id="sym-1095308"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::GetTimelineChecked

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.cpp, строка 86 · function

```
TSharedRef<FToolableTimeline> UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::GetTimelineChecked() const
```

AST · строки 86–91

```
88 Объявляет — const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin();
89 Вызывает check(Timeline.IsValid())
90 Возвращает Timeline.ToSharedRef()
```

<a id="sym-1095309"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::GetTimelineKeySelection

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.cpp, строка 93 · function

```
FToolableTimelineKeySelection & UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::GetTimelineKeySelection() const
```

Границы Ctags · строки 93–96

```
95 Возвращает GetTimelineChecked()->GetKeySelection()
```

<a id="sym-1095310"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::HitTestLabelArea

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.cpp, строка 98 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::HitTestLabelArea(const FMouseInputData & InMouseInput) const
```

AST · строки 98–152

```
100 Объявляет — const TSharedPtr<FToolableTimeline> Timeline = WeakTimeline.Pin();
101 Если (!Timeline.IsValid())
103   Возвращает false
106 Объявляет — static constexpr double DragToleranceSlateUnits = 0.0;
107 Объявляет — static constexpr double MouseTolerance = 0.0;
108 Объявляет — constexpr double TotalTolerance = DragToleranceSlateUnits + MouseTolerance;
110 Объявляет — const FVector2D PointerPosition = InMouseInput.PointerEvent.GetScreenSpacePosition();
111 Объявляет — const FVector2D HitTestPixel = InMouseInput.Geometry.AbsoluteToLocal(PointerPosition);
113 Объявляет — const double HeightPx = InMouseInput.Geometry.GetLocalSize().Y;
114 Объявляет — const double TickSize = Timeline->GetTimeSliderController()->GetMajorTickDrawSize();
115 Объявляет — const double HalfTickSize = TickSize * 0.5;
117 Объявляет — auto HitTestTop = [&HitTestPixel, TotalTolerance](const double InHeight) -> bool { return HitTestPixel.Y <= InHeight + TotalTolerance; };
121 Объявляет — auto HitTestBottom = [&HitTestPixel, TotalTolerance, HeightPx](const double InHeight) -> bool { return HitTestPixel.Y >= (HeightPx - InHeight) - TotalTolerance; };
126 Выбор ветви — switch (Timeline->GetTimelineSettings().Settings.LabelVerticalAlignment)
128   Ветка VAlign_Top
129     Если (HitTestTop(TickSize))
131       Возвращает true
133     Выходит из ближайшего цикла или switch — break;
134   Ветка VAlign_Bottom
135     Если (HitTestBottom(TickSize))
137       Возвращает true
139     Выходит из ближайшего цикла или switch — break;
140   Ветка VAlign_Center
141     Если (HitTestTop(HalfTickSize) || HitTestBottom(HalfTickSize))
143       Возвращает true
145     Выходит из ближайшего цикла или switch — break;
146   Ветка default
147   Ветка VAlign_Fill
148     Выходит из ближайшего цикла или switch — break;
151 Возвращает false
```

<a id="sym-1095311"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::HitTestLabelArea::__anon9b38b84a0102

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.cpp, строка 118 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::HitTestLabelArea::__anon9b38b84a0102(const double InHeight)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [&HitTestPixel, TotalTolerance]
119 Возвращает HitTestPixel.Y <= InHeight + TotalTolerance
```

<a id="sym-1095312"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::HitTestLabelArea::__anon9b38b84a0202

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.cpp, строка 122 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::HitTestLabelArea::__anon9b38b84a0202(const double InHeight)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [&HitTestPixel, TotalTolerance, HeightPx]
123 Возвращает HitTestPixel.Y >= (HeightPx - InHeight) - TotalTolerance
```

<a id="sym-1095313"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::IsValidToolRange

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.cpp, строка 154 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::IsValidToolRange(const TRange<FFrameNumber> & InRange)
```

AST · строки 154–159

```
156 Возвращает !InRange.IsEmpty() && InRange.HasLowerBound() && InRange.HasUpperBound()
```

<a id="sym-1095314"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::HasValidToolRange

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.cpp, строка 161 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::HasValidToolRange() const
```

AST · строки 161–164

```
163 Возвращает IsValidToolRange(GetToolRange())
```

<a id="sym-1095315"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::FToolableTimelineBaseTool

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 24 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::FToolableTimelineBaseTool(const TSharedRef<FToolableTimeline> & InTimeline)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095302)

<a id="sym-1095316"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::~FToolableTimelineBaseTool

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 25 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::~FToolableTimelineBaseTool()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1095317"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::NotifyToolActivated

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 29 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::NotifyToolActivated(const FMouseInputData & InMouseInput,const FFrameTime & InInputTickTime)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095303)

<a id="sym-1095318"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::NotifyToolDeactivated

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 30 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::NotifyToolDeactivated()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095304)

<a id="sym-1095319"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::IsCloseRequested

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 32 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::IsCloseRequested() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095305)

<a id="sym-1095320"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::RequestClose

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 33 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::RequestClose(const bool bInClose=true)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095306)

<a id="sym-1095321"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::GetToolRangeKeys

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 35 · prototype

```
TSet<FSequencerSelectedKey> UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::GetToolRangeKeys() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095307)

<a id="sym-1095322"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::GetTimelineChecked

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 39 · prototype

```
TSharedRef<FToolableTimeline> UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::GetTimelineChecked() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095308)

<a id="sym-1095323"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::IsDragging

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 41 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::IsDragging() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-1095324"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::HasHoverHit

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 43 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::HasHoverHit() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-1095325"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::CanPersistThroughChannelRecache

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 46 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::CanPersistThroughChannelRecache() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-1095326"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::OnChannelModelsRecached

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 49 · function

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::OnChannelModelsRecached()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1095327"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::IsValidToolRange

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 51 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::IsValidToolRange(const TRange<FFrameNumber> & InRange)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095313)

<a id="sym-1095328"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::HasValidToolRange

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 52 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::HasValidToolRange() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095314)

<a id="sym-1095329"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::OnDragStart

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 55 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::OnDragStart(const FMouseInputData & InMouseInput)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095330"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::OnDrag

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 56 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::OnDrag(const FMouseInputData & InMouseInput)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095331"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::OnDragEnd

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 57 · prototype

```
void UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::OnDragEnd(const bool bInCommit=true)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1095332"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::GetTimelineKeySelection

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 59 · prototype

```
FToolableTimelineKeySelection & UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::GetTimelineKeySelection() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095309)

<a id="sym-1095333"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::HitTestLabelArea

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineBaseTool.h, строка 61 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineBaseTool::HitTestLabelArea(const FMouseInputData & InMouseInput) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095310)

<a id="sym-1095334"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::FToolableTimelineKeyRenderer

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineKeyRenderer.cpp, строка 15 · function

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::FToolableTimelineKeyRenderer(const FToolableTimelineKeySelection & InKeySelection)
```

AST · строки 15–21

```
18 Записывает в SelectedKeys значение InKeySelection.GetSelectedKeys()
19 Записывает в HoveredKeys значение InKeySelection.GetHoveredKeys()
20 Записывает в SelectionPreview значение InKeySelection.GetSelectionPreview()
```

<a id="sym-1095335"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::HasAnySelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineKeyRenderer.cpp, строка 23 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::HasAnySelectedKeys() const
```

AST · строки 23–26

```
25 Возвращает SelectedKeys.Num() != 0
```

<a id="sym-1095336"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::HasAnyPreviewSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineKeyRenderer.cpp, строка 28 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::HasAnyPreviewSelectedKeys() const
```

AST · строки 28–31

```
30 Возвращает !SelectionPreview.IsEmpty()
```

<a id="sym-1095337"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::HasAnyHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineKeyRenderer.cpp, строка 33 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::HasAnyHoveredKeys() const
```

AST · строки 33–36

```
35 Возвращает HoveredKeys.Num() != 0
```

<a id="sym-1095338"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::IsKeySelected

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineKeyRenderer.cpp, строка 38 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::IsKeySelected(const TViewModelPtr<IKeyExtension> & InOwner,const FKeyHandle InKey) const
```

AST · строки 38–54

```
40 Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = InOwner.ImplicitCast();
41 Если (!ChannelModel.IsValid())
43   Возвращает false
46 Объявляет — UMovieSceneSection* const Section = ChannelModel->GetSection();
47 Если (!Section)
49   Возвращает false
52 Объявляет — const FSequencerSelectedKey SelectedKey(*Section, ChannelModel, InKey);
53 Возвращает SelectedKeys.Contains(SelectedKey)
```

<a id="sym-1095339"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::IsKeyHovered

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineKeyRenderer.cpp, строка 56 · function

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::IsKeyHovered(const TViewModelPtr<IKeyExtension> & InOwner,const FKeyHandle InKey) const
```

AST · строки 56–72

```
58 Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = InOwner.ImplicitCast();
59 Если (!ChannelModel.IsValid())
61   Возвращает false
64 Объявляет — UMovieSceneSection* const Section = ChannelModel->GetSection();
65 Если (!Section)
67   Возвращает false
70 Объявляет — const FSequencerSelectedKey SelectedKey(*Section, ChannelModel, InKey);
71 Возвращает HoveredKeys.Contains(SelectedKey)
```

<a id="sym-1095340"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::GetPreviewSelectionState

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineKeyRenderer.cpp, строка 74 · function

```
EKeySelectionPreviewState UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::GetPreviewSelectionState(const TViewModelPtr<IKeyExtension> & InOwner,const FKeyHandle InKey) const
```

AST · строки 74–104

```
76 Если (SelectionPreview.IsEmpty())
78   Возвращает EKeySelectionPreviewState::Undefined
81 Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = InOwner.ImplicitCast();
82 Если (!ChannelModel.IsValid())
84   Возвращает EKeySelectionPreviewState::Undefined
87 Объявляет — UMovieSceneSection* const Section = ChannelModel->GetSection();
88 Если (!Section)
90   Возвращает EKeySelectionPreviewState::Undefined
93 Если (const ESelectionPreviewState* State = SelectionPreview.Find(FSequencerSelectedKey(*Section, ChannelModel, InKey)))
95   Выбор ветви — switch(*State)
97     Ветка ESelectionPreviewState::Undefined
97       Возвращает EKeySelectionPreviewState::Undefined
98     Ветка ESelectionPreviewState::Selected
98       Возвращает EKeySelectionPreviewState::Selected
99     Ветка ESelectionPreviewState::NotSelected
99       Возвращает EKeySelectionPreviewState::NotSelected
103 Возвращает EKeySelectionPreviewState::Undefined
```

<a id="sym-1095341"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::FToolableTimelineKeyRenderer

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineKeyRenderer.h, строка 18 · prototype

```
UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::FToolableTimelineKeyRenderer(const FToolableTimelineKeySelection & InKeySelection)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095334)

<a id="sym-1095342"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::HasAnySelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineKeyRenderer.h, строка 22 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::HasAnySelectedKeys() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095335)

<a id="sym-1095343"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::HasAnyPreviewSelectedKeys

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineKeyRenderer.h, строка 23 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::HasAnyPreviewSelectedKeys() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095336)

<a id="sym-1095344"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::HasAnyHoveredKeys

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineKeyRenderer.h, строка 24 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::HasAnyHoveredKeys() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095337)

<a id="sym-1095345"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::IsKeySelected

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineKeyRenderer.h, строка 26 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::IsKeySelected(const TViewModelPtr<IKeyExtension> & InOwner,const FKeyHandle InKey) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095338)

<a id="sym-1095346"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::IsKeyHovered

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineKeyRenderer.h, строка 27 · prototype

```
bool UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::IsKeyHovered(const TViewModelPtr<IKeyExtension> & InOwner,const FKeyHandle InKey) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095339)

<a id="sym-1095347"></a>

## UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::GetPreviewSelectionState

Source/Editor/Sequencer/Private/ToolableTimeline/Tools/ToolableTimelineKeyRenderer.h, строка 29 · prototype

```
EKeySelectionPreviewState UE::Sequencer::ToolableTimeline::FToolableTimelineKeyRenderer::GetPreviewSelectionState(const TViewModelPtr<IKeyExtension> & InOwner,const FKeyHandle InKey) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095340)

<a id="sym-1095348"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::Construct

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.cpp, строка 22 · function

```
void UE::Sequencer::ToolableTimeline::SToolableTimeline::Construct(const FArguments & InArgs,const TSharedRef<FToolableTimeline> & InTimeline)
```

AST · строки 22–57

```
24 Записывает в Timeline значение InTimeline
26 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = Timeline->GetTimeSliderController();
28 Вызывает InputStack.AddHandler(&TimeSliderController.Get())
30 Записывает в TimeToPixel значение MakeShared<FTimeToPixelSpace>(100.f, TimeSliderController->GetViewRange(), TimeSliderController->GetTickResolution())
32 Объявляет — ISequencerWidgetsModule& SequencerWidgets = FModuleManager::Get().LoadModuleChecked<ISequencerWidgetsModule>(TEXT("SequencerWidgets"));
33 Объявляет — const bool bMirrorLabels = Timeline->GetTimelineSettings().Settings.LabelVerticalAlignment == VAlign_Top;
34 Записывает в TimeSliderWidget значение SequencerWidgets.CreateTimeSlider(TimeSliderController, bMirrorLabels)
36 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .ZOrder(0) [ TimeSliderWidget.ToSharedRef() ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .ZOrder(1) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("PlainBorder"))) .BorderBackgroundColor(FStyleColors::Error.GetSpecifiedColor().CopyWithNewOpacity(.5f)) .Visibility(this, &SToolableTimeline::GetLockedAnimationBorderVisibility) ] ]
```

<a id="sym-1095349"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::RequestRecacheChannels

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.cpp, строка 59 · function

```
void UE::Sequencer::ToolableTimeline::SToolableTimeline::RequestRecacheChannels()
```

Выполняет присваивание bRequestRecacheChannels из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в bRequestRecacheChannels значение true
```

<a id="sym-1095350"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::ComputeDesiredSize

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.cpp, строка 64 · function

```
FVector2D UE::Sequencer::ToolableTimeline::SToolableTimeline::ComputeDesiredSize(float) const
```

AST · строки 64–78

```
66 Если (!Timeline.IsValid())
68   Возвращает FVector2D::ZeroVector
71 Объявляет — const TSharedPtr<SWidget> ParentWidget = GetParentWidget();
72 Если (!ParentWidget.IsValid())
74   Возвращает FVector2D::ZeroVector
77 Возвращает FVector2D(ParentWidget->GetDesiredSize().X, Timeline->GetTimeSliderController()->ComputeHeight())
```

<a id="sym-1095351"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::OnKeyDown

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.cpp, строка 80 · function

```
FReply UE::Sequencer::ToolableTimeline::SToolableTimeline::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 80–132

```
82 Если (TextInputWidget.IsValid() && InKeyEvent.GetKey() == EKeys::Escape)
84   Вызывает CloseInput()
86   Возвращает FReply::Handled()
89 Если (InKeyEvent.GetKey() == EKeys::Escape)
94 Если (Timeline->GetCommandList()->ProcessCommandBindings(InKeyEvent))
96   Возвращает FReply::Handled()
101 Если (InKeyEvent.GetKey() == EKeys::Delete)
103   Возвращает FReply::Handled()
106 Если (const TSharedPtr<ISequencer> Sequencer = Timeline->GetSequencer())
108   Если (const TSharedPtr<FUICommandList> CommandBindings = Sequencer->GetCommandBindings())
110     Если (CommandBindings->ProcessCommandBindings(InKeyEvent))
112       Возвращает FReply::Handled()
116   Если (FCurveEditorExtension* const CurveEditorExtension = Sequencer->GetViewModel()->CastDynamic<FCurveEditorExtension>())
118     Если (const TSharedPtr<FCurveEditor> CurveEditor = CurveEditorExtension->GetCurveEditor())
120       Если (const TSharedPtr<FUICommandList> CurveEditorCommands = CurveEditor->GetCommands())
122         Если (CurveEditorCommands->ProcessCommandBindings(InKeyEvent))
124           Возвращает FReply::Handled()
131 Возвращает SCompoundWidget::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-1095352"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::Tick

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.cpp, строка 134 · function

```
void UE::Sequencer::ToolableTimeline::SToolableTimeline::Tick(const FGeometry & InGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 134–157

```
136 Вызывает SCompoundWidget::Tick(InGeometry, InCurrentTime, InDeltaTime)
138 Если (bRequestRecacheChannels)
140   Вызывает Timeline->RecacheChannelModels()
141   Записывает в bRequestRecacheChannels значение false
145 Объявляет — const FVector2D LocalSize = InGeometry.GetLocalSize();
146 Если (SizeLastFrame.IsSet() && LocalSize.X != SizeLastFrame->X)
148   Вызывает OnResized(SizeLastFrame.GetValue(), LocalSize)
150 Записывает в SizeLastFrame значение LocalSize
153 Если (TextInputWidget.IsValid() && !TextInputWidget->HasKeyboardFocus())
155   Вызывает CloseInput()
```

<a id="sym-1095353"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::OnPaint

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.cpp, строка 159 · function

```
int32 UE::Sequencer::ToolableTimeline::SToolableTimeline::OnPaint(const FPaintArgs & InArgs,const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,const bool bInParentEnabled) const
```

AST · строки 159–179

```
167 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = Timeline->GetTimeSliderController();
170 Записывает в *TimeToPixel значение FTimeToPixelSpace(InGeometry, TimeSliderController->GetViewRange(), TimeSliderController->GetTickResolution())
172 Возвращает SCompoundWidget::OnPaint(InArgs , InGeometry , InCullingRect , OutDrawElements , InLayerId , InWidgetStyle , bInParentEnabled)
```

<a id="sym-1095354"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::OnResized

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.cpp, строка 181 · function

```
void UE::Sequencer::ToolableTimeline::SToolableTimeline::OnResized(const FVector2D & InOldSize,const FVector2D & InNewSize)
```

AST · строки 181–208

```
183 Если (!Timeline.IsValid())
185   Завершает вызов без значения
188 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = Timeline->GetTimeSliderController();
191 Объявляет — const float Difference = InNewSize.X - InOldSize.X;
192 Объявляет — const TRange<double> OldRange = TimeSliderController->GetViewRange().GetAnimationTarget();
194 Объявляет — const double NewRangeMin = OldRange.GetLowerBoundValue();
195 Объявляет — const double NewRangeMax = OldRange.GetUpperBoundValue() + (Difference * OldRange.Size<double>() / SizeLastFrame->X);
197 Объявляет — const TRange<double> ClampRange = TimeSliderController->GetClampRange();
199 Если (NewRangeMin < ClampRange.GetLowerBoundValue() || NewRangeMax > ClampRange.GetUpperBoundValue())
201   Объявляет — double NewClampRangeMin = NewRangeMin < ClampRange.GetLowerBoundValue() ? NewRangeMin : ClampRange.GetLowerBoundValue();
202   Объявляет — double NewClampRangeMax = NewRangeMax > ClampRange.GetUpperBoundValue() ? NewRangeMax : ClampRange.GetUpperBoundValue();
204   Вызывает TimeSliderController->SetClampRange(NewClampRangeMin, NewClampRangeMax)
207 Вызывает TimeSliderController->SetViewRange(NewRangeMin, NewRangeMax, EViewRangeInterpolation::Immediate)
```

<a id="sym-1095355"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::GetScrubToFrameValue

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.cpp, строка 210 · function

```
double UE::Sequencer::ToolableTimeline::SToolableTimeline::GetScrubToFrameValue() const
```

AST · строки 210–214

```
212 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = Timeline->GetTimeSliderController();
213 Возвращает TimeSliderController->GetScrubPosition().GetFrame().Value
```

<a id="sym-1095356"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::HandleScrubToFrameCommitted

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.cpp, строка 216 · function

```
void UE::Sequencer::ToolableTimeline::SToolableTimeline::HandleScrubToFrameCommitted(const double InNewValue,const ETextCommit::Type InTextCommit)
```

AST · строки 216–224

```
218 Если (InTextCommit == ETextCommit::OnEnter)
220   Вызывает Timeline->CenterFrameOnScreen(InNewValue, true)
223 Вызывает CloseInput()
```

<a id="sym-1095357"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::GetScrubToFrameDelta

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.cpp, строка 226 · function

```
double UE::Sequencer::ToolableTimeline::SToolableTimeline::GetScrubToFrameDelta() const
```

AST · строки 226–231

```
228 Объявляет — const TSharedRef<FToolableTimeSliderController> TimeSliderController = Timeline->GetTimeSliderController();
229 Возвращает TimeSliderController->GetTickResolution().AsDecimal() * TimeSliderController->GetDisplayRate().AsInterval()
```

<a id="sym-1095358"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::CreateInputPopup

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.cpp, строка 233 · function

```
void UE::Sequencer::ToolableTimeline::SToolableTimeline::CreateInputPopup(const TSharedRef<SWidget> & InWidget,const FText & InLabel)
```

AST · строки 233–282

```
235 Записывает в TextInputWidget значение InWidget
237 Объявляет — TSharedRef<SWidget> OutContent = InWidget;
239 Если (!InLabel.IsEmptyOrWhitespace())
241   Записывает в OutContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::Foreground) .Text(InLabel) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6.f, 0.f, 0.f, 0.f) [ InWidget ]
260 Объявляет — const TSharedRef<SWidget> PopupWindowContent = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Menu.Background"))) .Padding(10.f, 6.f) .VAlign(VAlign_Center) [ OutContent ];
268 Объявляет — const FVector2D LocalSize = GetCachedGeometry().GetLocalSize();
269 Объявляет — const FVector2D LocalCenter = LocalSize * .5f;
270 Объявляет — const FVector2D ScreenCenter = GetCachedGeometry().LocalToAbsolute(LocalCenter);
272 Записывает в ActiveInputMenu значение FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), PopupWindowContent, ScreenCenter, FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup), /*bFocusImmediately=*/false )
281 Вызывает FSlateApplication::Get().SetKeyboardFocus(InWidget, EFocusCause::SetDirectly)
```

<a id="sym-1095359"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::GetLockedAnimationBorderVisibility

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.cpp, строка 284 · function

```
EVisibility UE::Sequencer::ToolableTimeline::SToolableTimeline::GetLockedAnimationBorderVisibility() const
```

AST · строки 284–288

```
286 Объявляет — const TSharedPtr<FSequencer> Sequencer = Timeline->GetSequencer();
287 Возвращает Sequencer.IsValid() && Sequencer->IsReadOnly() ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1095360"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::CloseInput

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.cpp, строка 290 · function

```
void UE::Sequencer::ToolableTimeline::SToolableTimeline::CloseInput()
```

AST · строки 290–299

```
292 Если (ActiveInputMenu.IsValid())
294   Вызывает ActiveInputMenu->Dismiss()
295   Вызывает ActiveInputMenu.Reset()
298 Вызывает TextInputWidget.Reset()
```

<a id="sym-1095361"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::DoScrubToFrameInput

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.cpp, строка 301 · function

```
void UE::Sequencer::ToolableTimeline::SToolableTimeline::DoScrubToFrameInput()
```

AST · строки 301–320

```
303 Объявляет — const TSharedPtr<ISequencer> Sequencer = Timeline->GetSequencer();
305 Объявляет — const FText Label = LOCTEXT("ScrubToFrameLabel", "Scrub To Frame");
307 Объявляет — const TSharedRef<SSpinBox<double>> ScrubToFrameSpinBox = SNew(SSpinBox<double>) .ToolTipText(Label) .TypeInterface(Sequencer->GetNumericTypeInterface()) .MinDesiredWidth(40.f) .LinearDeltaSensitivity(25) .ClearKeyboardFocusOnCommit(true) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .Value(this, &SToolableTimeline::GetScrubToFrameValue) .OnValueCommitted(this, &SToolableTimeline::HandleScrubToFrameCommitted) .Delta(this, &SToolableTimeline::GetScrubToFrameDelta);
319 Вызывает CreateInputPopup(ScrubToFrameSpinBox, Label)
```

<a id="sym-1095362"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 21 · function

```
UE::Sequencer::ToolableTimeline::SToolableTimeline::SLATE_BEGIN_ARGS(SToolableTimeline)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-1095363"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::SLATE_END_ARGS

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 23 · prototype

```
UE::Sequencer::ToolableTimeline::SToolableTimeline::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1095364"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::ComputeDesiredSize

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 28 · prototype

```
FVector2D UE::Sequencer::ToolableTimeline::SToolableTimeline::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095350)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1095365"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::Tick

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 29 · prototype

```
void UE::Sequencer::ToolableTimeline::SToolableTimeline::Tick(const FGeometry & InGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095352)

<a id="sym-1095366"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::OnKeyDown

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 30 · prototype

```
FReply UE::Sequencer::ToolableTimeline::SToolableTimeline::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095351)

<a id="sym-1095367"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::OnPaint

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 31 · prototype

```
int32 UE::Sequencer::ToolableTimeline::SToolableTimeline::OnPaint(const FPaintArgs & InArgs,const FGeometry & InGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,const bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095353)

<a id="sym-1095368"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::RequestRecacheChannels

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 40 · prototype

```
void UE::Sequencer::ToolableTimeline::SToolableTimeline::RequestRecacheChannels()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095349)

<a id="sym-1095369"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::OnResized

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 42 · prototype

```
void UE::Sequencer::ToolableTimeline::SToolableTimeline::OnResized(const FVector2D & InOldSize,const FVector2D & InNewSize)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095354)

<a id="sym-1095370"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::GetTimeToPixel

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 44 · function

```
TSharedPtr<FTimeToPixelSpace> UE::Sequencer::ToolableTimeline::SToolableTimeline::GetTimeToPixel() const
```

AST · строки 44–44

```
44 Возвращает TimeToPixel
```

<a id="sym-1095371"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::CloseInput

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 47 · prototype

```
void UE::Sequencer::ToolableTimeline::SToolableTimeline::CloseInput()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095360)

Комментарий исходника

```
Closes and resets any active text input popup menu.
```

<a id="sym-1095372"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::DoScrubToFrameInput

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 50 · prototype

```
void UE::Sequencer::ToolableTimeline::SToolableTimeline::DoScrubToFrameInput()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095361)

Комментарий исходника

```
Displays an input popup allowing the user to scrub to a specific frame in the timeline.
```

<a id="sym-1095373"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::GetTimeSliderWidget

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 52 · function

```
TSharedPtr<ITimeSlider> UE::Sequencer::ToolableTimeline::SToolableTimeline::GetTimeSliderWidget() const
```

AST · строки 52–52

```
52 Возвращает TimeSliderWidget
```

<a id="sym-1095374"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::CreateInputPopup

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 56 · prototype

```
void UE::Sequencer::ToolableTimeline::SToolableTimeline::CreateInputPopup(const TSharedRef<SWidget> & InWidget,const FText & InLabel=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-1096.md#sym-1095358)

<a id="sym-1095375"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::GetLockedAnimationBorderVisibility

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 58 · prototype

```
EVisibility UE::Sequencer::ToolableTimeline::SToolableTimeline::GetLockedAnimationBorderVisibility() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095359)

<a id="sym-1095376"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::GetScrubToFrameValue

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 60 · prototype

```
double UE::Sequencer::ToolableTimeline::SToolableTimeline::GetScrubToFrameValue() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095355)

<a id="sym-1095377"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::HandleScrubToFrameCommitted

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 61 · prototype

```
void UE::Sequencer::ToolableTimeline::SToolableTimeline::HandleScrubToFrameCommitted(const double InNewValue,const ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095356)

<a id="sym-1095378"></a>

## UE::Sequencer::ToolableTimeline::SToolableTimeline::GetScrubToFrameDelta

Source/Editor/Sequencer/Private/ToolableTimeline/Widgets/SToolableTimeline.h, строка 62 · prototype

```
double UE::Sequencer::ToolableTimeline::SToolableTimeline::GetScrubToFrameDelta() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095357)

<a id="sym-1095379"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::FEditToolDragOperation_Stretch

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.cpp, строка 21 · function

```
UE::Sequencer::FEditToolDragOperation_Stretch::FEditToolDragOperation_Stretch(ISequencer * InSequencer,EStretchConstraint InStretchConstraint,FFrameNumber InDragStartPosition)
```

AST · строки 21–27

```
22 Инициализирует — : Sequencer(InSequencer) , DragStartPosition(InDragStartPosition) , StretchConstraint(InStretchConstraint)
26 Записывает в GlobalParameters.Anchor значение GlobalParameters.Handle = InDragStartPosition.Value
```

<a id="sym-1095380"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::InitiateStretch

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.cpp, строка 29 · function

```
bool UE::Sequencer::FEditToolDragOperation_Stretch::InitiateStretch(TSharedPtr<FViewModel> Controller,TSharedPtr<IStretchableExtension> Target,int32 Priority,const FStretchParameters & InParams)
```

AST · строки 29–51

```
31 Если (!ensure(InParams.IsValid()))
33   Возвращает false
36 Если (FStretchTarget* ExistingTarget = StretchTargets.Find(Target))
38   Если (ExistingTarget->Priority < Priority)
40     Записывает в ExistingTarget->Params значение InParams
41     Возвращает true
44 Иначе
46   Вызывает StretchTargets.Add(Target, FStretchTarget{ InParams, Priority })
47   Возвращает true
50 Возвращает false
```

<a id="sym-1095381"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::DoNotSnapTo

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.cpp, строка 53 · function

```
void UE::Sequencer::FEditToolDragOperation_Stretch::DoNotSnapTo(TSharedPtr<FViewModel> Model)
```

AST · строки 53–59

```
55 Если (FSectionModel* SectionModel = Model->CastThis<FSectionModel>())
57   Вызывает SnapExclusion.Add(SectionModel->GetSection())
```

<a id="sym-1095382"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::OnBeginDrag

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.cpp, строка 61 · function

```
void UE::Sequencer::FEditToolDragOperation_Stretch::OnBeginDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 61–108

```
63 Объявляет — TArray<IStretchableExtension*> AllStretchables;
65 Перебор — for (FViewModelPtr SelectedModel : Sequencer->GetViewModel()->GetSelection()->TrackArea)
67   Если (TViewModelPtr<IStretchableExtension> Stretchable = SelectedModel.ImplicitCast())
69     Вызывает Stretchable->OnInitiateStretch(*this, StretchConstraint, &GlobalParameters)
73 Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("StretchTransaction", "Stretch"))
75 Объявляет — FStretchScreenParameters ScreenParameters;
76 Записывает в ScreenParameters.DragStartPosition значение DragStartPosition
77 Записывает в ScreenParameters.CurrentDragPosition значение DragStartPosition
78 Записывает в ScreenParameters.LocalMousePos значение LocalMousePos
79 Записывает в ScreenParameters.MouseEvent значение &MouseEvent
80 Записывает в ScreenParameters.VirtualTrackArea значение &VirtualTrackArea
82 Объявляет — FStretchParameters TempParams;
83 Объявляет — const bool bUseGlobalParams = MouseEvent.IsAltDown() == false;
85 Цикл — for (auto TargetIt = StretchTargets.CreateIterator(); TargetIt; ++TargetIt)
87   Объявляет — FStretchParameters* Params = &TargetIt.Value().Params;
88   Если (bUseGlobalParams)
91     Записывает в TempParams значение GlobalParameters
92     Записывает в Params значение &TempParams
95   Объявляет — EStretchResult Result = TargetIt.Key()->OnBeginStretch(*this, ScreenParameters, Params);
98   Если (Result == EStretchResult::Failure)
100     Вызывает TargetIt.RemoveCurrent()
104 Записывает в SnapField значение MakeUnique<FSequencerSnapField>()
105 Вызывает SnapField->Initialize(*static_cast<FSequencer*>(Sequencer), *this)
106 Вызывает SnapField->AddExplicitSnap(FSnapPoint{FSnapPoint::CustomSection, DragStartPosition })
107 Вызывает SnapField->Finalize()
```

<a id="sym-1095383"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::OnDrag

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.cpp, строка 110 · function

```
void UE::Sequencer::FEditToolDragOperation_Stretch::OnDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 110–156

```
112 Объявляет — UE::MovieScene::FScopedSignedObjectModifyDefer DeferMarkAsChanged(true);
114 Объявляет — FFrameTime CurrentTime = VirtualTrackArea.PixelToFrame(LocalMousePos.X);
116 Если (Sequencer->GetSequencerSettings()->GetIsSnapEnabled())
118   Объявляет — const float PixelSnapWidth = 10.f;
120   Объявляет — const float SnapThresholdPx = VirtualTrackArea.PixelToSeconds(PixelSnapWidth) - VirtualTrackArea.PixelToSeconds(0.f);
121   Объявляет — const int32 SnapThreshold = (SnapThresholdPx * Sequencer->GetFocusedTickResolution()).FloorToFrame().Value;
123   Объявляет — TOptional<FSequencerSnapField::FSnapResult> SnappedResult = SnapField->Snap(CurrentTime.RoundToFrame(), SnapThreshold);
124   Если (SnappedResult.IsSet())
126     Записывает в CurrentTime значение SnappedResult->SnappedTime
130 Если (Sequencer->GetSequencerSettings()->GetForceWholeFrames())
132   Записывает в CurrentTime значение FFrameRate::Snap(CurrentTime, Sequencer->GetFocusedTickResolution(), Sequencer->GetFocusedDisplayRate())
135 Объявляет — FStretchScreenParameters ScreenParameters;
136 Записывает в ScreenParameters.DragStartPosition значение DragStartPosition
137 Записывает в ScreenParameters.CurrentDragPosition значение CurrentTime
138 Записывает в ScreenParameters.LocalMousePos значение LocalMousePos
139 Записывает в ScreenParameters.MouseEvent значение &MouseEvent
140 Записывает в ScreenParameters.VirtualTrackArea значение &VirtualTrackArea
142 Объявляет — FStretchParameters TempParams;
143 Объявляет — const bool bUseGlobalParams = MouseEvent.IsAltDown() == false;
145 Перебор — for (TPair<TSharedPtr<IStretchableExtension>, FStretchTarget> Pair : StretchTargets)
147   Объявляет — FStretchParameters* Params = &Pair.Value.Params;
148   Если (bUseGlobalParams)
151     Записывает в TempParams значение GlobalParameters
152     Записывает в Params значение &TempParams
154   Вызывает Pair.Key->OnStretch(*this, ScreenParameters, Params)
```

<a id="sym-1095384"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::OnEndDrag

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.cpp, строка 158 · function

```
void UE::Sequencer::FEditToolDragOperation_Stretch::OnEndDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 158–205

```
160 Объявляет — FFrameTime CurrentTime = VirtualTrackArea.PixelToFrame(LocalMousePos.X);
162 Если (Sequencer->GetSequencerSettings()->GetIsSnapEnabled())
164   Объявляет — const float PixelSnapWidth = 10.f;
166   Объявляет — const float SnapThresholdPx = VirtualTrackArea.PixelToSeconds(PixelSnapWidth) - VirtualTrackArea.PixelToSeconds(0.f);
167   Объявляет — const int32 SnapThreshold = (SnapThresholdPx * Sequencer->GetFocusedTickResolution()).FloorToFrame().Value;
169   Объявляет — TOptional<FSequencerSnapField::FSnapResult> SnappedResult = SnapField->Snap(CurrentTime.RoundToFrame(), SnapThreshold);
170   Если (SnappedResult.IsSet())
172     Записывает в CurrentTime значение SnappedResult->SnappedTime
176 Если (Sequencer->GetSequencerSettings()->GetForceWholeFrames())
178   Записывает в CurrentTime значение FFrameRate::Snap(CurrentTime, Sequencer->GetFocusedTickResolution(), Sequencer->GetFocusedDisplayRate())
181 Объявляет — FStretchScreenParameters ScreenParameters;
182 Записывает в ScreenParameters.DragStartPosition значение DragStartPosition
183 Записывает в ScreenParameters.CurrentDragPosition значение VirtualTrackArea.PixelToFrame(LocalMousePos.X)
184 Записывает в ScreenParameters.LocalMousePos значение LocalMousePos
185 Записывает в ScreenParameters.MouseEvent значение &MouseEvent
186 Записывает в ScreenParameters.VirtualTrackArea значение &VirtualTrackArea
188 Объявляет — FStretchParameters TempParams;
189 Объявляет — const bool bUseGlobalParams = MouseEvent.IsAltDown() == false;
191 Перебор — for (TPair<TSharedPtr<IStretchableExtension>, FStretchTarget> Pair : StretchTargets)
193   Объявляет — FStretchParameters* Params = &Pair.Value.Params;
194   Если (bUseGlobalParams)
197     Записывает в TempParams значение GlobalParameters
198     Записывает в Params значение &TempParams
201   Вызывает Pair.Key->OnEndStretch(*this, ScreenParameters, Params)
204 Вызывает Transaction.Reset()
```

<a id="sym-1095385"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::IsKeyApplicable

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.cpp, строка 207 · function

```
bool UE::Sequencer::FEditToolDragOperation_Stretch::IsKeyApplicable(FKeyHandle KeyHandle,const FViewModelPtr & Owner) const
```

AST · строки 207–211

```
209 Объявляет — TSharedPtr<FChannelModel> Channel = Owner.ImplicitCast();
210 Возвращает !Channel || !SnapExclusion.Contains(Channel->GetSection())
```

<a id="sym-1095386"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::AreSectionBoundsApplicable

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.cpp, строка 213 · function

```
bool UE::Sequencer::FEditToolDragOperation_Stretch::AreSectionBoundsApplicable(UMovieSceneSection * Section) const
```

AST · строки 213–216

```
215 Возвращает !SnapExclusion.Contains(Section)
```

<a id="sym-1095387"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::AreSectionCustomSnapsApplicable

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.cpp, строка 218 · function

```
bool UE::Sequencer::FEditToolDragOperation_Stretch::AreSectionCustomSnapsApplicable(UMovieSceneSection * Section) const
```

AST · строки 218–221

```
220 Возвращает !SnapExclusion.Contains(Section)
```

<a id="sym-1095388"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::GetCursor

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.cpp, строка 223 · function

```
FCursorReply UE::Sequencer::FEditToolDragOperation_Stretch::GetCursor() const
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::ResizeLeftRight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
```

<a id="sym-1095389"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::OnPaint

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.cpp, строка 228 · function

```
int32 UE::Sequencer::FEditToolDragOperation_Stretch::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 228–231

```
230 Возвращает LayerId
```

<a id="sym-1095390"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::FEditToolDragOperation_Stretch

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.h, строка 25 · prototype

```
UE::Sequencer::FEditToolDragOperation_Stretch::FEditToolDragOperation_Stretch(ISequencer * InSequencer,EStretchConstraint InStretchConstraint,FFrameNumber InDragStartPosition)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095379)

<a id="sym-1095391"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::DoNotSnapTo

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.h, строка 27 · prototype

```
void UE::Sequencer::FEditToolDragOperation_Stretch::DoNotSnapTo(TSharedPtr<FViewModel> Model)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095381)

<a id="sym-1095392"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::InitiateStretch

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.h, строка 28 · prototype

```
bool UE::Sequencer::FEditToolDragOperation_Stretch::InitiateStretch(TSharedPtr<FViewModel> Controller,TSharedPtr<IStretchableExtension> Target,int32 Priority,const FStretchParameters & InParams)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095380)

<a id="sym-1095393"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::OnBeginDrag

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.h, строка 30 · prototype

```
void UE::Sequencer::FEditToolDragOperation_Stretch::OnBeginDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const FVirtualTrackArea & VirtualTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095382)

<a id="sym-1095394"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::OnDrag

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.h, строка 31 · prototype

```
void UE::Sequencer::FEditToolDragOperation_Stretch::OnDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const FVirtualTrackArea & VirtualTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095383)

<a id="sym-1095395"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::OnEndDrag

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.h, строка 32 · prototype

```
void UE::Sequencer::FEditToolDragOperation_Stretch::OnEndDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const FVirtualTrackArea & VirtualTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095384)

<a id="sym-1095396"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::GetCursor

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.h, строка 33 · prototype

```
FCursorReply UE::Sequencer::FEditToolDragOperation_Stretch::GetCursor() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095388)

<a id="sym-1095397"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::OnPaint

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.h, строка 34 · prototype

```
int32 UE::Sequencer::FEditToolDragOperation_Stretch::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095389)

<a id="sym-1095398"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::IsKeyApplicable

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.h, строка 36 · prototype

```
bool UE::Sequencer::FEditToolDragOperation_Stretch::IsKeyApplicable(FKeyHandle KeyHandle,const FViewModelPtr & Owner) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095385)

<a id="sym-1095399"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::AreSectionBoundsApplicable

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.h, строка 37 · prototype

```
bool UE::Sequencer::FEditToolDragOperation_Stretch::AreSectionBoundsApplicable(UMovieSceneSection * Section) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095386)

<a id="sym-1095400"></a>

## UE::Sequencer::FEditToolDragOperation_Stretch::AreSectionCustomSnapsApplicable

Source/Editor/Sequencer/Private/Tools/DragOperation_Stretch.h, строка 38 · prototype

```
bool UE::Sequencer::FEditToolDragOperation_Stretch::AreSectionCustomSnapsApplicable(UMovieSceneSection * Section) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095387)

<a id="sym-1095401"></a>

## FInvalidKeyAndSectionSnappingCandidates::FInvalidKeyAndSectionSnappingCandidates

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 35 · function

```
FInvalidKeyAndSectionSnappingCandidates::FInvalidKeyAndSectionSnappingCandidates(const TSet<FSequencerSelectedKey> & InKeysToIgnore,const TSet<UMovieSceneSection * > & InSectionsToIgnore)
```

AST · строки 35–39

```
37 Записывает в KeysToExclude значение InKeysToIgnore
38 Записывает в SectionsToExclude значение InSectionsToIgnore
```

<a id="sym-1095402"></a>

## FInvalidKeyAndSectionSnappingCandidates::IsKeyApplicable

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 41 · function

```
bool FInvalidKeyAndSectionSnappingCandidates::IsKeyApplicable(FKeyHandle KeyHandle,const UE::Sequencer::FViewModelPtr & Owner) const
```

AST · строки 41–47

```
43 Объявляет — using namespace UE::Sequencer;
45 Объявляет — TSharedPtr<FChannelModel> Channel = Owner.ImplicitCast();
46 Возвращает !Channel || (!KeysToExclude.Contains(FSequencerSelectedKey(*Channel->GetSection(), Channel, KeyHandle)) && !SectionsToExclude.Contains(Channel->GetSection()))
```

<a id="sym-1095403"></a>

## FInvalidKeyAndSectionSnappingCandidates::AreSectionBoundsApplicable

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 49 · function

```
bool FInvalidKeyAndSectionSnappingCandidates::AreSectionBoundsApplicable(UMovieSceneSection * Section) const
```

AST · строки 49–52

```
51 Возвращает !SectionsToExclude.Contains(Section)
```

<a id="sym-1095404"></a>

## FEditToolDragOperation::FEditToolDragOperation

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 65 · function

```
FEditToolDragOperation::FEditToolDragOperation(FSequencer & InSequencer)
```

AST · строки 65–69

```
66 Инициализирует — : Sequencer(InSequencer)
68 Записывает в Settings значение Sequencer.GetSequencerSettings()
```

<a id="sym-1095405"></a>

## FEditToolDragOperation::GetCursor

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 71 · function

```
FCursorReply FEditToolDragOperation::GetCursor() const
```

Возвращает результат FCursorReply::Cursor с аргументами  EMouseCursor::Default . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FCursorReply::Cursor( EMouseCursor::Default )
```

<a id="sym-1095406"></a>

## FEditToolDragOperation::OnPaint

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 76 · function

```
int32 FEditToolDragOperation::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 76–79

```
78 Возвращает LayerId
```

<a id="sym-1095407"></a>

## FEditToolDragOperation::BeginTransaction

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 81 · function

```
void FEditToolDragOperation::BeginTransaction(TSet<UMovieSceneSection * > & Sections,const FText & TransactionDesc)
```

AST · строки 81–97

```
84 Вызывает Transaction.Reset( new FScopedTransaction(TransactionDesc) )
86 Цикл — for (auto It = Sections.CreateIterator(); It; ++It)
88   Объявляет — UMovieSceneSection* SectionObj = *It;
90   Вызывает SectionObj->SetFlags( RF_Transactional )
92   Если (!SectionObj->TryModify())
94     Вызывает It.RemoveCurrent()
```

<a id="sym-1095408"></a>

## FEditToolDragOperation::EndTransaction

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 99 · function

```
void FEditToolDragOperation::EndTransaction()
```

AST · строки 99–103

```
101 Вызывает Transaction.Reset()
102 Вызывает Sequencer.NotifyMovieSceneDataChanged( EMovieSceneDataChangeType::TrackValueChanged )
```

<a id="sym-1095409"></a>

## FEditToolDragOperation::GetSectionBoundaries

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 105 · function

```
TRange<FFrameNumber> FEditToolDragOperation::GetSectionBoundaries(const UMovieSceneSection * Section)
```

AST · строки 105–140

```
107 Объявляет — using namespace UE::Sequencer;
110 Объявляет — FFrameNumber LowerBound = TNumericLimits<int32>::Lowest(), UpperBound = TNumericLimits<int32>::Max();
113 Объявляет — TSharedPtr<FSectionModel> SectionHandle = Sequencer.GetNodeTree()->GetSectionModel(Section);
114 Если (SectionHandle)
117   Объявляет — TViewModelPtr<ITrackAreaExtension> TrackModel = SectionHandle->FindAncestorOfType<ITrackAreaExtension>();
118   Перебор — for (const TViewModelPtr<FSectionModel>& SectionModel : TrackModel->GetTrackAreaModelListAs<FSectionModel>())
120     Объявляет — const UMovieSceneSection* TestSection = SectionModel->GetSection();
121     Объявляет — TArray<UMovieSceneSection*> Sections;
122     Вызывает GetSections(Sections)
123     Если (!TestSection || Sections.Contains(TestSection))
125       Переходит к следующей итерации — continue;
128     Если (TestSection->HasEndFrame() && Section->HasStartFrame() && TestSection->GetExclusiveEndFrame() <= Section->GetInclusiveStartFrame() && TestSection->GetExclusiveEndFrame() > LowerBound)
130       Записывает в LowerBound значение TestSection->GetExclusiveEndFrame()
132     Если (TestSection->HasStartFrame() && Section->HasEndFrame() && TestSection->GetInclusiveStartFrame() >= Section->GetExclusiveEndFrame() && TestSection->GetInclusiveStartFrame() < UpperBound)
134       Записывает в UpperBound значение TestSection->GetInclusiveStartFrame()
139 Возвращает TRange<FFrameNumber>(LowerBound, UpperBound)
```

<a id="sym-1095410"></a>

## FResizeSection::FResizeSection

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 142 · function

```
FResizeSection::FResizeSection(FSequencer & InSequencer,bool bInDraggingByEnd,bool bInIsSlipping)
```

AST · строки 142–166

```
143 Инициализирует — : FEditToolDragOperation( InSequencer ) , bDraggingByEnd(bInDraggingByEnd) , bIsSlipping(bInIsSlipping) , MouseDownTime(0)
148 Объявляет — TSet<UMovieSceneSection*> SelectedSections = Sequencer.GetViewModel()->GetSelection()->GetSelectedSections();
149 Вызывает Sections.Reserve(SelectedSections.Num())
151 Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakSection : SelectedSections)
153   Объявляет — UMovieSceneSection* Section = WeakSection.Get();
154   Если (Section)
156     Если (bDraggingByEnd && Section->HasEndFrame())
158       Вызывает Sections.Add(Section)
160     Иначе
160       Если (!bDraggingByEnd && Section->HasStartFrame())
162         Вызывает Sections.Add(Section)
```

<a id="sym-1095411"></a>

## FResizeSection::OnBeginDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 168 · function

```
void FResizeSection::OnBeginDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 168–235

```
170 Объявляет — using namespace UE::Sequencer;
172 Объявляет — UE::MovieScene::FScopedSignedObjectModifyDefer DeferMarkAsChanged;
174 Вызывает BeginTransaction( Sections, NSLOCTEXT("Sequencer", "DragSectionEdgeTransaction", "Resize section") )
176 Записывает в MouseDownTime значение VirtualTrackArea.PixelToFrame(LocalMousePos.X)
179 Объявляет — TSet<FSequencerSelectedKey> EmptyKeySet;
180 Объявляет — FInvalidKeyAndSectionSnappingCandidates SnapCandidates(EmptyKeySet, Sections);
181 Записывает в SnapField значение FSequencerSnapField(Sequencer, SnapCandidates, ESequencerEntity::Section | ESequencerEntity::Key)
183 Вызывает SectionInitTimes.Empty()
185 Объявляет — bool bIsDilating = MouseEvent.IsControlDown();
186 Вызывает PreDragSectionData.Empty()
188 Перебор — for (UMovieSceneSection* Section : Sections)
190   Если (bIsDilating)
193     Объявляет — FPreDragSectionData ResizeData;
194     Записывает в ResizeData.MovieSection значение Section
195     Записывает в ResizeData.InitialRange значение Section->GetRange()
197     Объявляет — TSharedPtr<FSectionModel> SectionHandle = Sequencer.GetNodeTree()->GetSectionModel(Section);
198     Если (SectionHandle)
201       Вызывает SectionHandle->GetSectionInterface()->BeginDilateSection()
202       Записывает в ResizeData.SequencerSection значение SectionHandle->GetSectionInterface().Get()
206     Объявляет — FMovieSceneChannelProxy& Proxy = Section->GetChannelProxy();
207     Перебор — for (const FMovieSceneChannelEntry& Entry : Proxy.GetAllEntries())
209       Объявляет — TArrayView<FMovieSceneChannel* const> ChannelPtrs = Entry.GetChannels();
210       Цикл — for (int32 Index = 0; Index < ChannelPtrs.Num(); ++Index)
213         Объявляет — FPreDragChannelData& ChannelData = ResizeData.Channels[ResizeData.Channels.Emplace()];
214         Записывает в ChannelData.Channel значение Proxy.MakeHandle(Entry.GetChannelTypeName(), Index)
216         Вызывает ChannelPtrs[Index]->GetKeys(TRange<FFrameNumber>::All(), &ChannelData.FrameNumbers, &ChannelData.Handles)
219     Вызывает PreDragSectionData.Emplace(ResizeData)
221   Иначе
221     Если (TSharedPtr<FSectionModel> SectionHandle = Sequencer.GetNodeTree()->GetSectionModel(Section))
223       Если (bIsSlipping)
225         Вызывает SectionHandle->GetSectionInterface()->BeginSlipSection()
227       Иначе
229         Вызывает SectionHandle->GetSectionInterface()->BeginResizeSection()
233   Вызывает SectionInitTimes.Add(Section, bDraggingByEnd ? Section->GetExclusiveEndFrame() : Section->GetInclusiveStartFrame())
```

<a id="sym-1095412"></a>

## FResizeSection::OnEndDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 237 · function

```
void FResizeSection::OnEndDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 237–274

```
239 Объявляет — bool bIsDilating = MouseEvent.IsControlDown();
241 Объявляет — TOptional<EMovieSceneDataChangeType> ChangeNotification;
243 Если (!bIsDilating)
245   Объявляет — TSet<UMovieSceneTrack*> Tracks;
246   Объявляет — FMovieSceneSectionMovedParams SectionMovedParams(EPropertyChangeType::ValueSet);
247   Объявляет — EMovieSceneSectionMovedResult SectionMovedResult(EMovieSceneSectionMovedResult::None);
248   Перебор — for (UMovieSceneSection* Section : Sections)
250     Если (UMovieSceneTrack* OuterTrack = Section->GetTypedOuter<UMovieSceneTrack>())
252       Вызывает OuterTrack->Modify()
253       Обновляет SectionMovedResult операцией |= с OuterTrack->OnSectionMoved(*Section, SectionMovedParams)
255       Вызывает Tracks.Add(OuterTrack)
258   Перебор — for (UMovieSceneTrack* Track : Tracks)
260     Вызывает Track->UpdateEasing()
262   Если (SectionMovedResult != EMovieSceneSectionMovedResult::None)
264     Записывает в ChangeNotification значение EMovieSceneDataChangeType::MovieSceneStructureItemsChanged
268 Вызывает EndTransaction()
270 Если (ChangeNotification.IsSet())
272   Вызывает Sequencer.NotifyMovieSceneDataChanged(ChangeNotification.GetValue())
```

<a id="sym-1095413"></a>

## FResizeSection::OnDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 276 · function

```
void FResizeSection::OnDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 276–530

```
278 Объявляет — using namespace UE::Sequencer;
280 Объявляет — UE::MovieScene::FScopedSignedObjectModifyDefer DeferMarkAsChanged(true);
282 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
284 Объявляет — bool bIsDilating = MouseEvent.IsControlDown();
286 Объявляет — ESequencerScrubberStyle ScrubStyle = Sequencer.GetScrubStyle();
288 Объявляет — FFrameRate TickResolution = Sequencer.GetFocusedTickResolution();
289 Объявляет — FFrameRate DisplayRate = Sequencer.GetFocusedDisplayRate();
292 Объявляет — FFrameNumber DeltaTime = (VirtualTrackArea.PixelToFrame(LocalMousePos.X) - MouseDownTime).RoundToFrame();
295 Объявляет — const bool bSnapEnabled = (Settings->GetIsSnapEnabled() || MouseEvent.IsShiftDown());
296 Объявляет — const bool bSnapToInterval = Settings->GetForceWholeFrames();
297 Объявляет — const bool bSnapToLikeTypes = bSnapEnabled && Settings->GetSnapSectionTimesToElements();
299 Вызывает SnapField.GetValue().SetSnapToInterval(bSnapToInterval)
300 Вызывает SnapField.GetValue().SetSnapToLikeTypes(bSnapToLikeTypes)
302 Если (bSnapEnabled || bSnapToInterval)
304   Объявляет — TArray<FFrameTime> SectionTimes;
305   Перебор — for (UMovieSceneSection* Section : Sections)
307     Вызывает SectionTimes.Add(SectionInitTimes[Section] + DeltaTime)
310   Объявляет — float SnapThresholdPx = VirtualTrackArea.PixelToSeconds(PixelSnapWidth) - VirtualTrackArea.PixelToSeconds(0.f);
311   Объявляет — int32 SnapThreshold = ( SnapThresholdPx * TickResolution ).FloorToFrame().Value;
313   Объявляет — TOptional<FSequencerSnapField::FSnapResult> SnappedTime = SnapField->Snap(SectionTimes, SnapThreshold);
315   Если (SnappedTime.IsSet())
318     Обновляет DeltaTime операцией += с (SnappedTime->SnappedTime - SnappedTime->OriginalTime).RoundToFrame()
322 Объявляет — auto GetMovementMaximums = [this](const FPointerEvent& MouseEvent, const UMovieSceneSection* Section, TOptional<FFrameNumber>& LeftMovementMaximum, TOptional<FFrameNumber>& RightMovementMaximum) { // We'll calculate this section's borders and clamp the possible delta time to be less than that if (!Section->GetBlendType().IsValid()) { TRange<FFrameNumber> SectionBoundaries = GetSectionBoundaries(Section); LeftMovementMaximum = UE::MovieScene::DiscreteInclusiveLower(SectionBoundaries); RightMovementMaximum = UE::MovieScene::DiscreteExclusiveUpper(SectionBoundaries); } };
335 Объявляет — EMovieSceneSectionMovedResult SectionMovedResult(EMovieSceneSectionMovedResult::None);
336 Если (bIsDilating)
338   Перебор — for(FPreDragSectionData Data: PreDragSectionData)
341     Вызывает check(bDraggingByEnd ? Data.InitialRange.GetUpperBound().IsClosed() : Data.InitialRange.GetLowerBound().IsClosed())
343     Объявляет — TOptional<FFrameNumber> LeftMovementMaximum;
344     Объявляет — TOptional<FFrameNumber> RightMovementMaximum;
345     Вызывает GetMovementMaximums(MouseEvent, Data.MovieSection, LeftMovementMaximum, RightMovementMaximum)
347     Объявляет — FFrameNumber StartPosition = bDraggingByEnd ? UE::MovieScene::DiscreteExclusiveUpper(Data.InitialRange) : UE::MovieScene::DiscreteInclusiveLower(Data.InitialRange);
349     Объявляет — FFrameNumber DilationOrigin;
350     Если (bDraggingByEnd)
352       Если (Data.InitialRange.GetLowerBound().IsClosed())
354         Записывает в DilationOrigin значение UE::MovieScene::DiscreteInclusiveLower(Data.InitialRange)
356       Иначе
361         Записывает в DilationOrigin значение Data.MovieSection->ComputeEffectiveRange().GetLowerBoundValue()
364     Иначе
366       Если (Data.InitialRange.GetUpperBound().IsClosed())
368         Записывает в DilationOrigin значение UE::MovieScene::DiscreteExclusiveUpper(Data.InitialRange)
370       Иначе
373         Записывает в DilationOrigin значение Data.MovieSection->ComputeEffectiveRange().GetUpperBoundValue()
379     Объявляет — TRange<FFrameNumber> DataRange;
380     Вызывает DataRange.SetLowerBound(TRangeBound<FFrameNumber>(DilationOrigin < StartPosition ? DilationOrigin : StartPosition))
381     Вызывает DataRange.SetUpperBound(TRangeBound<FFrameNumber>(DilationOrigin > StartPosition ? DilationOrigin : StartPosition))
383     Объявляет — FFrameNumber NewPosition = bDraggingByEnd ? FMath::Clamp(StartPosition + DeltaTime, DilationOrigin, RightMovementMaximum.Get(TNumericLimits<int32>::Max())) : FMath::Clamp(StartPosition + DeltaTime, LeftMovementMaximum.Get(TNumericLimits<int32>::Lowest()), DilationOrigin);
386     Объявляет — float DilationFactor = FMath::Abs(NewPosition.Value - DilationOrigin.Value) / static_cast<float>(DataRange.Size<FFrameNumber>().Value);
388     Если (bDraggingByEnd)
390       Если (Data.SequencerSection)
392         Вызывает Data.SequencerSection->DilateSection(TRange<FFrameNumber>(Data.MovieSection->GetRange().GetLowerBound(), TRangeBound<FFrameNumber>::Exclusive(NewPosition)), DilationFactor)
394       Иначе
396         Вызывает Data.MovieSection->SetRange(TRange<FFrameNumber>(Data.MovieSection->GetRange().GetLowerBound(), TRangeBound<FFrameNumber>::Exclusive(NewPosition)))
399     Иначе
401       Если (Data.SequencerSection)
403         Вызывает Data.SequencerSection->DilateSection(TRange<FFrameNumber>(TRangeBound<FFrameNumber>::Inclusive(NewPosition), Data.MovieSection->GetRange().GetUpperBound()), DilationFactor)
405       Иначе
407         Вызывает Data.MovieSection->SetRange(TRange<FFrameNumber>(TRangeBound<FFrameNumber>::Inclusive(NewPosition), Data.MovieSection->GetRange().GetUpperBound()))
412     Объявляет — TArray<FFrameNumber> NewFrameNumbers;
413     Перебор — for (const FPreDragChannelData& ChannelData : Data.Channels)
416       Вызывает NewFrameNumbers.Reset(ChannelData.FrameNumbers.Num())
417       Перебор — for (FFrameNumber StartFrame : ChannelData.FrameNumbers)
419         Объявляет — FFrameNumber NewTime = DilationOrigin + FFrameNumber(FMath::FloorToInt((StartFrame - DilationOrigin).Value * DilationFactor));
420         Вызывает NewFrameNumbers.Add(NewTime)
424       Объявляет — FMovieSceneChannel* Channel = ChannelData.Channel.Get();
425       Если (Channel)
427         Вызывает Channel->SetKeyTimes(ChannelData.Handles, NewFrameNumbers)
433 Иначе
433   Перебор — for (UMovieSceneSection* Section : Sections)
435     Объявляет — TSharedPtr<FSectionModel> SectionHandle = Sequencer.GetNodeTree()->GetSectionModel(Section);
436     Если (!SectionHandle)
438       Переходит к следующей итерации — continue;
441     Объявляет — TOptional<FFrameNumber> LeftMovementMaximum;
442     Объявляет — TOptional<FFrameNumber> RightMovementMaximum;
443     Вызывает GetMovementMaximums(MouseEvent, Section, LeftMovementMaximum, RightMovementMaximum)
445     Объявляет — TSharedPtr<ISequencerSection> SectionInterface = SectionHandle->GetSectionInterface();
447     Объявляет — FFrameNumber NewTime = SectionInitTimes[Section] + DeltaTime;
449     Если ( bDraggingByEnd )
451       Объявляет — FFrameNumber MinFrame = Section->HasStartFrame() ? Section->GetInclusiveStartFrame() : TNumericLimits<int32>::Lowest();
453       Если (Settings->GetForceWholeFrames())
455         Объявляет — int32 IntervalSnapThreshold = FMath::RoundToInt( ( TickResolution / DisplayRate ).AsDecimal() );
456         Записывает в MinFrame значение MinFrame + IntervalSnapThreshold
459       Объявляет — FFrameNumber MaxFrame = RightMovementMaximum.Get(TNumericLimits<int32>::Max());
463       Записывает в NewTime значение FMath::Clamp( NewTime, MinFrame, MaxFrame )
464       Если (bIsSlipping)
466         Вызывает SectionInterface->SlipSection( NewTime )
468       Иначе
470         Вызывает SectionInterface->ResizeSection( SSRM_TrailingEdge, NewTime )
473     Иначе
475       Объявляет — FFrameNumber MaxFrame = Section->HasEndFrame() ? Section->GetExclusiveEndFrame()-1 : TNumericLimits<int32>::Max();
477       Если (Settings->GetForceWholeFrames())
479         Объявляет — int32 IntervalSnapThreshold = FMath::RoundToInt( ( TickResolution / DisplayRate ).AsDecimal() );
480         Записывает в MaxFrame значение MaxFrame - IntervalSnapThreshold
483       Объявляет — FFrameNumber MinFrame = LeftMovementMaximum.Get(TNumericLimits<int32>::Lowest());
487       Записывает в NewTime значение FMath::Clamp( NewTime, MinFrame, MaxFrame )
489       Если (bIsSlipping)
491         Вызывает SectionInterface->SlipSection( NewTime )
493       Иначе
495         Вызывает SectionInterface->ResizeSection( SSRM_LeadingEdge, NewTime )
499     Объявляет — UMovieSceneTrack* OuterTrack = Section->GetTypedOuter<UMovieSceneTrack>();
500     Если (OuterTrack)
502       Вызывает OuterTrack->Modify()
503       Обновляет SectionMovedResult операцией |= с OuterTrack->OnSectionMoved(*Section, EPropertyChangeType::Interactive)
508 Объявляет — TSet<UMovieSceneTrack*> Tracks;
509 Перебор — for (UMovieSceneSection* Section : Sections)
511   Если (UMovieSceneTrack* Track = Section->GetTypedOuter<UMovieSceneTrack>())
513     Вызывает Tracks.Add(Track)
516 Перебор — for (UMovieSceneTrack* Track : Tracks)
518   Вызывает Track->UpdateEasing()
522 Если (SectionMovedResult != EMovieSceneSectionMovedResult::None)
524   Вызывает Sequencer.NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
526 Иначе
528   Вызывает Sequencer.NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1095414"></a>

## FResizeSection::OnDrag::__anon127378760102

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 323 · function

```
FResizeSection::OnDrag::__anon127378760102(const FPointerEvent& MouseEvent, const UMovieSceneSection* Section, TOptional<FFrameNumber>& LeftMovementMaximum, TOptional<FFrameNumber>& RightMovementMaximum)
```

Лямбда AST · строки 323–332

```
322 Захват лямбды — [this]
326 Если (!Section->GetBlendType().IsValid())
328   Объявляет — TRange<FFrameNumber> SectionBoundaries = GetSectionBoundaries(Section);
329   Записывает в LeftMovementMaximum значение UE::MovieScene::DiscreteInclusiveLower(SectionBoundaries)
330   Записывает в RightMovementMaximum значение UE::MovieScene::DiscreteExclusiveUpper(SectionBoundaries)
```

<a id="sym-1095415"></a>

## FDuplicateKeysAndSections::OnBeginDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 532 · function

```
void FDuplicateKeysAndSections::OnBeginDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 532–566

```
535 Вызывает BeginTransaction( Sections, NSLOCTEXT("Sequencer", "DuplicateKeysTransaction", "Duplicate Keys or Sections") )
538 Вызывает ModifyNonSelectedSections()
544 Объявляет — TArray<FKeyHandle> NewKeyHandles;
545 Вызывает NewKeyHandles.SetNumZeroed(KeysAsArray.Num())
549 Вызывает DuplicateKeys(KeysAsArray, NewKeyHandles)
551 Перебор — for (UMovieSceneSection* SectionToDuplicate : Sections)
553   Если (!SectionToDuplicate)
555     Переходит к следующей итерации — continue;
558   Объявляет — UMovieSceneSection* DuplicatedSection = DuplicateObject<UMovieSceneSection>(SectionToDuplicate, SectionToDuplicate->GetOuter());
559   Объявляет — UMovieSceneTrack* OwningTrack = SectionToDuplicate->GetTypedOuter<UMovieSceneTrack>();
560   Вызывает OwningTrack->Modify()
561   Вызывает OwningTrack->AddSection(*DuplicatedSection)
565 Вызывает FMoveKeysAndSections::OnBeginDrag(MouseEvent, LocalMousePos, VirtualTrackArea)
```

<a id="sym-1095416"></a>

## FDuplicateKeysAndSections::OnEndDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 568 · function

```
void FDuplicateKeysAndSections::OnEndDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 568–573

```
570 Вызывает FMoveKeysAndSections::OnEndDrag(MouseEvent, LocalMousePos, VirtualTrackArea)
572 Вызывает EndTransaction()
```

<a id="sym-1095417"></a>

## FManipulateSectionEasing::FManipulateSectionEasing

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 575 · function

```
FManipulateSectionEasing::FManipulateSectionEasing(FSequencer & InSequencer,TWeakObjectPtr<UMovieSceneSection> InSection,bool _bEaseIn)
```

AST · строки 575–581

```
576 Инициализирует — : FEditToolDragOperation(InSequencer) , WeakSection(InSection) , bEaseIn(_bEaseIn) , MouseDownTime(0)
580 Пустое тело функции.
```

<a id="sym-1095418"></a>

## FManipulateSectionEasing::OnBeginDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 583 · function

```
void FManipulateSectionEasing::OnBeginDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 583–605

```
585 Объявляет — using namespace UE::Sequencer;
587 Вызывает Transaction.Reset( new FScopedTransaction(NSLOCTEXT("Sequencer", "DragSectionEasing", "Change Section Easing")) )
589 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
590 Если (Section == nullptr)
592   Завершает вызов без значения
595 Вызывает Section->SetFlags( RF_Transactional )
596 Вызывает Section->Modify()
598 Записывает в MouseDownTime значение VirtualTrackArea.PixelToFrame(LocalMousePos.X)
601 Объявляет — ISnapCandidate SnapCandidates;
602 Записывает в SnapField значение FSequencerSnapField(Sequencer, SnapCandidates, ESequencerEntity::Section)
604 Записывает в InitValue значение bEaseIn ? Section->Easing.GetEaseInDuration() : Section->Easing.GetEaseOutDuration()
```

<a id="sym-1095419"></a>

## FManipulateSectionEasing::OnDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 607 · function

```
void FManipulateSectionEasing::OnDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 607–673

```
609 Объявляет — UE::MovieScene::FScopedSignedObjectModifyDefer DeferMarkAsChanged(true);
611 Объявляет — ESequencerScrubberStyle ScrubStyle = Sequencer.GetScrubStyle();
613 Объявляет — FFrameRate TickResolution = Sequencer.GetFocusedTickResolution();
614 Объявляет — FFrameRate DisplayRate = Sequencer.GetFocusedDisplayRate();
617 Объявляет — FFrameTime DeltaTime = VirtualTrackArea.PixelToFrame(LocalMousePos.X) - MouseDownTime;
619 Объявляет — UMovieSceneSection* Section = WeakSection.Get();
620 Если (Section == nullptr)
622   Завершает вызов без значения
626 Объявляет — const bool bSnapEnabled = Settings->GetIsSnapEnabled() || MouseEvent.IsShiftDown();
627 Объявляет — const bool bSnapToInterval = Settings->GetForceWholeFrames();
628 Объявляет — const bool bSnapToLikeTypes = bSnapEnabled && Settings->GetSnapSectionTimesToElements();
630 Вызывает SnapField.GetValue().SetSnapToInterval(bSnapToInterval)
631 Вызывает SnapField.GetValue().SetSnapToLikeTypes(bSnapToLikeTypes)
633 Если (bSnapEnabled || bSnapToInterval)
635   Объявляет — TArray<FFrameTime> SnapTimes;
636   Если (bEaseIn)
638     Объявляет — FFrameNumber DesiredTime = (DeltaTime + Section->GetInclusiveStartFrame() + InitValue.Get(0)).RoundToFrame();
639     Вызывает SnapTimes.Add(DesiredTime)
641   Иначе
643     Объявляет — FFrameNumber DesiredTime = (Section->GetExclusiveEndFrame() - InitValue.Get(0) + DeltaTime).RoundToFrame();
644     Вызывает SnapTimes.Add(DesiredTime)
647   Объявляет — float SnapThresholdPx = VirtualTrackArea.PixelToSeconds(PixelSnapWidth) - VirtualTrackArea.PixelToSeconds(0.f);
648   Объявляет — int32 SnapThreshold = ( SnapThresholdPx * TickResolution ).FloorToFrame().Value;
650   Объявляет — TOptional<FSequencerSnapField::FSnapResult> SnappedTime = SnapField->Snap(SnapTimes, SnapThreshold);
652   Если (SnappedTime.IsSet())
655     Обновляет DeltaTime операцией += с SnappedTime->SnappedTime - SnappedTime->OriginalTime
659 Объявляет — const int32 MaxEasingDuration = Section->HasStartFrame() && Section->HasEndFrame() ? UE::MovieScene::DiscreteSize(Section->GetRange()) : TNumericLimits<int32>::Max() / 2;
661 Вызывает Section->Modify()
663 Если (bEaseIn)
665   Записывает в Section->Easing.bManualEaseIn значение true
666   Записывает в Section->Easing.ManualEaseInDuration значение FMath::Clamp(InitValue.Get(0) + DeltaTime.RoundToFrame().Value, 0, MaxEasingDuration)
668 Иначе
670   Записывает в Section->Easing.bManualEaseOut значение true
671   Записывает в Section->Easing.ManualEaseOutDuration значение FMath::Clamp(InitValue.Get(0) - DeltaTime.RoundToFrame().Value, 0, MaxEasingDuration)
```

<a id="sym-1095420"></a>

## FManipulateSectionEasing::OnEndDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 675 · function

```
void FManipulateSectionEasing::OnEndDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

Передаёт управление EndTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 675–678

```
677 Вызывает EndTransaction()
```

<a id="sym-1095421"></a>

## FMoveKeysAndSections::FMoveKeysAndSections

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 681 · function

```
FMoveKeysAndSections::FMoveKeysAndSections(FSequencer & InSequencer,ESequencerMoveOperationType MoveType)
```

AST · строки 681–719

```
682 Инициализирует — : FEditToolDragOperation(InSequencer)
684 Объявляет — using namespace UE::Sequencer;
686 Объявляет — TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = InSequencer.GetViewModel()->CastThisShared<FSequencerEditorViewModel>();
687 Записывает в bAllowVerticalMovement значение HotspotCast<FSectionHotspotBase>(SequencerViewModel->GetHotspot()) != nullptr
689 Если (EnumHasAnyFlags(MoveType, ESequencerMoveOperationType::MoveKeys))
692   Объявляет — const FKeySelection& KeySelection = Sequencer.GetViewModel()->GetSelection()->KeySelection;
694   Вызывает Keys.Reserve(KeySelection.Num())
696   Перебор — for (FKeyHandle Key : KeySelection)
698     Объявляет — TSharedPtr<FChannelModel> Channel = KeySelection.GetModelForKey(Key);
699     Объявляет — UMovieSceneSection* Section = Channel ? Channel->GetSection() : nullptr;
700     Если (Section && !Section->IsReadOnly())
702       Вызывает Keys.Emplace(FSequencerSelectedKey(*Section, Channel, Key))
706   Записывает в KeysAsArray значение Keys.Array()
709 Если (EnumHasAnyFlags(MoveType, ESequencerMoveOperationType::MoveSections))
711   Перебор — for (TViewModelPtr<IDraggableTrackAreaExtension> DraggableItem : Sequencer.GetViewModel()->GetSelection()->TrackArea.Filter<IDraggableTrackAreaExtension>())
713     Вызывает DraggableItem->OnBeginDrag(*this)
718 Записывает в MarkedFrames значение Sequencer.GetViewModel()->GetSelection()->MarkedFrames.GetSelected()
```

<a id="sym-1095422"></a>

## FMoveKeysAndSections::AddSnapTime

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 721 · function

```
void FMoveKeysAndSections::AddSnapTime(FFrameNumber SnapTime)
```

Передаёт управление RelativeSnapOffsets.Add с аргументами SnapTime. Сам вызов записан как отдельная инструкция.

AST · строки 721–724

```
723 Вызывает RelativeSnapOffsets.Add(SnapTime)
```

<a id="sym-1095423"></a>

## FMoveKeysAndSections::AddModel

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 726 · function

```
void FMoveKeysAndSections::AddModel(TSharedPtr<UE::Sequencer::FViewModel> Model)
```

AST · строки 726–766

```
728 Объявляет — using namespace UE::Sequencer;
730 Если (FSectionModel* SectionModel = Model->CastThis<FSectionModel>())
732   Если (UMovieSceneSection* Section = SectionModel->GetSection())
734     Вызывает Sections.Add(Section)
736     Если (UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>())
739       Если (const FMovieSceneSectionGroup* SectionGroup = MovieScene->GetSectionGroup(*Section))
741         Перебор — for (TWeakObjectPtr<UMovieSceneSection> WeakGroupedSection : *SectionGroup)
744           Если (WeakGroupedSection.IsValid())
746             Вызывает Sections.Add(WeakGroupedSection.Get())
753 Если (TSharedPtr<IDraggableTrackAreaExtension> DraggableItem = Model->CastThisShared<IDraggableTrackAreaExtension>())
755   Вызывает DraggedItems.Add(DraggableItem)
758   Если (!CachedDragOwnerTrackModel.IsValid())
760     Если (TViewModelPtr<ISectionDragOwnerExtension> TrackExt = Model->FindAncestorOfType<ISectionDragOwnerExtension>(true))
762       Записывает в CachedDragOwnerTrackModel значение TrackExt.AsModel()
```

<a id="sym-1095424"></a>

## FMoveKeysAndSections::GetDragOwnerTrackModel

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 768 · function

```
TSharedPtr<UE::Sequencer::FViewModel> FMoveKeysAndSections::GetDragOwnerTrackModel() const
```

Возвращает результат CachedDragOwnerTrackModel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–771

```
770 Возвращает CachedDragOwnerTrackModel.Pin()
```

<a id="sym-1095425"></a>

## FMoveKeysAndSections::OnBeginDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 773 · function

```
void FMoveKeysAndSections::OnBeginDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 773–861

```
775 Объявляет — using namespace UE::Sequencer;
778 Если (!Sections.Num() && !Keys.Num())
780   Завершает вызов без значения
784 Вызывает DragVirtualTrackArea.Emplace(VirtualTrackArea)
786 Вызывает BeginTransaction(Sections, NSLOCTEXT("Sequencer", "MoveKeyAndSectionTransaction", "Move Keys or Sections"))
790 Объявляет — FInvalidKeyAndSectionSnappingCandidates AvoidSnapCanidates(Keys, Sections);
791 Записывает в SnapField значение FSequencerSnapField(Sequencer, AvoidSnapCanidates )
794 Записывает в MouseTimePrev значение VirtualTrackArea.PixelToFrame(LocalMousePos.X).RoundToFrame()
797 Перебор — for (FFrameNumber& RelativeTime : RelativeSnapOffsets)
799   Записывает в RelativeTime значение (RelativeTime - MouseTimePrev).FloorToFrame()
805 Объявляет — TSet<UMovieSceneTrack*> Tracks;
806 Перебор — for (UMovieSceneSection* Section : Sections)
808   Вызывает Tracks.Add(Section->GetTypedOuter<UMovieSceneTrack>())
810 Перебор — for (UMovieSceneTrack* Track : Tracks)
812   Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
814     Вызывает InitialSectionRowIndicies.Add(FInitialRowIndex{ Section, Section->GetRowIndex() })
819 Объявляет — FSectionModelStorageExtension* SectionStorage = Sequencer.GetViewModel()->GetRootModel()->CastDynamic<FSectionModelStorageExtension>();
820 Если (SectionStorage)
822   Объявляет — TSet<TSharedPtr<FViewModel>> ProcessedDragOwners;
823   Перебор — for (UMovieSceneSection* Section : Sections)
825     Объявляет — TSharedPtr<FSectionModel> SectionModel = SectionStorage->FindModelForSection(Section);
826     Объявляет — TViewModelPtr<ISectionOwnerExtension> SectionOwner = SectionModel ? SectionModel->GetParentSectionOwnerModel() : nullptr;
827     Если (!SectionOwner)
829       Переходит к следующей итерации — continue;
832     Объявляет — TViewModelPtr<ISectionDragOwnerExtension> DragOwner = SectionOwner.ImplicitCast();
833     Если (!DragOwner)
835       Записывает в DragOwner значение SectionOwner.AsModel()->FindAncestorOfType<ISectionDragOwnerExtension>()
838     Если (DragOwner && !ProcessedDragOwners.Contains(DragOwner.AsModel()))
840       Вызывает DragOwner->OnBeginSectionVerticalDrag()
841       Вызывает ProcessedDragOwners.Add(DragOwner.AsModel())
848 Объявляет — TArray<FFrameNumber> KeyTimes;
849 Вызывает KeyTimes.SetNum(Keys.Num())
850 Вызывает GetKeyTimes(KeysAsArray, KeyTimes)
852 Объявляет — const int32 StartNum = RelativeSnapOffsets.Num();
853 Вызывает RelativeSnapOffsets.SetNumUninitialized(StartNum + KeyTimes.Num())
854 Цикл — for (int32 Index = 0; Index < KeyTimes.Num(); ++Index)
856   Записывает в RelativeSnapOffsets[StartNum + Index] значение (KeyTimes[Index] - MouseTimePrev).RoundToFrame()
860 Вызывает ModifyNonSelectedSections()
```

<a id="sym-1095426"></a>

## FMoveKeysAndSections::OnDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 863 · function

```
void FMoveKeysAndSections::OnDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 863–967

```
865 Объявляет — UE::MovieScene::FScopedSignedObjectModifyDefer DeferMarkAsChanged(true);
867 Если (!Sections.Num() && !Keys.Num())
869   Завершает вызов без значения
873 Вызывает DragVirtualTrackArea.Emplace(VirtualTrackArea)
876 Объявляет — FVector2D VirtualMousePos = VirtualTrackArea.PhysicalToVirtual(LocalMousePos);
877 Объявляет — FFrameTime MouseTime = VirtualTrackArea.PixelToFrame(LocalMousePos.X);
880 Объявляет — FFrameTime SnapThreshold = VirtualTrackArea.PixelDeltaToFrame(PixelSnapWidth);
884 Объявляет — TArray<FFrameTime> ValidSnapMarkers;
887 Объявляет — const bool bSnapEnabled = (Settings->GetIsSnapEnabled() || MouseEvent.IsShiftDown());
888 Объявляет — const bool bSnapToInterval = (Settings->GetForceWholeFrames() && (KeysAsArray.Num() > 0 || Sections.Num()));
889 Объявляет — const bool bSnapToLikeTypes = bSnapEnabled && ((KeysAsArray.Num() > 0 && Settings->GetSnapKeyTimesToElements()) || (Sections.Num() > 0 && Settings->GetSnapSectionTimesToElements()));
891 Вызывает SnapField.GetValue().SetSnapToInterval(bSnapToInterval)
892 Вызывает SnapField.GetValue().SetSnapToLikeTypes(bSnapToLikeTypes)
895 Если (bSnapEnabled || bSnapToInterval)
897   Вызывает ValidSnapMarkers.SetNumUninitialized(RelativeSnapOffsets.Num())
898   Цикл — for (int32 Index = 0; Index < RelativeSnapOffsets.Num(); ++Index)
900     Записывает в ValidSnapMarkers[Index] значение (RelativeSnapOffsets[Index] + MouseTime)
905 Объявляет — TOptional<FSequencerSnapField::FSnapResult> SnappedTime;
907 Если (bSnapEnabled || bSnapToInterval)
910   Записывает в SnappedTime значение SnapField->Snap(ValidSnapMarkers, SnapThreshold)
915 Если (SnappedTime.IsSet())
918   Обновляет MouseTime операцией += с (SnappedTime->SnappedTime - SnappedTime->OriginalTime)
922 Объявляет — TOptional<FFrameNumber> MaxDeltaX = GetMovementDeltaX(MouseEvent, MouseTime);
924 Объявляет — FFrameNumber MouseDeltaTime = (MouseTime - MouseTimePrev).FloorToFrame();
925 Записывает в MouseTimePrev значение MouseTimePrev + MaxDeltaX.Get(MouseDeltaTime)
928 Объявляет — bool bSectionMovementModifiedStructure = HandleSectionMovement(MouseTime, VirtualMousePos, LocalMousePos, MaxDeltaX, MouseDeltaTime);
931 Вызывает HandleKeyMovement(MouseEvent, MaxDeltaX, MouseDeltaTime)
934 Вызывает HandleMarkedFrameMovement(MaxDeltaX, MouseDeltaTime)
937 Объявляет — TSet<UMovieSceneTrack*> Tracks;
938 Объявляет — FMovieSceneSectionMovedParams SectionMovedParams(EPropertyChangeType::Interactive);
939 Объявляет — EMovieSceneSectionMovedResult SectionMovedResult = EMovieSceneSectionMovedResult::None;
940 Перебор — for (UMovieSceneSection* Section : Sections)
942   Если (UMovieSceneTrack* Track = Section->GetTypedOuter<UMovieSceneTrack>())
944     Обновляет SectionMovedResult операцией |= с Track->OnSectionMoved(*Section, SectionMovedParams)
945     Вызывает Tracks.Add(Track)
949 Перебор — for (UMovieSceneTrack* Track : Tracks)
951   Вызывает Track->UpdateEasing()
955 Если (EnumHasAnyFlags(SectionMovedResult, EMovieSceneSectionMovedResult::SectionsChanged))
957   Записывает в bSectionMovementModifiedStructure значение true
959 Если (bSectionMovementModifiedStructure)
961   Вызывает Sequencer.NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
963 Иначе
965   Вызывает Sequencer.NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1095427"></a>

## FMoveKeysAndSections::OnEndDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 969 · function

```
void FMoveKeysAndSections::OnEndDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 969–1072

```
971 Объявляет — using namespace UE::Sequencer;
973 Объявляет — UE::MovieScene::FScopedSignedObjectModifyDefer DeferMarkAsChanged;
975 Если (!Sections.Num() && !Keys.Num())
977   Завершает вызов без значения
980 Объявляет — TArray<FKeyHandle> KeyHandles;
981 Перебор — for (const FSequencerSelectedKey& Key : KeysAsArray)
983   Вызывает KeyHandles.Add(Key.KeyHandle)
985 Объявляет — const FKeySelection& KeySelection = Sequencer.GetViewModel()->GetSelection()->KeySelection;
986 Вызывает SequencerHelpers::RemoveDuplicateKeys(KeySelection, MakeArrayView(KeyHandles))
988 Вызывает InitialSectionRowIndicies.Empty()
989 Вызывает ModifiedNonSelectedObjects.Empty()
992 Объявляет — TSet<UMovieSceneTrack*> Tracks;
994 Перебор — for (UMovieSceneSection* Section : Sections)
997   Вызывает Tracks.Add(Section->GetTypedOuter<UMovieSceneTrack>())
1000 Перебор — for (UMovieSceneTrack* Track : Tracks)
1003   Вызывает Track->FixRowIndices()
1006 Объявляет — FMovieSceneSectionMovedParams SectionMovedParams(EPropertyChangeType::ValueSet);
1007 Перебор — for (UMovieSceneSection* Section : Sections)
1009   Объявляет — UMovieSceneTrack* OuterTrack = Section->GetTypedOuter<UMovieSceneTrack>();
1010   Если (OuterTrack)
1012     Вызывает OuterTrack->Modify()
1013     Вызывает OuterTrack->OnSectionMoved(*Section, SectionMovedParams)
1017 Перебор — for (UMovieSceneTrack* Track : Tracks)
1019   Вызывает Track->UpdateEasing()
1022 Перебор — for (TWeakPtr<IDraggableTrackAreaExtension> WeakDraggableItem : DraggedItems)
1024   Если (TSharedPtr<IDraggableTrackAreaExtension> DraggableItem = WeakDraggableItem.Pin())
1026     Вызывает DraggableItem->OnEndDrag(*this)
1031 Если (bAllowVerticalMovement && Sections.Num() > 0)
1033   Объявляет — FSectionModelStorageExtension* SectionStorage = Sequencer.GetViewModel()->GetRootModel()->CastDynamic<FSectionModelStorageExtension>();
1034   Если (SectionStorage)
1036     Объявляет — TSet<TSharedPtr<FViewModel>> ProcessedDragOwners;
1039     Перебор — for (UMovieSceneSection* Section : Sections)
1041       Объявляет — TSharedPtr<FSectionModel> SectionModel = SectionStorage->FindModelForSection(Section);
1042       Объявляет — TViewModelPtr<ISectionOwnerExtension> SectionOwner = SectionModel ? SectionModel->GetParentSectionOwnerModel() : nullptr;
1043       Если (!SectionOwner)
1045         Переходит к следующей итерации — continue;
1049       Объявляет — TViewModelPtr<ISectionDragOwnerExtension> DragOwner = SectionOwner.ImplicitCast();
1050       Если (!DragOwner)
1052         Записывает в DragOwner значение SectionOwner.AsModel()->FindAncestorOfType<ISectionDragOwnerExtension>()
1055       Если (DragOwner && !ProcessedDragOwners.Contains(DragOwner.AsModel()))
1058         Объявляет — FSectionVerticalDragContext EndDragContext;
1059         Записывает в EndDragContext.Section значение Section
1060         Записывает в EndDragContext.DraggedSections значение &Sections
1061         Записывает в EndDragContext.InitialSectionRowIndices значение &InitialSectionRowIndicies
1064         Вызывает DragOwner->OnEndSectionVerticalDrag(EndDragContext)
1065         Вызывает ProcessedDragOwners.Add(DragOwner.AsModel())
1071 Вызывает EndTransaction()
```

<a id="sym-1095428"></a>

## FMoveKeysAndSections::OnPaint

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 1074 · function

```
int32 FMoveKeysAndSections::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 1074–1128

```
1076 Объявляет — using namespace UE::Sequencer;
1079 Если (bAllowVerticalMovement && Sections.Num() > 0)
1083   Объявляет — TSharedRef<SSequencer> SequencerWidget = Sequencer.GetUnderlyingSequencerWidget();
1084   Объявляет — FVirtualTrackArea VirtualTrackArea = DragVirtualTrackArea.IsSet() ? DragVirtualTrackArea.GetValue() : SequencerWidget->GetVirtualTrackArea();
1086   Объявляет — FSectionModelStorageExtension* SectionStorage = Sequencer.GetViewModel()->GetRootModel()->CastDynamic<FSectionModelStorageExtension>();
1087   Если (SectionStorage)
1089     Объявляет — TSet<TSharedPtr<FViewModel>> ProcessedDragOwners;
1092     Перебор — for (UMovieSceneSection* Section : Sections)
1094       Объявляет — TSharedPtr<FSectionModel> SectionModel = SectionStorage->FindModelForSection(Section);
1095       Объявляет — TViewModelPtr<ISectionOwnerExtension> SectionOwner = SectionModel ? SectionModel->GetParentSectionOwnerModel() : TViewModelPtr<ISectionOwnerExtension>();
1096       Если (!SectionOwner)
1098         Переходит к следующей итерации — continue;
1102       Объявляет — TViewModelPtr<ISectionDragOwnerExtension> DragOwner = SectionOwner.ImplicitCast();
1103       Если (!DragOwner)
1105         Записывает в DragOwner значение SectionOwner.AsModel()->FindAncestorOfType<ISectionDragOwnerExtension>()
1108       Если (DragOwner && !ProcessedDragOwners.Contains(DragOwner.AsModel()))
1111         Записывает в LayerId значение DragOwner->OnPaintSectionDragPreview( AllottedGeometry, VirtualTrackArea, MyCullingRect, OutDrawElements, LayerId, FWidgetStyle(), true )
1121         Вызывает ProcessedDragOwners.Add(DragOwner.AsModel())
1127 Возвращает LayerId
```

<a id="sym-1095429"></a>

## FMoveKeysAndSections::ModifyNonSelectedSections

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 1130 · function

```
void FMoveKeysAndSections::ModifyNonSelectedSections()
```

AST · строки 1130–1156

```
1132 Объявляет — using namespace UE::Sequencer;
1134 Перебор — for (const FSequencerSelectedKey& Key : Keys)
1136   Объявляет — TSharedPtr<FChannelModel> Channel = Key.WeakChannel.Pin();
1137   Объявляет — UObject* OwningObject = Channel ? Channel->GetOwningObject() : nullptr;
1139   Если (!OwningObject || ModifiedNonSelectedObjects.Contains(OwningObject))
1141     Переходит к следующей итерации — continue;
1144   Если (UMovieSceneSection* OwningSection = Cast<UMovieSceneSection>(OwningObject))
1146     Если (Sections.Contains(OwningSection) || OwningSection->IsReadOnly())
1148       Переходит к следующей итерации — continue;
1152   Вызывает OwningObject->SetFlags(RF_Transactional)
1153   Вызывает OwningObject->Modify()
1154   Вызывает ModifiedNonSelectedObjects.Add(OwningObject)
```

<a id="sym-1095430"></a>

## FMoveKeysAndSections::GetMovementDeltaX

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 1158 · function

```
TOptional<FFrameNumber> FMoveKeysAndSections::GetMovementDeltaX(const FPointerEvent & MouseEvent,FFrameTime MouseTime)
```

AST · строки 1158–1220

```
1160 Объявляет — TOptional<FFrameNumber> DeltaX;
1163 Объявляет — const FFrameNumber MouseDeltaTime = (MouseTime - MouseTimePrev).FloorToFrame();
1166 Перебор — for (UMovieSceneSection* Section : Sections)
1169   Если (!Section)
1171     Переходит к следующей итерации — continue;
1174   Объявляет — TOptional<FFrameNumber> LeftMovementMaximum;
1175   Объявляет — TOptional<FFrameNumber> RightMovementMaximum;
1179   Если (!Section->GetBlendType().IsValid())
1181     Объявляет — TRange<FFrameNumber> SectionBoundaries = GetSectionBoundaries(Section);
1182     Записывает в LeftMovementMaximum значение UE::MovieScene::DiscreteInclusiveLower(SectionBoundaries)
1183     Записывает в RightMovementMaximum значение UE::MovieScene::DiscreteExclusiveUpper(SectionBoundaries)
1186   Если (LeftMovementMaximum.IsSet())
1188     Если (Section->HasStartFrame())
1190       Объявляет — FFrameNumber NewStartTime = Section->GetInclusiveStartFrame() + MouseDeltaTime;
1191       Если (NewStartTime < LeftMovementMaximum.GetValue())
1193         Объявляет — FFrameNumber ClampedDeltaTime = LeftMovementMaximum.GetValue() - Section->GetInclusiveStartFrame();
1194         Если (!DeltaX.IsSet() || DeltaX.GetValue() > ClampedDeltaTime)
1196           Записывает в DeltaX значение ClampedDeltaTime
1202   Если (RightMovementMaximum.IsSet())
1204     Если (Section->HasEndFrame())
1206       Объявляет — FFrameNumber NewEndTime = Section->GetExclusiveEndFrame() + MouseDeltaTime;
1207       Если (NewEndTime > RightMovementMaximum.GetValue())
1209         Объявляет — FFrameNumber ClampedDeltaTime = RightMovementMaximum.GetValue() - Section->GetExclusiveEndFrame();
1210         Если (!DeltaX.IsSet() || DeltaX.GetValue() > ClampedDeltaTime)
1212           Записывает в DeltaX значение ClampedDeltaTime
1219 Возвращает DeltaX
```

<a id="sym-1095431"></a>

## FMoveKeysAndSections::HandleSectionMovement

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 1222 · function

```
bool FMoveKeysAndSections::HandleSectionMovement(FFrameTime MouseTime,FVector2D VirtualMousePos,FVector2D LocalMousePos,TOptional<FFrameNumber> MaxDeltaX,FFrameNumber DesiredDeltaX)
```

AST · строки 1222–1366

```
1224 Объявляет — using namespace UE::Sequencer;
1227 Если (Sections.Num() == 0)
1229   Возвращает false
1233 Объявляет — bool bSectionsAreOnDifferentRows = false;
1234 Объявляет — TOptional<int32> LowestRowIndex;
1235 Объявляет — TOptional<int32> HighestRowIndex;
1236 Объявляет — UMovieSceneTrack* FirstTrack = nullptr;
1238 Перебор — for (UMovieSceneSection* Section : Sections)
1240   Объявляет — UMovieSceneTrack* Track = Section->GetTypedOuter<UMovieSceneTrack>();
1242   Если (!LowestRowIndex.IsSet() || Section->GetRowIndex() < LowestRowIndex.GetValue())
1244     Записывает в LowestRowIndex значение Section->GetRowIndex()
1246   Если (!HighestRowIndex.IsSet() || Section->GetRowIndex() > HighestRowIndex.GetValue())
1248     Записывает в HighestRowIndex значение Section->GetRowIndex()
1250   Если (FirstTrack)
1252     Если (FirstTrack != Track)
1254       Записывает в bSectionsAreOnDifferentRows значение true
1257   Иначе
1259     Записывает в FirstTrack значение Track
1263 Если (LowestRowIndex.IsSet() && HighestRowIndex.IsSet() && LowestRowIndex.GetValue() != HighestRowIndex.GetValue())
1265   Записывает в bSectionsAreOnDifferentRows значение true
1268 Объявляет — TArray<TSharedPtr<FViewModel>> Tracks;
1271 Объявляет — FSectionModelStorageExtension* SectionStorage = Sequencer.GetViewModel()->GetRootModel()->CastDynamic<FSectionModelStorageExtension>();
1273 Объявляет — bool bRowIndexChanged = false;
1274 Перебор — for (UMovieSceneSection* Section : Sections)
1276   Объявляет — TSharedPtr<FSectionModel> SectionModel = SectionStorage->FindModelForSection(Section);
1277   Объявляет — TViewModelPtr<ITrackExtension> TrackExtModel = SectionModel ? SectionModel->GetParentTrackModel() : nullptr;
1278   Если (!SectionModel || !TrackExtModel)
1280     Переходит к следующей итерации — continue;
1283   Объявляет — UMovieSceneTrack* Track = TrackExtModel->GetTrack();
1285   Объявляет — const TArray<UMovieSceneSection*>& AllSections = Track->GetAllSections();
1287   Объявляет — TArray<UMovieSceneSection*> NonDraggedSections;
1288   Перебор — for (UMovieSceneSection* TrackSection : AllSections)
1290     Если (!Sections.Contains(TrackSection))
1292       Вызывает NonDraggedSections.Add(TrackSection)
1296   Вызывает Tracks.AddUnique(TrackExtModel.AsModel())
1299   Объявляет — TViewModelPtr<ISectionDragOwnerExtension> DragOwner = TrackExtModel.ImplicitCast();
1300   Если (!DragOwner)
1302     Записывает в DragOwner значение TrackExtModel.AsModel()->FindAncestorOfType<ISectionDragOwnerExtension>()
1309   Объявляет — bool bDeltaX = DesiredDeltaX != 0;
1310   Если (bDeltaX)
1312     Вызывает Section->MoveSection(MaxDeltaX.Get(DesiredDeltaX))
1316   Если (DragOwner.IsValid())
1319     Объявляет — FSectionVerticalDragContext DragContext;
1320     Записывает в DragContext.Section значение Section
1321     Записывает в DragContext.VirtualMousePos значение VirtualMousePos
1322     Записывает в DragContext.LocalMousePos значение LocalMousePos
1323     Записывает в DragContext.DraggedSections значение &Sections
1324     Записывает в DragContext.InitialSectionRowIndices значение &InitialSectionRowIndicies
1325     Записывает в DragContext.bSectionsAreOnDifferentRows значение bSectionsAreOnDifferentRows
1326     Записывает в DragContext.LowestDraggedRow значение LowestRowIndex
1327     Записывает в DragContext.HighestDraggedRow значение HighestRowIndex
1328     Записывает в DragContext.PrevMousePosY значение PrevMousePosY
1330     Объявляет — bool bSectionRowChanged = DragOwner->OnSectionVerticalDrag(DragContext);
1331     Обновляет bRowIndexChanged операцией |= с bSectionRowChanged
1335 Если (bRowIndexChanged)
1337   Записывает в PrevMousePosY значение LocalMousePos.Y
1365 Возвращает bRowIndexChanged
```

<a id="sym-1095432"></a>

## FMoveKeysAndSections::HandleKeyMovement

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 1368 · function

```
void FMoveKeysAndSections::HandleKeyMovement(const FPointerEvent & MouseEvent,TOptional<FFrameNumber> MaxDeltaX,FFrameNumber DesiredDeltaX)
```

AST · строки 1368–1462

```
1370 Если (KeysAsArray.Num() == 0)
1372   Завершает вызов без значения
1377 Объявляет — TArray<FFrameNumber> CurrentKeyTimes;
1378 Вызывает CurrentKeyTimes.SetNum(KeysAsArray.Num())
1379 Вызывает GetKeyTimes(KeysAsArray, CurrentKeyTimes)
1381 Цикл — for (int32 Index = 0; Index < CurrentKeyTimes.Num(); ++Index)
1383   Объявляет — FSequencerSelectedKey& SelectedKey = KeysAsArray[Index];
1384   Объявляет — const bool bOwningSectionIsSelected = Sections.Contains(SelectedKey.Section);
1388   Если (!bOwningSectionIsSelected)
1390     Объявляет — const FFrameNumber NewKeyTime = CurrentKeyTimes[Index] + MaxDeltaX.Get(DesiredDeltaX);
1392     Объявляет — const UMovieSceneTrack* Track = SelectedKey.Section->GetTypedOuter<UMovieSceneTrack>();
1393     Вызывает check(Track)
1395     Если (Track->bAutoExpandToKeyframes)
1397       Записывает в CurrentKeyTimes[Index] значение NewKeyTime
1400     Иначе
1400       Если (NewKeyTime <= SelectedKey.Section->GetExclusiveEndFrame() && NewKeyTime >= SelectedKey.Section->GetInclusiveStartFrame())
1402         Записывает в CurrentKeyTimes[Index] значение NewKeyTime
1408 Вызывает SetKeyTimes(KeysAsArray, CurrentKeyTimes)
1411 Цикл — for (int32 Index = 0; Index < CurrentKeyTimes.Num(); ++Index)
1413   Объявляет — FSequencerSelectedKey SelectedKey = KeysAsArray[Index];
1415   Объявляет — UMovieSceneSection* Section = SelectedKey.Section;
1416   Если (ModifiedNonSelectedObjects.Contains(Section))
1420     Объявляет — const FFrameNumber NewKeyTime = CurrentKeyTimes[Index];
1421     Объявляет — TRange<FFrameNumber> SectionRange = Section->GetRange();
1423     Объявляет — const UMovieSceneTrack* Track = Section->GetTypedOuter<UMovieSceneTrack>();
1424     Вызывает check(Track)
1426     Если (!SectionRange.Contains(NewKeyTime) && Track->bAutoExpandToKeyframes)
1428       Объявляет — TRange<FFrameNumber> NewRange = TRange<FFrameNumber>::Hull(SectionRange, TRange<FFrameNumber>(NewKeyTime));
1429       Вызывает Section->SetRange(NewRange)
1436 Объявляет — const bool bSnapPlayTimeToDraggedKey = ((Settings->GetIsSnapEnabled() && Settings->GetSnapPlayTimeToDraggedKey()) || (MouseEvent.IsShiftDown() && MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))) && CurrentKeyTimes.Num();
1439 Если (bSnapPlayTimeToDraggedKey)
1441   Объявляет — FFrameNumber FirstFrame = CurrentKeyTimes[0];
1442   Объявляет — auto EqualsFirstFrame = [=](FFrameNumber In) { return In == FirstFrame; };
1447   Если (Algo::AllOf(CurrentKeyTimes, EqualsFirstFrame))
1449     Вызывает Sequencer.SetLocalTime(FirstFrame)
1454 Перебор — for (UObject* OwningObject : ModifiedNonSelectedObjects)
1456   Если (UMovieSceneSignedObject* SignedObject = Cast<UMovieSceneSignedObject>(OwningObject))
1458     Вызывает SignedObject->MarkAsChanged()
1459     Вызывает SignedObject->BroadcastChanged()
```

<a id="sym-1095433"></a>

## FMoveKeysAndSections::HandleKeyMovement::__anon127378760202

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 1443 · function

```
FMoveKeysAndSections::HandleKeyMovement::__anon127378760202(FFrameNumber In)
```

Лямбда AST · строки 1443–1445

```
1442 Захват лямбды — [=]
1444 Возвращает In == FirstFrame
```

<a id="sym-1095434"></a>

## FMoveKeysAndSections::HandleMarkedFrameMovement

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.cpp, строка 1464 · function

```
void FMoveKeysAndSections::HandleMarkedFrameMovement(TOptional<FFrameNumber> MaxDeltaX,FFrameNumber DesiredDeltaX)
```

AST · строки 1464–1492

```
1466 Если (MarkedFrames.Num() == 0)
1468   Завершает вызов без значения
1471 Объявляет — const FFrameNumber EffectiveDelta = MaxDeltaX.Get(DesiredDeltaX);
1472 Объявляет — UMovieScene* FocusedMovieScene = Sequencer.GetFocusedMovieSceneSequence()->GetMovieScene();
1473 Если (!FocusedMovieScene || FocusedMovieScene->AreMarkedFramesLocked())
1475   Завершает вызов без значения
1478 Вызывает FocusedMovieScene->Modify()
1480 Объявляет — const TArray<FMovieSceneMarkedFrame>& AllMarkedFrames = FocusedMovieScene->GetMarkedFrames();
1482 Цикл — for (TSet<int32>::TConstIterator It = MarkedFrames.CreateConstIterator(); It; ++It)
1484   Объявляет — const int32 MarkIndex = *It;
1485   Объявляет — const FMovieSceneMarkedFrame& MarkedFrame = AllMarkedFrames[MarkIndex];
1486   Объявляет — const FFrameNumber NewMarkTime = MarkedFrame.FrameNumber + EffectiveDelta;
1487   Вызывает FocusedMovieScene->SetMarkedFrame(MarkIndex, NewMarkTime)
1490 Вызывает FocusedMovieScene->MarkAsChanged()
1491 Вызывает FocusedMovieScene->BroadcastChanged()
```

<a id="sym-1095435"></a>

## FEditToolDragOperation::FEditToolDragOperation

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 53 · prototype

```
FEditToolDragOperation::FEditToolDragOperation(FSequencer & InSequencer)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095404)

Комментарий исходника

```
Create and initialize a new instance.
```

<a id="sym-1095436"></a>

## FEditToolDragOperation::GetCursor

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 59 · prototype

```
FCursorReply FEditToolDragOperation::GetCursor() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095405)

<a id="sym-1095437"></a>

## FEditToolDragOperation::OnPaint

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 60 · prototype

```
int32 FEditToolDragOperation::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095406)

<a id="sym-1095438"></a>

## FEditToolDragOperation::BeginTransaction

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 65 · prototype

```
void FEditToolDragOperation::BeginTransaction(TSet<UMovieSceneSection * > & Sections,const FText & TransactionDesc)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095407)

Комментарий исходника

```
begin a new scoped transaction for this drag
```

<a id="sym-1095439"></a>

## FEditToolDragOperation::EndTransaction

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 68 · prototype

```
void FEditToolDragOperation::EndTransaction()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095408)

Комментарий исходника

```
End an existing scoped transaction if one exists
```

<a id="sym-1095440"></a>

## FEditToolDragOperation::GetSections

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 70 · function

```
void FEditToolDragOperation::GetSections(TArray<UMovieSceneSection * > & OutSections)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1095441"></a>

## FEditToolDragOperation::GetSectionBoundaries

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 73 · prototype

```
TRange<FFrameNumber> FEditToolDragOperation::GetSectionBoundaries(const UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095409)

Комментарий исходника

```
Get the bounds within which the specified section can be resized based on its surrounding sections
```

<a id="sym-1095442"></a>

## FResizeSection::FResizeSection

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 97 · prototype

```
FResizeSection::FResizeSection(FSequencer & InSequencer,bool bInDraggingByEnd,bool bIsSlipping)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095410)

Комментарий исходника

```
Create and initialize a new instance.
```

<a id="sym-1095443"></a>

## FResizeSection::OnBeginDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 103 · prototype

```
void FResizeSection::OnBeginDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095411)

<a id="sym-1095444"></a>

## FResizeSection::OnDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 104 · prototype

```
void FResizeSection::OnDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095413)

<a id="sym-1095445"></a>

## FResizeSection::OnEndDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 105 · prototype

```
void FResizeSection::OnEndDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095412)

<a id="sym-1095446"></a>

## FResizeSection::GetCursor

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 106 · function

```
FCursorReply FResizeSection::GetCursor() const
```

Возвращает результат FCursorReply::Cursor с аргументами  EMouseCursor::ResizeLeftRight . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает FCursorReply::Cursor( EMouseCursor::ResizeLeftRight )
```

<a id="sym-1095447"></a>

## FResizeSection::GetSections

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 155 · function

```
void FResizeSection::GetSections(TArray<UMovieSceneSection * > & OutSections)
```

AST · строки 155–155

```
155 Записывает в OutSections значение Sections.Array()
```

<a id="sym-1095448"></a>

## FMoveKeysAndSections::FMoveKeysAndSections

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 167 · prototype

```
FMoveKeysAndSections::FMoveKeysAndSections(FSequencer & InSequencer,ESequencerMoveOperationType InMoveType)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095421)

<a id="sym-1095449"></a>

## FMoveKeysAndSections::OnBeginDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 170 · prototype

```
void FMoveKeysAndSections::OnBeginDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095425)

Комментарий исходника

```
FEditToolDragOperation interface
```

<a id="sym-1095450"></a>

## FMoveKeysAndSections::OnDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 171 · prototype

```
void FMoveKeysAndSections::OnDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095426)

<a id="sym-1095451"></a>

## FMoveKeysAndSections::OnEndDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 172 · prototype

```
void FMoveKeysAndSections::OnEndDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095427)

<a id="sym-1095452"></a>

## FMoveKeysAndSections::GetCursor

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 173 · function

```
FCursorReply FMoveKeysAndSections::GetCursor() const
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::CardinalCross. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает FCursorReply::Cursor(EMouseCursor::CardinalCross)
```

<a id="sym-1095453"></a>

## FMoveKeysAndSections::OnPaint

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 174 · prototype

```
int32 FMoveKeysAndSections::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095428)

<a id="sym-1095454"></a>

## FMoveKeysAndSections::AddSnapTime

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 178 · prototype

```
void FMoveKeysAndSections::AddSnapTime(FFrameNumber SnapTime)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095422)

Комментарий исходника

```
UE::Sequencer:IDragOperation Interface
```

<a id="sym-1095455"></a>

## FMoveKeysAndSections::AddModel

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 179 · prototype

```
void FMoveKeysAndSections::AddModel(TSharedPtr<UE::Sequencer::FViewModel> Model)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095423)

<a id="sym-1095456"></a>

## FMoveKeysAndSections::GetDragOwnerTrackModel

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 182 · prototype

```
TSharedPtr<UE::Sequencer::FViewModel> FMoveKeysAndSections::GetDragOwnerTrackModel() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095424)

Комментарий исходника

```
ISequencerEditToolDragOperation
```

<a id="sym-1095457"></a>

## FMoveKeysAndSections::GetMovementDeltaX

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 186 · prototype

```
TOptional<FFrameNumber> FMoveKeysAndSections::GetMovementDeltaX(const FPointerEvent & MouseEvent,FFrameTime MouseTime)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095430)

Комментарий исходника

```
Calculate the possible horizontal movement we can, constrained by sections running into things.
```

<a id="sym-1095458"></a>

## FMoveKeysAndSections::HandleSectionMovement

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 189 · prototype

```
bool FMoveKeysAndSections::HandleSectionMovement(FFrameTime MouseTime,FVector2D VirtualMousePos,FVector2D LocalMousePos,TOptional<FFrameNumber> MaxDeltaX,FFrameNumber DesiredDeltaX)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095431)

Комментарий исходника

```
Move selected sections, if any.
```

<a id="sym-1095459"></a>

## FMoveKeysAndSections::HandleKeyMovement

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 191 · prototype

```
void FMoveKeysAndSections::HandleKeyMovement(const FPointerEvent & MouseEvent,TOptional<FFrameNumber> MaxDeltaX,FFrameNumber DesiredDeltaX)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095432)

Комментарий исходника

```
Move selected keys, if any.
```

<a id="sym-1095460"></a>

## FMoveKeysAndSections::HandleMarkedFrameMovement

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 193 · prototype

```
void FMoveKeysAndSections::HandleMarkedFrameMovement(TOptional<FFrameNumber> MaxDeltaX,FFrameNumber DesiredDeltaX)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095434)

Комментарий исходника

```
Move selected marked frames, if any.
```

<a id="sym-1095461"></a>

## FMoveKeysAndSections::OnSequencerNodeTreeUpdated

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 195 · prototype

```
void FMoveKeysAndSections::OnSequencerNodeTreeUpdated()
```

Реализация для этой записи пока не установлена.

<a id="sym-1095462"></a>

## FMoveKeysAndSections::ModifyNonSelectedSections

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 198 · prototype

```
void FMoveKeysAndSections::ModifyNonSelectedSections()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095429)

Комментарий исходника

```
Calls Modify on sections that own keys we're moving, as the need to be notified the data is about to change too.
```

<a id="sym-1095463"></a>

## FMoveKeysAndSections::GetSections

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 246 · function

```
void FMoveKeysAndSections::GetSections(TArray<UMovieSceneSection * > & OutSections)
```

AST · строки 246–246

```
246 Записывает в OutSections значение Sections.Array()
```

<a id="sym-1095464"></a>

## FDuplicateKeysAndSections::FDuplicateKeysAndSections

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 256 · function

```
FDuplicateKeysAndSections::FDuplicateKeysAndSections(FSequencer & InSequencer,ESequencerMoveOperationType Type)
```

AST · строки 256–258

```
257 Инициализирует — : FMoveKeysAndSections(InSequencer, Type)
258 Пустое тело функции.
```

<a id="sym-1095465"></a>

## FDuplicateKeysAndSections::OnBeginDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 262 · prototype

```
void FDuplicateKeysAndSections::OnBeginDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095415)

<a id="sym-1095466"></a>

## FDuplicateKeysAndSections::OnEndDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 263 · prototype

```
void FDuplicateKeysAndSections::OnEndDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095416)

<a id="sym-1095467"></a>

## FManipulateSectionEasing::FManipulateSectionEasing

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 275 · prototype

```
FManipulateSectionEasing::FManipulateSectionEasing(FSequencer & InSequencer,TWeakObjectPtr<UMovieSceneSection> InSection,bool bEaseIn)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095417)

Комментарий исходника

```
Create and initialize a new instance.
```

<a id="sym-1095468"></a>

## FManipulateSectionEasing::OnBeginDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 281 · prototype

```
void FManipulateSectionEasing::OnBeginDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095418)

<a id="sym-1095469"></a>

## FManipulateSectionEasing::OnDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 282 · prototype

```
void FManipulateSectionEasing::OnDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095419)

<a id="sym-1095470"></a>

## FManipulateSectionEasing::OnEndDrag

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 283 · prototype

```
void FManipulateSectionEasing::OnEndDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095420)

<a id="sym-1095471"></a>

## FManipulateSectionEasing::GetCursor

Source/Editor/Sequencer/Private/Tools/EditToolDragOperations.h, строка 284 · function

```
FCursorReply FManipulateSectionEasing::GetCursor() const
```

Возвращает результат FCursorReply::Cursor с аргументами  EMouseCursor::ResizeLeftRight . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает FCursorReply::Cursor( EMouseCursor::ResizeLeftRight )
```

<a id="sym-1095472"></a>

## UE::Sequencer::MotionTrailMenu::Private::OffsetActionExecuteAction

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 28 · function

```
void UE::Sequencer::MotionTrailMenu::Private::OffsetActionExecuteAction(const FToolMenuContext & InContext,UMotionTrailToolOptions * Settings,int32 Index)
```

AST · строки 28–34

```
30 Если (UMotionTrailToolOptions::FPinnedTrail* Trail = Settings->GetPinnedTrail(Index))
32   Вызывает Settings->SetHasOffset(Index, !Trail->bHasOffset)
```

<a id="sym-1095473"></a>

## UE::Sequencer::MotionTrailMenu::Private::OffsetActionGetActionCheckState

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 36 · function

```
ECheckBoxState UE::Sequencer::MotionTrailMenu::Private::OffsetActionGetActionCheckState(const FToolMenuContext & Context,UMotionTrailToolOptions * Settings,int32 Index)
```

AST · строки 36–43

```
38 Если (UMotionTrailToolOptions::FPinnedTrail* Trail = Settings->GetPinnedTrail(Index))
40   Возвращает (Trail->bHasOffset) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
42 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1095474"></a>

## UE::Sequencer::MotionTrailMenu::Private::SpaceActionExecuteAction

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 45 · function

```
void UE::Sequencer::MotionTrailMenu::Private::SpaceActionExecuteAction(const FToolMenuContext & InContext,UMotionTrailToolOptions * Settings,int32 Index)
```

AST · строки 45–98

```
47 Если (UMotionTrailToolOptions::FPinnedTrail* Trail = Settings->GetPinnedTrail(Index))
49   Если (Trail->SpaceName.IsSet() == false)
52     Вызывает FSlateApplication::Get().DismissAllMenus()
54     Объявляет — static const FActorPickerModeModule& ActorPickerMode = FModuleManager::Get().GetModuleChecked<FActorPickerModeModule>("ActorPickerMode");
56     Вызывает ActorPickerMode.BeginActorPickingMode( FOnGetAllowedClasses(), FOnShouldFilterActor::CreateLambda([](const AActor* InActor) { return true; //todo make sure in sequencer }), FOnActorSelected::CreateLambda([Settings, Index](AActor* InActor) { FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor"); TSharedPtr< ILevelEditor > LevelEditor = LevelEditorModule.GetFirstLevelEditor(); if (USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(InActor->GetComponentByClass(USkeletalMeshComponent::StaticClass()))) { TSharedPtr<SWidget> MenuWidget = SNew(SSocketChooserPopup) .SceneComponent(Component) .OnSocketChosen_Lambda([Settings, Index, InActor](FName InSocketName) mutable { Settings->PutPinnnedInSpace(Index, InActor, InSocketName); } ); FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), MenuWidget.ToSharedRef(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) ); } else { // No skeletal mesh component, just use the actor directly with no socket Settings->PutPinnnedInSpace(Index, InActor, NAME_None); } }) )
93   Иначе
95     Вызывает Settings->PutPinnnedInSpace(Index, nullptr, NAME_None)
```

<a id="sym-1095475"></a>

## UE::Sequencer::MotionTrailMenu::Private::SpaceActionExecuteAction::__anoneeb3844a0102

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 59 · function

```
UE::Sequencer::MotionTrailMenu::Private::SpaceActionExecuteAction::__anoneeb3844a0102(const AActor* InActor)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Возвращает true
```

<a id="sym-1095476"></a>

## UE::Sequencer::MotionTrailMenu::Private::SpaceActionExecuteAction::__anoneeb3844a0202

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 63 · function

```
UE::Sequencer::MotionTrailMenu::Private::SpaceActionExecuteAction::__anoneeb3844a0202(AActor* InActor)
```

Лямбда AST · строки 63–90

```
62 Захват лямбды — [Settings, Index]
64 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
65 Объявляет — TSharedPtr< ILevelEditor > LevelEditor = LevelEditorModule.GetFirstLevelEditor();
67 Если (USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(InActor->GetComponentByClass(USkeletalMeshComponent::StaticClass())))
69   Объявляет — TSharedPtr<SWidget> MenuWidget = SNew(SSocketChooserPopup) .SceneComponent(Component) .OnSocketChosen_Lambda([Settings, Index, InActor](FName InSocketName) mutable { Settings->PutPinnnedInSpace(Index, InActor, InSocketName); } );
77   Вызывает FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), MenuWidget.ToSharedRef(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
85 Иначе
88   Вызывает Settings->PutPinnnedInSpace(Index, InActor, NAME_None)
```

<a id="sym-1095477"></a>

## UE::Sequencer::MotionTrailMenu::Private::SpaceActionExecuteAction::__anoneeb3844a0202::__anoneeb3844a0302

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 73 · function

```
UE::Sequencer::MotionTrailMenu::Private::SpaceActionExecuteAction::__anoneeb3844a0202::__anoneeb3844a0302(FName InSocketName)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [Settings, Index, InActor]
74 Вызывает Settings->PutPinnnedInSpace(Index, InActor, InSocketName)
```

<a id="sym-1095478"></a>

## UE::Sequencer::MotionTrailMenu::Private::SpaceActionGetActionCheckState

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 100 · function

```
ECheckBoxState UE::Sequencer::MotionTrailMenu::Private::SpaceActionGetActionCheckState(const FToolMenuContext & Context,UMotionTrailToolOptions * Settings,int32 Index)
```

AST · строки 100–107

```
102 Если (UMotionTrailToolOptions::FPinnedTrail* Trail = Settings->GetPinnedTrail(Index))
104   Возвращает (Trail->SpaceName.IsSet()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
106 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1095479"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreatePinnedMenuDelegate

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 109 · function

```
void UE::Sequencer::MotionTrailMenu::Private::CreatePinnedMenuDelegate(UToolMenu * SubMenu,UMotionTrailToolOptions * Settings,int32 Index)
```

AST · строки 109–140

```
111 Объявляет — FToolMenuSection& Section = SubMenu->AddSection(NAME_None);
113 Объявляет — FToolUIAction OffsetAction;
114 Записывает в OffsetAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&OffsetActionExecuteAction, Settings, Index)
115 Записывает в OffsetAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateStatic(&OffsetActionGetActionCheckState, Settings, Index)
117 Объявляет — FToolMenuEntry OffsetEntry = FToolMenuEntry::InitMenuEntry( "Offset", LOCTEXT("OffsetLabel", "Offset"), LOCTEXT("OffsetLabelTooltip", "Toggle offset on selects the curve in the viewport, and allows you to move it like shift select does. Toggling it off will remove any offset."), FSlateIcon(), OffsetAction, EUserInterfaceActionType::Check );
125 Вызывает Section.AddEntry(OffsetEntry)
127 Объявляет — FToolUIAction SpaceAction;
128 Записывает в SpaceAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&SpaceActionExecuteAction, Settings, Index)
129 Записывает в SpaceAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateStatic(&SpaceActionGetActionCheckState, Settings, Index)
131 Объявляет — FToolMenuEntry SpaceEntry = FToolMenuEntry::InitMenuEntry( "Space", LOCTEXT("SpaceLabel", "Space"), LOCTEXT("SpaceLabelTooltip", "Toggling on space will put you into eye drop selection mode to pick the scene compponent/socket that you want to have this trail in. Toggling it off puts it back in world space."), FSlateIcon(), SpaceAction, EUserInterfaceActionType::Check );
139 Вызывает Section.AddEntry(SpaceEntry)
```

<a id="sym-1095480"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreatePinnedItems

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 142 · function

```
void UE::Sequencer::MotionTrailMenu::Private::CreatePinnedItems(UMotionTrailToolOptions * Settings,FToolMenuSection & PinnedTrails,ETrailCategory Category)
```

AST · строки 142–185

```
144 Объявляет — const int32 NumPinned = Settings->GetNumPinned();
145 Если (NumPinned > 0)
147   Цикл — for (int32 Index = 0; Index < NumPinned; ++Index)
149     Если (UMotionTrailToolOptions::FPinnedTrail* Trail = Settings->GetPinnedTrail(Index))
151       Если (!EnumHasAnyFlags(Trail->Category, Category))
153         Переходит к следующей итерации — continue;
155       Объявляет — FNewToolMenuDelegate MakeMenuDelegate = FNewToolMenuDelegate::CreateStatic(&CreatePinnedMenuDelegate, Settings, Index);
156       Объявляет — FUIAction TogglePinnedAction( FExecuteAction::CreateLambda([Settings, Index]() { if (UMotionTrailToolOptions::FPinnedTrail* Trail = Settings->GetPinnedTrail(Index)) { Settings->DeletePinned(Index); } } ), FCanExecuteAction() );
168       Объявляет — FText Label = Trail->TrailName;
169       Объявляет — FName Name = FName(*Label.ToString());
170       Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( Name, Label, // TODO: Update this and other labels/tooltips in this file. LOCTEXT("PinnenTrailtip", "Modify Pinned States"), MakeMenuDelegate, TogglePinnedAction, EUserInterfaceActionType::Button, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Pinned") );
181       Вызывает PinnedTrails.AddEntry(Entry)
```

<a id="sym-1095481"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreatePinnedItems::__anoneeb3844a0402

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 158 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreatePinnedItems::__anoneeb3844a0402()
```

Лямбда AST · строки 158–163

```
157 Захват лямбды — [Settings, Index]
159 Если (UMotionTrailToolOptions::FPinnedTrail* Trail = Settings->GetPinnedTrail(Index))
161   Вызывает Settings->DeletePinned(Index)
```

<a id="sym-1095482"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateFramesBeforeWidget

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 187 · function

```
TSharedRef<SWidget> UE::Sequencer::MotionTrailMenu::Private::CreateFramesBeforeWidget(UMotionTrailToolOptions * Settings)
```

AST · строки 187–229

```
190 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SSpinBox<int32>) .IsEnabled_Lambda([Settings]() { return (Settings->MotionTrailRange == EMotionTrailRange::SpecifiedRange); }) .MinValue(0) .MaxValue(100) .MinDesiredWidth(50) .ToolTipText_Lambda( [Settings]() -> FText { return FText::AsNumber(Settings->FramesBefore); } ) .Value_Lambda( [Settings]() -> int32 { return Settings->FramesBefore; } ) .OnValueChanged_Lambda( [Settings](int32 InValue) { Settings->FramesBefore = InValue; } ) ] ] ]
```

<a id="sym-1095483"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateFramesBeforeWidget::__anoneeb3844a0502

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 203 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreateFramesBeforeWidget::__anoneeb3844a0502()
```

Лямбда AST · строки 203–203

```
203 Захват лямбды — [Settings]
203 Возвращает (Settings->MotionTrailRange == EMotionTrailRange::SpecifiedRange)
```

<a id="sym-1095484"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateFramesBeforeWidget::__anoneeb3844a0602

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 209 · function

```
FText UE::Sequencer::MotionTrailMenu::Private::CreateFramesBeforeWidget::__anoneeb3844a0602()
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [Settings]
210 Возвращает FText::AsNumber(Settings->FramesBefore)
```

<a id="sym-1095485"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateFramesBeforeWidget::__anoneeb3844a0702

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 215 · function

```
int32 UE::Sequencer::MotionTrailMenu::Private::CreateFramesBeforeWidget::__anoneeb3844a0702()
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — [Settings]
216 Возвращает Settings->FramesBefore
```

<a id="sym-1095486"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateFramesBeforeWidget::__anoneeb3844a0802

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 221 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreateFramesBeforeWidget::__anoneeb3844a0802(int32 InValue)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — [Settings]
222 Записывает в Settings->FramesBefore значение InValue
```

<a id="sym-1095487"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateFramesBefore

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 231 · function

```
FToolMenuEntry UE::Sequencer::MotionTrailMenu::Private::CreateFramesBefore(UMotionTrailToolOptions * Settings)
```

AST · строки 231–234

```
233 Возвращает FToolMenuEntry::InitWidget("FramesBefore", CreateFramesBeforeWidget(Settings), LOCTEXT("FramesBefore", "Frames Before"))
```

<a id="sym-1095488"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateFramesAfterWidget

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 236 · function

```
TSharedRef<SWidget> UE::Sequencer::MotionTrailMenu::Private::CreateFramesAfterWidget(UMotionTrailToolOptions * Settings)
```

AST · строки 236–278

```
239 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SSpinBox<int32>) .IsEnabled_Lambda([Settings]() { return (Settings->MotionTrailRange == EMotionTrailRange::SpecifiedRange); }) .MinValue(0) .MaxValue(100) .MinDesiredWidth(50) .ToolTipText_Lambda( [Settings]() -> FText { return FText::AsNumber(Settings->FramesAfter); } ) .Value_Lambda( [Settings]() -> int32 { return Settings->FramesAfter; } ) .OnValueChanged_Lambda( [Settings](int32 InValue) { Settings->FramesAfter = InValue; } ) ] ] ]
```

<a id="sym-1095489"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateFramesAfterWidget::__anoneeb3844a0902

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 252 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreateFramesAfterWidget::__anoneeb3844a0902()
```

Лямбда AST · строки 252–252

```
252 Захват лямбды — [Settings]
252 Возвращает (Settings->MotionTrailRange == EMotionTrailRange::SpecifiedRange)
```

<a id="sym-1095490"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateFramesAfterWidget::__anoneeb3844a0a02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 258 · function

```
FText UE::Sequencer::MotionTrailMenu::Private::CreateFramesAfterWidget::__anoneeb3844a0a02()
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — [Settings]
259 Возвращает FText::AsNumber(Settings->FramesAfter)
```

<a id="sym-1095491"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateFramesAfterWidget::__anoneeb3844a0b02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 264 · function

```
int32 UE::Sequencer::MotionTrailMenu::Private::CreateFramesAfterWidget::__anoneeb3844a0b02()
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [Settings]
265 Возвращает Settings->FramesAfter
```

<a id="sym-1095492"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateFramesAfterWidget::__anoneeb3844a0c02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 270 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreateFramesAfterWidget::__anoneeb3844a0c02(int32 InValue)
```

Лямбда AST · строки 270–272

```
269 Захват лямбды — [Settings]
271 Записывает в Settings->FramesAfter значение InValue
```

<a id="sym-1095493"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateFramesAfter

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 280 · function

```
FToolMenuEntry UE::Sequencer::MotionTrailMenu::Private::CreateFramesAfter(UMotionTrailToolOptions * Settings)
```

AST · строки 280–283

```
282 Возвращает FToolMenuEntry::InitWidget("FramesAfter", CreateFramesAfterWidget(Settings), LOCTEXT("FramesAfter", "Frames After"))
```

<a id="sym-1095494"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateTrailStyleWidget

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 285 · function

```
TSharedRef<SWidget> UE::Sequencer::MotionTrailMenu::Private::CreateTrailStyleWidget(UMotionTrailToolOptions * Settings)
```

AST · строки 285–340

```
288 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SComboButton) .OnGetMenuContent_Lambda([Settings]() { FMenuBuilder MenuBuilder(true, NULL); //maybe todo look at settting these up with commands MenuBuilder.BeginSection("TrailStyles"); TArray <TPair<FText, FText>>& TrailStyles = Settings->GetTrailStyles(); for (int32 Index = 0; Index < TrailStyles.Num(); ++Index) { FUIAction ItemAction(FExecuteAction::CreateUObject(Settings, &UMotionTrailToolOptions::SetTrailStyle, Index)); MenuBuilder.AddMenuEntry(TrailStyles[Index].Key, TAttribute<FText>(), FSlateIcon(), ItemAction); } MenuBuilder.EndSection(); return MenuBuilder.MakeWidget(); }) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Text_Lambda([Settings]() { const int32 Index = Settings->GetTrailStyleIndex(); const TArray <TPair<FText, FText>>& TrailStyles = Settings->GetTrailStyles(); return TrailStyles[Index].Key; }) .ToolTipText_Lambda([Settings]() { const int32 Index = Settings->GetTrailStyleIndex(); const TArray <TPair<FText, FText>>& TrailStyles = Settings->GetTrailStyles(); return TrailStyles[Index].Value; }) ] ] ] ] ]
```

<a id="sym-1095495"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateTrailStyleWidget::__anoneeb3844a0d02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 302 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreateTrailStyleWidget::__anoneeb3844a0d02()
```

Лямбда AST · строки 302–315

```
301 Захват лямбды — [Settings]
303 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
304 Вызывает MenuBuilder.BeginSection("TrailStyles")
306 Объявляет — TArray <TPair<FText, FText>>& TrailStyles = Settings->GetTrailStyles();
307 Цикл — for (int32 Index = 0; Index < TrailStyles.Num(); ++Index)
309   Объявляет — FUIAction ItemAction(FExecuteAction::CreateUObject(Settings, &UMotionTrailToolOptions::SetTrailStyle, Index));
310   Вызывает MenuBuilder.AddMenuEntry(TrailStyles[Index].Key, TAttribute<FText>(), FSlateIcon(), ItemAction)
313 Вызывает MenuBuilder.EndSection()
314 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1095496"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateTrailStyleWidget::__anoneeb3844a0e02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 323 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreateTrailStyleWidget::__anoneeb3844a0e02()
```

Лямбда AST · строки 323–327

```
322 Захват лямбды — [Settings]
324 Объявляет — const int32 Index = Settings->GetTrailStyleIndex();
325 Объявляет — const TArray <TPair<FText, FText>>& TrailStyles = Settings->GetTrailStyles();
326 Возвращает TrailStyles[Index].Key
```

<a id="sym-1095497"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateTrailStyleWidget::__anoneeb3844a0f02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 329 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreateTrailStyleWidget::__anoneeb3844a0f02()
```

Лямбда AST · строки 329–333

```
328 Захват лямбды — [Settings]
330 Объявляет — const int32 Index = Settings->GetTrailStyleIndex();
331 Объявляет — const TArray <TPair<FText, FText>>& TrailStyles = Settings->GetTrailStyles();
332 Возвращает TrailStyles[Index].Value
```

<a id="sym-1095498"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateTrailStyle

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 342 · function

```
FToolMenuEntry UE::Sequencer::MotionTrailMenu::Private::CreateTrailStyle(UMotionTrailToolOptions * Settings)
```

AST · строки 342–345

```
344 Возвращает FToolMenuEntry::InitWidget("TrailStyle", CreateTrailStyleWidget(Settings), LOCTEXT("TrailStyle", "Trail Style"))
```

<a id="sym-1095499"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateMaxNumberPinnedWidget

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 347 · function

```
TSharedRef<SWidget> UE::Sequencer::MotionTrailMenu::Private::CreateMaxNumberPinnedWidget(UMotionTrailToolOptions * Settings)
```

AST · строки 347–388

```
350 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SSpinBox<int32>) .MinValue(5) .MaxValue(100) .MinDesiredWidth(50) .ToolTipText_Lambda( [Settings]() -> FText { return FText::AsNumber(Settings->MaxNumberPinned); } ) .Value_Lambda( [Settings]() -> int32 { return Settings->MaxNumberPinned; } ) .OnValueChanged_Lambda( [Settings](int32 InValue) { Settings->MaxNumberPinned = InValue; } ) ] ] ]
```

<a id="sym-1095500"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateMaxNumberPinnedWidget::__anoneeb3844a1002

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 368 · function

```
FText UE::Sequencer::MotionTrailMenu::Private::CreateMaxNumberPinnedWidget::__anoneeb3844a1002()
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — [Settings]
369 Возвращает FText::AsNumber(Settings->MaxNumberPinned)
```

<a id="sym-1095501"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateMaxNumberPinnedWidget::__anoneeb3844a1102

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 374 · function

```
int32 UE::Sequencer::MotionTrailMenu::Private::CreateMaxNumberPinnedWidget::__anoneeb3844a1102()
```

Лямбда AST · строки 374–376

```
373 Захват лямбды — [Settings]
375 Возвращает Settings->MaxNumberPinned
```

<a id="sym-1095502"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateMaxNumberPinnedWidget::__anoneeb3844a1202

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 380 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreateMaxNumberPinnedWidget::__anoneeb3844a1202(int32 InValue)
```

Лямбда AST · строки 380–382

```
379 Захват лямбды — [Settings]
381 Записывает в Settings->MaxNumberPinned значение InValue
```

<a id="sym-1095503"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateMaxNumberPinned

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 390 · function

```
FToolMenuEntry UE::Sequencer::MotionTrailMenu::Private::CreateMaxNumberPinned(UMotionTrailToolOptions * Settings)
```

AST · строки 390–393

```
392 Возвращает FToolMenuEntry::InitWidget("MaxNumberPinned", CreateMaxNumberPinnedWidget(Settings), LOCTEXT("MaxNumberPinned", "Max Number Pinned"))
```

<a id="sym-1095504"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateTrailColorWidget

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 395 · function

```
TSharedRef<SWidget> UE::Sequencer::MotionTrailMenu::Private::CreateTrailColorWidget(UMotionTrailToolOptions * Settings,FName PropertyName)
```

AST · строки 395–440

```
398 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SColorBlock).IsEnabled(true) //.Size(FVector2D(6.0, 38.0)) .Color_Lambda([Settings, PropertyName]() { FTrackInstancePropertyBindings Binding(PropertyName, PropertyName.ToString()); FLinearColor Color = Binding.GetCurrentValue<FLinearColor>(*Settings); return Color; } ) .OnMouseButtonDown_Lambda([Settings, PropertyName](const FGeometry&, const FPointerEvent&) { FColorPickerArgs PickerArgs; PickerArgs.bUseAlpha = false; FTrackInstancePropertyBindings Binding(PropertyName, PropertyName.ToString()); FLinearColor Color = Binding.GetCurrentValue<FLinearColor>(*Settings); PickerArgs.InitialColor = Color; PickerArgs.OnColorCommitted = FOnLinearColorValueChanged::CreateLambda([Settings, PropertyName](FLinearColor Color) { FTrackInstancePropertyBindings Binding(PropertyName, PropertyName.ToString()); Binding.CallFunction<FLinearColor>(*Settings, Color); FPropertyChangedEvent Event(Binding.GetProperty(*Settings)); Settings->PostEditChangeProperty(Event); }); OpenColorPicker(PickerArgs); return FReply::Handled(); }) ] ] ]
```

<a id="sym-1095505"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateTrailColorWidget::__anoneeb3844a1302

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 413 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreateTrailColorWidget::__anoneeb3844a1302()
```

Лямбда AST · строки 413–417

```
412 Захват лямбды — [Settings, PropertyName]
414 Объявляет — FTrackInstancePropertyBindings Binding(PropertyName, PropertyName.ToString());
415 Объявляет — FLinearColor Color = Binding.GetCurrentValue<FLinearColor>(*Settings);
416 Возвращает Color
```

<a id="sym-1095506"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateTrailColorWidget::__anoneeb3844a1402

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 420 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreateTrailColorWidget::__anoneeb3844a1402(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 420–435

```
419 Захват лямбды — [Settings, PropertyName]
421 Объявляет — FColorPickerArgs PickerArgs;
422 Записывает в PickerArgs.bUseAlpha значение false
423 Объявляет — FTrackInstancePropertyBindings Binding(PropertyName, PropertyName.ToString());
424 Объявляет — FLinearColor Color = Binding.GetCurrentValue<FLinearColor>(*Settings);
425 Записывает в PickerArgs.InitialColor значение Color
426 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateLambda([Settings, PropertyName](FLinearColor Color) { FTrackInstancePropertyBindings Binding(PropertyName, PropertyName.ToString()); Binding.CallFunction<FLinearColor>(*Settings, Color); FPropertyChangedEvent Event(Binding.GetProperty(*Settings)); Settings->PostEditChangeProperty(Event); })
433 Вызывает OpenColorPicker(PickerArgs)
434 Возвращает FReply::Handled()
```

<a id="sym-1095507"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateTrailColorWidget::__anoneeb3844a1402::__anoneeb3844a1502

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 427 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreateTrailColorWidget::__anoneeb3844a1402::__anoneeb3844a1502(FLinearColor Color)
```

Лямбда AST · строки 427–432

```
426 Захват лямбды — [Settings, PropertyName]
428 Объявляет — FTrackInstancePropertyBindings Binding(PropertyName, PropertyName.ToString());
429 Вызывает Binding.CallFunction<FLinearColor>(*Settings, Color)
430 Объявляет — FPropertyChangedEvent Event(Binding.GetProperty(*Settings));
431 Вызывает Settings->PostEditChangeProperty(Event)
```

<a id="sym-1095508"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateTrailColor

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 442 · function

```
FToolMenuEntry UE::Sequencer::MotionTrailMenu::Private::CreateTrailColor(UMotionTrailToolOptions * Settings,FName PropertyName,FName Label,FName ToolTip)
```

AST · строки 442–452

```
444 Объявляет — FText Text = FText::FromString(Label.ToString());
445 Объявляет — FText TooltipText = FText::FromString(ToolTip.ToString());
447 Объявляет — constexpr bool bNoIndent = false;
448 Объявляет — constexpr bool bSearchable = true;
449 Объявляет — constexpr bool bNoPadding = false;
450 Возвращает FToolMenuEntry::InitWidget(PropertyName, CreateTrailColorWidget(Settings, PropertyName), Text, bNoIndent, bSearchable, bNoPadding, TooltipText)
```

<a id="sym-1095509"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 456 · function

```
void UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu(UToolMenu * InSubMenu,UMotionTrailToolOptions * Settings,ETrailCategory Category)
```

AST · строки 456–580

```
458 Объявляет — FToolMenuSection& PinnedSection = InSubMenu->AddSection("PinnedSection", LOCTEXT("PinnedSection", "Pinned"));
460 Объявляет — FUIAction PinSelectedAction( FExecuteAction::CreateLambda([Settings, Category]() { if (Settings->bShowTrails == false) { Settings->bShowTrails = true; FPropertyChangedEvent ShowTrailEvent(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowTrails))); Settings->PostEditChangeProperty(ShowTrailEvent); } Settings->PinSelection(Category); } ), FCanExecuteAction() );
475 Объявляет — FToolMenuEntry PinSelected = FToolMenuEntry::InitMenuEntry( "PinSelected", LOCTEXT("PinSelected", "Pin Selected"), LOCTEXT("PinSelectedTrails", "Pin Selected Trails"), FSlateIcon(), PinSelectedAction, EUserInterfaceActionType::Button );
483 Записывает в PinSelected.InsertPosition.Name значение PinSelected.Name
484 Записывает в PinSelected.InsertPosition.Position значение EToolMenuInsertType::First
485 Вызывает PinnedSection.AddEntry(PinSelected)
487 Объявляет — FUIAction SelectSocketAction( FExecuteAction::CreateLambda([Settings]() { // FIXME temp approach for selecting the parent FSlateApplication::Get().DismissAllMenus(); static const FActorPickerModeModule& ActorPickerMode = FModuleManager::Get().GetModuleChecked<FActorPickerModeModule>("ActorPickerMode"); ActorPickerMode.BeginActorPickingMode( FOnGetAllowedClasses(), FOnShouldFilterActor::CreateLambda([](const AActor* InActor) { UActorComponent* Component = InActor->GetComponentByClass(USkeletalMeshComponent::StaticClass()); return Component != nullptr; }), FOnActorSelected::CreateLambda([Settings](AActor* InActor) { FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor"); TSharedPtr< ILevelEditor > LevelEditor = LevelEditorModule.GetFirstLevelEditor(); if (USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(InActor->GetComponentByClass(USkeletalMeshComponent::StaticClass()))) { TSharedPtr<SWidget> MenuWidget = SNew(SSocketChooserPopup) .SceneComponent(Component) .OnSocketChosen_Lambda([Settings, Component](FName InSocketName) mutable { if (Settings->bShowTrails == false) { Settings->bShowTrails = true; FPropertyChangedEvent ShowTrailEvent(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowTrails))); Settings->PostEditChangeProperty(ShowTrailEvent); } Settings->PinComponent(Component, InSocketName); } ); FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), MenuWidget.ToSharedRef(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) ); } }) ); } ), FCanExecuteAction::CreateLambda([Category]() { // Pin Socket only applies to transform/controlrig trails, not mixer trails return EnumHasAnyFlags(Category, ETrailCategory::Transform | ETrailCategory::ControlRig); } ) );
543 Объявляет — FToolMenuEntry SelectSocket = FToolMenuEntry::InitMenuEntry( "SelectSocket", LOCTEXT("SelectSocket", "Pin Socket"), LOCTEXT("SelectSocketTrails", "Pin a Skeletal Mesh Socket by selecting it"), FSlateIcon(), SelectSocketAction, EUserInterfaceActionType::Button );
551 Записывает в SelectSocket.InsertPosition.Name значение SelectSocket.Name
552 Вызывает PinnedSection.AddEntry(SelectSocket)
554 Объявляет — FUIAction UnpinAllAction( FExecuteAction::CreateLambda([Settings, Category]() { Settings->DeleteAllPinned(Category); } ), FCanExecuteAction() );
563 Объявляет — FToolMenuEntry UnpinAll = FToolMenuEntry::InitMenuEntry( "UnpinAll", LOCTEXT("UnpinAll", "Unpin All"), LOCTEXT("UnpinAllTrails", "Unpin All Trails"), FSlateIcon(), UnpinAllAction, EUserInterfaceActionType::Button );
571 Записывает в UnpinAll.InsertPosition.Name значение UnpinAll.Name
572 Вызывает PinnedSection.AddEntry(UnpinAll)
575 Если (Settings->GetNumPinned() > 0)
577   Объявляет — FToolMenuSection& PinnedTrails = InSubMenu->AddSection("PinnedTrails", LOCTEXT("PinnedTrails", "Pinned Trails"));
578   Вызывает CreatePinnedItems(Settings, PinnedTrails, Category)
```

<a id="sym-1095510"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu::__anoneeb3844a1602

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 462 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu::__anoneeb3844a1602()
```

Лямбда AST · строки 462–470

```
461 Захват лямбды — [Settings, Category]
463 Если (Settings->bShowTrails == false)
465   Записывает в Settings->bShowTrails значение true
466   Объявляет — FPropertyChangedEvent ShowTrailEvent(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowTrails)));
467   Вызывает Settings->PostEditChangeProperty(ShowTrailEvent)
469 Вызывает Settings->PinSelection(Category)
```

<a id="sym-1095511"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu::__anoneeb3844a1702

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 489 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu::__anoneeb3844a1702()
```

Лямбда AST · строки 489–533

```
488 Захват лямбды — [Settings]
491 Вызывает FSlateApplication::Get().DismissAllMenus()
493 Объявляет — static const FActorPickerModeModule& ActorPickerMode = FModuleManager::Get().GetModuleChecked<FActorPickerModeModule>("ActorPickerMode");
495 Вызывает ActorPickerMode.BeginActorPickingMode( FOnGetAllowedClasses(), FOnShouldFilterActor::CreateLambda([](const AActor* InActor) { UActorComponent* Component = InActor->GetComponentByClass(USkeletalMeshComponent::StaticClass()); return Component != nullptr; }), FOnActorSelected::CreateLambda([Settings](AActor* InActor) { FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor"); TSharedPtr< ILevelEditor > LevelEditor = LevelEditorModule.GetFirstLevelEditor(); if (USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(InActor->GetComponentByClass(USkeletalMeshComponent::StaticClass()))) { TSharedPtr<SWidget> MenuWidget = SNew(SSocketChooserPopup) .SceneComponent(Component) .OnSocketChosen_Lambda([Settings, Component](FName InSocketName) mutable { if (Settings->bShowTrails == false) { Settings->bShowTrails = true; FPropertyChangedEvent ShowTrailEvent(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowTrails))); Settings->PostEditChangeProperty(ShowTrailEvent); } Settings->PinComponent(Component, InSocketName); } ); FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), MenuWidget.ToSharedRef(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) ); } }) )
```

<a id="sym-1095512"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu::__anoneeb3844a1702::__anoneeb3844a1802

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 498 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu::__anoneeb3844a1702::__anoneeb3844a1802(const AActor* InActor)
```

Лямбда AST · строки 498–501

```
497 Захват лямбды — []
499 Объявляет — UActorComponent* Component = InActor->GetComponentByClass(USkeletalMeshComponent::StaticClass());
500 Возвращает Component != nullptr
```

<a id="sym-1095513"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu::__anoneeb3844a1702::__anoneeb3844a1902

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 503 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu::__anoneeb3844a1702::__anoneeb3844a1902(AActor* InActor)
```

Лямбда AST · строки 503–531

```
502 Захват лямбды — [Settings]
504 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
505 Объявляет — TSharedPtr< ILevelEditor > LevelEditor = LevelEditorModule.GetFirstLevelEditor();
507 Если (USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(InActor->GetComponentByClass(USkeletalMeshComponent::StaticClass())))
509   Объявляет — TSharedPtr<SWidget> MenuWidget = SNew(SSocketChooserPopup) .SceneComponent(Component) .OnSocketChosen_Lambda([Settings, Component](FName InSocketName) mutable { if (Settings->bShowTrails == false) { Settings->bShowTrails = true; FPropertyChangedEvent ShowTrailEvent(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowTrails))); Settings->PostEditChangeProperty(ShowTrailEvent); } Settings->PinComponent(Component, InSocketName); } );
523   Вызывает FSlateApplication::Get().PushMenu( LevelEditor.ToSharedRef(), FWidgetPath(), MenuWidget.ToSharedRef(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-1095514"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu::__anoneeb3844a1702::__anoneeb3844a1902::__anoneeb3844a1a02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 513 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu::__anoneeb3844a1702::__anoneeb3844a1902::__anoneeb3844a1a02(FName InSocketName)
```

Лямбда AST · строки 513–521

```
512 Захват лямбды — [Settings, Component]
514 Если (Settings->bShowTrails == false)
516   Записывает в Settings->bShowTrails значение true
517   Объявляет — FPropertyChangedEvent ShowTrailEvent(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowTrails)));
518   Вызывает Settings->PostEditChangeProperty(ShowTrailEvent)
520 Вызывает Settings->PinComponent(Component, InSocketName)
```

<a id="sym-1095515"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu::__anoneeb3844a1b02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 536 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu::__anoneeb3844a1b02()
```

Лямбда AST · строки 536–539

```
535 Захват лямбды — [Category]
538 Возвращает EnumHasAnyFlags(Category, ETrailCategory::Transform | ETrailCategory::ControlRig)
```

<a id="sym-1095516"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu::__anoneeb3844a1c02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 556 · function

```
UE::Sequencer::MotionTrailMenu::Private::CreatePinnedSubMenu::__anoneeb3844a1c02()
```

Лямбда AST · строки 556–558

```
555 Захват лямбды — [Settings, Category]
557 Вызывает Settings->DeleteAllPinned(Category)
```

<a id="sym-1095517"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateAdvancedSubMenu

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 582 · function

```
void UE::Sequencer::MotionTrailMenu::Private::CreateAdvancedSubMenu(UToolMenu * InSubMenu,UMotionTrailToolOptions * Settings)
```

AST · строки 582–717

```
584 Объявляет — FToolMenuSection& TrailSettings = InSubMenu->AddSection("TrailSettings", LOCTEXT("TrailSettings", "Trail Settings"));
587 Объявляет — FUIAction Action;
588 Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [Settings]() -> void { Settings->bShowKeys = !Settings->bShowKeys; FPropertyChangedEvent Event(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowKeys))); Settings->PostEditChangeProperty(Event); } )
596 Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bShowKeys ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
603 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "ShowKeys", LOCTEXT("ShowKeys", "Show Keys"), LOCTEXT("ShowKeysTooltip", "Show keys"), FSlateIcon(), Action, EUserInterfaceActionType::Check );
611 Вызывает TrailSettings.AddEntry(Entry)
615 Объявляет — FUIAction Action;
616 Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [Settings]() -> void { Settings->bShowMarks = !Settings->bShowMarks; FPropertyChangedEvent Event(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowMarks))); Settings->PostEditChangeProperty(Event); } )
624 Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bShowMarks ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
631 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "ShowMarks", LOCTEXT("ShowMarks", "Show Marks"), LOCTEXT("ShowMarksTooltip", "Show Marks"), FSlateIcon(), Action, EUserInterfaceActionType::Check );
639 Вызывает TrailSettings.AddEntry(Entry)
642 Объявляет — const FName DoubleProperty("KeySize");
643 Объявляет — const FName Label("Key Size");
644 Вызывает TrailSettings.AddEntry(CreateProperty<double>(Settings, DoubleProperty, Label))
647 Объявляет — const FName DoubleProperty("MarkSize");
648 Объявляет — const FName Label("Mark Size");
649 Вызывает TrailSettings.AddEntry(CreateProperty<double>(Settings, DoubleProperty, Label))
652 Объявляет — const FName DoubleProperty("TrailThickness");
653 Объявляет — const FName Label("Trail Thickness");
654 Вызывает TrailSettings.AddEntry(CreateProperty<double>(Settings, DoubleProperty, Label))
657 Объявляет — FToolMenuSection& ColorSettings = InSubMenu->AddSection("ColorSettings", LOCTEXT("ColorSettings", "Color Settings"));
659 Объявляет — const FName ColorProperty("DefaultColor");
660 Объявляет — const FName Label("Default Color");
661 Объявляет — const FName Tooltip("Color for default style");
662 Вызывает ColorSettings.AddEntry(CreateTrailColor(Settings, ColorProperty, Label, Tooltip))
665 Объявляет — const FName ColorProperty("TimePreColor");
666 Объявляет — const FName Label("Time Previous Color");
667 Объявляет — const FName Tooltip("Color before current time for time style");
668 Вызывает ColorSettings.AddEntry(CreateTrailColor(Settings, ColorProperty, Label, Tooltip))
671 Объявляет — const FName ColorProperty("TimePostColor");
672 Объявляет — const FName Label("Time Post Color");
673 Объявляет — const FName Tooltip("Color after current time for time style");
674 Вызывает ColorSettings.AddEntry(CreateTrailColor(Settings, ColorProperty, Label, Tooltip))
677 Объявляет — const FName ColorProperty("DashPreColor");
678 Объявляет — const FName Label("Dash Previous Color");
679 Объявляет — const FName Tooltip("Previous Color for dash style");
680 Вызывает ColorSettings.AddEntry(CreateTrailColor(Settings, ColorProperty, Label, Tooltip))
683 Объявляет — const FName ColorProperty("DashPostColor");
684 Объявляет — const FName Label("Dash Post Color");
685 Объявляет — const FName Tooltip("Next Color for dash style");
686 Вызывает ColorSettings.AddEntry(CreateTrailColor(Settings, ColorProperty, Label, Tooltip))
689 Объявляет — const FName ColorProperty("KeyColor");
690 Объявляет — const FName Label("Key Color");
691 Объявляет — const FName Tooltip("Color for keys");
692 Вызывает ColorSettings.AddEntry(CreateTrailColor(Settings, ColorProperty, Label, Tooltip))
695 Объявляет — const FName ColorProperty("SelectedKeyColor");
696 Объявляет — const FName Label("Selected Key Color");
697 Объявляет — const FName Tooltip("Color for selected keys");
698 Вызывает ColorSettings.AddEntry(CreateTrailColor(Settings, ColorProperty, Label, Tooltip))
701 Объявляет — const FName ColorProperty("MarkColor");
702 Объявляет — const FName Label("Mark Color");
703 Объявляет — const FName Tooltip("Color for marks");
704 Вызывает ColorSettings.AddEntry(CreateTrailColor(Settings, ColorProperty, Label, Tooltip))
707 Объявляет — const FName ColorProperty("CurrentFrameMarkColor");
708 Объявляет — const FName Label("Current Mark Color");
709 Объявляет — const FName Tooltip("Color for mark at current frame");
710 Вызывает ColorSettings.AddEntry(CreateTrailColor(Settings, ColorProperty, Label, Tooltip))
713 Объявляет — FToolMenuSection& PinSettings = InSubMenu->AddSection("PinSettings", LOCTEXT("PinSettings", "Pin Settings"));
715 Вызывает PinSettings.AddEntry(CreateMaxNumberPinned(Settings))
```

<a id="sym-1095518"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateAdvancedSubMenu::__anoneeb3844a1d02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 590 · function

```
void UE::Sequencer::MotionTrailMenu::Private::CreateAdvancedSubMenu::__anoneeb3844a1d02()
```

Лямбда AST · строки 590–594

```
589 Захват лямбды — [Settings]
591 Записывает в Settings->bShowKeys значение !Settings->bShowKeys
592 Объявляет — FPropertyChangedEvent Event(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowKeys)));
593 Вызывает Settings->PostEditChangeProperty(Event)
```

<a id="sym-1095519"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateAdvancedSubMenu::__anoneeb3844a1e02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 598 · function

```
ECheckBoxState UE::Sequencer::MotionTrailMenu::Private::CreateAdvancedSubMenu::__anoneeb3844a1e02()
```

Лямбда AST · строки 598–600

```
597 Захват лямбды — [Settings]
599 Возвращает Settings->bShowKeys ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1095520"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateAdvancedSubMenu::__anoneeb3844a1f02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 618 · function

```
void UE::Sequencer::MotionTrailMenu::Private::CreateAdvancedSubMenu::__anoneeb3844a1f02()
```

Лямбда AST · строки 618–622

```
617 Захват лямбды — [Settings]
619 Записывает в Settings->bShowMarks значение !Settings->bShowMarks
620 Объявляет — FPropertyChangedEvent Event(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowMarks)));
621 Вызывает Settings->PostEditChangeProperty(Event)
```

<a id="sym-1095521"></a>

## UE::Sequencer::MotionTrailMenu::Private::CreateAdvancedSubMenu::__anoneeb3844a2002

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 626 · function

```
ECheckBoxState UE::Sequencer::MotionTrailMenu::Private::CreateAdvancedSubMenu::__anoneeb3844a2002()
```

Лямбда AST · строки 626–628

```
625 Захват лямбды — [Settings]
627 Возвращает Settings->bShowMarks ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1095522"></a>

## UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 721 · function

```
void UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu(UToolMenu * InMenu,ETrailCategory Category)
```

AST · строки 721–859

```
723 Если (!InMenu)
725   Завершает вызов без значения
728 Объявляет — UMotionTrailToolOptions* Settings = GetMutableDefault<UMotionTrailToolOptions>();
730 Объявляет — FToolMenuSection& PathModeSection = InMenu->AddSection("PathModeSection", LOCTEXT("PathMode", "Path Mode"));
734 Объявляет — FUIAction Action;
735 Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [Settings]() -> void { Settings->MotionTrailRange = EMotionTrailRange::PlaybackRange; FPropertyChangedEvent Event(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, MotionTrailRange))); Settings->PostEditChangeProperty(Event); } )
743 Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return (Settings->MotionTrailRange == EMotionTrailRange::PlaybackRange) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
750 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "PlaybackRange", LOCTEXT("PlaybackRangeLabel", "Playback Range"), LOCTEXT("PlaybackRangeTooltip", "Show full trail along playback range"), FSlateIcon(), Action, EUserInterfaceActionType::RadioButton );
758 Вызывает PathModeSection.AddEntry(Entry)
763 Объявляет — FUIAction Action;
764 Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [Settings]() -> void { Settings->MotionTrailRange = EMotionTrailRange::SelectionRange; FPropertyChangedEvent Event(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, MotionTrailRange))); Settings->PostEditChangeProperty(Event); } )
772 Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return (Settings->MotionTrailRange == EMotionTrailRange::SelectionRange) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
779 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "SelectionRange", LOCTEXT("SelectionRangeLabel", "Selection Range"), LOCTEXT("FullTrailTooltip", "Show trail in the selection range"), FSlateIcon(), Action, EUserInterfaceActionType::RadioButton );
787 Вызывает PathModeSection.AddEntry(Entry)
792 Объявляет — FUIAction Action;
793 Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [Settings]() -> void { Settings->MotionTrailRange = EMotionTrailRange::SpecifiedRange; FPropertyChangedEvent Event(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, MotionTrailRange))); Settings->PostEditChangeProperty(Event); } )
801 Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->MotionTrailRange == EMotionTrailRange::SpecifiedRange ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
808 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "Set Frames", LOCTEXT("SetFramesLabel", "Set Frames"), LOCTEXT("SetframesTooltip", "Specify frame range"), FSlateIcon(), Action, EUserInterfaceActionType::RadioButton );
816 Вызывает PathModeSection.AddEntry(Entry)
818 Вызывает PathModeSection.AddEntry(Private::CreateFramesBefore(Settings))
819 Вызывает PathModeSection.AddEntry(Private::CreateFramesAfter(Settings))
821 Вызывает Private::CreatePinnedSubMenu(InMenu, Settings, Category)
823 Объявляет — FToolMenuSection& PathOptionsMenu = InMenu->AddSection(TEXT("PathOptions"), LOCTEXT("PathOptions", "Path Options"));
826 Объявляет — FUIAction Action;
827 Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [Settings]() -> void { Settings->bShowSelectedTrails = !Settings->bShowSelectedTrails; FPropertyChangedEvent Event(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowSelectedTrails))); Settings->PostEditChangeProperty(Event); } )
835 Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda( [Settings]() -> ECheckBoxState { return Settings->bShowSelectedTrails ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
842 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( "ShowSelectedtrails", LOCTEXT("ShowSelectedtrailsLabel", "Show Trails On Selection"), LOCTEXT("ShowSelectedtrailsLabelTooltip", "Show trails on selected sequencer items."), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton );
850 Вызывает PathOptionsMenu.AddEntry(Entry)
852 Вызывает PathOptionsMenu.AddEntry(Private::CreateTrailStyle(Settings))
854 Вызывает PathOptionsMenu.AddSubMenu(TEXT("Advanced"), LOCTEXT("Advanced", "Advanced"), LOCTEXT("Advanced_tooltip", "Advanced options"), FNewToolMenuDelegate::CreateLambda([Settings](UToolMenu* InSubMenu) { Private::CreateAdvancedSubMenu(InSubMenu, Settings); }))
```

<a id="sym-1095523"></a>

## UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2102

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 737 · function

```
void UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2102()
```

Лямбда AST · строки 737–741

```
736 Захват лямбды — [Settings]
738 Записывает в Settings->MotionTrailRange значение EMotionTrailRange::PlaybackRange
739 Объявляет — FPropertyChangedEvent Event(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, MotionTrailRange)));
740 Вызывает Settings->PostEditChangeProperty(Event)
```

<a id="sym-1095524"></a>

## UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2202

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 745 · function

```
ECheckBoxState UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2202()
```

Лямбда AST · строки 745–747

```
744 Захват лямбды — [Settings]
746 Возвращает (Settings->MotionTrailRange == EMotionTrailRange::PlaybackRange) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1095525"></a>

## UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2302

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 766 · function

```
void UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2302()
```

Лямбда AST · строки 766–770

```
765 Захват лямбды — [Settings]
767 Записывает в Settings->MotionTrailRange значение EMotionTrailRange::SelectionRange
768 Объявляет — FPropertyChangedEvent Event(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, MotionTrailRange)));
769 Вызывает Settings->PostEditChangeProperty(Event)
```

<a id="sym-1095526"></a>

## UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2402

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 774 · function

```
ECheckBoxState UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2402()
```

Лямбда AST · строки 774–776

```
773 Захват лямбды — [Settings]
775 Возвращает (Settings->MotionTrailRange == EMotionTrailRange::SelectionRange) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1095527"></a>

## UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2502

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 795 · function

```
void UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2502()
```

Лямбда AST · строки 795–799

```
794 Захват лямбды — [Settings]
796 Записывает в Settings->MotionTrailRange значение EMotionTrailRange::SpecifiedRange
797 Объявляет — FPropertyChangedEvent Event(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, MotionTrailRange)));
798 Вызывает Settings->PostEditChangeProperty(Event)
```

<a id="sym-1095528"></a>

## UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2602

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 803 · function

```
ECheckBoxState UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2602()
```

Лямбда AST · строки 803–805

```
802 Захват лямбды — [Settings]
804 Возвращает Settings->MotionTrailRange == EMotionTrailRange::SpecifiedRange ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1095529"></a>

## UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2702

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 829 · function

```
void UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2702()
```

Лямбда AST · строки 829–833

```
828 Захват лямбды — [Settings]
830 Записывает в Settings->bShowSelectedTrails значение !Settings->bShowSelectedTrails
831 Объявляет — FPropertyChangedEvent Event(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowSelectedTrails)));
832 Вызывает Settings->PostEditChangeProperty(Event)
```

<a id="sym-1095530"></a>

## UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2802

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 837 · function

```
ECheckBoxState UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2802()
```

Лямбда AST · строки 837–839

```
836 Захват лямбды — [Settings]
838 Возвращает Settings->bShowSelectedTrails ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1095531"></a>

## UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2902

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 856 · function

```
UE::Sequencer::MotionTrailMenu::PopulateMotionTrailMenu::__anoneeb3844a2902(UToolMenu* InSubMenu)
```

Лямбда AST · строки 856–858

```
855 Захват лямбды — [Settings]
857 Вызывает Private::CreateAdvancedSubMenu(InSubMenu, Settings)
```

<a id="sym-1095532"></a>

## UE::Sequencer::MotionTrailMenu::MakeMotionTrailToggleAction

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 861 · function

```
FToolUIAction UE::Sequencer::MotionTrailMenu::MakeMotionTrailToggleAction(ETrailCategory Category)
```

AST · строки 861–941

```
863 Объявляет — UMotionTrailToolOptions* Settings = GetMutableDefault<UMotionTrailToolOptions>();
865 Объявляет — FToolUIAction CheckboxMenuAction;
866 Записывает в CheckboxMenuAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda( [Settings, Category](const FToolMenuContext& Context) -> void { const bool bAltDown = FSlateApplication::Get().GetModifierKeys().IsAltDown(); const bool bControlDown = FSlateApplication::Get().GetModifierKeys().IsControlDown(); const bool bShiftDown = FSlateApplication::Get().GetModifierKeys().IsShiftDown(); const bool bModifierDown = bAltDown || bControlDown || bShiftDown; auto HandleModifier = [Settings, Category, bAltDown, bControlDown, bShiftDown]() { if (bAltDown) { Settings->UnPinSelection(Category); return; } if (bControlDown) { Settings->DeleteAllPinned(Category); Settings->PinSelection(Category); return; } if (bShiftDown) { Settings->PinSelection(Category); return; } }; const bool bCurrentlyVisible = FTrailCategoryRegistry::IsCategoryVisible(Category); if (bCurrentlyVisible && bModifierDown) { HandleModifier(); return; } // Toggle this category's visibility FTrailCategoryRegistry::SetCategoryVisible(Category, !bCurrentlyVisible); // Ensure bShowTrails is on if any category is now visible if (!bCurrentlyVisible) { if (!Settings->bShowTrails) { Settings->bShowTrails = true; FPropertyChangedEvent ShowTrailEvent(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowTrails))); Settings->PostEditChangeProperty(ShowTrailEvent); } if (Settings->GetNumPinned() == 0) { Settings->PinSelection(Category); } else if (bModifierDown) { HandleModifier(); } } else { // If no categories are visible anymore, turn off the toggle if (FTrailCategoryRegistry::GetVisibleCategories() == ETrailCategory::None) { Settings->bShowTrails = false; FPropertyChangedEvent ShowTrailEvent(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowTrails))); Settings->PostEditChangeProperty(ShowTrailEvent); } } } )
933 Записывает в CheckboxMenuAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda( [Category](const FToolMenuContext& Context) -> ECheckBoxState { return FTrailCategoryRegistry::IsCategoryVisible(Category) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
940 Возвращает CheckboxMenuAction
```

<a id="sym-1095533"></a>

## UE::Sequencer::MotionTrailMenu::MakeMotionTrailToggleAction::__anoneeb3844a2a02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 868 · function

```
void UE::Sequencer::MotionTrailMenu::MakeMotionTrailToggleAction::__anoneeb3844a2a02(const FToolMenuContext& Context)
```

Лямбда AST · строки 868–931

```
867 Захват лямбды — [Settings, Category]
869 Объявляет — const bool bAltDown = FSlateApplication::Get().GetModifierKeys().IsAltDown();
870 Объявляет — const bool bControlDown = FSlateApplication::Get().GetModifierKeys().IsControlDown();
871 Объявляет — const bool bShiftDown = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
872 Объявляет — const bool bModifierDown = bAltDown || bControlDown || bShiftDown;
873 Объявляет — auto HandleModifier = [Settings, Category, bAltDown, bControlDown, bShiftDown]() { if (bAltDown) { Settings->UnPinSelection(Category); return; } if (bControlDown) { Settings->DeleteAllPinned(Category); Settings->PinSelection(Category); return; } if (bShiftDown) { Settings->PinSelection(Category); return; } };
892 Объявляет — const bool bCurrentlyVisible = FTrailCategoryRegistry::IsCategoryVisible(Category);
894 Если (bCurrentlyVisible && bModifierDown)
896   Вызывает HandleModifier()
897   Завершает вызов без значения
901 Вызывает FTrailCategoryRegistry::SetCategoryVisible(Category, !bCurrentlyVisible)
904 Если (!bCurrentlyVisible)
906   Если (!Settings->bShowTrails)
908     Записывает в Settings->bShowTrails значение true
909     Объявляет — FPropertyChangedEvent ShowTrailEvent(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowTrails)));
910     Вызывает Settings->PostEditChangeProperty(ShowTrailEvent)
912   Если (Settings->GetNumPinned() == 0)
914     Вызывает Settings->PinSelection(Category)
916   Иначе
916     Если (bModifierDown)
918       Вызывает HandleModifier()
921 Иначе
924   Если (FTrailCategoryRegistry::GetVisibleCategories() == ETrailCategory::None)
926     Записывает в Settings->bShowTrails значение false
927     Объявляет — FPropertyChangedEvent ShowTrailEvent(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, bShowTrails)));
928     Вызывает Settings->PostEditChangeProperty(ShowTrailEvent)
```

<a id="sym-1095534"></a>

## UE::Sequencer::MotionTrailMenu::MakeMotionTrailToggleAction::__anoneeb3844a2a02::__anoneeb3844a2b02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 873 · function

```
UE::Sequencer::MotionTrailMenu::MakeMotionTrailToggleAction::__anoneeb3844a2a02::__anoneeb3844a2b02()
```

Лямбда AST · строки 873–890

```
873 Захват лямбды — [Settings, Category, bAltDown, bControlDown, bShiftDown]
874 Если (bAltDown)
876   Вызывает Settings->UnPinSelection(Category)
877   Завершает вызов без значения
879 Если (bControlDown)
881   Вызывает Settings->DeleteAllPinned(Category)
882   Вызывает Settings->PinSelection(Category)
883   Завершает вызов без значения
885 Если (bShiftDown)
887   Вызывает Settings->PinSelection(Category)
888   Завершает вызов без значения
```

<a id="sym-1095535"></a>

## UE::Sequencer::MotionTrailMenu::MakeMotionTrailToggleAction::__anoneeb3844a2c02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 935 · function

```
ECheckBoxState UE::Sequencer::MotionTrailMenu::MakeMotionTrailToggleAction::__anoneeb3844a2c02(const FToolMenuContext& Context)
```

Лямбда AST · строки 935–937

```
934 Захват лямбды — [Category]
936 Возвращает FTrailCategoryRegistry::IsCategoryVisible(Category) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1095536"></a>

## UE::Sequencer::MotionTrailMenu::RegisterMotionPathsToolbarEntry

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 943 · function

```
void UE::Sequencer::MotionTrailMenu::RegisterMotionPathsToolbarEntry(const FName & InMenuName,const FName & OwnerName,const FName & EntryName,const FText & Label,const FText & Tooltip,ETrailCategory Category)
```

AST · строки 943–979

```
951 Объявляет — FToolMenuOwnerScoped ScopeOwner(OwnerName);
953 Объявляет — UToolMenu* const Menu = UToolMenus::Get()->ExtendMenu(InMenuName);
954 Объявляет — FToolMenuSection& PreviewToolsSection = Menu->FindOrAddSection( "PreviewTools", LOCTEXT("PreviewToolsLabel", "Preview Tools"));
957 Объявляет — FNewToolMenuDelegate MakeMenuDelegate = FNewToolMenuDelegate::CreateLambda( [Category](UToolMenu* Submenu) { PopulateMotionTrailMenu(Submenu, Category); } );
964 Объявляет — FToolUIAction CheckboxMenuAction = MakeMotionTrailToggleAction(Category);
966 Объявляет — FToolMenuEntry MotionPathsSubmenu = FToolMenuEntry::InitSubMenu( EntryName, Label, Tooltip, MakeMenuDelegate, CheckboxMenuAction, EUserInterfaceActionType::ToggleButton, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Tracks.Animation") );
976 Вызывает MotionPathsSubmenu.SetShowInToolbarTopLevel(true)
978 Вызывает PreviewToolsSection.AddEntry(MotionPathsSubmenu)
```

<a id="sym-1095537"></a>

## UE::Sequencer::MotionTrailMenu::RegisterMotionPathsToolbarEntry::__anoneeb3844a2d02

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 959 · function

```
UE::Sequencer::MotionTrailMenu::RegisterMotionPathsToolbarEntry::__anoneeb3844a2d02(UToolMenu* Submenu)
```

Лямбда AST · строки 959–961

```
958 Захват лямбды — [Category]
960 Вызывает PopulateMotionTrailMenu(Submenu, Category)
```

<a id="sym-1095538"></a>

## UE::Sequencer::MotionTrailMenu::UnregisterMotionPathsToolbarEntry

Source/Editor/Sequencer/Private/Tools/MotionTrailMenuHelpers.cpp, строка 981 · function

```
void UE::Sequencer::MotionTrailMenu::UnregisterMotionPathsToolbarEntry(const FName & OwnerName)
```

AST · строки 981–984

```
983 Вызывает UToolMenus::Get()->UnregisterOwnerByName(OwnerName)
```

<a id="sym-1095539"></a>

## SMotionTrailOptions::Construct

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 23 · function

```
void SMotionTrailOptions::Construct(const FArguments & InArgs)
```

AST · строки 23–58

```
25 Объявляет — UMotionTrailToolOptions* Settings = GetMutableDefault<UMotionTrailToolOptions>();
26 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
28 Объявляет — FDetailsViewArgs DetailsViewArgs;
29 Записывает в DetailsViewArgs.bShowOptions значение false
30 Записывает в DetailsViewArgs.bAllowSearch значение false
31 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
32 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
33 Записывает в DetailsViewArgs.bLockable значение false
34 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
35 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
36 Записывает в DetailsViewArgs.ViewIdentifier значение "MotionTrailOptions"
38 Записывает в DetailsView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
39 Вызывает DetailsView->SetObject(Settings)
41 Операция — ChildSlot [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .HAlign(HAlign_Fill) [ DetailsView.ToSharedRef() ] ] ]
```

<a id="sym-1095540"></a>

## UMotionTrailToolOptions::GetNumPinned

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 60 · function

```
int32 UMotionTrailToolOptions::GetNumPinned() const
```

Возвращает результат PinnedTrails.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает PinnedTrails.Num()
```

<a id="sym-1095541"></a>

## UMotionTrailToolOptions::GetPinnedTrail

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 65 · function

```
UMotionTrailToolOptions::FPinnedTrail * UMotionTrailToolOptions::GetPinnedTrail(int32 Index)
```

AST · строки 65–72

```
67 Если (Index >= 0 && Index < PinnedTrails.Num())
69   Возвращает &(PinnedTrails[Index])
71 Возвращает nullptr
```

<a id="sym-1095542"></a>

## UMotionTrailToolOptions::ResetPinnedItems

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 74 · function

```
void UMotionTrailToolOptions::ResetPinnedItems()
```

Передаёт управление PinnedTrails.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает PinnedTrails.Reset()
```

<a id="sym-1095543"></a>

## UMotionTrailToolOptions::AddPinned

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 79 · function

```
void UMotionTrailToolOptions::AddPinned(const FPinnedTrail & InPinnedTrail)
```

AST · строки 79–92

```
81 Если (PinnedTrails.Num() >= MaxNumberPinned)
83   Вызывает UE_LOGF(LogTemp, Warning, "MotionTrails: Cannot Pin trail %ls Max number reached. Please delete pinned trail if you want to add this one.", *InPinnedTrail.TrailName.ToString())
84   Завершает вызов без значения
86 Если (UMotionTrailToolOptions::FPinnedTrail* Trail = PinnedTrails.FindByKey(InPinnedTrail.TrailGuid))
88   Завершает вызов без значения
90 Вызывает PinnedTrails.Add(InPinnedTrail)
91 Вызывает OnAddPinned.Broadcast(InPinnedTrail.TrailGuid)
```

<a id="sym-1095544"></a>

## UMotionTrailToolOptions::GetIndexFromGuid

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 94 · function

```
int32 UMotionTrailToolOptions::GetIndexFromGuid(FGuid InGuid) const
```

Возвращает результат PinnedTrails.IndexOfByKey с аргументами InGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает PinnedTrails.IndexOfByKey(InGuid)
```

<a id="sym-1095545"></a>

## UMotionTrailToolOptions::PinSelection

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 99 · function

```
void UMotionTrailToolOptions::PinSelection(ETrailCategory Category) const
```

Передаёт управление OnPinSelection.Broadcast с аргументами Category. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает OnPinSelection.Broadcast(Category)
```

<a id="sym-1095546"></a>

## UMotionTrailToolOptions::UnPinSelection

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 104 · function

```
void UMotionTrailToolOptions::UnPinSelection(ETrailCategory Category)
```

Передаёт управление OnUnPinSelection.Broadcast с аргументами Category. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает OnUnPinSelection.Broadcast(Category)
```

<a id="sym-1095547"></a>

## UMotionTrailToolOptions::PinComponent

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 109 · function

```
void UMotionTrailToolOptions::PinComponent(USceneComponent * InSceneComponent,const FName & InSocketName) const
```

Передаёт управление OnPinComponent.Broadcast с аргументами InSceneComponent, InSocketName. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает OnPinComponent.Broadcast(InSceneComponent, InSocketName)
```

<a id="sym-1095548"></a>

## UMotionTrailToolOptions::DeletePinned

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 114 · function

```
void UMotionTrailToolOptions::DeletePinned(int32 Index)
```

AST · строки 114–122

```
116 Если (Index >= 0 && Index < PinnedTrails.Num())
118   Объявляет — FGuid Guid = PinnedTrails[Index].TrailGuid;
119   Вызывает PinnedTrails.RemoveAt(Index)
120   Вызывает OnDeletePinned.Broadcast(Guid)
```

<a id="sym-1095549"></a>

## UMotionTrailToolOptions::DeleteAllPinned

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 124 · function

```
void UMotionTrailToolOptions::DeleteAllPinned(ETrailCategory Category)
```

AST · строки 124–143

```
126 Если (Category == ETrailCategory::All)
128   Вызывает PinnedTrails.SetNum(0)
130 Иначе
132   Цикл — for (int32 Index = PinnedTrails.Num() - 1; Index >= 0; --Index)
134     Если (EnumHasAnyFlags(PinnedTrails[Index].Category, Category))
136       Объявляет — FGuid Guid = PinnedTrails[Index].TrailGuid;
137       Вызывает PinnedTrails.RemoveAt(Index)
138       Вызывает OnDeletePinned.Broadcast(Guid)
142 Вызывает OnDeleteAllPinned.Broadcast(Category)
```

<a id="sym-1095550"></a>

## UMotionTrailToolOptions::PutPinnnedInSpace

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 145 · function

```
void UMotionTrailToolOptions::PutPinnnedInSpace(int32 Index,AActor * InActor,const FName & InComponentName)
```

AST · строки 145–160

```
147 Если (Index >= 0 && Index < PinnedTrails.Num())
149   Объявляет — FGuid Guid = PinnedTrails[Index].TrailGuid;
150   Если (InActor)
152     Записывает в PinnedTrails[Index].SpaceName значение FText::FromString(InActor->GetActorLabel())
154   Иначе
156     Вызывает PinnedTrails[Index].SpaceName.Reset()
158   Вызывает OnPutPinnedInSpace.Broadcast(Guid,InActor,InComponentName)
```

<a id="sym-1095551"></a>

## UMotionTrailToolOptions::SetLinearColor

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 162 · function

```
void UMotionTrailToolOptions::SetLinearColor(int32 Index,const FLinearColor & Color)
```

AST · строки 162–169

```
164 Если (Index >= 0 && Index < PinnedTrails.Num())
166   Записывает в PinnedTrails[Index].TrailColor значение Color
167   Вызывает OnSetLinearColor.Broadcast(PinnedTrails[Index].TrailGuid, Color)
```

<a id="sym-1095552"></a>

## UMotionTrailToolOptions::SetHasOffset

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 171 · function

```
void UMotionTrailToolOptions::SetHasOffset(int32 Index,bool bHasOffset)
```

AST · строки 171–178

```
173 Если (Index >= 0 && Index < PinnedTrails.Num())
175   Записывает в PinnedTrails[Index].bHasOffset значение bHasOffset
176   Вызывает OnSetHasOffset.Broadcast(PinnedTrails[Index].TrailGuid, bHasOffset)
```

<a id="sym-1095553"></a>

## UMotionTrailToolOptions::GetTrailStyles

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 181 · function

```
TArray<TPair<FText,FText>> & UMotionTrailToolOptions::GetTrailStyles()
```

Границы Ctags · строки 181–204

```
183 Если (TrailStylesText.Num() == 0)
185   Объявляет — TPair<FText, FText> TextToAdd;
186   Записывает в TextToAdd.Key значение (LOCTEXT("Default", "Default"))
187   Записывает в TextToAdd.Value значение (LOCTEXT("DefaultTooltip", "Use specified single trail color"))
188   Вызывает TrailStylesText.Add(TextToAdd)
190   Записывает в TextToAdd.Key значение (LOCTEXT("Dashed", "Dashed"))
191   Записывает в TextToAdd.Value значение (LOCTEXT("DashedTooltip", "Alternate color every other frame"))
192   Вызывает TrailStylesText.Add(TextToAdd)
194   Записывает в TextToAdd.Key значение (LOCTEXT("Time", "Time"))
195   Записывает в TextToAdd.Value значение (LOCTEXT("TimeTooltip", "Alternate color before and after current Sequencer time"))
196   Вызывает TrailStylesText.Add(TextToAdd)
198   Записывает в TextToAdd.Key значение (LOCTEXT("HeatMap", "Heat Map"))
199   Записывает в TextToAdd.Value значение (LOCTEXT("HeatMapTooltip", "Color shows speed from fast(Red) to slow(Blue)"))
200   Вызывает TrailStylesText.Add(TextToAdd)
203 Возвращает TrailStylesText
```

<a id="sym-1095554"></a>

## UMotionTrailToolOptions::SetTrailStyle

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 206 · function

```
void UMotionTrailToolOptions::SetTrailStyle(int32 Index)
```

AST · строки 206–214

```
208 Если (Index >= 0 && Index < 4)
210   Записывает в TrailStyle значение (EMotionTrailTrailStyle)(uint8)(Index)
211   Объявляет — FPropertyChangedEvent Event(UMotionTrailToolOptions::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMotionTrailToolOptions, TrailStyle)));
212   Вызывает PostEditChangeProperty(Event)
```

<a id="sym-1095555"></a>

## UMotionTrailToolOptions::GetTrailStyleIndex

Source/Editor/Sequencer/Private/Tools/SMotionTrailOptions.cpp, строка 216 · function

```
int32 UMotionTrailToolOptions::GetTrailStyleIndex() const
```

AST · строки 216–219

```
218 Возвращает (int32)TrailStyle
```

<a id="sym-1095556"></a>

## FSequencerEditTool::FSequencerEditTool

Source/Editor/Sequencer/Private/Tools/SequencerEditTool.h, строка 22 · function

```
FSequencerEditTool::FSequencerEditTool(FSequencer & InSequencer)
```

AST · строки 22–24

```
23 Инициализирует — : Sequencer(InSequencer)
24 Пустое тело функции.
```

<a id="sym-1095557"></a>

## FSequencerEditTool::~FSequencerEditTool

Source/Editor/Sequencer/Private/Tools/SequencerEditTool.h, строка 27 · prototype

```
FSequencerEditTool::~FSequencerEditTool()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1095558"></a>

## FSequencerEditTool::OnMouseButtonDown

Source/Editor/Sequencer/Private/Tools/SequencerEditTool.h, строка 33 · function

```
FReply FSequencerEditTool::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FReply::Unhandled()
```

<a id="sym-1095559"></a>

## FSequencerEditTool::OnMouseButtonUp

Source/Editor/Sequencer/Private/Tools/SequencerEditTool.h, строка 38 · function

```
FReply FSequencerEditTool::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FReply::Unhandled()
```

<a id="sym-1095560"></a>

## FSequencerEditTool::OnMouseButtonDoubleClick

Source/Editor/Sequencer/Private/Tools/SequencerEditTool.h, строка 43 · function

```
FReply FSequencerEditTool::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FReply::Unhandled()
```

<a id="sym-1095561"></a>

## FSequencerEditTool::OnMouseMove

Source/Editor/Sequencer/Private/Tools/SequencerEditTool.h, строка 48 · function

```
FReply FSequencerEditTool::OnMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FReply::Unhandled()
```

<a id="sym-1095562"></a>

## FSequencerEditTool::OnMouseWheel

Source/Editor/Sequencer/Private/Tools/SequencerEditTool.h, строка 53 · function

```
FReply FSequencerEditTool::OnMouseWheel(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FReply::Unhandled()
```

<a id="sym-1095563"></a>

## FSequencerEditTool::OnMouseCaptureLost

Source/Editor/Sequencer/Private/Tools/SequencerEditTool.h, строка 58 · function

```
void FSequencerEditTool::OnMouseCaptureLost()
```

AST · строки 58–61

```
59 Пустое тело функции.
```

<a id="sym-1095564"></a>

## FSequencerEditTool::OnMouseEnter

Source/Editor/Sequencer/Private/Tools/SequencerEditTool.h, строка 63 · function

```
void FSequencerEditTool::OnMouseEnter(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 63–66

```
64 Пустое тело функции.
```

<a id="sym-1095565"></a>

## FSequencerEditTool::OnMouseLeave

Source/Editor/Sequencer/Private/Tools/SequencerEditTool.h, строка 68 · function

```
void FSequencerEditTool::OnMouseLeave(SWidget & OwnerWidget,const FPointerEvent & MouseEvent)
```

AST · строки 68–71

```
69 Пустое тело функции.
```

<a id="sym-1095566"></a>

## FSequencerEditTool::OnPaint

Source/Editor/Sequencer/Private/Tools/SequencerEditTool.h, строка 73 · function

```
int32 FSequencerEditTool::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 73–76

```
75 Возвращает LayerId
```

<a id="sym-1095567"></a>

## FSequencerEditTool::OnCursorQuery

Source/Editor/Sequencer/Private/Tools/SequencerEditTool.h, строка 78 · function

```
FCursorReply FSequencerEditTool::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат FCursorReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1095568"></a>

## FSequencerEditTool::GetSequencer

Source/Editor/Sequencer/Private/Tools/SequencerEditTool.h, строка 83 · function

```
ISequencer & FSequencerEditTool::GetSequencer() const
```

Границы Ctags · строки 83–86

```
85 Возвращает Sequencer
```

<a id="sym-1095569"></a>

## UE::Sequencer::FDelayedDrag_Hotspot::FDelayedDrag_Hotspot

Source/Editor/Sequencer/Private/Tools/SequencerEditTool.h, строка 101 · function

```
UE::Sequencer::FDelayedDrag_Hotspot::FDelayedDrag_Hotspot(FVector2D InInitialPosition,FKey InApplicableKey,TSharedPtr<ITrackAreaHotspot> InHotspot)
```

AST · строки 101–106

```
102 Инициализирует — : FDelayedDrag(InInitialPosition, InApplicableKey) , Hotspot(MoveTemp(InHotspot))
105 Вызывает SetTriggerScaleFactor(0.1f)
```

<a id="sym-1095570"></a>

## FSequencerEditTool_Movement::GetEventTrackArea

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 30 · function

```
UE::Sequencer::STrackAreaView & FSequencerEditTool_Movement::GetEventTrackArea(SWidget & OwnerWidget)
```

Границы Ctags · строки 30–33

```
32 Возвращает static_cast<UE::Sequencer::STrackAreaView&>(OwnerWidget)
```

<a id="sym-1095571"></a>

## FSequencerEditTool_Movement::FSequencerEditTool_Movement

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 36 · function

```
FSequencerEditTool_Movement::FSequencerEditTool_Movement(FSequencer & InSequencer,UE::Sequencer::STrackAreaView & InTrackArea)
```

AST · строки 36–40

```
37 Инициализирует — : FSequencerEditTool(InSequencer) , TrackArea(InTrackArea) , CursorDecorator(nullptr)
40 Пустое тело функции.
```

<a id="sym-1095572"></a>

## FSequencerEditTool_Movement::OnMouseButtonDown

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 43 · function

```
FReply FSequencerEditTool_Movement::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 43–89

```
45 Объявляет — using namespace UE::Sequencer;
47 Объявляет — TSharedRef<SSequencer> SequencerWidget = Sequencer.GetUnderlyingSequencerWidget();
49 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackAreaViewModel = TrackArea.GetViewModel();
50 Объявляет — TSharedPtr<ITrackAreaHotspot> Hotspot = TrackAreaViewModel->GetHotspot();
52 Вызывает DelayedDrag.Reset()
54 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton || MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
56   Записывает в WeakDragTrackArea значение StaticCastSharedRef<STrackAreaView>(OwnerWidget.AsShared())
58   Объявляет — const FVirtualTrackArea VirtualTrackArea = SequencerWidget->GetVirtualTrackArea(&GetEventTrackArea(OwnerWidget));
60   Записывает в DelayedDrag значение FDelayedDrag_Hotspot(VirtualTrackArea.CachedTrackAreaGeometry().AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()), MouseEvent.GetEffectingButton(), Hotspot)
62   Объявляет — USequencerSettings* Settings = Sequencer.GetSequencerSettings();
64   Объявляет — const bool bSnapPlayTimeToPressedKey = (Settings->GetIsSnapEnabled() && Settings->GetSnapPlayTimeToPressedKey()) || (MouseEvent.IsShiftDown() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton);
67   Если (bSnapPlayTimeToPressedKey)
69     Если (TSharedPtr<FKeyHotspot> KeyHotspot = HotspotCast<FKeyHotspot>(DelayedDrag->Hotspot))
71       Объявляет — TOptional<FFrameNumber> Time = KeyHotspot->GetTime();
72       Объявляет — TOptional<ETimeDomain> Domain = KeyHotspot->GetDomain();
73       Если (Time && Domain)
75         Объявляет — FTimeDomainOverride DomainOverride = Sequencer.OverrideTimeDomain(Domain.GetValue());
76         Вызывает Sequencer.SetLocalTime(Time.GetValue())
81   Вызывает UpdateCursorDecorator(MyGeometry, MouseEvent)
83   Возвращает FReply::Handled().PreventThrottling()
86 Вызывает UpdateCursorDecorator(MyGeometry, MouseEvent)
88 Возвращает FReply::Unhandled()
```

<a id="sym-1095573"></a>

## FSequencerEditTool_Movement::OnMouseMove

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 92 · function

```
FReply FSequencerEditTool_Movement::OnMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 92–138

```
94 Объявляет — using namespace UE::Sequencer;
96 Если (DelayedDrag.IsSet())
98   Объявляет — TSharedRef<SSequencer> SequencerWidget = Sequencer.GetUnderlyingSequencerWidget();
99   Объявляет — const FVirtualTrackArea VirtualTrackArea = SequencerWidget->GetVirtualTrackArea(&GetEventTrackArea(OwnerWidget));
101   Объявляет — FReply Reply = FReply::Handled();
103   Если (DelayedDrag->IsDragging())
106     Если (DragOperation.IsValid())
108       Записывает в DragPosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
110       Объявляет — double CurrentTime = VirtualTrackArea.PixelToSeconds(DragPosition.X);
111       Вызывает Sequencer.UpdateAutoScroll(CurrentTime)
113       Вызывает DragOperation->OnDrag(MouseEvent, FVector2D(DragPosition), VirtualTrackArea)
117   Иначе
117     Если (DelayedDrag->AttemptDragStart(MouseEvent))
119       Записывает в DragOperation значение CreateDrag(MouseEvent)
121       Если (DragOperation.IsValid())
123         Вызывает DragOperation->OnBeginDrag(MouseEvent, DelayedDrag->GetInitialPosition(), VirtualTrackArea)
126         Вызывает Reply.CaptureMouse(OwnerWidget.AsShared())
130   Вызывает UpdateCursorDecorator(MyGeometry, MouseEvent)
132   Возвращает Reply
135 Вызывает UpdateCursorDecorator(MyGeometry, MouseEvent)
137 Возвращает FReply::Unhandled()
```

<a id="sym-1095574"></a>

## FSequencerEditTool_Movement::GetHotspotTime

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 140 · function

```
bool FSequencerEditTool_Movement::GetHotspotTime(FFrameTime & HotspotTime) const
```

AST · строки 140–152

```
142 Если (DelayedDrag->Hotspot.IsValid())
144   Объявляет — TOptional<FFrameNumber> OptionalHotspotTime = DelayedDrag->Hotspot->GetTime();
145   Если (OptionalHotspotTime.IsSet())
147     Записывает в HotspotTime значение OptionalHotspotTime.GetValue()
148     Возвращает true
151 Возвращает false
```

<a id="sym-1095575"></a>

## FSequencerEditTool_Movement::GetHotspotOffsetTime

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 154 · function

```
FFrameTime FSequencerEditTool_Movement::GetHotspotOffsetTime(FFrameTime CurrentTime) const
```

AST · строки 154–166

```
157 Если (DelayedDrag->Hotspot.IsValid() && FSlateApplication::Get().GetModifierKeys().IsShiftDown())
159   Объявляет — TOptional<FFrameTime> OptionalOffsetTime = DelayedDrag->Hotspot->GetOffsetTime();
160   Если (OptionalOffsetTime.IsSet())
162     Возвращает OptionalOffsetTime.GetValue()
165 Возвращает CurrentTime - OriginalHotspotTime
```

<a id="sym-1095576"></a>

## FSequencerEditTool_Movement::CreateDrag

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 168 · function

```
TSharedPtr<UE::Sequencer::ISequencerEditToolDragOperation> FSequencerEditTool_Movement::CreateDrag(const FPointerEvent & MouseEvent)
```

AST · строки 168–307

```
170 Объявляет — using namespace UE::Sequencer;
172 Объявляет — FSequencerSelection& Selection = *Sequencer.GetViewModel()->GetSelection();
173 Объявляет — FSelectionEventSuppressor SuppressEvents = Selection.SuppressEvents();
175 Объявляет — const TSharedRef<SSequencer> SequencerWidget = Sequencer.GetUnderlyingSequencerWidget();
177 Вызывает GetHotspotTime(OriginalHotspotTime)
179 Если (DelayedDrag->Hotspot.IsValid())
182   Объявляет — TSharedPtr<ISequencerEditToolDragOperation> HotspotDrag = DelayedDrag->Hotspot->InitiateDrag(MouseEvent);
183   Если (HotspotDrag.IsValid())
185     Возвращает HotspotDrag
189   Объявляет — const bool bModelsSelected = Selection.TrackArea.Num() > 0;
190   Объявляет — const bool bKeySelected = Selection.KeySelection.Num() > 0;
193   Объявляет — const bool bIsDuplicateEvent = MouseEvent.IsAltDown() || (!MouseEvent.GetModifierKeys().AnyModifiersDown() && MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton);
197   Объявляет — FSectionHotspotBase* SectionHotspot = DelayedDrag->Hotspot->CastThis<FSectionHotspotBase>();
198   Объявляет — FKeyHotspot* KeyHotspot = DelayedDrag->Hotspot->CastThis<FKeyHotspot>();
202   Если (bModelsSelected && bKeySelected && !bIsDuplicateEvent)
204     Возвращает MakeShareable(new FMoveKeysAndSections(Sequencer, ESequencerMoveOperationType::MoveKeys | ESequencerMoveOperationType::MoveSections))
206   Иначе
206     Если (bIsDuplicateEvent)
208       Если (KeyHotspot)
210         Объявляет — const TSet<FSequencerSelectedKey>& HoveredKeys = KeyHotspot->Keys;
212         Объявляет — bool bUniqueDrag = false;
213         Перебор — for (const FSequencerSelectedKey& Key : HoveredKeys)
216           Если (!Selection.KeySelection.IsSelected(Key.KeyHandle))
218             Записывает в bUniqueDrag значение true
220         Операция — ;
222         Если (bUniqueDrag)
224           Вызывает Selection.KeySelection.Empty()
225           Вызывает Selection.TrackArea.Empty()
226           Перебор — for (const FSequencerSelectedKey& Key : HoveredKeys)
228             Вызывает Selection.KeySelection.Select(Key.WeakChannel.Pin(), Key.KeyHandle)
232       Иначе
232         Если (SectionHotspot)
234           Если (!Selection.TrackArea.IsSelected(SectionHotspot->WeakSectionModel.Pin()))
236             Вызывает Selection.KeySelection.Empty()
237             Вызывает Selection.TrackArea.Empty()
238             Вызывает Selection.TrackArea.Select(SectionHotspot->WeakSectionModel.Pin())
242       Возвращает MakeShareable(new FDuplicateKeysAndSections(Sequencer, ESequencerMoveOperationType::MoveKeys | ESequencerMoveOperationType::MoveSections))
246   Если (SectionHotspot)
248     Если (!Selection.TrackArea.IsSelected(SectionHotspot->WeakSectionModel.Pin()))
250       Вызывает Selection.KeySelection.Empty()
251       Вызывает Selection.TrackArea.Empty()
252       Вызывает Selection.TrackArea.Select(SectionHotspot->WeakSectionModel.Pin())
255     Если (MouseEvent.IsShiftDown())
257       Объявляет — const bool bDraggingByEnd = false;
258       Объявляет — const bool bIsSlipping = true;
259       Возвращает MakeShareable( new FResizeSection( Sequencer, bDraggingByEnd, bIsSlipping ) )
261     Иначе
263       Возвращает MakeShareable( new FMoveKeysAndSections( Sequencer, ESequencerMoveOperationType::MoveSections) )
267   Иначе
267     Если (KeyHotspot)
269       Объявляет — const TSet<FSequencerSelectedKey>& HoveredKeys = KeyHotspot->Keys;
271       Объявляет — bool bUniqueDrag = false;
272       Перебор — for (const FSequencerSelectedKey& Key : HoveredKeys)
275         Если (!Selection.KeySelection.IsSelected(Key.KeyHandle))
277           Записывает в bUniqueDrag значение true
278           Выходит из ближайшего цикла или switch — break;
280       Операция — ;
282       Если (bUniqueDrag)
284         Вызывает Selection.KeySelection.Empty()
285         Вызывает Selection.TrackArea.Empty()
286         Перебор — for (const FSequencerSelectedKey& Key : HoveredKeys)
288           Вызывает Selection.KeySelection.Select(Key.WeakChannel.Pin(), Key.KeyHandle)
292       Объявляет — TSet<TWeakObjectPtr<UMovieSceneSection>> NoSections;
293       Возвращает MakeShareable( new FMoveKeysAndSections( Sequencer, ESequencerMoveOperationType::MoveKeys) )
297 Иначе
297   Если (Selection.TrackArea.Num())
299     Возвращает MakeShareable( new FMoveKeysAndSections( Sequencer, ESequencerMoveOperationType::MoveSections ) )
301   Иначе
301     Если (Selection.KeySelection.Num())
303       Возвращает MakeShareable( new FMoveKeysAndSections( Sequencer, ESequencerMoveOperationType::MoveKeys) )
306 Возвращает nullptr
```

<a id="sym-1095577"></a>

## FSequencerEditTool_Movement::OnMouseButtonUp

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 310 · function

```
FReply FSequencerEditTool_Movement::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 310–384

```
312 Объявляет — using namespace UE::Sequencer;
314 Вызывает DelayedDrag.Reset()
316 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackAreaViewModel = TrackArea.GetViewModel();
318 Если (DragOperation.IsValid())
320   Объявляет — TSharedRef<SSequencer> SequencerWidget = Sequencer.GetUnderlyingSequencerWidget();
322   Вызывает DragOperation->OnEndDrag(MouseEvent, MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()), SequencerWidget->GetVirtualTrackArea(&GetEventTrackArea(OwnerWidget)))
323   Записывает в DragOperation значение nullptr
325   Объявляет — const bool bIsDuplicateEvent = MouseEvent.IsAltDown() || (!MouseEvent.GetModifierKeys().AnyModifiersDown() && MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton);
329   Если (bIsDuplicateEvent)
331     Вызывает GEditor->EndTransaction()
334   Вызывает Sequencer.StopAutoscroll()
337   Возвращает FReply::Handled().ReleaseMouseCapture()
340 Вызывает SequencerHelpers::PerformDefaultSelection(Sequencer, MouseEvent)
342 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && !Sequencer.IsReadOnly())
344   Объявляет — TSharedPtr<SWidget> MenuContent = SequencerHelpers::SummonContextMenu( Sequencer, MyGeometry, MouseEvent );
345   Если (MenuContent.IsValid())
347     Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
349     Объявляет — TSharedPtr<IMenu> Menu = FSlateApplication::Get().PushMenu( OwnerWidget.AsShared(), WidgetPath, MenuContent.ToSharedRef(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) );
358     Вызывает TrackAreaViewModel->LockHotspot(true)
362     Объявляет — TSharedPtr<ITrackAreaHotspot> ExistingHotspot = TrackAreaViewModel->GetHotspot();
363     Вызывает Menu->GetOnMenuDismissed().AddLambda( [TrackAreaViewModel, ExistingHotspot](TSharedRef<IMenu>) { TrackAreaViewModel->LockHotspot(false); if (TrackAreaViewModel->GetHotspot() == ExistingHotspot) { TrackAreaViewModel->SetHotspot(nullptr); } } )
375     Вызывает UpdateCursorDecorator(MyGeometry, MouseEvent)
377     Возвращает FReply::Handled().SetUserFocus(MenuContent.ToSharedRef(), EFocusCause::SetDirectly).ReleaseMouseCapture()
381 Вызывает UpdateCursorDecorator(MyGeometry, MouseEvent)
383 Возвращает FReply::Handled()
```

<a id="sym-1095578"></a>

## FSequencerEditTool_Movement::OnMouseButtonUp::__anon7a9e3e490102

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 365 · function

```
FSequencerEditTool_Movement::OnMouseButtonUp::__anon7a9e3e490102(TSharedRef<IMenu>)
```

Лямбда AST · строки 365–371

```
364 Захват лямбды — [TrackAreaViewModel, ExistingHotspot]
366 Вызывает TrackAreaViewModel->LockHotspot(false)
367 Если (TrackAreaViewModel->GetHotspot() == ExistingHotspot)
369   Вызывает TrackAreaViewModel->SetHotspot(nullptr)
```

<a id="sym-1095579"></a>

## FSequencerEditTool_Movement::OnMouseCaptureLost

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 387 · function

```
void FSequencerEditTool_Movement::OnMouseCaptureLost()
```

AST · строки 387–396

```
390 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([this]() { DelayedDrag.Reset(); DragOperation = nullptr; CursorDecorator = nullptr; })
```

<a id="sym-1095580"></a>

## FSequencerEditTool_Movement::OnMouseCaptureLost::__anon7a9e3e490202

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 391 · function

```
FSequencerEditTool_Movement::OnMouseCaptureLost::__anon7a9e3e490202()
```

Лямбда AST · строки 391–395

```
390 Захват лямбды — [this]
392 Вызывает DelayedDrag.Reset()
393 Записывает в DragOperation значение nullptr
394 Записывает в CursorDecorator значение nullptr
```

<a id="sym-1095581"></a>

## FSequencerEditTool_Movement::OnPaint

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 399 · function

```
int32 FSequencerEditTool_Movement::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 399–546

```
401 Объявляет — using namespace UE::Sequencer;
409 Объявляет — const TSharedPtr<STrackAreaView> DragTrackArea = WeakDragTrackArea.Pin();
410 Объявляет — const STrackAreaView& OwnerTrackArea = DragTrackArea.IsValid() ? *DragTrackArea : TrackArea;
411 Объявляет — const FVector2D PaintOrigin = AllottedGeometry.GetAccumulatedLayoutTransform().GetTranslation();
412 Объявляет — const FVector2D OwnerOrigin = OwnerTrackArea.GetPaintSpaceGeometry().GetAccumulatedLayoutTransform().GetTranslation();
413 Объявляет — const bool bIsOwnerArea = PaintOrigin.Equals(OwnerOrigin);
416 Если (bIsOwnerArea && DragOperation.IsValid())
418   Записывает в LayerId значение DragOperation->OnPaint(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
421 Если (bIsOwnerArea && CursorDecorator)
423   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(CursorDecorator->ImageSize, FSlateLayoutTransform(DragPosition + FVector2f(5.f, -25.f))), CursorDecorator )
431 Если (DelayedDrag.IsSet() && DelayedDrag->IsDragging())
433   Объявляет — const TSharedPtr<ITrackAreaHotspot>& Hotspot = DelayedDrag->Hotspot;
435   Если (Hotspot.IsValid())
437     Объявляет — FFrameTime CurrentTime;
439     Если (GetHotspotTime(CurrentTime))
441       Объявляет — const TSharedRef<SSequencer> SequencerWidget = Sequencer.GetUnderlyingSequencerWidget();
443       Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
444       Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
445       Объявляет — const FLinearColor DrawColor = FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle());
446       Объявляет — const FVector2D BoxPadding = FVector2D(4.0f, 2.0f);
447       Объявляет — const float MousePadding = 20.0f;
450       Объявляет — const FVirtualTrackArea VirtualTrackArea = SequencerWidget->GetVirtualTrackArea(&TrackArea);
451       Объявляет — const float HorizontalDelta = DragPosition.X - DelayedDrag->GetInitialPosition().X;
452       Объявляет — const float InitialY = DelayedDrag->GetInitialPosition().Y;
454       Объявляет — const FVector2D OldPos = FVector2D(VirtualTrackArea.FrameToPixel(OriginalHotspotTime), InitialY);
455       Объявляет — const FVector2D NewPos = FVector2D(VirtualTrackArea.FrameToPixel(CurrentTime), InitialY);
459       Объявляет — TArray<FVector2D> LinePoints;
461       Вызывает LinePoints.AddUninitialized(2)
462       Записывает в LinePoints[0] значение FVector2D(0.0f, 0.0f)
463       Записывает в LinePoints[1] значение FVector2D(0.0f, AllottedGeometry.GetLocalSize().Y)
467       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(1.0f, 1.0f), FSlateLayoutTransform(FVector2f(OldPos.X, 0.0f))), LinePoints, ESlateDrawEffect::None, FLinearColor::White.CopyWithNewOpacity(0.5f), false )
478       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(1.0f, 1.0f), FSlateLayoutTransform(FVector2f(NewPos.X, 0.0f))), LinePoints, ESlateDrawEffect::None, DrawColor, false )
490       Если (bIsOwnerArea)
493         Объявляет — const FString TimeString = TimeToString(CurrentTime, false);
494         Объявляет — const FVector2D TimeStringSize = FontMeasureService->Measure(TimeString, SmallLayoutFont);
495         Объявляет — const FVector2D TimePos = FVector2D(NewPos.X - MousePadding - TimeStringSize.X, NewPos.Y - 0.5f * TimeStringSize.Y);
497         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 2, AllottedGeometry.ToPaintGeometry(TimeStringSize + 2.0f * BoxPadding, FSlateLayoutTransform(TimePos - BoxPadding)), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.5f) )
506         Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId + 3, AllottedGeometry.ToPaintGeometry(TimeStringSize, FSlateLayoutTransform(TimePos)), TimeString, SmallLayoutFont, ESlateDrawEffect::None, DrawColor )
517         Объявляет — FFrameTime OffsetTime = GetHotspotOffsetTime(CurrentTime);
518         Объявляет — const FString OffsetString = TimeToString(OffsetTime, true);
519         Объявляет — const FVector2D OffsetStringSize = FontMeasureService->Measure(OffsetString, SmallLayoutFont);
520         Объявляет — const FVector2D OffsetPos = FVector2D(NewPos.X + MousePadding, NewPos.Y - 0.5f * OffsetStringSize.Y);
522         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 2, AllottedGeometry.ToPaintGeometry(OffsetStringSize + 2.0f * BoxPadding, FSlateLayoutTransform(OffsetPos - BoxPadding)), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.5f) )
531         Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId + 3, AllottedGeometry.ToPaintGeometry(TimeStringSize, FSlateLayoutTransform(OffsetPos)), OffsetString, SmallLayoutFont, ESlateDrawEffect::None, DrawColor )
545 Возвращает LayerId
```

<a id="sym-1095582"></a>

## FSequencerEditTool_Movement::UpdateCursorDecorator

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 548 · function

```
void FSequencerEditTool_Movement::UpdateCursorDecorator(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent)
```

AST · строки 548–562

```
550 Объявляет — using namespace UE::Sequencer;
552 Записывает в DragPosition значение MyGeometry.AbsoluteToLocal(CursorEvent.GetScreenSpacePosition())
553 Объявляет — TSharedPtr<FTrackAreaViewModel> TrackAreaViewModel = TrackArea.GetViewModel();
554 Объявляет — TSharedPtr<ITrackAreaHotspot> Hotspot = DelayedDrag.IsSet() ? DelayedDrag->Hotspot : TrackAreaViewModel->GetHotspot();
558 Если (Hotspot.IsValid())
560   Записывает в CursorDecorator значение Hotspot->GetCursorDecorator(MyGeometry, CursorEvent)
```

<a id="sym-1095583"></a>

## FSequencerEditTool_Movement::OnCursorQuery

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 564 · function

```
FCursorReply FSequencerEditTool_Movement::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 564–574

```
566 Объявляет — using namespace UE::Sequencer;
568 Если (DragOperation)
570   Возвращает DragOperation->GetCursor()
573 Возвращает FCursorReply::Cursor(EMouseCursor::CardinalCross)
```

<a id="sym-1095584"></a>

## FSequencerEditTool_Movement::GetIdentifier

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 577 · function

```
FName FSequencerEditTool_Movement::GetIdentifier() const
```

AST · строки 577–580

```
579 Возвращает Identifier
```

<a id="sym-1095585"></a>

## FSequencerEditTool_Movement::CanDeactivate

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 583 · function

```
bool FSequencerEditTool_Movement::CanDeactivate() const
```

AST · строки 583–586

```
585 Возвращает !DelayedDrag.IsSet()
```

<a id="sym-1095586"></a>

## FSequencerEditTool_Movement::TimeToString

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 589 · function

```
FString FSequencerEditTool_Movement::TimeToString(FFrameTime Time,bool IsDelta) const
```

AST · строки 589–642

```
591 Объявляет — USequencerSettings* Settings = Sequencer.GetSequencerSettings();
592 Вызывает check(Settings)
595 Объявляет — EFrameNumberDisplayFormats DisplayFormat = Settings->GetTimeDisplayFormat();
596 Выбор ветви — switch (DisplayFormat)
598   Ветка EFrameNumberDisplayFormats::Seconds
600     Объявляет — FFrameRate TickResolution = Sequencer.GetFocusedTickResolution();
601     Объявляет — double TimeInSeconds = TickResolution.AsSeconds(Time);
602     Возвращает IsDelta ? FString::Printf(TEXT("[%+.2fs]"), TimeInSeconds) : FString::Printf(TEXT("%.2fs"), TimeInSeconds)
604   Ветка EFrameNumberDisplayFormats::Frames
606     Объявляет — FFrameRate TickResolution = Sequencer.GetFocusedTickResolution();
607     Объявляет — FFrameRate DisplayRate = Sequencer.GetFocusedDisplayRate();
610     Объявляет — FFrameTime DisplayTime = FFrameRate::TransformTime(Time, TickResolution, DisplayRate);
611     Объявляет — FString SubframeIndicator = FMath::IsNearlyZero(DisplayTime.GetSubFrame()) ? TEXT("") : TEXT("*");
612     Объявляет — int32 ZeroPadFrames = Settings->GetZeroPadFrames();
613     Возвращает IsDelta ? FString::Printf(TEXT("[%+0*d%s]"), ZeroPadFrames, DisplayTime.GetFrame().Value, *SubframeIndicator) : FString::Printf(TEXT("%0*d%s"), ZeroPadFrames, DisplayTime.GetFrame().Value, *SubframeIndicator)
615   Ветка EFrameNumberDisplayFormats::NonDropFrameTimecode
617     Объявляет — FFrameRate SourceFrameRate = Sequencer.GetFocusedTickResolution();
618     Объявляет — FFrameRate DestinationFrameRate = Sequencer.GetFocusedDisplayRate();
620     Объявляет — FFrameNumber DisplayRateFrameNumber = FFrameRate::TransformTime(Time, SourceFrameRate, DestinationFrameRate).FloorToFrame();
622     Объявляет — FTimecode AsNonDropTimecode = FTimecode::FromFrameNumber(DisplayRateFrameNumber, DestinationFrameRate, false);
624     Объявляет — const bool bForceSignDisplay = IsDelta;
625     Возвращает IsDelta ? FString::Printf(TEXT("[%s]"), *AsNonDropTimecode.ToString(bForceSignDisplay)) : FString::Printf(TEXT("%s"), *AsNonDropTimecode.ToString(bForceSignDisplay))
627   Ветка EFrameNumberDisplayFormats::DropFrameTimecode
629     Объявляет — FFrameRate SourceFrameRate = Sequencer.GetFocusedTickResolution();
630     Объявляет — FFrameRate DestinationFrameRate = Sequencer.GetFocusedDisplayRate();
632     Объявляет — FFrameNumber DisplayRateFrameNumber = FFrameRate::TransformTime(Time, SourceFrameRate, DestinationFrameRate).FloorToFrame();
634     Объявляет — FTimecode AsDropTimecode = FTimecode::FromFrameNumber(DisplayRateFrameNumber, DestinationFrameRate, true);
636     Объявляет — const bool bForceSignDisplay = IsDelta;
637     Возвращает IsDelta ? FString::Printf(TEXT("[%s]"), *AsDropTimecode.ToString(bForceSignDisplay)) : FString::Printf(TEXT("%s"), *AsDropTimecode.ToString(bForceSignDisplay))
641 Возвращает FString()
```

<a id="sym-1095587"></a>

## FSequencerEditTool_Movement::GetDragHotspot

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 644 · function

```
TSharedPtr<UE::Sequencer::ITrackAreaHotspot> FSequencerEditTool_Movement::GetDragHotspot() const
```

AST · строки 644–647

```
646 Возвращает DelayedDrag.IsSet() ? DelayedDrag->Hotspot : nullptr
```

<a id="sym-1095588"></a>

## FSequencerEditTool_Movement::GetCurrentDragOperation

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.cpp, строка 649 · function

```
UE::Sequencer::ISequencerEditToolDragOperation * FSequencerEditTool_Movement::GetCurrentDragOperation() const
```

Возвращает результат DragOperation.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 649–652

```
651 Возвращает DragOperation.Get()
```

<a id="sym-1095589"></a>

## FSequencerEditTool_Movement::FSequencerEditTool_Movement

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 30 · prototype

```
FSequencerEditTool_Movement::FSequencerEditTool_Movement(FSequencer & InSequencer,UE::Sequencer::STrackAreaView & InTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095571)

Комментарий исходника

```
Create and initialize a new instance.
```

<a id="sym-1095590"></a>

## FSequencerEditTool_Movement::OnMouseButtonDown

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 38 · prototype

```
FReply FSequencerEditTool_Movement::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095572)

<a id="sym-1095591"></a>

## FSequencerEditTool_Movement::OnMouseButtonUp

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 39 · prototype

```
FReply FSequencerEditTool_Movement::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095577)

<a id="sym-1095592"></a>

## FSequencerEditTool_Movement::OnMouseMove

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 40 · prototype

```
FReply FSequencerEditTool_Movement::OnMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095573)

<a id="sym-1095593"></a>

## FSequencerEditTool_Movement::OnMouseCaptureLost

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 41 · prototype

```
void FSequencerEditTool_Movement::OnMouseCaptureLost()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095579)

<a id="sym-1095594"></a>

## FSequencerEditTool_Movement::OnPaint

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 42 · prototype

```
int32 FSequencerEditTool_Movement::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095581)

<a id="sym-1095595"></a>

## FSequencerEditTool_Movement::OnCursorQuery

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 43 · prototype

```
FCursorReply FSequencerEditTool_Movement::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095583)

<a id="sym-1095596"></a>

## FSequencerEditTool_Movement::GetIdentifier

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 44 · prototype

```
FName FSequencerEditTool_Movement::GetIdentifier() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095584)

<a id="sym-1095597"></a>

## FSequencerEditTool_Movement::CanDeactivate

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 45 · prototype

```
bool FSequencerEditTool_Movement::CanDeactivate() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095585)

<a id="sym-1095598"></a>

## FSequencerEditTool_Movement::GetDragHotspot

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 46 · prototype

```
TSharedPtr<UE::Sequencer::ITrackAreaHotspot> FSequencerEditTool_Movement::GetDragHotspot() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095587)

<a id="sym-1095599"></a>

## FSequencerEditTool_Movement::GetCurrentDragOperation

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 47 · prototype

```
UE::Sequencer::ISequencerEditToolDragOperation * FSequencerEditTool_Movement::GetCurrentDragOperation() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095588)

<a id="sym-1095600"></a>

## FSequencerEditTool_Movement::TimeToString

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 51 · prototype

```
FString FSequencerEditTool_Movement::TimeToString(FFrameTime Time,bool IsDelta) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095586)

<a id="sym-1095601"></a>

## FSequencerEditTool_Movement::CreateDrag

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 55 · prototype

```
TSharedPtr<UE::Sequencer::ISequencerEditToolDragOperation> FSequencerEditTool_Movement::CreateDrag(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095576)

<a id="sym-1095602"></a>

## FSequencerEditTool_Movement::GetEventTrackArea

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 63 · prototype

```
UE::Sequencer::STrackAreaView & FSequencerEditTool_Movement::GetEventTrackArea(SWidget & OwnerWidget)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095570)

Комментарий исходника

```
Returns the track area that received a pointer event. This tool is shared between the main and
pinned track areas, so drags must operate in the coordinate space of the area that actually
received the event - otherwise pinned drags are mapped through the main tree view, breaking
vertical row placement. Mirrors FSequencerEditTool_Selection.
```

<a id="sym-1095603"></a>

## FSequencerEditTool_Movement::GetHotspotTime

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 65 · prototype

```
bool FSequencerEditTool_Movement::GetHotspotTime(FFrameTime & HotspotTime) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095574)

<a id="sym-1095604"></a>

## FSequencerEditTool_Movement::GetHotspotOffsetTime

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 66 · prototype

```
FFrameTime FSequencerEditTool_Movement::GetHotspotOffsetTime(FFrameTime CurrentTime) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095575)

<a id="sym-1095605"></a>

## FSequencerEditTool_Movement::UpdateCursorDecorator

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Movement.h, строка 67 · prototype

```
void FSequencerEditTool_Movement::UpdateCursorDecorator(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095582)

<a id="sym-1095606"></a>

## FSelectionPreviewVisitor::FSelectionPreviewVisitor

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 34 · function

```
FSelectionPreviewVisitor::FSelectionPreviewVisitor(FSequencerSelectionPreview & InSelectionPreview,UE::Sequencer::FSequencerSelection & InSelection,ESelectionPreviewState InSetStateTo,bool bInPinned)
```

AST · строки 34–41

```
35 Инициализирует — : SelectionPreview(InSelectionPreview) , ExistingSelection(InSelection.KeySelection.GetSelected()) , SetStateTo(InSetStateTo) , bPinned(bInPinned)
40 Записывает в ModifierKeys значение FSlateApplication::Get().GetModifierKeys()
```

<a id="sym-1095607"></a>

## FSelectionPreviewVisitor::VisitKeys

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 43 · function

```
void FSelectionPreviewVisitor::VisitKeys(const UE::Sequencer::TViewModelPtr<UE::Sequencer::FChannelModel> & Channel,const TRange<FFrameNumber> & VisitRangeFrames) const
```

AST · строки 43–83

```
45 Объявляет — using namespace UE::Sequencer;
47 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = Channel->GetLinkedOutlinerItem();
48 Объявляет — TSharedPtr<IPinnableExtension> PinnableItem = OutlinerItem.ImplicitCast();
50 Объявляет — const bool bIsItemPinned = (PinnableItem && PinnableItem->IsPinned()) || (OutlinerItem && OutlinerItem->ShouldAnchorToTop());
51 Если (bIsItemPinned != bPinned)
53   Завершает вызов без значения
56 Вызывает KeyHandlesScratch.Reset()
57 Вызывает Channel->GetKeyArea()->GetKeyInfo(&KeyHandlesScratch, nullptr, VisitRangeFrames)
59 Цикл — for (int32 Index = 0; Index < KeyHandlesScratch.Num(); ++Index)
63   Объявляет — const bool bPrioritizeLayerBars = ModifierKeys.IsControlDown() && ModifierKeys.IsAltDown();
64   Объявляет — const bool bPrioritizeKeys = !bPrioritizeLayerBars && !ModifierKeys.IsControlDown();
65   Объявляет — const bool bKeyIsSelected = ExistingSelection.Contains(KeyHandlesScratch[Index]);
68   Если (((bKeyIsSelected && SetStateTo == ESelectionPreviewState::NotSelected) || (!bKeyIsSelected && SetStateTo == ESelectionPreviewState::Selected)))
71     Если (bPrioritizeKeys)
73       Вызывает SelectionPreview.EmptyDefinedModelStates()
75     Иначе
75       Если (bPrioritizeLayerBars)
77         Вызывает SelectionPreview.EmptyDefinedKeyStates()
81   Вызывает SelectionPreview.SetSelectionState(Channel, KeyHandlesScratch[Index], SetStateTo)
```

<a id="sym-1095608"></a>

## FSelectionPreviewVisitor::VisitDataModel

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 85 · function

```
void FSelectionPreviewVisitor::VisitDataModel(UE::Sequencer::FViewModel * DataModel) const
```

AST · строки 85–105

```
87 Объявляет — using namespace UE::Sequencer;
89 Объявляет — ISelectableExtension* Selectable = DataModel->CastThis<ISelectableExtension>();
90 Если (!Selectable || !EnumHasAnyFlags(Selectable->IsSelectable(), ESelectionIntent::PersistentSelection))
92   Завершает вызов без значения
97 Объявляет — const bool bPrioritizeLayerBars = ModifierKeys.IsControlDown() && ModifierKeys.IsAltDown();
98 Объявляет — const bool bPrioritizeKeys = !bPrioritizeLayerBars && !ModifierKeys.IsControlDown();
99 Объявляет — const bool bKeyStateCheck = bPrioritizeKeys ? SelectionPreview.GetDefinedKeyStates().Num() == 0 : true;
101 Если (bKeyStateCheck)
103   Вызывает SelectionPreview.SetSelectionState(DataModel->AsShared(), SetStateTo)
```

<a id="sym-1095609"></a>

## FScrubTimeDragOperation::FScrubTimeDragOperation

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 122 · function

```
FScrubTimeDragOperation::FScrubTimeDragOperation(FSequencer & InSequencer,UE::Sequencer::STrackAreaView & InTrackArea)
```

AST · строки 122–124

```
123 Инициализирует — : Sequencer(InSequencer), NextPlayerStatus(EMovieScenePlayerStatus::Stopped)
124 Пустое тело функции.
```

<a id="sym-1095610"></a>

## FScrubTimeDragOperation::GetCursor

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 130 · function

```
FCursorReply FScrubTimeDragOperation::GetCursor() const
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::ResizeLeftRight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
```

<a id="sym-1095611"></a>

## FScrubTimeDragOperation::OnBeginDrag

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 135 · function

```
void FScrubTimeDragOperation::OnBeginDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 135–148

```
137 Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
140 Записывает в InitialPosition значение CurrentPosition = VirtualTrackArea.PhysicalToVirtual(LocalMousePos)
141 Записывает в CurrentMousePos значение LocalMousePos
142 Записывает в NextPlayerStatus значение (Sequencer.GetPlaybackStatus() == EMovieScenePlayerStatus::Playing) ? EMovieScenePlayerStatus::Playing : EMovieScenePlayerStatus::Stopped
145 Вызывает Sequencer.SetPlaybackStatus(EMovieScenePlayerStatus::Scrubbing)
146 Записывает в SequencerStartTime значение Sequencer.GetLocalTime()
147 Записывает в InitialTime значение VirtualTrackArea.PixelToSeconds(LocalMousePos.X)
```

<a id="sym-1095612"></a>

## FScrubTimeDragOperation::OnDrag

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 150 · function

```
void FScrubTimeDragOperation::OnDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 150–157

```
152 Записывает в CurrentTime значение VirtualTrackArea.PixelToSeconds(LocalMousePos.X)
153 Объявляет — FFrameTime FrameTime = CalculateScrubTime();
155 Вызывает Sequencer.SnapSequencerTime(FrameTime)
156 Вызывает Sequencer.SetLocalTimeDirectly(FrameTime, true)
```

<a id="sym-1095613"></a>

## FScrubTimeDragOperation::OnEndDrag

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 159 · function

```
void FScrubTimeDragOperation::OnEndDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 159–172

```
161 Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
162 Если (NextPlayerStatus == EMovieScenePlayerStatus::Stopped)
166   Вызывает Sequencer.Pause()
168 Иначе
170   Вызывает Sequencer.SetPlaybackStatus(NextPlayerStatus)
```

<a id="sym-1095614"></a>

## FScrubTimeDragOperation::OnPaint

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 174 · function

```
int32 FScrubTimeDragOperation::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 174–177

```
176 Возвращает LayerId
```

<a id="sym-1095615"></a>

## FScrubTimeDragOperation::CalculateScrubTime

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 181 · function

```
FFrameTime FScrubTimeDragOperation::CalculateScrubTime()
```

AST · строки 181–187

```
183 Объявляет — double Diff = CurrentTime - InitialTime;
184 Объявляет — FFrameTime FrameTime= SequencerStartTime.Rate.AsFrameTime(Diff);
185 Обновляет FrameTime операцией += с SequencerStartTime.Time
186 Возвращает FrameTime
```

<a id="sym-1095616"></a>

## FMarqueeDragOperation::FMarqueeDragOperation

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 208 · function

```
FMarqueeDragOperation::FMarqueeDragOperation(FSequencer & InSequencer,UE::Sequencer::STrackAreaView & InTrackArea)
```

AST · строки 208–213

```
209 Инициализирует — : Sequencer(InSequencer) , TrackArea(InTrackArea) , SequencerWidget(InSequencer.GetUnderlyingSequencerWidget()) , PreviewState(ESelectionPreviewState::Selected)
213 Пустое тело функции.
```

<a id="sym-1095617"></a>

## FMarqueeDragOperation::GetCursor

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 219 · function

```
FCursorReply FMarqueeDragOperation::GetCursor() const
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::Crosshairs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает FCursorReply::Cursor(EMouseCursor::Crosshairs)
```

<a id="sym-1095618"></a>

## FMarqueeDragOperation::OnBeginDrag

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 224 · function

```
void FMarqueeDragOperation::OnBeginDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 224–249

```
227 Записывает в InitialPosition значение CurrentPosition = VirtualTrackArea.PhysicalToVirtual(LocalMousePos)
228 Записывает в CurrentMousePos значение LocalMousePos
230 Записывает в EventSuppressor значение Sequencer.GetViewModel()->GetSelection()->SuppressEventsLongRunning()
232 Если (MouseEvent.IsShiftDown())
234   Записывает в PreviewState значение ESelectionPreviewState::Selected
236 Иначе
236   Если (!MouseEvent.IsControlDown() && MouseEvent.IsAltDown())
238     Записывает в PreviewState значение ESelectionPreviewState::NotSelected
240   Иначе
242     Записывает в PreviewState значение ESelectionPreviewState::Selected
246     Вызывает Sequencer.GetViewModel()->GetSelection()->KeySelection.Empty()
247     Вызывает Sequencer.GetViewModel()->GetSelection()->TrackArea.Empty()
```

<a id="sym-1095619"></a>

## FMarqueeDragOperation::OnDrag

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 251 · function

```
void FMarqueeDragOperation::OnDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 251–325

```
253 Объявляет — using namespace UE::Sequencer;
256 Объявляет — const FVector2D MouseDelta = MouseEvent.GetCursorDelta();
260 Объявляет — const float ScrollThresholdV = VirtualTrackArea.GetPhysicalSize().Y * 0.025f;
262 Объявляет — TSharedPtr<SOutlinerView> TreeView = TrackArea.GetOutliner().Pin();
264 Объявляет — float Difference = LocalMousePos.Y - ScrollThresholdV;
265 Если (Difference < 0 && MouseDelta.Y < 0)
267   Вызывает TreeView->ScrollByDelta( Difference * 0.1f )
270 Записывает в Difference значение LocalMousePos.Y - (VirtualTrackArea.GetPhysicalSize().Y - ScrollThresholdV)
271 Если (Difference > 0 && MouseDelta.Y > 0)
273   Вызывает TreeView->ScrollByDelta( Difference * 0.1f)
278 Записывает в LocalMousePos.Y значение FMath::Clamp(LocalMousePos.Y, 0.f, VirtualTrackArea.GetPhysicalSize().Y)
279 Записывает в CurrentPosition значение VirtualTrackArea.PhysicalToVirtual(LocalMousePos)
282 Записывает в CurrentMousePos значение LocalMousePos
283 Записывает в CurrentMousePos.X значение FMath::Clamp(CurrentMousePos.X, 0.f, VirtualTrackArea.GetPhysicalSize().X)
285 Объявляет — TRange<double> ViewRange = Sequencer.GetViewRange();
289 Объявляет — const double ScrollThresholdH = ViewRange.Size<double>() * 0.025f;
291 Объявляет — double Difference = CurrentPosition.X - (ViewRange.GetLowerBoundValue() + ScrollThresholdH);
292 Если (Difference < 0 && MouseDelta.X < 0)
294   Вызывает Sequencer.StartAutoscroll(Difference)
296 Иначе
298   Записывает в Difference значение CurrentPosition.X - (ViewRange.GetUpperBoundValue() - ScrollThresholdH)
299   Если (Difference > 0 && MouseDelta.X > 0)
301     Вызывает Sequencer.StartAutoscroll(Difference)
303   Иначе
305     Вызывает Sequencer.StopAutoscroll()
311 Объявляет — FVector2D VirtualKeySize;
312 Записывает в VirtualKeySize.X значение SequencerSectionConstants::KeySize.X / VirtualTrackArea.GetPhysicalSize().X * ViewRange.Size<float>()
314 Записывает в VirtualKeySize.Y значение SequencerSectionConstants::KeySize.Y
317 Объявляет — FSequencerSelectionPreview& SelectionPreview = Sequencer.GetSelectionPreview();
320 Вызывает SelectionPreview.Empty()
323 Объявляет — FSequencerEntityWalker Walker(FSequencerEntityRange(TopLeft(), BottomRight(), VirtualTrackArea.GetTickResolution()), VirtualKeySize);
324 Вызывает Walker.Traverse(FSelectionPreviewVisitor(SelectionPreview, *Sequencer.GetViewModel()->GetSelection(), PreviewState, TrackArea.ShowPinned()), Sequencer.GetViewModel()->GetRootModel())
```

<a id="sym-1095620"></a>

## FMarqueeDragOperation::OnEndDrag

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 327 · function

```
void FMarqueeDragOperation::OnEndDrag(const FPointerEvent & MouseEvent,FVector2D LocalMousePos,const UE::Sequencer::FVirtualTrackArea & VirtualTrackArea)
```

AST · строки 327–368

```
329 Объявляет — using namespace UE::Sequencer;
332 Объявляет — FSequencerSelection& Selection = *Sequencer.GetViewModel()->GetSelection();
333 Объявляет — FSequencerSelectionPreview& SelectionPreview = Sequencer.GetSelectionPreview();
336 Перебор — for (const TPair<FKeyHandle, ESelectionPreviewState>& Pair : SelectionPreview.GetDefinedKeyStates())
338   Если (Pair.Value == ESelectionPreviewState::Selected)
340     Вызывает Selection.KeySelection.Select(SelectionPreview.GetChannelForKey(Pair.Key), Pair.Key)
342   Иначе
344     Вызывает Selection.KeySelection.Deselect(Pair.Key)
348 Перебор — for (const TPair<TWeakPtr<FViewModel>, ESelectionPreviewState>& Pair : SelectionPreview.GetDefinedModelStates())
350   Если (TSharedPtr<FViewModel> Model = Pair.Key.Pin())
352     Если (TViewModelPtr<IOutlinerExtension> OutlinerItem = CastViewModel<IOutlinerExtension>(Model))
354       Вызывает Selection.Outliner.Select(OutlinerItem)
356     Иначе
358       Вызывает Selection.TrackArea.Select(Model)
364 Записывает в EventSuppressor значение nullptr
367 Вызывает SelectionPreview.Empty()
```

<a id="sym-1095621"></a>

## FMarqueeDragOperation::OnPaint

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 370 · function

```
int32 FMarqueeDragOperation::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 370–403

```
372 Объявляет — using namespace UE::Sequencer;
382 Объявляет — const FVector2D PaintOrigin = AllottedGeometry.GetAccumulatedLayoutTransform().GetTranslation();
383 Объявляет — const FVector2D OwnerOrigin = TrackArea.GetPaintSpaceGeometry().GetAccumulatedLayoutTransform().GetTranslation();
384 Если (!PaintOrigin.Equals(OwnerOrigin))
386   Возвращает LayerId
390 Объявляет — const FVirtualTrackArea VirtualTrackArea = SequencerWidget->GetVirtualTrackArea(&TrackArea);
392 Объявляет — FVector2D SelectionTopLeft = VirtualTrackArea.VirtualToPhysical(TopLeft());
393 Объявляет — FVector2D SelectionBottomRight = VirtualTrackArea.VirtualToPhysical(BottomRight());
395 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(SelectionBottomRight - SelectionTopLeft, FSlateLayoutTransform(SelectionTopLeft)), FAppStyle::GetBrush(TEXT("MarqueeSelection")) )
402 Возвращает LayerId + 1
```

<a id="sym-1095622"></a>

## FMarqueeDragOperation::TopLeft

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 407 · function

```
FVector2D FMarqueeDragOperation::TopLeft() const
```

AST · строки 407–413

```
409 Возвращает FVector2D( FMath::Min(InitialPosition.X, CurrentPosition.X), FMath::Min(InitialPosition.Y, CurrentPosition.Y) )
```

<a id="sym-1095623"></a>

## FMarqueeDragOperation::BottomRight

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 415 · function

```
FVector2D FMarqueeDragOperation::BottomRight() const
```

AST · строки 415–421

```
417 Возвращает FVector2D( FMath::Max(InitialPosition.X, CurrentPosition.X), FMath::Max(InitialPosition.Y, CurrentPosition.Y) )
```

<a id="sym-1095624"></a>

## FSequencerEditTool_Selection::FSequencerEditTool_Selection

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 444 · function

```
FSequencerEditTool_Selection::FSequencerEditTool_Selection(FSequencer & InSequencer,UE::Sequencer::STrackAreaView & InTrackArea)
```

AST · строки 444–448

```
445 Инициализирует — : FSequencerEditTool(InSequencer) , TrackArea(InTrackArea) , CursorDecorator(nullptr)
448 Пустое тело функции.
```

<a id="sym-1095625"></a>

## FSequencerEditTool_Selection::OnCursorQuery

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 451 · function

```
FCursorReply FSequencerEditTool_Selection::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 451–464

```
453 Если (UE::CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport))
455   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
458 Если (DragOperation)
460   Возвращает DragOperation->GetCursor()
463 Возвращает FCursorReply::Cursor(EMouseCursor::Default)
```

<a id="sym-1095626"></a>

## FSequencerEditTool_Selection::OnPaint

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 467 · function

```
int32 FSequencerEditTool_Selection::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 467–485

```
469 Если (DragOperation.IsValid())
471   Записывает в LayerId значение DragOperation->OnPaint(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
474 Если (CursorDecorator)
476   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(CursorDecorator->ImageSize, FSlateLayoutTransform(MousePosition + FVector2D(5.f, 5.f))), CursorDecorator )
484 Возвращает LayerId
```

<a id="sym-1095627"></a>

## ComputeFrameTimeFromMouse

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 487 · function

```
FFrameTime ComputeFrameTimeFromMouse(const FSequencer & Sequencer,const FGeometry & Geometry,const FVector2D & ScreenSpacePosition,const FSequencerTimeSliderController::FScrubRangeToScreen & RangeToScreen,bool bCheckSnapping)
```

AST · строки 487–502

```
489 Объявляет — FVector2D CursorPos = Geometry.AbsoluteToLocal(ScreenSpacePosition);
490 Объявляет — double MouseValue = RangeToScreen.LocalXToInput(CursorPos.X);
492 Если (bCheckSnapping && Sequencer.GetSequencerSettings()->GetForceWholeFrames())
494   Объявляет — FFrameNumber SnappedFrameNumber = (MouseValue * Sequencer.GetFocusedDisplayRate()).FloorToFrame();
495   Объявляет — FQualifiedFrameTime RoundedPlayFrame = FQualifiedFrameTime(SnappedFrameNumber, Sequencer.GetFocusedDisplayRate());
496   Возвращает RoundedPlayFrame.ConvertTo(Sequencer.GetFocusedTickResolution())
498 Иначе
500   Возвращает MouseValue * Sequencer.GetFocusedTickResolution()
```

<a id="sym-1095628"></a>

## FSequencerEditTool_Selection::OnMouseButtonDown

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 504 · function

```
FReply FSequencerEditTool_Selection::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 504–541

```
506 Объявляет — using namespace UE::Sequencer;
508 Операция — ++ThrottleSlateCounter
509 Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
511 Вызывает UpdateCursor(MyGeometry, MouseEvent)
512 Записывает в bIsScrubbingTime значение UE::CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport)
514 Вызывает DelayedDrag.Reset()
516 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
518   Если (bIsScrubbingTime && Sequencer.GetSequencerSettings()->GetScrubTimeStartFromCursor())
521     Объявляет — FSequencerTimeSliderController::FScrubRangeToScreen RangeToScreen = FSequencerTimeSliderController::FScrubRangeToScreen(Sequencer.GetViewRange(), MyGeometry.Size);
522     Объявляет — FFrameTime FrameTime = ComputeFrameTimeFromMouse(Sequencer, MyGeometry, MouseEvent.GetScreenSpacePosition(), RangeToScreen, true);
524     Если (Sequencer.GetPlaybackStatus() == EMovieScenePlayerStatus::Playing)
526       Вызывает Sequencer.SetPlaybackStatus(EMovieScenePlayerStatus::Paused)
527       Вызывает Sequencer.SetLocalTimeLooped(FrameTime)
528       Вызывает Sequencer.SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
530     Иначе
532       Вызывает Sequencer.SetLocalTimeLooped(FrameTime)
535   Объявляет — TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = Sequencer.GetViewModel()->CastThisShared<FSequencerEditorViewModel>();
536   Объявляет — TSharedPtr<ITrackAreaHotspot> Hotspot = SequencerViewModel->GetHotspot();
537   Записывает в DelayedDrag значение FDelayedDrag_Hotspot(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()), EKeys::LeftMouseButton, Hotspot)
538   Возвращает FReply::Handled()
540 Возвращает FReply::Unhandled()
```

<a id="sym-1095629"></a>

## FSequencerEditTool_Selection::OnMouseMove

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 544 · function

```
FReply FSequencerEditTool_Selection::OnMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 544–600

```
546 Объявляет — using namespace UE::Sequencer;
548 Вызывает UpdateCursor(MyGeometry, MouseEvent)
550 Если (DelayedDrag.IsSet())
552   Объявляет — FReply Reply = FReply::Handled();
554   Объявляет — TSharedRef<SSequencer> SequencerWidget = Sequencer.GetUnderlyingSequencerWidget();
557   Объявляет — STrackAreaView& EventTrackArea = static_cast<STrackAreaView&>(OwnerWidget);
558   Объявляет — const FVirtualTrackArea VirtualTrackArea = SequencerWidget->GetVirtualTrackArea(&EventTrackArea);
560   Если (DragOperation.IsValid())
562     Объявляет — FVector2D LocalPosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
563     Вызывает DragOperation->OnDrag(MouseEvent, LocalPosition, VirtualTrackArea)
565   Иначе
565     Если (DelayedDrag->AttemptDragStart(MouseEvent))
567       Если (DelayedDrag->Hotspot.IsValid())
570         Если (DelayedDrag->Hotspot->CastThis<FSectionHotspot>() == nullptr && DelayedDrag->Hotspot->CastThis<FKeyHotspot>() == nullptr)
572           Записывает в DragOperation значение DelayedDrag->Hotspot->InitiateDrag(MouseEvent)
576       Если (!DragOperation.IsValid())
578         Если (bIsScrubbingTime)
580           Записывает в DragOperation значение MakeShareable(new FScrubTimeDragOperation(Sequencer, EventTrackArea))
582         Иначе
584           Записывает в DragOperation значение MakeShareable(new FMarqueeDragOperation(Sequencer, EventTrackArea))
588       Если (DragOperation.IsValid())
590         Вызывает DragOperation->OnBeginDrag(MouseEvent, DelayedDrag->GetInitialPosition(), VirtualTrackArea)
593         Вызывает Reply.CaptureMouse(OwnerWidget.AsShared())
597   Возвращает Reply
599 Возвращает FReply::Unhandled()
```

<a id="sym-1095630"></a>

## FSequencerEditTool_Selection::OnMouseButtonUp

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 602 · function

```
FReply FSequencerEditTool_Selection::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 602–653

```
604 Объявляет — using namespace UE::Sequencer;
606 Если (ThrottleSlateCounter > 0)
608   Операция — --ThrottleSlateCounter
609   Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
612 Вызывает UpdateCursor(MyGeometry, MouseEvent)
614 Вызывает DelayedDrag.Reset()
615 Если (DragOperation.IsValid())
617   Объявляет — const TSharedRef<SSequencer> SequencerWidget = Sequencer.GetUnderlyingSequencerWidget();
618   Объявляет — FVector2D LocalPosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
619   Объявляет — STrackAreaView& EventTrackArea = static_cast<STrackAreaView&>(OwnerWidget);
620   Вызывает DragOperation->OnEndDrag(MouseEvent, LocalPosition, SequencerWidget->GetVirtualTrackArea(&EventTrackArea))
621   Записывает в DragOperation значение nullptr
623   Записывает в CursorDecorator значение nullptr
625   Вызывает Sequencer.StopAutoscroll()
626   Возвращает FReply::Handled().ReleaseMouseCapture()
628 Иначе
630   Вызывает SequencerHelpers::PerformDefaultSelection(Sequencer, MouseEvent)
632   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && !Sequencer.IsReadOnly())
634     Объявляет — TSharedPtr<SWidget> MenuContent = SequencerHelpers::SummonContextMenu( Sequencer, MyGeometry, MouseEvent );
635     Если (MenuContent.IsValid())
637       Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
639       Вызывает FSlateApplication::Get().PushMenu( OwnerWidget.AsShared(), WidgetPath, MenuContent.ToSharedRef(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) )
647       Возвращает FReply::Handled().SetUserFocus(MenuContent.ToSharedRef(), EFocusCause::SetDirectly).ReleaseMouseCapture()
651   Возвращает FReply::Handled()
```

<a id="sym-1095631"></a>

## FSequencerEditTool_Selection::OnMouseLeave

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 656 · function

```
void FSequencerEditTool_Selection::OnMouseLeave(SWidget & OwnerWidget,const FPointerEvent & MouseEvent)
```

AST · строки 656–663

```
658 Если (!DragOperation.IsValid())
660   Записывает в CursorDecorator значение nullptr
662 Записывает в bIsScrubbingTime значение false
```

<a id="sym-1095632"></a>

## FSequencerEditTool_Selection::OnMouseCaptureLost

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 666 · function

```
void FSequencerEditTool_Selection::OnMouseCaptureLost()
```

AST · строки 666–676

```
669 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([this]() { DelayedDrag.Reset(); DragOperation = nullptr; CursorDecorator = nullptr; bIsScrubbingTime = false; })
```

<a id="sym-1095633"></a>

## FSequencerEditTool_Selection::OnMouseCaptureLost::__anon4e5a73a40102

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 670 · function

```
FSequencerEditTool_Selection::OnMouseCaptureLost::__anon4e5a73a40102()
```

Лямбда AST · строки 670–675

```
669 Захват лямбды — [this]
671 Вызывает DelayedDrag.Reset()
672 Записывает в DragOperation значение nullptr
673 Записывает в CursorDecorator значение nullptr
674 Записывает в bIsScrubbingTime значение false
```

<a id="sym-1095634"></a>

## FSequencerEditTool_Selection::OnKeyDown

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 679 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FReply FSequencerEditTool_Selection::OnKeyDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 679–689

```
681 Объявляет — const bool bIsScrubCommand = UE::CurveEditor::InputState::IsCommandPressed(FSequencerCommands::Get().ScrubTimeViewport, InKeyEvent);
682 Если (bIsScrubCommand)
684   Вызывает UE::CurveEditor::InputState::SetScrubTimeKeyPressed(InKeyEvent.GetKey(), true)
685   Записывает в bIsScrubbingTime значение true
686   Возвращает FReply::Handled()
688 Возвращает FReply::Unhandled()
```

<a id="sym-1095635"></a>

## FSequencerEditTool_Selection::OnKeyUp

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 691 · function

```
FReply FSequencerEditTool_Selection::OnKeyUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 691–702

```
693 Объявляет — const bool bIsScrubCommand = UE::CurveEditor::InputState::IsCommandPressed(FSequencerCommands::Get().ScrubTimeViewport, InKeyEvent);
694 Если (bIsScrubCommand && bIsScrubbingTime)
696   Вызывает UE::CurveEditor::InputState::SetScrubTimeKeyPressed(InKeyEvent.GetKey(), false)
697   Записывает в bIsScrubbingTime значение false
699   Возвращает FReply::Handled()
701 Возвращает FReply::Unhandled()
```

<a id="sym-1095636"></a>

## FSequencerEditTool_Selection::GetIdentifier

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 705 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FName FSequencerEditTool_Selection::GetIdentifier() const
```

AST · строки 705–708

```
707 Возвращает Identifier
```

<a id="sym-1095637"></a>

## FSequencerEditTool_Selection::CanDeactivate

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 710 · function

```
bool FSequencerEditTool_Selection::CanDeactivate() const
```

AST · строки 710–714

```
712 Объявляет — const bool bIsScrubCommand = UE::CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport);
713 Возвращает !bIsScrubCommand && !DelayedDrag.IsSet()
```

<a id="sym-1095638"></a>

## FSequencerEditTool_Selection::GetDragHotspot

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 716 · function

```
TSharedPtr<UE::Sequencer::ITrackAreaHotspot> FSequencerEditTool_Selection::GetDragHotspot() const
```

AST · строки 716–719

```
718 Возвращает DelayedDrag.IsSet() ? DelayedDrag->Hotspot : nullptr
```

<a id="sym-1095639"></a>

## FSequencerEditTool_Selection::UpdateCursor

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.cpp, строка 721 · function

```
void FSequencerEditTool_Selection::UpdateCursor(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 721–743

```
723 Записывает в MousePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
726 Если (!DragOperation.IsValid())
728   Записывает в bIsScrubbingTime значение UE::CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport)
730   Если (MouseEvent.IsShiftDown())
732     Записывает в CursorDecorator значение FAppStyle::Get().GetBrush(TEXT("Sequencer.CursorDecorator_MarqueeAdd"))
734   Иначе
734     Если (MouseEvent.IsAltDown())
736       Записывает в CursorDecorator значение FAppStyle::Get().GetBrush(TEXT("Sequencer.CursorDecorator_MarqueeSubtract"))
738     Иначе
740       Записывает в CursorDecorator значение nullptr
```

<a id="sym-1095640"></a>

## FSequencerEditTool_Selection::FSequencerEditTool_Selection

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.h, строка 30 · prototype

```
FSequencerEditTool_Selection::FSequencerEditTool_Selection(FSequencer & InSequencer,UE::Sequencer::STrackAreaView & InTrackArea)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095624)

Комментарий исходника

```
Create and initialize a new instance.
```

<a id="sym-1095641"></a>

## FSequencerEditTool_Selection::OnPaint

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.h, строка 37 · prototype

```
int32 FSequencerEditTool_Selection::OnPaint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095626)

Комментарий исходника

```
ISequencerEditTool interface
```

<a id="sym-1095642"></a>

## FSequencerEditTool_Selection::OnMouseButtonDown

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.h, строка 38 · prototype

```
FReply FSequencerEditTool_Selection::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095628)

<a id="sym-1095643"></a>

## FSequencerEditTool_Selection::OnMouseButtonUp

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.h, строка 39 · prototype

```
FReply FSequencerEditTool_Selection::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095630)

<a id="sym-1095644"></a>

## FSequencerEditTool_Selection::OnMouseMove

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.h, строка 40 · prototype

```
FReply FSequencerEditTool_Selection::OnMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095629)

<a id="sym-1095645"></a>

## FSequencerEditTool_Selection::OnMouseLeave

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.h, строка 41 · prototype

```
void FSequencerEditTool_Selection::OnMouseLeave(SWidget & OwnerWidget,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095631)

<a id="sym-1095646"></a>

## FSequencerEditTool_Selection::OnMouseCaptureLost

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.h, строка 42 · prototype

```
void FSequencerEditTool_Selection::OnMouseCaptureLost()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095632)

<a id="sym-1095647"></a>

## FSequencerEditTool_Selection::OnCursorQuery

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.h, строка 43 · prototype

```
FCursorReply FSequencerEditTool_Selection::OnCursorQuery(const SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095625)

<a id="sym-1095648"></a>

## FSequencerEditTool_Selection::GetIdentifier

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.h, строка 44 · prototype

```
FName FSequencerEditTool_Selection::GetIdentifier() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095636)

<a id="sym-1095649"></a>

## FSequencerEditTool_Selection::CanDeactivate

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.h, строка 45 · prototype

```
bool FSequencerEditTool_Selection::CanDeactivate() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095637)

<a id="sym-1095650"></a>

## FSequencerEditTool_Selection::GetDragHotspot

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.h, строка 46 · prototype

```
TSharedPtr<UE::Sequencer::ITrackAreaHotspot> FSequencerEditTool_Selection::GetDragHotspot() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095638)

<a id="sym-1095651"></a>

## FSequencerEditTool_Selection::OnKeyDown

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.h, строка 48 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FReply FSequencerEditTool_Selection::OnKeyDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095634)

<a id="sym-1095652"></a>

## FSequencerEditTool_Selection::OnKeyUp

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.h, строка 49 · prototype

```
FReply FSequencerEditTool_Selection::OnKeyUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095635)

<a id="sym-1095653"></a>

## FSequencerEditTool_Selection::UpdateCursor

Source/Editor/Sequencer/Private/Tools/SequencerEditTool_Selection.h, строка 55 · prototype

```
void FSequencerEditTool_Selection::UpdateCursor(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095639)

Комментарий исходника

```
Update the software cursor
```

<a id="sym-1095654"></a>

## FSequencerEntityRange::FSequencerEntityRange

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.cpp, строка 27 · function

```
FSequencerEntityRange::FSequencerEntityRange(const TRange<double> & InRange,FFrameRate InTickResolution)
```

AST · строки 27–31

```
28 Инициализирует — : TickResolution(InTickResolution) , Range(InRange)
30 Пустое тело функции.
```

<a id="sym-1095655"></a>

## FSequencerEntityRange::FSequencerEntityRange

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.cpp, строка 33 · function

```
FSequencerEntityRange::FSequencerEntityRange(FVector2D TopLeft,FVector2D BottomRight,FFrameRate InTickResolution)
```

AST · строки 33–38

```
34 Инициализирует — : TickResolution(InTickResolution) , Range(TopLeft.X, BottomRight.X) , VerticalTop(TopLeft.Y), VerticalBottom(BottomRight.Y)
37 Пустое тело функции.
```

<a id="sym-1095656"></a>

## FSequencerEntityRange::IntersectSection

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.cpp, строка 40 · function

```
bool FSequencerEntityRange::IntersectSection(const UMovieSceneSection * InSection) const
```

AST · строки 40–44

```
43 Возвращает (InSection->GetRange() / TickResolution).Overlaps(Range)
```

<a id="sym-1095657"></a>

## FSequencerEntityRange::IntersectKeyArea

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.cpp, строка 46 · function

```
bool FSequencerEntityRange::IntersectKeyArea(TSharedPtr<UE::Sequencer::FViewModel> InNode,float VirtualKeyHeight) const
```

AST · строки 46–58

```
48 Объявляет — using namespace UE::Sequencer;
50 Объявляет — IGeometryExtension* GeometryExtension = InNode->CastThis<IGeometryExtension>();
51 Если (VerticalTop.IsSet() && GeometryExtension)
53   Объявляет — const FVirtualGeometry VirtualGeometry = GeometryExtension->GetVirtualGeometry();
54   Объявляет — const float NodeCenter = VirtualGeometry.GetTop() + VirtualGeometry.GetHeight()/2;
55   Возвращает NodeCenter + VirtualKeyHeight/2 > VerticalTop.GetValue() && NodeCenter - VirtualKeyHeight/2 < VerticalBottom.GetValue()
57 Возвращает true
```

<a id="sym-1095658"></a>

## FSequencerEntityRange::IntersectVertical

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.cpp, строка 60 · function

```
bool FSequencerEntityRange::IntersectVertical(float Top,float Bottom) const
```

AST · строки 60–67

```
62 Если (VerticalTop.IsSet())
64   Возвращает Top <= VerticalBottom.GetValue() && Bottom >= VerticalTop.GetValue()
66 Возвращает true
```

<a id="sym-1095659"></a>

## FSequencerEntityWalker::FSequencerEntityWalker

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.cpp, строка 69 · function

```
FSequencerEntityWalker::FSequencerEntityWalker(const FSequencerEntityRange & InRange,FVector2D InVirtualKeySize)
```

AST · строки 69–71

```
70 Инициализирует — : Range(InRange), VirtualKeySize(InVirtualKeySize)
71 Пустое тело функции.
```

<a id="sym-1095660"></a>

## FSequencerEntityWalker::Traverse

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.cpp, строка 73 · function

```
void FSequencerEntityWalker::Traverse(const ISequencerEntityVisitor & Visitor,TSharedPtr<UE::Sequencer::FViewModel> Item)
```

AST · строки 73–82

```
75 Объявляет — using namespace UE::Sequencer;
77 Объявляет — IOutlinerExtension* OutlinerItem = Item->CastThis<IOutlinerExtension>();
78 Если (!OutlinerItem || !OutlinerItem->IsFilteredOut())
80   Вызывает ConditionallyIntersectModel(Visitor, Item)
```

<a id="sym-1095661"></a>

## FSequencerEntityWalker::ConditionallyIntersectModel

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.cpp, строка 84 · function

```
void FSequencerEntityWalker::ConditionallyIntersectModel(const ISequencerEntityVisitor & Visitor,const TSharedPtr<UE::Sequencer::FViewModel> & DataModel)
```

AST · строки 84–165

```
86 Объявляет — using namespace UE::Sequencer;
88 Объявляет — const ITrackAreaExtension* TrackArea = DataModel->CastThis<ITrackAreaExtension>();
89 Объявляет — const IGeometryExtension* GeometryExtension = DataModel->CastThis<IGeometryExtension>();
90 Если (GeometryExtension && TrackArea)
92   Объявляет — const FTrackAreaParameters TrackAreaParameters = TrackArea->GetTrackAreaParameters();
93   Объявляет — const FVirtualGeometry VirtualGeometry = GeometryExtension->GetVirtualGeometry();
95   Объявляет — const float Height = TrackAreaParameters.LaneType == ETrackAreaLaneType::Nested ? VirtualGeometry.NestedBottom - VirtualGeometry.Top : VirtualGeometry.Height;
99   Объявляет — auto VisitIfOverlaps = [this, &Visitor, &VirtualGeometry, Height] (const TViewModelPtr<ITrackLaneExtension>& InTrackLaneExtension) { const FTrackLaneVirtualAlignment Alignment = InTrackLaneExtension->ArrangeVirtualTrackLaneView(); if (!Alignment.IsVisible()) { return; } const FTrackLaneVerticalArrangement VerticalArrange = Alignment.VerticalAlignment.ArrangeWithin(Height); if (Range.IntersectVertical( VirtualGeometry.Top + VerticalArrange.Offset, VirtualGeometry.Top + VerticalArrange.Offset + VerticalArrange.Height)) { if (Range.Range.Overlaps(Alignment.Range / Range.TickResolution)) { Visitor.VisitDataModel(InTrackLaneExtension.AsModel().Get()); if (TViewModelPtr<FChannelModel> ChannelModel = InTrackLaneExtension.ImplicitCast()) { VisitChannel(Visitor, ChannelModel); } } } };
126   Если (Range.IntersectVertical(VirtualGeometry.Top, VirtualGeometry.Top + Height))
128     Перебор — for (const FViewModelPtr& TopLevelChild : TrackArea->GetTopLevelChildTrackAreaModels())
130       Если (const TViewModelPtr<FLayerBarModel> LayerBarModel = TopLevelChild.ImplicitCast())
132         Вызывает VisitIfOverlaps(LayerBarModel)
136     Перебор — for (const TViewModelPtr<ITrackLaneExtension>& TrackLane : DataModel->GetChildrenOfType<ITrackLaneExtension>(EViewModelListType::TrackArea))
139       Вызывает VisitIfOverlaps(TrackLane)
142     Если (Range.IntersectKeyArea(DataModel, VirtualKeySize.Y))
144       Объявляет — const IOutlinerExtension* OutlinerItem = DataModel->CastThis<IOutlinerExtension>();
145       Объявляет — const bool bIsExpanded = !OutlinerItem || OutlinerItem->IsExpanded();
146       Вызывает VisitAnyChannels(Visitor, DataModel.ToSharedRef(), !bIsExpanded)
152 Объявляет — const IOutlinerExtension* OutlinerExtension = DataModel->CastThis<IOutlinerExtension>();
153 Если (OutlinerExtension == nullptr || OutlinerExtension->IsExpanded())
155   Перебор — for (TSharedPtr<UE::Sequencer::FViewModel> Child : DataModel->GetChildren(EViewModelListType::Outliner))
158     Объявляет — const IOutlinerExtension* OutlinerItem = DataModel->CastThis<IOutlinerExtension>();
159     Если (!OutlinerItem || !OutlinerItem->IsFilteredOut())
161       Вызывает ConditionallyIntersectModel(Visitor, Child)
```

<a id="sym-1095662"></a>

## FSequencerEntityWalker::ConditionallyIntersectModel::__anon0568a6a80102

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.cpp, строка 101 · function

```
FSequencerEntityWalker::ConditionallyIntersectModel::__anon0568a6a80102(const TViewModelPtr<ITrackLaneExtension>& InTrackLaneExtension)
```

Лямбда AST · строки 101–124

```
99 Захват лямбды — [this, &Visitor, &VirtualGeometry, Height]
102 Объявляет — const FTrackLaneVirtualAlignment Alignment = InTrackLaneExtension->ArrangeVirtualTrackLaneView();
103 Если (!Alignment.IsVisible())
105   Завершает вызов без значения
108 Объявляет — const FTrackLaneVerticalArrangement VerticalArrange = Alignment.VerticalAlignment.ArrangeWithin(Height);
110 Если (Range.IntersectVertical( VirtualGeometry.Top + VerticalArrange.Offset, VirtualGeometry.Top + VerticalArrange.Offset + VerticalArrange.Height))
114   Если (Range.Range.Overlaps(Alignment.Range / Range.TickResolution))
116     Вызывает Visitor.VisitDataModel(InTrackLaneExtension.AsModel().Get())
118     Если (TViewModelPtr<FChannelModel> ChannelModel = InTrackLaneExtension.ImplicitCast())
120       Вызывает VisitChannel(Visitor, ChannelModel)
```

<a id="sym-1095663"></a>

## FSequencerEntityWalker::VisitAnyChannels

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.cpp, строка 167 · function

```
void FSequencerEntityWalker::VisitAnyChannels(const ISequencerEntityVisitor & Visitor,const TSharedRef<UE::Sequencer::FViewModel> & InNode,bool bAnyParentCollapsed)
```

AST · строки 167–223

```
169 Объявляет — using namespace UE::Sequencer;
171 Если (!Visitor.CheckEntityMask(ESequencerEntity::Key))
173   Завершает вызов без значения
177 Объявляет — FChannelGroupModel* ChannelGroup = nullptr;
178 Если (FChannelGroupModel* ChannelGroupNode = InNode->CastThis<FChannelGroupModel>())
180   Записывает в ChannelGroup значение ChannelGroupNode
182 Если (ITopLevelChannelHolderExtension* TopLevelChannelHolder = InNode->CastThis<ITopLevelChannelHolderExtension>())
185   Если (auto It = TopLevelChannelHolder->GetTopLevelChannels().IterateSubList<FChannelGroupModel>(); It)
187     Объявляет — const TViewModelPtr<FChannelGroupModel>& TopLevelChannel = *It;
188     Записывает в ChannelGroup значение TopLevelChannel.Get()
192 Если (ChannelGroup)
194   Объявляет — const IOutlinerExtension* OutlinerItem = ChannelGroup->CastThis<IOutlinerExtension>();
195   Если (!OutlinerItem || OutlinerItem->IsFilteredOut() == false)
197     Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannel : ChannelGroup->GetChannels())
199       Если (TViewModelPtr<FChannelModel> Channel = WeakChannel.Pin())
201         Вызывает VisitChannel(Visitor, Channel)
207 Иначе
207   Если (bAnyParentCollapsed)
209     Объявляет — const IOutlinerExtension* OutlinerItem = InNode->CastThis<IOutlinerExtension>();
210     Объявляет — const bool bIsExpanded = !OutlinerItem || OutlinerItem->IsExpanded();
212     Если ((InNode->IsA<FFolderModel>() || InNode->IsA<FObjectBindingModel>()) && !bIsExpanded)
214       Завершает вызов без значения
217     Перебор — for (TSharedPtr<FViewModel> ChildNode : InNode->GetChildren(EViewModelListType::Outliner))
219       Вызывает VisitAnyChannels(Visitor, ChildNode.ToSharedRef(), bAnyParentCollapsed || !bIsExpanded)
```

<a id="sym-1095664"></a>

## FSequencerEntityWalker::VisitChannel

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.cpp, строка 225 · function

```
void FSequencerEntityWalker::VisitChannel(const ISequencerEntityVisitor & Visitor,const UE::Sequencer::TViewModelPtr<UE::Sequencer::FChannelModel> & Channel)
```

AST · строки 225–247

```
227 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
228 Объявляет — const bool bLayerBarsOnly = ModifierKeys.IsControlDown() && ModifierKeys.IsAltDown();
229 Если (bLayerBarsOnly)
231   Завершает вызов без значения
234 Объявляет — const UMovieSceneSection* const Section = Channel.IsValid() ? Channel->GetSection() : nullptr;
235 Если (!Section)
237   Завершает вызов без значения
240 Объявляет — const FFrameTime HalfKeySizeFrames = (VirtualKeySize.X*.5f) * Range.TickResolution;
241 Объявляет — const FFrameTime RangeStartFrame = Range.Range.GetLowerBoundValue() * Range.TickResolution;
242 Объявляет — const FFrameTime RangeEndFrame = Range.Range.GetUpperBoundValue() * Range.TickResolution;
244 Объявляет — TRange<FFrameNumber> VisitRangeFrames( (RangeStartFrame-HalfKeySizeFrames).CeilToFrame(), (RangeEndFrame+HalfKeySizeFrames).FloorToFrame() );
245 Записывает в VisitRangeFrames значение TRange<FFrameNumber>::Intersection(Section->GetRange(), VisitRangeFrames)
246 Вызывает Visitor.VisitKeys(Channel, VisitRangeFrames)
```

<a id="sym-1095665"></a>

## ISequencerEntityVisitor::ISequencerEntityVisitor

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.h, строка 42 · function

```
ISequencerEntityVisitor::ISequencerEntityVisitor(uint32 InEntityMask=ESequencerEntity::Everything)
```

AST · строки 42–42

```
42 Инициализирует — : EntityMask(InEntityMask)
42 Пустое тело функции.
```

<a id="sym-1095666"></a>

## ISequencerEntityVisitor::VisitKeys

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.h, строка 44 · function

```
void ISequencerEntityVisitor::VisitKeys(const UE::Sequencer::TViewModelPtr<UE::Sequencer::FChannelModel> & Channel,const TRange<FFrameNumber> & VisitRangeFrames) const
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1095667"></a>

## ISequencerEntityVisitor::VisitDataModel

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.h, строка 46 · function

```
void ISequencerEntityVisitor::VisitDataModel(UE::Sequencer::FViewModel * Item) const
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1095668"></a>

## ISequencerEntityVisitor::CheckEntityMask

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.h, строка 49 · function

```
bool ISequencerEntityVisitor::CheckEntityMask(ESequencerEntity::Type Type) const
```

AST · строки 49–49

```
49 Возвращает (EntityMask & Type) != 0
```

<a id="sym-1095669"></a>

## ISequencerEntityVisitor::~ISequencerEntityVisitor

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.h, строка 52 · prototype

```
ISequencerEntityVisitor::~ISequencerEntityVisitor()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1095670"></a>

## FSequencerEntityRange::FSequencerEntityRange

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.h, строка 61 · prototype

```
FSequencerEntityRange::FSequencerEntityRange(const TRange<double> & InRange,FFrameRate InTickResolution)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095654)

<a id="sym-1095671"></a>

## FSequencerEntityRange::FSequencerEntityRange

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.h, строка 62 · prototype

```
FSequencerEntityRange::FSequencerEntityRange(FVector2D TopLeft,FVector2D BottomRight,FFrameRate InTickResolution)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095655)

<a id="sym-1095672"></a>

## FSequencerEntityRange::IntersectSection

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.h, строка 65 · prototype

```
bool FSequencerEntityRange::IntersectSection(const UMovieSceneSection * InSection) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095656)

Комментарий исходника

```
Check whether the specified section intersects the horizontal range
```

<a id="sym-1095673"></a>

## FSequencerEntityRange::IntersectKeyArea

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.h, строка 68 · prototype

```
bool FSequencerEntityRange::IntersectKeyArea(TSharedPtr<UE::Sequencer::FViewModel> InNode,float VirtualKeyHeight) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095657)

Комментарий исходника

```
Check whether the specified node's key area intersects this range
```

<a id="sym-1095674"></a>

## FSequencerEntityRange::IntersectVertical

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.h, строка 71 · prototype

```
bool FSequencerEntityRange::IntersectVertical(float Top,float Bottom) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095658)

Комментарий исходника

```
Check whether the specified vertical range intersects this range
```

<a id="sym-1095675"></a>

## FSequencerEntityWalker::FSequencerEntityWalker

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.h, строка 87 · prototype

```
FSequencerEntityWalker::FSequencerEntityWalker(const FSequencerEntityRange & InRange,FVector2D InVirtualKeySize)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095659)

Комментарий исходника

```
Construction from the range itself, and an optional virtual key size, where key bounds must be taken into consideration
```

<a id="sym-1095676"></a>

## FSequencerEntityWalker::Traverse

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.h, строка 90 · prototype

```
void FSequencerEntityWalker::Traverse(const ISequencerEntityVisitor & Visitor,TSharedPtr<UE::Sequencer::FViewModel> Item)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095660)

Комментарий исходника

```
Visit the specified node (recursively) with this range and a user-supplied visitor
```

<a id="sym-1095677"></a>

## FSequencerEntityWalker::ConditionallyIntersectModel

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.h, строка 95 · prototype

```
void FSequencerEntityWalker::ConditionallyIntersectModel(const ISequencerEntityVisitor & Visitor,const TSharedPtr<UE::Sequencer::FViewModel> & DataModel)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095661)

Комментарий исходника

```
Check whether the specified node intersects the range's vertical space, and visit any keys within it if so
```

<a id="sym-1095678"></a>

## FSequencerEntityWalker::VisitAnyChannels

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.h, строка 97 · prototype

```
void FSequencerEntityWalker::VisitAnyChannels(const ISequencerEntityVisitor & Visitor,const TSharedRef<UE::Sequencer::FViewModel> & InNode,bool bAnyParentCollapsed)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095663)

Комментарий исходника

```
Visit any keys within any key area nodes that belong to the specified node that overlap the range's horizontal space
```

<a id="sym-1095679"></a>

## FSequencerEntityWalker::VisitChannel

Source/Editor/Sequencer/Private/Tools/SequencerEntityVisitor.h, строка 99 · prototype

```
void FSequencerEntityWalker::VisitChannel(const ISequencerEntityVisitor & Visitor,const UE::Sequencer::TViewModelPtr<UE::Sequencer::FChannelModel> & Channel)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095664)

Комментарий исходника

```
Visit any keys within the specified key area that overlap the range's horizontal space
```

<a id="sym-1095680"></a>

## UE::Sequencer::GatherAllSelectedLayerBars

Source/Editor/Sequencer/Private/Tools/SequencerSelectionAlignmentUtils.cpp, строка 21 · function

```
TSet<TViewModelPtr<FLayerBarModel>> UE::Sequencer::GatherAllSelectedLayerBars(const TSharedRef<FSequencerSelection> & InSequencerSelection,TOptional<FFrameNumber> & OutEarliestTime)
```

AST · строки 21–85

```
23 Объявляет — TSet<TViewModelPtr<FLayerBarModel>> LayerBarModels;
25 Объявляет — const int32 OutlinerCount = InSequencerSelection->Outliner.Num();
26 Объявляет — const int32 TrackAreaCount = InSequencerSelection->TrackArea.Num();
28 Вызывает LayerBarModels.Reserve(OutlinerCount + TrackAreaCount)
30 Перебор — for (const FViewModelPtr& ViewModel : InSequencerSelection->Outliner)
32   Объявляет — const TViewModelPtr<ITrackAreaExtension> Track = ViewModel.ImplicitCast();
33   Если (!Track.IsValid())
35     Переходит к следующей итерации — continue;
38   Перебор — for (const FViewModelPtr& TrackAreaModel : Track->GetTopLevelChildTrackAreaModels())
40     Если (const TViewModelPtr<FLayerBarModel> LayerBarModel = TrackAreaModel.ImplicitCast())
42       Вызывает LayerBarModels.Add(LayerBarModel)
46   Перебор — for (const TViewModelPtr<FLayerBarModel>& LayerBarModel : Track->GetTrackAreaModelListAs<FLayerBarModel>())
48     Вызывает LayerBarModels.Add(LayerBarModel)
52 Перебор — for (const FViewModelPtr& ViewModel : InSequencerSelection->TrackArea)
54   Если (const TViewModelPtr<FLayerBarModel> LayerBarModel = ViewModel.ImplicitCast())
56     Вызывает LayerBarModels.Add(LayerBarModel)
61 Перебор — for (const TViewModelPtr<FLayerBarModel>& InLayerBarModel : LayerBarModels)
63   Объявляет — const TViewModelPtr<IOutlinerExtension> OutlinerExtension = InLayerBarModel->GetLinkedOutlinerItem();
64   Если (!OutlinerExtension.IsValid())
66     Переходит к следующей итерации — continue;
69   Перебор — for (const TViewModelPtr<IOutlinerExtension>& ChildOutlinerExtension : OutlinerExtension.AsModel()->GetDescendantsOfType<IOutlinerExtension>())
71     Если (InSequencerSelection->Outliner.IsSelected(ChildOutlinerExtension))
73       Возвращает {}
77   Объявляет — const FFrameNumber ThisTime = InLayerBarModel->ComputeRange().GetLowerBoundValue();
78   Если (!OutEarliestTime.IsSet() || ThisTime < OutEarliestTime.GetValue())
80     Записывает в OutEarliestTime значение ThisTime
84 Возвращает MoveTemp(LayerBarModels)
```

<a id="sym-1095681"></a>

## UE::Sequencer::GatherAllSelectedSections

Source/Editor/Sequencer/Private/Tools/SequencerSelectionAlignmentUtils.cpp, строка 87 · function

```
TSet<TViewModelPtr<FSectionModel>> UE::Sequencer::GatherAllSelectedSections(const TSharedRef<FSequencerSelection> & InSequencerSelection,TOptional<FFrameNumber> & OutEarliestTime)
```

AST · строки 87–108

```
89 Объявляет — TSet<TViewModelPtr<FSectionModel>> SectionModels;
91 Вызывает SectionModels.Reserve(InSequencerSelection->TrackArea.Num())
93 Перебор — for (const FViewModelPtr& ViewModel : InSequencerSelection->TrackArea)
95   Если (const TViewModelPtr<FSectionModel> SectionModel = ViewModel.ImplicitCast())
97     Вызывает SectionModels.Add(SectionModel)
99     Объявляет — const FFrameNumber ThisTime = SectionModel->GetLayerBarRange().GetLowerBoundValue();
100     Если (!OutEarliestTime.IsSet() || ThisTime < OutEarliestTime.GetValue())
102       Записывает в OutEarliestTime значение ThisTime
107 Возвращает MoveTemp(SectionModels)
```

<a id="sym-1095682"></a>

## UE::Sequencer::GatherAllSelectedKeyframes

Source/Editor/Sequencer/Private/Tools/SequencerSelectionAlignmentUtils.cpp, строка 110 · function

```
TSet<FKeyHandle> UE::Sequencer::GatherAllSelectedKeyframes(const TSharedRef<FSequencerSelection> & InSequencerSelection,TOptional<FFrameNumber> & OutEarliestTime)
```

AST · строки 110–136

```
112 Объявляет — TSet<FKeyHandle> OutKeyframes;
114 Перебор — for (const FKeyHandle KeyHandle : InSequencerSelection->KeySelection)
116   Если (const TSharedPtr<FChannelModel> ChannelModel = InSequencerSelection->KeySelection.GetModelForKey(KeyHandle))
118     Если (const TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea())
120       Объявляет — UMovieSceneSection* const Section = ChannelModel->GetSection();
121       Если (IsValid(Section) && !Section->IsReadOnly())
123         Вызывает OutKeyframes.Add(KeyHandle)
125         Объявляет — const FFrameNumber ThisTime = KeyArea->GetKeyTime(KeyHandle);
126         Если (!OutEarliestTime.IsSet() || ThisTime < OutEarliestTime.GetValue())
128           Записывает в OutEarliestTime значение ThisTime
135 Возвращает MoveTemp(OutKeyframes)
```

<a id="sym-1095683"></a>

## FSequencerSelectionAlignmentUtils::CanAlignSelection

Source/Editor/Sequencer/Private/Tools/SequencerSelectionAlignmentUtils.cpp, строка 142 · function

```
bool FSequencerSelectionAlignmentUtils::CanAlignSelection(const ISequencer & InSequencer)
```

AST · строки 142–175

```
144 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = InSequencer.GetViewModel();
145 Если (!ViewModel.IsValid())
147   Возвращает false
150 Объявляет — const TSharedPtr<FSequencerSelection> SequencerSelection = ViewModel->GetSelection();
151 Если (!SequencerSelection.IsValid())
153   Возвращает false
156 Объявляет — const TSharedRef<FSequencerSelection> SequencerSelectionRef = SequencerSelection.ToSharedRef();
158 Объявляет — TOptional<FFrameNumber> EarliestLayerBarTime;
159 Объявляет — const TSet<TViewModelPtr<FLayerBarModel>> LayerBarModels = GatherAllSelectedLayerBars(SequencerSelectionRef, EarliestLayerBarTime);
161 Объявляет — TOptional<FFrameNumber> EarliestSectionTime;
162 Объявляет — const TSet<TViewModelPtr<FSectionModel>> SectionModels = GatherAllSelectedSections(SequencerSelectionRef, EarliestSectionTime);
164 Объявляет — TOptional<FFrameNumber> EarliestKeyframeTime;
165 Объявляет — const TSet<FKeyHandle> KeyframeModels = GatherAllSelectedKeyframes(SequencerSelectionRef, EarliestKeyframeTime);
167 Объявляет — const bool bIsLayerBarOrSection = EarliestLayerBarTime.IsSet() || EarliestSectionTime.IsSet();
168 Объявляет — const bool bNoLayerBarOrSection = !EarliestLayerBarTime.IsSet() && !EarliestSectionTime.IsSet();
169 Объявляет — const int32 KeyFrameCount = KeyframeModels.Num();
173 Возвращает (bIsLayerBarOrSection && KeyFrameCount == 0) || (bNoLayerBarOrSection && KeyFrameCount > 0)
```

<a id="sym-1095684"></a>

## FSequencerSelectionAlignmentUtils::AlignSelectionToTime

Source/Editor/Sequencer/Private/Tools/SequencerSelectionAlignmentUtils.cpp, строка 177 · function

```
void FSequencerSelectionAlignmentUtils::AlignSelectionToTime(const ISequencer & InSequencer,const FQualifiedFrameTime & InFrameTime,const bool bInTransact)
```

AST · строки 177–250

```
179 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = InSequencer.GetViewModel();
180 Если (!ViewModel.IsValid())
182   Завершает вызов без значения
185 Объявляет — const TSharedPtr<FSequencerSelection> SequencerSelection = ViewModel->GetSelection();
186 Если (!SequencerSelection.IsValid())
188   Завершает вызов без значения
191 Объявляет — const TSharedRef<FSequencerSelection> SequencerSelectionRef = SequencerSelection.ToSharedRef();
193 Объявляет — TOptional<FFrameNumber> EarliestLayerBarTime;
194 Объявляет — const TSet<TViewModelPtr<FLayerBarModel>> LayerBarModels = GatherAllSelectedLayerBars(SequencerSelectionRef, EarliestLayerBarTime);
196 Объявляет — TOptional<FFrameNumber> EarliestSectionTime;
197 Объявляет — const TSet<TViewModelPtr<FSectionModel>> SectionModels = GatherAllSelectedSections(SequencerSelectionRef, EarliestSectionTime);
199 Объявляет — const FFrameNumber FrameNumber = InFrameTime.Time.FrameNumber;
200 Объявляет — const bool bIsLayerBarOrSection = EarliestLayerBarTime.IsSet() || EarliestSectionTime.IsSet();
201 Объявляет — const bool bNoLayerBarOrSection = !EarliestLayerBarTime.IsSet() && !EarliestSectionTime.IsSet();
202 Объявляет — const int32 KeyFrameCount = SequencerSelection->KeySelection.Num();
204 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "AlignToPlayhead", "Align to Playhead"), bInTransact);
208 Если (bIsLayerBarOrSection && KeyFrameCount == 0)
210   Перебор — for (const TViewModelPtr<FLayerBarModel>& LayerBarModel : LayerBarModels)
212     Объявляет — const FFrameNumber RelativeDistance = FrameNumber - LayerBarModel->ComputeRange().GetLowerBoundValue();
213     Вызывает LayerBarModel->Offset(RelativeDistance)
216   Перебор — for (const TViewModelPtr<FSectionModel>& SectionModel : SectionModels)
218     Объявляет — const FFrameNumber RelativeDistance = FrameNumber - SectionModel->GetLayerBarRange().GetLowerBoundValue();
219     Вызывает SectionModel->OffsetLayerBar(RelativeDistance)
224 Иначе
224   Если (bNoLayerBarOrSection && KeyFrameCount > 0)
226     Объявляет — TOptional<FFrameNumber> EarliestKeyframeTime;
227     Объявляет — const TSet<FKeyHandle> Keyframes = GatherAllSelectedKeyframes(SequencerSelectionRef, EarliestKeyframeTime);
228     Если (EarliestKeyframeTime.IsSet())
230       Объявляет — const FFrameNumber RelativeDistance = FrameNumber - EarliestKeyframeTime.GetValue();
232       Перебор — for (const FKeyHandle& Key : Keyframes)
234         Если (const TSharedPtr<FChannelModel> ChannelModel = SequencerSelection->KeySelection.GetModelForKey(Key))
236           Если (const TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea())
238             Объявляет — UMovieSceneSection* const Section = ChannelModel->GetSection();
239             Если (IsValid(Section) && !Section->IsLocked() && Section->TryModify())
241               Объявляет — const FFrameNumber NewTime = RelativeDistance + KeyArea->GetKeyTime(Key);
242               Вызывает KeyArea->SetKeyTime(Key, NewTime)
243               Вызывает Section->ExpandToFrame(NewTime)
```

<a id="sym-1095685"></a>

## FSequencerSelectionAlignmentUtils::AlignSelectionToPlayhead

Source/Editor/Sequencer/Private/Tools/SequencerSelectionAlignmentUtils.cpp, строка 252 · function

```
void FSequencerSelectionAlignmentUtils::AlignSelectionToPlayhead(const ISequencer & InSequencer,const bool bInTransact)
```

AST · строки 252–255

```
254 Вызывает AlignSelectionToTime(InSequencer, InSequencer.GetGlobalTime(), bInTransact)
```

<a id="sym-1095686"></a>

## FSnapGridVisitor::FSnapGridVisitor

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.cpp, строка 20 · function

```
FSnapGridVisitor::FSnapGridVisitor(UE::Sequencer::ISnapCandidate & InCandidate,uint32 EntityMask)
```

AST · строки 20–25

```
21 Инициализирует — : ISequencerEntityVisitor(EntityMask) , Candidate(InCandidate)
24 Вызывает InCandidate.GetCapabilities(Applicability, Capabilities)
```

<a id="sym-1095687"></a>

## FSnapGridVisitor::VisitKeys

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.cpp, строка 27 · function

```
void FSnapGridVisitor::VisitKeys(const UE::Sequencer::TViewModelPtr<UE::Sequencer::FChannelModel> & Channel,const TRange<FFrameNumber> & VisitRangeFrames) const
```

AST · строки 27–71

```
29 Объявляет — using namespace UE::Sequencer;
31 Объявляет — const bool bCallFunction = EnumHasAnyFlags(Capabilities, ISnapCandidate::ESnapCapabilities::IsKeyApplicable);
32 Объявляет — const bool bDefaultState = EnumHasAnyFlags(Applicability, ISnapCandidate::EDefaultApplicability::Keys);
34 Если (!bCallFunction)
36   Если (bDefaultState)
40     Вызывает TimesScratch.Reset()
41     Вызывает Channel->GetKeyArea()->GetKeyInfo(nullptr, &TimesScratch, VisitRangeFrames)
43     Объявляет — const int32 StartNum = Snaps.Num();
44     Объявляет — const int32 NumKeys = TimesScratch.Num();
45     Вызывает Snaps.Reserve(StartNum + NumKeys)
47     Цикл — for (int32 Index = 0; Index < NumKeys; ++Index)
49       Вызывает Snaps.Emplace(FSnapPoint::Key, TimesScratch[Index])
53 Иначе
57   Вызывает HandlesScratch.Reset()
58   Вызывает TimesScratch.Reset()
59   Вызывает Channel->GetKeyArea()->GetKeyInfo(&HandlesScratch, &TimesScratch, VisitRangeFrames)
61   Цикл — for (int32 Index = 0; Index < HandlesScratch.Num(); ++Index)
63     Объявляет — FKeyHandle KeyHandle = HandlesScratch[Index];
65     Если (Candidate.IsKeyApplicable(KeyHandle, Channel))
67       Вызывает Snaps.Add(FSnapPoint{ FSnapPoint::Key, TimesScratch[Index] })
```

<a id="sym-1095688"></a>

## FSnapGridVisitor::VisitDataModel

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.cpp, строка 73 · function

```
void FSnapGridVisitor::VisitDataModel(UE::Sequencer::FViewModel * DataModel) const
```

AST · строки 73–81

```
75 Объявляет — using namespace UE::Sequencer;
77 Если (ISnappableExtension* Snappable = DataModel->CastThis<ISnappableExtension>())
79   Вызывает Snappable->AddToSnapField(Candidate, *const_cast<FSnapGridVisitor*>(this))
```

<a id="sym-1095689"></a>

## FSnapGridVisitor::AddSnapPoint

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.cpp, строка 83 · function

```
void FSnapGridVisitor::AddSnapPoint(const UE::Sequencer::FSnapPoint & SnapPoint)
```

Передаёт управление Snaps.Emplace с аргументами SnapPoint. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Snaps.Emplace(SnapPoint)
```

<a id="sym-1095690"></a>

## FSequencerSnapField::FSequencerSnapField

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.cpp, строка 98 · function

```
FSequencerSnapField::FSequencerSnapField(const FSequencer & InSequencer,UE::Sequencer::ISnapCandidate & Candidate,uint32 EntityMask)
```

AST · строки 98–102

```
100 Вызывает Initialize(InSequencer, Candidate, EntityMask)
101 Вызывает Finalize()
```

<a id="sym-1095691"></a>

## FSequencerSnapField::AddExplicitSnap

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.cpp, строка 104 · function

```
void FSequencerSnapField::AddExplicitSnap(UE::Sequencer::FSnapPoint InSnap)
```

AST · строки 104–111

```
106 Если (InSnap.Weighting == 1.f && InSnap.Type != UE::Sequencer::FSnapPoint::Key)
108   Записывает в InSnap.Weighting значение 10.f
110 Вызывает SortedSnaps.Add(InSnap)
```

<a id="sym-1095692"></a>

## FSequencerSnapField::Initialize

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.cpp, строка 113 · function

```
void FSequencerSnapField::Initialize(const FSequencer & InSequencer,UE::Sequencer::ISnapCandidate & Candidate,uint32 EntityMask)
```

AST · строки 113–180

```
115 Объявляет — using namespace UE::Sequencer;
117 Объявляет — TViewModelPtr<IClockExtension> Extension = InSequencer.GetViewModel()->GetRootSequenceModel().ImplicitCast();
118 Если (Extension.IsValid() && Extension->SupportsSnapping())
120   Записывает в ClockExtension значение Extension
123 Объявляет — TSharedPtr<SOutlinerView> TreeView = InSequencer.GetUnderlyingSequencerWidget()->GetTreeView();
125 Объявляет — TArray<TViewModelPtr<IOutlinerExtension>> VisibleItems;
126 Вызывает TreeView->GetVisibleItems(VisibleItems)
128 Объявляет — TRange<double> ViewRange = InSequencer.GetViewRange();
129 Объявляет — FSequencerEntityWalker Walker( FSequencerEntityRange(ViewRange, InSequencer.GetFocusedTickResolution()), FVector2D(SequencerSectionConstants::KeySize));
134 Объявляет — FSnapGridVisitor Visitor(Candidate, EntityMask);
135 Перебор — for (const TViewModelPtr<IOutlinerExtension>& Item : VisibleItems)
137   Вызывает Walker.Traverse(Visitor, Item)
141 Объявляет — TRange<FFrameNumber> PlaybackRange = InSequencer.GetFocusedMovieSceneSequence()->GetMovieScene()->GetPlaybackRange();
142 Если (UE::MovieScene::DiscreteSize(PlaybackRange) > 0)
144   Вызывает Visitor.Snaps.Emplace(FSnapPoint{ FSnapPoint::PlaybackRange, UE::MovieScene::DiscreteInclusiveLower(PlaybackRange)})
145   Вызывает Visitor.Snaps.Emplace(FSnapPoint{ FSnapPoint::PlaybackRange, UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange)})
149 Вызывает Visitor.Snaps.Emplace(FSnapPoint{ FSnapPoint::CurrentTime, InSequencer.GetLocalTime().Time.FrameNumber })
152 Объявляет — TRange<FFrameNumber> SelectionRange = InSequencer.GetFocusedMovieSceneSequence()->GetMovieScene()->GetSelectionRange();
153 Если (UE::MovieScene::DiscreteSize(SelectionRange) > 0)
155   Вызывает Visitor.Snaps.Emplace(FSnapPoint{ FSnapPoint::InOutRange, UE::MovieScene::DiscreteInclusiveLower(SelectionRange)})
156   Вызывает Visitor.Snaps.Emplace(FSnapPoint{ FSnapPoint::InOutRange, UE::MovieScene::DiscreteExclusiveUpper(SelectionRange) - 1})
159 Если (InSequencer.GetSequencerSettings()->GetShowMarkedFrames())
162   Перебор — for (const FMovieSceneMarkedFrame& MarkedFrame : InSequencer.GetFocusedMovieSceneSequence()->GetMovieScene()->GetMarkedFrames())
164     Вызывает Visitor.Snaps.Emplace( FSnapPoint{ FSnapPoint::Mark, MarkedFrame.FrameNumber } )
168   Перебор — for (const FMovieSceneMarkedFrame& MarkedFrame : InSequencer.GetGlobalMarkedFrames())
170     Вызывает Visitor.Snaps.Emplace(FSnapPoint{ FSnapPoint::Mark, MarkedFrame.FrameNumber })
175 Вызывает Visitor.Snaps.ToArray(SortedSnaps)
177 Записывает в TickResolution значение InSequencer.GetFocusedTickResolution()
178 Записывает в DisplayRate значение InSequencer.GetFocusedDisplayRate()
179 Записывает в ScrubStyle значение InSequencer.GetScrubStyle()
```

<a id="sym-1095693"></a>

## FSequencerSnapField::Finalize

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.cpp, строка 182 · function

```
void FSequencerSnapField::Finalize()
```

AST с фрагментами · строки 182–218

```
184 Объявляет — using namespace UE::Sequencer;
187 Вызывает SortedSnaps.Sort([](const FSnapPoint& A, const FSnapPoint& B){ return A.Time < B.Time; })
192 Объявляет — const int32 NumSnaps = SortedSnaps.Num();
194 Объявляет — TArray<FSnapPoint> FinalSnaps;
195 Вызывает FinalSnaps.Reserve(NumSnaps)
197 Объявляет — const FSnapPoint* const RESTRICT Snaps = SortedSnaps.GetData();
200 Цикл — for (int32 Index = 0; Index < NumSnaps; /* incremented inside inner loop */)
202   Объявляет — const FFrameNumber CurrentTime = SortedSnaps[Index].Time;
204   Объявляет — FSnapPoint FinalSnap = Snaps[Index];
205   Записывает в FinalSnap.Weighting значение 0.f
208   Цикл — for ( ; Index < NumSnaps && Snaps[Index].Time == CurrentTime; ++Index)
210     Обновляет FinalSnap.Weighting операцией += с Snaps[Index].Weighting
213   Вызывает FinalSnaps.Add(FinalSnap)
216 Вызывает FinalSnaps.Shrink()
217 Вызывает Swap(FinalSnaps, SortedSnaps)
```

<a id="sym-1095694"></a>

## FSequencerSnapField::Finalize::__anonc32619b10102

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.cpp, строка 187 · function

```
FSequencerSnapField::Finalize::__anonc32619b10102(const FSnapPoint& A, const FSnapPoint& B)
```

Лямбда AST · строки 187–189

```
187 Захват лямбды — []
188 Возвращает A.Time < B.Time
```

<a id="sym-1095695"></a>

## FSequencerSnapField::Snap

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.cpp, строка 220 · function

```
TOptional<FSequencerSnapField::FSnapResult> FSequencerSnapField::Snap(const FFrameTime & InTime,const FFrameTime & Threshold) const
```

AST · строки 220–283

```
222 Объявляет — int32 Min = 0;
223 Объявляет — int32 Max = SortedSnaps.Num();
226 Цикл — for ( ; Min != Max ; )
228   Объявляет — int32 SearchIndex = Min + (Max - Min) / 2;
230   Объявляет — UE::Sequencer::FSnapPoint ProspectiveSnap = SortedSnaps[SearchIndex];
231   Если (ProspectiveSnap.Time > InTime + Threshold)
233     Записывает в Max значение SearchIndex
235   Иначе
235     Если (ProspectiveSnap.Time < InTime - Threshold)
237       Записывает в Min значение SearchIndex + 1
239     Иначе
243       Объявляет — float SnapWeight = 0.f;
244       Объявляет — FFrameTime SnapDelta = ProspectiveSnap.Time - InTime;
247       Цикл — for (int32 FwdIndex = SearchIndex; FwdIndex < Max && SortedSnaps[FwdIndex].Time < InTime + Threshold; ++FwdIndex)
249         Объявляет — FFrameTime ThisSnapDelta = InTime - SortedSnaps[FwdIndex].Time;
250         Объявляет — float ThisSnapWeight = SortedSnaps[FwdIndex].Weighting;
251         Если (ThisSnapWeight > SnapWeight || (ThisSnapWeight == SnapWeight && FMath::Abs(ThisSnapDelta) < FMath::Abs(SnapDelta)))
253           Записывает в SnapDelta значение ThisSnapDelta
254           Записывает в SnapWeight значение ThisSnapWeight
255           Записывает в ProspectiveSnap значение SortedSnaps[FwdIndex]
260       Цикл — for (int32 BckIndex = SearchIndex-1; BckIndex >= Min && SortedSnaps[BckIndex].Time > InTime - Threshold; --BckIndex)
262         Объявляет — FFrameTime ThisSnapDelta = InTime - SortedSnaps[BckIndex].Time;
263         Объявляет — float ThisSnapWeight = SortedSnaps[BckIndex].Weighting;
264         Если (ThisSnapWeight > SnapWeight || (ThisSnapWeight == SnapWeight && FMath::Abs(ThisSnapDelta) < FMath::Abs(SnapDelta)))
266           Записывает в SnapDelta значение ThisSnapDelta
267           Записывает в SnapWeight значение ThisSnapWeight
268           Записывает в ProspectiveSnap значение SortedSnaps[BckIndex]
272       Если (SnapWeight != 0.f)
274         Объявляет — FSnapResult Result = { InTime, ProspectiveSnap.Time, ProspectiveSnap.Weighting };
275         Возвращает Result
278       Выходит из ближайшего цикла или switch — break;
282 Возвращает TOptional<FSequencerSnapField::FSnapResult>()
```

<a id="sym-1095696"></a>

## FSequencerSnapField::Snap

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.cpp, строка 285 · function

```
TOptional<FSequencerSnapField::FSnapResult> FSequencerSnapField::Snap(const TArray<FFrameTime> & InTimes,const FFrameTime & Threshold) const
```

AST · строки 285–346

```
287 Объявляет — TOptional<FSnapResult> ProspectiveSnap;
289 Объявляет — const FFrameTime IntervalSnapThreshold = FFrameTime::FromDecimal((TickResolution / DisplayRate).AsDecimal());
290 Объявляет — int32 NumSnaps = 0;
291 Объявляет — float MaxSnapWeight = 0.f;
292 Перебор — for (FFrameTime Time : InTimes)
294   Объявляет — TOptional<FSnapResult> ThisSnap;
296   Если (bSnapToLikeTypes)
298     Записывает в ThisSnap значение Snap(Time, FMath::Max(IntervalSnapThreshold, Threshold))
301   Если (ClockExtension.IsValid() && ClockExtension->ShouldSnapFrameTime())
303     Объявляет — FFrameNumber ClockSnapTime = ClockExtension->SnapFrameTime(Time).FrameNumber;
304     Если (ClockSnapTime != Time)
306       Если (ThisSnap.IsSet())
308         Записывает в ThisSnap->SnappedTime значение ClockSnapTime
310       Иначе
312         Записывает в ThisSnap значение { Time, ClockSnapTime, 1.f }
317   Объявляет — const bool bShouldTrySnappingToInterval = !bSnapToLikeTypes || IntervalSnapThreshold > Threshold;
318   Если (bSnapToInterval || bShouldTrySnappingToInterval)
320     Объявляет — FFrameTime ThisTime = ThisSnap.IsSet() ? ThisSnap->SnappedTime : Time;
321     Объявляет — FFrameTime IntervalTime = FFrameRate::TransformTime(ThisTime, TickResolution, DisplayRate);
322     Объявляет — FFrameNumber PlayIntervalTime = IntervalTime.RoundToFrame();
323     Объявляет — FFrameNumber IntervalSnap = FFrameRate::TransformTime(PlayIntervalTime, DisplayRate, TickResolution).FloorToFrame();
325     Объявляет — FFrameTime ThisSnapAmount = IntervalSnap - ThisTime;
326     Объявляет — bool bSnapToLikeTypesHasPriority = ThisSnap.IsSet() && FMath::Abs(ThisTime - Time) <= FMath::Abs(IntervalSnap - Time);
327     Если (!bSnapToLikeTypesHasPriority && FMath::Abs(ThisSnapAmount) <= IntervalSnapThreshold)
329       Записывает в ThisSnap значение { Time, IntervalSnap, 1.f }
333   Если (!ThisSnap.IsSet())
335     Переходит к следующей итерации — continue;
338   Если (!ProspectiveSnap.IsSet() || ThisSnap->SnappedWeight > MaxSnapWeight)
340     Записывает в ProspectiveSnap значение ThisSnap
341     Записывает в MaxSnapWeight значение ThisSnap->SnappedWeight
345 Возвращает ProspectiveSnap
```

<a id="sym-1095697"></a>

## FSequencerSnapField::FSequencerSnapField

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.h, строка 36 · function

```
FSequencerSnapField::FSequencerSnapField()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1095698"></a>

## FSequencerSnapField::FSequencerSnapField

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.h, строка 39 · prototype

```
FSequencerSnapField::FSequencerSnapField(const FSequencer & InSequencer,UE::Sequencer::ISnapCandidate & Candidate,uint32 EntityMask=ESequencerEntity::Everything)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095690)

Комментарий исходника

```
Construction from a sequencer and a snap canidate implementation. Optionally provide an entity mask to completely ignore some entity types
```

<a id="sym-1095699"></a>

## FSequencerSnapField::Initialize

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.h, строка 41 · prototype

```
void FSequencerSnapField::Initialize(const FSequencer & InSequencer,UE::Sequencer::ISnapCandidate & Candidate,uint32 EntityMask=ESequencerEntity::Everything)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095692)

<a id="sym-1095700"></a>

## FSequencerSnapField::AddExplicitSnap

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.h, строка 43 · prototype

```
void FSequencerSnapField::AddExplicitSnap(UE::Sequencer::FSnapPoint InSnap)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095691)

<a id="sym-1095701"></a>

## FSequencerSnapField::Finalize

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.h, строка 45 · prototype

```
void FSequencerSnapField::Finalize()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095693)

<a id="sym-1095702"></a>

## FSequencerSnapField::SetSnapToInterval

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.h, строка 47 · function

```
void FSequencerSnapField::SetSnapToInterval(bool bInSnapToInterval)
```

Выполняет присваивание bSnapToInterval из bInSnapToInterval. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в bSnapToInterval значение bInSnapToInterval
```

<a id="sym-1095703"></a>

## FSequencerSnapField::SetSnapToLikeTypes

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.h, строка 49 · function

```
void FSequencerSnapField::SetSnapToLikeTypes(bool bInSnapToLikeTypes)
```

Выполняет присваивание bSnapToLikeTypes из bInSnapToLikeTypes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в bSnapToLikeTypes значение bInSnapToLikeTypes
```

<a id="sym-1095704"></a>

## FSequencerSnapField::Snap

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.h, строка 52 · prototype

```
TOptional<FSnapResult> FSequencerSnapField::Snap(const FFrameTime & InTime,const FFrameTime & Threshold) const
```

Комментарий исходника

```
Snap the specified time to this field with the given threshold
```

<a id="sym-1095705"></a>

## FSequencerSnapField::Snap

Source/Editor/Sequencer/Private/Tools/SequencerSnapField.h, строка 55 · prototype

```
TOptional<FSnapResult> FSequencerSnapField::Snap(const TArray<FFrameTime> & InTimes,const FFrameTime & Threshold) const
```

Комментарий исходника

```
Snap the specified times to this field with the given threshold. Will return the closest snap value of the entire intersection.
```

<a id="sym-1095706"></a>

## FTrailCategoryRegistry::SetCategoryVisible

Source/Editor/Sequencer/Private/Tools/TrailCategory.cpp, строка 7 · function

```
void FTrailCategoryRegistry::SetCategoryVisible(ETrailCategory Category,bool bVisible)
```

AST · строки 7–17

```
9 Если (bVisible)
11   Обновляет VisibleCategories операцией |= с Category
13 Иначе
15   Обновляет VisibleCategories операцией &= с ~Category
```

<a id="sym-1095707"></a>

## FTrailCategoryRegistry::IsCategoryVisible

Source/Editor/Sequencer/Private/Tools/TrailCategory.cpp, строка 19 · function

```
bool FTrailCategoryRegistry::IsCategoryVisible(ETrailCategory Category)
```

Возвращает результат EnumHasAnyFlags с аргументами VisibleCategories, Category. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает EnumHasAnyFlags(VisibleCategories, Category)
```

<a id="sym-1095708"></a>

## FTrailCategoryRegistry::GetVisibleCategories

Source/Editor/Sequencer/Private/Tools/TrailCategory.cpp, строка 24 · function

```
ETrailCategory FTrailCategoryRegistry::GetVisibleCategories()
```

AST · строки 24–27

```
26 Возвращает VisibleCategories
```

<a id="sym-1095709"></a>

## UMoveSequencerTimeSliderViewportInteraction::UMoveSequencerTimeSliderViewportInteraction

Source/Editor/Sequencer/Private/ViewportInteractions/MoveSequencerTimeSliderViewportInteraction.cpp, строка 12 · function

```
UMoveSequencerTimeSliderViewportInteraction::UMoveSequencerTimeSliderViewportInteraction()
```

AST · строки 12–33

```
14 Записывает в InteractionName значение TEXT("SequencerTimeSliderInteraction")
16 Если (ensure(ViewportClickDragBehavior.IsValid()))
18   Объявляет — using namespace UE::Editor::ViewportInteractions;
19   Если (FSequencerCommands::IsRegistered())
21     Вызывает ViewportClickDragBehavior->SetBindings({ FButtonBinding(EKeys::LeftMouseButton).Required(false).TriggersStart(), FButtonBinding(EKeys::RightMouseButton).Required(false).TriggersStart(), FButtonBinding(EKeys::MiddleMouseButton).Required(false).TriggersStart(), FButtonBinding(FSequencerCommands::Get().ScrubTimeViewport) })
29     Вызывает ViewportClickDragBehavior->SetDefaultPriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY)
30     Вызывает ViewportClickDragBehavior->SetDragConfirmedPriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY)
```

<a id="sym-1095710"></a>

## UMoveSequencerTimeSliderViewportInteraction::CanBeActivated

Source/Editor/Sequencer/Private/ViewportInteractions/MoveSequencerTimeSliderViewportInteraction.cpp, строка 36 · function

```
bool UMoveSequencerTimeSliderViewportInteraction::CanBeActivated() const
```

AST · строки 36–39

```
38 Возвращает IsEnabled() && EdMode
```

<a id="sym-1095711"></a>

## UMoveSequencerTimeSliderViewportInteraction::OnDragStart

Source/Editor/Sequencer/Private/ViewportInteractions/MoveSequencerTimeSliderViewportInteraction.cpp, строка 41 · function

```
void UMoveSequencerTimeSliderViewportInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

AST · строки 41–70

```
43 Вызывает Super::OnDragStart(InDragStartPos)
45 Если (!EdMode)
47   Завершает вызов без значения
50 Объявляет — const FEditorViewportClient* const Client = GetEditorViewportClient();
51 Если (Client && Client->Viewport && EdMode->IsPressingMoveTimeSlider(Client->Viewport))
53   Вызывает UE::CurveEditor::InputState::SetCommandPressed(FSequencerCommands::Get().ScrubTimeViewport, Client->Viewport, /*bInPressed=*/true)
55   Вызывает SetMouseCursorOverride(EMouseCursor::ResizeLeftRight)
58 Если (TSharedPtr<ISequencer> Sequencer = EdMode->GetFirstActiveSequencer())
60   Записывает в NextPlayerStatus значение Sequencer->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing ? EMovieScenePlayerStatus::Playing : EMovieScenePlayerStatus::Stopped
64   Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Scrubbing)
65   Вызывает Sequencer->OnBeginScrubbingEvent().Broadcast()
67   Записывает в AccumulatedChange значение 0.0f
68   Записывает в StartingFrame значение Sequencer->GetLocalTime().Time
```

<a id="sym-1095712"></a>

## UMoveSequencerTimeSliderViewportInteraction::OnDragDelta

Source/Editor/Sequencer/Private/ViewportInteractions/MoveSequencerTimeSliderViewportInteraction.cpp, строка 72 · function

```
void UMoveSequencerTimeSliderViewportInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

AST · строки 72–112

```
74 Объявляет — FEditorViewportClient* Client = GetEditorViewportClient();
75 Если (!Client)
77   Завершает вызов без значения
80 Если (!EdMode)
82   Завершает вызов без значения
85 Объявляет — const TSharedPtr<ISequencer> ActiveSequencer = EdMode->GetFirstActiveSequencer();
86 Если (!ActiveSequencer)
88   Завершает вызов без значения
91 Объявляет — FIntPoint Origin, Size;
92 Вызывает Client->GetViewportDimensions(Origin, Size)
93 Если (Size.X == 0.0f)
95   Завершает вызов без значения
98 Объявляет — const float ViewPortSize = static_cast<float>(Size.X);
100 Обновляет AccumulatedChange операцией += с InMouseDeltaX
102 Объявляет — const float FloatViewDiff = AccumulatedChange / ViewPortSize;
104 Объявляет — const FFrameRate TickResolution = ActiveSequencer->GetFocusedTickResolution();
105 Объявляет — const FAnimatedRange Range = ActiveSequencer->GetViewRange();
106 Объявляет — const TRange<FFrameNumber> ViewRange(TickResolution.AsFrameNumber(Range.GetLowerBoundValue()), TickResolution.AsFrameNumber(Range.GetUpperBoundValue()));
107 Объявляет — FFrameNumber FrameDiff = ViewRange.Size<FFrameNumber>() * FloatViewDiff;
109 Объявляет — FFrameTime SnappedTime = StartingFrame + FrameDiff;
110 Вызывает ActiveSequencer->SnapSequencerTime(SnappedTime)
111 Вызывает ActiveSequencer->SetLocalTime(SnappedTime)
```

<a id="sym-1095713"></a>

## UMoveSequencerTimeSliderViewportInteraction::OnDragEnd

Source/Editor/Sequencer/Private/ViewportInteractions/MoveSequencerTimeSliderViewportInteraction.cpp, строка 114 · function

```
void UMoveSequencerTimeSliderViewportInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

AST · строки 114–137

```
116 Вызывает Super::OnDragEnd(InDragEndPos)
118 Если (!EdMode)
120   Завершает вызов без значения
123 Если (const TSharedPtr<ISequencer> ActiveSequencer = EdMode->GetFirstActiveSequencer())
125   Если (NextPlayerStatus == EMovieScenePlayerStatus::Stopped)
129     Вызывает ActiveSequencer->Pause()
131   Иначе
133     Вызывает ActiveSequencer->SetPlaybackStatus(NextPlayerStatus)
135   Вызывает ActiveSequencer->OnEndScrubbingEvent().Broadcast()
```

<a id="sym-1095714"></a>

## UMoveSequencerTimeSliderViewportInteraction::UMoveSequencerTimeSliderViewportInteraction

Source/Editor/Sequencer/Private/ViewportInteractions/MoveSequencerTimeSliderViewportInteraction.h, строка 21 · prototype

```
UMoveSequencerTimeSliderViewportInteraction::UMoveSequencerTimeSliderViewportInteraction()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095709)

<a id="sym-1095715"></a>

## UMoveSequencerTimeSliderViewportInteraction::CanBeActivated

Source/Editor/Sequencer/Private/ViewportInteractions/MoveSequencerTimeSliderViewportInteraction.h, строка 23 · prototype

```
bool UMoveSequencerTimeSliderViewportInteraction::CanBeActivated() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095710)

<a id="sym-1095716"></a>

## UMoveSequencerTimeSliderViewportInteraction::OnDragStart

Source/Editor/Sequencer/Private/ViewportInteractions/MoveSequencerTimeSliderViewportInteraction.h, строка 24 · prototype

```
void UMoveSequencerTimeSliderViewportInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095711)

<a id="sym-1095717"></a>

## UMoveSequencerTimeSliderViewportInteraction::OnDragDelta

Source/Editor/Sequencer/Private/ViewportInteractions/MoveSequencerTimeSliderViewportInteraction.h, строка 25 · prototype

```
void UMoveSequencerTimeSliderViewportInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095712)

<a id="sym-1095718"></a>

## UMoveSequencerTimeSliderViewportInteraction::OnDragEnd

Source/Editor/Sequencer/Private/ViewportInteractions/MoveSequencerTimeSliderViewportInteraction.h, строка 26 · prototype

```
void UMoveSequencerTimeSliderViewportInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095713)

<a id="sym-1095719"></a>

## UE::Sequencer::SPinColumnWidget::OnToggleOperationComplete

Source/Editor/Sequencer/Private/Widgets/OutlinerColumns/SPinColumnWidget.cpp, строка 14 · function

```
void UE::Sequencer::SPinColumnWidget::OnToggleOperationComplete()
```

Передаёт управление RefreshSequencerTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–18

```
17 Вызывает RefreshSequencerTree()
```

<a id="sym-1095720"></a>

## UE::Sequencer::SPinColumnWidget::Construct

Source/Editor/Sequencer/Private/Widgets/OutlinerColumns/SPinColumnWidget.cpp, строка 20 · function

```
void UE::Sequencer::SPinColumnWidget::Construct(const FArguments & InArgs,const TWeakPtr<IOutlinerColumn> InWeakOutlinerColumn,const FCreateOutlinerColumnParams & InParams)
```

AST · строки 20–30

```
22 Вызывает SetToolTipText(LOCTEXT("PinTooltip", "Pin this track and force it to always stay at the top of the list.\n\n" "Saved with the asset."))
25 Вызывает SColumnToggleWidget::Construct( SColumnToggleWidget::FArguments(), InWeakOutlinerColumn, InParams )
```

<a id="sym-1095721"></a>

## UE::Sequencer::SPinColumnWidget::IsActive

Source/Editor/Sequencer/Private/Widgets/OutlinerColumns/SPinColumnWidget.cpp, строка 32 · function

```
bool UE::Sequencer::SPinColumnWidget::IsActive() const
```

AST · строки 32–45

```
34 Объявляет — TSharedPtr<FEditorViewModel> Editor = WeakEditor.Pin();
35 Если (Editor)
37   Объявляет — FPinEditorExtension* PinEditorExtension = Editor->CastDynamic<FPinEditorExtension>();
38   Если (PinEditorExtension)
40     Возвращает PinEditorExtension->IsNodePinned(WeakOutlinerExtension)
44 Возвращает false
```

<a id="sym-1095722"></a>

## UE::Sequencer::SPinColumnWidget::SetIsActive

Source/Editor/Sequencer/Private/Widgets/OutlinerColumns/SPinColumnWidget.cpp, строка 47 · function

```
void UE::Sequencer::SPinColumnWidget::SetIsActive(const bool bInIsActive)
```

AST · строки 47–58

```
49 Объявляет — TSharedPtr<FEditorViewModel> Editor = WeakEditor.Pin();
50 Если (Editor)
52   Объявляет — FPinEditorExtension* PinEditorExtension = Editor->CastDynamic<FPinEditorExtension>();
53   Если (PinEditorExtension)
55     Вызывает PinEditorExtension->SetNodePinned(WeakOutlinerExtension, bInIsActive)
```

<a id="sym-1095723"></a>

## UE::Sequencer::SPinColumnWidget::IsChildActive

Source/Editor/Sequencer/Private/Widgets/OutlinerColumns/SPinColumnWidget.cpp, строка 60 · function

```
bool UE::Sequencer::SPinColumnWidget::IsChildActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–64

```
63 Возвращает false
```

<a id="sym-1095724"></a>

## UE::Sequencer::SPinColumnWidget::GetActiveBrush

Source/Editor/Sequencer/Private/Widgets/OutlinerColumns/SPinColumnWidget.cpp, строка 66 · function

```
const FSlateBrush * UE::Sequencer::SPinColumnWidget::GetActiveBrush() const
```

AST · строки 66–70

```
68 Объявляет — static const FName NAME_PinnedBrush = TEXT("Sequencer.Column.Unpinned");
69 Возвращает FAppStyle::Get().GetBrush(NAME_PinnedBrush)
```

<a id="sym-1095725"></a>

## UE::Sequencer::SPinColumnWidget::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Widgets/OutlinerColumns/SPinColumnWidget.h, строка 19 · function

```
UE::Sequencer::SPinColumnWidget::SLATE_BEGIN_ARGS(SPinColumnWidget)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1095726"></a>

## UE::Sequencer::SPinColumnWidget::SLATE_END_ARGS

Source/Editor/Sequencer/Private/Widgets/OutlinerColumns/SPinColumnWidget.h, строка 20 · prototype

```
UE::Sequencer::SPinColumnWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1095727"></a>

## UE::Sequencer::SPinColumnWidget::OnToggleOperationComplete

Source/Editor/Sequencer/Private/Widgets/OutlinerColumns/SPinColumnWidget.h, строка 27 · prototype

```
void UE::Sequencer::SPinColumnWidget::OnToggleOperationComplete()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095719)

Комментарий исходника

```
Refreshes the Sequencer Tree to update pinned state of items.
```

<a id="sym-1095728"></a>

## UE::Sequencer::SPinColumnWidget::IsActive

Source/Editor/Sequencer/Private/Widgets/OutlinerColumns/SPinColumnWidget.h, строка 32 · prototype

```
bool UE::Sequencer::SPinColumnWidget::IsActive() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095721)

Комментарий исходника

```
Returns whether or not this outliner item is pinned.
```

<a id="sym-1095729"></a>

## UE::Sequencer::SPinColumnWidget::SetIsActive

Source/Editor/Sequencer/Private/Widgets/OutlinerColumns/SPinColumnWidget.h, строка 35 · prototype

```
void UE::Sequencer::SPinColumnWidget::SetIsActive(const bool bInIsActive)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095722)

Комментарий исходника

```
Sets this item as pinned or unpinned. If selected, applies to all selected items.
```

<a id="sym-1095730"></a>

## UE::Sequencer::SPinColumnWidget::IsChildActive

Source/Editor/Sequencer/Private/Widgets/OutlinerColumns/SPinColumnWidget.h, строка 38 · prototype

```
bool UE::Sequencer::SPinColumnWidget::IsChildActive() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095723)

Комментарий исходника

```
Returns whether or not a child of this item is pinned.
```

<a id="sym-1095731"></a>

## UE::Sequencer::SPinColumnWidget::GetActiveBrush

Source/Editor/Sequencer/Private/Widgets/OutlinerColumns/SPinColumnWidget.h, строка 41 · prototype

```
const FSlateBrush * UE::Sequencer::SPinColumnWidget::GetActiveBrush() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095724)

Комментарий исходника

```
Returns the brush to display when this item is pinned.
```

<a id="sym-1095732"></a>

## UE::Sequencer::SConditionIndicatorWidget::Construct

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.cpp, строка 18 · function

```
void UE::Sequencer::SConditionIndicatorWidget::Construct(const FArguments & InArgs,const TWeakPtr<IOutlinerColumn> InWeakOutlinerColumn,const FCreateOutlinerColumnParams & InParams)
```

AST · строки 18–27

```
20 Вызывает SColumnToggleWidget::Construct( SColumnToggleWidget::FArguments(), InWeakOutlinerColumn, InParams )
26 Записывает в WeakConditionStateCacheExtension значение CastViewModel<FConditionStateCacheExtension>(InParams.OutlinerExtension.AsModel()->GetSharedData())
```

<a id="sym-1095733"></a>

## UE::Sequencer::SConditionIndicatorWidget::IsActive

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.cpp, строка 29 · function

```
bool UE::Sequencer::SConditionIndicatorWidget::IsActive() const
```

AST · строки 29–37

```
31 Если (TViewModelPtr<FConditionStateCacheExtension> StateCache = WeakConditionStateCacheExtension.Pin())
33   Возвращает EnumHasAnyFlags(StateCache->GetCachedFlags(ModelID), ECachedConditionState::HasCondition)
36 Возвращает false
```

<a id="sym-1095734"></a>

## UE::Sequencer::SConditionIndicatorWidget::GetActiveBrush

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.cpp, строка 39 · function

```
const FSlateBrush * UE::Sequencer::SConditionIndicatorWidget::GetActiveBrush() const
```

AST · строки 39–43

```
41 Объявляет — static const FName NAME_ConditionBrush = TEXT("Sequencer.Indicator.Condition");
42 Возвращает FAppStyle::Get().GetBrush(NAME_ConditionBrush)
```

<a id="sym-1095735"></a>

## UE::Sequencer::SConditionIndicatorWidget::GetImageColorAndOpacity

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.cpp, строка 45 · function

```
FSlateColor UE::Sequencer::SConditionIndicatorWidget::GetImageColorAndOpacity() const
```

AST · строки 45–81

```
47 Объявляет — FLinearColor OutColor = FLinearColor::Black;
48 Объявляет — TSharedPtr<FEditorViewModel> Editor = WeakEditor.Pin();
49 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = WeakOutlinerExtension.Pin();
51 Объявляет — bool bActive = IsActive();
52 Объявляет — bool bEvaluatingTrue = false;
53 Объявляет — bool bChildHasCondition = false;
54 Объявляет — bool bSectionHasCondition = false;
55 Если (TViewModelPtr<FConditionStateCacheExtension> StateCache = WeakConditionStateCacheExtension.Pin())
57   Записывает в bEvaluatingTrue значение EnumHasAnyFlags(StateCache->GetCachedFlags(ModelID), ECachedConditionState::ConditionEvaluatingTrue)
58   Записывает в bChildHasCondition значение EnumHasAnyFlags(StateCache->GetCachedFlags(ModelID), ECachedConditionState::ChildHasCondition)
59   Записывает в bSectionHasCondition значение EnumHasAnyFlags(StateCache->GetCachedFlags(ModelID), ECachedConditionState::SectionHasCondition)
62 Если (!Editor || !OutlinerItem)
64   Возвращает OutColor
67 Объявляет — float Opacity = 1.0f;
69 Если (IsActive() || (bChildHasCondition && !OutlinerItem->IsExpanded()) || bSectionHasCondition)
71   Записывает в Opacity значение 1.0f
73 Иначе
76   Записывает в Opacity значение 0.0f
78 Записывает в OutColor.A значение Opacity
80 Возвращает OutColor
```

<a id="sym-1095736"></a>

## UE::Sequencer::SConditionIndicatorWidget::GetIndicatorBackgroundColorAndOpacity

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.cpp, строка 83 · function

```
FSlateColor UE::Sequencer::SConditionIndicatorWidget::GetIndicatorBackgroundColorAndOpacity() const
```

AST · строки 83–132

```
85 Объявляет — static const FLinearColor ConditionColor = FLinearColor::FromSRGBColor(FColor(92, 220, 205));
86 Объявляет — TSharedPtr<FEditorViewModel> Editor = WeakEditor.Pin();
87 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = WeakOutlinerExtension.Pin();
89 Объявляет — bool bActive = IsActive();
90 Объявляет — bool bEvaluatingTrue = false;
91 Объявляет — bool bChildHasCondition = false;
92 Объявляет — bool bSectionHasCondition = false;
93 Если (TViewModelPtr<FConditionStateCacheExtension> StateCache = WeakConditionStateCacheExtension.Pin())
95   Записывает в bEvaluatingTrue значение EnumHasAnyFlags(StateCache->GetCachedFlags(ModelID), ECachedConditionState::ConditionEvaluatingTrue)
96   Записывает в bChildHasCondition значение EnumHasAnyFlags(StateCache->GetCachedFlags(ModelID), ECachedConditionState::ChildHasCondition)
97   Записывает в bSectionHasCondition значение EnumHasAnyFlags(StateCache->GetCachedFlags(ModelID), ECachedConditionState::SectionHasCondition)
100 Объявляет — FLinearColor OutColor = ConditionColor;
102 Если (!Editor || !OutlinerItem)
104   Возвращает OutColor
107 Объявляет — float Opacity = 1.0f;
109 Если (IsActive())
111   Если (bEvaluatingTrue)
113     Записывает в Opacity значение 1.0f
115   Иначе
117     Записывает в Opacity значение 0.5f
120 Иначе
120   Если ((bChildHasCondition && !OutlinerItem->IsExpanded()) || bSectionHasCondition)
122     Записывает в Opacity значение 0.25f
124   Иначе
127     Записывает в Opacity значение 0.0f
129 Записывает в OutColor.A значение Opacity
131 Возвращает OutColor
```

<a id="sym-1095737"></a>

## UE::Sequencer::SConditionIndicatorWidget::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.h, строка 22 · function

```
UE::Sequencer::SConditionIndicatorWidget::SLATE_BEGIN_ARGS(SConditionIndicatorWidget)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1095738"></a>

## UE::Sequencer::SConditionIndicatorWidget::SLATE_END_ARGS

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.h, строка 23 · prototype

```
UE::Sequencer::SConditionIndicatorWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1095739"></a>

## UE::Sequencer::SConditionIndicatorWidget::GetImageColorAndOpacity

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.h, строка 28 · prototype

```
FSlateColor UE::Sequencer::SConditionIndicatorWidget::GetImageColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095735)

Комментарий исходника

```
Get the color and opacity of the column toggle widget.
```

<a id="sym-1095740"></a>

## UE::Sequencer::SConditionIndicatorWidget::GetIndicatorBackgroundColorAndOpacity

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.h, строка 31 · prototype

```
FSlateColor UE::Sequencer::SConditionIndicatorWidget::GetIndicatorBackgroundColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095736)

Комментарий исходника

```
Gets the color and opacity of the indicator background.
```

<a id="sym-1095741"></a>

## UE::Sequencer::SConditionIndicatorWidget::IsActive

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.h, строка 36 · prototype

```
bool UE::Sequencer::SConditionIndicatorWidget::IsActive() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095733)

Комментарий исходника

```
Returns whether or not the item is directly active or not.
```

<a id="sym-1095742"></a>

## UE::Sequencer::SConditionIndicatorWidget::SetIsActive

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.h, строка 39 · function

```
void UE::Sequencer::SConditionIndicatorWidget::SetIsActive(const bool bInIsActive)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1095743"></a>

## UE::Sequencer::SConditionIndicatorWidget::IsChildActive

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.h, строка 42 · function

```
bool UE::Sequencer::SConditionIndicatorWidget::IsChildActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-1095744"></a>

## UE::Sequencer::SConditionIndicatorWidget::IsImplicitlyActive

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.h, строка 45 · function

```
bool UE::Sequencer::SConditionIndicatorWidget::IsImplicitlyActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-1095745"></a>

## UE::Sequencer::SConditionIndicatorWidget::GetActiveBrush

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.h, строка 48 · prototype

```
const FSlateBrush * UE::Sequencer::SConditionIndicatorWidget::GetActiveBrush() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095734)

Комментарий исходника

```
Returns the brush to be used to represent a widget is active.
```

<a id="sym-1095746"></a>

## UE::Sequencer::SConditionIndicatorWidget::GetBrush

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.h, строка 53 · function

```
const FSlateBrush * UE::Sequencer::SConditionIndicatorWidget::GetBrush() const
```

Возвращает результат GetActiveBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает GetActiveBrush()
```

<a id="sym-1095747"></a>

## UE::Sequencer::SConditionIndicatorWidget::HandleClick

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/SConditionIndicatorWidget.h, строка 58 · function

```
FReply UE::Sequencer::SConditionIndicatorWidget::HandleClick()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает FReply::Handled()
```

<a id="sym-1095748"></a>

## UE::Sequencer::STimeWarpIndicatorWidget::Construct

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/STimeWarpIndicatorWidget.cpp, строка 17 · function

```
void UE::Sequencer::STimeWarpIndicatorWidget::Construct(const FArguments & InArgs,const TWeakPtr<IOutlinerColumn> InWeakOutlinerColumn,const FCreateOutlinerColumnParams & InParams)
```

AST · строки 17–24

```
19 Вызывает SColumnToggleWidget::Construct( SColumnToggleWidget::FArguments(), InWeakOutlinerColumn, InParams )
```

<a id="sym-1095749"></a>

## UE::Sequencer::STimeWarpIndicatorWidget::IsActive

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/STimeWarpIndicatorWidget.cpp, строка 26 · function

```
bool UE::Sequencer::STimeWarpIndicatorWidget::IsActive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-1095750"></a>

## UE::Sequencer::STimeWarpIndicatorWidget::GetActiveBrush

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/STimeWarpIndicatorWidget.cpp, строка 31 · function

```
const FSlateBrush * UE::Sequencer::STimeWarpIndicatorWidget::GetActiveBrush() const
```

AST · строки 31–35

```
33 Объявляет — static const FName NAME_TimeWarpBrush = TEXT("Sequencer.Indicator.TimeWarp");
34 Возвращает FAppStyle::Get().GetBrush(NAME_TimeWarpBrush)
```

<a id="sym-1095751"></a>

## UE::Sequencer::STimeWarpIndicatorWidget::GetImageColorAndOpacity

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/STimeWarpIndicatorWidget.cpp, строка 37 · function

```
FSlateColor UE::Sequencer::STimeWarpIndicatorWidget::GetImageColorAndOpacity() const
```

AST · строки 37–40

```
39 Возвращает FLinearColor::Black
```

<a id="sym-1095752"></a>

## UE::Sequencer::STimeWarpIndicatorWidget::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/STimeWarpIndicatorWidget.h, строка 21 · function

```
UE::Sequencer::STimeWarpIndicatorWidget::SLATE_BEGIN_ARGS(STimeWarpIndicatorWidget)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1095753"></a>

## UE::Sequencer::STimeWarpIndicatorWidget::SLATE_END_ARGS

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/STimeWarpIndicatorWidget.h, строка 22 · prototype

```
UE::Sequencer::STimeWarpIndicatorWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1095754"></a>

## UE::Sequencer::STimeWarpIndicatorWidget::GetImageColorAndOpacity

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/STimeWarpIndicatorWidget.h, строка 27 · prototype

```
FSlateColor UE::Sequencer::STimeWarpIndicatorWidget::GetImageColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095751)

Комментарий исходника

```
Get the color and opacity of the column toggle widget.
```

<a id="sym-1095755"></a>

## UE::Sequencer::STimeWarpIndicatorWidget::IsActive

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/STimeWarpIndicatorWidget.h, строка 32 · prototype

```
bool UE::Sequencer::STimeWarpIndicatorWidget::IsActive() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095749)

Комментарий исходника

```
Returns whether or not the item is directly active or not.
```

<a id="sym-1095756"></a>

## UE::Sequencer::STimeWarpIndicatorWidget::SetIsActive

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/STimeWarpIndicatorWidget.h, строка 35 · function

```
void UE::Sequencer::STimeWarpIndicatorWidget::SetIsActive(const bool bInIsActive)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1095757"></a>

## UE::Sequencer::STimeWarpIndicatorWidget::IsChildActive

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/STimeWarpIndicatorWidget.h, строка 38 · function

```
bool UE::Sequencer::STimeWarpIndicatorWidget::IsChildActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-1095758"></a>

## UE::Sequencer::STimeWarpIndicatorWidget::IsImplicitlyActive

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/STimeWarpIndicatorWidget.h, строка 41 · function

```
bool UE::Sequencer::STimeWarpIndicatorWidget::IsImplicitlyActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-1095759"></a>

## UE::Sequencer::STimeWarpIndicatorWidget::GetActiveBrush

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/STimeWarpIndicatorWidget.h, строка 44 · prototype

```
const FSlateBrush * UE::Sequencer::STimeWarpIndicatorWidget::GetActiveBrush() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095750)

Комментарий исходника

```
Returns the brush to be used to represent a widget is active.
```

<a id="sym-1095760"></a>

## UE::Sequencer::STimeWarpIndicatorWidget::GetBrush

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/STimeWarpIndicatorWidget.h, строка 49 · function

```
const FSlateBrush * UE::Sequencer::STimeWarpIndicatorWidget::GetBrush() const
```

Возвращает результат GetActiveBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает GetActiveBrush()
```

<a id="sym-1095761"></a>

## UE::Sequencer::STimeWarpIndicatorWidget::HandleClick

Source/Editor/Sequencer/Private/Widgets/OutlinerIndicators/STimeWarpIndicatorWidget.h, строка 54 · function

```
FReply UE::Sequencer::STimeWarpIndicatorWidget::HandleClick()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает FReply::Handled()
```

<a id="sym-1095762"></a>

## UE::Sequencer::STopSliderAreaOverlay::Construct

Source/Editor/Sequencer/Private/Widgets/Overlays/STopSliderAreaOverlay.cpp, строка 11 · function

```
void UE::Sequencer::STopSliderAreaOverlay::Construct(const FArguments & InArgs,TWeakViewModelPtr<FViewModel> InRootModel)
```

AST · строки 11–15

```
13 Записывает в WeakRootModel значение MoveTemp(InRootModel)
14 Вызывает SetVisibility(EVisibility::HitTestInvisible)
```

<a id="sym-1095763"></a>

## UE::Sequencer::STopSliderAreaOverlay::OnPaint

Source/Editor/Sequencer/Private/Widgets/Overlays/STopSliderAreaOverlay.cpp, строка 17 · function

```
int32 UE::Sequencer::STopSliderAreaOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 17–35

```
22 Объявляет — const TViewModelPtr<FViewModel> RootModelPin = WeakRootModel.Pin();
23 Если (!RootModelPin)
25   Возвращает LayerId
28 Перебор — for (TViewModelPtr<ITopTimeSliderOverlayExtension> Child : RootModelPin->GetDescendantsOfType<ITopTimeSliderOverlayExtension>())
30   Записывает в LayerId значение Child->OnPaintTimeSliderOverlay( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle )
34 Возвращает LayerId
```

<a id="sym-1095764"></a>

## UE::Sequencer::STopSliderAreaOverlay::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Widgets/Overlays/STopSliderAreaOverlay.h, строка 16 · function

```
UE::Sequencer::STopSliderAreaOverlay::SLATE_BEGIN_ARGS(STopSliderAreaOverlay)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1095765"></a>

## UE::Sequencer::STopSliderAreaOverlay::SLATE_END_ARGS

Source/Editor/Sequencer/Private/Widgets/Overlays/STopSliderAreaOverlay.h, строка 17 · prototype

```
UE::Sequencer::STopSliderAreaOverlay::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1095766"></a>

## UE::Sequencer::STopSliderAreaOverlay::OnPaint

Source/Editor/Sequencer/Private/Widgets/Overlays/STopSliderAreaOverlay.h, строка 23 · prototype

```
int32 UE::Sequencer::STopSliderAreaOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095763)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1095767"></a>

## UE::Sequencer::STrackAreaOverlay::Construct

Source/Editor/Sequencer/Private/Widgets/Overlays/STrackAreaOverlay.cpp, строка 11 · function

```
void UE::Sequencer::STrackAreaOverlay::Construct(const FArguments & InArgs,TWeakViewModelPtr<FViewModel> InRootModel)
```

AST · строки 11–15

```
13 Записывает в WeakRootModel значение MoveTemp(InRootModel)
14 Вызывает SetVisibility(EVisibility::HitTestInvisible)
```

<a id="sym-1095768"></a>

## UE::Sequencer::STrackAreaOverlay::OnPaint

Source/Editor/Sequencer/Private/Widgets/Overlays/STrackAreaOverlay.cpp, строка 17 · function

```
int32 UE::Sequencer::STrackAreaOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 17–35

```
22 Объявляет — const TViewModelPtr<FViewModel> RootModelPin = WeakRootModel.Pin();
23 Если (!RootModelPin)
25   Возвращает LayerId
28 Перебор — for (TViewModelPtr<ITrackAreaOverlayExtension> Child : RootModelPin->GetDescendantsOfType<ITrackAreaOverlayExtension>())
30   Записывает в LayerId значение Child->OnPaintTrackAreaOverlay( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle )
34 Возвращает LayerId
```

<a id="sym-1095769"></a>

## UE::Sequencer::STrackAreaOverlay::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Widgets/Overlays/STrackAreaOverlay.h, строка 16 · function

```
UE::Sequencer::STrackAreaOverlay::SLATE_BEGIN_ARGS(STrackAreaOverlay)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1095770"></a>

## UE::Sequencer::STrackAreaOverlay::SLATE_END_ARGS

Source/Editor/Sequencer/Private/Widgets/Overlays/STrackAreaOverlay.h, строка 17 · prototype

```
UE::Sequencer::STrackAreaOverlay::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1095771"></a>

## UE::Sequencer::STrackAreaOverlay::OnPaint

Source/Editor/Sequencer/Private/Widgets/Overlays/STrackAreaOverlay.h, строка 23 · prototype

```
int32 UE::Sequencer::STrackAreaOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095768)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-1095772"></a>

## UE::Sequencer::SSequencerBindingLifetimeOverlay::Construct

Source/Editor/Sequencer/Private/Widgets/SSequencerBindingLifetimeOverlay.cpp, строка 24 · function

```
void UE::Sequencer::SSequencerBindingLifetimeOverlay::Construct(const FArguments & InArgs,TWeakPtr<STrackAreaView> InWeakTrackArea,TWeakPtr<FSequencerEditorViewModel> InWeakEditor,TWeakPtr<FBindingLifetimeOverlayModel> InWeakBindingLifetimeOverlayModel)
```

AST · строки 24–30

```
26 Записывает в WeakBindingLifetimeOverlayModel значение InWeakBindingLifetimeOverlayModel
27 Записывает в WeakEditor значение InWeakEditor
28 Записывает в WeakTrackArea значение InWeakTrackArea
29 Записывает в TimeToPixel значение InWeakTrackArea.Pin()->GetTimeToPixel()
```

<a id="sym-1095773"></a>

## UE::Sequencer::SSequencerBindingLifetimeOverlay::GetBindingLifetimeOverlayModel

Source/Editor/Sequencer/Private/Widgets/SSequencerBindingLifetimeOverlay.cpp, строка 32 · function

```
TSharedPtr<FBindingLifetimeOverlayModel> UE::Sequencer::SSequencerBindingLifetimeOverlay::GetBindingLifetimeOverlayModel() const
```

Возвращает результат WeakBindingLifetimeOverlayModel.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает WeakBindingLifetimeOverlayModel.Pin()
```

<a id="sym-1095774"></a>

## UE::Sequencer::SSequencerBindingLifetimeOverlay::GetSequencer

Source/Editor/Sequencer/Private/Widgets/SSequencerBindingLifetimeOverlay.cpp, строка 37 · function

```
TSharedPtr<FSequencer> UE::Sequencer::SSequencerBindingLifetimeOverlay::GetSequencer() const
```

AST · строки 37–44

```
39 Если (TSharedPtr<FSequencerEditorViewModel> Editor = WeakEditor.Pin())
41   Возвращает Editor->GetSequencerImpl()
43 Возвращает nullptr
```

<a id="sym-1095775"></a>

## UE::Sequencer::SSequencerBindingLifetimeOverlay::GetOverlapPriority

Source/Editor/Sequencer/Private/Widgets/SSequencerBindingLifetimeOverlay.cpp, строка 46 · function

```
int32 UE::Sequencer::SSequencerBindingLifetimeOverlay::GetOverlapPriority() const
```

AST · строки 46–49

```
48 Возвращает 1000
```

<a id="sym-1095776"></a>

## UE::Sequencer::SSequencerBindingLifetimeOverlay::AsWidget

Source/Editor/Sequencer/Private/Widgets/SSequencerBindingLifetimeOverlay.cpp, строка 51 · function

```
TSharedRef<const SWidget> UE::Sequencer::SSequencerBindingLifetimeOverlay::AsWidget() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает AsShared()
```

<a id="sym-1095777"></a>

## UE::Sequencer::SSequencerBindingLifetimeOverlay::GetAlignment

Source/Editor/Sequencer/Private/Widgets/SSequencerBindingLifetimeOverlay.cpp, строка 56 · function

```
FTrackLaneScreenAlignment UE::Sequencer::SSequencerBindingLifetimeOverlay::GetAlignment(const ITrackLaneWidgetSpace & InScreenSpace,const FGeometry & InParentGeometry) const
```

AST · строки 56–63

```
58 Если (TSharedPtr<FBindingLifetimeOverlayModel> BindingLifetimeOverlayModel = GetBindingLifetimeOverlayModel())
60   Возвращает BindingLifetimeOverlayModel->ArrangeVirtualTrackLaneView().ToScreen(InScreenSpace.GetScreenSpace(), InParentGeometry)
62 Возвращает FTrackLaneScreenAlignment{}
```

<a id="sym-1095778"></a>

## UE::Sequencer::SSequencerBindingLifetimeOverlay::OnPaint

Source/Editor/Sequencer/Private/Widgets/SSequencerBindingLifetimeOverlay.cpp, строка 66 · function

```
int32 UE::Sequencer::SSequencerBindingLifetimeOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 66–122

```
68 Объявляет — const ESlateDrawEffect DrawEffects = bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
71 Объявляет — static const FSlateBrush* InactiveLifetimeOverlay = FAppStyle::GetBrush("Sequencer.Section.SequencerDeactivatedOverlay");
73 Если (TSharedPtr<FBindingLifetimeOverlayModel> BindingLifetimeOverlayModel = GetBindingLifetimeOverlayModel())
76   Объявляет — const TArray<FFrameNumberRange>& InverseLifetimeRange = BindingLifetimeOverlayModel->GetInverseLifetimeRange();
77   Если (!InverseLifetimeRange.IsEmpty())
79     Перебор — for (const FFrameNumberRange& ExcludedRange : InverseLifetimeRange)
81       Объявляет — const FFrameNumber LowerFrame = ExcludedRange.HasLowerBound() ? ExcludedRange.GetLowerBoundValue() : TimeToPixel->PixelToFrame(AllottedGeometry.Position.X).FloorToFrame();
82       Объявляет — const FFrameNumber UpperFrame = ExcludedRange.HasUpperBound() ? ExcludedRange.GetUpperBoundValue() : TimeToPixel->PixelToFrame(AllottedGeometry.Position.X + AllottedGeometry.Size.X).CeilToFrame();
84       Объявляет — const float ExcludedRangeL = TimeToPixel->FrameToPixel(LowerFrame);
85       Объявляет — const float ExcludedRangeR = TimeToPixel->FrameToPixel(UpperFrame);
88       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 50, AllottedGeometry.ToPaintGeometry(FVector2f(1.0f, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(ExcludedRangeL, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black )
99       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 50, AllottedGeometry.ToPaintGeometry(FVector2f(ExcludedRangeR - ExcludedRangeL, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(ExcludedRangeL, 0.0f))), InactiveLifetimeOverlay, ESlateDrawEffect::None )
109       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 50, AllottedGeometry.ToPaintGeometry(FVector2f(1.0f, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(ExcludedRangeR, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black )
121 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId + 1, InWidgetStyle, bParentEnabled)
```

<a id="sym-1095779"></a>

## UE::Sequencer::SSequencerBindingLifetimeOverlay::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Widgets/SSequencerBindingLifetimeOverlay.h, строка 35 · function

```
UE::Sequencer::SSequencerBindingLifetimeOverlay::SLATE_BEGIN_ARGS(SSequencerBindingLifetimeOverlay)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1095780"></a>

## UE::Sequencer::SSequencerBindingLifetimeOverlay::SLATE_END_ARGS

Source/Editor/Sequencer/Private/Widgets/SSequencerBindingLifetimeOverlay.h, строка 36 · prototype

```
UE::Sequencer::SSequencerBindingLifetimeOverlay::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1095781"></a>

## UE::Sequencer::SSequencerBindingLifetimeOverlay::GetBindingLifetimeOverlayModel

Source/Editor/Sequencer/Private/Widgets/SSequencerBindingLifetimeOverlay.h, строка 40 · prototype

```
TSharedPtr<FBindingLifetimeOverlayModel> UE::Sequencer::SSequencerBindingLifetimeOverlay::GetBindingLifetimeOverlayModel() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095773)

<a id="sym-1095782"></a>

## UE::Sequencer::SSequencerBindingLifetimeOverlay::GetSequencer

Source/Editor/Sequencer/Private/Widgets/SSequencerBindingLifetimeOverlay.h, строка 41 · prototype

```
TSharedPtr<FSequencer> UE::Sequencer::SSequencerBindingLifetimeOverlay::GetSequencer() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095774)

<a id="sym-1095783"></a>

## UE::Sequencer::SSequencerBindingLifetimeOverlay::AsWidget

Source/Editor/Sequencer/Private/Widgets/SSequencerBindingLifetimeOverlay.h, строка 48 · prototype

```
TSharedRef<const SWidget> UE::Sequencer::SSequencerBindingLifetimeOverlay::AsWidget() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095776)

Комментарий исходника

```
~ ITrackLaneWidget interface
```

<a id="sym-1095784"></a>

## UE::Sequencer::SSequencerBindingLifetimeOverlay::GetAlignment

Source/Editor/Sequencer/Private/Widgets/SSequencerBindingLifetimeOverlay.h, строка 49 · prototype

```
FTrackLaneScreenAlignment UE::Sequencer::SSequencerBindingLifetimeOverlay::GetAlignment(const ITrackLaneWidgetSpace & ScreenSpace,const FGeometry & InParentGeometry) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095777)

<a id="sym-1095785"></a>

## UE::Sequencer::SSequencerBindingLifetimeOverlay::GetOverlapPriority

Source/Editor/Sequencer/Private/Widgets/SSequencerBindingLifetimeOverlay.h, строка 50 · prototype

```
int32 UE::Sequencer::SSequencerBindingLifetimeOverlay::GetOverlapPriority() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095775)

<a id="sym-1095786"></a>

## UE::Sequencer::SSequencerBindingLifetimeOverlay::OnPaint

Source/Editor/Sequencer/Private/Widgets/SSequencerBindingLifetimeOverlay.h, строка 53 · prototype

```
int32 UE::Sequencer::SSequencerBindingLifetimeOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095778)

Комментарий исходника

```
~ SCompoundWidget interface
```

<a id="sym-1095787"></a>

## UE::Sequencer::FLayerBarHotspot::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 44 · prototype

```
UE::Sequencer::FLayerBarHotspot::UE_SEQUENCER_DECLARE_CASTABLE(FLayerBarHotspot,ITrackAreaHotspot,IMouseHandlerHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1095788"></a>

## UE::Sequencer::FLayerBarHotspot::FLayerBarHotspot

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 46 · function

```
UE::Sequencer::FLayerBarHotspot::FLayerBarHotspot(TSharedPtr<FLayerBarModel> InLayerBar,TSharedPtr<FSequencer> InSequencer)
```

AST · строки 46–49

```
47 Инициализирует — : LayerBar(InLayerBar) , WeakSequencer(InSequencer)
49 Пустое тело функции.
```

<a id="sym-1095789"></a>

## UE::Sequencer::FLayerBarHotspot::UpdateOnHover

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 51 · function

```
void UE::Sequencer::FLayerBarHotspot::UpdateOnHover(FTrackAreaViewModel & InTrackArea) const
```

Передаёт управление InTrackArea.AttemptToActivateTool с аргументами FSequencerEditTool_Movement::Identifier. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает InTrackArea.AttemptToActivateTool(FSequencerEditTool_Movement::Identifier)
```

<a id="sym-1095790"></a>

## UE::Sequencer::FLayerBarHotspot::GetTime

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 55 · function

```
TOptional<FFrameNumber> UE::Sequencer::FLayerBarHotspot::GetTime() const
```

AST · строки 55–59

```
57 Возвращает LayerBar->ComputeRange().GetLowerBoundValue()
```

<a id="sym-1095791"></a>

## UE::Sequencer::FLayerBarHotspot::GetOffsetTime

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 60 · function

```
TOptional<FFrameTime> UE::Sequencer::FLayerBarHotspot::GetOffsetTime() const
```

AST · строки 60–63

```
62 Возвращает TOptional<FFrameTime>()
```

<a id="sym-1095792"></a>

## UE::Sequencer::FLayerBarHotspot::InitiateDrag

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 64 · function

```
TSharedPtr<ISequencerEditToolDragOperation> UE::Sequencer::FLayerBarHotspot::InitiateDrag(const FPointerEvent & MouseEvent)
```

AST · строки 64–83

```
66 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
68 Объявляет — FSequencerSelection& Selection = Sequencer->GetSelection();
70 Если (!Selection.TrackArea.IsSelected(LayerBar))
72   Вызывает Selection.KeySelection.Empty()
73   Вызывает Selection.TrackArea.Empty()
74   Вызывает Selection.TrackArea.Select(LayerBar)
77 Если (!MouseEvent.IsShiftDown())
79   Возвращает MakeShareable( new FMoveKeysAndSections( *Sequencer, ESequencerMoveOperationType::MoveSections | ESequencerMoveOperationType::MoveKeys) )
82 Возвращает nullptr
```

<a id="sym-1095793"></a>

## UE::Sequencer::FLayerBarHotspot::PopulateContextMenu

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 84 · function

```
bool UE::Sequencer::FLayerBarHotspot::PopulateContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,FFrameTime MouseDownTime)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–87

```
86 Возвращает true
```

<a id="sym-1095794"></a>

## UE::Sequencer::FLayerBarHotspot::HandleMouseSelection

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 88 · function

```
void UE::Sequencer::FLayerBarHotspot::HandleMouseSelection(FHotspotSelectionManager & SelectionManager)
```

AST · строки 88–94

```
90 Если (SelectionManager.MouseEvent->GetEffectingButton() == EKeys::LeftMouseButton)
92   Вызывает SelectionManager.DefaultModelSelection(LayerBar)
```

<a id="sym-1095795"></a>

## UE::Sequencer::FLayerBarStretchHotspot::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 105 · prototype

```
UE::Sequencer::FLayerBarStretchHotspot::UE_SEQUENCER_DECLARE_CASTABLE(FLayerBarStretchHotspot,ITrackAreaHotspot,IMouseHandlerHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1095796"></a>

## UE::Sequencer::FLayerBarStretchHotspot::FLayerBarStretchHotspot

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 107 · function

```
UE::Sequencer::FLayerBarStretchHotspot::FLayerBarStretchHotspot(TSharedPtr<FLayerBarModel> InLayerBar,EStretchConstraint InStretchConstraint,TSharedPtr<FSequencer> InSequencer)
```

AST · строки 107–111

```
108 Инициализирует — : LayerBar(InLayerBar) , WeakSequencer(InSequencer) , StretchConstraint(InStretchConstraint)
111 Пустое тело функции.
```

<a id="sym-1095797"></a>

## UE::Sequencer::FLayerBarStretchHotspot::UpdateOnHover

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 113 · function

```
void UE::Sequencer::FLayerBarStretchHotspot::UpdateOnHover(FTrackAreaViewModel & InTrackArea) const
```

Передаёт управление InTrackArea.AttemptToActivateTool с аргументами FSequencerEditTool_Movement::Identifier. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает InTrackArea.AttemptToActivateTool(FSequencerEditTool_Movement::Identifier)
```

<a id="sym-1095798"></a>

## UE::Sequencer::FLayerBarStretchHotspot::GetTime

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 117 · function

```
TOptional<FFrameNumber> UE::Sequencer::FLayerBarStretchHotspot::GetTime() const
```

AST · строки 117–122

```
119 Объявляет — TRange<FFrameNumber> Range = LayerBar->ComputeRange();
120 Возвращает StretchConstraint == EStretchConstraint::AnchorToStart ? Range.GetUpperBoundValue() : Range.GetLowerBoundValue()
```

<a id="sym-1095799"></a>

## UE::Sequencer::FLayerBarStretchHotspot::GetOffsetTime

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 123 · function

```
TOptional<FFrameTime> UE::Sequencer::FLayerBarStretchHotspot::GetOffsetTime() const
```

AST · строки 123–126

```
125 Возвращает TOptional<FFrameTime>()
```

<a id="sym-1095800"></a>

## UE::Sequencer::FLayerBarStretchHotspot::InitiateDrag

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 127 · function

```
TSharedPtr<ISequencerEditToolDragOperation> UE::Sequencer::FLayerBarStretchHotspot::InitiateDrag(const FPointerEvent & MouseEvent)
```

AST · строки 127–140

```
129 Объявляет — TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
130 Объявляет — FSequencerSelection& Selection = Sequencer->GetSelection();
132 Если (!Selection.TrackArea.IsSelected(LayerBar))
134   Вызывает Selection.KeySelection.Empty()
135   Вызывает Selection.TrackArea.Empty()
136   Вызывает Selection.TrackArea.Select(LayerBar)
139 Возвращает MakeShared<FEditToolDragOperation_Stretch>(Sequencer.Get(), StretchConstraint, GetTime().GetValue())
```

<a id="sym-1095801"></a>

## UE::Sequencer::FLayerBarStretchHotspot::PopulateContextMenu

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 141 · function

```
bool UE::Sequencer::FLayerBarStretchHotspot::PopulateContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> MenuExtender,FFrameTime MouseDownTime)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 141–144

```
143 Возвращает true
```

<a id="sym-1095802"></a>

## UE::Sequencer::FLayerBarStretchHotspot::HandleMouseSelection

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 145 · function

```
void UE::Sequencer::FLayerBarStretchHotspot::HandleMouseSelection(FHotspotSelectionManager & SelectionManager)
```

AST · строки 145–151

```
147 Если (SelectionManager.MouseEvent->GetEffectingButton() == EKeys::LeftMouseButton)
149   Вызывает SelectionManager.SelectModelExclusive(LayerBar)
```

<a id="sym-1095803"></a>

## UE::Sequencer::FLayerBarStretchHotspot::GetCursor

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 152 · function

```
FCursorReply UE::Sequencer::FLayerBarStretchHotspot::GetCursor() const
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::ResizeLeftRight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
```

<a id="sym-1095804"></a>

## UE::Sequencer::FLayerBarStretchHotspot::Priority

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 156 · function

```
int32 UE::Sequencer::FLayerBarStretchHotspot::Priority() const
```

AST · строки 156–159

```
158 Возвращает 10
```

<a id="sym-1095805"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 166 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FLayerBarHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1095806"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 167 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FLayerBarStretchHotspot)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1095807"></a>

## UE::Sequencer::SSequencerLayerBarHandle::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 172 · function

```
UE::Sequencer::SSequencerLayerBarHandle::SLATE_BEGIN_ARGS(SSequencerLayerBarHandle)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-1095808"></a>

## UE::Sequencer::SSequencerLayerBarHandle::SLATE_ATTRIBUTE

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 173 · function

```
UE::Sequencer::SSequencerLayerBarHandle::SLATE_ATTRIBUTE(const FSlateBrush *,BackgroundBrush)
```

Границы Ctags · строки 173–187

```
178 Записывает в WeakTrackArea значение InWeakTrackArea
179 Записывает в WeakParent значение InWeakParent
180 Записывает в HandleType значение InHandleType
182 Операция — ChildSlot [ SNew(SBorder) .BorderImage(InArgs._BackgroundBrush) ]
```

<a id="sym-1095809"></a>

## UE::Sequencer::SSequencerLayerBarHandle::OnMouseEnter

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 189 · function

```
void UE::Sequencer::SSequencerLayerBarHandle::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 189–210

```
191 Если (CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport))
193   Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
194   Завершает вызов без значения
197 Объявляет — TSharedPtr<SSequencerLayerBar> LayerBarWidget = WeakParent.Pin();
198 Объявляет — TSharedPtr<FSequencer> Sequencer = LayerBarWidget->GetSequencer();
199 Если (LayerBarWidget)
201   Объявляет — TSharedPtr<FLayerBarModel> LayerBar = LayerBarWidget->GetLayerBarModel();
202   Если (LayerBar)
204     Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = WeakTrackArea.Pin();
205     Вызывает TrackArea->AddHotspot(MakeShared<FLayerBarStretchHotspot>(LayerBar, HandleType, Sequencer))
209 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-1095810"></a>

## UE::Sequencer::SSequencerLayerBarHandle::OnMouseLeave

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 212 · function

```
void UE::Sequencer::SSequencerLayerBarHandle::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 212–223

```
214 Объявляет — TSharedPtr<SSequencerLayerBar> LayerBarWidget = WeakParent.Pin();
215 Объявляет — TSharedPtr<FLayerBarModel> LayerBar = LayerBarWidget->GetLayerBarModel();
216 Если (LayerBarWidget)
218   Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = WeakTrackArea.Pin();
219   Вызывает TrackArea->RemoveHotspot(FLayerBarStretchHotspot::ID)
222 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
```

<a id="sym-1095811"></a>

## UE::Sequencer::SSequencerLayerBar::Construct

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 230 · function

```
void UE::Sequencer::SSequencerLayerBar::Construct(const FArguments & InArgs,TWeakPtr<STrackAreaView> InWeakTrackArea,TWeakPtr<FSequencerEditorViewModel> InWeakEditor,TWeakPtr<FLayerBarModel> InWeakLayerBar)
```

AST · строки 230–293

```
232 Записывает в WeakLayerBar значение InWeakLayerBar
233 Записывает в WeakEditor значение InWeakEditor
234 Записывает в WeakTrackArea значение InWeakTrackArea
235 Записывает в OverlayText значение InArgs._OverlayText
237 Объявляет — TSharedPtr<STrackAreaView> TrackArea = WeakTrackArea.Pin();
239 Операция — ChildSlot [ SNew(SOverlay) // Overlay text (always present, visible when text is non-empty) + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(6.f, 0.f) [ SNew(STextBlock) .Text(OverlayText) .Font(FAppStyle::GetFontStyle("NormalFont")) .ColorAndOpacity(FLinearColor::White) .ShadowOffset(FVector2D(1.f, 1.f)) .ShadowColorAndOpacity(FLinearColor(0.f, 0.f, 0.f, 0.5f)) ] // Stretch handles (visible on hover) + SOverlay::Slot() [ SNew(SHorizontalBox) .Visibility(this, &SSequencerLayerBar::GetHandleVisibility) + SHorizontalBox::Slot() .Padding(FMargin(1.f, 2.f)) .AutoWidth() [ SNew(SBox) .WidthOverride(8.f) [ SNew(SSequencerLayerBarHandle, TrackArea->GetViewModel(), SharedThis(this), EStretchConstraint::AnchorToEnd) .BackgroundBrush(FAppStyle::Get().GetBrush("Sequencer.LayerBar.HandleLeft")) ] ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .Padding(FMargin(1.f, 2.f)) .AutoWidth() [ SNew(SBox) .WidthOverride(8.f) [ SNew(SSequencerLayerBarHandle, TrackArea->GetViewModel(), SharedThis(this), EStretchConstraint::AnchorToStart) .BackgroundBrush(FAppStyle::Get().GetBrush("Sequencer.LayerBar.HandleRight")) ] ] ] ]
```

<a id="sym-1095812"></a>

## UE::Sequencer::SSequencerLayerBar::GetLayerBarModel

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 295 · function

```
TSharedPtr<FLayerBarModel> UE::Sequencer::SSequencerLayerBar::GetLayerBarModel() const
```

Возвращает результат WeakLayerBar.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает WeakLayerBar.Pin()
```

<a id="sym-1095813"></a>

## UE::Sequencer::SSequencerLayerBar::GetSequencer

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 300 · function

```
TSharedPtr<FSequencer> UE::Sequencer::SSequencerLayerBar::GetSequencer() const
```

AST · строки 300–307

```
302 Если (TSharedPtr<FSequencerEditorViewModel> Editor = WeakEditor.Pin())
304   Возвращает Editor->GetSequencerImpl()
306 Возвращает nullptr
```

<a id="sym-1095814"></a>

## UE::Sequencer::SSequencerLayerBar::AsWidget

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 309 · function

```
TSharedRef<const SWidget> UE::Sequencer::SSequencerLayerBar::AsWidget() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает AsShared()
```

<a id="sym-1095815"></a>

## UE::Sequencer::SSequencerLayerBar::GetAlignment

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 314 · function

```
FTrackLaneScreenAlignment UE::Sequencer::SSequencerLayerBar::GetAlignment(const ITrackLaneWidgetSpace & InScreenSpace,const FGeometry & InParentGeometry) const
```

AST · строки 314–321

```
316 Если (TSharedPtr<FLayerBarModel> LayerBar = WeakLayerBar.Pin())
318   Возвращает LayerBar->ArrangeVirtualTrackLaneView().ToScreen(InScreenSpace.GetScreenSpace(), InParentGeometry)
320 Возвращает FTrackLaneScreenAlignment{}
```

<a id="sym-1095816"></a>

## UE::Sequencer::SSequencerLayerBar::GetHandleVisibility

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 323 · function

```
EVisibility UE::Sequencer::SSequencerLayerBar::GetHandleVisibility() const
```

AST · строки 323–327

```
325 Возвращает !CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport) && IsHovered() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1095817"></a>

## UE::Sequencer::SSequencerLayerBar::OnPaint

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 329 · function

```
int32 UE::Sequencer::SSequencerLayerBar::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 329–390

```
331 Объявляет — const ESlateDrawEffect DrawEffects = bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
335 Объявляет — static const FSlateBrush* LayerBarBackgroundBrush = FAppStyle::Get().GetBrush("Sequencer.LayerBar.Background");
336 Объявляет — static const FSlateBrush* SelectedSectionOverlay = FAppStyle::Get().GetBrush("Sequencer.Section.CollapsedSelectedSectionOverlay");
338 Объявляет — TViewModelPtr<FLinkedOutlinerExtension> LayerBar = WeakLayerBar.Pin();
339 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = LayerBar ? LayerBar->GetLinkedOutlinerItem() : nullptr;
340 Объявляет — float TotalNodeHeight = OutlinerItem ? OutlinerItem->GetOutlinerSizing().GetTotalHeight() : 0.0f;
342 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X, TotalNodeHeight), FSlateLayoutTransform() ), LayerBarBackgroundBrush, DrawEffects )
352 Операция — ++LayerId
354 Объявляет — TSharedPtr<FSequencer> Sequencer = GetSequencer();
355 Объявляет — FSequencerSelection& Selection = Sequencer->GetSelection();
356 Объявляет — FSequencerSelectionPreview& SelectionPreview = Sequencer->GetSelectionPreview();
358 Объявляет — ESelectionPreviewState SelectionPreviewState = SelectionPreview.GetSelectionState(WeakLayerBar);
360 Объявляет — const bool bIsPreviewUnselected = SelectionPreviewState == ESelectionPreviewState::NotSelected;
361 Объявляет — const bool bIsUnSelected = SelectionPreviewState == ESelectionPreviewState::Undefined && !Selection.TrackArea.IsSelected(WeakLayerBar);
363 Если (!bIsPreviewUnselected && !bIsUnSelected)
365   Объявляет — FLinearColor SelectionColor = FAppStyle::GetSlateColor(SequencerSectionConstants::SelectionColorName).GetColor(FWidgetStyle());
368   Если (SelectionPreviewState == ESelectionPreviewState::Selected)
370     Записывает в SelectionColor значение SelectionColor.LinearRGBToHSV()
371     Обновляет SelectionColor.R операцией += с 0.1f
372     Записывает в SelectionColor.G значение 0.6f
374     Записывает в SelectionColor значение SelectionColor.HSVToLinearRGB()
378   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2f(AllottedGeometry.GetLocalSize().X - 2.f, TotalNodeHeight-3.f), FSlateLayoutTransform(FVector2f(1.f, 1.f))), SelectedSectionOverlay, DrawEffects, SelectionColor.CopyWithNewOpacity(0.8f) )
386   Операция — ++LayerId
389 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry.MakeChild(FVector2f(AllottedGeometry.GetLocalSize().X, TotalNodeHeight), FSlateLayoutTransform()), MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1095818"></a>

## UE::Sequencer::SSequencerLayerBar::OnMouseButtonDown

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 392 · function

```
FReply UE::Sequencer::SSequencerLayerBar::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает FReply::Unhandled()
```

<a id="sym-1095819"></a>

## UE::Sequencer::SSequencerLayerBar::OnMouseEnter

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 397 · function

```
void UE::Sequencer::SSequencerLayerBar::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 397–414

```
399 Если (CurveEditor::InputState::IsScrubTimeCommandPressed(FSequencerCommands::Get().ScrubTimeViewport))
401   Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
402   Завершает вызов без значения
405 Объявляет — TSharedPtr<FLayerBarModel> LayerBar = WeakLayerBar.Pin();
406 Если (LayerBar)
408   Объявляет — TSharedPtr<FSequencer> Sequencer = GetSequencer();
409   Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = WeakTrackArea.Pin()->GetViewModel();
410   Вызывает TrackArea->AddHotspot(MakeShared<FLayerBarHotspot>(LayerBar, Sequencer))
413 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-1095820"></a>

## UE::Sequencer::SSequencerLayerBar::OnMouseButtonUp

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 416 · function

```
FReply UE::Sequencer::SSequencerLayerBar::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–419

```
418 Возвращает FReply::Unhandled()
```

<a id="sym-1095821"></a>

## UE::Sequencer::SSequencerLayerBar::OnMouseLeave

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.cpp, строка 421 · function

```
void UE::Sequencer::SSequencerLayerBar::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 421–431

```
423 Объявляет — TSharedPtr<FLayerBarModel> LayerBar = WeakLayerBar.Pin();
424 Если (LayerBar)
426   Объявляет — TSharedPtr<FTrackAreaViewModel> TrackArea = WeakTrackArea.Pin()->GetViewModel();
427   Вызывает TrackArea->RemoveHotspot(FLayerBarHotspot::ID)
430 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
```

<a id="sym-1095822"></a>

## UE::Sequencer::SSequencerLayerBar::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.h, строка 36 · function

```
UE::Sequencer::SSequencerLayerBar::SLATE_BEGIN_ARGS(SSequencerLayerBar)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1095823"></a>

## UE::Sequencer::SSequencerLayerBar::SLATE_ATTRIBUTE

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.h, строка 37 · prototype

```
UE::Sequencer::SSequencerLayerBar::SLATE_ATTRIBUTE(FText,OverlayText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1095824"></a>

## UE::Sequencer::SSequencerLayerBar::GetLayerBarModel

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.h, строка 42 · prototype

```
TSharedPtr<FLayerBarModel> UE::Sequencer::SSequencerLayerBar::GetLayerBarModel() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095812)

<a id="sym-1095825"></a>

## UE::Sequencer::SSequencerLayerBar::GetSequencer

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.h, строка 43 · prototype

```
TSharedPtr<FSequencer> UE::Sequencer::SSequencerLayerBar::GetSequencer() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095813)

<a id="sym-1095826"></a>

## UE::Sequencer::SSequencerLayerBar::AsWidget

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.h, строка 48 · prototype

```
TSharedRef<const SWidget> UE::Sequencer::SSequencerLayerBar::AsWidget() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095814)

Комментарий исходника

```
~ ITrackLaneWidget interface
```

<a id="sym-1095827"></a>

## UE::Sequencer::SSequencerLayerBar::GetAlignment

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.h, строка 49 · prototype

```
FTrackLaneScreenAlignment UE::Sequencer::SSequencerLayerBar::GetAlignment(const ITrackLaneWidgetSpace & ScreenSpace,const FGeometry & InParentGeometry) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095815)

<a id="sym-1095828"></a>

## UE::Sequencer::SSequencerLayerBar::OnPaint

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.h, строка 52 · prototype

```
int32 UE::Sequencer::SSequencerLayerBar::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095817)

Комментарий исходника

```
~ SCompoundWidget interface
```

<a id="sym-1095829"></a>

## UE::Sequencer::SSequencerLayerBar::OnMouseButtonDown

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.h, строка 54 · prototype

```
FReply UE::Sequencer::SSequencerLayerBar::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095818)

<a id="sym-1095830"></a>

## UE::Sequencer::SSequencerLayerBar::OnMouseButtonUp

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.h, строка 55 · prototype

```
FReply UE::Sequencer::SSequencerLayerBar::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095820)

<a id="sym-1095831"></a>

## UE::Sequencer::SSequencerLayerBar::OnMouseEnter

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.h, строка 57 · prototype

```
void UE::Sequencer::SSequencerLayerBar::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095819)

<a id="sym-1095832"></a>

## UE::Sequencer::SSequencerLayerBar::OnMouseLeave

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.h, строка 58 · prototype

```
void UE::Sequencer::SSequencerLayerBar::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095821)

<a id="sym-1095833"></a>

## UE::Sequencer::SSequencerLayerBar::GetHandleVisibility

Source/Editor/Sequencer/Private/Widgets/SSequencerLayerBar.h, строка 60 · prototype

```
EVisibility UE::Sequencer::SSequencerLayerBar::GetHandleVisibility() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095816)

<a id="sym-1095834"></a>

## UE::Sequencer::SSequencerWrapperWidget::Construct

Source/Editor/Sequencer/Private/Widgets/SSequencerWrapper.cpp, строка 10 · function

```
void UE::Sequencer::SSequencerWrapperWidget::Construct(const FArguments & InArgs,const TSharedRef<SSequencer> & InSequencerWidget)
```

AST · строки 10–17

```
12 Записывает в SequencerWidget значение InSequencerWidget
13 Операция — ChildSlot [ SequencerWidget.ToSharedRef() ]
```

<a id="sym-1095835"></a>

## UE::Sequencer::SSequencerWrapperWidget::DestroySequencerWidget

Source/Editor/Sequencer/Private/Widgets/SSequencerWrapper.cpp, строка 19 · function

```
void UE::Sequencer::SSequencerWrapperWidget::DestroySequencerWidget()
```

AST · строки 19–26

```
21 Операция — ChildSlot [ SNullWidget::NullWidget ]
25 Вызывает SequencerWidget.Reset()
```

<a id="sym-1095836"></a>

## UE::Sequencer::SSequencerWrapperWidget::EnablePendingFocusOnHovering

Source/Editor/Sequencer/Private/Widgets/SSequencerWrapper.cpp, строка 28 · function

```
void UE::Sequencer::SSequencerWrapperWidget::EnablePendingFocusOnHovering(const bool InEnabled)
```

AST · строки 28–34

```
30 Если (SequencerWidget)
32   Вызывает SequencerWidget->EnablePendingFocusOnHovering(InEnabled)
```

<a id="sym-1095837"></a>

## UE::Sequencer::SSequencerWrapperWidget::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Widgets/SSequencerWrapper.h, строка 24 · function

```
UE::Sequencer::SSequencerWrapperWidget::SLATE_BEGIN_ARGS(SSequencerWrapperWidget)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1095838"></a>

## UE::Sequencer::SSequencerWrapperWidget::SLATE_END_ARGS

Source/Editor/Sequencer/Private/Widgets/SSequencerWrapper.h, строка 25 · prototype

```
UE::Sequencer::SSequencerWrapperWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1095839"></a>

## UE::Sequencer::SSequencerWrapperWidget::DestroySequencerWidget

Source/Editor/Sequencer/Private/Widgets/SSequencerWrapper.h, строка 30 · prototype

```
void UE::Sequencer::SSequencerWrapperWidget::DestroySequencerWidget()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095835)

Комментарий исходника

```
Destroys the SSequencer widget
```

<a id="sym-1095840"></a>

## UE::Sequencer::SSequencerWrapperWidget::EnablePendingFocusOnHovering

Source/Editor/Sequencer/Private/Widgets/SSequencerWrapper.h, строка 33 · prototype

```
void UE::Sequencer::SSequencerWrapperWidget::EnablePendingFocusOnHovering(const bool InEnabled)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095836)

Комментарий исходника

```
~ Begin ISequencerWidget Interface
```

<a id="sym-1095841"></a>

## UE::Sequencer::SAddToSequencerButton::Construct

Source/Editor/Sequencer/Private/Widgets/Sequencer/SAddToSequencerButton.cpp, строка 18 · function

```
void UE::Sequencer::SAddToSequencerButton::Construct(const FArguments & InArgs)
```

AST · строки 18–35

```
20 Записывает в WeakSequencer значение InArgs._Sequencer
21 Записывает в ExtenderForAddMenuAttr значение InArgs._ExtenderForAddMenu
23 Операция — ChildSlot [ SNew(SPositiveActionButton) .OnGetMenuContent(this, &SAddToSequencerButton::MakeAddMenu) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("Add", "Add")) .IsEnabled_Lambda([this]() { const TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin(); return SequencerPin && !SequencerPin->IsReadOnly(); }) ]
```

<a id="sym-1095842"></a>

## UE::Sequencer::SAddToSequencerButton::Construct::__anon619774d60102

Source/Editor/Sequencer/Private/Widgets/Sequencer/SAddToSequencerButton.cpp, строка 30 · function

```
UE::Sequencer::SAddToSequencerButton::Construct::__anon619774d60102()
```

Лямбда AST · строки 30–33

```
29 Захват лямбды — [this]
31 Объявляет — const TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin();
32 Возвращает SequencerPin && !SequencerPin->IsReadOnly()
```

<a id="sym-1095843"></a>

## UE::Sequencer::SAddToSequencerButton::MakeAddMenu

Source/Editor/Sequencer/Private/Widgets/Sequencer/SAddToSequencerButton.cpp, строка 37 · function

```
TSharedRef<SWidget> UE::Sequencer::SAddToSequencerButton::MakeAddMenu()
```

AST · строки 37–62

```
39 Объявляет — using namespace UE::Sequencer;
41 Объявляет — const TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin();
42 Если (!SequencerPin)
44   Возвращает SNullWidget::NullWidget
47 Объявляет — FMenuBuilder MenuBuilder(true, SequencerPin->GetCommandBindings(), ExtenderForAddMenuAttr.Get());
49 Если (SequencerPin->GetHostCapabilities().bSupportsAddFromContentBrowser)
51   Вызывает MenuBuilder.AddMenuEntry( FSequencerCommands::Get().AddSelectionFromContentBrowser, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Use") )
58 Объявляет — FSequencerOutlinerViewModel* OutlinerViewModel = SequencerPin->GetViewModel()->GetOutliner()->CastThisChecked<FSequencerOutlinerViewModel>();
59 Вызывает OutlinerViewModel->BuildContextMenu(MenuBuilder)
61 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1095844"></a>

## UE::Sequencer::SAddToSequencerButton::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Widgets/Sequencer/SAddToSequencerButton.h, строка 18 · function

```
UE::Sequencer::SAddToSequencerButton::SLATE_BEGIN_ARGS(SAddToSequencerButton)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1095845"></a>

## UE::Sequencer::SAddToSequencerButton::SLATE_ARGUMENT

Source/Editor/Sequencer/Private/Widgets/Sequencer/SAddToSequencerButton.h, строка 20 · prototype

```
UE::Sequencer::SAddToSequencerButton::SLATE_ARGUMENT(TWeakPtr<FSequencer>,Sequencer)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Used to add items to the sequencer instance, detecting whether it is read-only, etc.
```

<a id="sym-1095846"></a>

## UE::Sequencer::SAddToSequencerButton::MakeAddMenu

Source/Editor/Sequencer/Private/Widgets/Sequencer/SAddToSequencerButton.h, строка 36 · prototype

```
TSharedRef<SWidget> UE::Sequencer::SAddToSequencerButton::MakeAddMenu()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095843)

Комментарий исходника

```
@return Add combo button content
```

<a id="sym-1095847"></a>

## UE::Sequencer::FilterRowDetail::MakeSelectedTracksAttr

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.cpp, строка 31 · function

```
FOutlinerExtensionsAttr UE::Sequencer::FilterRowDetail::MakeSelectedTracksAttr(const TSharedRef<FSequencer> & InSequencer)
```

AST · строки 31–49

```
33 Возвращает FOutlinerExtensionsAttr::CreateLambda([WeakSequencer = InSequencer.ToWeakPtr()]() -> TSet<TWeakViewModelPtr<IOutlinerExtension>> { const TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin(); if (!SequencerPin) { return {}; } const TSharedPtr<FSequencerSelection> Selection = SequencerPin->GetViewModel()->GetSelection(); if (!Selection) { return {}; } return Selection->Outliner.GetSelected(); })
```

<a id="sym-1095848"></a>

## UE::Sequencer::FilterRowDetail::MakeSelectedTracksAttr::__anon6d0e80350102

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.cpp, строка 34 · function

```
TSet<TWeakViewModelPtr<IOutlinerExtension>> UE::Sequencer::FilterRowDetail::MakeSelectedTracksAttr::__anon6d0e80350102()
```

Лямбда AST · строки 34–48

```
33 Захват лямбды — [WeakSequencer = InSequencer.ToWeakPtr()]
35 Объявляет — const TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin();
36 Если (!SequencerPin)
38   Возвращает {}
41 Объявляет — const TSharedPtr<FSequencerSelection> Selection = SequencerPin->GetViewModel()->GetSelection();
42 Если (!Selection)
44   Возвращает {}
47 Возвращает Selection->Outliner.GetSelected()
```

<a id="sym-1095849"></a>

## UE::Sequencer::FilterRowDetail::MakeAllTracksAttr

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.cpp, строка 51 · function

```
FOutlinerExtensionsAttr UE::Sequencer::FilterRowDetail::MakeAllTracksAttr(const TSharedRef<FSequencer> & InSequencer)
```

AST · строки 51–58

```
53 Возвращает FOutlinerExtensionsAttr::CreateLambda([WeakSequencer = InSequencer.ToWeakPtr()]() { const TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin(); return SequencerPin ? GetAllTracks(*SequencerPin->GetViewModel()) : TSet<TWeakViewModelPtr<IOutlinerExtension>>(); })
```

<a id="sym-1095850"></a>

## UE::Sequencer::FilterRowDetail::MakeAllTracksAttr::__anon6d0e80350202

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.cpp, строка 54 · function

```
UE::Sequencer::FilterRowDetail::MakeAllTracksAttr::__anon6d0e80350202()
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — [WeakSequencer = InSequencer.ToWeakPtr()]
55 Объявляет — const TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin();
56 Возвращает SequencerPin ? GetAllTracks(*SequencerPin->GetViewModel()) : TSet<TWeakViewModelPtr<IOutlinerExtension>>()
```

<a id="sym-1095851"></a>

## UE::Sequencer::FilterRowDetail::MakeDelegate_AddFilterMenuContent

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.cpp, строка 60 · function

```
FOnGetContent UE::Sequencer::FilterRowDetail::MakeDelegate_AddFilterMenuContent(const TSharedRef<FSequencerFilterBar> & InFilterBar)
```

AST · строки 60–67

```
62 Возвращает FOnGetContent::CreateLambda([Menu = MakeShared<FSequencerTrackFilterMenu>(), WeakFilterBar = InFilterBar.ToWeakPtr()] { const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin(); return ensure(FilterBar) ? Menu->CreateMenu(FilterBar.ToSharedRef()) : SNullWidget::NullWidget; })
```

<a id="sym-1095852"></a>

## UE::Sequencer::FilterRowDetail::MakeDelegate_AddFilterMenuContent::__anon6d0e80350302

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.cpp, строка 63 · function

```
UE::Sequencer::FilterRowDetail::MakeDelegate_AddFilterMenuContent::__anon6d0e80350302
```

Лямбда AST · строки 63–66

```
62 Захват лямбды — [Menu = MakeShared<FSequencerTrackFilterMenu>(), WeakFilterBar = InFilterBar.ToWeakPtr()]
64 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
65 Возвращает ensure(FilterBar) ? Menu->CreateMenu(FilterBar.ToSharedRef()) : SNullWidget::NullWidget
```

<a id="sym-1095853"></a>

## UE::Sequencer::SSequencerSearchAndFilterRow::Construct

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.cpp, строка 69 · function

```
void UE::Sequencer::SSequencerSearchAndFilterRow::Construct(const FArguments & InArgs)
```

AST · строки 69–113

```
71 Записывает в WeakSequencer значение InArgs._Sequencer
72 Записывает в SequencerFilterModel значение InArgs._FilterViewModel
73 Вызывает check(SequencerFilterModel)
75 Операция — ChildSlot [ SNew(SHorizontalBox) // Add Button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SAddToSequencerButton) .Sequencer(InArgs._Sequencer) .ExtenderForAddMenu(InArgs._ExtenderForAddMenu) ] // Advanced Search Filter Combo Button + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ MakeFilterContent(InArgs) ] // View Options Combo Button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SSequencerViewOptionsButton) .OnGetMenuContent_Lambda([this, ViewOptions = MakeShared<FSequencerViewOptionsMenu>()] { const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin(); return Sequencer ? ViewOptions->CreateMenuForSequencer(WeakSequencer, Sequencer->GetCommandBindings().ToSharedRef()) : SNullWidget::NullWidget; }) ] ]
```

<a id="sym-1095854"></a>

## UE::Sequencer::SSequencerSearchAndFilterRow::Construct::__anon6d0e80350402

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.cpp, строка 105 · function

```
UE::Sequencer::SSequencerSearchAndFilterRow::Construct::__anon6d0e80350402
```

Лямбда AST · строки 105–110

```
104 Захват лямбды — [this, ViewOptions = MakeShared<FSequencerViewOptionsMenu>()]
106 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
107 Возвращает Sequencer ? ViewOptions->CreateMenuForSequencer(WeakSequencer, Sequencer->GetCommandBindings().ToSharedRef()) : SNullWidget::NullWidget
```

<a id="sym-1095855"></a>

## UE::Sequencer::SSequencerSearchAndFilterRow::GetActiveSearchBox

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.cpp, строка 115 · function

```
TSharedPtr<SSequencerSearchBox> UE::Sequencer::SSequencerSearchAndFilterRow::GetActiveSearchBox() const
```

AST · строки 115–124

```
117 Операция — static_assert(static_cast<int32>(ELinkedFilterMode::Count) == 2, "Update this switch");
118 Выбор ветви — switch (SequencerFilterModel->GetFilterMode())
120   Ветка ELinkedFilterMode::Linked
120     Возвращает LinkedFilterWidgets->GetSearchBox()
121   Ветка ELinkedFilterMode::Instanced
121     Возвращает InstancedFilterWidgets->GetSearchBox()
122   Ветка default
122     Вызывает checkNoEntry()
122     Возвращает nullptr
```

<a id="sym-1095856"></a>

## UE::Sequencer::SSequencerSearchAndFilterRow::MakeFilterContent

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.cpp, строка 126 · function

```
TSharedRef<SWidget> UE::Sequencer::SSequencerSearchAndFilterRow::MakeFilterContent(const FArguments & InArgs)
```

AST · строки 126–164

```
128 Объявляет — const TSharedPtr<FLinkedFilterViewModel> LinkedFilterViewModel = InArgs._FilterViewModel;
129 Объявляет — const auto MakeWidget = [this, &LinkedFilterViewModel, &InArgs](const TSharedRef<FSequencerFilterBar>& InFilterBar) { const TSharedRef<FSequencer> SequencerPin = WeakSequencer.Pin().ToSharedRef(); const TSharedRef<FHideIsolateShowViewModel> IsolateViewModel = MakeShared<FHideIsolateShowViewModel>( InFilterBar, InFilterBar->GetHideIsolateFilter(), FilterRowDetail::MakeSelectedTracksAttr(SequencerPin), FilterRowDetail::MakeAllTracksAttr(SequencerPin) ); IsolateViewModel->OnRequestScrollToView().AddSP(this, &SSequencerSearchAndFilterRow::ScrollIntoView); const TSharedPtr<ISequencerTrackFilters> TrackFilters = StaticCastSharedPtr<ISequencerTrackFilters>(InFilterBar.ToSharedPtr()); return SNew(SSearchAndFilterWidget, InFilterBar, IsolateViewModel) .OnMakeAddFilterMenuContent(FilterRowDetail::MakeDelegate_AddFilterMenuContent(InFilterBar)) .OnSearchTextChanged_Lambda([InFilterBar](const FText& InSearchText) { InFilterBar->SetTextFilterString(InSearchText.ToString()); }) .BeforeSearchBox() [ SNew(SLinkedFilteringToggleButton, LinkedFilterViewModel.ToSharedRef()) .Visibility(InArgs._FilterToggleButtonVisibility) ]; };
152 Записывает в LinkedFilterWidgets значение MakeWidget(LinkedFilterViewModel->GetLinkedFilterBarImpl())
153 Записывает в InstancedFilterWidgets значение MakeWidget(LinkedFilterViewModel->GetInstancedFilterBarImpl())
154 Возвращает SNew(SFilterLinkStateSwitcher) .LinkedFilterViewModel(InArgs._FilterViewModel) .LinkedContent() [ LinkedFilterWidgets.ToSharedRef() ] .InstancedContent() [ InstancedFilterWidgets.ToSharedRef() ]
```

<a id="sym-1095857"></a>

## UE::Sequencer::SSequencerSearchAndFilterRow::MakeFilterContent::__anon6d0e80350502

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.cpp, строка 130 · function

```
UE::Sequencer::SSequencerSearchAndFilterRow::MakeFilterContent::__anon6d0e80350502(const TSharedRef<FSequencerFilterBar>& InFilterBar)
```

Лямбда AST · строки 130–150

```
129 Захват лямбды — [this, &LinkedFilterViewModel, &InArgs]
131 Объявляет — const TSharedRef<FSequencer> SequencerPin = WeakSequencer.Pin().ToSharedRef();
132 Объявляет — const TSharedRef<FHideIsolateShowViewModel> IsolateViewModel = MakeShared<FHideIsolateShowViewModel>( InFilterBar, InFilterBar->GetHideIsolateFilter(), FilterRowDetail::MakeSelectedTracksAttr(SequencerPin), FilterRowDetail::MakeAllTracksAttr(SequencerPin) );
136 Вызывает IsolateViewModel->OnRequestScrollToView().AddSP(this, &SSequencerSearchAndFilterRow::ScrollIntoView)
138 Объявляет — const TSharedPtr<ISequencerTrackFilters> TrackFilters = StaticCastSharedPtr<ISequencerTrackFilters>(InFilterBar.ToSharedPtr());
139 Возвращает SNew(SSearchAndFilterWidget, InFilterBar, IsolateViewModel) .OnMakeAddFilterMenuContent(FilterRowDetail::MakeDelegate_AddFilterMenuContent(InFilterBar)) .OnSearchTextChanged_Lambda([InFilterBar](const FText& InSearchText) { InFilterBar->SetTextFilterString(InSearchText.ToString()); }) .BeforeSearchBox() [ SNew(SLinkedFilteringToggleButton, LinkedFilterViewModel.ToSharedRef()) .Visibility(InArgs._FilterToggleButtonVisibility) ]
```

<a id="sym-1095858"></a>

## UE::Sequencer::SSequencerSearchAndFilterRow::MakeFilterContent::__anon6d0e80350502::__anon6d0e80350602

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.cpp, строка 142 · function

```
UE::Sequencer::SSequencerSearchAndFilterRow::MakeFilterContent::__anon6d0e80350502::__anon6d0e80350602(const FText& InSearchText)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [InFilterBar]
143 Вызывает InFilterBar->SetTextFilterString(InSearchText.ToString())
```

<a id="sym-1095859"></a>

## UE::Sequencer::SSequencerSearchAndFilterRow::ScrollIntoView

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.cpp, строка 166 · function

```
void UE::Sequencer::SSequencerSearchAndFilterRow::ScrollIntoView(const TWeakViewModelPtr<IOutlinerExtension> & InItem)
```

AST · строки 166–173

```
168 Если (const TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin())
170   Объявляет — const TSharedRef<SSequencer> SequencerWidget = SequencerPin->GetUnderlyingSequencerWidget();
171   Вызывает SequencerWidget->GetTreeView()->RequestScrollIntoView(InItem)
```

<a id="sym-1095860"></a>

## UE::Sequencer::SSequencerSearchAndFilterRow::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.h, строка 26 · function

```
UE::Sequencer::SSequencerSearchAndFilterRow::SLATE_BEGIN_ARGS(SSequencerSearchAndFilterRow)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1095861"></a>

## UE::Sequencer::SSequencerSearchAndFilterRow::SLATE_ARGUMENT

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.h, строка 29 · prototype

```
UE::Sequencer::SSequencerSearchAndFilterRow::SLATE_ARGUMENT(TWeakPtr<FSequencer>,Sequencer)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Used to generate the subwidgets
```

<a id="sym-1095862"></a>

## UE::Sequencer::SSequencerSearchAndFilterRow::GetActiveSearchBox

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.h, строка 48 · prototype

```
TSharedPtr<SSequencerSearchBox> UE::Sequencer::SSequencerSearchAndFilterRow::GetActiveSearchBox() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095855)

Комментарий исходника

```
@return The search box that is currently being displayed.
```

<a id="sym-1095863"></a>

## UE::Sequencer::SSequencerSearchAndFilterRow::MakeFilterContent

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.h, строка 63 · prototype

```
TSharedRef<SWidget> UE::Sequencer::SSequencerSearchAndFilterRow::MakeFilterContent(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095856)

Комментарий исходника

```
@return The filtering widget.
```

<a id="sym-1095864"></a>

## UE::Sequencer::SSequencerSearchAndFilterRow::ScrollIntoView

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerSearchAndFilterRow.h, строка 66 · prototype

```
void UE::Sequencer::SSequencerSearchAndFilterRow::ScrollIntoView(const TWeakViewModelPtr<IOutlinerExtension> & InItem)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095859)

Комментарий исходника

```
Handles request to scroll the item into view.
```

<a id="sym-1095865"></a>

## UE::Sequencer::SSequencerViewOptionsButton::Construct

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerViewOptionsButton.cpp, строка 15 · function

```
void UE::Sequencer::SSequencerViewOptionsButton::Construct(const FArguments & InArgs)
```

AST · строки 15–34

```
17 Операция — ChildSlot [ SNew(SComboButton) .ContentPadding(2.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("ViewOptionsToolTip", "View Options")) .ComboButtonStyle(FAppStyle::Get(), TEXT("SimpleComboButtonWithIcon")) .OnGetMenuContent(InArgs._OnGetMenuContent) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush(TEXT("Icons.Settings"))) ] ]
```

<a id="sym-1095866"></a>

## UE::Sequencer::SSequencerViewOptionsButton::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerViewOptionsButton.h, строка 16 · function

```
UE::Sequencer::SSequencerViewOptionsButton::SLATE_BEGIN_ARGS(SSequencerViewOptionsButton)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1095867"></a>

## UE::Sequencer::SSequencerViewOptionsButton::SLATE_EVENT

Source/Editor/Sequencer/Private/Widgets/Sequencer/SSequencerViewOptionsButton.h, строка 18 · prototype

```
UE::Sequencer::SSequencerViewOptionsButton::SLATE_EVENT(FOnGetContent,OnGetMenuContent)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Gets the content of the view options.
```

<a id="sym-1095868"></a>

## SMarkedFrameDetails::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Widgets/Sidebar/SMarkedFrameDetails.h, строка 17 · function

```
SMarkedFrameDetails::SLATE_BEGIN_ARGS(SMarkedFrameDetails)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-1095869"></a>

## SMarkedFrameDetails::SLATE_END_ARGS

Source/Editor/Sequencer/Private/Widgets/Sidebar/SMarkedFrameDetails.h, строка 19 · function

```
SMarkedFrameDetails::SLATE_END_ARGS()
```

Границы Ctags · строки 19–80

```
23 Записывает в WeakSequencer значение InWeakSequencer
25 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
26 Если (!Sequencer.IsValid())
28   Завершает вызов без значения
31 Объявляет — const UMovieSceneSequence* const FocusedMovieSceneSequence = Sequencer->GetFocusedMovieSceneSequence();
32 Если (!IsValid(FocusedMovieSceneSequence))
34   Завершает вызов без значения
37 Объявляет — UMovieScene* const FocusedMovieScene = FocusedMovieSceneSequence->GetMovieScene();
38 Если (!IsValid(FocusedMovieScene))
40   Завершает вызов без значения
43 Если (FocusedMovieScene->GetMarkedFrames().Num() == 0)
45   Завершает вызов без значения
48 Записывает в WeakMovieSceneToModify значение FocusedMovieScene
50 Объявляет — FDetailsViewArgs DetailsViewArgs;
51 Записывает в DetailsViewArgs.bAllowSearch значение false
52 Записывает в DetailsViewArgs.bShowScrollBar значение false
53 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
54 Записывает в DetailsViewArgs.NotifyHook значение this
56 Объявляет — FStructureDetailsViewArgs StructureDetailsViewArgs;
57 Записывает в StructureDetailsViewArgs.bShowObjects значение true
58 Записывает в StructureDetailsViewArgs.bShowAssets значение true
59 Записывает в StructureDetailsViewArgs.bShowClasses значение true
60 Записывает в StructureDetailsViewArgs.bShowInterfaces значение true
62 Объявляет — const TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(FMovieSceneMarkedFrame::StaticStruct() , (uint8*)&FocusedMovieScene->GetMarkedFrames()[InMarkedFrameIndex]);
65 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
67 Записывает в DetailsView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureDetailsViewArgs, nullptr)
69 Вызывает DetailsView->GetDetailsView()->RegisterInstancedCustomPropertyTypeLayout(TEXT("FrameNumber"), FOnGetPropertyTypeCustomizationInstance::CreateSP(Sequencer.ToSharedRef(), &FSequencer::MakeFrameNumberDetailsCustomization))
72 Вызывает DetailsView->SetStructureData(StructOnScope)
74 Операция — ChildSlot [ DetailsView->GetWidget().ToSharedRef() ]
79 Вызывает SetEnabled(!AreMarkedFramesLocked())
```

<a id="sym-1095870"></a>

## SMarkedFrameDetails::NotifyPreChange

Source/Editor/Sequencer/Private/Widgets/Sidebar/SMarkedFrameDetails.h, строка 84 · function

```
void SMarkedFrameDetails::NotifyPreChange(FProperty * InPropertyAboutToChange)
```

AST · строки 84–90

```
86 Если (WeakMovieSceneToModify.IsValid())
88   Вызывает WeakMovieSceneToModify->Modify()
```

<a id="sym-1095871"></a>

## SMarkedFrameDetails::NotifyPreChange

Source/Editor/Sequencer/Private/Widgets/Sidebar/SMarkedFrameDetails.h, строка 92 · function

```
void SMarkedFrameDetails::NotifyPreChange(FEditPropertyChain * InPropertyAboutToChange)
```

AST · строки 92–98

```
94 Если (WeakMovieSceneToModify.IsValid())
96   Вызывает WeakMovieSceneToModify->Modify()
```

<a id="sym-1095872"></a>

## SMarkedFrameDetails::AreMarkedFramesLocked

Source/Editor/Sequencer/Private/Widgets/Sidebar/SMarkedFrameDetails.h, строка 102 · function

```
bool SMarkedFrameDetails::AreMarkedFramesLocked() const
```

AST · строки 102–126

```
104 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
105 Если (!Sequencer.IsValid())
107   Возвращает false
110 Если (Sequencer->IsReadOnly())
112   Возвращает true
115 Объявляет — const UMovieSceneSequence* const FocusedMovieSceneSequence = Sequencer->GetFocusedMovieSceneSequence();
116 Если (IsValid(FocusedMovieSceneSequence))
118   Объявляет — const UMovieScene* const MovieScene = FocusedMovieSceneSequence->GetMovieScene();
119   Если (IsValid(MovieScene))
121     Возвращает MovieScene->IsReadOnly() ? true : MovieScene->AreMarkedFramesLocked()
125 Возвращает false
```

<a id="sym-1095873"></a>

## STrackDetails::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Widgets/Sidebar/STrackDetails.h, строка 22 · function

```
STrackDetails::SLATE_BEGIN_ARGS(STrackDetails)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-1095874"></a>

## STrackDetails::SLATE_ARGUMENT

Source/Editor/Sequencer/Private/Widgets/Sidebar/STrackDetails.h, строка 24 · function

```
STrackDetails::SLATE_ARGUMENT(TOptional<FDetailsViewArgs>,ViewArgs)
```

Границы Ctags · строки 24–88

```
31 Записывает в WeakObjectsToModify значение InWeakObjects
32 Записывает в WeakSequencer значение InWeakSequencer
34 Записывает в bNotifyMovieSceneDataChanged значение InArgs._NotifyMovieSceneDataChanged
36 Объявляет — const TSharedPtr<FSequencer> Sequencer = InWeakSequencer.Pin();
37 Вызывает check(Sequencer.IsValid())
39 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
41 Объявляет — FDetailsViewArgs DetailsViewArgs;
42 Если (InArgs._ViewArgs.IsSet())
44   Записывает в DetailsViewArgs значение InArgs._ViewArgs.GetValue()
46 Иначе
48   Записывает в DetailsViewArgs.bAllowSearch значение false
49   Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение true
50   Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
51   Записывает в DetailsViewArgs.bHideSelectionTip значение true
52   Записывает в DetailsViewArgs.bLockable значение false
53   Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
54   Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
55   Записывает в DetailsViewArgs.bShowOptions значение false
56   Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
57   Записывает в DetailsViewArgs.bShowScrollBar значение false
58   Записывает в DetailsViewArgs.NotifyHook значение this
59   Записывает в DetailsViewArgs.ColumnWidth значение 0.45f
62 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
64 Перебор — for (const TPair<UStruct*, FOnGetDetailCustomizationInstance>& Instance : InArgs._Customizations.DetailCustomizationInstances)
66   Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(Instance.Key, Instance.Value)
68 Перебор — for (const TPair<FName, FOnGetPropertyTypeCustomizationInstance>& Instance : InArgs._Customizations.PropertyTypeCustomizationInstances)
70   Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout(Instance.Key, Instance.Value)
73 Вызывает DetailsView->SetIsPropertyVisibleDelegate( FIsPropertyVisible::CreateLambda([](const FPropertyAndParent& PropertyAndParent) { return FPropertyEditorPermissionList::Get().DoesPropertyPassFilter(PropertyAndParent.Property.GetOwnerStruct(), PropertyAndParent.Property.GetFName()); }))
79 Вызывает Sequencer->OnInitializeDetailsPanel().Broadcast(DetailsView.ToSharedRef(), Sequencer.ToSharedRef())
80 Вызывает DetailsView->SetObjects(InWeakObjects)
82 Операция — ChildSlot [ DetailsView.ToSharedRef() ]
87 Вызывает SetEnabled(!Sequencer->IsReadOnly())
```

<a id="sym-1095875"></a>

## STrackDetails::SLATE_ARGUMENT::__anon25c82a520102

Source/Editor/Sequencer/Private/Widgets/Sidebar/STrackDetails.h, строка 75 · function

```
STrackDetails::SLATE_ARGUMENT::__anon25c82a520102(const FPropertyAndParent& PropertyAndParent)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — []
76 Возвращает FPropertyEditorPermissionList::Get().DoesPropertyPassFilter(PropertyAndParent.Property.GetOwnerStruct(), PropertyAndParent.Property.GetFName())
```

<a id="sym-1095876"></a>

## STrackDetails::NotifyPreChange

Source/Editor/Sequencer/Private/Widgets/Sidebar/STrackDetails.h, строка 92 · function

```
void STrackDetails::NotifyPreChange(FProperty * const InPropertyAboutToChange)
```

Передаёт управление ModifyObjects без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает ModifyObjects()
```

<a id="sym-1095877"></a>

## STrackDetails::NotifyPreChange

Source/Editor/Sequencer/Private/Widgets/Sidebar/STrackDetails.h, строка 97 · function

```
void STrackDetails::NotifyPreChange(FEditPropertyChain * const InPropertyAboutToChange)
```

Передаёт управление ModifyObjects без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает ModifyObjects()
```

<a id="sym-1095878"></a>

## STrackDetails::NotifyPostChange

Source/Editor/Sequencer/Private/Widgets/Sidebar/STrackDetails.h, строка 102 · function

```
void STrackDetails::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * const InPropertyThatChanged)
```

AST · строки 102–113

```
104 Если (!bNotifyMovieSceneDataChanged)
106   Завершает вызов без значения
109 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
111   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1095879"></a>

## STrackDetails::GetDetailsView

Source/Editor/Sequencer/Private/Widgets/Sidebar/STrackDetails.h, строка 117 · function

```
TSharedPtr<IDetailsView> STrackDetails::GetDetailsView() const
```

AST · строки 117–120

```
119 Возвращает DetailsView
```

<a id="sym-1095880"></a>

## STrackDetails::ModifyObjects

Source/Editor/Sequencer/Private/Widgets/Sidebar/STrackDetails.h, строка 123 · function

```
void STrackDetails::ModifyObjects()
```

AST · строки 123–132

```
125 Перебор — for (const TWeakObjectPtr<>& WeakObject : WeakObjectsToModify)
127   Если (WeakObject.IsValid())
129     Вызывает WeakObject->Modify()
```

<a id="sym-1095881"></a>

## UE::Sequencer::Private::GetKeyEditData

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 38 · function

```
FKeyEditData UE::Sequencer::Private::GetKeyEditData(const FKeySelection & InKeySelection)
```

AST · строки 38–89

```
40 Если (InKeySelection.Num() == 1)
42   Перебор — for (const FKeyHandle Key : InKeySelection)
44     Если (const TSharedPtr<FChannelModel> Channel = InKeySelection.GetModelForKey(Key))
46       Объявляет — FKeyEditData KeyEditData;
47       Записывает в KeyEditData.KeyStruct значение Channel->GetKeyArea()->GetKeyStruct(Key)
48       Записывает в KeyEditData.OwningSection значение Channel->GetSection()
49       Если (const FMovieSceneChannelMetaData* MetaData = Channel->GetKeyArea()->GetChannel().GetMetaData())
51         Записывает в KeyEditData.OwningObject значение MetaData->WeakOwningObject
53       Возвращает KeyEditData
57 Иначе
59   Объявляет — TArray<FKeyHandle> KeyHandles;
60   Объявляет — UMovieSceneSection* CommonSection = nullptr;
61   Перебор — for (FKeyHandle Key : InKeySelection)
63     Объявляет — TSharedPtr<FChannelModel> Channel = InKeySelection.GetModelForKey(Key);
64     Если (Channel.IsValid())
66       Вызывает KeyHandles.Add(Key)
67       Если (!CommonSection)
69         Записывает в CommonSection значение Channel->GetSection()
71       Иначе
71         Если (CommonSection != Channel->GetSection())
73           Записывает в CommonSection значение nullptr
74           Выходит из ближайшего цикла или switch — break;
79   Если (CommonSection)
81     Объявляет — FKeyEditData KeyEditData;
82     Записывает в KeyEditData.KeyStruct значение CommonSection->GetKeyStruct(KeyHandles)
83     Записывает в KeyEditData.OwningSection значение CommonSection
84     Возвращает KeyEditData
88 Возвращает FKeyEditData()
```

<a id="sym-1095882"></a>

## UE::Sequencer::Private::GetSelection

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 91 · function

```
TSharedPtr<FSequencerSelection> UE::Sequencer::Private::GetSelection(const ISequencer & InSequencer)
```

AST · строки 91–100

```
93 Объявляет — const TSharedPtr<FSequencerEditorViewModel> ViewModel = InSequencer.GetViewModel();
94 Если (!ViewModel.IsValid())
96   Возвращает nullptr
99 Возвращает ViewModel->GetSelection()
```

<a id="sym-1095883"></a>

## FSequencerSelectionDrawer::FSequencerSelectionDrawer

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 105 · function

```
FSequencerSelectionDrawer::FSequencerSelectionDrawer(const TWeakPtr<FSequencer> & InWeakSequencer)
```

AST · строки 105–108

```
106 Инициализирует — : WeakSequencer(InWeakSequencer)
107 Пустое тело функции.
```

<a id="sym-1095884"></a>

## FSequencerSelectionDrawer::~FSequencerSelectionDrawer

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 110 · function

```
FSequencerSelectionDrawer::~FSequencerSelectionDrawer()
```

Передаёт управление UnbindEvents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает UnbindEvents()
```

<a id="sym-1095885"></a>

## FSequencerSelectionDrawer::GetUniqueId

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 115 · function

```
FName FSequencerSelectionDrawer::GetUniqueId() const
```

AST · строки 115–118

```
117 Возвращает UniqueId
```

<a id="sym-1095886"></a>

## FSequencerSelectionDrawer::GetSectionId

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 120 · function

```
FName FSequencerSelectionDrawer::GetSectionId() const
```

Возвращает результат TEXT с аргументами "Selection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает TEXT("Selection")
```

<a id="sym-1095887"></a>

## FSequencerSelectionDrawer::GetSectionDisplayText

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 125 · function

```
FText FSequencerSelectionDrawer::GetSectionDisplayText() const
```

Возвращает результат LOCTEXT с аргументами "SelectionDisplayText", "Selection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает LOCTEXT("SelectionDisplayText", "Selection")
```

<a id="sym-1095888"></a>

## FSequencerSelectionDrawer::CreateContentWidget

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 130 · function

```
TSharedRef<SWidget> FSequencerSelectionDrawer::CreateContentWidget()
```

AST · строки 130–155

```
132 Вызывает BindEvents()
134 Объявляет — const TSharedRef<SScrollBox> OutWidget = SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("NoBorder"))) .Padding(0.f) [ SAssignNew(ContentBox, SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ CreateNoSelectionHintText() ] ] ];
150 Вызывает ContentBox->RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &FSequencerSelectionDrawer::TickContentBox))
152 Вызывает RequestSelectionUpdate()
154 Возвращает OutWidget
```

<a id="sym-1095889"></a>

## FSequencerSelectionDrawer::BindEvents

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 157 · function

```
void FSequencerSelectionDrawer::BindEvents()
```

AST · строки 157–187

```
159 Объявляет — using namespace UE::Sequencer;
161 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
162 Если (!Sequencer.IsValid())
164   Завершает вызов без значения
167 Вызывает UnbindEvents()
169 Записывает в ActorAddedToSequencerDelegate значение Sequencer->OnActorAddedToSequencer().AddLambda([this](AActor* InActor, const FGuid InGuid) { RequestSelectionUpdate(); })
174 Записывает в MovieSceneDataChangedDelegate значение Sequencer->OnMovieSceneDataChanged().AddLambda([this](const EMovieSceneDataChangeType InChangeType) { // Update when a channel is overriden with a curve extension if (InChangeType == EMovieSceneDataChangeType::MovieSceneStructureItemsChanged) { RequestSelectionUpdate(); } })
183 Если (const TSharedPtr<FSequencerSelection> SequencerSelection = UE::Sequencer::Private::GetSelection(*Sequencer.Get()))
185   Вызывает SequencerSelection->OnChanged.AddSP(this, &FSequencerSelectionDrawer::RequestSelectionUpdate)
```

<a id="sym-1095890"></a>

## FSequencerSelectionDrawer::BindEvents::__anon6bcfce350102

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 170 · function

```
FSequencerSelectionDrawer::BindEvents::__anon6bcfce350102(AActor* InActor, const FGuid InGuid)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [this]
171 Вызывает RequestSelectionUpdate()
```

<a id="sym-1095891"></a>

## FSequencerSelectionDrawer::BindEvents::__anon6bcfce350202

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 175 · function

```
FSequencerSelectionDrawer::BindEvents::__anon6bcfce350202(const EMovieSceneDataChangeType InChangeType)
```

Лямбда AST · строки 175–181

```
174 Захват лямбды — [this]
177 Если (InChangeType == EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
179   Вызывает RequestSelectionUpdate()
```

<a id="sym-1095892"></a>

## FSequencerSelectionDrawer::UnbindEvents

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 189 · function

```
void FSequencerSelectionDrawer::UnbindEvents()
```

AST · строки 189–214

```
191 Объявляет — using namespace UE::Sequencer;
193 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
194 Если (!Sequencer.IsValid())
196   Завершает вызов без значения
199 Если (ActorAddedToSequencerDelegate.IsValid())
201   Вызывает Sequencer->OnActorAddedToSequencer().Remove(ActorAddedToSequencerDelegate)
202   Вызывает ActorAddedToSequencerDelegate.Reset()
204 Если (MovieSceneDataChangedDelegate.IsValid())
206   Вызывает Sequencer->OnMovieSceneDataChanged().Remove(MovieSceneDataChangedDelegate)
207   Вызывает MovieSceneDataChangedDelegate.Reset()
210 Если (const TSharedPtr<FSequencerSelection> SequencerSelection = UE::Sequencer::Private::GetSelection(*Sequencer.Get()))
212   Вызывает SequencerSelection->OnChanged.RemoveAll(this)
```

<a id="sym-1095893"></a>

## FSequencerSelectionDrawer::ResetContent

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 216 · function

```
void FSequencerSelectionDrawer::ResetContent()
```

AST · строки 216–226

```
218 Если (ContentBox.IsValid())
220   Вызывает ContentBox->ClearChildren()
223 Вызывает CurveChannelExtension.Reset()
225 Вызывает ChannelExtensions.Reset()
```

<a id="sym-1095894"></a>

## FSequencerSelectionDrawer::TickContentBox

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 228 · function

```
EActiveTimerReturnType FSequencerSelectionDrawer::TickContentBox(const double InCurrentTime,const float InDeltaTime)
```

AST · строки 228–237

```
230 Если (ContentBox.IsValid() && bRequestSelectionUpdate)
232   Записывает в bRequestSelectionUpdate значение false
233   Вызывает UpdateFromSelectionNextFrame()
236 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1095895"></a>

## FSequencerSelectionDrawer::RequestSelectionUpdate

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 239 · function

```
void FSequencerSelectionDrawer::RequestSelectionUpdate()
```

Выполняет присваивание bRequestSelectionUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 239–242

```
241 Записывает в bRequestSelectionUpdate значение true
```

<a id="sym-1095896"></a>

## FSequencerSelectionDrawer::UpdateFromSelectionNextFrame

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 244 · function

```
void FSequencerSelectionDrawer::UpdateFromSelectionNextFrame()
```

AST · строки 244–327

```
246 Объявляет — using namespace UE::Sequencer;
248 Вызывает ResetContent()
250 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
251 Если (!Sequencer.IsValid())
253   Завершает вызов без значения
256 Объявляет — const TSharedPtr<FSequencerSelection> SequencerSelection = UE::Sequencer::Private::GetSelection(*Sequencer.Get());
257 Если (!SequencerSelection.IsValid())
259   Завершает вызов без значения
262 Объявляет — const TSharedRef<FSequencerSelection> SelectionRef = SequencerSelection.ToSharedRef();
264 Объявляет — auto AddToContent = [this](const TSharedRef<SWidget>& InWidget) { if (ContentBox.IsValid()) { ContentBox->AddSlot() .AutoHeight() [ InWidget ]; } };
276 Если (SelectionRef->Outliner.Num() > 0 || SelectionRef->TrackArea.Num() > 0 || SelectionRef->KeySelection.Num() > 0 || SelectionRef->MarkedFrames.Num() > 0)
281   Объявляет — const ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>(TEXT("Sequencer"));
282   Объявляет — const TSharedPtr<FExtensibilityManager> SidebarExtensibilityManager = SequencerModule.GetSidebarExtensibilityManager();
284   Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/false , Sequencer->GetCommandBindings() , SidebarExtensibilityManager->GetAllExtenders() , /*bInCloseSelfOnly=*/true, &FCoreStyle::Get(), /*bInSearchable=*/true, TEXT("Sequencer.Sidebar"));
298   Вызывает BuildKeySelectionDetails(SelectionRef, MenuBuilder)
301   Объявляет — const bool bIsKeySelected = SequencerSelection->KeySelection.Num() > 0;
302   Если (bIsKeySelected)
304     Вызывает AddToContent(MenuBuilder.MakeWidget())
305     Завершает вызов без значения
309   Вызывает BuildTrackAreaDetails(SelectionRef, MenuBuilder)
312   Объявляет — const bool bIsTrackAreaSelected = SequencerSelection->TrackArea.Num() > 0;
313   Если (!bIsTrackAreaSelected)
315     Вызывает BuildOutlinerDetails(SelectionRef, MenuBuilder)
319   Вызывает BuildMarkedFrameDetails(SelectionRef, MenuBuilder)
321   Вызывает AddToContent(MenuBuilder.MakeWidget())
323 Иначе
325   Вызывает AddToContent(CreateNoSelectionHintText())
```

<a id="sym-1095897"></a>

## FSequencerSelectionDrawer::UpdateFromSelectionNextFrame::__anon6bcfce350302

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 265 · function

```
FSequencerSelectionDrawer::UpdateFromSelectionNextFrame::__anon6bcfce350302(const TSharedRef<SWidget>& InWidget)
```

Лямбда AST · строки 265–274

```
264 Захват лямбды — [this]
266 Если (ContentBox.IsValid())
268   Операция — ContentBox->AddSlot() .AutoHeight() [ InWidget ]
```

<a id="sym-1095898"></a>

## FSequencerSelectionDrawer::BuildKeySelectionDetails

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 329 · function

```
void FSequencerSelectionDrawer::BuildKeySelectionDetails(const TSharedRef<UE::Sequencer::FSequencerSelection> & InSelection,FMenuBuilder & MenuBuilder)
```

AST · строки 329–347

```
331 Если (InSelection->KeySelection.Num() == 0)
333   Завершает вызов без значения
336 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
337 Если (!Sequencer.IsValid())
339   Завершает вызов без значения
342 Вызывает MenuBuilder.BeginSection(TEXT("KeyEdit"), LOCTEXT("KeyEditMenuSection", "Key Edit"))
344 Вызывает MenuBuilder.AddWidget(CreateKeyFrameDetails(InSelection).ToSharedRef(), FText::GetEmpty(), /*bInNoIndent=*/true)
346 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1095899"></a>

## FSequencerSelectionDrawer::BuildTrackAreaDetails

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 349 · function

```
void FSequencerSelectionDrawer::BuildTrackAreaDetails(const TSharedRef<UE::Sequencer::FSequencerSelection> & InSelection,FMenuBuilder & MenuBuilder)
```

AST · строки 349–371

```
351 Объявляет — using namespace UE::Sequencer;
353 Объявляет — TArray<TWeakObjectPtr<>> AllSectionObjects;
355 Перебор — for (const FViewModelPtr TrackAreaItem : InSelection->TrackArea)
357   Если (const TViewModelPtr<FSectionModel> SectionModel = TrackAreaItem.ImplicitCast())
359     Объявляет — UMovieSceneSection* const Section = SectionModel->GetSection();
360     Если (IsValid(Section))
362       Вызывает AllSectionObjects.Add(SectionModel->GetSection())
367 Если (!AllSectionObjects.IsEmpty())
369   Вызывает SequencerHelpers::BuildEditSectionMenu(WeakSequencer, AllSectionObjects, MenuBuilder, false)
```

<a id="sym-1095900"></a>

## FSequencerSelectionDrawer::BuildOutlinerDetails

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 373 · function

```
void FSequencerSelectionDrawer::BuildOutlinerDetails(const TSharedRef<UE::Sequencer::FSequencerSelection> & InSelection,FMenuBuilder & MenuBuilder)
```

AST · строки 373–510

```
375 Объявляет — using namespace UE::Sequencer;
377 Если (InSelection->Outliner.Num() == 0)
379   Завершает вызов без значения
382 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
383 Если (!Sequencer.IsValid())
385   Завершает вызов без значения
388 Объявляет — TArray<TWeakObjectPtr<>> WeakFolderObjects;
389 Объявляет — TArray<TWeakObjectPtr<>> WeakSectionObjects;
390 Объявляет — TArray<TWeakObjectPtr<>> WeakTrackObjects;
391 Объявляет — TArray<TWeakObjectPtr<>> WeakDecorationObjects;
392 Объявляет — TSet<TViewModelPtr<FObjectBindingModel>> ObjectBindings;
393 Объявляет — TSet<TViewModelPtr<FChannelGroupOutlinerModel>> ChannelGroups;
394 Объявляет — TArray<TPair<TWeakObjectPtr<UMovieSceneTrack>, int32>> SelectedTrackRows;
396 Объявляет — bool bIsSectionOutliner = false;
397 Перебор — for (const FViewModelPtr OutlinerItem : InSelection->Outliner)
399   Если (const TViewModelPtr<ISectionOwnerExtension> SectionOwner = OutlinerItem.ImplicitCast())
401     Вызывает WeakSectionObjects.Append(SectionOwner->GetSections())
404   Если (const TViewModelPtr<ITrackExtension> TrackExtension = OutlinerItem.ImplicitCast())
406     Объявляет — UMovieSceneTrack* Track = TrackExtension->GetTrack();
407     Если (IsValid(Track))
409       Вызывает WeakTrackObjects.Add(Track)
411       Если (Track->SupportsMultipleRows() && Track->GetMaxRowIndex() == 0)
413         Вызывает SelectedTrackRows.Add(TPair<TWeakObjectPtr<UMovieSceneTrack>, int32>(Track, 0))
417   Иначе
417     Если (const TViewModelPtr<ITrackRowExtension> TrackRowExtension = OutlinerItem.ImplicitCast())
419       Объявляет — UMovieSceneTrack* Track = TrackRowExtension->GetParentTrack();
420       Если (IsValid(Track))
422         Вызывает WeakTrackObjects.Add(Track)
423         Вызывает SelectedTrackRows.Add(TPair<TWeakObjectPtr<UMovieSceneTrack>, int32>(Track, TrackRowExtension->GetRowIndex()))
426     Иначе
426       Если (const TViewModelPtr<FObjectBindingModel> ObjectBindingModel = OutlinerItem.ImplicitCast())
428         Вызывает ObjectBindings.Add(ObjectBindingModel)
429         Вызывает SequencerHelpers::BuildObjectBindingMenu(WeakSequencer, ObjectBindingModel, MenuBuilder)
431       Иначе
431         Если (const TViewModelPtr<FFolderModel> FolderModel = OutlinerItem.ImplicitCast())
433           Вызывает WeakFolderObjects.Add(FolderModel->GetFolder())
436         Иначе
436           Если (const TViewModelPtr<FChannelGroupOutlinerModel> ChannelGroupOutlinerModel = OutlinerItem.ImplicitCast())
438             Вызывает ChannelGroups.Add(ChannelGroupOutlinerModel)
441           Иначе
441             Если (const TViewModelPtr<FDecorationOutlinerModel> DecorationOutlinerModel = OutlinerItem.ImplicitCast())
443               Если (UObject* Decoration = DecorationOutlinerModel->GetDecoration())
445                 Вызывает WeakDecorationObjects.AddUnique(Decoration)
448             Иначе
448               Если (const TViewModelPtr<FSectionOutlinerModel> SectionOutlinerModel = OutlinerItem.ImplicitCast())
450                 Записывает в bIsSectionOutliner значение true
454 Если (!WeakFolderObjects.IsEmpty())
456   Объявляет — const TSharedRef<STrackDetails> TrackDetails = SNew(STrackDetails, WeakFolderObjects, Sequencer.ToSharedRef()) .NotifyMovieSceneDataChanged(true);
458   Вызывает MenuBuilder.AddWidget(TrackDetails, FText::GetEmpty(), true)
461 Если (!ObjectBindings.IsEmpty())
463   Вызывает MenuBuilder.BeginSection(TEXT("Possessable"))
464   Вызывает MenuBuilder.EndSection()
471 Если (!ChannelGroups.IsEmpty())
473   Вызывает BuildExtensionDetails(ChannelGroups, MenuBuilder)
477 Если (!SelectedTrackRows.IsEmpty() && !Algo::AnyOf(SelectedTrackRows, [](const TPair<TWeakObjectPtr<UMovieSceneTrack>, int32> TrackRow) { return TrackRow.Key.IsValid() && !TrackRow.Key->SupportsMultipleRows(); }))
481   Вызывает MenuBuilder.BeginSection(TEXT("TrackRowMetadata"))
485   Вызывает MenuBuilder.EndSection()
488 Если (!WeakTrackObjects.IsEmpty())
490   Вызывает SequencerHelpers::BuildEditTrackMenu(WeakSequencer, WeakTrackObjects, MenuBuilder, false)
494 Если (!WeakDecorationObjects.IsEmpty())
496   Вызывает SequencerHelpers::BuildEditDecorationMenu(WeakSequencer, WeakDecorationObjects, MenuBuilder)
500 Если (WeakSectionObjects.Num() == 1 && WeakSectionObjects[0].IsValid())
502   Если (UMovieSceneSection* Section = Cast<UMovieSceneSection>(WeakSectionObjects[0].Get()))
504     Если (bIsSectionOutliner || (!Section->GetRange().HasLowerBound() && !Section->GetRange().HasUpperBound()))
506       Вызывает SequencerHelpers::BuildEditSectionMenu(WeakSequencer, WeakSectionObjects, MenuBuilder, false)
```

<a id="sym-1095901"></a>

## FSequencerSelectionDrawer::BuildOutlinerDetails::__anon6bcfce350402

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 477 · function

```
FSequencerSelectionDrawer::BuildOutlinerDetails::__anon6bcfce350402(const TPair<TWeakObjectPtr<UMovieSceneTrack>, int32> TrackRow)
```

Лямбда AST · строки 477–479

```
477 Захват лямбды — []
478 Возвращает TrackRow.Key.IsValid() && !TrackRow.Key->SupportsMultipleRows()
```

<a id="sym-1095902"></a>

## FSequencerSelectionDrawer::BuildMarkedFrameDetails

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 512 · function

```
void FSequencerSelectionDrawer::BuildMarkedFrameDetails(const TSharedRef<UE::Sequencer::FSequencerSelection> & InSelection,FMenuBuilder & MenuBuilder)
```

AST · строки 512–528

```
514 Если (InSelection->MarkedFrames.Num() == 0)
516   Завершает вызов без значения
519 Вызывает MenuBuilder.BeginSection(TEXT("MarkedFrames"), LOCTEXT("MarkedFramesMenuSection", "Marked Frames"))
521 Перебор — for (const int32 MarkIndex : InSelection->MarkedFrames)
523   Объявляет — const TSharedRef<SMarkedFrameDetails> MarkedFrameDetails = SNew(SMarkedFrameDetails, MarkIndex, WeakSequencer);
524   Вызывает MenuBuilder.AddWidget(MarkedFrameDetails, FText::GetEmpty(), /*bInNoIndent=*/true)
527 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1095903"></a>

## FSequencerSelectionDrawer::BuildExtensionDetails

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 530 · function

```
void FSequencerSelectionDrawer::BuildExtensionDetails(const TSet<UE::Sequencer::TViewModelPtr<UE::Sequencer::FChannelGroupOutlinerModel>> & InChannelGroups,FMenuBuilder & MenuBuilder)
```

AST · строки 530–595

```
532 Объявляет — using namespace UE::Sequencer;
534 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
535 Если (!Sequencer.IsValid())
537   Завершает вызов без значения
540 Объявляет — const ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>(TEXT("Sequencer"));
541 Объявляет — const TSharedPtr<FExtensibilityManager> SidebarExtensibilityManager = SequencerModule.GetSidebarExtensibilityManager();
542 Объявляет — const TSharedPtr<FExtender> Extender = SidebarExtensibilityManager->GetAllExtenders();
544 Объявляет — TArray<FName> ChannelTypeNames;
545 Объявляет — TArray<ISequencerChannelInterface*> ChannelInterfaces;
546 Объявляет — TArray<FMovieSceneChannelHandle> ChannelHandles;
547 Объявляет — TArray<TWeakObjectPtr<UMovieSceneSection>> WeakSceneSections;
549 Перебор — for (const TViewModelPtr<FChannelGroupOutlinerModel>& ChannelModel : InChannelGroups)
551   Перебор — for (const TSharedRef<IKeyArea>& KeyArea : ChannelModel->GetAllKeyAreas())
553     Если (ISequencerChannelInterface* const SequencerChannelIterface = KeyArea->FindChannelEditorInterface())
555       Объявляет — const FMovieSceneChannelHandle& Channel = KeyArea->GetChannel();
557       Вызывает ChannelTypeNames.Add(Channel.GetChannelTypeName())
558       Вызывает ChannelInterfaces.Add(SequencerChannelIterface)
559       Вызывает ChannelHandles.Add(Channel)
560       Вызывает WeakSceneSections.Add(KeyArea->GetOwningSection())
566 Объявляет — bool bAllChannelNamesEqual = AreAllSameNames(ChannelTypeNames);
569 Если (ChannelInterfaces.Num() > 0)
571   Если (bAllChannelNamesEqual)
573     Если (const TSharedPtr<ISidebarChannelExtension> ChannelExtension = ChannelInterfaces[0]->ExtendSidebarMenu_Raw(MenuBuilder, Extender, ChannelHandles, WeakSceneSections, WeakSequencer))
575       Вызывает ChannelExtensions.Add(ChannelExtension)
578   Иначе
581     Цикл — for (int32 Index = 0; Index < ChannelInterfaces.Num(); ++Index)
583       Если (const TSharedPtr<ISidebarChannelExtension> ChannelExtension = ChannelInterfaces[Index]->ExtendSidebarMenu_Raw(MenuBuilder, Extender, { ChannelHandles[Index] }, { WeakSceneSections[Index] }, WeakSequencer))
585         Вызывает ChannelExtensions.Add(ChannelExtension)
592 Записывает в CurveChannelExtension значение MakeShared<FCurveChannelSectionSidebarExtension>(Sequencer)
593 Вызывает CurveChannelExtension->AddSections(WeakSceneSections)
594 Вызывает CurveChannelExtension->ExtendMenu(MenuBuilder, false)
```

<a id="sym-1095904"></a>

## FSequencerSelectionDrawer::CreateHintText

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 597 · function

```
TSharedRef<SWidget> FSequencerSelectionDrawer::CreateHintText(const FText & InMessage)
```

AST · строки 597–607

```
599 Возвращает SNew(SBox) .HAlign(HAlign_Center) .Padding(2.f, 12.f, 2.f, 12.f) [ SNew(STextBlock) .Text(InMessage) .TextStyle(FAppStyle::Get(), "HintText") ]
```

<a id="sym-1095905"></a>

## FSequencerSelectionDrawer::CreateNoSelectionHintText

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 609 · function

```
TSharedRef<SWidget> FSequencerSelectionDrawer::CreateNoSelectionHintText()
```

AST · строки 609–612

```
611 Возвращает CreateHintText(LOCTEXT("NoSelection", "Select an object to view details."))
```

<a id="sym-1095906"></a>

## FSequencerSelectionDrawer::GetKeyEditData

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 614 · function

```
FKeyEditData FSequencerSelectionDrawer::GetKeyEditData() const
```

AST · строки 614–631

```
616 Объявляет — using namespace UE::Sequencer;
618 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
619 Если (!Sequencer.IsValid())
621   Возвращает FKeyEditData()
624 Объявляет — const TSharedPtr<FSequencerSelection> SequencerSelection = UE::Sequencer::Private::GetSelection(*Sequencer.Get());
625 Если (!SequencerSelection.IsValid())
627   Возвращает FKeyEditData()
630 Возвращает UE::Sequencer::Private::GetKeyEditData(SequencerSelection->KeySelection)
```

<a id="sym-1095907"></a>

## FSequencerSelectionDrawer::CreateKeyFrameDetails

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 633 · function

```
TSharedPtr<SWidget> FSequencerSelectionDrawer::CreateKeyFrameDetails(const TSharedRef<UE::Sequencer::FSequencerSelection> & InSequencerSelection)
```

AST · строки 633–651

```
635 Объявляет — using namespace UE::Sequencer;
637 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
638 Если (!Sequencer.IsValid())
640   Возвращает nullptr
643 Объявляет — const FKeyEditData KeyEditData = UE::Sequencer::Private::GetKeyEditData(InSequencerSelection->KeySelection);
644 Если (KeyEditData.KeyStruct.IsValid())
646   Возвращает SNew(SKeyEditInterface, Sequencer.ToSharedRef()) .EditData(this, &FSequencerSelectionDrawer::GetKeyEditData)
650 Возвращает CreateHintText(LOCTEXT("InvalidKeyCombination", "Selected keys must belong to the same section."))
```

<a id="sym-1095908"></a>

## FSequencerSelectionDrawer::AreAllSameNames

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.cpp, строка 653 · function

```
bool FSequencerSelectionDrawer::AreAllSameNames(const TArray<FName> & InNames) const
```

AST · строки 653–663

```
655 Цикл — for (int32 Index = 0; Index < InNames.Num(); ++Index)
657   Если (Index > 0 && InNames[Index] != InNames[0])
659     Возвращает false
662 Возвращает true
```

<a id="sym-1095909"></a>

## FSequencerSelectionDrawer::FSequencerSelectionDrawer

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 31 · prototype

```
FSequencerSelectionDrawer::FSequencerSelectionDrawer(const TWeakPtr<FSequencer> & InWeakSequencer)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095883)

<a id="sym-1095910"></a>

## FSequencerSelectionDrawer::GetUniqueId

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 35 · prototype

```
FName FSequencerSelectionDrawer::GetUniqueId() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095885)

Комментарий исходника

```
~ Begin ISidebarDrawerContent
```

<a id="sym-1095911"></a>

## FSequencerSelectionDrawer::GetSectionId

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 36 · prototype

```
FName FSequencerSelectionDrawer::GetSectionId() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095886)

<a id="sym-1095912"></a>

## FSequencerSelectionDrawer::GetSectionDisplayText

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 37 · prototype

```
FText FSequencerSelectionDrawer::GetSectionDisplayText() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095887)

<a id="sym-1095913"></a>

## FSequencerSelectionDrawer::CreateContentWidget

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 38 · prototype

```
TSharedRef<SWidget> FSequencerSelectionDrawer::CreateContentWidget()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095888)

<a id="sym-1095914"></a>

## FSequencerSelectionDrawer::BindEvents

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 42 · prototype

```
void FSequencerSelectionDrawer::BindEvents()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095889)

<a id="sym-1095915"></a>

## FSequencerSelectionDrawer::UnbindEvents

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 43 · prototype

```
void FSequencerSelectionDrawer::UnbindEvents()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095892)

<a id="sym-1095916"></a>

## FSequencerSelectionDrawer::TickContentBox

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 45 · prototype

```
EActiveTimerReturnType FSequencerSelectionDrawer::TickContentBox(const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095894)

<a id="sym-1095917"></a>

## FSequencerSelectionDrawer::RequestSelectionUpdate

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 47 · prototype

```
void FSequencerSelectionDrawer::RequestSelectionUpdate()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095895)

<a id="sym-1095918"></a>

## FSequencerSelectionDrawer::UpdateFromSelectionNextFrame

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 48 · prototype

```
void FSequencerSelectionDrawer::UpdateFromSelectionNextFrame()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095896)

<a id="sym-1095919"></a>

## FSequencerSelectionDrawer::BuildKeySelectionDetails

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 50 · prototype

```
void FSequencerSelectionDrawer::BuildKeySelectionDetails(const TSharedRef<UE::Sequencer::FSequencerSelection> & InSelection,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095898)

<a id="sym-1095920"></a>

## FSequencerSelectionDrawer::BuildTrackAreaDetails

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 51 · prototype

```
void FSequencerSelectionDrawer::BuildTrackAreaDetails(const TSharedRef<UE::Sequencer::FSequencerSelection> & InSelection,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095899)

<a id="sym-1095921"></a>

## FSequencerSelectionDrawer::BuildOutlinerDetails

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 52 · prototype

```
void FSequencerSelectionDrawer::BuildOutlinerDetails(const TSharedRef<UE::Sequencer::FSequencerSelection> & InSelection,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095900)

<a id="sym-1095922"></a>

## FSequencerSelectionDrawer::BuildMarkedFrameDetails

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 53 · prototype

```
void FSequencerSelectionDrawer::BuildMarkedFrameDetails(const TSharedRef<UE::Sequencer::FSequencerSelection> & InSelection,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095902)

<a id="sym-1095923"></a>

## FSequencerSelectionDrawer::BuildExtensionDetails

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 54 · prototype

```
void FSequencerSelectionDrawer::BuildExtensionDetails(const TSet<UE::Sequencer::TViewModelPtr<UE::Sequencer::FChannelGroupOutlinerModel>> & InChannelGroups,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095903)

<a id="sym-1095924"></a>

## FSequencerSelectionDrawer::CreateHintText

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 56 · prototype

```
TSharedRef<SWidget> FSequencerSelectionDrawer::CreateHintText(const FText & InMessage)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095904)

<a id="sym-1095925"></a>

## FSequencerSelectionDrawer::CreateNoSelectionHintText

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 57 · prototype

```
TSharedRef<SWidget> FSequencerSelectionDrawer::CreateNoSelectionHintText()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095905)

<a id="sym-1095926"></a>

## FSequencerSelectionDrawer::GetKeyEditData

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 59 · prototype

```
FKeyEditData FSequencerSelectionDrawer::GetKeyEditData() const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095906)

<a id="sym-1095927"></a>

## FSequencerSelectionDrawer::CreateKeyFrameDetails

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 61 · prototype

```
TSharedPtr<SWidget> FSequencerSelectionDrawer::CreateKeyFrameDetails(const TSharedRef<UE::Sequencer::FSequencerSelection> & InSequencerSelection)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095907)

<a id="sym-1095928"></a>

## FSequencerSelectionDrawer::ResetContent

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 63 · prototype

```
void FSequencerSelectionDrawer::ResetContent()
```

[Разбор связанной реализации](symbols-1096.md#sym-1095893)

<a id="sym-1095929"></a>

## FSequencerSelectionDrawer::AreAllSameNames

Source/Editor/Sequencer/Private/Widgets/Sidebar/SequencerSelectionDrawer.h, строка 65 · prototype

```
bool FSequencerSelectionDrawer::AreAllSameNames(const TArray<FName> & InNames) const
```

[Разбор связанной реализации](symbols-1096.md#sym-1095908)

<a id="sym-1095930"></a>

## FAcquiredResources::FAcquiredResources

Source/Editor/Sequencer/Public/AcquiredResources.h, строка 14 · prototype

```
FAcquiredResources::FAcquiredResources()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1095931"></a>

## FAcquiredResources::FAcquiredResources

Source/Editor/Sequencer/Public/AcquiredResources.h, строка 17 · prototype

```
FAcquiredResources::FAcquiredResources(const FAcquiredResources &)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1095932"></a>

## FAcquiredResources::operator =

Source/Editor/Sequencer/Public/AcquiredResources.h, строка 18 · prototype

```
FAcquiredResources & FAcquiredResources::operator =(const FAcquiredResources &)
```

Явное объявление · строки 18–18

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1095933"></a>

## FAcquiredResources::FAcquiredResources

Source/Editor/Sequencer/Public/AcquiredResources.h, строка 21 · prototype

```
FAcquiredResources::FAcquiredResources(FAcquiredResources &&)
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1095934"></a>

## FAcquiredResources::operator =

Source/Editor/Sequencer/Public/AcquiredResources.h, строка 22 · prototype

```
FAcquiredResources & FAcquiredResources::operator =(FAcquiredResources &&)
```

Явное объявление · строки 22–22

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1095935"></a>

## FAcquiredResources::~FAcquiredResources

Source/Editor/Sequencer/Public/AcquiredResources.h, строка 27 · function

```
FAcquiredResources::~FAcquiredResources()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Release()
```

<a id="sym-1095936"></a>

## FAcquiredResources::Add

Source/Editor/Sequencer/Public/AcquiredResources.h, строка 38 · function

```
void FAcquiredResources::Add(T && InReleaser)
```

AST · строки 38–41

```
40 Вызывает Releasers.Add(FReleaser{ MoveTemp(InReleaser), NAME_None })
```

<a id="sym-1095937"></a>

## FAcquiredResources::Add

Source/Editor/Sequencer/Public/AcquiredResources.h, строка 50 · function

```
void FAcquiredResources::Add(FName InIdentifier,T && InReleaser)
```

AST · строки 50–53

```
52 Вызывает Releasers.Add(FReleaser{ MoveTemp(InReleaser), InIdentifier })
```

<a id="sym-1095938"></a>

## FAcquiredResources::Release

Source/Editor/Sequencer/Public/AcquiredResources.h, строка 58 · function

```
void FAcquiredResources::Release()
```

AST · строки 58–66

```
60 Цикл — for (int32 Index = Releasers.Num() - 1; Index >= 0; --Index)
62   Вызывает Releasers[Index].Callback()
65 Вызывает Releasers.Empty()
```

<a id="sym-1095939"></a>

## FAcquiredResources::Release

Source/Editor/Sequencer/Public/AcquiredResources.h, строка 73 · function

```
void FAcquiredResources::Release(FName InIdentifier)
```

AST · строки 73–84

```
75 Вызывает check(InIdentifier != NAME_None)
76 Цикл — for (int32 Index = Releasers.Num() - 1; Index >= 0; --Index)
78   Если (Releasers[Index].Identifier == InIdentifier)
80     Вызывает Releasers[Index].Callback()
81     Вызывает Releasers.RemoveAtSwap(Index, EAllowShrinking::No)
```

<a id="sym-1095940"></a>

## GetTypeHash

Source/Editor/Sequencer/Public/AnimatedPropertyKey.h, строка 21 · function

```
uint32 GetTypeHash(FAnimatedPropertyKey InKey)
```

AST · строки 21–24

```
23 Возвращает GetTypeHash(InKey.PropertyTypeName) ^ GetTypeHash(InKey.ObjectTypeName)
```

<a id="sym-1095941"></a>

## operator ==

Source/Editor/Sequencer/Public/AnimatedPropertyKey.h, строка 26 · function

```
bool operator ==(FAnimatedPropertyKey A,FAnimatedPropertyKey B)
```

AST · строки 26–29

```
28 Возвращает A.PropertyTypeName == B.PropertyTypeName && A.ObjectTypeName == B.ObjectTypeName
```

<a id="sym-1095942"></a>

## FAnimatedPropertyKey::FromProperty

Source/Editor/Sequencer/Public/AnimatedPropertyKey.h, строка 31 · function

```
FAnimatedPropertyKey FAnimatedPropertyKey::FromProperty(const FProperty * Property)
```

AST · строки 31–56

```
33 Объявляет — FAnimatedPropertyKey Definition;
34 Записывает в Definition.PropertyTypeName значение Property->GetClass()->GetFName()
36 Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property))
38   Записывает в Definition.ObjectTypeName значение StructProperty->Struct->GetFName()
40 Иначе
40   Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property))
42     Если (ObjectProperty->PropertyClass)
44       Записывает в Definition.ObjectTypeName значение ObjectProperty->PropertyClass->GetFName()
47   Иначе
47     Если (const FArrayProperty* ArrayProperty = CastField<const FArrayProperty>(Property))
49       Записывает в Definition.PropertyTypeName значение ArrayProperty->Inner->GetClass()->GetFName()
50       Если (const FStructProperty* InnerStructProperty = CastField<const FStructProperty>(ArrayProperty->Inner))
52         Записывает в Definition.ObjectTypeName значение InnerStructProperty->Struct->GetFName()
55 Возвращает Definition
```

<a id="sym-1095943"></a>

## FAnimatedPropertyKey::FromObjectType

Source/Editor/Sequencer/Public/AnimatedPropertyKey.h, строка 58 · function

```
FAnimatedPropertyKey FAnimatedPropertyKey::FromObjectType(const UClass * Class)
```

AST · строки 58–64

```
60 Объявляет — FAnimatedPropertyKey Definition;
61 Записывает в Definition.PropertyTypeName значение NAME_ObjectProperty
62 Записывает в Definition.ObjectTypeName значение Class->GetFName()
63 Возвращает Definition
```

<a id="sym-1095944"></a>

## FAnimatedPropertyKey::FromStructType

Source/Editor/Sequencer/Public/AnimatedPropertyKey.h, строка 66 · function

```
FAnimatedPropertyKey FAnimatedPropertyKey::FromStructType(const UStruct * Struct)
```

AST · строки 66–70

```
68 Вызывает check(Struct)
69 Возвращает FromStructType(Struct->GetFName())
```

<a id="sym-1095945"></a>

## FAnimatedPropertyKey::FromStructType

Source/Editor/Sequencer/Public/AnimatedPropertyKey.h, строка 72 · function

```
FAnimatedPropertyKey FAnimatedPropertyKey::FromStructType(FName StructName)
```

AST · строки 72–78

```
74 Объявляет — FAnimatedPropertyKey Definition;
75 Записывает в Definition.PropertyTypeName значение NAME_StructProperty
76 Записывает в Definition.ObjectTypeName значение StructName
77 Возвращает Definition
```

<a id="sym-1095946"></a>

## FAnimatedPropertyKey::FromPropertyTypeName

Source/Editor/Sequencer/Public/AnimatedPropertyKey.h, строка 80 · function

```
FAnimatedPropertyKey FAnimatedPropertyKey::FromPropertyTypeName(FName PropertyTypeName)
```

AST · строки 80–85

```
82 Объявляет — FAnimatedPropertyKey Definition;
83 Записывает в Definition.PropertyTypeName значение PropertyTypeName
84 Возвращает Definition
```

<a id="sym-1095947"></a>

## FAnimatedPropertyKey::FromPropertyType

Source/Editor/Sequencer/Public/AnimatedPropertyKey.h, строка 87 · function

```
FAnimatedPropertyKey FAnimatedPropertyKey::FromPropertyType(TSubclassOfField<FProperty> PropertyType)
```

AST · строки 87–92

```
89 Объявляет — FAnimatedPropertyKey Definition;
90 Записывает в Definition.PropertyTypeName значение PropertyType->GetFName()
91 Возвращает Definition
```

<a id="sym-1095948"></a>

## FAnimatedPropertyKey::FAnimatedPropertyKey

Source/Editor/Sequencer/Public/AnimatedPropertyKey.h, строка 96 · function

```
FAnimatedPropertyKey::FAnimatedPropertyKey()
```

AST · строки 96–99

```
97 Инициализирует — : PropertyTypeName(NAME_None) , ObjectTypeName(NAME_None)
99 Пустое тело функции.
```

<a id="sym-1095949"></a>

## UE::Sequencer::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/Sequencer/Public/Filters/FilterBarDelegates.h, строка 12 · prototype

```
UE::Sequencer::DECLARE_MULTICAST_DELEGATE_TwoParams(FChangeOutlinerExtensionFilterState,const TViewModelPtr<IOutlinerExtension> &,bool bIsFilteredOut)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FChangeOutlinerExtensionFilterState,const TViewModelPtr<IOutlinerExtension> &,bool bIsFilteredOut). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1095950"></a>

## UE::Sequencer::CombineConjunctive

Source/Editor/Sequencer/Public/Filters/FilterResult.h, строка 23 · prototype

```
EItemFilterState UE::Sequencer::CombineConjunctive(EItemFilterState InLeft,EItemFilterState InRight)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095957)

Комментарий исходника

```
@return Exclude if either is set to exclude, Include if both are set to Include, and DoNotCare otherwise.
```

<a id="sym-1095951"></a>

## UE::Sequencer::CombineDisjunctive

Source/Editor/Sequencer/Public/Filters/FilterResult.h, строка 25 · prototype

```
EItemFilterState UE::Sequencer::CombineDisjunctive(EItemFilterState InLeft,EItemFilterState InRight)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095958)

Комментарий исходника

```
@return Include if either is set to Include, Exclude if both are set to Exclude, and DoNotCare otherwise.
```

<a id="sym-1095952"></a>

## UE::Sequencer::CombineConjunctive

Source/Editor/Sequencer/Public/Filters/FilterResult.h, строка 29 · prototype

```
EItemFilterState UE::Sequencer::CombineConjunctive(EItemFilterState InFirst,TStates...InRest)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095959)

Комментарий исходника

```
@return The result of combining any number of EItemFilterState values, folding left using the 2-param Combine.
```

<a id="sym-1095953"></a>

## UE::Sequencer::CombineDisjunctive

Source/Editor/Sequencer/Public/Filters/FilterResult.h, строка 32 · prototype

```
EItemFilterState UE::Sequencer::CombineDisjunctive(EItemFilterState InFirst,TStates...InRest)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095960)

Комментарий исходника

```
@return The result of combining any number of EItemFilterState values, folding left using the 2-param Combine.
```

<a id="sym-1095954"></a>

## UE::Sequencer::PassesFilterState

Source/Editor/Sequencer/Public/Filters/FilterResult.h, строка 35 · prototype

```
bool UE::Sequencer::PassesFilterState(EItemFilterState InState)
```

[Разбор связанной реализации](symbols-1096.md#sym-1095961)

Комментарий исходника

```
@return Whether an item should be displayed
```

<a id="sym-1095955"></a>

## UE::Sequencer::ENUM_CLASS_FLAGS

Source/Editor/Sequencer/Public/Filters/FilterResult.h, строка 51 · prototype

```
UE::Sequencer::ENUM_CLASS_FLAGS(EFilterResultFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1095956"></a>

## UE::Sequencer::FFilterResult::FFilterResult

Source/Editor/Sequencer/Public/Filters/FilterResult.h, строка 62 · function

```
UE::Sequencer::FFilterResult::FFilterResult(EItemFilterState ItemState,EFilterResultFlags Flags=EFilterResultFlags::None)
```

AST · строки 62–65

```
63 Инициализирует — : ItemState(ItemState) , Flags(Flags)
65 Пустое тело функции.
```

<a id="sym-1095957"></a>

## UE::Sequencer::CombineConjunctive

Source/Editor/Sequencer/Public/Filters/FilterResult.h, строка 71 · function

```
EItemFilterState UE::Sequencer::CombineConjunctive(EItemFilterState InLeft,EItemFilterState InRight)
```

AST · строки 71–80

```
73 Выбор ветви — switch (InLeft)
75   Ветка EItemFilterState::Include
75     Возвращает InRight == EItemFilterState::Exclude ? EItemFilterState::Exclude : InLeft
76   Ветка EItemFilterState::Exclude
76     Возвращает EItemFilterState::Exclude
77   Ветка EItemFilterState::DoNotCare
77     Возвращает InRight
78   Ветка default
78     Вызывает checkNoEntry()
78     Возвращает EItemFilterState::DoNotCare
```

<a id="sym-1095958"></a>

## UE::Sequencer::CombineDisjunctive

Source/Editor/Sequencer/Public/Filters/FilterResult.h, строка 82 · function

```
EItemFilterState UE::Sequencer::CombineDisjunctive(EItemFilterState InLeft,EItemFilterState InRight)
```

AST · строки 82–91

```
84 Выбор ветви — switch (InLeft)
86   Ветка EItemFilterState::Include
86     Возвращает EItemFilterState::Include
87   Ветка EItemFilterState::Exclude
87     Возвращает InRight == EItemFilterState::Include ? EItemFilterState::Include : InLeft
88   Ветка EItemFilterState::DoNotCare
88     Возвращает InRight
89   Ветка default
89     Вызывает checkNoEntry()
89     Возвращает EItemFilterState::DoNotCare
```

<a id="sym-1095959"></a>

## UE::Sequencer::CombineConjunctive

Source/Editor/Sequencer/Public/Filters/FilterResult.h, строка 94 · function

```
EItemFilterState UE::Sequencer::CombineConjunctive(EItemFilterState InFirst,TStates...InRest)
```

AST · строки 94–97

```
96 Возвращает CombineConjunctive(InFirst, CombineConjunctive(InRest...))
```

<a id="sym-1095960"></a>

## UE::Sequencer::CombineDisjunctive

Source/Editor/Sequencer/Public/Filters/FilterResult.h, строка 100 · function

```
EItemFilterState UE::Sequencer::CombineDisjunctive(EItemFilterState InFirst,TStates...InRest)
```

AST · строки 100–103

```
102 Возвращает CombineDisjunctive(InFirst, CombineDisjunctive(InRest...))
```

<a id="sym-1095961"></a>

## UE::Sequencer::PassesFilterState

Source/Editor/Sequencer/Public/Filters/FilterResult.h, строка 105 · function

```
bool UE::Sequencer::PassesFilterState(EItemFilterState InState)
```

Результат определяет оператор != для левого операнда InState и правого операнда EItemFilterState::Exclude.

AST · строки 105–109

```
108 Возвращает InState != EItemFilterState::Exclude
```

<a id="sym-1095962"></a>

## FSequencerTrackFilter_Condition::StaticName

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Condition.h, строка 10 · function

```
FString FSequencerTrackFilter_Condition::StaticName()
```

Возвращает результат TEXT с аргументами "Condition". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–10

```
10 Возвращает TEXT("Condition")
```

<a id="sym-1095963"></a>

## FSequencerTrackFilter_Condition::FSequencerTrackFilter_Condition

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Condition.h, строка 12 · prototype

```
FSequencerTrackFilter_Condition::FSequencerTrackFilter_Condition(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory=nullptr)
```

[Разбор связанной реализации](symbols-1088.md#sym-1087851)

<a id="sym-1095964"></a>

## FSequencerTrackFilter_Condition::ShouldUpdateOnTrackValueChanged

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Condition.h, строка 15 · prototype

```
bool FSequencerTrackFilter_Condition::ShouldUpdateOnTrackValueChanged() const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087852)

Комментарий исходника

```
~ Begin FSequencerTrackFilter
```

<a id="sym-1095965"></a>

## FSequencerTrackFilter_Condition::GetDefaultToolTipText

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Condition.h, строка 16 · prototype

```
FText FSequencerTrackFilter_Condition::GetDefaultToolTipText() const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087853)

<a id="sym-1095966"></a>

## FSequencerTrackFilter_Condition::GetToggleCommand

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Condition.h, строка 17 · prototype

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_Condition::GetToggleCommand() const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087854)

<a id="sym-1095967"></a>

## FSequencerTrackFilter_Condition::GetDisplayName

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Condition.h, строка 21 · prototype

```
FText FSequencerTrackFilter_Condition::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087855)

Комментарий исходника

```
~ Begin FFilterBase
```

<a id="sym-1095968"></a>

## FSequencerTrackFilter_Condition::GetIcon

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Condition.h, строка 22 · prototype

```
FSlateIcon FSequencerTrackFilter_Condition::GetIcon() const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087856)

<a id="sym-1095969"></a>

## FSequencerTrackFilter_Condition::GetName

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Condition.h, строка 26 · prototype

```
FString FSequencerTrackFilter_Condition::GetName() const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087857)

Комментарий исходника

```
~ Begin IFilter
```

<a id="sym-1095970"></a>

## FSequencerTrackFilter_Condition::PassesFilter

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Condition.h, строка 27 · prototype

```
bool FSequencerTrackFilter_Condition::PassesFilter(FSequencerTrackFilterType InItem) const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087858)

<a id="sym-1095971"></a>

## FSequencerTrackFilter_Group::StaticName

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Group.h, строка 13 · function

```
FString FSequencerTrackFilter_Group::StaticName()
```

Возвращает результат TEXT с аргументами "Group". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает TEXT("Group")
```

<a id="sym-1095972"></a>

## FSequencerTrackFilter_Group::ForEachMovieSceneNodeGroup

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Group.h, строка 15 · prototype

```
void FSequencerTrackFilter_Group::ForEachMovieSceneNodeGroup(UMovieScene * const InMovieScene,FSequencerTrackFilterType InItem,const TFunctionRef<bool (const UE::Sequencer::TViewModelPtr<UE::Sequencer::IOutlinerExtension> & InParent,UMovieSceneNodeGroup *)> & InFunction)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 82](symbols-1088.md#sym-1087891) · [строка 58](symbols-1089.md#sym-1088840)

<a id="sym-1095973"></a>

## FSequencerTrackFilter_Group::FSequencerTrackFilter_Group

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Group.h, строка 19 · prototype

```
FSequencerTrackFilter_Group::FSequencerTrackFilter_Group(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory=nullptr)
```

[Разбор связанной реализации](symbols-1088.md#sym-1087883)

<a id="sym-1095974"></a>

## FSequencerTrackFilter_Group::GetDefaultToolTipText

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Group.h, строка 23 · prototype

```
FText FSequencerTrackFilter_Group::GetDefaultToolTipText() const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087885)

Комментарий исходника

```
~ Begin FSequencerTrackFilter
```

<a id="sym-1095975"></a>

## FSequencerTrackFilter_Group::GetToggleCommand

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Group.h, строка 24 · prototype

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_Group::GetToggleCommand() const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087886)

<a id="sym-1095976"></a>

## FSequencerTrackFilter_Group::OnPreFilter

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Group.h, строка 25 · prototype

```
void FSequencerTrackFilter_Group::OnPreFilter()
```

[Разбор связанной реализации](symbols-1088.md#sym-1087887)

<a id="sym-1095977"></a>

## FSequencerTrackFilter_Group::GetDisplayName

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Group.h, строка 29 · prototype

```
FText FSequencerTrackFilter_Group::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087888)

Комментарий исходника

```
~ Begin FFilterBase
```

<a id="sym-1095978"></a>

## FSequencerTrackFilter_Group::GetIcon

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Group.h, строка 30 · prototype

```
FSlateIcon FSequencerTrackFilter_Group::GetIcon() const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087889)

<a id="sym-1095979"></a>

## FSequencerTrackFilter_Group::GetName

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Group.h, строка 34 · prototype

```
FString FSequencerTrackFilter_Group::GetName() const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087890)

Комментарий исходника

```
~ Begin IFilter
```

<a id="sym-1095980"></a>

## FSequencerTrackFilter_Group::PassesFilter

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Group.h, строка 35 · prototype

```
bool FSequencerTrackFilter_Group::PassesFilter(FSequencerTrackFilterType InItem) const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087891)

<a id="sym-1095981"></a>

## FSequencerTrackFilter_Group::UpdateMovieScene

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Group.h, строка 38 · prototype

```
void FSequencerTrackFilter_Group::UpdateMovieScene(UMovieScene * const InMovieScene)
```

[Разбор связанной реализации](symbols-1088.md#sym-1087894)

<a id="sym-1095982"></a>

## FSequencerTrackFilter_Group::HasActiveGroupFilter

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Group.h, строка 40 · prototype

```
bool FSequencerTrackFilter_Group::HasActiveGroupFilter() const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087893)

<a id="sym-1095983"></a>

## FSequencerTrackFilter_Group::HandleGroupsChanged

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_Group.h, строка 43 · prototype

```
void FSequencerTrackFilter_Group::HandleGroupsChanged()
```

[Разбор связанной реализации](symbols-1088.md#sym-1087895)

<a id="sym-1095984"></a>

## FSequencerFilterPersistentPath::FSequencerFilterPersistentPath

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 14 · prototype

```
FSequencerFilterPersistentPath::FSequencerFilterPersistentPath()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1095985"></a>

## FSequencerFilterPersistentPath::FSequencerFilterPersistentPath

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 15 · function

```
FSequencerFilterPersistentPath::FSequencerFilterPersistentPath(FString InStableRootPath,FString InSectionDisambiguator,FString InRelativeSuffix)
```

AST · строки 15–19

```
16 Инициализирует — : StableRootPath(MoveTemp(InStableRootPath)) , SectionDisambiguator(MoveTemp(InSectionDisambiguator)) , RelativeSuffix(MoveTemp(InRelativeSuffix))
19 Пустое тело функции.
```

<a id="sym-1095986"></a>

## operator ==

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 21 · function

```
bool operator ==(const FSequencerFilterPersistentPath & InA,const FSequencerFilterPersistentPath & InB)
```

AST · строки 21–26

```
23 Возвращает InA.StableRootPath == InB.StableRootPath && InA.SectionDisambiguator == InB.SectionDisambiguator && InA.RelativeSuffix == InB.RelativeSuffix
```

<a id="sym-1095987"></a>

## FSequencerFilterPersistentPath::operator bool

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 28 · function

```
FSequencerFilterPersistentPath::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 28–31

```
30 Возвращает IsValid()
```

<a id="sym-1095988"></a>

## GetTypeHash

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 33 · function

```
uint32 GetTypeHash(const FSequencerFilterPersistentPath & InPath)
```

AST · строки 33–39

```
35 Возвращает HashCombine( HashCombine(GetTypeHash(InPath.StableRootPath), GetTypeHash(InPath.SectionDisambiguator)), GetTypeHash(InPath.RelativeSuffix) )
```

<a id="sym-1095989"></a>

## FSequencerFilterPersistentPath::IsValid

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 41 · function

```
bool FSequencerFilterPersistentPath::IsValid() const
```

AST · строки 41–44

```
43 Возвращает !StableRootPath.IsEmpty() || !SectionDisambiguator.IsEmpty() || !RelativeSuffix.IsEmpty()
```

<a id="sym-1095990"></a>

## FSequencerTrackFilter_HideIsolate::StaticName

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 50 · function

```
FString FSequencerTrackFilter_HideIsolate::StaticName()
```

Возвращает результат TEXT с аргументами "HideIsolate". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает TEXT("HideIsolate")
```

<a id="sym-1095991"></a>

## FSequencerTrackFilter_HideIsolate::FSequencerTrackFilter_HideIsolate

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 52 · prototype

```
FSequencerTrackFilter_HideIsolate::FSequencerTrackFilter_HideIsolate(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory=nullptr)
```

[Разбор связанной реализации](symbols-1088.md#sym-1087901)

<a id="sym-1095992"></a>

## FSequencerTrackFilter_HideIsolate::ResetFilter

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 54 · prototype

```
void FSequencerTrackFilter_HideIsolate::ResetFilter()
```

[Разбор связанной реализации](symbols-1088.md#sym-1087904)

<a id="sym-1095993"></a>

## FSequencerTrackFilter_HideIsolate::GetHiddenTracks

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 57 · prototype

```
const TSet<UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::IOutlinerExtension>> & FSequencerTrackFilter_HideIsolate::GetHiddenTracks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1095994"></a>

## FSequencerTrackFilter_HideIsolate::GetIsolatedTracks

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 59 · prototype

```
const TSet<UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::IOutlinerExtension>> & FSequencerTrackFilter_HideIsolate::GetIsolatedTracks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1095995"></a>

## FSequencerTrackFilter_HideIsolate::GetHiddenTrackPaths

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 61 · prototype

```
const TSet<FSequencerFilterPersistentPath> & FSequencerTrackFilter_HideIsolate::GetHiddenTrackPaths() const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087907)

<a id="sym-1095996"></a>

## FSequencerTrackFilter_HideIsolate::GetIsolatedTrackPaths

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 62 · prototype

```
const TSet<FSequencerFilterPersistentPath> & FSequencerTrackFilter_HideIsolate::GetIsolatedTrackPaths() const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087908)

<a id="sym-1095997"></a>

## FSequencerTrackFilter_HideIsolate::HideTracks

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 64 · prototype

```
void FSequencerTrackFilter_HideIsolate::HideTracks(const TSet<UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::IOutlinerExtension>> & InTracks,const bool bInAddToExisting)
```

Реализация для этой записи пока не установлена.

<a id="sym-1095998"></a>

## FSequencerTrackFilter_HideIsolate::UnhideTracks

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 65 · prototype

```
void FSequencerTrackFilter_HideIsolate::UnhideTracks(const TSet<UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::IOutlinerExtension>> & InTracks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1095999"></a>

## FSequencerTrackFilter_HideIsolate::IsolateTracks

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 67 · prototype

```
void FSequencerTrackFilter_HideIsolate::IsolateTracks(const TSet<UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::IOutlinerExtension>> & InTracks,const bool bInAddToExisting)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 411](symbols-1088.md#sym-1087913)

<a id="sym-1096000"></a>

## FSequencerTrackFilter_HideIsolate::UnisolateTracks

Source/Editor/Sequencer/Public/Filters/Filters/SequencerTrackFilter_HideIsolate.h, строка 68 · prototype

```
void FSequencerTrackFilter_HideIsolate::UnisolateTracks(const TSet<UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::IOutlinerExtension>> & InTracks)
```

Реализация для этой записи пока не установлена.

