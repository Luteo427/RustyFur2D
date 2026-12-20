# Записи 722001–723000

[По модулям](README.md) · [Предыдущий том](symbols-0722.md) · [Следующий том](symbols-0724.md)

<a id="sym-722001"></a>

## FActorRepListRefView::Add

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 509 · function

```
void FActorRepListRefView::Add(const FActorRepListType & NewElement)
```

Передаёт управление RepList.Add с аргументами NewElement. Сам вызов записан как отдельная инструкция.

AST · строки 509–512

```
511 Вызывает RepList.Add(NewElement)
```

<a id="sym-722002"></a>

## FActorRepListRefView::RemoveFast

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 515 · function

```
bool FActorRepListRefView::RemoveFast(const FActorRepListType & ElementToRemove,EAllowShrinking AllowShrink=EAllowShrinking::Default)
```

AST · строки 515–518

```
517 Возвращает RepList.RemoveSingleSwap(ElementToRemove, AllowShrink) > 0
```

<a id="sym-722003"></a>

## FActorRepListRefView::RemoveSlow

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 521 · function

```
bool FActorRepListRefView::RemoveSlow(const FActorRepListType & ElementToRemove)
```

AST · строки 521–524

```
523 Возвращает RepList.RemoveSingle(ElementToRemove) > 0
```

<a id="sym-722004"></a>

## FActorRepListRefView::RemoveAtSwap

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 526 · function

```
void FActorRepListRefView::RemoveAtSwap(int32 idx)
```

Передаёт управление RepList.RemoveAtSwap с аргументами idx. Сам вызов записан как отдельная инструкция.

AST · строки 526–529

```
528 Вызывает RepList.RemoveAtSwap(idx)
```

<a id="sym-722005"></a>

## FActorRepListRefView::CopyContentsFrom

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 531 · function

```
void FActorRepListRefView::CopyContentsFrom(const FActorRepListRefView & Source)
```

Выполняет присваивание RepList из Source.RepList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 531–534

```
533 Записывает в RepList значение Source.RepList
```

<a id="sym-722006"></a>

## FActorRepListRefView::AppendContentsFrom

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 536 · function

```
void FActorRepListRefView::AppendContentsFrom(const FActorRepListRefView & Source)
```

Передаёт управление RepList.Append с аргументами Source.RepList. Сам вызов записан как отдельная инструкция.

AST · строки 536–539

```
538 Вызывает RepList.Append(Source.RepList)
```

<a id="sym-722007"></a>

## FActorRepListRefView::VerifyContents_Slow

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 541 · prototype

```
UE_API bool FActorRepListRefView::VerifyContents_Slow() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721571)

<a id="sym-722008"></a>

## FActorRepListRefView::AppendToTArray

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 544 · function

```
void FActorRepListRefView::AppendToTArray(TArray<FActorRepListType> & OutArray) const
```

Передаёт управление OutArray.Append с аргументами RepList. Сам вызов записан как отдельная инструкция.

AST · строки 544–547

```
546 Вызывает OutArray.Append(RepList)
```

<a id="sym-722009"></a>

## FActorRepListRefView::AppendToTSet

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 548 · function

```
void FActorRepListRefView::AppendToTSet(TSet<FActorRepListType> & OutSet) const
```

Передаёт управление OutSet.Append с аргументами RepList. Сам вызов записан как отдельная инструкция.

AST · строки 548–551

```
550 Вызывает OutSet.Append(RepList)
```

<a id="sym-722010"></a>

## FActorRepListRefView::BuildDebugString

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 553 · prototype

```
UE_API FString FActorRepListRefView::BuildDebugString() const
```

[Разбор связанной реализации](symbols-0722.md#sym-721572)

<a id="sym-722011"></a>

## FActorRepListRefView::operator []

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 559 · function

```
FActorRepListType & FActorRepListRefView::operator [](int32 idx)
```

Возвращает результат индексирования RepList значением idx. Проверка допустимости индекса внутри оператора [] зависит от типа RepList.

Границы Ctags · строки 559–559

```
559 Возвращает RepList[idx]
```

<a id="sym-722012"></a>

## FActorRepListRefView::operator []

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 560 · function

```
const FActorRepListType & FActorRepListRefView::operator [](int32 idx) const
```

Возвращает результат индексирования RepList значением idx. Проверка допустимости индекса внутри оператора [] зависит от типа RepList.

Границы Ctags · строки 560–560

```
560 Возвращает RepList[idx]
```

<a id="sym-722013"></a>

## FActorRepListRefView::begin

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 562 · function

```
TArray<FActorRepListType>::RangedForIteratorType FActorRepListRefView::begin()
```

Возвращает результат RepList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–562

```
562 Возвращает RepList.begin()
```

<a id="sym-722014"></a>

## FActorRepListRefView::begin

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 563 · function

```
TArray<FActorRepListType>::RangedForConstIteratorType FActorRepListRefView::begin() const
```

Возвращает результат RepList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–563

```
563 Возвращает RepList.begin()
```

<a id="sym-722015"></a>

## FActorRepListRefView::end

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 564 · function

```
TArray<FActorRepListType>::RangedForIteratorType FActorRepListRefView::end()
```

Возвращает результат RepList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–564

```
564 Возвращает RepList.end()
```

<a id="sym-722016"></a>

## FActorRepListRefView::end

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 565 · function

```
TArray<FActorRepListType>::RangedForConstIteratorType FActorRepListRefView::end() const
```

Возвращает результат RepList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–565

```
565 Возвращает RepList.end()
```

<a id="sym-722017"></a>

## FActorRepListRefView::IsEmpty

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 567 · function

```
bool FActorRepListRefView::IsEmpty() const
```

AST · строки 567–570

```
569 Возвращает RepList.Num() <= 0
```

<a id="sym-722018"></a>

## FActorRepListRefView::Num

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 572 · function

```
int32 FActorRepListRefView::Num() const
```

Возвращает результат RepList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает RepList.Num()
```

<a id="sym-722019"></a>

## FActorRepListRefView::TearDown

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 578 · function

```
void FActorRepListRefView::TearDown()
```

Передаёт управление RepList.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 578–581

```
580 Вызывает RepList.Empty()
```

<a id="sym-722020"></a>

## FActorRepListRefView::IndexOf

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 583 · function

```
int32 FActorRepListRefView::IndexOf(const FActorRepListType & Value) const
```

Возвращает результат RepList.IndexOfByKey с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–586

```
585 Возвращает RepList.IndexOfByKey(Value)
```

<a id="sym-722021"></a>

## FActorRepListRefView::Contains

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 588 · function

```
bool FActorRepListRefView::Contains(const FActorRepListType & Value) const
```

Возвращает результат RepList.Contains с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–591

```
590 Возвращает RepList.Contains(Value)
```

<a id="sym-722022"></a>

## FActorRepListRefView::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 593 · function

```
void FActorRepListRefView::CountBytes(FArchive & Ar) const
```

Передаёт управление RepList.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 593–596

```
595 Вызывает RepList.CountBytes(Ar)
```

<a id="sym-722023"></a>

## FActorRepListConstView::FActorRepListConstView

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 613 · function

```
FActorRepListConstView::FActorRepListConstView(const FActorRepListRefView & InListReferenced)
```

AST · строки 613–615

```
613 Инициализирует — : ListReferenced(InListReferenced)
615 Пустое тело функции.
```

<a id="sym-722024"></a>

## FActorRepListConstView::operator []

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 617 · function

```
FActorRepListType FActorRepListConstView::operator [](int32 idx) const
```

Возвращает результат индексирования ListReferenced значением idx. Проверка допустимости индекса внутри оператора [] зависит от типа ListReferenced.

AST · строки 617–620

```
619 Возвращает ListReferenced[idx]
```

<a id="sym-722025"></a>

## FActorRepListConstView::Num

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 622 · function

```
int32 FActorRepListConstView::Num() const
```

Возвращает результат ListReferenced.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–625

```
624 Возвращает ListReferenced.Num()
```

<a id="sym-722026"></a>

## FActorRepListConstView::begin

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 627 · function

```
TArray<FActorRepListType>::RangedForConstIteratorType FActorRepListConstView::begin() const
```

Возвращает результат ListReferenced.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–627

```
627 Возвращает ListReferenced.begin()
```

<a id="sym-722027"></a>

## FActorRepListConstView::end

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 628 · function

```
TArray<FActorRepListType>::RangedForConstIteratorType FActorRepListConstView::end() const
```

Возвращает результат ListReferenced.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 628–628

```
628 Возвращает ListReferenced.end()
```

<a id="sym-722028"></a>

## PrintRepListDetails

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 636 · prototype

```
DLLEXPORT void PrintRepListDetails(int32 PoolSize,int32 BlockIdx,int32 ListIdx)
```

Комментарий исходника

```
Intended to be called from immediate mode window while debugging
```

<a id="sym-722029"></a>

## PrintRepListStats

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 637 · prototype

```
DLLEXPORT void PrintRepListStats(int32 mode=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-722030"></a>

## PrintRepListStatsAr

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 639 · prototype

```
void PrintRepListStatsAr(int32 mode,FOutputDevice & Ar=* GLog)
```

[Разбор связанной реализации](symbols-0722.md#sym-721574)

<a id="sym-722031"></a>

## FGatheredReplicationActorLists::AddReplicationActorList

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 652 · function

```
void FGatheredReplicationActorLists::AddReplicationActorList(const FActorRepListRefView & List,EActorRepListTypeFlags Flags=EActorRepListTypeFlags::Default)
```

AST · строки 652–659

```
654 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
655   Если (CVar_RepGraph_Verify)
656     Вызывает List.VerifyContents_Slow()
658 Вызывает List.AppendToTArray(ReplicationLists[(uint32)Flags])
```

<a id="sym-722032"></a>

## FGatheredReplicationActorLists::Reset

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 661 · function

```
void FGatheredReplicationActorLists::Reset()
```

AST · строки 661–667

```
663 Цикл — for (uint32 i = (uint32)EActorRepListTypeFlags::Default; i < (uint32)EActorRepListTypeFlags::Max; ++i)
665   Вызывает ReplicationLists[i].Reset()
```

<a id="sym-722033"></a>

## FGatheredReplicationActorLists::NumLists

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 668 · function

```
int32 FGatheredReplicationActorLists::NumLists() const
```

Возвращает результат ReplicationLists.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–671

```
670 Возвращает ReplicationLists.Num()
```

<a id="sym-722034"></a>

## FGatheredReplicationActorLists::GetLists

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 675 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<FActorRepListConstView> & FGatheredReplicationActorLists::GetLists(EActorRepListTypeFlags ListFlags) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721594)

<a id="sym-722035"></a>

## FGatheredReplicationActorLists::ViewActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 678 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TArrayView<const FActorRepListType> FGatheredReplicationActorLists::ViewActors(EActorRepListTypeFlags ListFlags) const
```

AST · строки 678–681

```
680 Возвращает ReplicationLists[(uint32)ListFlags]
```

<a id="sym-722036"></a>

## FGatheredReplicationActorLists::ContainsLists

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 683 · function

```
bool FGatheredReplicationActorLists::ContainsLists(EActorRepListTypeFlags Flags) const
```

AST · строки 683–686

```
685 Возвращает ReplicationLists[(uint32)Flags].Num() > 0
```

<a id="sym-722037"></a>

## FNewReplicatedActorInfo::FNewReplicatedActorInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 702 · function

```
FNewReplicatedActorInfo::FNewReplicatedActorInfo(const FActorRepListType & InActor)
```

AST · строки 702–705

```
702 Инициализирует — : Actor(InActor), Class(InActor->GetClass())
704 Записывает в StreamingLevelName значение GetStreamingLevelNameOfActor(Actor)
```

<a id="sym-722038"></a>

## FNewReplicatedActorInfo::FNewReplicatedActorInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 707 · function

```
FNewReplicatedActorInfo::FNewReplicatedActorInfo(const FActorRepListType & InActor,FName OverrideLevelName)
```

AST · строки 707–712

```
708 Инициализирует — : Actor(InActor) , StreamingLevelName(OverrideLevelName) , Class(InActor->GetClass())
711 Пустое тело функции.
```

<a id="sym-722039"></a>

## FNewReplicatedActorInfo::GetActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 714 · function

```
AActor * FNewReplicatedActorInfo::GetActor() const
```

AST · строки 714–714

```
714 Возвращает Actor
```

<a id="sym-722040"></a>

## FNewReplicatedActorInfo::GetStreamingLevelNameOfActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 716 · prototype

```
FName FNewReplicatedActorInfo::GetStreamingLevelNameOfActor(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721587)

<a id="sym-722041"></a>

## FRenamedReplicatedActorInfo::FRenamedReplicatedActorInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 732 · function

```
FRenamedReplicatedActorInfo::FRenamedReplicatedActorInfo(const FActorRepListType & InActor,FName InPreviousStreamingLevelName)
```

AST · строки 732–736

```
733 Инициализирует — : NewActorInfo(InActor) , OldActorInfo(InActor, InPreviousStreamingLevelName)
735 Пустое тело функции.
```

<a id="sym-722042"></a>

## FStreamingLevelActorListCollection::AddActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 756 · prototype

```
UE_API void FStreamingLevelActorListCollection::AddActor(const FNewReplicatedActorInfo & ActorInfo)
```

[Разбор связанной реализации](symbols-0722.md#sym-721334)

<a id="sym-722043"></a>

## FStreamingLevelActorListCollection::RemoveActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 765 · prototype

```
UE_API bool FStreamingLevelActorListCollection::RemoveActor(const FNewReplicatedActorInfo & ActorInfo,bool bWarnIfNotFound,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-0722.md#sym-721335)

Комментарий исходника

```
Removes the actor but keep the actor order list intact 

@param ActorInfo  The actor to be removed
@param bWarnIfNotFound When true we log a warning when the actor was not in any list
@param Outer Optional pointer to the owner of the list if you want to output the owner name in any log messages
```

<a id="sym-722044"></a>

## FStreamingLevelActorListCollection::RemoveActorFast

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 773 · prototype

```
UE_API bool FStreamingLevelActorListCollection::RemoveActorFast(const FNewReplicatedActorInfo & ActorInfo,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-0722.md#sym-721336)

Комментарий исходника

```
Removes the actor but using the faster swap operation that change the ordering of the list

@param ActorInfo  The actor to be removed
@param Outer Optional pointer to the owner of the list if you want to output the owner name in any log messages
```

<a id="sym-722045"></a>

## FStreamingLevelActorListCollection::RemoveActorFromLevelFast

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 779 · prototype

```
UE_API bool FStreamingLevelActorListCollection::RemoveActorFromLevelFast(AActor * Actor,FName LevelName)
```

[Разбор связанной реализации](symbols-0722.md#sym-721337)

Комментарий исходника

```
Attempts to remove the actor from the level explicitly provided. Can be used to update the list
if the actor's level changes (by providing the actor's previous level).
```

<a id="sym-722046"></a>

## FStreamingLevelActorListCollection::Reset

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 781 · prototype

```
UE_API void FStreamingLevelActorListCollection::Reset()
```

[Разбор связанной реализации](symbols-0722.md#sym-721338)

<a id="sym-722047"></a>

## FStreamingLevelActorListCollection::Gather

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 784 · prototype

```
UE_API void FStreamingLevelActorListCollection::Gather(const FConnectionGatherActorListParameters & Params) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721339)

Комментарий исходника

```
Add to the Params' gather list the list of actors for levels that are visible to that connection
```

<a id="sym-722048"></a>

## FStreamingLevelActorListCollection::Gather

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 787 · prototype

```
UE_API void FStreamingLevelActorListCollection::Gather(const UNetReplicationGraphConnection & ConnectionManager,FGatheredReplicationActorLists & OutGatheredList) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721340)

Комментарий исходника

```
Add to the passed gather list the list of actors that are visible to the connection
```

<a id="sym-722049"></a>

## FStreamingLevelActorListCollection::AppendAllLists

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 790 · prototype

```
UE_API void FStreamingLevelActorListCollection::AppendAllLists(FGatheredReplicationActorLists & OutGatheredList) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721341)

Комментарий исходника

```
Add to the passed gather list all list of actors held
```

<a id="sym-722050"></a>

## FStreamingLevelActorListCollection::Contains

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 793 · prototype

```
UE_API bool FStreamingLevelActorListCollection::Contains(const FNewReplicatedActorInfo & ActorInfo) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721342)

Комментарий исходника

```
Is this actor held in one of the actor lists
```

<a id="sym-722051"></a>

## FStreamingLevelActorListCollection::DeepCopyFrom

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 795 · prototype

```
UE_API void FStreamingLevelActorListCollection::DeepCopyFrom(const FStreamingLevelActorListCollection & Source)
```

[Разбор связанной реализации](symbols-0722.md#sym-721343)

<a id="sym-722052"></a>

## FStreamingLevelActorListCollection::GetAll_Debug

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 796 · prototype

```
UE_API void FStreamingLevelActorListCollection::GetAll_Debug(TArray<FActorRepListType> & OutArray) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721344)

<a id="sym-722053"></a>

## FStreamingLevelActorListCollection::Log

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 797 · prototype

```
UE_API void FStreamingLevelActorListCollection::Log(FReplicationGraphDebugInfo & DebugInfo) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721345)

<a id="sym-722054"></a>

## FStreamingLevelActorListCollection::NumLevels

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 799 · function

```
int32 FStreamingLevelActorListCollection::NumLevels() const
```

Возвращает результат StreamingLevelLists.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 799–799

```
799 Возвращает StreamingLevelLists.Num()
```

<a id="sym-722055"></a>

## FStreamingLevelActorListCollection::TearDown

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 801 · prototype

```
UE_API void FStreamingLevelActorListCollection::TearDown()
```

[Разбор связанной реализации](symbols-0722.md#sym-721346)

<a id="sym-722056"></a>

## FStreamingLevelActorListCollection::FStreamingLevelActors::FStreamingLevelActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 805 · function

```
FStreamingLevelActorListCollection::FStreamingLevelActors::FStreamingLevelActors(FName InName)
```

AST · строки 805–805

```
805 Инициализирует — : StreamingLevelName(InName)
805 Вызывает repCheck(InName != NAME_None)
```

<a id="sym-722057"></a>

## FStreamingLevelActorListCollection::FStreamingLevelActors::operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 809 · function

```
bool FStreamingLevelActorListCollection::FStreamingLevelActors::operator ==(const FName & InName) const
```

Результат определяет оператор == для левого операнда InName и правого операнда StreamingLevelName.

AST · строки 809–809

```
809 Возвращает InName == StreamingLevelName
```

<a id="sym-722058"></a>

## FStreamingLevelActorListCollection::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 816 · function

```
void FStreamingLevelActorListCollection::CountBytes(FArchive & Ar) const
```

AST · строки 816–824

```
818 Вызывает StreamingLevelLists.CountBytes(Ar)
820 Перебор — for (const FStreamingLevelActors& List : StreamingLevelLists)
822   Вызывает List.ReplicationActorList.CountBytes(Ar)
```

<a id="sym-722059"></a>

## FLevelBasedActorList::AddNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 833 · prototype

```
UE_API void FLevelBasedActorList::AddNetworkActor(AActor * NetActor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721595)

<a id="sym-722060"></a>

## FLevelBasedActorList::RemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 834 · prototype

```
UE_API bool FLevelBasedActorList::RemoveNetworkActor(const FNewReplicatedActorInfo & NetActor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721596)

<a id="sym-722061"></a>

## FLevelBasedActorList::RemoveNetworkActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 835 · function

```
bool FLevelBasedActorList::RemoveNetworkActor(AActor * NetActor)
```

AST · строки 835–839

```
837 Объявляет — FNewReplicatedActorInfo ActorInfo(NetActor);
838 Возвращает RemoveNetworkActor(ActorInfo)
```

<a id="sym-722062"></a>

## FLevelBasedActorList::RemoveNetworkActorOrdered

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 841 · prototype

```
UE_API bool FLevelBasedActorList::RemoveNetworkActorOrdered(AActor * NetActor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721597)

<a id="sym-722063"></a>

## FLevelBasedActorList::Reset

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 843 · prototype

```
UE_API void FLevelBasedActorList::Reset()
```

[Разбор связанной реализации](symbols-0722.md#sym-721599)

<a id="sym-722064"></a>

## FLevelBasedActorList::Contains

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 845 · prototype

```
UE_API bool FLevelBasedActorList::Contains(AActor * NetActor) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721598)

<a id="sym-722065"></a>

## FLevelBasedActorList::Gather

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 848 · prototype

```
UE_API void FLevelBasedActorList::Gather(const FConnectionGatherActorListParameters & Params) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721600)

Комментарий исходника

```
Gather the list of actors visible to this connection and add them to the gather list
```

<a id="sym-722066"></a>

## FLevelBasedActorList::Gather

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 849 · prototype

```
UE_API void FLevelBasedActorList::Gather(const UNetReplicationGraphConnection & ConnectionManager,FGatheredReplicationActorLists & OutGatheredList) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721601)

<a id="sym-722067"></a>

## FLevelBasedActorList::AppendAllLists

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 852 · prototype

```
UE_API void FLevelBasedActorList::AppendAllLists(FGatheredReplicationActorLists & OutGatheredList) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721602)

Комментарий исходника

```
Add a reference to all the lists held here to the gather list
```

<a id="sym-722068"></a>

## FLevelBasedActorList::GetAllActors

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 855 · prototype

```
UE_API void FLevelBasedActorList::GetAllActors(TArray<AActor * > & OutAllActors) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721603)

Комментарий исходника

```
Returns the list of all actors held by the permenant and streaming level list. Prefer using AppendAllLists to prevent copying TArrays for nothing.
```

<a id="sym-722069"></a>

## FLevelBasedActorList::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 857 · prototype

```
UE_API void FLevelBasedActorList::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721604)

<a id="sym-722070"></a>

## FLevelBasedActorList::UpdateActorLevel

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 860 · prototype

```
UE_API void FLevelBasedActorList::UpdateActorLevel(AActor * NetActor,FName PreviousLevelName)
```

[Разбор связанной реализации](symbols-0722.md#sym-721605)

Комментарий исходника

```
Update actor to new level
```

<a id="sym-722071"></a>

## FClassReplicationInfo::SetCullDistanceSquared

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 898 · function

```
void FClassReplicationInfo::SetCullDistanceSquared(float InCullDistanceSquared)
```

AST · строки 898–902

```
900 Записывает в CullDistanceSquared значение InCullDistanceSquared
901 Записывает в CullDistance значение FMath::Sqrt(CullDistanceSquared)
```

<a id="sym-722072"></a>

## FClassReplicationInfo::GetCullDistance

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 904 · function

```
float FClassReplicationInfo::GetCullDistance() const
```

AST · строки 904–904

```
904 Возвращает CullDistance
```

<a id="sym-722073"></a>

## FClassReplicationInfo::GetCullDistanceSquared

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 905 · function

```
float FClassReplicationInfo::GetCullDistanceSquared() const
```

AST · строки 905–905

```
905 Возвращает CullDistanceSquared
```

<a id="sym-722074"></a>

## FClassReplicationInfo::BuildDebugStringDelta

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 907 · function

```
FString FClassReplicationInfo::BuildDebugStringDelta() const
```

AST · строки 907–941

```
909 Объявляет — FClassReplicationInfo DefaultValues;
910 Объявляет — FString Str;
911 Если (CullDistance != DefaultValues.CullDistance)
913   Обновляет Str операцией += с FString::Printf(TEXT("CullDistance: %.2f "), CullDistance)
915 Если (StarvationPriorityScale != DefaultValues.StarvationPriorityScale)
917   Обновляет Str операцией += с FString::Printf(TEXT("StarvationPriorityScale: %.2f "), StarvationPriorityScale)
919 Если (DistancePriorityScale != DefaultValues.DistancePriorityScale)
921   Обновляет Str операцией += с FString::Printf(TEXT("DistancePriorityScale: %.2f "), DistancePriorityScale)
923 Если (ReplicationPeriodFrame != DefaultValues.ReplicationPeriodFrame)
925   Обновляет Str операцией += с FString::Printf(TEXT("ReplicationPeriodFrame: %d "), ReplicationPeriodFrame)
927 Если (FastPath_ReplicationPeriodFrame != DefaultValues.FastPath_ReplicationPeriodFrame)
929   Обновляет Str операцией += с FString::Printf(TEXT("FastPath_ReplicationPeriodFrame: %d "), FastPath_ReplicationPeriodFrame)
931 Если (ActorChannelFrameTimeout != DefaultValues.ActorChannelFrameTimeout)
933   Обновляет Str операцией += с FString::Printf(TEXT("ActorChannelFrameTimeout: %d "), ActorChannelFrameTimeout)
935 Если (FastSharedReplicationFunc)
937   Обновляет Str операцией += с FString::Printf(TEXT("FastSharedReplicationFunc is SET."))
940 Возвращает Str
```

<a id="sym-722075"></a>

## FFastSharedReplicationInfo::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 960 · function

```
void FFastSharedReplicationInfo::CountBytes(FArchive & Ar) const
```

Передаёт управление Bunch.CountMemory с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 960–963

```
962 Вызывает Bunch.CountMemory(Ar)
```

<a id="sym-722076"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 966 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FNotifyActorChangeDormancy,FActorRepListType,FGlobalActorReplicationInfo &,ENetDormancy,ENetDormancy)
```

Явное объявление · строки 966–966

```
Объявляет многоадресный делегат. Аргументы объявления — (FNotifyActorChangeDormancy,FActorRepListType,FGlobalActorReplicationInfo &,ENetDormancy,ENetDormancy). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-722077"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 967 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FNotifyActorFlushDormancy,FActorRepListType,FGlobalActorReplicationInfo &)
```

Явное объявление · строки 967–967

```
Объявляет многоадресный делегат. Аргументы объявления — (FNotifyActorFlushDormancy,FActorRepListType,FGlobalActorReplicationInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-722078"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 970 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FNotifyActorForceNetUpdate,FActorRepListType,FGlobalActorReplicationInfo &)
```

Явное объявление · строки 970–970

```
Объявляет многоадресный делегат. Аргументы объявления — (FNotifyActorForceNetUpdate,FActorRepListType,FGlobalActorReplicationInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-722079"></a>

## FGlobalActorReplicationInfo::FGlobalActorReplicationInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 985 · function

```
FGlobalActorReplicationInfo::FGlobalActorReplicationInfo(FClassReplicationInfo & ClassInfo)
```

AST · строки 985–992

```
986 Инициализирует — : LastPreReplicationFrame(0) , WorldLocation(ForceInitToZero) , bWantsToBeDormant(false) , bSwapRolesOnReplicate(false) , bWasWorldLocClamped(false) , Settings(ClassInfo)
992 Пустое тело функции.
```

<a id="sym-722080"></a>

## FGlobalActorReplicationInfo::LogDebugString

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1030 · prototype

```
void FGlobalActorReplicationInfo::LogDebugString(FOutputDevice & Ar) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721517)

<a id="sym-722081"></a>

## FGlobalActorReplicationInfo::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1032 · function

```
void FGlobalActorReplicationInfo::CountBytes(FArchive & Ar) const
```

AST · строки 1032–1043

```
1035 Если (FastSharedReplicationInfo.IsValid())
1037   Вызывает Ar.CountBytes(sizeof(FFastSharedReplicationInfo), sizeof(FFastSharedReplicationInfo))
1038   Вызывает FastSharedReplicationInfo->CountBytes(Ar)
1041 Вызывает DependentActorList.CountBytes(Ar)
1042 Вызывает ParentActorList.CountBytes(Ar)
```

<a id="sym-722082"></a>

## FGlobalActorReplicationInfo::GatherDependentActorLists

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1046 · function

```
void FGlobalActorReplicationInfo::GatherDependentActorLists(const UNetReplicationGraphConnection & ConnectionManager,FGatheredReplicationActorLists & OutGatheredList)
```

Передаёт управление DependentActorList.Gather с аргументами ConnectionManager, OutGatheredList. Сам вызов записан как отдельная инструкция.

AST · строки 1046–1049

```
1048 Вызывает DependentActorList.Gather(ConnectionManager, OutGatheredList)
```

<a id="sym-722083"></a>

## FGlobalActorReplicationInfo::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1052 · prototype

```
void FGlobalActorReplicationInfo::NotifyActorRenamed(AActor * Actor,FName PreviousLevelName)
```

Комментарий исходника

```
Update actor to new level
```

<a id="sym-722084"></a>

## FGlobalActorReplicationInfo::GetDependentActorList

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1057 · function

```
const FGlobalActorReplicationInfo::FDependantListType & FGlobalActorReplicationInfo::GetDependentActorList()
```

Границы Ctags · строки 1057–1062

```
1060 Объявляет — static FDependantListType EmptyList;
1061 Возвращает EmptyList
```

<a id="sym-722085"></a>

## TClassMap::GetChecked

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1079 · function

```
ValueType & TClassMap::GetChecked(UClass * Class)
```

Границы Ctags · строки 1079–1084

```
1081 Объявляет — ValueType* Ptr = Get(Class);
1082 Вызывает repCheckf(Ptr, TEXT("No ClassInfo found for %s"), *GetNameSafe(Class))
1083 Возвращает *Ptr
```

<a id="sym-722086"></a>

## TClassMap::Get

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1086 · function

```
ValueType * TClassMap::Get(UClass * Class)
```

AST · строки 1086–1109

```
1088 Объявляет — FObjectKey ObjKey(Class);
1089 Если (ValueType* Ptr = Map.Find(ObjKey))
1091   Возвращает Ptr
1095 Если (InitNewElement)
1097   Объявляет — ValueType NewValue;
1099   Если (InitNewElement(Class, NewValue))
1101     Объявляет — ValueType& NewData = Map.Emplace(ObjKey, MoveTemp(NewValue));
1102     Возвращает &NewData
1108 Возвращает GetClassInfoForNewClass_r(ObjKey, Class)
```

<a id="sym-722087"></a>

## TClassMap::FindWithoutClassRecursion

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1112 · function

```
const ValueType * TClassMap::FindWithoutClassRecursion(UClass * Class) const
```

Возвращает результат Map.Find с аргументами Class. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1112–1115

```
1114 Возвращает Map.Find(Class)
```

<a id="sym-722088"></a>

## TClassMap::Contains

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1118 · function

```
bool TClassMap::Contains(const UClass * Class,bool bIncludeSuperClasses) const
```

AST · строки 1118–1135

```
1120 Если (bIncludeSuperClasses)
1122   Цикл с условием — while(Class)
1124     Если (Map.Find(FObjectKey(Class)) != nullptr)
1126       Возвращает true
1129     Записывает в Class значение Class->GetSuperClass()
1131   Возвращает false
1134 Возвращает (Map.Contains(FObjectKey(Class)))
```

<a id="sym-722089"></a>

## TClassMap::Set

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1138 · function

```
void TClassMap::Set(UClass * InClass,const ValueType & Value)
```

AST · строки 1138–1152

```
1140 Вызывает Map.Emplace(FObjectKey(InClass), Value)
```

<a id="sym-722090"></a>

## TClassMap::Emplace

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1154 · function

```
void TClassMap::Emplace(UClass * InClass,ValueType && Value)
```

AST · строки 1154–1157

```
1156 Вызывает Map.Emplace(FObjectKey(InClass), MoveTemp(Value))
```

<a id="sym-722091"></a>

## TClassMap::CreateIterator

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1159 · function

```
TMap<FObjectKey,ValueType>::TIterator TClassMap::CreateIterator()
```

Возвращает результат Map.CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1159–1159

```
1159 Возвращает Map.CreateIterator()
```

<a id="sym-722092"></a>

## TClassMap::Reset

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1160 · function

```
void TClassMap::Reset()
```

Передаёт управление Map.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1160–1160

```
1160 Вызывает Map.Reset()
```

<a id="sym-722093"></a>

## TClassMap::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1164 · function

```
void TClassMap::CountBytes(FArchive & Ar) const
```

Передаёт управление Map.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 1164–1167

```
1166 Вызывает Map.CountBytes(Ar)
```

<a id="sym-722094"></a>

## TClassMap::GetClassInfoForNewClass_r

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1171 · function

```
ValueType * TClassMap::GetClassInfoForNewClass_r(FObjectKey OriginalObjKey,const UClass * OriginalClass)
```

AST · строки 1171–1191

```
1173 Объявляет — const UClass* Class = OriginalClass->GetSuperClass();
1174 Если (!Class)
1176   Возвращает nullptr
1179 Объявляет — FObjectKey ObjKey(Class);
1181 Если (ValueType* Ptr = Map.Find(ObjKey))
1185   Объявляет — ValueType LocalData = *Ptr;
1186   Объявляет — ValueType& NewData = Map.Emplace(OriginalObjKey, LocalData);
1187   Возвращает &NewData
1190 Возвращает GetClassInfoForNewClass_r(ObjKey, Class)
```

<a id="sym-722095"></a>

## FGlobalActorReplicationInfoMap::FGlobalActorReplicationInfoMap

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1198 · function

```
FGlobalActorReplicationInfoMap::FGlobalActorReplicationInfoMap()
```

AST · строки 1198–1203

```
1202 Вызывает ClassMap.Set(AActor::StaticClass(), FClassReplicationInfo())
```

<a id="sym-722096"></a>

## FGlobalActorReplicationInfoMap::Get

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1206 · function

```
FGlobalActorReplicationInfo & FGlobalActorReplicationInfoMap::Get(const FActorRepListType & Actor)
```

Границы Ctags · строки 1206–1223

```
1209 Если (TUniquePtr<FGlobalActorReplicationInfo>* Ptr = ActorMap.Find(Actor))
1211   Возвращает *Ptr->Get()
1214 Вызывает ensureMsgf(IsActorValidForReplication_LogMoreInfo(Actor), TEXT("An invalid actor pointer is passed to FGlobalActorReplicationInfo::Get(), storing this data will generate stale data in the map."))
1217 Объявляет — FClassReplicationInfo& ClassInfo = GetClassInfo( GetActorRepListTypeClass(Actor) );
1220 Объявляет — FGlobalActorReplicationInfo* NewGlobalActorRepInfo = new FGlobalActorReplicationInfo(ClassInfo);
1221 Вызывает ActorMap.Emplace(Actor, TUniquePtr<FGlobalActorReplicationInfo>(NewGlobalActorRepInfo))
1222 Возвращает *NewGlobalActorRepInfo
```

<a id="sym-722097"></a>

## FGlobalActorReplicationInfoMap::Get

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1226 · function

```
FGlobalActorReplicationInfo & FGlobalActorReplicationInfoMap::Get(const FActorRepListType & Actor,bool & bWasCreated)
```

Границы Ctags · строки 1226–1244

```
1229 Если (TUniquePtr<FGlobalActorReplicationInfo>* Ptr = ActorMap.Find(Actor))
1231   Возвращает *Ptr->Get()
1234 Вызывает ensureMsgf(IsActorValidForReplication_LogMoreInfo(Actor), TEXT("An invalid actor pointer is passed to FGlobalActorReplicationInfo::Get(), storing this data will generate stale data in the map."))
1236 Записывает в bWasCreated значение true
1239 Объявляет — FClassReplicationInfo& ClassInfo = GetClassInfo( GetActorRepListTypeClass(Actor) );
1241 Объявляет — FGlobalActorReplicationInfo* NewGlobalActorRepInfo = new FGlobalActorReplicationInfo(ClassInfo);
1242 Вызывает ActorMap.Emplace(Actor, TUniquePtr<FGlobalActorReplicationInfo>(NewGlobalActorRepInfo))
1243 Возвращает *NewGlobalActorRepInfo
```

<a id="sym-722098"></a>

## FGlobalActorReplicationInfoMap::SetInitClassInfoFunc

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1246 · function

```
void FGlobalActorReplicationInfoMap::SetInitClassInfoFunc(TFunction<bool (UClass *,FClassReplicationInfo &)> Func)
```

Выполняет присваивание ClassMap.InitNewElement из Func. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1246–1249

```
1248 Записывает в ClassMap.InitNewElement значение Func
```

<a id="sym-722099"></a>

## FGlobalActorReplicationInfoMap::Find

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1253 · function

```
FGlobalActorReplicationInfo * FGlobalActorReplicationInfoMap::Find(const FActorRepListType & Actor) const
```

AST · строки 1253–1261

```
1255 Если (const TUniquePtr<FGlobalActorReplicationInfo>* Ptr = ActorMap.Find(Actor))
1257   Возвращает Ptr->Get()
1260 Возвращает nullptr
```

<a id="sym-722100"></a>

## FGlobalActorReplicationInfoMap::Remove

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1264 · prototype

```
int32 FGlobalActorReplicationInfoMap::Remove(const FActorRepListType & RemovedActor)
```

[Разбор связанной реализации](symbols-0722.md#sym-721584)

Комментарий исходника

```
Removes actor data from map
```

<a id="sym-722101"></a>

## FGlobalActorReplicationInfoMap::NotifyActorRenamed

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1267 · prototype

```
void FGlobalActorReplicationInfoMap::NotifyActorRenamed(AActor * Actor,FName PreviousStreamingLevelName)
```

[Разбор связанной реализации](symbols-0722.md#sym-721585)

Комментарий исходника

```
Update actor to new level
```

<a id="sym-722102"></a>

## FGlobalActorReplicationInfoMap::GetClassInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1270 · function

```
FClassReplicationInfo & FGlobalActorReplicationInfoMap::GetClassInfo(UClass * Class)
```

Возвращает результат ClassMap.GetChecked с аргументами Class. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1270–1270

```
1270 Возвращает ClassMap.GetChecked(Class)
```

<a id="sym-722103"></a>

## FGlobalActorReplicationInfoMap::SetClassInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1273 · function

```
void FGlobalActorReplicationInfoMap::SetClassInfo(UClass * InClass,const FClassReplicationInfo & Info)
```

Передаёт управление ClassMap.Set с аргументами InClass, Info. Сам вызов записан как отдельная инструкция.

AST · строки 1273–1273

```
1273 Вызывает ClassMap.Set(InClass, Info)
```

<a id="sym-722104"></a>

## FGlobalActorReplicationInfoMap::CreateActorMapIterator

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1275 · function

```
TMap<FActorRepListType,TUniquePtr<FGlobalActorReplicationInfo>>::TIterator FGlobalActorReplicationInfoMap::CreateActorMapIterator()
```

Возвращает результат ActorMap.CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1275–1275

```
1275 Возвращает ActorMap.CreateIterator()
```

<a id="sym-722105"></a>

## FGlobalActorReplicationInfoMap::CreateActorMapIterator

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1276 · function

```
TMap<FActorRepListType,TUniquePtr<FGlobalActorReplicationInfo>>::TConstIterator FGlobalActorReplicationInfoMap::CreateActorMapIterator() const
```

Возвращает результат ActorMap.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1276–1276

```
1276 Возвращает ActorMap.CreateConstIterator()
```

<a id="sym-722106"></a>

## FGlobalActorReplicationInfoMap::CreateClassMapIterator

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1277 · function

```
TMap<FObjectKey,FClassReplicationInfo>::TIterator FGlobalActorReplicationInfoMap::CreateClassMapIterator()
```

Возвращает результат ClassMap.CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1277–1277

```
1277 Возвращает ClassMap.CreateIterator()
```

<a id="sym-722107"></a>

## FGlobalActorReplicationInfoMap::Num

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1279 · function

```
int32 FGlobalActorReplicationInfoMap::Num() const
```

Возвращает результат ActorMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1279–1279

```
1279 Возвращает ActorMap.Num()
```

<a id="sym-722108"></a>

## FGlobalActorReplicationInfoMap::ResetActorMap

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1281 · function

```
void FGlobalActorReplicationInfoMap::ResetActorMap()
```

Передаёт управление ActorMap.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1281–1281

```
1281 Вызывает ActorMap.Reset()
```

<a id="sym-722109"></a>

## FGlobalActorReplicationInfoMap::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1283 · function

```
void FGlobalActorReplicationInfoMap::CountBytes(FArchive & Ar) const
```

AST · строки 1283–1296

```
1285 Вызывает ActorMap.CountBytes(Ar)
1286 Перебор — for (const auto& KVP : ActorMap)
1288   Если (KVP.Value.IsValid())
1290     Вызывает Ar.CountBytes(sizeof(FGlobalActorReplicationInfo), sizeof(FGlobalActorReplicationInfo))
1291     Вызывает KVP.Value->CountBytes(Ar)
1295 Вызывает ClassMap.CountBytes(Ar)
```

<a id="sym-722110"></a>

## FGlobalActorReplicationInfoMap::AddDependentActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1317 · prototype

```
void FGlobalActorReplicationInfoMap::AddDependentActor(AActor * Parent,AActor * Child,FGlobalActorReplicationInfoMap::EWarnFlag WarnFlag=FGlobalActorReplicationInfoMap::EWarnFlag::None)
```

[Разбор связанной реализации](symbols-0722.md#sym-721586)

Комментарий исходника

```
AddDependentActor makes a dependent actor (the child) considered for replication whenever the parent actor is replicated to a client.
When the parent is replicated, the child actor will be also replicated even if it is outside it's net cull distance.
The child will NOT be replicated if it has no data to send or the net update frequency is too quick since the last netupdate.
Note that this link is one way only, meaning if a child replicates by itself it will not force it's parents to be replicated at the same time.
When setting a dependent link, it is the caller's responsibility to remove the dependency if one of the actor gets destroyed.

@param Parent Actor that will try to also replicate the child.
@param Child The actor that we will try to replicate when the parent actor is replicated.
@param WarnFlag Set a flag to trigger an ensure and detect when two actors get set dependent multiple times.
```

<a id="sym-722111"></a>

## FGlobalActorReplicationInfoMap::RemoveDependentActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1323 · function

```
void FGlobalActorReplicationInfoMap::RemoveDependentActor(AActor * Parent,AActor * Child)
```

AST · строки 1323–1337

```
1325 Если (Parent && Child)
1327   Если (FGlobalActorReplicationInfo* ParentInfo = Find(Parent))
1329     Вызывает ParentInfo->DependentActorList.RemoveNetworkActor(Child)
1332   Если (FGlobalActorReplicationInfo* ChildInfo = Find(Child))
1334     Вызывает ChildInfo->ParentActorList.RemoveSingleSwap(Parent)
```

<a id="sym-722112"></a>

## FGlobalActorReplicationInfoMap::RemoveAllActorDependencies

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1339 · function

```
void FGlobalActorReplicationInfoMap::RemoveAllActorDependencies(AActor * MainActor,FGlobalActorReplicationInfo * MainActorInfo)
```

AST · строки 1339–1369

```
1341 Вызывает check(MainActorInfo)
1343 Объявляет — FGatheredReplicationActorLists ListContainer;
1344 Вызывает MainActorInfo->DependentActorList.AppendAllLists(ListContainer)
1347 Объявляет — const TArrayView<const FActorRepListType> DependentActorsList = ListContainer.ViewActors(EActorRepListTypeFlags::Default);
1348 Перебор — for (AActor* DependentActor : DependentActorsList)
1350   Если (FGlobalActorReplicationInfo* ChildInfo = Find(DependentActor))
1352     Вызывает ChildInfo->ParentActorList.RemoveSingleSwap(MainActor)
1357 Объявляет — FNewReplicatedActorInfo LevelActorInfo(MainActor);
1359 Перебор — for (AActor* ParentActor : MainActorInfo->ParentActorList)
1361   Если (FGlobalActorReplicationInfo* ParentInfo = Find(ParentActor))
1363     Вызывает ParentInfo->DependentActorList.RemoveNetworkActor(LevelActorInfo)
1367 Вызывает MainActorInfo->DependentActorList.Reset()
1368 Вызывает MainActorInfo->ParentActorList.Reset()
```

<a id="sym-722113"></a>

## FGlobalActorReplicationInfoMap::RemoveAllActorDependancies

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1372 · function

```
void FGlobalActorReplicationInfoMap::RemoveAllActorDependancies(AActor * MainActor)
```

Передаёт управление RemoveAllActorDependencies с аргументами MainActor. Сам вызов записан как отдельная инструкция.

AST · строки 1372–1375

```
1374 Вызывает RemoveAllActorDependencies(MainActor)
```

<a id="sym-722114"></a>

## FGlobalActorReplicationInfoMap::RemoveAllActorDependencies

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1377 · function

```
void FGlobalActorReplicationInfoMap::RemoveAllActorDependencies(AActor * MainActor)
```

AST · строки 1377–1384

```
1379 Объявляет — FGlobalActorReplicationInfo* MainActorInfo = Find(MainActor);
1380 Если (MainActor && MainActorInfo)
1382   Вызывает RemoveAllActorDependencies(MainActor, MainActorInfo)
```

<a id="sym-722115"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1392 · prototype

```
ENUM_CLASS_FLAGS(FGlobalActorReplicationInfoMap::EWarnFlag)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-722116"></a>

## FConnectionReplicationActorInfo::FConnectionReplicationActorInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1397 · function

```
FConnectionReplicationActorInfo::FConnectionReplicationActorInfo()
```

AST · строки 1397–1397

```
1397 Инициализирует — : bDormantOnConnection(0), bTearOff(0), bGridSpatilization_AlreadyDormant(0), bForceCullDistanceToZero(0)
1397 Пустое тело функции.
```

<a id="sym-722117"></a>

## FConnectionReplicationActorInfo::FConnectionReplicationActorInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1399 · function

```
FConnectionReplicationActorInfo::FConnectionReplicationActorInfo(const FGlobalActorReplicationInfo & GlobalInfo)
```

AST · строки 1399–1407

```
1399 Инициализирует — : bDormantOnConnection(0), bTearOff(0), bGridSpatilization_AlreadyDormant(0), bForceCullDistanceToZero(0)
1404 Записывает в ReplicationPeriodFrame значение GlobalInfo.Settings.ReplicationPeriodFrame
1405 Записывает в FastPath_ReplicationPeriodFrame значение GlobalInfo.Settings.FastPath_ReplicationPeriodFrame
1406 Вызывает SetCullDistanceSquared(GlobalInfo.Settings.GetCullDistanceSquared())
```

<a id="sym-722118"></a>

## FConnectionReplicationActorInfo::ResetFrameCounters

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1410 · function

```
void FConnectionReplicationActorInfo::ResetFrameCounters()
```

AST · строки 1410–1421

```
1412 Записывает в Channel значение nullptr
1413 Записывает в NextReplicationFrameNum значение 0
1414 Записывает в LastRepFrameNum значение 0
1415 Записывает в ActorChannelCloseFrameNum значение 0
1417 Записывает в FastPath_NextReplicationFrameNum значение 0
1418 Записывает в FastPath_LastRepFrameNum значение 0
```

<a id="sym-722119"></a>

## FConnectionReplicationActorInfo::SetCullDistanceSquared

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1423 · function

```
void FConnectionReplicationActorInfo::SetCullDistanceSquared(float InCullDistanceSquared)
```

AST · строки 1423–1427

```
1425 Записывает в CullDistanceSquared значение InCullDistanceSquared
1426 Записывает в CullDistance значение FMath::Sqrt(CullDistanceSquared)
```

<a id="sym-722120"></a>

## FConnectionReplicationActorInfo::GetCullDistance

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1429 · function

```
float FConnectionReplicationActorInfo::GetCullDistance() const
```

Выбирает возвращаемое выражение по условию bForceCullDistanceToZero. При истинном условии вычисляется 0.0f, при ложном — CullDistance.

AST · строки 1429–1429

```
1429 Возвращает bForceCullDistanceToZero ? 0.0f : CullDistance
```

<a id="sym-722121"></a>

## FConnectionReplicationActorInfo::GetCullDistanceSquared

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1430 · function

```
float FConnectionReplicationActorInfo::GetCullDistanceSquared() const
```

Выбирает возвращаемое выражение по условию bForceCullDistanceToZero. При истинном условии вычисляется 0.0f, при ложном — CullDistanceSquared.

AST · строки 1430–1430

```
1430 Возвращает bForceCullDistanceToZero ? 0.0f : CullDistanceSquared
```

<a id="sym-722122"></a>

## FConnectionReplicationActorInfo::LogDebugString

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1466 · prototype

```
void FConnectionReplicationActorInfo::LogDebugString(FOutputDevice & Ar) const
```

[Разбор связанной реализации](symbols-0722.md#sym-721518)

<a id="sym-722123"></a>

## FPerConnectionActorInfoMap::FindOrAdd

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1472 · function

```
FConnectionReplicationActorInfo & FPerConnectionActorInfoMap::FindOrAdd(const FActorRepListType & Actor)
```

Границы Ctags · строки 1472–1482

```
1474 Если (TSharedPtr<FConnectionReplicationActorInfo>* ValuePtr = ActorMap.Find(Actor))
1476   Возвращает *ValuePtr->Get()
1479 Объявляет — FConnectionReplicationActorInfo* NewInfo = new FConnectionReplicationActorInfo(GlobalMap->Get(Actor));
1480 Вызывает ActorMap.Emplace(Actor, TSharedPtr<FConnectionReplicationActorInfo>(NewInfo) )
1481 Возвращает *NewInfo
```

<a id="sym-722124"></a>

## FPerConnectionActorInfoMap::Find

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1484 · function

```
FConnectionReplicationActorInfo * FPerConnectionActorInfoMap::Find(const FActorRepListType & Actor)
```

AST · строки 1484–1492

```
1486 Если (TSharedPtr<FConnectionReplicationActorInfo>* ValuePtr = ActorMap.Find(Actor))
1488   Возвращает ValuePtr->Get()
1491 Возвращает nullptr
```

<a id="sym-722125"></a>

## FPerConnectionActorInfoMap::FindByChannel

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1494 · function

```
FConnectionReplicationActorInfo * FPerConnectionActorInfoMap::FindByChannel(UActorChannel * Channel)
```

AST · строки 1494–1502

```
1496 Если (TSharedPtr<FConnectionReplicationActorInfo>* ValuePtr = ChannelMap.Find(Channel))
1498   Возвращает ValuePtr->Get()
1501 Возвращает nullptr
```

<a id="sym-722126"></a>

## FPerConnectionActorInfoMap::AddChannel

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1504 · function

```
void FPerConnectionActorInfoMap::AddChannel(const FActorRepListType & Actor,UActorChannel * Channel)
```

AST · строки 1504–1510

```
1506 Если (TSharedPtr<FConnectionReplicationActorInfo>* ValuePtr = ActorMap.Find(Actor))
1508   Вызывает ChannelMap.Add(Channel, *ValuePtr)
```

<a id="sym-722127"></a>

## FPerConnectionActorInfoMap::RemoveChannel

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1512 · function

```
void FPerConnectionActorInfoMap::RemoveChannel(UActorChannel * Channel)
```

Передаёт управление ChannelMap.Remove с аргументами Channel. Сам вызов записан как отдельная инструкция.

AST · строки 1512–1515

```
1514 Вызывает ChannelMap.Remove(Channel)
```

<a id="sym-722128"></a>

## FPerConnectionActorInfoMap::RemoveActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1517 · function

```
void FPerConnectionActorInfoMap::RemoveActor(const FActorRepListType & Actor)
```

Передаёт управление ActorMap.Remove с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 1517–1520

```
1519 Вызывает ActorMap.Remove(Actor)
```

<a id="sym-722129"></a>

## FPerConnectionActorInfoMap::CreateIterator

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1522 · function

```
TMap<FActorRepListType,TSharedPtr<FConnectionReplicationActorInfo>>::TIterator FPerConnectionActorInfoMap::CreateIterator()
```

Возвращает результат ActorMap.CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1522–1525

```
1524 Возвращает ActorMap.CreateIterator()
```

<a id="sym-722130"></a>

## FPerConnectionActorInfoMap::SetGlobalMap

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1527 · function

```
void FPerConnectionActorInfoMap::SetGlobalMap(FGlobalActorReplicationInfoMap * InGlobalMap)
```

Выполняет присваивание GlobalMap из InGlobalMap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1527–1530

```
1529 Записывает в GlobalMap значение InGlobalMap
```

<a id="sym-722131"></a>

## FPerConnectionActorInfoMap::CreateChannelIterator

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1532 · function

```
TMap<UActorChannel *,TSharedPtr<FConnectionReplicationActorInfo>>::TIterator FPerConnectionActorInfoMap::CreateChannelIterator()
```

Возвращает результат ChannelMap.CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1532–1535

```
1534 Возвращает ChannelMap.CreateIterator()
```

<a id="sym-722132"></a>

## FPerConnectionActorInfoMap::ResetActorMap

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1537 · function

```
void FPerConnectionActorInfoMap::ResetActorMap()
```

AST · строки 1537–1541

```
1539 Вызывает ActorMap.Reset()
1540 Вызывает ChannelMap.Reset()
```

<a id="sym-722133"></a>

## FPerConnectionActorInfoMap::Num

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1543 · function

```
int32 FPerConnectionActorInfoMap::Num() const
```

Возвращает результат ActorMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1543–1543

```
1543 Возвращает ActorMap.Num()
```

<a id="sym-722134"></a>

## FPerConnectionActorInfoMap::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1545 · function

```
void FPerConnectionActorInfoMap::CountBytes(FArchive & Ar) const
```

AST · строки 1545–1564

```
1547 Объявляет — TSet<FConnectionReplicationActorInfo*> UniqueInfos;
1549 Вызывает ActorMap.CountBytes(Ar)
1550 Вызывает ChannelMap.CountBytes(Ar)
1552 Перебор — for (const auto& KVP : ActorMap)
1554   Вызывает UniqueInfos.Add(KVP.Value.Get())
1557 Перебор — for (const auto& KVP : ChannelMap)
1559   Вызывает UniqueInfos.Add(KVP.Value.Get())
1562 Объявляет — SIZE_T Size = sizeof(FConnectionReplicationActorInfo) * UniqueInfos.Num();
1563 Вызывает Ar.CountBytes(Size, Size)
```

<a id="sym-722135"></a>

## FReplicationGraphGlobalData::FReplicationGraphGlobalData

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1575 · function

```
FReplicationGraphGlobalData::FReplicationGraphGlobalData()
```

AST · строки 1575–1575

```
1575 Пустое тело функции.
```

<a id="sym-722136"></a>

## FReplicationGraphGlobalData::FReplicationGraphGlobalData

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1576 · function

```
FReplicationGraphGlobalData::FReplicationGraphGlobalData(FGlobalActorReplicationInfoMap * InRepMap,UWorld * InWorld,UReplicationGraph * InReplicationGraph)
```

AST · строки 1576–1576

```
1576 Инициализирует — : GlobalActorReplicationInfoMap(InRepMap), World(InWorld), ReplicationGraph(InReplicationGraph)
1576 Пустое тело функции.
```

<a id="sym-722137"></a>

## FPrioritizedActorFullDebugDetails::FPrioritizedActorFullDebugDetails

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1594 · function

```
FPrioritizedActorFullDebugDetails::FPrioritizedActorFullDebugDetails(FActorRepListType InActor)
```

AST · строки 1594–1594

```
1594 Инициализирует — : Actor(InActor)
1594 Пустое тело функции.
```

<a id="sym-722138"></a>

## operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1595 · function

```
bool operator ==(const FPrioritizedActorFullDebugDetails & Details,const FActorRepListType & InActor)
```

Результат определяет оператор == для левого операнда Details.Actor и правого операнда InActor.

AST · строки 1595–1598

```
1597 Возвращает Details.Actor == InActor
```

<a id="sym-722139"></a>

## FPrioritizedActorFullDebugDetails::BuildString

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1610 · function

```
FString FPrioritizedActorFullDebugDetails::BuildString() const
```

AST · строки 1610–1621

```
1613 Объявляет — FString Str;
1614 Объявляет — auto Append = [&Str](FString InStr) { Str += FString::Printf(TEXT("%-30s "), *InStr); };
1616 Вызывает Append( DistanceFactor > 0.f ? FString::Printf(TEXT("(Dist: %.2f | %.2f) "), FMath::Sqrt(DistanceSq), DistanceFactor) : TEXT(""))
1617 Вызывает Append( StarvationFactor > 0.f ? FString::Printf(TEXT("(FramesLastRep: %d | %.2f) "), FramesSinceLastRap, StarvationFactor) : TEXT("") )
1618 Вызывает Append ( GameCodeScaling > 0.f ? FString::Printf(TEXT("(ForceNetUpdate: %d | %.2f) "), ForceNetUpdateDelta, GameCodeScaling) : TEXT(""))
1620 Возвращает Str
```

<a id="sym-722140"></a>

## FPrioritizedActorFullDebugDetails::BuildString::__anon6d09d6090102

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1614 · function

```
FPrioritizedActorFullDebugDetails::BuildString::__anon6d09d6090102(FString InStr)
```

Лямбда AST · строки 1614–1614

```
1614 Захват лямбды — [&Str]
1614 Обновляет Str операцией += с FString::Printf(TEXT("%-30s "), *InStr)
```

<a id="sym-722141"></a>

## FSkippedActorFullDebugDetails::FSkippedActorFullDebugDetails

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1627 · function

```
FSkippedActorFullDebugDetails::FSkippedActorFullDebugDetails(FActorRepListType InActor)
```

AST · строки 1627–1627

```
1627 Инициализирует — : Actor(InActor)
1627 Пустое тело функции.
```

<a id="sym-722142"></a>

## FPrioritizedRepList::FPrioritizedRepList

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1637 · prototype

```
FPrioritizedRepList::FPrioritizedRepList()
```

Явное объявление · строки 1637–1637

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-722143"></a>

## FPrioritizedRepList::FPrioritizedRepList

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1638 · function

```
FPrioritizedRepList::FPrioritizedRepList(const FPrioritizedRepList & Other)
```

Выполняет присваивание Items из Other.Items. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1638–1638

```
1638 Записывает в Items значение Other.Items
```

<a id="sym-722144"></a>

## FPrioritizedRepList::FItem::FItem

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1642 · function

```
FPrioritizedRepList::FItem::FItem(float InPriority,FActorRepListType InActor,FGlobalActorReplicationInfo * InGlobal,FConnectionReplicationActorInfo * InConn)
```

AST · строки 1642–1643

```
1643 Инициализирует — : Priority(InPriority), Actor(InActor) , GlobalData(InGlobal), ConnectionData(InConn)
1643 Пустое тело функции.
```

<a id="sym-722145"></a>

## FPrioritizedRepList::FItem::operator <

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1644 · function

```
bool FPrioritizedRepList::FItem::operator <(const FItem & Other) const
```

Результат определяет оператор < для левого операнда Priority и правого операнда Other.Priority.

AST · строки 1644–1644

```
1644 Возвращает Priority < Other.Priority
```

<a id="sym-722146"></a>

## FPrioritizedRepList::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1655 · function

```
void FPrioritizedRepList::CountBytes(FArchive & Ar) const
```

AST · строки 1655–1672

```
1657 Вызывает Items.CountBytes(Ar)
1659 Ветка препроцессора — #if REPGRAPH_DETAILS
1660   Если (FullDebugDetails.IsValid())
1662     Вызывает Ar.CountBytes(sizeof(TArray<FPrioritizedActorFullDebugDetails>), sizeof(TArray<FPrioritizedActorFullDebugDetails>))
1663     Вызывает FullDebugDetails->CountBytes(Ar)
1666   Если (SkippedDebugDetails.IsValid())
1668     Вызывает Ar.CountBytes(sizeof(TArray<FSkippedActorFullDebugDetails>), sizeof(TArray<FSkippedActorFullDebugDetails>))
1669     Вызывает SkippedDebugDetails->CountBytes(Ar)
```

<a id="sym-722147"></a>

## FPrioritizedRepList::Reset

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1674 · function

```
void FPrioritizedRepList::Reset()
```

AST · строки 1674–1681

```
1676 Вызывает Items.Reset()
1677 Ветка препроцессора — #if REPGRAPH_DETAILS
1678   Вызывает FullDebugDetails.Reset()
1679   Вызывает SkippedDebugDetails.Reset()
```

<a id="sym-722148"></a>

## FPrioritizedRepList::GetNextFullDebugDetails

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1684 · function

```
FPrioritizedActorFullDebugDetails * FPrioritizedRepList::GetNextFullDebugDetails(FActorRepListType Actor)
```

AST · строки 1684–1691

```
1686 Если (FullDebugDetails.IsValid() == false)
1688   Записывает в FullDebugDetails значение MakeUnique<TArray<FPrioritizedActorFullDebugDetails> >()
1690 Возвращает new (*FullDebugDetails) FPrioritizedActorFullDebugDetails(Actor)
```

<a id="sym-722149"></a>

## FPrioritizedRepList::GetNextSkippedDebugDetails

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1695 · function

```
FSkippedActorFullDebugDetails * FPrioritizedRepList::GetNextSkippedDebugDetails(FActorRepListType Actor)
```

AST · строки 1695–1702

```
1697 Если (SkippedDebugDetails.IsValid() == false)
1699   Записывает в SkippedDebugDetails значение MakeUnique<TArray<FSkippedActorFullDebugDetails> >()
1701 Возвращает new (*SkippedDebugDetails) FSkippedActorFullDebugDetails(Actor)
```

<a id="sym-722150"></a>

## FConnectionGatherActorListParameters::FConnectionGatherActorListParameters

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1722 · function

```
FConnectionGatherActorListParameters::FConnectionGatherActorListParameters(FNetViewerArray & InViewers,UNetReplicationGraphConnection & InConnectionManager,const TSet<FName> & InClientVisibleLevelNamesRef,uint32 InReplicationFrameNum,FGatheredReplicationActorLists & InOutGatheredReplicationLists,bool bInSelectedForHeavyComputation)
```

AST · строки 1722–1736

```
1729 Инициализирует — : Viewers(InViewers) , ConnectionManager(InConnectionManager) , ReplicationFrameNum(InReplicationFrameNum) , OutGatheredReplicationLists(InOutGatheredReplicationLists) , ClientVisibleLevelNamesRef(InClientVisibleLevelNamesRef) , bIsSelectedForHeavyComputation(bInSelectedForHeavyComputation)
1735 Пустое тело функции.
```

<a id="sym-722151"></a>

## FConnectionGatherActorListParameters::CheckClientVisibilityForLevel

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1745 · function

```
bool FConnectionGatherActorListParameters::CheckClientVisibilityForLevel(const FName & StreamingLevelName) const
```

AST · строки 1745–1758

```
1747 Если (StreamingLevelName == LastCheckedVisibleLevelName)
1749   Возвращает true
1752 Объявляет — const bool bVisible = ClientVisibleLevelNamesRef.Contains(StreamingLevelName);
1753 Если (bVisible)
1755   Записывает в LastCheckedVisibleLevelName значение StreamingLevelName
1757 Возвращает bVisible
```

<a id="sym-722152"></a>

## FRPCSendPolicyInfo::FRPCSendPolicyInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1779 · function

```
FRPCSendPolicyInfo::FRPCSendPolicyInfo(const bool bInSendImmediately)
```

AST · строки 1779–1779

```
1779 Инициализирует — : bSendImmediately(bInSendImmediately)
1779 Пустое тело функции.
```

<a id="sym-722153"></a>

## FReplicationGraphDebugInfo::FReplicationGraphDebugInfo

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1805 · function

```
FReplicationGraphDebugInfo::FReplicationGraphDebugInfo(FOutputDevice & InAr)
```

AST · строки 1805–1805

```
1805 Инициализирует — : Ar(InAr)
1805 Пустое тело функции.
```

<a id="sym-722154"></a>

## FReplicationGraphDebugInfo::Log

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1821 · function

```
void FReplicationGraphDebugInfo::Log(const FString & Str)
```

AST · строки 1821–1821

```
1821 Вызывает Ar.Logf(TEXT("%s%s"), *CurrentIndentString, *Str)
```

<a id="sym-722155"></a>

## FReplicationGraphDebugInfo::PushIndent

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1823 · function

```
void FReplicationGraphDebugInfo::PushIndent()
```

AST · строки 1823–1823

```
1823 Обновляет CurrentIndentString операцией += с IndentString
```

<a id="sym-722156"></a>

## FReplicationGraphDebugInfo::PopIndent

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1824 · function

```
void FReplicationGraphDebugInfo::PopIndent()
```

AST · строки 1824–1824

```
1824 Вызывает CurrentIndentString.LeftChopInline(IndentString.Len(), EAllowShrinking::No)
```

<a id="sym-722157"></a>

## LogActorRepList

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1827 · prototype

```
void LogActorRepList(FReplicationGraphDebugInfo & DebugInfo,FString Prefix,const FActorRepListRefView & List)
```

Реализация для этой записи пока не установлена.

<a id="sym-722158"></a>

## FNativeClassAccumulator::Increment

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1841 · function

```
void FNativeClassAccumulator::Increment(UClass * Class)
```

AST · строки 1841–1853

```
1843 Цикл с условием — while (Class)
1845   Если (Class->IsNative())
1847     Выходит из ближайшего цикла или switch — break;
1849   Записывает в Class значение Class->GetSuperClass()
1852 Операция — Map.FindOrAdd(Class)++
```

<a id="sym-722159"></a>

## FNativeClassAccumulator::BuildString

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1855 · function

```
FString FNativeClassAccumulator::BuildString()
```

AST · строки 1855–1864

```
1857 Объявляет — FString Str;
1858 Вызывает Sort()
1859 Перебор — for (auto& It : Map)
1861   Обновляет Str операцией += с FString::Printf(TEXT("[%s, %d] "), *It.Key->GetName(), It.Value)
1863 Возвращает Str
```

<a id="sym-722160"></a>

## FNativeClassAccumulator::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1866 · function

```
void FNativeClassAccumulator::CountBytes(FArchive & Ar) const
```

Передаёт управление Map.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 1866–1869

```
1868 Вызывает Map.CountBytes(Ar)
```

<a id="sym-722161"></a>

## FNativeClassAccumulator::Reset

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1871 · function

```
void FNativeClassAccumulator::Reset()
```

Передаёт управление Map.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1871–1871

```
1871 Вызывает Map.Reset()
```

<a id="sym-722162"></a>

## FNativeClassAccumulator::Sort

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1872 · function

```
void FNativeClassAccumulator::Sort()
```

AST · строки 1872–1872

```
1872 Вызывает Map.ValueSort(TGreater<int32>())
```

<a id="sym-722163"></a>

## ForEachClientPIEWorld

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1877 · prototype

```
void ForEachClientPIEWorld(TFunction<void (UWorld *)> Func)
```

[Разбор связанной реализации](symbols-0723.md#sym-722164)

<a id="sym-722164"></a>

## ForEachClientPIEWorld

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1879 · function

```
void ForEachClientPIEWorld(TFunction<void (UWorld *)> Func)
```

AST · строки 1879–1879

```
1879 Пустое тело функции.
```

<a id="sym-722165"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1889 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(ReplicationGraphMS)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-722166"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1890 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(ReplicationGraphKBytes)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-722167"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1891 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(ReplicationGraphChannelsOpened)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-722168"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1892 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(ReplicationGraphNumReps)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-722169"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1893 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(ReplicationGraphVisibleLevels)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-722170"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1894 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(ReplicationGraphForcedUpdates)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-722171"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1895 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(ReplicationGraphCleanMS)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-722172"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1896 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(ReplicationGraphCleanNumReps)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-722173"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1897 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(ReplicationGraphRedundantMS)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-722174"></a>

## FReplicationGraphCSVTracker::FReplicationGraphCSVTracker

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1915 · prototype

```
EActorFlags FReplicationGraphCSVTracker::FReplicationGraphCSVTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-722175"></a>

## FReplicationGraphCSVTracker::TearDown

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1917 · function

```
void FReplicationGraphCSVTracker::TearDown()
```

AST · строки 1917–1932

```
1919 Ветка препроцессора — #if REPGRAPH_CSV_TRACKER
1920   Если (UntrackedReplications.Num())
1922     Вызывает UE_LOGF(LogReplicationGraph, Log, "Untracked CSV Classes:")
1924     Вызывает UntrackedReplications.ValueSort(TGreater<uint32>())
1926     Перебор — for (const TPair<TObjectKey<UClass>, uint32>& Untracked : UntrackedReplications)
1928       Вызывает UE_LOGF(LogReplicationGraph, Log, "    %ls : %u", *GetNameSafe(Untracked.Key.ResolveObjectPtr()), Untracked.Value)
```

<a id="sym-722176"></a>

## FReplicationGraphCSVTracker::SetExplicitClassTracking

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1935 · function

```
void FReplicationGraphCSVTracker::SetExplicitClassTracking(UClass * ExactActorClass,const FString & StatNamePrefix)
```

AST · строки 1935–1941

```
1937 Если (!ExplicitClassTracker.Contains(ExactActorClass))
1939   Вызывает ExplicitClassTracker.Emplace(ExactActorClass, StatNamePrefix)
```

<a id="sym-722177"></a>

## FReplicationGraphCSVTracker::SetExplicitClassTracking_FastPath

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1944 · function

```
void FReplicationGraphCSVTracker::SetExplicitClassTracking_FastPath(UClass * ExactActorClass,const FString & StatNamePrefix)
```

AST · строки 1944–1951

```
1946 Если (!ExplicitClassTracker_FastPath.Contains(ExactActorClass))
1948   Объявляет — FString FinalStrPrefix = TEXT("FastPath_") + StatNamePrefix;
1949   Вызывает ExplicitClassTracker_FastPath.Emplace(ExactActorClass, FinalStrPrefix)
```

<a id="sym-722178"></a>

## FReplicationGraphCSVTracker::SetImplicitClassTracking

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1954 · function

```
void FReplicationGraphCSVTracker::SetImplicitClassTracking(UClass * BaseActorClass,const FString & StatNamePrefix)
```

AST · строки 1954–1959

```
1956 Объявляет — TSharedPtr<FTrackedData> NewData = MakeShared<FTrackedData>(StatNamePrefix);
1957 Вызывает UniqueImplicitTrackedData.Add(NewData)
1958 Вызывает ImplicitClassTracker.Emplace(BaseActorClass, MoveTemp(NewData))
```

<a id="sym-722179"></a>

## FReplicationGraphCSVTracker::VisibleLevelConnectionAdded

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1962 · function

```
bool FReplicationGraphCSVTracker::VisibleLevelConnectionAdded(FName LevelName)
```

AST · строки 1962–1982

```
1964 Ветка препроцессора — #if REPGRAPH_CSV_TRACKER
1965   Объявляет — FVisibleLevelData* LevelData = VisibleLevelConnectionTracker.FindByKey(LevelName);
1966   Если (LevelData)
1968     Операция — LevelData->NbConnections++
1969     Возвращает false
1971   Иначе
1973     Объявляет — FVisibleLevelData VisibleLevelData;
1974     Записывает в VisibleLevelData.LevelName значение LevelName
1975     Записывает в VisibleLevelData.NbConnections значение 1
1976     Вызывает VisibleLevelConnectionTracker.Add(VisibleLevelData)
1977     Возвращает true
1979   Ветка препроцессора — #else
1980     Возвращает false
```

<a id="sym-722180"></a>

## FReplicationGraphCSVTracker::VisibleLevelConnectionRemoved

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1984 · function

```
void FReplicationGraphCSVTracker::VisibleLevelConnectionRemoved(FName LevelName)
```

AST · строки 1984–1996

```
1986 Ветка препроцессора — #if REPGRAPH_CSV_TRACKER
1987   Если (FVisibleLevelData* LevelData = VisibleLevelConnectionTracker.FindByKey(LevelName))
1989     Операция — LevelData->NbConnections--
1990     Если (LevelData->NbConnections <= 0)
1992       Вызывает VisibleLevelConnectionTracker.RemoveSingleSwap(*LevelData)
```

<a id="sym-722181"></a>

## FReplicationGraphCSVTracker::SetVisibleLevelCustomName

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 1998 · function

```
void FReplicationGraphCSVTracker::SetVisibleLevelCustomName(FName LevelName,const FString & CustomReadableName)
```

AST · строки 1998–2018

```
2000 Ветка препроцессора — #if REPGRAPH_CSV_TRACKER
2001   Объявляет — const FName NameReadable(*CustomReadableName);
2002   Объявляет — FVisibleLevelData* LevelData = VisibleLevelConnectionTracker.FindByKey(LevelName);
2003   Если (LevelData)
2006     Записывает в LevelData->CustomReadableName значение NameReadable
2008   Иначе
2010     Объявляет — FVisibleLevelData VisibleLevelData;
2011     Записывает в VisibleLevelData.LevelName значение LevelName
2012     Записывает в VisibleLevelData.NbConnections значение 0
2013     Записывает в VisibleLevelData.CustomReadableName значение NameReadable
2015     Вызывает VisibleLevelConnectionTracker.Add(VisibleLevelData)
```

<a id="sym-722182"></a>

## FReplicationGraphCSVTracker::PostReplicateActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2021 · function

```
void FReplicationGraphCSVTracker::PostReplicateActor(UClass * ActorClass,const double Time,const int64 Bits,const bool bIsActorDiscovery)
```

AST · строки 2021–2026

```
2023 Объявляет — const EActorFlags Flags = bIsActorDiscovery ? EActorFlags::IsInDiscovery : EActorFlags::None;
2025 Вызывает PostReplicateActor(ActorClass, Time, Bits, Flags)
```

<a id="sym-722183"></a>

## FReplicationGraphCSVTracker::PostReplicateActor

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2028 · function

```
void FReplicationGraphCSVTracker::PostReplicateActor(UClass * ActorClass,const double Time,const int64 Bits,const EActorFlags Flags)
```

AST · строки 2028–2084

```
2030 Ветка препроцессора — #if REPGRAPH_CSV_TRACKER
2031   Если (!bIsCapturing)
2033     Завершает вызов без значения
2036   Объявляет — FTrackedData* TrackedData = ExplicitClassTracker.Find(ActorClass);
2037   Если (TrackedData == nullptr)
2039     Записывает в TrackedData значение ImplicitClassTracker.GetChecked(ActorClass).Get()
2040     Если (TrackedData == nullptr)
2042       Записывает в TrackedData значение &EverythingElse
2044       Если (bReportUntrackedClasses)
2046         Объявляет — uint32& Count = UntrackedReplications.FindOrAdd(ActorClass);
2047         Операция — ++Count
2053   Если (EnumHasAnyFlags(Flags, EActorFlags::IsInDiscovery))
2055     Обновляет ActorDiscovery.BitsAccumulated операцией += с Bits
2056     Обновляет ActorDiscovery.CPUTimeAccumulated операцией += с Time
2058     Если (EnumHasAnyFlags(Flags, EActorFlags::AlreadyReplicatedThisFrame))
2060       Обновляет ActorDiscovery.RedundantRepCPUTimeAccumulated операцией += с Time
2064     Операция — TrackedData->NumReplications++
2066   Иначе
2068     Обновляет TrackedData->BitsAccumulated операцией += с Bits
2069     Обновляет TrackedData->CPUTimeAccumulated операцией += с Time
2070     Операция — TrackedData->NumReplications++
2072     Если (Bits == 0)
2074       Обновляет TrackedData->CleanCPUTimeAccumulated операцией += с Time
2075       Операция — TrackedData->CleanNumReplications++
2078     Если (EnumHasAnyFlags(Flags, EActorFlags::AlreadyReplicatedThisFrame))
2080       Обновляет TrackedData->RedundantRepCPUTimeAccumulated операцией += с Time
```

<a id="sym-722184"></a>

## FReplicationGraphCSVTracker::PostFastPathReplication

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2086 · function

```
void FReplicationGraphCSVTracker::PostFastPathReplication(UClass * ActorClass,const double Time,const int64 Bits)
```

AST · строки 2086–2107

```
2088 Ветка препроцессора — #if REPGRAPH_CSV_TRACKER
2089   Если (!bIsCapturing)
2091     Завершает вызов без значения
2094   Если (FTrackedData* Data = ExplicitClassTracker_FastPath.Find(ActorClass))
2096     Обновляет Data->BitsAccumulated операцией += с Bits
2097     Обновляет Data->CPUTimeAccumulated операцией += с Time
2098     Операция — Data->NumReplications++
2100   Иначе
2102     Обновляет EverythingElse_FastPath.BitsAccumulated операцией += с Bits
2103     Обновляет EverythingElse_FastPath.CPUTimeAccumulated операцией += с Time
2104     Операция — EverythingElse_FastPath.NumReplications++
```

<a id="sym-722185"></a>

## FReplicationGraphCSVTracker::PostActorChannelCreated

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2109 · function

```
void FReplicationGraphCSVTracker::PostActorChannelCreated(UClass * ActorClass)
```

AST · строки 2109–2129

```
2111 Ветка препроцессора — #if REPGRAPH_CSV_TRACKER
2112   Если (!bIsCapturing)
2114     Завершает вызов без значения
2117   Объявляет — FTrackedData* TrackedData = ExplicitClassTracker.Find(ActorClass);
2118   Если (TrackedData == nullptr)
2120     Записывает в TrackedData значение ImplicitClassTracker.GetChecked(ActorClass).Get()
2121     Если (TrackedData == nullptr)
2123       Записывает в TrackedData значение &EverythingElse
2127   Операция — TrackedData->ChannelsOpened++
```

<a id="sym-722186"></a>

## FReplicationGraphCSVTracker::PostActorForceUpdated

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2131 · function

```
void FReplicationGraphCSVTracker::PostActorForceUpdated(UClass * ActorClass)
```

AST · строки 2131–2151

```
2133 Ветка препроцессора — #if REPGRAPH_CSV_TRACKER
2134   Если (!bIsCapturing)
2136     Завершает вызов без значения
2139   Объявляет — FTrackedData* TrackedData = ExplicitClassTracker.Find(ActorClass);
2140   Если (TrackedData == nullptr)
2142     Записывает в TrackedData значение ImplicitClassTracker.GetChecked(ActorClass).Get()
2143     Если (TrackedData == nullptr)
2145       Записывает в TrackedData значение &EverythingElse
2149   Операция — TrackedData->ForcedUpdates++
```

<a id="sym-722187"></a>

## FReplicationGraphCSVTracker::ResetTrackedClasses

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2153 · function

```
void FReplicationGraphCSVTracker::ResetTrackedClasses()
```

AST · строки 2153–2163

```
2155 Вызывает ExplicitClassTracker.Reset()
2156 Вызывает ImplicitClassTracker.Reset()
2157 Вызывает ImplicitClassTracker.Set(AActor::StaticClass(), TSharedPtr<FTrackedData>())
2158 Вызывает EverythingElse.Reset()
2159 Вызывает EverythingElse_FastPath.Reset()
2160 Вызывает ActorDiscovery.Reset()
2161 Вызывает VisibleLevelConnectionTracker.Reset()
2162 Вызывает UntrackedReplications.Reset()
```

<a id="sym-722188"></a>

## FReplicationGraphCSVTracker::EndReplicationFrame

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2165 · function

```
void FReplicationGraphCSVTracker::EndReplicationFrame()
```

AST · строки 2165–2207

```
2167 Ветка препроцессора — #if REPGRAPH_CSV_TRACKER
2168   Объявляет — FCsvProfiler* Profiler = FCsvProfiler::Get();
2169   Записывает в bIsCapturing значение Profiler->IsCapturing()
2170   Если (bIsCapturing)
2172     Перебор — for (TPair<TObjectKey<UClass>, FTrackedData>& Item : ExplicitClassTracker)
2174       Вызывает PushStats(Profiler, Item.Value)
2177     Перебор — for (TPair<TObjectKey<UClass>, FTrackedData>& Item : ExplicitClassTracker_FastPath)
2179       Вызывает PushStats(Profiler, Item.Value)
2182     Перебор — for (TSharedPtr<FTrackedData>& SharedPtr : UniqueImplicitTrackedData)
2184       Если (FTrackedData* Data = SharedPtr.Get())
2186         Вызывает PushStats(Profiler, *Data)
2190     Вызывает PushStats(Profiler, EverythingElse)
2191     Вызывает PushStats(Profiler, EverythingElse_FastPath)
2192     Вызывает PushStats(Profiler, ActorDiscovery)
2194     Перебор — for (const FVisibleLevelData& VisibleLevel : VisibleLevelConnectionTracker)
2196       Если (VisibleLevel.CustomReadableName.IsValid())
2198         Вызывает Profiler->RecordCustomStat(VisibleLevel.CustomReadableName, CSV_CATEGORY_INDEX(ReplicationGraphVisibleLevels), VisibleLevel.NbConnections, ECsvCustomStatOp::Set)
2200       Иначе
2202         Вызывает Profiler->RecordCustomStat(VisibleLevel.LevelName, CSV_CATEGORY_INDEX(ReplicationGraphVisibleLevels), VisibleLevel.NbConnections, ECsvCustomStatOp::Set)
```

<a id="sym-722189"></a>

## FReplicationGraphCSVTracker::CountBytes

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2209 · function

```
void FReplicationGraphCSVTracker::CountBytes(FArchive & Ar) const
```

AST · строки 2209–2217

```
2211 Вызывает ExplicitClassTracker.CountBytes(Ar)
2212 Вызывает ExplicitClassTracker_FastPath.CountBytes(Ar)
2213 Вызывает ImplicitClassTracker.CountBytes(Ar)
2214 Вызывает UniqueImplicitTrackedData.CountBytes(Ar)
2215 Вызывает VisibleLevelConnectionTracker.CountBytes(Ar)
2216 Вызывает UntrackedReplications.CountBytes(Ar)
```

<a id="sym-722190"></a>

## FReplicationGraphCSVTracker::SetReportUntrackedClasses

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2219 · function

```
void FReplicationGraphCSVTracker::SetReportUntrackedClasses(bool bReport)
```

Выполняет присваивание bReportUntrackedClasses из bReport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2219–2222

```
2221 Записывает в bReportUntrackedClasses значение bReport
```

<a id="sym-722191"></a>

## FReplicationGraphCSVTracker::FVisibleLevelData::operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2232 · function

```
bool FReplicationGraphCSVTracker::FVisibleLevelData::operator ==(const FVisibleLevelData & Other) const
```

Результат определяет оператор == для левого операнда LevelName и правого операнда Other.LevelName.

AST · строки 2232–2232

```
2232 Возвращает LevelName == Other.LevelName
```

<a id="sym-722192"></a>

## FReplicationGraphCSVTracker::FVisibleLevelData::operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2233 · function

```
bool FReplicationGraphCSVTracker::FVisibleLevelData::operator ==(const FName & InLevelName) const
```

Результат определяет оператор == для левого операнда LevelName и правого операнда InLevelName.

AST · строки 2233–2233

```
2233 Возвращает LevelName == InLevelName
```

<a id="sym-722193"></a>

## FReplicationGraphCSVTracker::GetVisibleLevelsData

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2237 · function

```
const TArray<FReplicationGraphCSVTracker::FVisibleLevelData> & FReplicationGraphCSVTracker::GetVisibleLevelsData() const
```

Границы Ctags · строки 2237–2237

```
2237 Возвращает VisibleLevelConnectionTracker
```

<a id="sym-722194"></a>

## FReplicationGraphCSVTracker::FTrackedData::FTrackedData

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2243 · prototype

```
FReplicationGraphCSVTracker::FTrackedData::FTrackedData()
```

Явное объявление · строки 2243–2243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-722195"></a>

## FReplicationGraphCSVTracker::FTrackedData::FTrackedData

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2245 · function

```
FReplicationGraphCSVTracker::FTrackedData::FTrackedData(FString Suffix)
```

AST · строки 2245–2250

```
2247 Ветка препроцессора — #if REPGRAPH_CSV_TRACKER
2248   Записывает в StatName значение FName(*Suffix)
```

<a id="sym-722196"></a>

## FReplicationGraphCSVTracker::FTrackedData::Reset

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2263 · function

```
void FReplicationGraphCSVTracker::FTrackedData::Reset()
```

AST · строки 2263–2273

```
2265 Записывает в CPUTimeAccumulated значение 0.0
2266 Записывает в CleanCPUTimeAccumulated значение 0.0
2267 Записывает в RedundantRepCPUTimeAccumulated значение 0.0
2268 Записывает в BitsAccumulated значение 0
2269 Записывает в ChannelsOpened значение 0
2270 Записывает в NumReplications значение 0
2271 Записывает в CleanNumReplications значение 0
2272 Записывает в ForcedUpdates значение 0
```

<a id="sym-722197"></a>

## FReplicationGraphCSVTracker::PushStats

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2296 · function

```
void FReplicationGraphCSVTracker::PushStats(FCsvProfiler * Profiler,FTrackedData & Data)
```

AST · строки 2296–2311

```
2298 Объявляет — const float Bytes = (float)((Data.BitsAccumulated+7) >> 3);
2299 Объявляет — const float KBytes = Bytes / 1000.f;
2301 Вызывает Profiler->RecordCustomStat(Data.StatName, CSV_CATEGORY_INDEX(ReplicationGraphKBytes), KBytes, ECsvCustomStatOp::Set)
2302 Вызывает Profiler->RecordCustomStat(Data.StatName, CSV_CATEGORY_INDEX(ReplicationGraphMS), static_cast<float>(Data.CPUTimeAccumulated) * 1000.f, ECsvCustomStatOp::Set)
2303 Вызывает Profiler->RecordCustomStat(Data.StatName, CSV_CATEGORY_INDEX(ReplicationGraphChannelsOpened), static_cast<float>(Data.ChannelsOpened), ECsvCustomStatOp::Set)
2304 Вызывает Profiler->RecordCustomStat(Data.StatName, CSV_CATEGORY_INDEX(ReplicationGraphNumReps), static_cast<float>(Data.NumReplications), ECsvCustomStatOp::Set)
2305 Вызывает Profiler->RecordCustomStat(Data.StatName, CSV_CATEGORY_INDEX(ReplicationGraphForcedUpdates), static_cast<float>(Data.ForcedUpdates), ECsvCustomStatOp::Set)
2306 Вызывает Profiler->RecordCustomStat(Data.StatName, CSV_CATEGORY_INDEX(ReplicationGraphCleanMS), static_cast<float>(Data.CleanCPUTimeAccumulated) * 1000.f, ECsvCustomStatOp::Set)
2307 Вызывает Profiler->RecordCustomStat(Data.StatName, CSV_CATEGORY_INDEX(ReplicationGraphCleanNumReps), static_cast<float>(Data.CleanNumReplications), ECsvCustomStatOp::Set)
2308 Вызывает Profiler->RecordCustomStat(Data.StatName, CSV_CATEGORY_INDEX(ReplicationGraphRedundantMS), static_cast<float>(Data.RedundantRepCPUTimeAccumulated) * 1000.f, ECsvCustomStatOp::Set)
2310 Вызывает Data.Reset()
```

<a id="sym-722198"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2315 · prototype

```
ENUM_CLASS_FLAGS(FReplicationGraphCSVTracker::EActorFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-722199"></a>

## FActorConnectionPair::FActorConnectionPair

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2320 · function

```
FActorConnectionPair::FActorConnectionPair()
```

AST · строки 2320–2320

```
2320 Пустое тело функции.
```

<a id="sym-722200"></a>

## FActorConnectionPair::FActorConnectionPair

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2321 · prototype

```
FActorConnectionPair::FActorConnectionPair(AActor * InActor,UNetConnection * InConnection)
```

[Разбор связанной реализации](symbols-0722.md#sym-721588)

<a id="sym-722201"></a>

## GetTypeHash

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2326 · function

```
uint32 GetTypeHash(const FActorConnectionPair & Pair)
```

AST · строки 2326–2329

```
2328 Возвращает HashCombine(GetTypeHash(Pair.Actor), GetTypeHash(Pair.Connection))
```

<a id="sym-722202"></a>

## FActorConnectionPair::operator ==

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2331 · function

```
bool FActorConnectionPair::operator ==(const FActorConnectionPair & A) const
```

AST · строки 2331–2334

```
2333 Возвращает (A.Actor == Actor) && (A.Connection == Connection)
```

<a id="sym-722203"></a>

## FActorRepListStatCollector::FActorRepListStatCollector

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2346 · function

```
FActorRepListStatCollector::FActorRepListStatCollector()
```

AST · строки 2346–2346

```
2346 Пустое тело функции.
```

<a id="sym-722204"></a>

## FActorRepListStatCollector::VisitRepList

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2349 · prototype

```
UE_API void FActorRepListStatCollector::VisitRepList(const UReplicationGraphNode * NodeToVisit,const FActorRepListRefView & RepList)
```

[Разбор связанной реализации](symbols-0722.md#sym-721591)

Комментарий исходника

```
Collect stats on a single FActorRepList
```

<a id="sym-722205"></a>

## FActorRepListStatCollector::VisitStreamingLevelCollection

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2352 · prototype

```
UE_API void FActorRepListStatCollector::VisitStreamingLevelCollection(const UReplicationGraphNode * NodeToVisit,const struct FStreamingLevelActorListCollection & StreamingLevelList)
```

[Разбор связанной реализации](symbols-0722.md#sym-721592)

Комментарий исходника

```
Collect stats on a collection of FActorRepLists
```

<a id="sym-722206"></a>

## FActorRepListStatCollector::VisitExplicitStreamingLevelList

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2355 · prototype

```
UE_API void FActorRepListStatCollector::VisitExplicitStreamingLevelList(FName ListOwnerName,FName StreamLevelName,const FActorRepListRefView & RepList)
```

[Разбор связанной реализации](symbols-0722.md#sym-721593)

Комментарий исходника

```
Collect stats for FActorRepLists not held by a node
```

<a id="sym-722207"></a>

## FActorRepListStatCollector::FlagNodeVisited

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2358 · prototype

```
UE_API void FActorRepListStatCollector::FlagNodeVisited(const UReplicationGraphNode * NodeToVisit)
```

[Разбор связанной реализации](symbols-0722.md#sym-721590)

Комментарий исходника

```
Prevents the node from being visited twice in case it's shared multiple times
```

<a id="sym-722208"></a>

## FActorRepListStatCollector::PrintCollectedData

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2361 · prototype

```
UE_API void FActorRepListStatCollector::PrintCollectedData(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0722.md#sym-721547)

Комментарий исходника

```
Print the statistics previously collected
```

<a id="sym-722209"></a>

## FActorRepListStatCollector::WasNodeVisited

Plugins/Runtime/ReplicationGraph/Source/Public/ReplicationGraphTypes.h, строка 2365 · prototype

```
UE_API bool FActorRepListStatCollector::WasNodeVisited(const UReplicationGraphNode * NodeToVisit)
```

[Разбор связанной реализации](symbols-0722.md#sym-721589)

<a id="sym-722210"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/IrisTestMessageStreamOperators.cpp, строка 9 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,ENetFilterStatus Status)
```

Границы Ctags · строки 9–12

```
11 Возвращает Message << (Status == ENetFilterStatus::Disallow ? TEXT("ENetFilterStatus::Disallow") : TEXT("ENetFilterStatus::Allow"))
```

<a id="sym-722211"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/IrisTestMessageStreamOperators.h, строка 16 · prototype

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,ENetFilterStatus)
```

[Разбор связанной реализации](symbols-0723.md#sym-722210)

<a id="sym-722212"></a>

## UE::Net::FNetworkAutomationTestStatsSummary::FNetworkAutomationTestStatsSummary

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 16 · prototype

```
UE::Net::FNetworkAutomationTestStatsSummary::FNetworkAutomationTestStatsSummary()
```

[Разбор связанной реализации](symbols-0723.md#sym-722230)

<a id="sym-722213"></a>

## UE::Net::FNetworkAutomationTestStatsSummary::AddTestResult

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 18 · prototype

```
void UE::Net::FNetworkAutomationTestStatsSummary::AddTestResult(const TCHAR * TestName,const FNetworkAutomationTestStats & Stats)
```

[Разбор связанной реализации](symbols-0723.md#sym-722231)

<a id="sym-722214"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::FNetworkAutomationTestSuiteFixture

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 32 · function

```
UE::Net::FNetworkAutomationTestSuiteFixture::FNetworkAutomationTestSuiteFixture()
```

AST · строки 32–35

```
33 Инициализирует — : bSuppressWarningsFromSummary(false)
34 Пустое тело функции.
```

<a id="sym-722215"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::~FNetworkAutomationTestSuiteFixture

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 37 · function

```
UE::Net::FNetworkAutomationTestSuiteFixture::~FNetworkAutomationTestSuiteFixture()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-722216"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 41 · function

```
void UE::Net::FNetworkAutomationTestSuiteFixture::SetUp()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-722217"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 45 · function

```
void UE::Net::FNetworkAutomationTestSuiteFixture::TearDown()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-722218"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::PreSetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 49 · function

```
void UE::Net::FNetworkAutomationTestSuiteFixture::PreSetUp()
```

AST · строки 49–57

```
51 Если (FNetworkAutomationTestConfig::GetVerboseLogging())
53   Вызывает UE_LOGF(LogNetworkAutomationTest, Display, "Running TestCase %ls", GetName())
56 Записывает в Stats значение FNetworkAutomationTestStats()
```

<a id="sym-722219"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::RunTest

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 59 · function

```
void UE::Net::FNetworkAutomationTestSuiteFixture::RunTest()
```

AST · строки 59–66

```
61 Вызывает PreSetUp()
62 Вызывает SetUp()
63 Вызывает RunTestImpl()
64 Вызывает TearDown()
65 Вызывает PostTearDown()
```

<a id="sym-722220"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::PostTearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 68 · function

```
void UE::Net::FNetworkAutomationTestSuiteFixture::PostTearDown()
```

AST · строки 68–72

```
70 Вызывает NetworkAutomationTestStatsSummary.AddTestResult(GetName(), Stats)
71 Записывает в Stats значение FNetworkAutomationTestStats()
```

<a id="sym-722221"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::SetSuppressWarningsFromSummary

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 74 · function

```
void UE::Net::FNetworkAutomationTestSuiteFixture::SetSuppressWarningsFromSummary(bool bSuppress)
```

Выполняет присваивание bSuppressWarningsFromSummary из bSuppress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в bSuppressWarningsFromSummary значение bSuppress
```

<a id="sym-722222"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::AddTestFailure

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 79 · function

```
void UE::Net::FNetworkAutomationTestSuiteFixture::AddTestFailure()
```

AST · строки 79–82

```
81 Операция — ++Stats.FailureCount
```

<a id="sym-722223"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::AddTestWarning

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 84 · function

```
void UE::Net::FNetworkAutomationTestSuiteFixture::AddTestWarning()
```

AST · строки 84–87

```
86 Обновляет Stats.WarningCount операцией += с !bSuppressWarningsFromSummary
```

<a id="sym-722224"></a>

## UE::Net::FNetworkAutomationTestWrapper::FNetworkAutomationTestWrapper

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 91 · function

```
UE::Net::FNetworkAutomationTestWrapper::FNetworkAutomationTestWrapper(FNetworkAutomationTestSuiteFixture & InTestSuite,const TCHAR * Name)
```

AST · строки 91–95

```
92 Инициализирует — : FAutomationTestBase(Name, false /* bIsComplex */) , TestSuite(InTestSuite)
94 Пустое тело функции.
```

<a id="sym-722225"></a>

## UE::Net::FNetworkAutomationTestWrapper::GetTestFlags

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 97 · function

```
EAutomationTestFlags UE::Net::FNetworkAutomationTestWrapper::GetTestFlags() const
```

AST · строки 97–100

```
99 Возвращает EAutomationTestFlags::EngineFilter | EAutomationTestFlags::ClientContext | EAutomationTestFlags::ServerContext | EAutomationTestFlags::CommandletContext
```

<a id="sym-722226"></a>

## UE::Net::FNetworkAutomationTestWrapper::GetRequiredDeviceNum

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 102 · function

```
uint32 UE::Net::FNetworkAutomationTestWrapper::GetRequiredDeviceNum() const
```

AST · строки 102–105

```
104 Возвращает 1
```

<a id="sym-722227"></a>

## UE::Net::FNetworkAutomationTestWrapper::GetBeautifiedTestName

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 107 · function

```
FString UE::Net::FNetworkAutomationTestWrapper::GetBeautifiedTestName() const
```

AST · строки 107–110

```
109 Возвращает TestName
```

<a id="sym-722228"></a>

## UE::Net::FNetworkAutomationTestWrapper::GetTests

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 112 · function

```
void UE::Net::FNetworkAutomationTestWrapper::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 112–116

```
114 Вызывает OutBeautifiedNames.Add(TestName)
115 Вызывает OutTestCommands.Add(TestName)
```

<a id="sym-722229"></a>

## UE::Net::FNetworkAutomationTestWrapper::RunTest

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 118 · function

```
bool UE::Net::FNetworkAutomationTestWrapper::RunTest(const FString &)
```

AST · строки 118–122

```
120 Вызывает TestSuite.RunTest()
121 Возвращает true
```

<a id="sym-722230"></a>

## UE::Net::FNetworkAutomationTestStatsSummary::FNetworkAutomationTestStatsSummary

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 129 · function

```
UE::Net::FNetworkAutomationTestStatsSummary::FNetworkAutomationTestStatsSummary()
```

AST · строки 129–133

```
130 Инициализирует — : TestCount(0) , SuccessCount(0)
132 Пустое тело функции.
```

<a id="sym-722231"></a>

## UE::Net::FNetworkAutomationTestStatsSummary::AddTestResult

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 135 · function

```
void UE::Net::FNetworkAutomationTestStatsSummary::AddTestResult(const TCHAR * TestName,const FNetworkAutomationTestStats & Stats)
```

AST · строки 135–148

```
137 Операция — ++TestCount
138 Обновляет SuccessCount операцией += с (Stats.FailureCount == 0 ? 1U : 0U)
140 Если (Stats.FailureCount)
142   Вызывает TestsWithFailures.Add(TestName, Stats)
144 Иначе
144   Если (Stats.WarningCount)
146     Вызывает TestsWithWarnings.Add(TestName, Stats)
```

<a id="sym-722232"></a>

## UE::Net::PrintNetworkAutomationTestSummary

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.cpp, строка 150 · function

```
void UE::Net::PrintNetworkAutomationTestSummary()
```

AST · строки 150–173

```
152 Вызывает UE_LOGF(LogNetworkAutomationTest, Display, "\n-----------------------------\nNetworkAutomationTest Summary\n-----------------------------\nTests executed: %zu\nTests succeeded: %zu\nTests failed: %zu\nTests with warnings: %zu\n-----------------------------", NetworkAutomationTestStatsSummary.TestCount, NetworkAutomationTestStatsSummary.SuccessCount, SIZE_T(NetworkAutomationTestStatsSummary.TestsWithFailures.Num()), SIZE_T(NetworkAutomationTestStatsSummary.TestsWithWarnings.Num()))
154 Если (NetworkAutomationTestStatsSummary.TestsWithFailures.Num())
156   Цикл — for (auto It = NetworkAutomationTestStatsSummary.TestsWithFailures.CreateConstIterator(); It; ++It)
158     Объявляет — const TCHAR* Name = It.Key();
159     Объявляет — const FNetworkAutomationTestStats& Stats = It.Value();
160     Вызывает UE_LOGF(LogNetworkAutomationTest, Display, "Test %ls failed with %zu errors and %zu warnings", Name, Stats.FailureCount, Stats.WarningCount)
164 Если (NetworkAutomationTestStatsSummary.TestsWithWarnings.Num())
166   Цикл — for (auto It = NetworkAutomationTestStatsSummary.TestsWithWarnings.CreateConstIterator(); It; ++It)
168     Объявляет — const TCHAR* Name = It.Key();
169     Объявляет — const FNetworkAutomationTestStats& Stats = It.Value();
170     Вызывает UE_LOGF(LogNetworkAutomationTest, Display, "Test %ls had %zu warnings", Name, Stats.WarningCount)
```

<a id="sym-722233"></a>

## UE::Net::FNetworkAutomationTestConfig::SetVerboseLogging

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 24 · function

```
void UE::Net::FNetworkAutomationTestConfig::SetVerboseLogging(bool bVerbose)
```

Выполняет присваивание bVerboseLogging из bVerbose. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–24

```
24 Записывает в bVerboseLogging значение bVerbose
```

<a id="sym-722234"></a>

## UE::Net::FNetworkAutomationTestConfig::GetVerboseLogging

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 25 · function

```
bool UE::Net::FNetworkAutomationTestConfig::GetVerboseLogging()
```

AST · строки 25–25

```
25 Возвращает bVerboseLogging
```

<a id="sym-722235"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::~FNetworkAutomationTestSuiteFixture

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 34 · prototype

```
UE::Net::FNetworkAutomationTestSuiteFixture::~FNetworkAutomationTestSuiteFixture()
```

[Разбор связанной реализации](symbols-0723.md#sym-722215)

<a id="sym-722236"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::GetName

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 36 · prototype

```
const TCHAR * UE::Net::FNetworkAutomationTestSuiteFixture::GetName() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-722237"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::RunTest

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 38 · prototype

```
void UE::Net::FNetworkAutomationTestSuiteFixture::RunTest()
```

[Разбор связанной реализации](symbols-0723.md#sym-722219)

<a id="sym-722238"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::FNetworkAutomationTestSuiteFixture

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 41 · prototype

```
UE::Net::FNetworkAutomationTestSuiteFixture::FNetworkAutomationTestSuiteFixture()
```

[Разбор связанной реализации](symbols-0723.md#sym-722214)

<a id="sym-722239"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 44 · prototype

```
void UE::Net::FNetworkAutomationTestSuiteFixture::SetUp()
```

[Разбор связанной реализации](symbols-0723.md#sym-722216)

Комментарий исходника

```
Run just before test case
```

<a id="sym-722240"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 47 · prototype

```
void UE::Net::FNetworkAutomationTestSuiteFixture::TearDown()
```

[Разбор связанной реализации](symbols-0723.md#sym-722217)

Комментарий исходника

```
Run just after test case
```

<a id="sym-722241"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::RunTestImpl

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 49 · prototype

```
void UE::Net::FNetworkAutomationTestSuiteFixture::RunTestImpl()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-722242"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::SetSuppressWarningsFromSummary

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 52 · prototype

```
void UE::Net::FNetworkAutomationTestSuiteFixture::SetSuppressWarningsFromSummary(bool bSuppress)
```

[Разбор связанной реализации](symbols-0723.md#sym-722221)

Комментарий исходника

```
Stats
```

<a id="sym-722243"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::AddTestFailure

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 54 · prototype

```
void UE::Net::FNetworkAutomationTestSuiteFixture::AddTestFailure()
```

[Разбор связанной реализации](symbols-0723.md#sym-722222)

<a id="sym-722244"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::AddTestWarning

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 55 · prototype

```
void UE::Net::FNetworkAutomationTestSuiteFixture::AddTestWarning()
```

[Разбор связанной реализации](symbols-0723.md#sym-722223)

<a id="sym-722245"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::PreSetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 58 · prototype

```
void UE::Net::FNetworkAutomationTestSuiteFixture::PreSetUp()
```

[Разбор связанной реализации](symbols-0723.md#sym-722218)

<a id="sym-722246"></a>

## UE::Net::FNetworkAutomationTestSuiteFixture::PostTearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 59 · prototype

```
void UE::Net::FNetworkAutomationTestSuiteFixture::PostTearDown()
```

[Разбор связанной реализации](symbols-0723.md#sym-722220)

<a id="sym-722247"></a>

## UE::Net::FNetworkAutomationTestWrapper::FNetworkAutomationTestWrapper

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 73 · prototype

```
UE::Net::FNetworkAutomationTestWrapper::FNetworkAutomationTestWrapper(FNetworkAutomationTestSuiteFixture & TestSuite,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0723.md#sym-722224)

<a id="sym-722248"></a>

## UE::Net::FNetworkAutomationTestWrapper::GetTestFlags

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 76 · prototype

```
EAutomationTestFlags UE::Net::FNetworkAutomationTestWrapper::GetTestFlags() const
```

[Разбор связанной реализации](symbols-0723.md#sym-722225)

<a id="sym-722249"></a>

## UE::Net::FNetworkAutomationTestWrapper::GetRequiredDeviceNum

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 77 · prototype

```
uint32 UE::Net::FNetworkAutomationTestWrapper::GetRequiredDeviceNum() const
```

[Разбор связанной реализации](symbols-0723.md#sym-722226)

<a id="sym-722250"></a>

## UE::Net::FNetworkAutomationTestWrapper::GetBeautifiedTestName

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 79 · prototype

```
FString UE::Net::FNetworkAutomationTestWrapper::GetBeautifiedTestName() const
```

[Разбор связанной реализации](symbols-0723.md#sym-722227)

<a id="sym-722251"></a>

## UE::Net::FNetworkAutomationTestWrapper::GetTests

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 81 · prototype

```
void UE::Net::FNetworkAutomationTestWrapper::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

[Разбор связанной реализации](symbols-0723.md#sym-722228)

<a id="sym-722252"></a>

## UE::Net::FNetworkAutomationTestWrapper::RunTest

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 82 · prototype

```
bool UE::Net::FNetworkAutomationTestWrapper::RunTest(const FString &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722229)

<a id="sym-722253"></a>

## UE::Net::TCatchFixtureWrapper::TCatchFixtureWrapper

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 101 · function

```
UE::Net::TCatchFixtureWrapper::TCatchFixtureWrapper()
```

AST · строки 101–105

```
101 Инициализирует — : Fixture()
103 Вызывает this->PreSetUp()
104 Вызывает Fixture::SetUp()
```

<a id="sym-722254"></a>

## UE::Net::TCatchFixtureWrapper::~TCatchFixtureWrapper

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 107 · function

```
UE::Net::TCatchFixtureWrapper::~TCatchFixtureWrapper()
```

AST · строки 107–111

```
109 Вызывает Fixture::TearDown()
110 Вызывает this->PostTearDown()
```

<a id="sym-722255"></a>

## UE::Net::TCatchFixtureWrapper::GetName

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 113 · function

```
const TCHAR * UE::Net::TCatchFixtureWrapper::GetName() const
```

AST · строки 113–113

```
113 Возвращает Name
```

<a id="sym-722256"></a>

## UE::Net::TCatchFixtureWrapper::RunTestImpl

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTest.h, строка 114 · function

```
void UE::Net::TCatchFixtureWrapper::RunTestImpl()
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-722257"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogNetworkAutomationTest)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-722258"></a>

## UE::Net::__anon6a1e3c510102

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.cpp, строка 18 · function

```
UE::Net::__anon6a1e3c510102(const FEnsureHandlerArgs& Args)
```

Лямбда AST · строки 18–21

```
17 Захват лямбды — []
19 Вызывает UE_LOGF(LogNetworkAutomationTest, Display, "Ensure condition failed: %s\n%ls\n", Args.Expression, Args.Message)
20 Возвращает true
```

<a id="sym-722259"></a>

## UE::Net::FTestEnsureScope::FTestEnsureScope

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.cpp, строка 15 · function

```
UE::Net::FTestEnsureScope::FTestEnsureScope()
```

AST · строки 15–26

```
16 Инициализирует — : FEnsureScope( [](const FEnsureHandlerArgs& Args) { UE_LOGF(LogNetworkAutomationTest, Display, "Ensure condition failed: %s\n%ls\n", Args.Expression, Args.Message); return true; } ) , bIgnoreDebugger(GIgnoreDebugger)
25 Записывает в GIgnoreDebugger значение true
```

<a id="sym-722260"></a>

## UE::Net::FTestEnsureScope::~FTestEnsureScope

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.cpp, строка 28 · function

```
UE::Net::FTestEnsureScope::~FTestEnsureScope()
```

Выполняет присваивание GIgnoreDebugger из bIgnoreDebugger. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в GIgnoreDebugger значение bIgnoreDebugger
```

<a id="sym-722261"></a>

## UE::Net::FTestResult::FTestResult

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.cpp, строка 33 · function

```
UE::Net::FTestResult::FTestResult()
```

AST · строки 33–36

```
34 Инициализирует — : TestResult(ETestResult_Success)
35 Пустое тело функции.
```

<a id="sym-722262"></a>

## UE::Net::FTestResultSuccess::FTestResultSuccess

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.cpp, строка 41 · function

```
UE::Net::FTestResultSuccess::FTestResultSuccess()
```

Выполняет присваивание TestResult из ETestResult_Success. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в TestResult значение ETestResult_Success
```

<a id="sym-722263"></a>

## UE::Net::FTestResultFailure::FTestResultFailure

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.cpp, строка 47 · function

```
UE::Net::FTestResultFailure::FTestResultFailure()
```

Выполняет присваивание TestResult из ETestResult_FatalError. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в TestResult значение ETestResult_FatalError
```

<a id="sym-722264"></a>

## UE::Net::CreateTestSuccess

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.cpp, строка 52 · function

```
FTestResult UE::Net::CreateTestSuccess()
```

Возвращает результат FTestResultSuccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FTestResultSuccess()
```

<a id="sym-722265"></a>

## UE::Net::CreateTestFailure

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.cpp, строка 58 · function

```
FTestResult UE::Net::CreateTestFailure()
```

Возвращает результат FTestResultFailure без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FTestResultFailure()
```

<a id="sym-722266"></a>

## UE::Net::FTestMessageLog::FTestMessageLog

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.cpp, строка 63 · function

```
UE::Net::FTestMessageLog::FTestMessageLog(FNetworkAutomationTestSuiteFixture & InTest,ELogVerbosity::Type InLogVerbosity)
```

AST · строки 63–67

```
64 Инициализирует — : Test(InTest) , LogVerbosity(InLogVerbosity)
66 Пустое тело функции.
```

<a id="sym-722267"></a>

## UE::Net::FTestMessageLog::~FTestMessageLog

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.cpp, строка 71 · function

```
UE::Net::FTestMessageLog::~FTestMessageLog()
```

AST · строки 71–100

```
74 Выбор ветви — switch (LogVerbosity)
76   Ветка ELogVerbosity::Fatal
77     Вызывает UE_TEST_MESSAGE_LOG_(Fatal)
78     Выходит из ближайшего цикла или switch — break;
79   Ветка ELogVerbosity::Error
80     Вызывает UE_TEST_MESSAGE_LOG_(Error)
81     Выходит из ближайшего цикла или switch — break;
82   Ветка ELogVerbosity::Warning
83     Вызывает UE_TEST_MESSAGE_LOG_(Warning)
84     Выходит из ближайшего цикла или switch — break;
85   Ветка ELogVerbosity::Display
86     Вызывает UE_TEST_MESSAGE_LOG_(Display)
87     Выходит из ближайшего цикла или switch — break;
88   Ветка ELogVerbosity::Log
89     Вызывает UE_TEST_MESSAGE_LOG_(Log)
90     Выходит из ближайшего цикла или switch — break;
91   Ветка ELogVerbosity::Verbose
92     Вызывает UE_TEST_MESSAGE_LOG_(Verbose)
93     Выходит из ближайшего цикла или switch — break;
94   Ветка ELogVerbosity::VeryVerbose
95     Вызывает UE_TEST_MESSAGE_LOG_(VeryVerbose)
96     Выходит из ближайшего цикла или switch — break;
97   Ветка default
98     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-722268"></a>

## UE::Net::FTestMessageLog::operator =

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.cpp, строка 105 · function

```
void UE::Net::FTestMessageLog::operator =(const FTestMessage & InMessage)
```

AST · строки 105–108

```
107 Операция — Message << InMessage
```

<a id="sym-722269"></a>

## UE::Net::FTestEnsureScope::FTestEnsureScope

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.h, строка 24 · prototype

```
UE::Net::FTestEnsureScope::FTestEnsureScope()
```

[Разбор связанной реализации](symbols-0723.md#sym-722259)

<a id="sym-722270"></a>

## UE::Net::FTestEnsureScope::~FTestEnsureScope

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.h, строка 25 · prototype

```
UE::Net::FTestEnsureScope::~FTestEnsureScope()
```

[Разбор связанной реализации](symbols-0723.md#sym-722260)

<a id="sym-722271"></a>

## UE::Net::FTestResult::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.h, строка 41 · function

```
FTestResult & UE::Net::FTestResult::operator <<(T Value)
```

Границы Ctags · строки 41–41

```
41 Операция — Message << Value
41 Возвращает *this
```

<a id="sym-722272"></a>

## UE::Net::FTestResult::operator bool

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.h, строка 43 · function

```
UE::Net::FTestResult::operator bool() const
```

Результат определяет оператор == для левого операнда TestResult и правого операнда ETestResult_Success.

Границы Ctags · строки 43–43

```
43 Возвращает TestResult == ETestResult_Success
```

<a id="sym-722273"></a>

## UE::Net::FTestResult::operator !

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.h, строка 44 · function

```
bool UE::Net::FTestResult::operator !() const
```

Результат определяет оператор != для левого операнда TestResult и правого операнда ETestResult_Success.

AST · строки 44–44

```
44 Возвращает TestResult != ETestResult_Success
```

<a id="sym-722274"></a>

## UE::Net::FTestResult::GetMessage

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.h, строка 46 · function

```
FTestMessage & UE::Net::FTestResult::GetMessage()
```

Границы Ctags · строки 46–46

```
46 Возвращает Message
```

<a id="sym-722275"></a>

## UE::Net::FTestResult::FTestResult

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.h, строка 49 · prototype

```
UE::Net::FTestResult::FTestResult()
```

[Разбор связанной реализации](symbols-0723.md#sym-722261)

<a id="sym-722276"></a>

## UE::Net::FTestMessageLog::FTestMessageLog

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.h, строка 58 · prototype

```
UE::Net::FTestMessageLog::FTestMessageLog(FNetworkAutomationTestSuiteFixture & Test,ELogVerbosity::Type LogVerbosity)
```

[Разбор связанной реализации](symbols-0723.md#sym-722266)

<a id="sym-722277"></a>

## UE::Net::FTestMessageLog::FTestMessageLog

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.h, строка 61 · function

```
UE::Net::FTestMessageLog::FTestMessageLog(FNetworkAutomationTestSuiteFixture & InTest,ELogVerbosity::Type InLogVerbosity,const T & InMessage)
```

AST · строки 61–66

```
62 Инициализирует — : Test(InTest) , LogVerbosity(InLogVerbosity)
65 Операция — Message << InMessage
```

<a id="sym-722278"></a>

## UE::Net::FTestMessageLog::~FTestMessageLog

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.h, строка 68 · prototype

```
UE::Net::FTestMessageLog::~FTestMessageLog()
```

[Разбор связанной реализации](symbols-0723.md#sym-722267)

<a id="sym-722279"></a>

## UE::Net::FTestMessageLog::operator =

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.h, строка 70 · prototype

```
void UE::Net::FTestMessageLog::operator =(const FTestMessage &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722268)

<a id="sym-722280"></a>

## UE::Net::CreateTestSuccess

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.h, строка 78 · prototype

```
FTestResult UE::Net::CreateTestSuccess()
```

[Разбор связанной реализации](symbols-0723.md#sym-722264)

<a id="sym-722281"></a>

## UE::Net::CreateTestFailure

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.h, строка 79 · prototype

```
FTestResult UE::Net::CreateTestFailure()
```

[Разбор связанной реализации](symbols-0723.md#sym-722265)

<a id="sym-722282"></a>

## UE::Net::BooleanTestResult

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/NetworkAutomationTestMacros.h, строка 82 · function

```
FTestResult UE::Net::BooleanTestResult(bool Value,bool ExpectedValue,const char * ValueText)
```

AST · строки 82–92

```
84 Если (Value == ExpectedValue)
86   Возвращает CreateTestSuccess()
88 Иначе
90   Возвращает CreateTestFailure() << ValueText << TEXT(" is ") << (Value ? TEXT("true") : TEXT("false")) << TEXT(". Expected ") << (ExpectedValue ? TEXT("true. ") : TEXT("false. "))
```

<a id="sym-722283"></a>

## FReplicationSystemTestPlugin::StartupModule

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin.cpp, строка 12 · prototype

```
void FReplicationSystemTestPlugin::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-722284"></a>

## FReplicationSystemTestPlugin::ShutdownModule

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin.cpp, строка 13 · prototype

```
void FReplicationSystemTestPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0723.md#sym-722286)

<a id="sym-722285"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin.cpp, строка 16 · function

```
IMPLEMENT_MODULE(FReplicationSystemTestPlugin,ReplicationSystemTestPlugin)
```

Границы Ctags · строки 16–21

```
20 Вызывает UE::Net::FNetObjectFactoryRegistry::RegisterFactory(UReplicatedTestObjectFactory::StaticClass(), UReplicatedTestObjectFactory::GetFactoryName())
```

<a id="sym-722286"></a>

## FReplicationSystemTestPlugin::ShutdownModule

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin.cpp, строка 23 · function

```
void FReplicationSystemTestPlugin::ShutdownModule()
```

AST · строки 23–29

```
28 Вызывает UE::Net::FNetObjectFactoryRegistry::UnregisterFactory(UReplicatedTestObjectFactory::GetFactoryName())
```

<a id="sym-722287"></a>

## FUserSuppliedArchiveFileHandle::FUserSuppliedArchiveFileHandle

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 17 · function

```
FUserSuppliedArchiveFileHandle::FUserSuppliedArchiveFileHandle(FArchive * InArchive)
```

AST · строки 17–19

```
18 Инициализирует — : Archive(InArchive)
19 Пустое тело функции.
```

<a id="sym-722288"></a>

## FUserSuppliedArchiveFileHandle::Tell

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 21 · function

```
int64 FUserSuppliedArchiveFileHandle::Tell()
```

AST · строки 21–24

```
23 Возвращает Position
```

<a id="sym-722289"></a>

## FUserSuppliedArchiveFileHandle::Seek

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 26 · function

```
bool FUserSuppliedArchiveFileHandle::Seek(int64 NewPosition)
```

AST · строки 26–30

```
28 Записывает в Position значение NewPosition
29 Возвращает true
```

<a id="sym-722290"></a>

## FUserSuppliedArchiveFileHandle::SeekFromEnd

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 32 · function

```
bool FUserSuppliedArchiveFileHandle::SeekFromEnd(int64 NewPositionRelativeToEnd=0)
```

AST · строки 32–36

```
34 Записывает в Position значение Archive->TotalSize() + NewPositionRelativeToEnd
35 Возвращает true
```

<a id="sym-722291"></a>

## FUserSuppliedArchiveFileHandle::Read

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 38 · function

```
bool FUserSuppliedArchiveFileHandle::Read(uint8 * Destination,int64 BytesToRead)
```

AST · строки 38–48

```
40 Вызывает Archive->Seek(Position)
41 Вызывает Archive->Serialize(Destination, BytesToRead)
42 Если (!Archive->IsError())
44   Обновляет Position операцией += с BytesToRead
45   Возвращает true
47 Возвращает false
```

<a id="sym-722292"></a>

## FUserSuppliedArchiveFileHandle::ReadAt

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 50 · function

```
bool FUserSuppliedArchiveFileHandle::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST · строки 50–56

```
53 Вызывает Archive->Seek(Offset)
54 Вызывает Archive->Serialize(Destination, BytesToRead)
55 Возвращает !Archive->IsError()
```

<a id="sym-722293"></a>

## FUserSuppliedArchiveFileHandle::Write

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 58 · function

```
bool FUserSuppliedArchiveFileHandle::Write(const uint8 * Source,int64 BytesToWrite)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-722294"></a>

## FUserSuppliedArchiveFileHandle::Flush

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 59 · function

```
bool FUserSuppliedArchiveFileHandle::Flush(const bool bFullFlush=false)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-722295"></a>

## FUserSuppliedArchiveFileHandle::Truncate

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 60 · function

```
bool FUserSuppliedArchiveFileHandle::Truncate(int64 NewSize)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-722296"></a>

## FUserSuppliedArchiveFileHandle::Size

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 62 · function

```
int64 FUserSuppliedArchiveFileHandle::Size()
```

Возвращает результат Archive->TotalSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает Archive->TotalSize()
```

<a id="sym-722297"></a>

## FUserSuppliedArchivePlatformFile::AddArchive

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 73 · function

```
void FUserSuppliedArchivePlatformFile::AddArchive(const TCHAR * Filename,FArchive * Archive)
```

AST · строки 73–76

```
75 Вызывает Archives.Add(NormalizePath(Filename), Archive)
```

<a id="sym-722298"></a>

## FUserSuppliedArchivePlatformFile::FileExists

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 78 · function

```
bool FUserSuppliedArchivePlatformFile::FileExists(const TCHAR * Filename)
```

AST · строки 78–85

```
80 Если (Archives.Contains(NormalizePath(Filename)))
82   Возвращает true
84 Возвращает LowerLevel ? LowerLevel->FileExists(Filename) : false
```

<a id="sym-722299"></a>

## FUserSuppliedArchivePlatformFile::FileSize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 87 · function

```
int64 FUserSuppliedArchivePlatformFile::FileSize(const TCHAR * Filename)
```

AST · строки 87–95

```
89 Объявляет — FArchive** Archive = Archives.Find(NormalizePath(Filename));
90 Если (Archive)
92   Возвращает (*Archive)->TotalSize()
94 Возвращает LowerLevel ? LowerLevel->FileSize(Filename) : -1LL
```

<a id="sym-722300"></a>

## FUserSuppliedArchivePlatformFile::DeleteFile

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 97 · function

```
bool FUserSuppliedArchivePlatformFile::DeleteFile(const TCHAR * Filename)
```

AST · строки 97–104

```
99 Если (Archives.Contains(NormalizePath(Filename)))
101   Возвращает false
103 Возвращает LowerLevel ? LowerLevel->DeleteFile(Filename) : false
```

<a id="sym-722301"></a>

## FUserSuppliedArchivePlatformFile::IsReadOnly

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 106 · function

```
bool FUserSuppliedArchivePlatformFile::IsReadOnly(const TCHAR * Filename)
```

AST · строки 106–113

```
108 Если (Archives.Contains(NormalizePath(Filename)))
110   Возвращает true
112 Возвращает LowerLevel ? LowerLevel->IsReadOnly(Filename) : false
```

<a id="sym-722302"></a>

## FUserSuppliedArchivePlatformFile::SetReadOnly

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 115 · function

```
bool FUserSuppliedArchivePlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

AST · строки 115–122

```
117 Если (Archives.Contains(NormalizePath(Filename)))
119   Возвращает false
121 Возвращает LowerLevel ? LowerLevel->SetReadOnly(Filename, bNewReadOnlyValue) : false
```

<a id="sym-722303"></a>

## FUserSuppliedArchivePlatformFile::GetTimeStamp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 124 · function

```
FDateTime FUserSuppliedArchivePlatformFile::GetTimeStamp(const TCHAR * Filename)
```

AST · строки 124–131

```
126 Если (Archives.Contains(NormalizePath(Filename)))
128   Возвращает FDateTime::Now()
130 Возвращает LowerLevel ? LowerLevel->GetTimeStamp(Filename) : FDateTime::MinValue()
```

<a id="sym-722304"></a>

## FUserSuppliedArchivePlatformFile::SetTimeStamp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 133 · function

```
void FUserSuppliedArchivePlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

AST · строки 133–139

```
135 Если (!Archives.Contains(NormalizePath(Filename)) && LowerLevel)
137   Вызывает LowerLevel->SetTimeStamp(Filename, DateTime)
```

<a id="sym-722305"></a>

## FUserSuppliedArchivePlatformFile::GetAccessTimeStamp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 141 · function

```
FDateTime FUserSuppliedArchivePlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

AST · строки 141–148

```
143 Если (Archives.Contains(NormalizePath(Filename)))
145   Возвращает FDateTime::Now()
147 Возвращает LowerLevel ? LowerLevel->GetAccessTimeStamp(Filename) : FDateTime::MinValue()
```

<a id="sym-722306"></a>

## FUserSuppliedArchivePlatformFile::GetFilenameOnDisk

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 150 · function

```
FString FUserSuppliedArchivePlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

AST · строки 150–157

```
152 Если (Archives.Contains(NormalizePath(Filename)))
154   Возвращает FString(Filename)
156 Возвращает LowerLevel ? LowerLevel->GetFilenameOnDisk(Filename) : FString(TEXT(""))
```

<a id="sym-722307"></a>

## FUserSuppliedArchivePlatformFile::OpenRead

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 159 · function

```
IFileHandle * FUserSuppliedArchivePlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 159–167

```
161 Объявляет — FArchive** Archive = Archives.Find(NormalizePath(Filename));
162 Если (Archive)
164   Возвращает new FUserSuppliedArchiveFileHandle(*Archive)
166 Возвращает LowerLevel ? LowerLevel->OpenRead(Filename, bAllowWrite) : nullptr
```

<a id="sym-722308"></a>

## FUserSuppliedArchivePlatformFile::GetStatData

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/ReplicationSystemTestPlugin/HAL/UserSuppliedArchivePlatformFile.cpp, строка 169 · function

```
FFileStatData FUserSuppliedArchivePlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

AST · строки 169–191

```
171 Объявляет — FArchive** Archive = Archives.Find(NormalizePath(FilenameOrDirectory));
172 Если (Archive)
174   Объявляет — const FDateTime Now = FDateTime::Now();
175   Возвращает FFileStatData( Now, // CreationTime Now, // AccessTime Now, // ModificationTime (*Archive)->TotalSize(), /*bIsDirectory=*/false, /*bIsReadOnly=*/true )
184 Если (LowerLevel)
186   Возвращает LowerLevel->GetStatData(FilenameOrDirectory)
188 Объявляет — FFileStatData Data;
189 Записывает в Data.bIsValid значение false
190 Возвращает Data
```

<a id="sym-722309"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.cpp, строка 13 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FNetHandle & NetHandle)
```

Границы Ctags · строки 13–18

```
15 Объявляет — TStringBuilder<64> StringBuilder;
16 Операция — StringBuilder << NetHandle
17 Возвращает Message << StringBuilder
```

<a id="sym-722310"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.cpp, строка 20 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FNetRefHandle & NetRefHandle)
```

Границы Ctags · строки 20–25

```
22 Объявляет — TStringBuilder<64> StringBuilder;
23 Операция — StringBuilder << NetRefHandle
24 Возвращает Message << StringBuilder
```

<a id="sym-722311"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.cpp, строка 27 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FNetToken & NetToken)
```

Границы Ctags · строки 27–30

```
29 Возвращает Message << NetToken.ToString()
```

<a id="sym-722312"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.cpp, строка 32 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FRemoteServerId & RemoteServerId)
```

Границы Ctags · строки 32–35

```
34 Возвращает Message << RemoteServerId.ToString()
```

<a id="sym-722313"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.cpp, строка 37 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FRemoteObjectId & RemoteObjectId)
```

Границы Ctags · строки 37–40

```
39 Возвращает Message << RemoteObjectId.ToString()
```

<a id="sym-722314"></a>

## UE::Net::FTestMessage::C_Str

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 27 · function

```
const TCHAR * UE::Net::FTestMessage::C_Str() const
```

AST · строки 27–27

```
27 Возвращает *String
```

<a id="sym-722315"></a>

## UE::Net::FTestMessage::operator *

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 28 · function

```
const TCHAR * UE::Net::FTestMessage::operator *() const
```

AST · строки 28–28

```
28 Возвращает *String
```

<a id="sym-722316"></a>

## UE::Net::FTestMessage::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 30 · function

```
FTestMessage & UE::Net::FTestMessage::operator <<(const FString & InString)
```

Границы Ctags · строки 30–30

```
30 Вызывает String.Append(InString)
30 Возвращает *this
```

<a id="sym-722317"></a>

## UE::Net::FTestMessage::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 31 · function

```
FTestMessage & UE::Net::FTestMessage::operator <<(const TCHAR * InString)
```

Границы Ctags · строки 31–31

```
31 Вызывает String.Append(InString)
31 Возвращает *this
```

<a id="sym-722318"></a>

## UE::Net::FTestMessage::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 32 · function

```
FTestMessage & UE::Net::FTestMessage::operator <<(TCHAR Char)
```

Границы Ctags · строки 32–32

```
32 Вызывает String.AppendChar(Char)
32 Возвращает *this
```

<a id="sym-722319"></a>

## UE::Net::FTestMessage::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 33 · function

```
FTestMessage & UE::Net::FTestMessage::operator <<(FStringBuilderBase & StringBuilder)
```

Границы Ctags · строки 33–33

```
33 Вызывает String.Append(StringBuilder)
33 Возвращает *this
```

<a id="sym-722320"></a>

## UE::Net::FTestMessage::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 35 · function

```
FTestMessage & UE::Net::FTestMessage::operator <<(const FTestMessage & Message)
```

Границы Ctags · строки 35–35

```
35 Вызывает String.Append(Message.String)
35 Возвращает *this
```

<a id="sym-722321"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 41 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,int Value)
```

Границы Ctags · строки 41–44

```
43 Возвращает Message << FString::FromInt(Value)
```

<a id="sym-722322"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 46 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,unsigned Value)
```

Границы Ctags · строки 46–49

```
48 Возвращает Message << TStringBuilder<32>().Appendf(TEXT("%u"), Value)
```

<a id="sym-722323"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 51 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,int8 Value)
```

Границы Ctags · строки 51–54

```
53 Возвращает Message << FString::FromInt(Value)
```

<a id="sym-722324"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 56 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,int16 Value)
```

Границы Ctags · строки 56–59

```
58 Возвращает Message << FString::FromInt(Value)
```

<a id="sym-722325"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 61 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,int64 Value)
```

Границы Ctags с фрагментами · строки 61–64

```
63 Возвращает Message << TStringBuilder<32>().Appendf(TEXT("%" INT64_FMT), Value).ToString()
```

<a id="sym-722326"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 66 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,uint8 Value)
```

Границы Ctags · строки 66–69

```
68 Возвращает Message << FString::FromInt(int(Value))
```

<a id="sym-722327"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 71 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,uint16 Value)
```

Границы Ctags · строки 71–74

```
73 Возвращает Message << FString::FromInt(int(Value))
```

<a id="sym-722328"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 76 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,uint64 Value)
```

Границы Ctags с фрагментами · строки 76–79

```
78 Возвращает Message << TStringBuilder<32>().Appendf(TEXT("%" UINT64_FMT), Value).ToString()
```

<a id="sym-722329"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 81 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const void * Value)
```

Границы Ctags с фрагментами · строки 81–84

```
83 Возвращает Message << TStringBuilder<32>().Appendf(TEXT("0x%" UPTRINT_X_FMT), UPTRINT(Value)).ToString()
```

<a id="sym-722330"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 88 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,T Value)
```

Границы Ctags с фрагментами · строки 88–91

```
90 Возвращает Message << TStringBuilder<32>().Appendf(TEXT("0x%" UPTRINT_X_FMT), UPTRINT(Value)).ToString()
```

<a id="sym-722331"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 95 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,T Value)
```

Границы Ctags с фрагментами · строки 95–98

```
97 Возвращает Message << TStringBuilder<32>().Appendf(TEXT("%" SSIZE_T_FMT), SSIZE_T(Value)).ToString()
```

<a id="sym-722332"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 100 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,float Value)
```

Границы Ctags · строки 100–103

```
102 Возвращает Message << TStringBuilder<384>().Appendf(TEXT("%f"), Value).ToString()
```

<a id="sym-722333"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 105 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,double Value)
```

Границы Ctags · строки 105–108

```
107 Возвращает Message << TStringBuilder<384>().Appendf(TEXT("%lf"), Value).ToString()
```

<a id="sym-722334"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 110 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,char Char)
```

Границы Ctags · строки 110–113

```
112 Возвращает Message << CharCast<TCHAR>(Char)
```

<a id="sym-722335"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 115 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,bool Value)
```

Границы Ctags · строки 115–118

```
117 Возвращает Message << (Value ? TEXT("true") : TEXT("false"))
```

<a id="sym-722336"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 120 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,TYPE_OF_NULLPTR)
```

Границы Ctags · строки 120–123

```
122 Возвращает Message << TEXT("nullptr")
```

<a id="sym-722337"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 125 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const char * String)
```

Границы Ctags · строки 125–128

```
127 Возвращает Message << TStringBuilder<256>().Appendf(TEXT("%hs"), (String ? String : "(nullptr)"))
```

<a id="sym-722338"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 130 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FName & Name)
```

Границы Ctags · строки 130–133

```
132 Возвращает Message << Name.ToString()
```

<a id="sym-722339"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 135 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FVector & Vector)
```

Границы Ctags · строки 135–138

```
137 Возвращает Message << Vector.ToString()
```

<a id="sym-722340"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 140 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FVector3f & Vector)
```

Границы Ctags · строки 140–143

```
142 Возвращает Message << Vector.ToString()
```

<a id="sym-722341"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 145 · prototype

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FNetHandle & NetHandle)
```

[Разбор связанной реализации](symbols-0723.md#sym-722309)

<a id="sym-722342"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 147 · prototype

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FNetRefHandle & NetRefHandle)
```

[Разбор связанной реализации](symbols-0723.md#sym-722310)

<a id="sym-722343"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 149 · prototype

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FNetToken & NetToken)
```

[Разбор связанной реализации](symbols-0723.md#sym-722311)

<a id="sym-722344"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 151 · prototype

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FRemoteServerId & RemoteServerId)
```

[Разбор связанной реализации](symbols-0723.md#sym-722312)

<a id="sym-722345"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 153 · prototype

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FRemoteObjectId & RemoteObjectId)
```

[Разбор связанной реализации](symbols-0723.md#sym-722313)

<a id="sym-722346"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 156 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,SIZE_T Value)
```

Границы Ctags с фрагментами · строки 156–159

```
158 Возвращает Message << TStringBuilder<32>().Appendf(TEXT("%" SIZE_T_FMT), Value).ToString()
```

<a id="sym-722347"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/TestMessage.h, строка 163 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const TObjectPtr<T> & ObjectPtr)
```

Границы Ctags · строки 163–166

```
165 Возвращает Message << TStringBuilder<512>().Appendf(TEXT("%s (%p)"), ToCStr(ObjectPtr.GetName()), ObjectPtr.Get())
```

<a id="sym-722348"></a>

## UE::Net::Private::FTestDynamicConfigFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 19 · function

```
void UE::Net::Private::FTestDynamicConfigFixture::SetUp()
```

AST · строки 19–24

```
21 Вызывает FReplicationSystemTestFixture::SetUp()
23 Вызывает FIrisDynamicConfig::OnIrisDynamicConfigChange().AddRaw(this, &FTestDynamicConfigFixture::OnDynamicConfigChange)
```

<a id="sym-722349"></a>

## UE::Net::Private::FTestDynamicConfigFixture::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 26 · function

```
void UE::Net::Private::FTestDynamicConfigFixture::TearDown()
```

AST · строки 26–33

```
28 Вызывает FIrisDynamicConfig::OnIrisDynamicConfigChange().RemoveAll(this)
30 Вызывает FReplicationSystemTestFixture::TearDown()
32 Вызывает OnDynamicConfigChangeModifiedSections.Reset()
```

<a id="sym-722350"></a>

## UE::Net::Private::FTestDynamicConfigFixture::OnDynamicConfigChange

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 36 · function

```
void UE::Net::Private::FTestDynamicConfigFixture::OnDynamicConfigChange(const TSet<FString> & ModifiedSections)
```

AST · строки 36–40

```
38 Операция — ++DynamicConfigChangeCounter
39 Записывает в OnDynamicConfigChangeModifiedSections значение ModifiedSections
```

<a id="sym-722351"></a>

## UE::Net::Private::FTestDynamicConfigFixture::GetModifiedSections

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 42 · function

```
const TSet<FString> & UE::Net::Private::FTestDynamicConfigFixture::GetModifiedSections() const
```

Границы Ctags · строки 42–45

```
44 Возвращает OnDynamicConfigChangeModifiedSections
```

<a id="sym-722352"></a>

## UE::Net::Private::FTestDynamicConfigFixture::GetAndClearModifiedSections

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 47 · function

```
TSet<FString> UE::Net::Private::FTestDynamicConfigFixture::GetAndClearModifiedSections()
```

AST · строки 47–52

```
49 Объявляет — TSet<FString> ModifiedSections = MoveTemp(OnDynamicConfigChangeModifiedSections);
50 Записывает в OnDynamicConfigChangeModifiedSections значение TSet<FString>()
51 Возвращает ModifiedSections
```

<a id="sym-722353"></a>

## UE::Net::Private::FTestDynamicConfigFixture::GetDynamicConfigChangeCounter

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 54 · function

```
unsigned UE::Net::Private::FTestDynamicConfigFixture::GetDynamicConfigChangeCounter() const
```

AST · строки 54–57

```
56 Возвращает DynamicConfigChangeCounter
```

<a id="sym-722354"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 65 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConfigFixture,CanRegisterDynamicConfigBuffer)
```

AST · строки 65–73

```
67 Объявляет — FScopedIrisDynamicConfig ScopedConfig;
68 Вызывает ScopedConfig.RegisterDynamicConfigBuffer(FName("TestDynamicConfig"), "TestDynamicConfig/Iris/Iris.ini", UTF8TEXTVIEW("[SectionName]"))
70 Объявляет — const TSet<FString>& ModifiedSections = GetModifiedSections();
71 Вызывает UE_NET_ASSERT_EQ(ModifiedSections.Num(), 1)
72 Вызывает UE_NET_ASSERT_NE(ModifiedSections.Find("SectionName"), nullptr)
```

<a id="sym-722355"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 75 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConfigFixture,RegisteringEmptyDynamicConfigIsNotBroadcasted)
```

AST · строки 75–85

```
77 Объявляет — FScopedIrisDynamicConfig ScopedConfig;
79 Объявляет — const unsigned OldCounter = GetDynamicConfigChangeCounter();
80 Вызывает ScopedConfig.RegisterDynamicConfigBuffer(FName("TestDynamicConfig1"), "TestDynamicConfig/Iris/Iris1.ini", UTF8TEXTVIEW(""))
81 Вызывает UE_NET_ASSERT_EQ(GetDynamicConfigChangeCounter(), OldCounter)
83 Вызывает ScopedConfig.RegisterDynamicConfigBuffer(FName("TestDynamicConfig2"), "TestDynamicConfig/Iris/Iris2.ini", FString())
84 Вызывает UE_NET_ASSERT_EQ(GetDynamicConfigChangeCounter(), OldCounter)
```

<a id="sym-722356"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 87 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConfigFixture,CanUnregisterDynamicConfigBuffer)
```

AST · строки 87–99

```
89 Объявляет — FScopedIrisDynamicConfig ScopedConfig;
91 Вызывает ScopedConfig.RegisterDynamicConfigBuffer(FName("TestDynamicConfig"), "TestDynamicConfig/Iris/Iris.ini", UTF8TEXTVIEW("[SectionName]"))
93 Вызывает GetAndClearModifiedSections()
95 Вызывает ScopedConfig.UnregisterDynamicConfig(FName("TestDynamicConfig"))
96 Объявляет — const TSet<FString>& ModifiedSections = GetModifiedSections();
97 Вызывает UE_NET_ASSERT_EQ(ModifiedSections.Num(), 1)
98 Вызывает UE_NET_ASSERT_NE(ModifiedSections.Find("SectionName"), nullptr)
```

<a id="sym-722357"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 101 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConfigFixture,CanRegisterAndUnregisterDynamicConfigsInDifferentOrder)
```

AST · строки 101–119

```
103 Объявляет — FScopedIrisDynamicConfig ScopedConfig;
105 Вызывает ScopedConfig.RegisterDynamicConfigBuffer(FName("TestDynamicConfig1"), "TestDynamicConfig/Iris/Iris1.ini", UTF8TEXTVIEW("[SectionName1]"))
106 Вызывает ScopedConfig.RegisterDynamicConfigBuffer(FName("TestDynamicConfig2"), "TestDynamicConfig/Iris/Iris2.ini", UTF8TEXTVIEW("[SectionName2]"))
108 Вызывает GetAndClearModifiedSections()
110 Вызывает ScopedConfig.UnregisterDynamicConfig(FName("TestDynamicConfig2"))
111 Объявляет — const TSet<FString>& ModifiedSections1 = GetModifiedSections();
112 Вызывает UE_NET_ASSERT_EQ(ModifiedSections1.Num(), 1)
113 Вызывает UE_NET_ASSERT_NE(ModifiedSections1.Find("SectionName2"), nullptr)
115 Вызывает ScopedConfig.UnregisterDynamicConfig(FName("TestDynamicConfig1"))
116 Объявляет — const TSet<FString>& ModifiedSections2 = GetModifiedSections();
117 Вызывает UE_NET_ASSERT_EQ(ModifiedSections2.Num(), 1)
118 Вызывает UE_NET_ASSERT_NE(ModifiedSections2.Find("SectionName1"), nullptr)
```

<a id="sym-722358"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 121 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConfigFixture,CanRegisterAndUnregisterConfigsWithOverlappingSectionsInDifferentOrder)
```

AST · строки 121–141

```
123 Объявляет — FScopedIrisDynamicConfig ScopedConfig;
125 Вызывает ScopedConfig.RegisterDynamicConfigBuffer(FName("TestDynamicConfig1"), "TestDynamicConfig/Iris/Iris1.ini", UTF8TEXTVIEW("[SectionName1]\n; Hello\n[SectionName3]\n; World"))
126 Вызывает ScopedConfig.RegisterDynamicConfigBuffer(FName("TestDynamicConfig2"), "TestDynamicConfig/Iris/Iris2.ini", UTF8TEXTVIEW("[SectionName3]\n; Hello\n[SectionName2]\n; World"))
128 Вызывает GetAndClearModifiedSections()
130 Вызывает ScopedConfig.UnregisterDynamicConfig(FName("TestDynamicConfig2"))
131 Объявляет — const TSet<FString>& ModifiedSections1 = GetModifiedSections();
132 Вызывает UE_NET_ASSERT_EQ(ModifiedSections1.Num(), 2)
133 Вызывает UE_NET_ASSERT_NE(ModifiedSections1.Find("SectionName2"), nullptr)
134 Вызывает UE_NET_ASSERT_NE(ModifiedSections1.Find("SectionName3"), nullptr)
136 Вызывает ScopedConfig.UnregisterDynamicConfig(FName("TestDynamicConfig1"))
137 Объявляет — const TSet<FString>& ModifiedSections2 = GetModifiedSections();
138 Вызывает UE_NET_ASSERT_EQ(ModifiedSections2.Num(), 2)
139 Вызывает UE_NET_ASSERT_NE(ModifiedSections2.Find("SectionName1"), nullptr)
140 Вызывает UE_NET_ASSERT_NE(ModifiedSections2.Find("SectionName3"), nullptr)
```

<a id="sym-722359"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 143 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConfigFixture,CanRetrieveSectionConfig)
```

AST · строки 143–157

```
145 Объявляет — FScopedIrisDynamicConfig ScopedConfig;
147 Вызывает ScopedConfig.RegisterDynamicConfigBuffer(FName("TestDynamicConfig"), "TestDynamicConfig/Iris/Iris.ini", UTF8TEXTVIEW("[SectionName]\nKey1=Value\nKey2=Value"))
149 Объявляет — TArray<FString> KeyValuePairsArray;
150 Вызывает FIrisDynamicConfig::GetSection(TEXT("SectionName"), KeyValuePairsArray)
152 Объявляет — TSet<FString> KeyValuePairsSet(KeyValuePairsArray);
153 Вызывает UE_NET_ASSERT_EQ(KeyValuePairsSet.Num(), 2)
155 Вызывает UE_NET_ASSERT_NE(KeyValuePairsSet.Find("Key1=Value"), nullptr)
156 Вызывает UE_NET_ASSERT_NE(KeyValuePairsSet.Find("Key2=Value"), nullptr)
```

<a id="sym-722360"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 159 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConfigFixture,CanRetrieveSectionConfigMulti)
```

AST · строки 159–177

```
161 Объявляет — FScopedIrisDynamicConfig ScopedConfig;
164 Вызывает ScopedConfig.RegisterDynamicConfigBuffer(FName("TestDynamicConfig1"), "TestDynamicConfig/Iris/Iris1.ini", UTF8TEXTVIEW("[SectionName]\nKey1=Value\nKey2=Value"))
165 Вызывает ScopedConfig.RegisterDynamicConfigBuffer(FName("TestDynamicConfig2"), "TestDynamicConfig/Iris/Iris2.ini", UTF8TEXTVIEW("[SectionName]\nKey3=Value\nKey4=Value"))
167 Объявляет — TArray<FString> KeyValuePairsArray;
168 Вызывает FIrisDynamicConfig::GetSection(TEXT("SectionName"), KeyValuePairsArray)
170 Объявляет — TSet<FString> KeyValuePairsSet(KeyValuePairsArray);
171 Вызывает UE_NET_ASSERT_EQ(KeyValuePairsSet.Num(), 4)
173 Вызывает UE_NET_ASSERT_NE(KeyValuePairsSet.Find("Key1=Value"), nullptr)
174 Вызывает UE_NET_ASSERT_NE(KeyValuePairsSet.Find("Key2=Value"), nullptr)
175 Вызывает UE_NET_ASSERT_NE(KeyValuePairsSet.Find("Key3=Value"), nullptr)
176 Вызывает UE_NET_ASSERT_NE(KeyValuePairsSet.Find("Key4=Value"), nullptr)
```

<a id="sym-722361"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 182 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConfigFixture,CanRegisterDynamicConfig)
```

AST · строки 182–196

```
184 Объявляет — const FUtf8StringView ConfigContent = UTF8TEXTVIEW("[SectionName]\nKey=Value");
185 Объявляет — FMemoryReaderView Archive(FMemoryView(ConfigContent.GetData(), ConfigContent.Len()));
187 Объявляет — FScopedUserSuppliedArchivePlatformFile StubFile;
188 Вызывает StubFile.AddArchive(TEXT("TestDynamicConfig/Iris/Iris.ini"), &Archive)
190 Объявляет — FScopedIrisDynamicConfig ScopedConfig;
191 Вызывает ScopedConfig.RegisterDynamicConfig(FName("TestDynamicConfig"), "TestDynamicConfig/Iris/Iris.ini")
193 Объявляет — const TSet<FString>& ModifiedSections = GetModifiedSections();
194 Вызывает UE_NET_ASSERT_EQ(ModifiedSections.Num(), 1)
195 Вызывает UE_NET_ASSERT_NE(ModifiedSections.Find("SectionName"), nullptr)
```

<a id="sym-722362"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 198 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConfigFixture,RegisteringNonexistentFileIsNotBroadcasted)
```

AST · строки 198–209

```
201 Объявляет — FScopedUserSuppliedArchivePlatformFile StubFile;
203 Объявляет — const unsigned OldCounter = GetDynamicConfigChangeCounter();
205 Объявляет — FScopedIrisDynamicConfig ScopedConfig;
206 Вызывает ScopedConfig.RegisterDynamicConfig(FName("TestDynamicConfig"), "TestDynamicConfig/Iris/Missing.ini")
208 Вызывает UE_NET_ASSERT_EQ(GetDynamicConfigChangeCounter(), OldCounter)
```

<a id="sym-722363"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 211 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConfigFixture,CanUnregisterDynamicConfig)
```

AST · строки 211–228

```
213 Объявляет — const FUtf8StringView ConfigContent = UTF8TEXTVIEW("[SectionName]\nKey=Value");
214 Объявляет — FMemoryReaderView Archive(FMemoryView(ConfigContent.GetData(), ConfigContent.Len()));
216 Объявляет — FScopedUserSuppliedArchivePlatformFile StubFile;
217 Вызывает StubFile.AddArchive(TEXT("TestDynamicConfig/Iris/Iris.ini"), &Archive)
219 Объявляет — FScopedIrisDynamicConfig ScopedConfig;
220 Вызывает ScopedConfig.RegisterDynamicConfig(FName("TestDynamicConfig"), "TestDynamicConfig/Iris/Iris.ini")
222 Вызывает GetAndClearModifiedSections()
224 Вызывает ScopedConfig.UnregisterDynamicConfig(FName("TestDynamicConfig"))
225 Объявляет — const TSet<FString>& ModifiedSections = GetModifiedSections();
226 Вызывает UE_NET_ASSERT_EQ(ModifiedSections.Num(), 1)
227 Вызывает UE_NET_ASSERT_NE(ModifiedSections.Find("SectionName"), nullptr)
```

<a id="sym-722364"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 230 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConfigFixture,CanRetrieveSectionConfigFromFile)
```

AST · строки 230–248

```
232 Объявляет — const FUtf8StringView ConfigContent = UTF8TEXTVIEW("[SectionName]\nKey1=Value\nKey2=Value");
233 Объявляет — FMemoryReaderView Archive(FMemoryView(ConfigContent.GetData(), ConfigContent.Len()));
235 Объявляет — FScopedUserSuppliedArchivePlatformFile StubFile;
236 Вызывает StubFile.AddArchive(TEXT("TestDynamicConfig/Iris/Iris.ini"), &Archive)
238 Объявляет — FScopedIrisDynamicConfig ScopedConfig;
239 Вызывает ScopedConfig.RegisterDynamicConfig(FName("TestDynamicConfig"), "TestDynamicConfig/Iris/Iris.ini")
241 Объявляет — TArray<FString> KeyValuePairsArray;
242 Вызывает FIrisDynamicConfig::GetSection(TEXT("SectionName"), KeyValuePairsArray)
244 Объявляет — TSet<FString> KeyValuePairsSet(KeyValuePairsArray);
245 Вызывает UE_NET_ASSERT_EQ(KeyValuePairsSet.Num(), 2)
246 Вызывает UE_NET_ASSERT_NE(KeyValuePairsSet.Find("Key1=Value"), nullptr)
247 Вызывает UE_NET_ASSERT_NE(KeyValuePairsSet.Find("Key2=Value"), nullptr)
```

<a id="sym-722365"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Config/TestDynamicConfig.cpp, строка 250 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConfigFixture,CanRegisterMultipleDynamicConfigsFromFiles)
```

AST · строки 250–274

```
252 Объявляет — const FUtf8StringView ConfigContent1 = UTF8TEXTVIEW("[SectionName]\nKey1=Value\nKey2=Value");
253 Объявляет — const FUtf8StringView ConfigContent2 = UTF8TEXTVIEW("[SectionName]\nKey3=Value\nKey4=Value");
254 Объявляет — FMemoryReaderView Archive1(FMemoryView(ConfigContent1.GetData(), ConfigContent1.Len()));
255 Объявляет — FMemoryReaderView Archive2(FMemoryView(ConfigContent2.GetData(), ConfigContent2.Len()));
257 Объявляет — FScopedUserSuppliedArchivePlatformFile StubFile;
258 Вызывает StubFile.AddArchive(TEXT("TestDynamicConfig/Iris/Iris1.ini"), &Archive1)
259 Вызывает StubFile.AddArchive(TEXT("TestDynamicConfig/Iris/Iris2.ini"), &Archive2)
261 Объявляет — FScopedIrisDynamicConfig ScopedConfig;
262 Вызывает ScopedConfig.RegisterDynamicConfig(FName("TestDynamicConfig1"), "TestDynamicConfig/Iris/Iris1.ini")
263 Вызывает ScopedConfig.RegisterDynamicConfig(FName("TestDynamicConfig2"), "TestDynamicConfig/Iris/Iris2.ini")
265 Объявляет — TArray<FString> KeyValuePairsArray;
266 Вызывает FIrisDynamicConfig::GetSection(TEXT("SectionName"), KeyValuePairsArray)
268 Объявляет — TSet<FString> KeyValuePairsSet(KeyValuePairsArray);
269 Вызывает UE_NET_ASSERT_EQ(KeyValuePairsSet.Num(), 4)
270 Вызывает UE_NET_ASSERT_NE(KeyValuePairsSet.Find("Key1=Value"), nullptr)
271 Вызывает UE_NET_ASSERT_NE(KeyValuePairsSet.Find("Key2=Value"), nullptr)
272 Вызывает UE_NET_ASSERT_NE(KeyValuePairsSet.Find("Key3=Value"), nullptr)
273 Вызывает UE_NET_ASSERT_NE(KeyValuePairsSet.Find("Key4=Value"), nullptr)
```

<a id="sym-722366"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitArchive.cpp, строка 11 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArchive,SerializeIntPacked32)
```

AST · строки 11–39

```
14 Объявляет — const uint32 Values[] = { std::numeric_limits<uint32>::lowest(), std::numeric_limits<uint32>::max(), uint32(0), uint32(-1), (std::numeric_limits<uint32>::max() + std::numeric_limits<uint32>::lowest()) / uint32(2) - uint32(15), uint32(2048458 % std::numeric_limits<uint32>::max()) };
19 Объявляет — const SIZE_T ValueCount = sizeof(Values) / sizeof(Values[0]);
21 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
23   Объявляет — uint32 Value = Values[ValueIt];
25   Объявляет — FBitWriter Writer(0, true);
26   Вызывает Writer.SerializeIntPacked(Value)
28   Вызывает UE_NET_ASSERT_FALSE(Writer.IsError())
30   Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
32   Объявляет — uint32 ResultValue = ~Value;
33   Вызывает Reader.SerializeIntPacked(ResultValue)
35   Вызывает UE_NET_ASSERT_FALSE(Reader.IsError())
36   Вызывает UE_NET_ASSERT_EQ(Value, ResultValue)
```

<a id="sym-722367"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitArchive.cpp, строка 41 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArchive,SerializeIntPacked64)
```

AST · строки 41–69

```
44 Объявляет — const uint64 Values[] = { std::numeric_limits<uint64>::lowest(), std::numeric_limits<uint64>::max(), uint64(0), uint64(-1), (std::numeric_limits<uint64>::max() + std::numeric_limits<uint64>::lowest()) / uint64(2) - uint64(15), uint64(2048458 % std::numeric_limits<uint64>::max()) };
49 Объявляет — const SIZE_T ValueCount = sizeof(Values) / sizeof(Values[0]);
51 Цикл — for (SIZE_T ValueIt = 0; ValueIt < ValueCount; ++ValueIt)
53   Объявляет — uint64 Value = Values[ValueIt];
55   Объявляет — FBitWriter Writer(0, true);
56   Вызывает Writer.SerializeIntPacked64(Value)
58   Вызывает UE_NET_ASSERT_FALSE(Writer.IsError())
60   Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
62   Объявляет — uint64 ResultValue = ~Value;
63   Вызывает Reader.SerializeIntPacked64(ResultValue)
65   Вызывает UE_NET_ASSERT_FALSE(Reader.IsError())
66   Вызывает UE_NET_ASSERT_EQ(Value, ResultValue)
```

<a id="sym-722368"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitArchive.cpp, строка 72 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArchive,SerializeInt)
```

AST · строки 72–206

```
76 Объявляет — FBitWriter Writer(0, true);
78 Объявляет — uint32 WriteValue = 0;
79 Вызывает Writer.SerializeInt(WriteValue, 2)
81 Вызывает UE_NET_ASSERT_FALSE(Writer.IsError())
82 Вызывает UE_NET_ASSERT_EQ(Writer.GetNumBits(), (int64)1)
84 Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
86 Объявляет — uint32 ReadValue = ~WriteValue;
87 Вызывает Reader.SerializeInt(ReadValue, 2)
89 Вызывает UE_NET_ASSERT_FALSE(Reader.IsError())
90 Вызывает UE_NET_ASSERT_EQ(ReadValue, WriteValue)
95 Объявляет — FBitWriter Writer(0, true);
97 Объявляет — uint32 WriteValue = 1;
98 Вызывает Writer.SerializeInt(WriteValue, 2)
100 Вызывает UE_NET_ASSERT_FALSE(Writer.IsError())
101 Вызывает UE_NET_ASSERT_EQ(Writer.GetNumBits(), (int64)1)
103 Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
105 Объявляет — uint32 ReadValue = ~WriteValue;
106 Вызывает Reader.SerializeInt(ReadValue, 2)
108 Вызывает UE_NET_ASSERT_FALSE(Reader.IsError())
109 Вызывает UE_NET_ASSERT_EQ(ReadValue, WriteValue)
114 Объявляет — FBitWriter Writer(0, true);
116 Объявляет — uint32 WriteValue = 0;
117 Вызывает Writer.SerializeInt(WriteValue, 3)
119 Вызывает UE_NET_ASSERT_FALSE(Writer.IsError())
120 Вызывает UE_NET_ASSERT_EQ(Writer.GetNumBits(), (int64)2)
122 Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
124 Объявляет — uint32 ReadValue = ~WriteValue;
125 Вызывает Reader.SerializeInt(ReadValue, 3)
127 Вызывает UE_NET_ASSERT_FALSE(Reader.IsError())
128 Вызывает UE_NET_ASSERT_EQ(ReadValue, WriteValue)
133 Объявляет — FBitWriter Writer(0, true);
134 Объявляет — uint32 WriteValue = 1;
136 Вызывает Writer.SerializeInt(WriteValue, 3)
138 Вызывает UE_NET_ASSERT_FALSE(Writer.IsError())
139 Вызывает UE_NET_ASSERT_EQ(Writer.GetNumBits(), (int64)1)
141 Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
143 Объявляет — uint32 ReadValue = ~WriteValue;
144 Вызывает Reader.SerializeInt(ReadValue, 3)
146 Вызывает UE_NET_ASSERT_FALSE(Reader.IsError())
147 Вызывает UE_NET_ASSERT_EQ(ReadValue, WriteValue)
152 Объявляет — FBitWriter Writer(0, true);
153 Объявляет — uint32 WriteValue = 2;
155 Вызывает Writer.SerializeInt(WriteValue, 3)
157 Вызывает UE_NET_ASSERT_FALSE(Writer.IsError())
158 Вызывает UE_NET_ASSERT_EQ(Writer.GetNumBits(), (int64)2)
160 Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
162 Объявляет — uint32 ReadValue = ~WriteValue;
163 Вызывает Reader.SerializeInt(ReadValue, 3)
165 Вызывает UE_NET_ASSERT_FALSE(Reader.IsError())
166 Вызывает UE_NET_ASSERT_EQ(ReadValue, WriteValue)
171 Объявляет — FBitWriter Writer(0, true);
172 Объявляет — uint32 WriteValue = 0;
174 Вызывает Writer.SerializeInt(WriteValue, 4294967295U)
176 Вызывает UE_NET_ASSERT_FALSE(Writer.IsError())
177 Вызывает UE_NET_ASSERT_EQ(Writer.GetNumBits(), (int64)32)
179 Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
181 Объявляет — uint32 ReadValue = ~WriteValue;
182 Вызывает Reader.SerializeInt(ReadValue, 4294967295U)
184 Вызывает UE_NET_ASSERT_FALSE(Reader.IsError())
185 Вызывает UE_NET_ASSERT_EQ(ReadValue, WriteValue)
190 Объявляет — FBitWriter Writer(0, true);
191 Объявляет — uint32 WriteValue = 4294967294U;
193 Вызывает Writer.SerializeInt(WriteValue, 4294967295U)
195 Вызывает UE_NET_ASSERT_FALSE(Writer.IsError())
196 Вызывает UE_NET_ASSERT_EQ(Writer.GetNumBits(), (int64)32)
198 Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
200 Объявляет — uint32 ReadValue = ~WriteValue;
201 Вызывает Reader.SerializeInt(ReadValue, 4294967295U)
203 Вызывает UE_NET_ASSERT_FALSE(Reader.IsError())
204 Вызывает UE_NET_ASSERT_EQ(ReadValue, WriteValue)
```

<a id="sym-722369"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitTwiddling.cpp, строка 12 · function

```
UE::Net::Private::UE_NET_TEST(TestGetBitsNeeded,ReturnsExpectedValuesForInt8)
```

AST · строки 12–20

```
14 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(std::numeric_limits<int8>::min()), 8U)
15 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(int8(-64)), 7U)
16 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(int8(-1)), 1U)
17 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(int8(0)), 1U)
18 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(int8(1)), 2U)
19 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(std::numeric_limits<int8>::max()), 8U)
```

<a id="sym-722370"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitTwiddling.cpp, строка 22 · function

```
UE::Net::Private::UE_NET_TEST(TestGetBitsNeeded,ReturnsExpectedValuesForInt32)
```

AST · строки 22–30

```
24 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(std::numeric_limits<int32>::min()), 32U)
25 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(int32(-64)), 7U)
26 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(int32(-1)), 1U)
27 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(int32(0)), 1U)
28 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(int32(1)), 2U)
29 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(std::numeric_limits<int32>::max()), 32U)
```

<a id="sym-722371"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitTwiddling.cpp, строка 32 · function

```
UE::Net::Private::UE_NET_TEST(TestGetBitsNeeded,ReturnsExpectedValuesForInt64)
```

AST · строки 32–40

```
34 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(std::numeric_limits<int64>::min()), 64U)
35 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(int64(-64)), 7U)
36 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(int64(-1)), 1U)
37 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(int64(0)), 1U)
38 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(int64(1)), 2U)
39 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(std::numeric_limits<int64>::max()), 64U)
```

<a id="sym-722372"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitTwiddling.cpp, строка 42 · function

```
UE::Net::Private::UE_NET_TEST(TestGetBitsNeeded,ReturnsExpectedValuesForUint8)
```

AST · строки 42–47

```
44 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(uint8(0)), 0U)
45 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(uint8(1)), 1U)
46 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(std::numeric_limits<uint8>::max()), 8U)
```

<a id="sym-722373"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitTwiddling.cpp, строка 49 · function

```
UE::Net::Private::UE_NET_TEST(TestGetBitsNeeded,ReturnsExpectedValuesForUint32)
```

AST · строки 49–54

```
51 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(uint32(0)), 0U)
52 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(uint32(1)), 1U)
53 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(std::numeric_limits<uint32>::max()), 32U)
```

<a id="sym-722374"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitTwiddling.cpp, строка 56 · function

```
UE::Net::Private::UE_NET_TEST(TestGetBitsNeeded,ReturnsExpectedValuesForUint64)
```

AST · строки 56–61

```
58 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(uint64(0)), 0U)
59 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(uint64(1)), 1U)
60 Вызывает UE_NET_ASSERT_EQ(GetBitsNeeded(std::numeric_limits<uint64>::max()), 64U)
```

<a id="sym-722375"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitTwiddling.cpp, строка 64 · function

```
UE::Net::Private::UE_NET_TEST(TestGetBitsNeededForRange,ReturnsExpectedValuesForInt8)
```

AST · строки 64–71

```
66 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(int8(47), int8(47)), 0U)
67 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(std::numeric_limits<int8>::min(), int8(-1)), 7U)
68 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(int8(std::numeric_limits<int8>::min() + 5), int8(4)), 7U)
69 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(std::numeric_limits<int8>::min(), int8(0)), 8U)
70 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(int8(11), int8(47)), 6U)
```

<a id="sym-722376"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitTwiddling.cpp, строка 73 · function

```
UE::Net::Private::UE_NET_TEST(TestGetBitsNeededForRange,ReturnsExpectedValuesForInt16)
```

AST · строки 73–80

```
75 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(int16(4711), int16(4711)), 0U)
76 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(std::numeric_limits<int16>::min(), int16(-1)), 15U)
77 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(int16(std::numeric_limits<int16>::min() + 5), int16(4)), 15U)
78 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(std::numeric_limits<int16>::min(), int16(0)), 16U)
79 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(int16(11), int16(47)), 6U)
```

<a id="sym-722377"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitTwiddling.cpp, строка 82 · function

```
UE::Net::Private::UE_NET_TEST(TestGetBitsNeededForRange,ReturnsExpectedValuesForInt32)
```

AST · строки 82–89

```
84 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(int32(4711), int32(4711)), 0U)
85 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(std::numeric_limits<int32>::min(), int32(-1)), 31U)
86 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(int32(std::numeric_limits<int32>::min() + 5), int32(4)), 31U)
87 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(std::numeric_limits<int32>::min(), int32(0)), 32U)
88 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(int32(11), int32(47)), 6U)
```

<a id="sym-722378"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitTwiddling.cpp, строка 91 · function

```
UE::Net::Private::UE_NET_TEST(TestGetBitsNeededForRange,ReturnsExpectedValuesForInt64)
```

AST · строки 91–98

```
93 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(int64(4711), int64(4711)), 0U)
94 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(std::numeric_limits<int64>::min(), int64(-1)), 63U)
95 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(int64(std::numeric_limits<int64>::min() + 5), int64(4)), 63U)
96 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(std::numeric_limits<int64>::min(), int64(0)), 64U)
97 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(int64(11), int64(47)), 6U)
```

<a id="sym-722379"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitTwiddling.cpp, строка 100 · function

```
UE::Net::Private::UE_NET_TEST(TestGetBitsNeededForRange,ReturnsExpectedValuesForUint8)
```

AST · строки 100–105

```
102 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(uint8(47), uint8(47)), 0U)
103 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(uint8(std::numeric_limits<uint8>::max()/2U + 1U), std::numeric_limits<uint8>::max()), 7U)
104 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(std::numeric_limits<uint8>::min(), std::numeric_limits<uint8>::max()), 8U)
```

<a id="sym-722380"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitTwiddling.cpp, строка 107 · function

```
UE::Net::Private::UE_NET_TEST(TestGetBitsNeededForRange,ReturnsExpectedValuesForUint16)
```

AST · строки 107–112

```
109 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(uint16(4711), uint16(4711)), 0U)
110 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(uint16(std::numeric_limits<uint16>::max()/2U + 1U), std::numeric_limits<uint16>::max()), 15U)
111 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(std::numeric_limits<uint16>::min(), std::numeric_limits<uint16>::max()), 16U)
```

<a id="sym-722381"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitTwiddling.cpp, строка 114 · function

```
UE::Net::Private::UE_NET_TEST(TestGetBitsNeededForRange,ReturnsExpectedValuesForUint32)
```

AST · строки 114–119

```
116 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(uint32(4711), uint32(4711)), 0U)
117 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(uint32(std::numeric_limits<uint32>::max() /2U + 1U), std::numeric_limits<uint32>::max()), 31U)
118 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(std::numeric_limits<uint32>::min(), std::numeric_limits<uint32>::max()), 32U)
```

<a id="sym-722382"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestBitTwiddling.cpp, строка 121 · function

```
UE::Net::Private::UE_NET_TEST(TestGetBitsNeededForRange,ReturnsExpectedValuesForUint64)
```

AST · строки 121–126

```
123 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(uint64(4711), uint64(4711)), 0U)
124 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(uint64(std::numeric_limits<uint64>::max() /2U + 1U), std::numeric_limits<uint64>::max()), 63U)
125 Вызывает UE_NET_ASSERT_EQ(GetBitsNeededForRange(std::numeric_limits<uint64>::min(), std::numeric_limits<uint64>::max()), 64U)
```

<a id="sym-722383"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 11 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,Construct)
```

AST · строки 11–29

```
14 Объявляет — const uint32 ExpectedSingleWordBuffer = 0xfe;
15 Объявляет — uint32 SingleWordBuffer = ExpectedSingleWordBuffer;
17 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 8);
18 Вызывает UE_NET_ASSERT_EQ(ExpectedSingleWordBuffer, SingleWordBuffer)
19 Вызывает UE_NET_ASSERT_EQ(1u, BitArray.GetNumWords())
22 Объявляет — const uint32 ExpectedSingleWordBuffer = 0xfefefefe;
23 Объявляет — uint32 SingleWordBuffer = ExpectedSingleWordBuffer;
25 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 32);
26 Вызывает UE_NET_ASSERT_EQ(ExpectedSingleWordBuffer, SingleWordBuffer)
27 Вызывает UE_NET_ASSERT_EQ(1u, BitArray.GetNumWords())
```

<a id="sym-722384"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 31 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,ClearAllBits)
```

AST · строки 31–76

```
34 Объявляет — const uint32 ExpectedSingleWordBuffer = 0u;
35 Объявляет — uint32 SingleWordBuffer = 0xfe;
36 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 8);
37 Вызывает BitArray.ClearAllBits()
39 Вызывает UE_NET_ASSERT_EQ(ExpectedSingleWordBuffer, SingleWordBuffer)
43 Объявляет — const uint32 ExpectedSingleWordBuffer = 0u;
44 Объявляет — uint32 SingleWordBuffer = 0xfefefefe;
45 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 32);
46 Вызывает BitArray.ClearAllBits()
48 Вызывает UE_NET_ASSERT_EQ(ExpectedSingleWordBuffer, SingleWordBuffer)
52 Объявляет — const uint32 ExpectedWordBuffer[] = { 0u, 2u, 3u, 4u };
53 Объявляет — uint32 WordBuffer[] = { 1u, 2u, 3u, 4 };
55 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8);
56 Вызывает BitArray.ClearAllBits()
58 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(ExpectedWordBuffer); ++it)
60   Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[it], WordBuffer[it])
65 Объявляет — const uint32 ExpectedWordBuffer[] = { 0u, 0u, 0u, 0u };
66 Объявляет — uint32 WordBuffer[] = { 1, 2, 3, 4 };
68 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 128);
69 Вызывает BitArray.ClearAllBits()
71 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(ExpectedWordBuffer); ++it)
73   Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[it], WordBuffer[it])
```

<a id="sym-722385"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 78 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,IsAnyBitSetIsFalseAfterClearAllBits)
```

AST · строки 78–98

```
81 Объявляет — uint32 SingleWordBuffer = 0xfe;
82 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 8);
83 Вызывает BitArray.ClearAllBits()
85 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsAnyBitSet())
86 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsAnyBitSet(0, ~0U))
90 Объявляет — uint32 WordBuffer[] = { 1, 2, 3, 4 };
92 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 128);
93 Вызывает BitArray.ClearAllBits()
95 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsAnyBitSet())
96 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsAnyBitSet(0, ~0U))
```

<a id="sym-722386"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 100 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,IsAllBitsSetAfterReset)
```

AST · строки 100–123

```
103 Объявляет — uint32 SingleWordBuffer = 0xfe;
104 Объявляет — const uint32 ExpectedSingleWordBuffer = 0xff;
105 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 8);
106 Вызывает BitArray.SetAllBits()
108 Вызывает UE_NET_ASSERT_EQ(ExpectedSingleWordBuffer, SingleWordBuffer)
112 Объявляет — uint32 WordBuffer[] = { 1, 2, 3, 4 };
113 Объявляет — const uint32 ExpectedWordBuffer[] = { ~0U, ~0U, ~0U, ~0U };
115 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 128);
116 Вызывает BitArray.SetAllBits()
118 Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[0], WordBuffer[0])
119 Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[1], WordBuffer[1])
120 Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[2], WordBuffer[2])
121 Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[3], WordBuffer[3])
```

<a id="sym-722387"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 126 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,IsAnyBitSetAndIsNoBitSet)
```

AST · строки 126–187

```
129 Объявляет — uint32 SingleWordBuffer = 0xfe;
130 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 8);
132 Вызывает UE_NET_ASSERT_TRUE(BitArray.IsAnyBitSet())
133 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsNoBitSet())
137 Объявляет — uint32 SingleWordBuffer = 0x00;
138 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 8);
140 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsAnyBitSet())
141 Вызывает UE_NET_ASSERT_TRUE(BitArray.IsNoBitSet())
145 Объявляет — uint32 SingleWordBuffer = 0x01;
146 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 8);
148 Вызывает UE_NET_ASSERT_TRUE(BitArray.IsAnyBitSet())
149 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsNoBitSet())
153 Объявляет — uint32 WordBuffer[] = { 1, 2, 3, 4 };
155 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 128);
157 Вызывает UE_NET_ASSERT_TRUE(BitArray.IsAnyBitSet())
158 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsNoBitSet())
162 Объявляет — uint32 WordBuffer[] = { 0, 0, 0, 1 };
164 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 128);
166 Вызывает UE_NET_ASSERT_TRUE(BitArray.IsAnyBitSet())
170 Объявляет — uint32 WordBuffer[] = { 1, 0, 0, 0 };
172 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 128);
174 Вызывает UE_NET_ASSERT_TRUE(BitArray.IsAnyBitSet())
175 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsNoBitSet())
179 Объявляет — uint32 WordBuffer[] = { 0, 0, 0, 0 };
181 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 128);
183 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsAnyBitSet())
184 Вызывает UE_NET_ASSERT_TRUE(BitArray.IsNoBitSet())
```

<a id="sym-722388"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 189 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,IsAnyBitSetInRange)
```

AST · строки 189–244

```
193 Объявляет — uint32 WordBuffer[] = { 0, 0, 0, 0, 0, 0, 0, };
194 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8*sizeof(WordBuffer));
195 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsAnyBitSet(0U, ~0U))
200 Объявляет — uint32 WordBuffer[] = { ~0U, ~0U, ~0U, ~0U, ~0U, ~0U, ~0U, };
201 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8*sizeof(WordBuffer));
202 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsAnyBitSet(0U, 0U))
203 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsAnyBitSet(BitArray.GetNumBits() - 1U, 0U))
208 Объявляет — uint32 WordBuffer[] = { ~0U, ~0U, ~0U, ~0U, ~0U, ~0U, ~0U, };
209 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8*sizeof(WordBuffer) - 3U, FNetBitArrayView::NoResetNoValidate);
210 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsAnyBitSet(BitArray.GetNumBits(), 0U))
211 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsAnyBitSet(BitArray.GetNumBits(), ~0U))
216 Объявляет — uint32 WordBuffer[] = { 0x00000041U, 0x00004100U, 0x00410000U, 0x41000000U, };
217 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8*sizeof(WordBuffer));
218 Вызывает UE_NET_ASSERT_TRUE(BitArray.IsAnyBitSet(0U, 32U))
219 Вызывает UE_NET_ASSERT_TRUE(BitArray.IsAnyBitSet(32U, 32U))
220 Вызывает UE_NET_ASSERT_TRUE(BitArray.IsAnyBitSet(64U, 32U))
221 Вызывает UE_NET_ASSERT_TRUE(BitArray.IsAnyBitSet(96U, 32U))
226 Объявляет — uint32 WordBuffer[] = { 0, 0, 0, 0, 0, 0, 0, };
227 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8*sizeof(WordBuffer));
228 Объявляет — constexpr uint32 TestBitIndex = 75;
229 Вызывает BitArray.SetBit(TestBitIndex)
232 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsAnyBitSet(0U, TestBitIndex))
234 Вызывает UE_NET_ASSERT_TRUE(BitArray.IsAnyBitSet(TestBitIndex, 1U))
236 Вызывает UE_NET_ASSERT_TRUE(BitArray.IsAnyBitSet(0, TestBitIndex + 1U))
238 Вызывает UE_NET_ASSERT_TRUE(BitArray.IsAnyBitSet(TestBitIndex - 32U, 40U))
240 Вызывает UE_NET_ASSERT_TRUE(BitArray.IsAnyBitSet(TestBitIndex, ~0U))
242 Вызывает UE_NET_ASSERT_FALSE(BitArray.IsAnyBitSet(TestBitIndex + 1U, ~0U))
```

<a id="sym-722389"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 246 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,ClearBits)
```

AST · строки 246–324

```
250 Объявляет — uint32 WordBuffer[] = { 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, };
251 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8*sizeof(WordBuffer));
253 Вызывает BitArray.ClearBits(0,1)
254 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(0))
255 Вызывает UE_NET_ASSERT_TRUE(BitArray.FindFirstZero(1) == BitArray.InvalidIndex)
260 Объявляет — uint32 WordBuffer[] = { 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, };
261 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8*sizeof(WordBuffer));
263 Объявляет — const uint32 BitsToSet = 4U;
265 Вызывает BitArray.ClearBits(0, BitsToSet)
266 Цикл — for (uint32 BitIt = 0U; BitIt < BitsToSet; ++BitIt)
268   Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(BitIt))
270 Вызывает UE_NET_ASSERT_TRUE(BitArray.FindFirstZero(BitsToSet) == BitArray.InvalidIndex)
275 Объявляет — uint32 WordBuffer[] = { 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, };
276 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8*sizeof(WordBuffer));
278 Объявляет — const uint32 BitsToSet = 35U;
279 Объявляет — const uint32 BitOffset = 0U;
281 Вызывает BitArray.ClearBits(0, BitsToSet)
282 Цикл — for (uint32 BitIt = BitOffset; BitIt < (BitOffset + BitsToSet); ++BitIt)
284   Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(BitIt))
286 Вызывает UE_NET_ASSERT_TRUE(BitArray.FindFirstZero(BitOffset + BitsToSet) == BitArray.InvalidIndex)
291 Объявляет — uint32 WordBuffer[] = { 0xffffff00, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0x00ffffff };
292 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8*sizeof(WordBuffer));
294 Объявляет — const uint32 PreservedBits = 8U;
296 Объявляет — const uint32 BitsToSet = 4U;
297 Объявляет — const uint32 BitOffset = PreservedBits;
299 Вызывает BitArray.ClearBits(BitOffset, BitsToSet)
300 Цикл — for (uint32 BitIt = 0U; BitIt < (BitOffset + BitsToSet); ++BitIt)
302   Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(BitIt))
304 Вызывает UE_NET_ASSERT_TRUE(BitArray.FindFirstZero(BitOffset + BitsToSet) == (BitArray.GetNumBits() - PreservedBits))
309 Объявляет — uint32 WordBuffer[] = { 0xffffff00, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0x00ffffff };
310 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8*sizeof(WordBuffer));
312 Объявляет — const uint32 PreservedBits = 8U;
314 Объявляет — const uint32 BitsToSet = 4U;
315 Объявляет — const uint32 BitOffset = BitArray.GetNumBits() - (PreservedBits + BitsToSet);
317 Вызывает BitArray.ClearBits(BitOffset, BitsToSet)
318 Цикл — for (uint32 BitIt = BitOffset; BitIt < (BitOffset + BitsToSet + PreservedBits); ++BitIt)
320   Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(BitIt))
322 Вызывает UE_NET_ASSERT_TRUE(BitArray.FindFirstZero(PreservedBits) == BitOffset)
```

<a id="sym-722390"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 326 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,SetBits)
```

AST · строки 326–404

```
330 Объявляет — uint32 WordBuffer[] = { 0, 0, 0, 0, 0, 0, 0, };
331 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8*sizeof(WordBuffer));
333 Вызывает BitArray.SetBits(0,1)
334 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(0))
335 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(1))
340 Объявляет — uint32 WordBuffer[] = { 0, 0, 0, 0, 0, 0, 0, };
341 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8*sizeof(WordBuffer));
343 Объявляет — const uint32 BitsToSet = 4U;
345 Вызывает BitArray.SetBits(0, BitsToSet)
346 Цикл — for (uint32 BitIt = 0U; BitIt < BitsToSet; ++BitIt)
348   Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(BitIt))
350 Вызывает UE_NET_ASSERT_TRUE(BitArray.FindFirstOne(BitsToSet) == BitArray.InvalidIndex)
355 Объявляет — uint32 WordBuffer[] = { 0, 0, 0, 0, 0, 0, 0, };
356 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8*sizeof(WordBuffer));
358 Объявляет — const uint32 BitsToSet = 35U;
359 Объявляет — const uint32 BitOffset = 0U;
361 Вызывает BitArray.SetBits(0, BitsToSet)
362 Цикл — for (uint32 BitIt = BitOffset; BitIt < (BitOffset + BitsToSet); ++BitIt)
364   Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(BitIt))
366 Вызывает UE_NET_ASSERT_TRUE(BitArray.FindFirstOne(BitOffset + BitsToSet) == BitArray.InvalidIndex)
371 Объявляет — uint32 WordBuffer[] = { 0x000000ff, 0, 0, 0, 0, 0, 0xff000000 };
372 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8*sizeof(WordBuffer));
374 Объявляет — const uint32 PreservedBits = 8U;
376 Объявляет — const uint32 BitsToSet = 4U;
377 Объявляет — const uint32 BitOffset = PreservedBits;
379 Вызывает BitArray.SetBits(BitOffset, BitsToSet)
380 Цикл — for (uint32 BitIt = 0U; BitIt < (BitOffset + BitsToSet); ++BitIt)
382   Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(BitIt))
384 Вызывает UE_NET_ASSERT_TRUE(BitArray.FindFirstOne(BitOffset + BitsToSet) == (BitArray.GetNumBits() - PreservedBits))
389 Объявляет — uint32 WordBuffer[] = { 0x000000ff, 0, 0, 0, 0, 0, 0xff000000 };
390 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8*sizeof(WordBuffer));
392 Объявляет — const uint32 PreservedBits = 8U;
394 Объявляет — const uint32 BitsToSet = 4U;
395 Объявляет — const uint32 BitOffset = BitArray.GetNumBits() - (PreservedBits + BitsToSet);
397 Вызывает BitArray.SetBits(BitOffset, BitsToSet)
398 Цикл — for (uint32 BitIt = BitOffset; BitIt < (BitOffset + BitsToSet + PreservedBits); ++BitIt)
400   Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(BitIt))
402 Вызывает UE_NET_ASSERT_TRUE(BitArray.FindFirstOne(PreservedBits) == BitOffset)
```

<a id="sym-722391"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 407 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,SetBitValue)
```

AST · строки 407–416

```
409 Объявляет — uint32 WordBuffer[] = { 0, 0, 0, 0, 0, 0, 0, };
410 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8 * sizeof(WordBuffer));
411 Объявляет — constexpr uint32 TestBitIndex = 75;
412 Вызывает BitArray.SetBitValue(TestBitIndex, true)
413 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(TestBitIndex))
414 Вызывает BitArray.SetBitValue(TestBitIndex, false)
415 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(TestBitIndex))
```

<a id="sym-722392"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 418 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,ClearBit)
```

AST · строки 418–426

```
420 Объявляет — uint32 WordBuffer[] = { 0, 0, 0, 0, 0, 0, 0, };
421 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8 * sizeof(WordBuffer));
422 Объявляет — constexpr uint32 TestBitIndex = 75;
423 Вызывает BitArray.SetBit(TestBitIndex)
424 Вызывает BitArray.ClearBit(TestBitIndex)
425 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(TestBitIndex))
```

<a id="sym-722393"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 428 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,OrBitValue)
```

AST · строки 428–483

```
430 Объявляет — uint32 WordBuffer[] = { ~(0U), 0U, 0xAAAA };
431 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8 * sizeof(WordBuffer));
435 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(0, 32), 32U)
437 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(1))
438 Вызывает BitArray.OrBitValue(1, true)
439 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(1))
441 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(0, 32), 32U)
443 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(2))
444 Вызывает BitArray.OrBitValue(2, false)
445 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(2))
447 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(0, 32), 32U)
452 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(32, 32), 0U)
454 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(33))
455 Вызывает BitArray.OrBitValue(33, true)
456 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(33))
458 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(32, 32), 1U)
460 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(34))
461 Вызывает BitArray.OrBitValue(34, false)
462 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(34))
464 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(32, 32), 1U)
469 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(64, 32), 8U)
471 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(65))
472 Вызывает BitArray.OrBitValue(65, true)
473 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(65))
475 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(64, 32), 8U)
477 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(66))
478 Вызывает BitArray.OrBitValue(66, true)
479 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(66))
481 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(64, 32), 9U)
```

<a id="sym-722394"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 485 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,AndBitValue)
```

AST · строки 485–546

```
487 Объявляет — uint32 WordBuffer[] = { ~(0U), 0U, 0xAAAA };
488 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 8 * sizeof(WordBuffer));
492 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(0, 32), 32U)
494 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(1))
495 Вызывает BitArray.AndBitValue(1, true)
496 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(1))
498 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(0, 32), 32U)
500 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(2))
501 Вызывает BitArray.AndBitValue(2, false)
502 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(2))
504 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(0, 32), 31U)
509 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(32, 32), 0U)
511 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(33))
512 Вызывает BitArray.AndBitValue(33, true)
513 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(33))
515 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(32, 32), 0U)
517 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(34))
518 Вызывает BitArray.AndBitValue(34, false)
519 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(34))
521 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(32, 32), 0U)
526 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(64, 32), 8U)
528 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(64))
529 Вызывает BitArray.AndBitValue(64, true)
530 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(64))
532 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(64, 32), 8U)
534 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(65))
535 Вызывает BitArray.AndBitValue(65, true)
536 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(65))
538 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(64, 32), 8U)
540 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetBit(65))
541 Вызывает BitArray.AndBitValue(65, false)
542 Вызывает UE_NET_ASSERT_FALSE(BitArray.GetBit(65))
544 Вызывает UE_NET_ASSERT_EQ(BitArray.CountSetBits(64, 32), 7U)
```

<a id="sym-722395"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 547 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,GetSetBit)
```

AST · строки 547–591

```
550 Объявляет — uint32 ExpectedWordBuffer = 0xaebecede;
551 Объявляет — uint32 DstWordBuffer = ExpectedWordBuffer;
553 Объявляет — const FNetBitArrayView SrcBitArray(&ExpectedWordBuffer, 32);
554 Объявляет — FNetBitArrayView DstBitArray(&DstWordBuffer, 32);
555 Вызывает DstBitArray.ClearAllBits()
557 Вызывает UE_NET_ASSERT_FALSE(DstBitArray.IsAnyBitSet())
559 Цикл — for (uint32 It=0; It < 32; ++It)
561   Если (SrcBitArray.GetBit(It))
563     Вызывает DstBitArray.SetBit(It)
567 Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer, DstWordBuffer)
571 Объявляет — uint32 ExpectedWordBuffer[] = { 0xaebecede, 0xa0000001, 0x10101010, 0x1 };
572 Объявляет — uint32 DstWordBuffer[]= { 0xaebecede, 0xa0000001, 0x10101010, 0x1 };
574 Объявляет — const FNetBitArrayView SrcBitArray(ExpectedWordBuffer, 128);
575 Объявляет — FNetBitArrayView DstBitArray(DstWordBuffer, 128);
576 Вызывает DstBitArray.ClearAllBits()
578 Вызывает UE_NET_ASSERT_FALSE(DstBitArray.IsAnyBitSet())
580 Цикл — for (uint32 It=0; It < 128; ++It)
582   Если (SrcBitArray.GetBit(It))
584     Вызывает DstBitArray.SetBit(It)
588 Вызывает UE_NET_ASSERT_TRUE(FMemory::Memcmp(ExpectedWordBuffer, DstWordBuffer, sizeof(ExpectedWordBuffer)) == 0)
```

<a id="sym-722396"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 593 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,TestFindFirstZero)
```

AST · строки 593–626

```
597 Объявляет — uint32 WordBuffer[] = { 0x00, 0x00, 0x00, };
598 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
600 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(), 0U)
605 Объявляет — uint32 WordBuffer[] = { 0x03, 0x00, 0x00, };
606 Объявляет — FNetBitArrayView BitArray(WordBuffer, 2U);
608 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(), BitArray.InvalidIndex)
613 Объявляет — uint32 WordBuffer[] = { 0xFE, 0xEF, 0xEE, };
614 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
616 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(), 0U)
621 Объявляет — uint32 WordBuffer[] = { 0xFFFFFFFFU, 0xFFFFFFFFU, 0xFF0FFFFFU, };
622 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
624 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(), 84U)
```

<a id="sym-722397"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 628 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,TestFindFirstOne)
```

AST · строки 628–669

```
632 Объявляет — uint32 WordBuffer[] = { 0x00, 0x00, 0x00, };
633 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
635 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(), BitArray.InvalidIndex)
640 Объявляет — uint32 WordBuffer[] = { 0xFFFFFFF0U, 0xFFFFFFFFU, 0xFFFFFFFFU, };
641 Объявляет — FNetBitArrayView BitArray(WordBuffer, 4U, FNetBitArrayView::NoResetNoValidate);
643 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(), BitArray.InvalidIndex)
648 Объявляет — uint32 WordBuffer[] = { 0xFFFFFFFFU, 0xFFFFFFFFU, 0xFFFFFFFFU, };
649 Объявляет — FNetBitArrayView BitArray(WordBuffer, 9U, FNetBitArrayView::NoResetNoValidate);
651 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(), 0U)
656 Объявляет — uint32 WordBuffer[] = { 0xF0, 0xEF, 0x0F, };
657 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
659 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(), 4U)
664 Объявляет — uint32 WordBuffer[] = { 0x00000000, 0x00300000U, 0x00000000, };
665 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
667 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(), 52U)
```

<a id="sym-722398"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 671 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,TestFindFirstZeroFromIndex)
```

AST · строки 671–714

```
675 Объявляет — uint32 WordBuffer[] = { 0x00, 0x00, 0x00, };
676 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
678 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(0), 0U)
679 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(BitArray.GetNumBits() - 1U), BitArray.GetNumBits() - 1U)
682 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(~0U), BitArray.InvalidIndex)
687 Объявляет — uint32 WordBuffer[] = { 0x03, 0x00, 0x00, };
688 Объявляет — FNetBitArrayView BitArray(WordBuffer, 2U);
690 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(0), BitArray.InvalidIndex)
691 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(1), BitArray.InvalidIndex)
692 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(2), BitArray.InvalidIndex)
697 Объявляет — uint32 WordBuffer[] = { 0xFE, 0xEF, 0xEE, };
698 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
700 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(0), 0U)
701 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(1), 8U)
702 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(32), 36U)
707 Объявляет — uint32 WordBuffer[] = { 0xFFFFFFFFU, 0xFFFFFFFFU, 0xFF0FFFFFU, };
708 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
710 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(0), 84U)
711 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(84), 84U)
712 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstZero(88), BitArray.InvalidIndex)
```

<a id="sym-722399"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 716 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,TestFindFirstOneFromIndex)
```

AST · строки 716–766

```
720 Объявляет — uint32 WordBuffer[] = { 0x00, 0x00, 0x00, };
721 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
723 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(0), BitArray.InvalidIndex)
724 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(64), BitArray.InvalidIndex)
725 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(~0U), BitArray.InvalidIndex)
730 Объявляет — uint32 WordBuffer[] = { 0xFFFFFFF0U, 0xFFFFFFFFU, 0xFFFFFFFFU, };
731 Объявляет — FNetBitArrayView BitArray(WordBuffer, 4U, FNetBitArrayView::NoResetNoValidate);
733 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(0), BitArray.InvalidIndex)
734 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(BitArray.GetNumBits()), BitArray.InvalidIndex)
739 Объявляет — uint32 WordBuffer[] = { 0xFFFFFFFFU, 0xFFFFFFFFU, 0xFFFFFFFFU, };
740 Объявляет — FNetBitArrayView BitArray(WordBuffer, 9U, FNetBitArrayView::NoResetNoValidate);
742 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(0), 0U)
743 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(8), 8U)
744 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(9), BitArray.InvalidIndex)
749 Объявляет — uint32 WordBuffer[] = { 0xF0, 0xEF, 0x0F, };
750 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
752 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(0), 4U)
753 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(36), 37U)
758 Объявляет — uint32 WordBuffer[] = { 0x00000000, 0x00300000U, 0x00000000, };
759 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
761 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(0), 52U)
762 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(32), 52U)
763 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(52), 52U)
764 Вызывает UE_NET_ASSERT_EQ(BitArray.FindFirstOne(100), BitArray.InvalidIndex)
```

<a id="sym-722400"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 768 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,TestFindLastZero)
```

AST · строки 768–820

```
772 Объявляет — uint32 WordBuffer[] = { 0x00, 0x00, 0x00, };
773 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
775 Вызывает UE_NET_ASSERT_EQ(BitArray.FindLastZero(), BitArray.GetNumBits() - 1U)
780 Объявляет — uint32 WordBuffer[] = { 0x03 };
781 Объявляет — FNetBitArrayView BitArray(WordBuffer, 2U);
783 Вызывает UE_NET_ASSERT_EQ(BitArray.FindLastZero(), BitArray.InvalidIndex)
788 Объявляет — uint32 WordBuffer[] = { 0xFFFFFFFFU, 0xFFFCCFFFU, 0xFFFFFFFFU, };
789 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
791 Вызывает UE_NET_ASSERT_EQ(BitArray.FindLastZero(), 49U)
796 Объявляет — uint32 WordBuffer[] = { 0x0 };
797 Объявляет — FNetBitArrayView BitArray(WordBuffer, 31);
800 Вызывает UE_NET_ASSERT_LT(BitArray.FindLastZero(), 31U)
801 Вызывает UE_NET_ASSERT_EQ(BitArray.FindLastZero(), 30U)
806 Объявляет — uint32 WordBuffer[] = { 0x40000000 };
807 Объявляет — FNetBitArrayView BitArray(WordBuffer, 31);
809 Вызывает UE_NET_ASSERT_EQ(BitArray.FindLastZero(), 29U)
814 Объявляет — uint32 WordBuffer[] = { 0x7fffffff };
815 Объявляет — FNetBitArrayView BitArray(WordBuffer, 31);
817 Вызывает UE_NET_ASSERT_EQ(BitArray.FindLastZero(), BitArray.InvalidIndex)
```

<a id="sym-722401"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 822 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,TestFindLastOne)
```

AST · строки 822–855

```
826 Объявляет — uint32 WordBuffer[] = { 0x00, 0x00, 0x00, };
827 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
829 Вызывает UE_NET_ASSERT_EQ(BitArray.FindLastOne(), BitArray.InvalidIndex)
834 Объявляет — uint32 WordBuffer[] = { (1U << 9U) - 1U, 0x00, 0x00, };
835 Объявляет — FNetBitArrayView BitArray(WordBuffer, 9U, FNetBitArrayView::NoResetNoValidate);
837 Вызывает UE_NET_ASSERT_EQ(BitArray.FindLastOne(), BitArray.GetNumBits() - 1U)
842 Объявляет — uint32 WordBuffer[] = { 0xF0, 0xEF, 0x0FFFFFFFU, };
843 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
845 Вызывает UE_NET_ASSERT_EQ(BitArray.FindLastOne(), 91U)
850 Объявляет — uint32 WordBuffer[] = { 0x00000000, 0x00030000U, 0x00000000, };
851 Объявляет — FNetBitArrayView BitArray(WordBuffer, sizeof(WordBuffer)*8);
853 Вызывает UE_NET_ASSERT_EQ(BitArray.FindLastOne(), 49U)
```

<a id="sym-722402"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 857 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,TestForEachSet)
```

AST · строки 857–1059

```
859 Операция — struct FCollectSetBitsFunctor { void operator()(uint32 Index) { Invoked.Add(Index); } TArray<uint32> Invoked; }
868 Объявляет — uint32 SingleWordBuffer = 0xffffff00;
869 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 8, FNetBitArrayView::NoResetNoValidate);
871 Объявляет — FCollectSetBitsFunctor Functor;
873 Вызывает BitArray.ForAllSetBits(Functor)
874 Вызывает UE_NET_ASSERT_EQ(0, Functor.Invoked.Num())
876 Вызывает Functor.Invoked.Reset()
877 Вызывает BitArray.ForAllUnsetBits(Functor)
878 Вызывает UE_NET_ASSERT_EQ(8, Functor.Invoked.Num())
883 Объявляет — uint32 SingleWordBuffer = 0xa0000000;
884 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 32);
886 Объявляет — FCollectSetBitsFunctor Functor;
888 Вызывает BitArray.ForAllSetBits(Functor)
889 Вызывает UE_NET_ASSERT_EQ(2, Functor.Invoked.Num())
891 Вызывает Functor.Invoked.Reset()
892 Вызывает BitArray.ForAllUnsetBits(Functor)
893 Вызывает UE_NET_ASSERT_EQ(30, Functor.Invoked.Num())
898 Объявляет — uint32 SingleWordBuffer = 0x80000001;
899 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 32);
901 Объявляет — FCollectSetBitsFunctor Functor;
903 Вызывает BitArray.ForAllSetBits(Functor)
904 Вызывает UE_NET_ASSERT_EQ(2, Functor.Invoked.Num())
905 Вызывает UE_NET_ASSERT_EQ(0u, Functor.Invoked[0])
906 Вызывает UE_NET_ASSERT_EQ(31u, Functor.Invoked[1])
911 Объявляет — uint32 SingleWordBuffer = 0x7FFFFFFE;
912 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 32);
914 Объявляет — FCollectSetBitsFunctor Functor;
916 Вызывает BitArray.ForAllUnsetBits(Functor)
917 Вызывает UE_NET_ASSERT_EQ(2, Functor.Invoked.Num())
918 Вызывает UE_NET_ASSERT_EQ(0u, Functor.Invoked[0])
919 Вызывает UE_NET_ASSERT_EQ(31u, Functor.Invoked[1])
924 Объявляет — uint32 SingleWordBuffer = 0xffffffff;
925 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 32);
927 Объявляет — FCollectSetBitsFunctor Functor;
928 Вызывает BitArray.ForAllSetBits(Functor)
930 Вызывает UE_NET_ASSERT_EQ(32, Functor.Invoked.Num())
935 Объявляет — uint32 SingleWordBuffer = 0x00000000;
936 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 32);
938 Объявляет — FCollectSetBitsFunctor Functor;
939 Вызывает BitArray.ForAllUnsetBits(Functor)
941 Вызывает UE_NET_ASSERT_EQ(32, Functor.Invoked.Num())
946 Объявляет — const uint32 IndicesToTest[] = { 1, 31, 32, 34, 35, 36, 37, 64, 65, 66, 126 };
947 Объявляет — const uint32 ExpectedNumBitsSet = UE_ARRAY_COUNT(IndicesToTest);
949 Объявляет — uint32 WordBuffer[32] = { 0 };
951 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 127);
953 Цикл — for (uint32 It = 0; It < ExpectedNumBitsSet; ++It)
955   Вызывает BitArray.SetBit(IndicesToTest[It])
958 Объявляет — FCollectSetBitsFunctor Functor;
959 Вызывает BitArray.ForAllSetBits(Functor)
961 Вызывает UE_NET_ASSERT_EQ(ExpectedNumBitsSet, (uint32)Functor.Invoked.Num())
963 Цикл — for (uint32 It = 0; It < ExpectedNumBitsSet; ++It)
965   Вызывает UE_NET_ASSERT_EQ(IndicesToTest[It], Functor.Invoked[It])
971 Объявляет — const uint32 IndicesToTest[] = { 1, 31, 32, 34, 35, 36, 37, 64, 65, 66, 126 };
972 Объявляет — const uint32 ExpectedNumBitsSet = UE_ARRAY_COUNT(IndicesToTest);
974 Объявляет — uint32 WordBuffer[32] = { 0 };
976 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], 127);
977 Вызывает BitArray.SetAllBits()
979 Цикл — for (uint32 It = 0; It < ExpectedNumBitsSet; ++It)
981   Вызывает BitArray.SetBitValue(IndicesToTest[It], false)
984 Объявляет — FCollectSetBitsFunctor Functor;
985 Вызывает BitArray.ForAllUnsetBits(Functor)
987 Вызывает UE_NET_ASSERT_EQ(ExpectedNumBitsSet, (uint32)Functor.Invoked.Num())
989 Цикл — for (uint32 It = 0; It < ExpectedNumBitsSet; ++It)
991   Вызывает UE_NET_ASSERT_EQ(IndicesToTest[It], Functor.Invoked[It])
997 Объявляет — uint32 SingleWordBuffer = 0xffffffff;
998 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 32);
1000 Объявляет — FCollectSetBitsFunctor FunctorOne;
1001 Вызывает BitArray.ForAllSetBitsInRange(0, 31, FunctorOne)
1003 Вызывает UE_NET_ASSERT_EQ(32, FunctorOne.Invoked.Num())
1005 Объявляет — FCollectSetBitsFunctor FunctorTwo;
1006 Вызывает BitArray.ForAllSetBitsInRange(0, 15, FunctorTwo)
1008 Вызывает UE_NET_ASSERT_EQ(16, FunctorTwo.Invoked.Num())
1010 Объявляет — FCollectSetBitsFunctor FunctorThree;
1011 Вызывает BitArray.ForAllSetBitsInRange(16, 31, FunctorThree)
1013 Вызывает UE_NET_ASSERT_EQ(16, FunctorThree.Invoked.Num())
1018 Объявляет — uint32 SingleWordBuffer = 0x00000000;
1019 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 32);
1021 Объявляет — FCollectSetBitsFunctor Functor;
1022 Вызывает BitArray.ForAllSetBitsInRange(0, 31, Functor)
1024 Вызывает UE_NET_ASSERT_EQ(0, Functor.Invoked.Num())
1029 Объявляет — uint32 SingleWordBuffer = 0xffff0000;
1030 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 32);
1032 Объявляет — FCollectSetBitsFunctor Functor;
1033 Вызывает BitArray.ForAllSetBitsInRange(0, 31, Functor)
1035 Вызывает UE_NET_ASSERT_EQ(16, Functor.Invoked.Num())
1040 Объявляет — uint32 SingleWordBuffer = 0xaaaaaaaa;
1041 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 32);
1043 Объявляет — FCollectSetBitsFunctor Functor;
1044 Вызывает BitArray.ForAllSetBitsInRange(0, 31, Functor)
1046 Вызывает UE_NET_ASSERT_EQ(16, Functor.Invoked.Num())
1051 Объявляет — uint64 DoubleWordBuffer = 0xaaaaaaaaaaaaaaaa;
1052 Объявляет — FNetBitArrayView BitArray(reinterpret_cast<uint32*>(&DoubleWordBuffer), 64);
1054 Объявляет — FCollectSetBitsFunctor Functor;
1055 Вызывает BitArray.ForAllSetBitsInRange(20, 39, Functor)
1057 Вызывает UE_NET_ASSERT_EQ(10, Functor.Invoked.Num())
```

<a id="sym-722403"></a>

## UE::Net::Private::UE_NET_TEST::FCollectSetBitsFunctor::operator ()

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 861 · function

```
void UE::Net::Private::UE_NET_TEST::FCollectSetBitsFunctor::operator ()(uint32 Index)
```

Передаёт управление Invoked.Add с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 861–861

```
861 Вызывает Invoked.Add(Index)
```

<a id="sym-722404"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1061 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,TestForAllSetBitsMultiple)
```

AST · строки 1061–1108

```
1063 Операция — struct FCollectSetBitsFunctor { void operator()(uint32 Index) { Invoked.Add(Index); } TArray<uint32> Invoked; }
1069 Объявляет — auto TestOp = []<typename WordOp1, typename WordOp2>(WordOp1 Op1, WordOp2 Op2) -> TTuple<int32, int32> { uint32 BufferA = 0xFFFFFFFF; FNetBitArrayView BitArrayA(&BufferA, 32, FNetBitArrayView::NoResetNoValidate); uint32 BufferB = 0xAAAAAAAA; FNetBitArrayView BitArrayB(&BufferB, 32, FNetBitArrayView::NoResetNoValidate); uint32 BufferC = 0x00000000; FNetBitArrayView BitArrayC(&BufferC, 32, FNetBitArrayView::NoResetNoValidate); FCollectSetBitsFunctor Functor; FNetBitArrayView::ForAllSetBitsMultiple(BitArrayA, Op1, BitArrayB, Op2, BitArrayC, Functor); const uint32 FinalWord = Op1(BufferA, Op2(BufferB, BufferC)); const int32 ExpectedBits = FMath::CountBits(FinalWord); return TTuple<int32, int32>(ExpectedBits, Functor.Invoked.Num()); };
1090 Объявляет — auto Result = TestOp(FNetBitArrayView::AndOp, FNetBitArrayView::OrOp);
1091 Вызывает UE_NET_ASSERT_EQ(Result.Get<0>(), Result.Get<1>())
1095 Объявляет — auto Result = TestOp(FNetBitArrayView::AndNotOp, FNetBitArrayView::OrOp);
1096 Вызывает UE_NET_ASSERT_EQ(Result.Get<0>(), Result.Get<1>())
1100 Объявляет — auto Result = TestOp(FNetBitArrayView::XorOp, FNetBitArrayView::OrOp);
1101 Вызывает UE_NET_ASSERT_EQ(Result.Get<0>(), Result.Get<1>())
1105 Объявляет — auto Result = TestOp(FNetBitArrayView::OrOp, FNetBitArrayView::AndOp);
1106 Вызывает UE_NET_ASSERT_EQ(Result.Get<0>(), Result.Get<1>())
```

<a id="sym-722405"></a>

## UE::Net::Private::UE_NET_TEST::FCollectSetBitsFunctor::operator ()

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1065 · function

```
void UE::Net::Private::UE_NET_TEST::FCollectSetBitsFunctor::operator ()(uint32 Index)
```

Передаёт управление Invoked.Add с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 1065–1065

```
1065 Вызывает Invoked.Add(Index)
```

<a id="sym-722406"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1110 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,TestGetSetBitIndices)
```

AST · строки 1110–1229

```
1112 Объявляет — constexpr uint32 OOBValue = ~0U;
1116 Объявляет — uint32 SingleWordBuffer = 0xffffff00;
1117 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 8, FNetBitArrayView::NoResetNoValidate);
1119 Объявляет — uint32 Indices[1];
1120 Цикл — for (uint32 StartOffset = 0; StartOffset < BitArray.GetNumBits(); ++StartOffset)
1122   Объявляет — const uint32 IndexCount = BitArray.GetSetBitIndices(StartOffset, ~0U, Indices, 1);
1123   Вызывает UE_NET_ASSERT_EQ(IndexCount, 0U)
1129 Объявляет — uint32 SingleWordBuffer = 0x40000001;
1130 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 32);
1132 Объявляет — uint32 Indices[3] = {OOBValue, OOBValue, OOBValue};
1135 Объявляет — const uint32 IndexCount = BitArray.GetSetBitIndices(0U, 0U, Indices, 1);
1136 Вызывает UE_NET_ASSERT_EQ(IndexCount, 0U)
1138 Вызывает UE_NET_ASSERT_EQ(Indices[0], OOBValue)
1142 Объявляет — const uint32 IndexCount = BitArray.GetSetBitIndices(BitArray.GetNumBits() - 1U, 0U, Indices, 1);
1143 Вызывает UE_NET_ASSERT_EQ(IndexCount, 0U)
1145 Вызывает UE_NET_ASSERT_EQ(Indices[0], OOBValue)
1148 Объявляет — const uint32 IndexCount = BitArray.GetSetBitIndices(0U, 1U, Indices, 1);
1149 Вызывает UE_NET_ASSERT_EQ(IndexCount, 1U)
1150 Вызывает UE_NET_ASSERT_EQ(Indices[0], 0U)
1152 Вызывает UE_NET_ASSERT_EQ(Indices[1], OOBValue)
1156 Объявляет — const uint32 IndexCount = BitArray.GetSetBitIndices(0U, 30U, Indices, 2);
1157 Вызывает UE_NET_ASSERT_EQ(IndexCount, 1U)
1158 Вызывает UE_NET_ASSERT_EQ(Indices[0], 0U)
1160 Вызывает UE_NET_ASSERT_EQ(Indices[2], OOBValue)
1164 Объявляет — const uint32 IndexCount = BitArray.GetSetBitIndices(1U, ~0U, Indices, 2);
1165 Вызывает UE_NET_ASSERT_EQ(IndexCount, 1U)
1166 Вызывает UE_NET_ASSERT_EQ(Indices[0], 30U)
1168 Вызывает UE_NET_ASSERT_EQ(Indices[2], OOBValue)
1172 Объявляет — const uint32 IndexCount = BitArray.GetSetBitIndices(0U, ~0U, Indices, 2);
1173 Вызывает UE_NET_ASSERT_EQ(IndexCount, 2U)
1174 Вызывает UE_NET_ASSERT_EQ(Indices[0], 0U)
1175 Вызывает UE_NET_ASSERT_EQ(Indices[1], 30U)
1177 Вызывает UE_NET_ASSERT_EQ(Indices[2], OOBValue)
1183 Объявляет — const uint32 IndicesToTest[] = { 1, 31, 32, 34, 35, 36, 37, 64, 65, 66, 162 };
1184 Объявляет — const uint32 ExpectedNumBitsSet = UE_ARRAY_COUNT(IndicesToTest);
1185 Объявляет — uint32 Indices[UE_ARRAY_COUNT(IndicesToTest) + 2];
1187 Объявляет — uint32 WordBuffer[32] = {};
1188 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], IndicesToTest[ExpectedNumBitsSet - 1U] + 1U);
1189 Цикл — for (uint32 It = 0; It < ExpectedNumBitsSet; ++It)
1191   Вызывает BitArray.SetBit(IndicesToTest[It])
1192   Записывает в Indices[It] значение OOBValue
1194 Записывает в Indices[UE_ARRAY_COUNT(Indices) - 2] значение OOBValue
1195 Записывает в Indices[UE_ARRAY_COUNT(Indices) - 1] значение OOBValue
1199 Объявляет — const uint32 IndexCount = BitArray.GetSetBitIndices(96U, 64U, Indices, 1);
1200 Вызывает UE_NET_ASSERT_EQ(IndexCount, 0U)
1202 Вызывает UE_NET_ASSERT_EQ(Indices[1], OOBValue)
1207 Объявляет — const uint32 IndexCount = BitArray.GetSetBitIndices(8U, 57U, Indices, 9);
1208 Вызывает UE_NET_ASSERT_EQ(IndexCount, 7U)
1209 Вызывает UE_NET_ASSERT_EQ(Indices[0], 31U)
1210 Вызывает UE_NET_ASSERT_EQ(Indices[1], 32U)
1211 Вызывает UE_NET_ASSERT_EQ(Indices[2], 34U)
1212 Вызывает UE_NET_ASSERT_EQ(Indices[3], 35U)
1213 Вызывает UE_NET_ASSERT_EQ(Indices[4], 36U)
1214 Вызывает UE_NET_ASSERT_EQ(Indices[5], 37U)
1215 Вызывает UE_NET_ASSERT_EQ(Indices[6], 64U)
1217 Вызывает UE_NET_ASSERT_EQ(Indices[9], OOBValue)
1222 Объявляет — const uint32 IndexCount = BitArray.GetSetBitIndices(0U, ~0U, Indices, ExpectedNumBitsSet + 1);
1223 Вызывает UE_NET_ASSERT_EQ(IndexCount, ExpectedNumBitsSet)
1224 Вызывает UE_NET_ASSERT_EQ(0, FMemory::Memcmp(IndicesToTest, Indices, ExpectedNumBitsSet*sizeof(*Indices)))
1226 Вызывает UE_NET_ASSERT_EQ(Indices[ExpectedNumBitsSet + 1], OOBValue)
```

<a id="sym-722407"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1231 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,TestCountSetBits)
```

AST · строки 1231–1318

```
1233 Объявляет — constexpr uint32 OOBValue = ~0U;
1237 Объявляет — uint32 SingleWordBuffer = 0xffffff00;
1238 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 8, FNetBitArrayView::NoResetNoValidate);
1240 Цикл — for (uint32 StartOffset = 0, EndOffset = BitArray.GetNumBits(); StartOffset < EndOffset; ++StartOffset)
1242   Объявляет — const uint32 SetBitCount = BitArray.CountSetBits(StartOffset);
1243   Вызывает UE_NET_ASSERT_EQ(SetBitCount, 0U)
1249 Объявляет — uint32 SingleWordBuffer = 0x40000001;
1250 Объявляет — FNetBitArrayView BitArray(&SingleWordBuffer, 32);
1252 Объявляет — uint32 Indices[3] = {OOBValue, OOBValue, OOBValue};
1255 Объявляет — const uint32 SetBitCount = BitArray.CountSetBits(0U, 0U);
1256 Вызывает UE_NET_ASSERT_EQ(SetBitCount, 0U)
1258 Вызывает UE_NET_ASSERT_EQ(Indices[0], OOBValue)
1262 Объявляет — const uint32 SetBitCount = BitArray.CountSetBits(BitArray.GetNumBits() - 1U, 0U);
1263 Вызывает UE_NET_ASSERT_EQ(SetBitCount, 0U)
1265 Вызывает UE_NET_ASSERT_EQ(Indices[0], OOBValue)
1268 Объявляет — const uint32 SetBitCount = BitArray.CountSetBits(0U, 1U);
1269 Вызывает UE_NET_ASSERT_EQ(SetBitCount, 1U)
1273 Объявляет — const uint32 SetBitCount = BitArray.CountSetBits(0U, 30U);
1274 Вызывает UE_NET_ASSERT_EQ(SetBitCount, 1U)
1278 Объявляет — const uint32 SetBitCount = BitArray.CountSetBits(1U, ~0U);
1279 Вызывает UE_NET_ASSERT_EQ(SetBitCount, 1U)
1283 Объявляет — const uint32 SetBitCount = BitArray.CountSetBits(0U, ~0U);
1284 Вызывает UE_NET_ASSERT_EQ(SetBitCount, 2U)
1290 Объявляет — const uint32 IndicesToTest[] = { 1, 31, 32, 34, 35, 36, 37, 64, 65, 66, 162, };
1291 Объявляет — const uint32 ExpectedNumBitsSet = UE_ARRAY_COUNT(IndicesToTest);
1293 Объявляет — uint32 WordBuffer[32] = {};
1294 Объявляет — FNetBitArrayView BitArray(&WordBuffer[0], IndicesToTest[ExpectedNumBitsSet - 1U] + 1U);
1295 Цикл — for (uint32 It = 0; It < ExpectedNumBitsSet; ++It)
1297   Вызывает BitArray.SetBit(IndicesToTest[It])
1302 Объявляет — const uint32 SetBitCount = BitArray.CountSetBits(96U, 64U);
1303 Вызывает UE_NET_ASSERT_EQ(SetBitCount, 0U)
1308 Объявляет — const uint32 SetBitCount = BitArray.CountSetBits(8U, 57U);
1309 Вызывает UE_NET_ASSERT_EQ(SetBitCount, 7U)
1314 Объявляет — const uint32 SetBitCount = BitArray.CountSetBits();
1315 Вызывает UE_NET_ASSERT_EQ(SetBitCount, ExpectedNumBitsSet)
```

<a id="sym-722408"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1320 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,Or)
```

AST · строки 1320–1387

```
1322 Объявляет — auto&& WordOp = FNetBitArrayView::OrOp;
1326 Объявляет — const uint32 ExpectedSingleWordBuffer = 0x0000ffff;
1327 Объявляет — uint32 SingleWordBufferA = 0xfefe;
1328 Объявляет — uint32 SingleWordBufferB = 0x1111;
1330 Объявляет — FNetBitArrayView BitArrayA(&SingleWordBufferA, 16);
1331 Объявляет — const FNetBitArrayView BitArrayB(&SingleWordBufferB, 16);
1333 Вызывает BitArrayA.Combine(BitArrayB, WordOp)
1335 Вызывает UE_NET_ASSERT_EQ(ExpectedSingleWordBuffer, SingleWordBufferA)
1340 Объявляет — const uint32 ExpectedSingleWordBuffer = 0xffffffff;
1341 Объявляет — uint32 SingleWordBufferA = 0xfefefefe;
1342 Объявляет — uint32 SingleWordBufferB = 0x11111111;
1344 Объявляет — FNetBitArrayView BitArrayA(&SingleWordBufferA, 32);
1345 Объявляет — const FNetBitArrayView BitArrayB(&SingleWordBufferB, 32);
1347 Вызывает BitArrayA.Combine(BitArrayB, WordOp)
1349 Вызывает UE_NET_ASSERT_EQ(ExpectedSingleWordBuffer, SingleWordBufferA)
1354 Объявляет — const uint32 ExpectedWordBuffer[] = { 1u, 2u, 3u, 4u };
1355 Объявляет — uint32 WordBufferA[] = { 0, 0, 0, 0 };
1356 Объявляет — uint32 WordBufferB[] = { 1, 2, 3, 4 };
1358 Объявляет — FNetBitArrayView BitArrayA(&WordBufferA[0], 128);
1359 Объявляет — const FNetBitArrayView BitArrayB(&WordBufferB[0], 128);
1361 Вызывает BitArrayA.Combine(BitArrayB, WordOp)
1363 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(ExpectedWordBuffer); ++it)
1365   Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[it], WordBufferA[it])
1371 Объявляет — const uint32 ExpectedWordBuffer[] = { 0x0011, 0x0110, 0x1100, 0x1001 };
1372 Объявляет — uint32 WordBufferA[] = { 0x0000, 0x0000, 0x0000, 0x0000 };
1373 Объявляет — uint32 WordBufferB[] = { 0x0001, 0x0010, 0x0100, 0x1000 };
1374 Объявляет — uint32 WordBufferC[] = { 0x0010, 0x0100, 0x1000, 0x0001 };
1376 Объявляет — FNetBitArrayView BitArrayA(&WordBufferA[0], 128);
1377 Объявляет — const FNetBitArrayView BitArrayB(&WordBufferB[0], 128);
1378 Объявляет — const FNetBitArrayView BitArrayC(&WordBufferC[0], 128);
1380 Вызывает BitArrayA.CombineMultiple(WordOp, BitArrayB, WordOp, BitArrayC)
1382 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(ExpectedWordBuffer); ++it)
1384   Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[it], WordBufferA[it])
```

<a id="sym-722409"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1389 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,And)
```

AST · строки 1389–1456

```
1391 Объявляет — auto&& WordOp = FNetBitArrayView::AndOp;
1395 Объявляет — const uint32 ExpectedSingleWordBuffer = 0x00001111;
1396 Объявляет — uint32 SingleWordBufferA = 0xffff;
1397 Объявляет — uint32 SingleWordBufferB = 0x1111;
1399 Объявляет — FNetBitArrayView BitArrayA(&SingleWordBufferA, 16);
1400 Объявляет — const FNetBitArrayView BitArrayB(&SingleWordBufferB, 16);
1402 Вызывает BitArrayA.Combine(BitArrayB, WordOp)
1404 Вызывает UE_NET_ASSERT_EQ(ExpectedSingleWordBuffer, SingleWordBufferA)
1409 Объявляет — const uint32 ExpectedSingleWordBuffer = 0x11111111;
1410 Объявляет — uint32 SingleWordBufferA = 0xffffffff;
1411 Объявляет — uint32 SingleWordBufferB = 0x11111111;
1413 Объявляет — FNetBitArrayView BitArrayA(&SingleWordBufferA, 32);
1414 Объявляет — const FNetBitArrayView BitArrayB(&SingleWordBufferB, 32);
1416 Вызывает BitArrayA.Combine(BitArrayB, WordOp)
1418 Вызывает UE_NET_ASSERT_EQ(ExpectedSingleWordBuffer, SingleWordBufferA)
1423 Объявляет — const uint32 ExpectedWordBuffer[] = { 1u, 0u, 3u, 0u };
1424 Объявляет — uint32 WordBufferA[] = { 1, 2, 3, 4 };
1425 Объявляет — uint32 WordBufferB[] = { 1, 0, 3, 0 };
1427 Объявляет — FNetBitArrayView BitArrayA(&WordBufferA[0], 128);
1428 Объявляет — const FNetBitArrayView BitArrayB(&WordBufferB[0], 128);
1430 Вызывает BitArrayA.Combine(BitArrayB, WordOp)
1432 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(ExpectedWordBuffer); ++it)
1434   Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[it], WordBufferA[it])
1440 Объявляет — const uint32 ExpectedWordBuffer[] = { 0x0001, 0x0010, 0x0100, 0x1000 };
1441 Объявляет — uint32 WordBufferA[] = { 0x0001, 0x0010, 0x0100, 0x1000 };
1442 Объявляет — uint32 WordBufferB[] = { 0x0001, 0x0010, 0x0100, 0x1000 };
1443 Объявляет — uint32 WordBufferC[] = { 0x0001, 0x0010, 0x0100, 0x1000 };
1445 Объявляет — FNetBitArrayView BitArrayA(&WordBufferA[0], 128);
1446 Объявляет — const FNetBitArrayView BitArrayB(&WordBufferB[0], 128);
1447 Объявляет — const FNetBitArrayView BitArrayC(&WordBufferC[0], 128);
1449 Вызывает BitArrayA.CombineMultiple(WordOp, BitArrayB, WordOp, BitArrayC)
1451 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(ExpectedWordBuffer); ++it)
1453   Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[it], WordBufferA[it])
```

<a id="sym-722410"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1458 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,AndNot)
```

AST · строки 1458–1525

```
1460 Объявляет — auto&& WordOp = FNetBitArrayView::AndNotOp;
1464 Объявляет — const uint32 ExpectedSingleWordBuffer = 0x0000eeee;
1465 Объявляет — uint32 SingleWordBufferA = 0xffff;
1466 Объявляет — uint32 SingleWordBufferB = 0x1111;
1468 Объявляет — FNetBitArrayView BitArrayA(&SingleWordBufferA, 16);
1469 Объявляет — const FNetBitArrayView BitArrayB(&SingleWordBufferB, 16);
1471 Вызывает BitArrayA.Combine(BitArrayB, WordOp)
1473 Вызывает UE_NET_ASSERT_EQ(ExpectedSingleWordBuffer, SingleWordBufferA)
1478 Объявляет — const uint32 ExpectedSingleWordBuffer = 0xeeeeeeee;
1479 Объявляет — uint32 SingleWordBufferA = 0xffffffff;
1480 Объявляет — uint32 SingleWordBufferB = 0x11111111;
1482 Объявляет — FNetBitArrayView BitArrayA(&SingleWordBufferA, 32);
1483 Объявляет — const FNetBitArrayView BitArrayB(&SingleWordBufferB, 32);
1485 Вызывает BitArrayA.Combine(BitArrayB, WordOp)
1487 Вызывает UE_NET_ASSERT_EQ(ExpectedSingleWordBuffer, SingleWordBufferA)
1492 Объявляет — const uint32 ExpectedWordBuffer[] = { 0, 2, 0, 4 };
1493 Объявляет — uint32 WordBufferA[] = { 1, 2, 3, 4 };
1494 Объявляет — uint32 WordBufferB[] = { 1, 0, 3, 0 };
1496 Объявляет — FNetBitArrayView BitArrayA(&WordBufferA[0], 128);
1497 Объявляет — const FNetBitArrayView BitArrayB(&WordBufferB[0], 128);
1499 Вызывает BitArrayA.Combine(BitArrayB, WordOp)
1501 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(ExpectedWordBuffer); ++it)
1503   Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[it], WordBufferA[it])
1509 Объявляет — const uint32 ExpectedWordBuffer[] = { 0xFFFe, 0xFFeF, 0xFeFF, 0xeFFF };
1510 Объявляет — uint32 WordBufferA[] = { 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF };
1511 Объявляет — uint32 WordBufferB[] = { 0x0001, 0x0010, 0x0100, 0x1000 };
1512 Объявляет — uint32 WordBufferC[] = { 0x0000, 0x0000, 0x0000, 0x0000 };
1514 Объявляет — FNetBitArrayView BitArrayA(&WordBufferA[0], 128);
1515 Объявляет — const FNetBitArrayView BitArrayB(&WordBufferB[0], 128);
1516 Объявляет — const FNetBitArrayView BitArrayC(&WordBufferC[0], 128);
1518 Вызывает BitArrayA.CombineMultiple(WordOp, BitArrayB, WordOp, BitArrayC)
1520 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(ExpectedWordBuffer); ++it)
1522   Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[it], WordBufferA[it])
```

<a id="sym-722411"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1527 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,Xor)
```

AST · строки 1527–1594

```
1529 Объявляет — auto&& WordOp = FNetBitArrayView::XorOp;
1533 Объявляет — const uint32 ExpectedSingleWordBuffer = 0x00006666U;
1534 Объявляет — uint32 SingleWordBufferA = 0x3030U;
1535 Объявляет — uint32 SingleWordBufferB = 0x5656U;
1537 Объявляет — FNetBitArrayView BitArrayA(&SingleWordBufferA, 16);
1538 Объявляет — const FNetBitArrayView BitArrayB(&SingleWordBufferB, 16);
1540 Вызывает BitArrayA.Combine(BitArrayB, WordOp)
1542 Вызывает UE_NET_ASSERT_EQ(ExpectedSingleWordBuffer, SingleWordBufferA)
1547 Объявляет — const uint32 ExpectedSingleWordBuffer = 0x66666666U;
1548 Объявляет — uint32 SingleWordBufferA = 0x30303030U;
1549 Объявляет — uint32 SingleWordBufferB = 0x56565656U;
1551 Объявляет — FNetBitArrayView BitArrayA(&SingleWordBufferA, 32);
1552 Объявляет — const FNetBitArrayView BitArrayB(&SingleWordBufferB, 32);
1554 Вызывает BitArrayA.Combine(BitArrayB, WordOp)
1556 Вызывает UE_NET_ASSERT_EQ(ExpectedSingleWordBuffer, SingleWordBufferA)
1561 Объявляет — const uint32 ExpectedWordBuffer[] = { ~0U, 0, ~0U, };
1562 Объявляет — uint32 WordBufferA[] = { 0x00303000U, 0x56565656U, ~0U, };
1563 Объявляет — uint32 WordBufferB[] = { ~0x00303000U, 0x56565656U, 0U, };
1565 Объявляет — FNetBitArrayView BitArrayA(&WordBufferA[0], 96);
1566 Объявляет — const FNetBitArrayView BitArrayB(&WordBufferB[0], 96);
1568 Вызывает BitArrayA.Combine(BitArrayB, WordOp)
1570 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(ExpectedWordBuffer); ++it)
1572   Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[it], WordBufferA[it])
1578 Объявляет — const uint32 ExpectedWordBuffer[] = { 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF };
1579 Объявляет — uint32 WordBufferA[] = { 0xFFee, 0xFeeF, 0xeeFF, 0xeFFe };
1580 Объявляет — uint32 WordBufferB[] = { 0x0001, 0x0010, 0x0100, 0x1000 };
1581 Объявляет — uint32 WordBufferC[] = { 0x0010, 0x0100, 0x1000, 0x0001 };
1583 Объявляет — FNetBitArrayView BitArrayA(&WordBufferA[0], 128);
1584 Объявляет — const FNetBitArrayView BitArrayB(&WordBufferB[0], 128);
1585 Объявляет — const FNetBitArrayView BitArrayC(&WordBufferC[0], 128);
1587 Вызывает BitArrayA.CombineMultiple(WordOp, BitArrayB, WordOp, BitArrayC)
1589 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(ExpectedWordBuffer); ++it)
1591   Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[it], WordBufferA[it])
```

<a id="sym-722412"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1596 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,TestCombineMultiple)
```

AST · строки 1596–1642

```
1598 Объявляет — auto&& FirstWordOp = FNetBitArrayView::OrOp;
1599 Объявляет — auto&& SecondWordOp = FNetBitArrayView::AndOp;
1603 Объявляет — uint32 WordBufferA[] = { 0xFF00, 0xF00F, 0x00FF, 0x0FF0 };
1604 Объявляет — uint32 WordBufferB[] = { 0x0011, 0x0110, 0x1100, 0x1001 };
1605 Объявляет — uint32 WordBufferC[] = { 0x0010, 0x0100, 0x1000, 0x0001 };
1606 Объявляет — const uint32 ExpectedWordBuffer[] = { 0xFF10, 0xF10F, 0x10FF, 0x0FF1 };
1608 Объявляет — FNetBitArrayView BitArrayA(&WordBufferA[0], 128);
1609 Объявляет — const FNetBitArrayView BitArrayB(&WordBufferB[0], 128);
1610 Объявляет — const FNetBitArrayView BitArrayC(&WordBufferC[0], 128);
1612 Вызывает BitArrayA.CombineMultiple(FirstWordOp, BitArrayB, SecondWordOp, BitArrayC)
1614 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(ExpectedWordBuffer); ++it)
1616   Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[it], WordBufferA[it])
1622 Объявляет — uint32 WordBufferA[] = { 0xFF00, 0xF00F, 0x00FF, 0x0FF0 };
1623 Объявляет — uint32 WordBufferB[] = { 0x0011, 0x0110, 0x1100, 0x1001 };
1624 Объявляет — uint32 WordBufferC[] = { 0x0010, 0x0100, 0x1000, 0x0001 };
1625 Объявляет — const uint32 ExpectedWordBuffer[] = { 0xFF10, 0xF10F, 0x10FF, 0x0FF1 };
1627 Объявляет — FNetBitArray BitArrayA, BitArrayB, BitArrayC;
1628 Вызывает BitArrayA.Init(128)
1629 Вызывает BitArrayB.Init(128)
1630 Вызывает BitArrayC.Init(128)
1631 Вызывает MakeNetBitArrayView(BitArrayA).Copy(FNetBitArrayView(&WordBufferA[0], 128))
1632 Вызывает MakeNetBitArrayView(BitArrayB).Copy(FNetBitArrayView(&WordBufferB[0], 128))
1633 Вызывает MakeNetBitArrayView(BitArrayC).Copy(FNetBitArrayView(&WordBufferC[0], 128))
1635 Вызывает BitArrayA.CombineMultiple(FirstWordOp, BitArrayB, SecondWordOp, BitArrayC)
1637 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(ExpectedWordBuffer); ++it)
1639   Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[it], BitArrayA.GetData()[it])
```

<a id="sym-722413"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1644 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,TestSet)
```

AST · строки 1644–1684

```
1648 Объявляет — const uint32 ExpectedWordBuffer[] = { 0x0011, 0x0110, 0x1100, 0x1001 };
1649 Объявляет — uint32 WordBufferA[] = { 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF };
1650 Объявляет — uint32 WordBufferB[] = { 0x0001, 0x0010, 0x0100, 0x1000 };
1651 Объявляет — uint32 WordBufferC[] = { 0x0010, 0x0100, 0x1000, 0x0001 };
1653 Объявляет — FNetBitArrayView BitArrayA(&WordBufferA[0], 128);
1654 Объявляет — const FNetBitArrayView BitArrayB(&WordBufferB[0], 128);
1655 Объявляет — const FNetBitArrayView BitArrayC(&WordBufferC[0], 128);
1657 Вызывает BitArrayA.Set(BitArrayB, FNetBitArrayView::OrOp, BitArrayC)
1659 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(ExpectedWordBuffer); ++it)
1661   Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[it], BitArrayA.GetData()[it])
1667 Объявляет — const uint32 ExpectedWordBuffer[] = { 0x0011, 0x0110, 0x1100, 0x1001 };
1668 Объявляет — uint32 WordBufferA[] = { 0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF };
1669 Объявляет — uint32 WordBufferB[] = { 0x0001, 0x0010, 0x0100, 0x1000 };
1670 Объявляет — uint32 WordBufferC[] = { 0x0010, 0x0100, 0x1000, 0x0001 };
1672 Объявляет — FNetBitArray BitArrayA, BitArrayB, BitArrayC;
1673 Вызывает BitArrayA.InitAndCopy(FNetBitArrayView(&WordBufferA[0], 128))
1674 Вызывает BitArrayB.InitAndCopy(FNetBitArrayView(&WordBufferB[0], 128))
1675 Вызывает BitArrayC.InitAndCopy(FNetBitArrayView(&WordBufferC[0], 128))
1677 Вызывает BitArrayA.Set(BitArrayB, FNetBitArrayView::OrOp, BitArrayC)
1679 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(ExpectedWordBuffer); ++it)
1681   Вызывает UE_NET_ASSERT_EQ(ExpectedWordBuffer[it], BitArrayA.GetData()[it])
```

<a id="sym-722414"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1686 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,Copy)
```

AST · строки 1686–1761

```
1690 Объявляет — const uint32 ExpectedSingleWordBuffer = 0x0000eeee;
1691 Объявляет — uint32 SingleWordBufferA = 0xffff;
1692 Объявляет — uint32 SingleWordBufferB = 0x1111;
1694 Объявляет — FNetBitArrayView BitArrayA(&SingleWordBufferA, 16);
1695 Объявляет — const FNetBitArrayView BitArrayB(&SingleWordBufferB, 16);
1697 Вызывает UE_NET_ASSERT_NE(SingleWordBufferA, SingleWordBufferB)
1699 Вызывает BitArrayA.Copy(BitArrayB)
1701 Вызывает UE_NET_ASSERT_EQ(SingleWordBufferA, SingleWordBufferB)
1706 Объявляет — uint32 WordBufferA[] = { 1, 2, 3, 4 };
1707 Объявляет — uint32 WordBufferB[] = { 1, 0, 3, 0 };
1709 Объявляет — FNetBitArrayView BitArrayA(&WordBufferA[0], 128);
1710 Объявляет — const FNetBitArrayView BitArrayB(&WordBufferB[0], 128);
1712 Вызывает BitArrayA.Copy(BitArrayB)
1714 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(WordBufferA); ++it)
1716   Вызывает UE_NET_ASSERT_EQ(WordBufferB[it], WordBufferA[it])
1722 Объявляет — uint32 WordBufferA[] = { 1, 2, 3, 4 };
1723 Объявляет — FNetBitArrayView BitArrayA(&WordBufferA[0], 128);
1725 Объявляет — const uint32 WordBufferB[] = { 5, 6, 7, 8 };
1726 Объявляет — FNetBitArray BitArrayB;
1727 Вызывает BitArrayB.Init(128)
1728 Записывает в BitArrayB.GetData()[0] значение WordBufferB[0]
1729 Записывает в BitArrayB.GetData()[1] значение WordBufferB[1]
1730 Записывает в BitArrayB.GetData()[2] значение WordBufferB[2]
1731 Записывает в BitArrayB.GetData()[3] значение WordBufferB[3]
1733 Вызывает BitArrayA.Copy(BitArrayB)
1735 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(WordBufferA); ++it)
1737   Вызывает UE_NET_ASSERT_EQ(BitArrayB.GetData()[it], WordBufferA[it])
1743 Объявляет — uint32 WordBufferA[] = { 1, 2, 3, 4 };
1744 Объявляет — FNetBitArrayView BitArrayA(&WordBufferA[0], 128);
1746 Объявляет — const uint32 WordBufferB[] = { 5, 6, 7, 8 };
1747 Объявляет — FNetBitArray BitArrayB;
1748 Вызывает BitArrayB.Init(128)
1749 Записывает в BitArrayB.GetData()[0] значение WordBufferB[0]
1750 Записывает в BitArrayB.GetData()[1] значение WordBufferB[1]
1751 Записывает в BitArrayB.GetData()[2] значение WordBufferB[2]
1752 Записывает в BitArrayB.GetData()[3] значение WordBufferB[3]
1754 Вызывает BitArrayB.Copy(BitArrayA)
1756 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(WordBufferA); ++it)
1758   Вызывает UE_NET_ASSERT_EQ(BitArrayB.GetData()[it], WordBufferA[it])
```

<a id="sym-722415"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1763 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,InitAndCopy)
```

AST · строки 1763–1795

```
1766 Объявляет — uint32 WordBufferA[] = { 1, 2, 3, 4 };
1767 Объявляет — const FNetBitArrayView BitArrayA(&WordBufferA[0], 128);
1769 Объявляет — FNetBitArray TestBitArrayA;
1770 Вызывает TestBitArrayA.InitAndCopy(BitArrayA)
1772 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(WordBufferA); ++it)
1774   Вызывает UE_NET_ASSERT_EQ(TestBitArrayA.GetData()[it], WordBufferA[it])
1779 Объявляет — uint32 WordBufferB[] = { 5, 6, 7, 8 };
1780 Объявляет — FNetBitArray BitArrayB;
1781 Вызывает BitArrayB.Init(128)
1782 Записывает в BitArrayB.GetData()[0] значение WordBufferB[0]
1783 Записывает в BitArrayB.GetData()[1] значение WordBufferB[1]
1784 Записывает в BitArrayB.GetData()[2] значение WordBufferB[2]
1785 Записывает в BitArrayB.GetData()[3] значение WordBufferB[3]
1787 Объявляет — FNetBitArray TestBitArrayB;
1788 Вызывает TestBitArrayB.InitAndCopy(BitArrayB)
1790 Цикл — for (uint32 it = 0; it < UE_ARRAY_COUNT(WordBufferB); ++it)
1792   Вызывает UE_NET_ASSERT_EQ(TestBitArrayB.GetData()[it], WordBufferB[it])
```

<a id="sym-722416"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1797 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,PrintHelper)
```

AST · строки 1797–1844

```
1800 Объявляет — uint32 WordBufferA[] = { 0xFF00, 0xF00F, 0x00FF, 0x0FF0 };
1802 Объявляет — FNetBitArray BitArrayB;
1803 Вызывает BitArrayB.Init(128)
1804 Записывает в BitArrayB.GetData()[0] значение WordBufferA[0]
1805 Записывает в BitArrayB.GetData()[1] значение WordBufferA[1]
1806 Записывает в BitArrayB.GetData()[2] значение WordBufferA[2]
1807 Записывает в BitArrayB.GetData()[3] значение WordBufferA[3]
1809 Объявляет — const FNetBitArrayView BitArrayA(&WordBufferA[0], 128);
1810 Объявляет — FString PrintBufferA;
1811 Объявляет — FString PrintBufferB;
1813 Записывает в PrintBufferA значение FNetBitArrayPrinter::PrintSetBits(BitArrayA)
1814 Записывает в PrintBufferB значение FNetBitArrayPrinter::PrintSetBits(BitArrayB)
1815 Вызывает UE_NET_ASSERT_EQ(PrintBufferA, PrintBufferB)
1817 Записывает в PrintBufferA значение FNetBitArrayPrinter::PrintSetSummary(BitArrayA)
1818 Записывает в PrintBufferB значение FNetBitArrayPrinter::PrintSetSummary(BitArrayB)
1819 Вызывает UE_NET_ASSERT_EQ(PrintBufferA, PrintBufferB)
1821 Записывает в PrintBufferA значение BitArrayA.ToString()
1822 Записывает в PrintBufferB значение BitArrayB.ToString()
1823 Вызывает UE_NET_ASSERT_EQ(PrintBufferA, PrintBufferB)
1825 Записывает в PrintBufferA значение FNetBitArrayPrinter::PrintZeroBits(BitArrayA)
1826 Записывает в PrintBufferB значение FNetBitArrayPrinter::PrintZeroBits(BitArrayB)
1827 Вызывает UE_NET_ASSERT_EQ(PrintBufferA, PrintBufferB)
1829 Записывает в PrintBufferA значение FNetBitArrayPrinter::PrintZeroSummary(BitArrayA)
1830 Записывает в PrintBufferB значение FNetBitArrayPrinter::PrintZeroSummary(BitArrayB)
1831 Вызывает UE_NET_ASSERT_EQ(PrintBufferA, PrintBufferB)
1833 Объявляет — uint32 WordBufferDelta[] = { 0x0011, 0xF00F, 0x1100, 0x0FF0 };
1834 Объявляет — const FNetBitArrayView BitArrayDelta(&WordBufferDelta[0], 128);
1836 Записывает в PrintBufferA значение FNetBitArrayPrinter::PrintDeltaSummary(BitArrayA, BitArrayDelta)
1837 Записывает в PrintBufferB значение FNetBitArrayPrinter::PrintDeltaSummary(BitArrayDelta, BitArrayB)
1838 Вызывает UE_NET_ASSERT_EQ(PrintBufferA, PrintBufferB)
1840 Записывает в PrintBufferA значение FNetBitArrayPrinter::PrintDeltaBits(BitArrayA, BitArrayDelta)
1841 Записывает в PrintBufferB значение FNetBitArrayPrinter::PrintDeltaBits(BitArrayB, BitArrayDelta)
1842 Вызывает UE_NET_ASSERT_EQ(PrintBufferA, PrintBufferB)
```

<a id="sym-722417"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1846 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayView,TestRoundUpToMaxWord)
```

AST · строки 1846–1880

```
1849 Объявляет — const uint32 NumBits = 0;
1850 Объявляет — uint32 RoundUpZero = FNetBitArray::RoundUpToMaxWordBitCount(NumBits);
1851 Вызывает UE_NET_ASSERT_TRUE(RoundUpZero > NumBits)
1852 Вызывает UE_NET_ASSERT_TRUE((RoundUpZero % FNetBitArray::WordBitCount) == 0)
1854 Объявляет — FNetBitArray BitArray(RoundUpZero);
1855 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetNumWords() == 1)
1856 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetNumBits() == RoundUpZero)
1860 Объявляет — const uint32 NumBits = 32;
1861 Объявляет — uint32 RoundUpWord = FNetBitArray::RoundUpToMaxWordBitCount(NumBits);
1862 Вызывает UE_NET_ASSERT_TRUE(RoundUpWord == NumBits)
1863 Вызывает UE_NET_ASSERT_TRUE((RoundUpWord % FNetBitArray::WordBitCount) == 0)
1865 Объявляет — FNetBitArray BitArray(RoundUpWord);
1866 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetNumWords() == 1)
1867 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetNumBits() == RoundUpWord)
1871 Объявляет — const uint32 NumBits = 48;
1872 Объявляет — uint32 RoundUpTwoWords = FNetBitArray::RoundUpToMaxWordBitCount(NumBits);
1873 Вызывает UE_NET_ASSERT_TRUE(RoundUpTwoWords > NumBits)
1874 Вызывает UE_NET_ASSERT_TRUE((RoundUpTwoWords % FNetBitArray::WordBitCount) == 0)
1876 Объявляет — FNetBitArray BitArray(RoundUpTwoWords);
1877 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetNumWords() == 2)
1878 Вызывает UE_NET_ASSERT_TRUE(BitArray.GetNumBits() == RoundUpTwoWords)
```

<a id="sym-722418"></a>

## UE::Net::Private::FNetBitArrayViewFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1885 · function

```
void UE::Net::Private::FNetBitArrayViewFixture::SetUp()
```

AST · строки 1885–1887

```
1886 Пустое тело функции.
```

<a id="sym-722419"></a>

## UE::Net::Private::FNetBitArrayViewFixture::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1889 · function

```
void UE::Net::Private::FNetBitArrayViewFixture::TearDown()
```

AST · строки 1889–1891

```
1890 Пустое тело функции.
```

<a id="sym-722420"></a>

## UE::Net::Private::FNetBitArrayViewFixture::FCollectSetBitsFunctor::operator ()

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1895 · function

```
void UE::Net::Private::FNetBitArrayViewFixture::FCollectSetBitsFunctor::operator ()(uint32 Index)
```

Передаёт управление Invoked.Add с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 1895–1895

```
1895 Вызывает Invoked.Add(Index)
```

<a id="sym-722421"></a>

## UE::Net::Private::FNetBitArrayViewFixture::VerifyResult

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1899 · function

```
void UE::Net::Private::FNetBitArrayViewFixture::VerifyResult(const FCollectSetBitsFunctor & Collector,const FNetBitArrayView & TrueForIndexBitArray,const FNetBitArrayView & FalseForIndexBitArray)
```

AST · строки 1899–1908

```
1902 Цикл — for (uint32 It = 0; It < (uint32)Collector.Invoked.Num(); ++It)
1904   Объявляет — const uint32 Index = Collector.Invoked[It];
1905   Вызывает UE_NET_ASSERT_TRUE(TrueForIndexBitArray.GetBit(Index))
1906   Вызывает UE_NET_ASSERT_FALSE(FalseForIndexBitArray.GetBit(Index))
```

<a id="sym-722422"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1911 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetBitArrayViewFixture,TestForAllExclusiveBits)
```

AST · строки 1911–1992

```
1914 Объявляет — uint32 ExpectedOnlyInABits = 0x0000aaaa;
1915 Объявляет — uint32 ExpectedOnlyInBBits = 0x00bb0000;
1916 Объявляет — uint32 ExpectedBitsSetInAB = ~(ExpectedOnlyInABits ^ ExpectedOnlyInBBits) & 0x00ffffff;
1918 Объявляет — FNetBitArrayView BitArrayA(&ExpectedOnlyInABits, 24);
1919 Объявляет — FNetBitArrayView BitArrayB(&ExpectedOnlyInBBits, 24);
1920 Объявляет — FNetBitArrayView BitArrayAB(&ExpectedBitsSetInAB, 24);
1922 Вызывает BitArrayA.Combine(BitArrayAB, FNetBitArrayView::OrOp)
1923 Вызывает BitArrayB.Combine(BitArrayAB, FNetBitArrayView::OrOp)
1925 Объявляет — FCollectSetBitsFunctor ACollector, BCollector;
1926 Вызывает FNetBitArrayView::ForAllExclusiveBits(BitArrayA, BitArrayB, ACollector, BCollector)
1929 Вызывает VerifyResult(ACollector, BitArrayA, BitArrayB)
1930 Вызывает VerifyResult(BCollector, BitArrayB, BitArrayA)
1934 Объявляет — uint32 ExpectedOnlyInABits = 0x0000aaaa;
1935 Объявляет — uint32 ExpectedOnlyInBBits = 0xbbbb0000;
1936 Объявляет — uint32 ExpectedBitsSetInAB = ~(ExpectedOnlyInABits ^ ExpectedOnlyInBBits);
1938 Объявляет — FNetBitArrayView BitArrayA(&ExpectedOnlyInABits, 32);
1939 Объявляет — FNetBitArrayView BitArrayB(&ExpectedOnlyInBBits, 32);
1940 Объявляет — FNetBitArrayView BitArrayAB(&ExpectedBitsSetInAB, 32);
1942 Вызывает BitArrayA.Combine(BitArrayAB, FNetBitArrayView::OrOp)
1943 Вызывает BitArrayB.Combine(BitArrayAB, FNetBitArrayView::OrOp)
1945 Объявляет — FCollectSetBitsFunctor ACollector, BCollector;
1946 Вызывает FNetBitArrayView::ForAllExclusiveBits(BitArrayA, BitArrayB, ACollector, BCollector)
1949 Вызывает VerifyResult(ACollector, BitArrayA, BitArrayB)
1950 Вызывает VerifyResult(BCollector, BitArrayB, BitArrayA)
1954 Объявляет — uint32 ExpectedOnlyInABits[] = {0x0000aaaa, 0x01010101, 0x2e2e2e2e };
1955 Объявляет — uint32 ExpectedOnlyInBBits[] = {0xbbbb0000, 0x10101010, 0x10101010 };
1956 Объявляет — uint32 ExpectedBitsSetInAB[] = {~(ExpectedOnlyInABits[0] ^ ExpectedOnlyInBBits[0]), ~(ExpectedOnlyInABits[1] ^ ExpectedOnlyInBBits[1]), 0 };
1958 Объявляет — FNetBitArrayView BitArrayA(ExpectedOnlyInABits, 96);
1959 Объявляет — FNetBitArrayView BitArrayB(ExpectedOnlyInBBits, 96);
1960 Объявляет — FNetBitArrayView BitArrayAB(ExpectedBitsSetInAB, 96);
1962 Вызывает BitArrayA.Combine(BitArrayAB, FNetBitArrayView::OrOp)
1963 Вызывает BitArrayB.Combine(BitArrayAB, FNetBitArrayView::OrOp)
1965 Объявляет — FCollectSetBitsFunctor ACollector, BCollector;
1966 Вызывает FNetBitArrayView::ForAllExclusiveBits(BitArrayA, BitArrayB, ACollector, BCollector)
1969 Вызывает VerifyResult(ACollector, BitArrayA, BitArrayB)
1970 Вызывает VerifyResult(BCollector, BitArrayB, BitArrayA)
1974 Объявляет — uint32 ExpectedOnlyInABits[] = {0x0000aaaa, 0x01010101, 0x002e2e2e };
1975 Объявляет — uint32 ExpectedOnlyInBBits[] = {0xbbbb0000, 0x10101010, 0x00101010 };
1976 Объявляет — uint32 ExpectedBitsSetInAB[] = {~(ExpectedOnlyInABits[0] ^ ExpectedOnlyInBBits[0]), ~(ExpectedOnlyInABits[1] ^ ExpectedOnlyInBBits[1]), 0 };
1978 Объявляет — FNetBitArrayView BitArrayA(ExpectedOnlyInABits, 88);
1979 Объявляет — FNetBitArrayView BitArrayB(ExpectedOnlyInBBits, 88);
1980 Объявляет — FNetBitArrayView BitArrayAB(ExpectedBitsSetInAB, 88);
1982 Вызывает BitArrayA.Combine(BitArrayAB, FNetBitArrayView::OrOp)
1983 Вызывает BitArrayB.Combine(BitArrayAB, FNetBitArrayView::OrOp)
1985 Объявляет — FCollectSetBitsFunctor ACollector, BCollector;
1986 Вызывает FNetBitArrayView::ForAllExclusiveBits(BitArrayA, BitArrayB, ACollector, BCollector)
1989 Вызывает VerifyResult(ACollector, BitArrayA, BitArrayB)
1990 Вызывает VerifyResult(BCollector, BitArrayB, BitArrayA)
```

<a id="sym-722423"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 1994 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetBitArrayViewFixture,TestForAllExclusiveBitsByPredicate)
```

AST · строки 1994–2114

```
1998 Объявляет — uint32 ExpectedOnlyInABits = 0x0000aaaa;
1999 Объявляет — uint32 ExpectedOnlyInBBits = 0x00bb0000;
2000 Объявляет — uint32 ExpectedBitsSetInAB = ~(ExpectedOnlyInABits ^ ExpectedOnlyInBBits) & 0x00ffffff;
2002 Объявляет — FNetBitArrayView BitArrayA(&ExpectedOnlyInABits, 24);
2003 Объявляет — FNetBitArrayView BitArrayB(&ExpectedOnlyInBBits, 24);
2004 Объявляет — FNetBitArrayView BitArrayAB(&ExpectedBitsSetInAB, 24);
2006 Вызывает BitArrayA.Combine(BitArrayAB, FNetBitArrayView::OrOp)
2007 Вызывает BitArrayB.Combine(BitArrayAB, FNetBitArrayView::OrOp)
2009 Объявляет — FCollectSetBitsFunctor ACollector, BCollector;
2010 Объявляет — constexpr auto AllowAll = [](uint32) { return true; };
2014 Вызывает FNetBitArrayView::ForAllExclusiveBitsByPredicate(BitArrayA, BitArrayB, ACollector, BCollector, AllowAll)
2017 Вызывает VerifyResult(ACollector, BitArrayA, BitArrayB)
2018 Вызывает VerifyResult(BCollector, BitArrayB, BitArrayA)
2023 Объявляет — uint32 ExpectedOnlyInABits = 0x0000aaaa;
2024 Объявляет — uint32 ExpectedOnlyInBBits = 0x00bb0000;
2025 Объявляет — uint32 ExpectedBitsSetInAB = ~(ExpectedOnlyInABits ^ ExpectedOnlyInBBits) & 0x00ffffff;
2027 Объявляет — FNetBitArrayView BitArrayA(&ExpectedOnlyInABits, 24);
2028 Объявляет — FNetBitArrayView BitArrayB(&ExpectedOnlyInBBits, 24);
2029 Объявляет — FNetBitArrayView BitArrayAB(&ExpectedBitsSetInAB, 24);
2031 Вызывает BitArrayA.Combine(BitArrayAB, FNetBitArrayView::OrOp)
2032 Вызывает BitArrayB.Combine(BitArrayAB, FNetBitArrayView::OrOp)
2034 Объявляет — FCollectSetBitsFunctor ACollector, BCollector;
2035 Объявляет — constexpr auto AllowNone = [](uint32) { return false; };
2039 Вызывает FNetBitArrayView::ForAllExclusiveBitsByPredicate(BitArrayA, BitArrayB, ACollector, BCollector, AllowNone)
2041 Вызывает UE_NET_ASSERT_TRUE(ACollector.Invoked.IsEmpty())
2042 Вызывает UE_NET_ASSERT_TRUE(BCollector.Invoked.IsEmpty())
2047 Объявляет — uint32 ExpectedOnlyInABits = 0x0000aaaa;
2048 Объявляет — uint32 ExpectedOnlyInBBits = 0x00bb0000;
2049 Объявляет — uint32 ExpectedBitsSetInAB = ~(ExpectedOnlyInABits ^ ExpectedOnlyInBBits) & 0x00ffffff;
2051 Объявляет — FNetBitArrayView BitArrayA(&ExpectedOnlyInABits, 24);
2052 Объявляет — FNetBitArrayView BitArrayB(&ExpectedOnlyInBBits, 24);
2053 Объявляет — FNetBitArrayView BitArrayAB(&ExpectedBitsSetInAB, 24);
2055 Вызывает BitArrayA.Combine(BitArrayAB, FNetBitArrayView::OrOp)
2056 Вызывает BitArrayB.Combine(BitArrayAB, FNetBitArrayView::OrOp)
2058 Объявляет — FCollectSetBitsFunctor ACollector, BCollector;
2059 Объявляет — auto AllowOdd = [](uint32 BitIndex) { return (BitIndex & 1U) == 1U; };
2063 Вызывает FNetBitArrayView::ForAllExclusiveBitsByPredicate(BitArrayA, BitArrayB, ACollector, BCollector, AllowOdd)
2066 Вызывает UE_NET_ASSERT_GT(ACollector.Invoked.Num(), 0)
2067 Вызывает UE_NET_ASSERT_GT(BCollector.Invoked.Num(), 0)
2069 Перебор — for (const uint32 BitIndex : ACollector.Invoked)
2071   Вызывает UE_NET_ASSERT_EQ((BitIndex & 1U), 1U)
2074 Перебор — for (const uint32 BitIndex : BCollector.Invoked)
2076   Вызывает UE_NET_ASSERT_EQ((BitIndex & 1U), 1U)
2082 Объявляет — uint32 ExpectedOnlyInABits = 0x0000aabb;
2083 Объявляет — uint32 ExpectedOnlyInBBits = 0x00bb0004;
2084 Объявляет — uint32 ExpectedBitsSetInAB = ~(ExpectedOnlyInABits ^ ExpectedOnlyInBBits) & 0x00ffffff;
2086 Объявляет — FNetBitArrayView BitArrayA(&ExpectedOnlyInABits, 24);
2087 Объявляет — FNetBitArrayView BitArrayB(&ExpectedOnlyInBBits, 24);
2088 Объявляет — FNetBitArrayView BitArrayAB(&ExpectedBitsSetInAB, 24);
2090 Вызывает BitArrayA.Combine(BitArrayAB, FNetBitArrayView::OrOp)
2091 Вызывает BitArrayB.Combine(BitArrayAB, FNetBitArrayView::OrOp)
2093 Объявляет — FCollectSetBitsFunctor ACollector, BCollector;
2094 Объявляет — auto AllowEven = [](uint32 BitIndex) { return (BitIndex & 1U) == 0U; };
2098 Вызывает FNetBitArrayView::ForAllExclusiveBitsByPredicate(BitArrayA, BitArrayB, ACollector, BCollector, AllowEven)
2101 Вызывает UE_NET_ASSERT_GT(ACollector.Invoked.Num(), 0)
2102 Вызывает UE_NET_ASSERT_GT(BCollector.Invoked.Num(), 0)
2104 Перебор — for (const uint32 BitIndex : ACollector.Invoked)
2106   Вызывает UE_NET_ASSERT_EQ((BitIndex & 1U), 0U)
2109 Перебор — for (const uint32 BitIndex : BCollector.Invoked)
2111   Вызывает UE_NET_ASSERT_EQ((BitIndex & 1U), 0U)
```

<a id="sym-722424"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE::__anonafccb0a00102

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2011 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE::__anonafccb0a00102(uint32)
```

Лямбда AST · строки 2011–2013

```
2010 Захват лямбды — []
2012 Возвращает true
```

<a id="sym-722425"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE::__anonafccb0a00202

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2036 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE::__anonafccb0a00202(uint32)
```

Лямбда AST · строки 2036–2038

```
2035 Захват лямбды — []
2037 Возвращает false
```

<a id="sym-722426"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE::__anonafccb0a00302

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2060 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE::__anonafccb0a00302(uint32 BitIndex)
```

Лямбда AST · строки 2060–2062

```
2059 Захват лямбды — []
2061 Возвращает (BitIndex & 1U) == 1U
```

<a id="sym-722427"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE::__anonafccb0a00402

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2095 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE::__anonafccb0a00402(uint32 BitIndex)
```

Лямбда AST · строки 2095–2097

```
2094 Захват лямбды — []
2096 Возвращает (BitIndex & 1U) == 0U
```

<a id="sym-722428"></a>

## UE::Net::Private::FNetBitArrayViewTestForAllSetBitsFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2119 · function

```
void UE::Net::Private::FNetBitArrayViewTestForAllSetBitsFixture::SetUp()
```

AST · строки 2119–2121

```
2120 Пустое тело функции.
```

<a id="sym-722429"></a>

## UE::Net::Private::FNetBitArrayViewTestForAllSetBitsFixture::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2123 · function

```
void UE::Net::Private::FNetBitArrayViewTestForAllSetBitsFixture::TearDown()
```

AST · строки 2123–2125

```
2124 Пустое тело функции.
```

<a id="sym-722430"></a>

## UE::Net::Private::FNetBitArrayViewTestForAllSetBitsFixture::FCollectSetBitsFunctor::operator ()

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2129 · function

```
void UE::Net::Private::FNetBitArrayViewTestForAllSetBitsFixture::FCollectSetBitsFunctor::operator ()(uint32 Index)
```

Передаёт управление Invoked.Add с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 2129–2129

```
2129 Вызывает Invoked.Add(Index)
```

<a id="sym-722431"></a>

## UE::Net::Private::FNetBitArrayViewTestForAllSetBitsFixture::VerifyResult

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2133 · function

```
void UE::Net::Private::FNetBitArrayViewTestForAllSetBitsFixture::VerifyResult(const FCollectSetBitsFunctor & Collector,const FCollectSetBitsFunctor & Expected)
```

AST · строки 2133–2142

```
2135 Вызывает UE_NET_ASSERT_EQ(Collector.Invoked.Num(), Expected.Invoked.Num())
2138 Цикл — for (uint32 It = 0; It < (uint32)Collector.Invoked.Num(); ++It)
2140   Вызывает UE_NET_ASSERT_EQ(Collector.Invoked[It], Expected.Invoked[It])
```

<a id="sym-722432"></a>

## UE::Net::Private::FNetBitArrayViewTestForAllSetBitsFixture::TestOp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2145 · function

```
void UE::Net::Private::FNetBitArrayViewTestForAllSetBitsFixture::TestOp(Op && Operand)
```

AST · строки 2145–2209

```
2148 Объявляет — uint32 ABits = 0x0011aaa1;
2149 Объявляет — uint32 BBits = 0x00ff0001;
2151 Объявляет — uint32 ExpectedBits = Operand(ABits, BBits);
2153 Объявляет — FCollectSetBitsFunctor ExpectedCollector;
2154 Объявляет — FNetBitArrayView BitArrayExpected(&ExpectedBits, 24, FNetBitArrayView::NoResetNoValidate);
2155 Вызывает BitArrayExpected.ForAllSetBits(ExpectedCollector)
2157 Объявляет — FNetBitArrayView BitArrayA(&ABits, 24);
2158 Объявляет — FNetBitArrayView BitArrayB(&BBits, 24);
2160 Объявляет — FCollectSetBitsFunctor OpCollector;
2162 Вызывает FNetBitArrayView::ForAllSetBits(BitArrayA, BitArrayB, Operand, OpCollector)
2165 Вызывает VerifyResult(OpCollector, ExpectedCollector)
2169 Объявляет — uint32 ABits = 0x1011aaa1;
2170 Объявляет — uint32 BBits = 0x10ff0001;
2172 Объявляет — uint32 ExpectedBits = Operand(ABits, BBits);
2174 Объявляет — FCollectSetBitsFunctor ExpectedCollector;
2175 Объявляет — FNetBitArrayView BitArrayExpected(&ExpectedBits, 32, FNetBitArrayView::NoResetNoValidate);
2176 Вызывает BitArrayExpected.ForAllSetBits(ExpectedCollector)
2178 Объявляет — FNetBitArrayView BitArrayA(&ABits, 32);
2179 Объявляет — FNetBitArrayView BitArrayB(&BBits, 32);
2181 Объявляет — FCollectSetBitsFunctor OpCollector;
2183 Вызывает FNetBitArrayView::ForAllSetBits(BitArrayA, BitArrayB, Operand, OpCollector)
2186 Вызывает VerifyResult(OpCollector, ExpectedCollector)
2190 Объявляет — uint32 ABits[] = { 0x0011aaa1, 0xffffffff, 0x0, 0x7fff0000 };
2191 Объявляет — uint32 BBits[] = { 0x00ff0001, 0xffffffff, 0x0, 0x0 };
2193 Объявляет — uint32 ExpectedBits[] = { Operand(ABits[0], BBits[0]), Operand(ABits[1], BBits[1]), Operand(ABits[2], BBits[2]), Operand(ABits[3], BBits[3]) };
2195 Объявляет — FCollectSetBitsFunctor ExpectedCollector;
2196 Объявляет — FNetBitArrayView BitArrayExpected(ExpectedBits, 127, FNetBitArrayView::NoResetNoValidate);
2197 Вызывает BitArrayExpected.ForAllSetBits(ExpectedCollector)
2199 Объявляет — FNetBitArrayView BitArrayA(ABits, 127);
2200 Объявляет — FNetBitArrayView BitArrayB(BBits, 127);
2202 Объявляет — FCollectSetBitsFunctor OpCollector;
2204 Вызывает FNetBitArrayView::ForAllSetBits(BitArrayA, BitArrayB, Operand, OpCollector)
2207 Вызывает VerifyResult(OpCollector, ExpectedCollector)
```

<a id="sym-722433"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2212 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetBitArrayViewTestForAllSetBitsFixture,TestOps)
```

AST · строки 2212–2253

```
2216 Объявляет — uint32 ABits = 0x100ff001;
2217 Объявляет — uint32 BBits = 0x1ff00ff1;
2219 Объявляет — uint32 ExpectedBits = ABits & BBits;
2221 Вызывает UE_NET_ASSERT_EQ(ExpectedBits, FNetBitArrayView::AndOp(ABits, BBits))
2226 Объявляет — uint32 ABits = 0x100ff001;
2227 Объявляет — uint32 BBits = 0x1ff00ff1;
2229 Объявляет — uint32 ExpectedBits = ABits & ~BBits;
2231 Вызывает UE_NET_ASSERT_EQ(ExpectedBits, FNetBitArrayView::AndNotOp(ABits, BBits))
2236 Объявляет — uint32 ABits = 0xffff0000;
2237 Объявляет — uint32 BBits = 0x0000ffff;
2239 Объявляет — uint32 ExpectedBits = ABits | BBits;
2241 Вызывает UE_NET_ASSERT_EQ(ExpectedBits, FNetBitArrayView::OrOp(ABits, BBits))
2246 Объявляет — uint32 ABits = 0x30303030;
2247 Объявляет — uint32 BBits = 0x56565656;
2249 Объявляет — uint32 ExpectedBits = ABits ^ BBits;
2251 Вызывает UE_NET_ASSERT_EQ(ExpectedBits, FNetBitArrayView::XorOp(ABits, BBits))
```

<a id="sym-722434"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2255 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetBitArrayViewTestForAllSetBitsFixture,TestForAllSetOpBits)
```

AST · строки 2255–2261

```
2257 Вызывает TestOp(FNetBitArrayView::AndOp)
2258 Вызывает TestOp(FNetBitArrayView::AndNotOp)
2259 Вызывает TestOp(FNetBitArrayView::OrOp)
2260 Вызывает TestOp(FNetBitArrayView::XorOp)
```

<a id="sym-722435"></a>

## UE::Net::Private::FNetBitArrayFixture::VerifyZeroedStorage

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2267 · function

```
bool UE::Net::Private::FNetBitArrayFixture::VerifyZeroedStorage(const FNetBitArray & BitArray)
```

AST · строки 2267–2278

```
2269 Объявляет — const FNetBitArray::StorageWordType* Storage = BitArray.GetData();
2270 Объявляет — const uint32 WordCount = BitArray.GetNumWords();
2271 Объявляет — FNetBitArray::StorageWordType Bits = 0U;
2272 Цикл — for (SIZE_T WordIt = 0; WordIt != WordCount; ++WordIt)
2274   Обновляет Bits операцией |= с Storage[WordIt]
2277 Возвращает Bits == 0U
```

<a id="sym-722436"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2281 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetBitArrayFixture,Construct)
```

AST · строки 2281–2308

```
2285 Объявляет — FNetBitArray BitArray;
2286 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumBits(), 0U)
2287 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumWords(), 0U)
2288 Вызывает UE_NET_ASSERT_TRUE(VerifyZeroedStorage(BitArray))
2293 Объявляет — constexpr uint32 BitCount = 3U;
2294 Объявляет — FNetBitArray BitArray(BitCount);
2295 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumBits(), BitCount)
2296 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumWords(), 1U)
2297 Вызывает UE_NET_ASSERT_TRUE(VerifyZeroedStorage(BitArray))
2302 Объявляет — constexpr uint32 BitCount = 333U;
2303 Объявляет — FNetBitArray BitArray(BitCount);
2304 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumBits(), BitCount)
2305 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumWords(), (BitCount + FNetBitArray::WordBitCount - 1U)/FNetBitArray::WordBitCount)
2306 Вызывает UE_NET_ASSERT_TRUE(VerifyZeroedStorage(BitArray))
```

<a id="sym-722437"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2310 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetBitArrayFixture,SetNumBits)
```

AST · строки 2310–2341

```
2314 Объявляет — constexpr uint32 BitCount = 333U;
2315 Объявляет — FNetBitArray BitArray;
2316 Вызывает BitArray.SetNumBits(BitCount)
2317 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumBits(), BitCount)
2318 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumWords(), (BitCount + FNetBitArray::WordBitCount - 1U)/FNetBitArray::WordBitCount)
2319 Вызывает UE_NET_ASSERT_TRUE(VerifyZeroedStorage(BitArray))
2324 Объявляет — constexpr uint32 BitCount = 333U;
2325 Объявляет — FNetBitArray BitArray(3U);
2326 Вызывает BitArray.SetNumBits(BitCount)
2327 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumBits(), BitCount)
2328 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumWords(), (BitCount + FNetBitArray::WordBitCount - 1U)/FNetBitArray::WordBitCount)
2329 Вызывает UE_NET_ASSERT_TRUE(VerifyZeroedStorage(BitArray))
2334 Объявляет — constexpr uint32 BitCount = 3U;
2335 Объявляет — FNetBitArray BitArray(333U);
2336 Вызывает BitArray.SetNumBits(BitCount)
2337 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumBits(), BitCount)
2338 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumWords(), (BitCount + FNetBitArray::WordBitCount - 1U)/FNetBitArray::WordBitCount)
2339 Вызывает UE_NET_ASSERT_TRUE(VerifyZeroedStorage(BitArray))
```

<a id="sym-722438"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2343 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetBitArrayFixture,AddBits)
```

AST · строки 2343–2376

```
2347 Объявляет — constexpr uint32 AdditionalBitCount = 333U;
2348 Объявляет — FNetBitArray BitArray;
2349 Вызывает BitArray.AddBits(AdditionalBitCount)
2350 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumBits(), AdditionalBitCount)
2351 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumWords(), (AdditionalBitCount + FNetBitArray::WordBitCount - 1U)/FNetBitArray::WordBitCount)
2352 Вызывает UE_NET_ASSERT_TRUE(VerifyZeroedStorage(BitArray))
2357 Объявляет — constexpr uint32 OriginalBitCount = 3U;
2358 Объявляет — constexpr uint32 AdditionalBitCount = 333U;
2359 Объявляет — FNetBitArray BitArray(OriginalBitCount);
2360 Вызывает BitArray.AddBits(AdditionalBitCount)
2361 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumBits(), OriginalBitCount + AdditionalBitCount)
2362 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumWords(), (OriginalBitCount + AdditionalBitCount + FNetBitArray::WordBitCount - 1U)/FNetBitArray::WordBitCount)
2363 Вызывает UE_NET_ASSERT_TRUE(VerifyZeroedStorage(BitArray))
2368 Объявляет — constexpr uint32 OriginalBitCount = 333U;
2369 Объявляет — constexpr uint32 AdditionalBitCount = 0U;
2370 Объявляет — FNetBitArray BitArray(OriginalBitCount);
2371 Вызывает BitArray.AddBits(AdditionalBitCount)
2372 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumBits(), OriginalBitCount + AdditionalBitCount)
2373 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumWords(), (OriginalBitCount + AdditionalBitCount + FNetBitArray::WordBitCount - 1U)/FNetBitArray::WordBitCount)
2374 Вызывает UE_NET_ASSERT_TRUE(VerifyZeroedStorage(BitArray))
```

<a id="sym-722439"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2378 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetBitArrayFixture,PaddingBitsAreCleared)
```

AST · строки 2378–2387

```
2381 Объявляет — FNetBitArray BitArray(333U);
2382 Вызывает BitArray.SetAllBits()
2383 Вызывает BitArray.SetNumBits(1U)
2384 Вызывает BitArray.ClearBit(0U)
2385 Вызывает UE_NET_ASSERT_TRUE(VerifyZeroedStorage(BitArray))
```

<a id="sym-722440"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2389 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetBitArrayFixture,MakeNetBitArrayView)
```

AST · строки 2389–2399

```
2392 Объявляет — constexpr uint32 BitCount = 333U;
2393 Объявляет — FNetBitArray BitArray(333U);
2395 Объявляет — FNetBitArrayView BitArrayView = MakeNetBitArrayView(BitArray);
2396 Вызывает UE_NET_ASSERT_EQ(BitArray.GetData(), BitArrayView.GetData())
2397 Вызывает UE_NET_ASSERT_EQ(BitArray.GetNumBits(), BitArrayView.GetNumBits())
```

<a id="sym-722441"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2401 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetBitArrayFixture,Test_NetBitArray_GetWord)
```

AST · строки 2401–2421

```
2403 Объявляет — constexpr uint32 WordCount = 16;
2404 Объявляет — FNetBitArray BitArray;
2405 Вызывает BitArray.Init(WordCount * FNetBitArray::WordBitCount)
2407 Цикл — for (uint32 WordIt=0; WordIt < WordCount; ++WordIt)
2409   Вызывает UE_NET_ASSERT_TRUE(BitArray.GetWord(WordIt) == 0x00)
2410   Записывает в BitArray.GetWord(WordIt) значение 0xAA
2411   Вызывает UE_NET_ASSERT_TRUE(BitArray.GetWord(WordIt) == 0xAA)
2414 Объявляет — FNetBitArrayView BitArrayView = MakeNetBitArrayView(BitArray);
2415 Цикл — for (uint32 WordIt = 0; WordIt < WordCount; ++WordIt)
2417   Вызывает UE_NET_ASSERT_TRUE(BitArrayView.GetWord(WordIt) == 0xAA)
2418   Записывает в BitArrayView.GetWord(WordIt) значение 0xBB
2419   Вызывает UE_NET_ASSERT_TRUE(BitArrayView.GetWord(WordIt) == 0xBB)
```

<a id="sym-722442"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2423 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetBitArrayFixture,Test_NetBitArray_GetDataChecked)
```

AST · строки 2423–2449

```
2425 Объявляет — constexpr uint32 WordCount = 16;
2426 Объявляет — FNetBitArray BitArray;
2427 Вызывает BitArray.Init(WordCount * FNetBitArray::WordBitCount)
2430 Объявляет — FNetBitArray::StorageWordType* RawData = BitArray.GetDataChecked(WordCount);
2431 Цикл — for (uint32 WordIt = 0; WordIt < WordCount; ++WordIt)
2433   Вызывает UE_NET_ASSERT_TRUE(RawData[WordIt] == 0x00)
2434   Записывает в RawData[WordIt] значение 0xAA
2435   Вызывает UE_NET_ASSERT_TRUE(BitArray.GetWord(WordIt) == 0xAA)
2439 Объявляет — FNetBitArrayView BitArrayView = MakeNetBitArrayView(BitArray);
2441 Объявляет — FNetBitArray::StorageWordType* RawData = BitArrayView.GetDataChecked(WordCount);
2442 Цикл — for (uint32 WordIt = 0; WordIt < WordCount; ++WordIt)
2444   Вызывает UE_NET_ASSERT_TRUE(RawData[WordIt] == 0xAA)
2445   Записывает в RawData[WordIt] значение 0xBB
2446   Вызывает UE_NET_ASSERT_TRUE(BitArrayView.GetWord(WordIt) == 0xBB)
```

<a id="sym-722443"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2451 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayConstRangeIterator,CanIterateOverEmptyBitArray)
```

AST · строки 2451–2461

```
2453 Объявляет — bool bIteratedOverEmptyArray = false;
2454 Объявляет — FNetBitArrayView Empty;
2455 Перебор — for (const uint32 Index : Empty)
2457   Записывает в bIteratedOverEmptyArray значение true
2460 Вызывает UE_NET_ASSERT_FALSE(bIteratedOverEmptyArray)
```

<a id="sym-722444"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2463 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayConstRangeIterator,CanIterateOverArbitrailySizedBitArrayWithAllBitsSet)
```

AST · строки 2463–2478

```
2465 Объявляет — FNetBitArrayBase::StorageWordType WordBuffer[] = { ~0U, ~0U, ~0U, ~0U, ~0U, ~0U, ~0U, };
2467 Объявляет — constexpr uint32 ArraySize = 126U;
2468 Объявляет — FNetBitArrayView BitArray(WordBuffer, ArraySize, FNetBitArrayView::NoResetNoValidate);
2469 Объявляет — uint32 It = 0;
2470 Перебор — for (const uint32 Index : BitArray)
2473   Вызывает UE_NET_ASSERT_EQ(Index, It)
2474   Операция — ++It
2477 Вызывает UE_NET_ASSERT_EQ(It, ArraySize)
```

<a id="sym-722445"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetBitArray.cpp, строка 2480 · function

```
UE::Net::Private::UE_NET_TEST(FNetBitArrayConstRangeIterator,CanIterateOverArbitrailySizedBitArrayWithArbitraryBitsSet)
```

AST · строки 2480–2500

```
2482 Объявляет — constexpr uint32 ArraySize = 128U;
2483 Объявляет — FNetBitArray BitArray(ArraySize);
2485 Объявляет — const uint32 IndicesToSet[] = { 65, 68 };
2486 Перебор — for (uint32 IndexToSet : IndicesToSet)
2488   Вызывает BitArray.SetBit(IndexToSet)
2491 Объявляет — uint32 It = 0;
2492 Перебор — for (const uint32 Index : BitArray)
2495   Вызывает UE_NET_ASSERT_EQ(Index, IndicesToSet[It])
2496   Операция — ++It
2499 Вызывает UE_NET_ASSERT_EQ(It, (uint32)UE_ARRAY_COUNT(IndicesToSet))
```

<a id="sym-722446"></a>

## UE::Net::Private::InitializeTestArrayValue

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetChunkedArray.cpp, строка 9 · function

```
void UE::Net::Private::InitializeTestArrayValue(TNetChunkedArray<int32> & Arr)
```

AST · строки 9–15

```
11 Цикл — for (int32 Index = 0; Index < Arr.Num(); Index++)
13   Записывает в Arr[Index] значение Index
```

<a id="sym-722447"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetChunkedArray.cpp, строка 17 · function

```
UE::Net::Private::UE_NET_TEST(TNetChunkedArray,MemoryInitializationTypes)
```

AST · строки 17–41

```
19 Операция — struct TestStruct { TestStruct() : VarA(10), VarB(20) {}; int32 VarA; int32 VarB; }
27 Объявляет — TNetChunkedArray<TestStruct> ArrStruct1(100, EInitMemory::Constructor);
28 Цикл — for (int32 Index = 0; Index < ArrStruct1.Num(); Index++)
30   Вызывает UE_NET_ASSERT_EQ(ArrStruct1[Index].VarA, 10)
31   Вызывает UE_NET_ASSERT_EQ(ArrStruct1[Index].VarB, 20)
35 Объявляет — TNetChunkedArray<TestStruct> ArrStruct2(100, EInitMemory::Zero);
36 Цикл — for (int32 Index = 0; Index < ArrStruct2.Num(); Index++)
38   Вызывает UE_NET_ASSERT_EQ(ArrStruct2[Index].VarA, 0)
39   Вызывает UE_NET_ASSERT_EQ(ArrStruct2[Index].VarB, 0)
```

<a id="sym-722448"></a>

## UE::Net::Private::UE_NET_TEST::TestStruct::TestStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetChunkedArray.cpp, строка 21 · function

```
UE::Net::Private::UE_NET_TEST::TestStruct::TestStruct()
```

AST · строки 21–21

```
21 Инициализирует — : VarA(10), VarB(20)
21 Пустое тело функции.
```

<a id="sym-722449"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetChunkedArray.cpp, строка 43 · function

```
UE::Net::Private::UE_NET_TEST(TNetChunkedArray,CopySemantics)
```

AST · строки 43–84

```
46 Объявляет — TNetChunkedArray<int32> ArrEmpty(0, EInitMemory::Zero);
49 Объявляет — TNetChunkedArray<int32> ArrChunked(200);
50 Вызывает ArrChunked.AddToIndexZeroed(310)
51 Вызывает InitializeTestArrayValue(ArrChunked)
55 Объявляет — TNetChunkedArray<int32> CopyEmpty(ArrEmpty);
56 Вызывает UE_NET_ASSERT_EQ(0, CopyEmpty.Num())
57 Вызывает UE_NET_ASSERT_EQ(ArrEmpty.Capacity(), CopyEmpty.Capacity())
59 Объявляет — TNetChunkedArray<int32> CopyChunked(ArrChunked);
60 Вызывает UE_NET_ASSERT_EQ(ArrChunked.Num(), CopyChunked.Num())
61 Вызывает UE_NET_ASSERT_EQ(ArrChunked.Capacity(), CopyChunked.Capacity())
62 Цикл — for (int32 Index = 0; Index < ArrChunked.Num(); Index++)
64   Вызывает UE_NET_ASSERT_EQ(ArrChunked[Index], CopyChunked[Index])
70 Объявляет — TNetChunkedArray<int32> CopyEmpty;
71 Записывает в CopyEmpty значение ArrEmpty
72 Вызывает UE_NET_ASSERT_EQ(0, CopyEmpty.Num())
73 Вызывает UE_NET_ASSERT_EQ(ArrEmpty.Capacity(), CopyEmpty.Capacity())
75 Объявляет — TNetChunkedArray<int32> CopyChunked;
76 Записывает в CopyChunked значение ArrChunked
77 Вызывает UE_NET_ASSERT_EQ(ArrChunked.Num(), CopyChunked.Num())
78 Вызывает UE_NET_ASSERT_EQ(ArrChunked.Capacity(), CopyChunked.Capacity())
79 Цикл — for (int32 Index = 0; Index < ArrChunked.Num(); Index++)
81   Вызывает UE_NET_ASSERT_EQ(ArrChunked[Index], CopyChunked[Index])
```

<a id="sym-722450"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetChunkedArray.cpp, строка 86 · function

```
UE::Net::Private::UE_NET_TEST(TNetChunkedArray,MoveSemantics)
```

AST · строки 86–132

```
90 Объявляет — TNetChunkedArray<int32> ArrEmpty(0, EInitMemory::Zero);
91 Объявляет — TNetChunkedArray<int32> MovedEmpty(MoveTemp(ArrEmpty));
92 Вызывает UE_NET_ASSERT_EQ(0, MovedEmpty.Num())
93 Вызывает UE_NET_ASSERT_EQ(0, MovedEmpty.Capacity())
94 Вызывает UE_NET_ASSERT_EQ(0, ArrEmpty.Num())
95 Вызывает UE_NET_ASSERT_EQ(0, ArrEmpty.Capacity())
97 Объявляет — TNetChunkedArray<int32> ArrChunked(200);
98 Вызывает ArrChunked.AddToIndexZeroed(310)
99 Вызывает InitializeTestArrayValue(ArrChunked)
100 Объявляет — TNetChunkedArray<int32> MovedChunked(MoveTemp(ArrChunked));
101 Вызывает UE_NET_ASSERT_EQ(311, MovedChunked.Num())
102 Вызывает UE_NET_ASSERT_EQ(400, MovedChunked.Capacity())
103 Вызывает UE_NET_ASSERT_EQ(0, ArrChunked.Num())
104 Вызывает UE_NET_ASSERT_EQ(0, ArrChunked.Capacity())
105 Цикл — for (int32 Index = 0; Index < MovedChunked.Num(); Index++)
107   Вызывает UE_NET_ASSERT_EQ(MovedChunked[Index], Index)
113 Объявляет — TNetChunkedArray<int32> MovedEmpty;
114 Записывает в MovedEmpty значение TNetChunkedArray<int32>(0, EInitMemory::Zero)
115 Вызывает UE_NET_ASSERT_EQ(0, MovedEmpty.Num())
116 Вызывает UE_NET_ASSERT_EQ(0, MovedEmpty.Capacity())
118 Объявляет — TNetChunkedArray<int32> ArrChunked(200);
119 Вызывает ArrChunked.AddToIndexZeroed(310)
120 Вызывает InitializeTestArrayValue(ArrChunked)
121 Объявляет — TNetChunkedArray<int32> MovedChunked;
122 Записывает в MovedChunked значение MoveTemp(ArrChunked)
123 Вызывает UE_NET_ASSERT_EQ(311, MovedChunked.Num())
124 Вызывает UE_NET_ASSERT_EQ(400, MovedChunked.Capacity())
125 Вызывает UE_NET_ASSERT_EQ(0, ArrChunked.Num())
126 Вызывает UE_NET_ASSERT_EQ(0, ArrChunked.Capacity())
127 Цикл — for (int32 Index = 0; Index < MovedChunked.Num(); Index++)
129   Вызывает UE_NET_ASSERT_EQ(MovedChunked[Index], Index)
```

<a id="sym-722451"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetChunkedArray.cpp, строка 135 · function

```
UE::Net::Private::UE_NET_TEST(TNetChunkedArray,CopyAndMoveStruct)
```

AST · строки 135–209

```
137 Операция — struct TestStruct { TestStruct() : VarA(10), VarB(20) {}; int32 VarA; int32 VarB; }
146 Объявляет — TNetChunkedArray<TestStruct> ArrStruct(200, EInitMemory::Constructor);
147 Вызывает ArrStruct.AddToIndexZeroed(310)
148 Цикл — for (int32 Index = 0; Index < ArrStruct.Num(); Index++)
150   Записывает в ArrStruct[Index].VarA значение 100
151   Записывает в ArrStruct[Index].VarB значение 200
154 Объявляет — TNetChunkedArray<TestStruct> CopyStruct(ArrStruct);
155 Цикл — for (int32 Index = 0; Index < ArrStruct.Num(); Index++)
157   Вызывает UE_NET_ASSERT_EQ(ArrStruct[Index].VarA, CopyStruct[Index].VarA)
158   Вызывает UE_NET_ASSERT_EQ(ArrStruct[Index].VarB, CopyStruct[Index].VarB)
164 Объявляет — TNetChunkedArray<TestStruct> ArrStruct(200, EInitMemory::Constructor);
165 Вызывает ArrStruct.AddToIndexZeroed(310)
166 Цикл — for (int32 Index = 0; Index < ArrStruct.Num(); Index++)
168   Записывает в ArrStruct[Index].VarA значение 100
169   Записывает в ArrStruct[Index].VarB значение 200
172 Объявляет — TNetChunkedArray<TestStruct> CopyStruct;
173 Записывает в CopyStruct значение ArrStruct
174 Цикл — for (int32 Index = 0; Index < ArrStruct.Num(); Index++)
176   Вызывает UE_NET_ASSERT_EQ(ArrStruct[Index].VarA, CopyStruct[Index].VarA)
177   Вызывает UE_NET_ASSERT_EQ(ArrStruct[Index].VarB, CopyStruct[Index].VarB)
183 Объявляет — TNetChunkedArray<TestStruct> ArrStruct(200, EInitMemory::Constructor);
184 Вызывает ArrStruct.AddToIndexZeroed(310)
185 Цикл — for (int32 Index = 0; Index < ArrStruct.Num(); Index++)
187   Записывает в ArrStruct[Index].VarA значение 100
188   Записывает в ArrStruct[Index].VarB значение 200
191 Объявляет — TNetChunkedArray<TestStruct> MoveStruct(MoveTemp(ArrStruct));
192 Цикл — for (int32 Index = 0; Index < MoveStruct.Num(); Index++)
194   Вызывает UE_NET_ASSERT_EQ(MoveStruct[Index].VarA, 100)
195   Вызывает UE_NET_ASSERT_EQ(MoveStruct[Index].VarB, 200)
201 Объявляет — TNetChunkedArray<TestStruct> MoveStruct;
202 Записывает в MoveStruct значение TNetChunkedArray<TestStruct>(200, EInitMemory::Constructor)
203 Цикл — for (int32 Index = 0; Index < MoveStruct.Num(); Index++)
205   Вызывает UE_NET_ASSERT_EQ(MoveStruct[Index].VarA, 10)
206   Вызывает UE_NET_ASSERT_EQ(MoveStruct[Index].VarB, 20)
```

<a id="sym-722452"></a>

## UE::Net::Private::UE_NET_TEST::TestStruct::TestStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetChunkedArray.cpp, строка 139 · function

```
UE::Net::Private::UE_NET_TEST::TestStruct::TestStruct()
```

AST · строки 139–139

```
139 Инициализирует — : VarA(10), VarB(20)
139 Пустое тело функции.
```

<a id="sym-722453"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 15 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FNetPacketNotify::SequenceNumberT & SequenceNumber)
```

Границы Ctags · строки 15–18

```
17 Возвращает Message << SequenceNumber.Get()
```

<a id="sym-722454"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 20 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FNetPacketNotify::SequenceHistoryT & History)
```

Границы Ctags · строки 20–27

```
22 Цикл — for (uint32 WordIt=0U; WordIt<FNetPacketNotify::SequenceHistoryT::WordCount; ++WordIt)
24   Операция — Message << History.Data()[WordIt]
26 Возвращает Message
```

<a id="sym-722455"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FNetPacketNotifyTestUtil

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 40 · function

```
UE::Net::Private::FNetPacketNotifyTestUtil::FNetPacketNotifyTestUtil()
```

AST · строки 40–43

```
42 Вызывает DefaultNotify.Init(FNetPacketNotify::SequenceNumberT(-1), FNetPacketNotify::SequenceNumberT(0))
```

<a id="sym-722456"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::InitHistory

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 47 · function

```
void UE::Net::Private::FNetPacketNotifyTestUtil::InitHistory(FNetPacketNotify::SequenceHistoryT & History,const T & DataToSet)
```

AST · строки 47–56

```
49 Объявляет — const SIZE_T Count = sizeof(T) / sizeof(DataToSet[0]);
50 Операция — static_assert(Count <= FNetPacketNotify::SequenceHistoryT::WordCount, "DataToSet array cannot be larger HistoryBuffer");
52 Цикл — for (SIZE_T It=0; It < Count; ++It)
54   Записывает в History.Data()[It] значение DataToSet[It]
```

<a id="sym-722457"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::PretendReceiveSeq

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 59 · function

```
int32 UE::Net::Private::FNetPacketNotifyTestUtil::PretendReceiveSeq(FNetPacketNotify & PacketNotify,FNetPacketNotify::SequenceNumberT Seq,bool Ack=true)
```

AST · строки 59–77

```
61 Объявляет — FNetPacketNotify::FNotificationHeader Data;
62 Записывает в Data.Seq значение Seq
63 Записывает в Data.AckedSeq значение PacketNotify.GetOutAckSeq()
64 Записывает в Data.History значение FNetPacketNotify::SequenceHistoryT(0)
65 Записывает в Data.HistoryWordCount значение 1
67 Объявляет — FNetPacketNotify::SequenceNumberT::DifferenceT SeqDelta = PacketNotify.Update(Data, [](FNetPacketNotify::SequenceNumberT AckedSequence, bool delivered) {});
68 Если (SeqDelta > 0 && !PacketNotify.IsWaitingForSequenceHistoryFlush())
70   Если (Ack)
72     Вызывает PacketNotify.AckSeq(Seq)
76 Возвращает SeqDelta
```

<a id="sym-722458"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::PretendReceiveSeq::__anondef4b3330202

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 67 · function

```
UE::Net::Private::FNetPacketNotifyTestUtil::PretendReceiveSeq::__anondef4b3330202(FNetPacketNotify::SequenceNumberT AckedSequence, bool delivered)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Пустое тело функции.
```

<a id="sym-722459"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::PretendSendSeq

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 80 · function

```
void UE::Net::Private::FNetPacketNotifyTestUtil::PretendSendSeq(FNetPacketNotify & PacketNotify,FNetPacketNotify::SequenceNumberT LastAckSeq)
```

AST · строки 80–88

```
83 Записывает в PacketNotify.WrittenHistoryWordCount значение 1
84 Записывает в PacketNotify.WrittenInAckSeq значение LastAckSeq
87 Вызывает PacketNotify.CommitAndIncrementOutSeq()
```

<a id="sym-722460"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::PretendAckSequenceNumbers

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 92 · function

```
void UE::Net::Private::FNetPacketNotifyTestUtil::PretendAckSequenceNumbers(FNetPacketNotify & PacketNotify,const T & InSequenceNumbers)
```

AST · строки 92–100

```
94 Объявляет — SIZE_T SequenceNumberCount = sizeof(InSequenceNumbers) / sizeof(InSequenceNumbers[0]);
96 Цикл — for (SIZE_T I=0; I<SequenceNumberCount; ++I)
98   Вызывает FNetPacketNotifyTestUtil::PretendReceiveSeq(PacketNotify, InSequenceNumbers[I])
```

<a id="sym-722461"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::PretendReceivedPacket

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 104 · function

```
SIZE_T UE::Net::Private::FNetPacketNotifyTestUtil::PretendReceivedPacket(FNetPacketNotify & PacketNotify,const FNetPacketNotify::FNotificationHeader Data,T & OutSequenceNumbers)
```

AST · строки 104–122

```
106 Объявляет — SIZE_T NotificationCount = 0;
108 Объявляет — auto HandleAck = [&OutSequenceNumbers, &NotificationCount](FNetPacketNotify::SequenceNumberT Seq, bool delivered) { const SIZE_T MaxSequenceNumberCount = sizeof(OutSequenceNumbers) / sizeof(OutSequenceNumbers[0]); if (delivered) { if (NotificationCount < MaxSequenceNumberCount) { OutSequenceNumbers[NotificationCount] = Seq; } ++NotificationCount; } };
121 Возвращает PacketNotify.Update(Data, HandleAck)
```

<a id="sym-722462"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::PretendReceivedPacket::__anondef4b3330302

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 109 · function

```
UE::Net::Private::FNetPacketNotifyTestUtil::PretendReceivedPacket::__anondef4b3330302(FNetPacketNotify::SequenceNumberT Seq, bool delivered)
```

Лямбда AST · строки 109–120

```
108 Захват лямбды — [&OutSequenceNumbers, &NotificationCount]
110 Объявляет — const SIZE_T MaxSequenceNumberCount = sizeof(OutSequenceNumbers) / sizeof(OutSequenceNumbers[0]);
112 Если (delivered)
114   Если (NotificationCount < MaxSequenceNumberCount)
116     Записывает в OutSequenceNumbers[NotificationCount] значение Seq
118   Операция — ++NotificationCount
```

<a id="sym-722463"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::FTestNode

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 138 · function

```
UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::FTestNode(FNetPacketNotify::SequenceNumberT FirstSequence=0)
```

AST · строки 138–145

```
140 Записывает в InPacketId значение FirstSequence.Get() - 1U
141 Записывает в OutPacketId значение FirstSequence.Get()
142 Записывает в LastNotifiedPacketId значение OutPacketId - 1
144 Вызывает PacketNotify.Init(FNetPacketNotify::SequenceNumberT::SequenceT(InPacketId), FNetPacketNotify::SequenceNumberT::SequenceT(OutPacketId))
```

<a id="sym-722464"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::FTestNode

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 147 · function

```
UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::FTestNode(FNetPacketNotify::SequenceNumberT InSequnce,FNetPacketNotify::SequenceNumberT OutSequnce)
```

AST · строки 147–154

```
149 Записывает в InPacketId значение InSequnce.Get()
150 Записывает в OutPacketId значение OutSequnce.Get()
151 Записывает в LastNotifiedPacketId значение OutPacketId - 1
153 Вызывает PacketNotify.Init(FNetPacketNotify::SequenceNumberT::SequenceT(InPacketId), FNetPacketNotify::SequenceNumberT::SequenceT(OutPacketId))
```

<a id="sym-722465"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::Send

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 156 · function

```
const FBitWriter & UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::Send(bool ResetWriter=true)
```

Границы Ctags · строки 156–173

```
158 Объявляет — const SIZE_T CurrentHistoryWordCount = FMath::Clamp<SIZE_T>((PacketNotify.GetCurrentSequenceHistoryLength() + FNetPacketNotify::SequenceHistoryT::BitsPerWord - 1u) / FNetPacketNotify::SequenceHistoryT::BitsPerWord, 1u, FNetPacketNotify::SequenceHistoryT::WordCount);
160 Объявляет — FNetPacketNotify::FNotificationHeader Data;
162 Если (ResetWriter)
164   Вызывает Writer.Reset()
167 Вызывает PacketNotify.WriteHeader(Writer)
168 Вызывает PacketNotify.CommitAndIncrementOutSeq()
170 Операция — ++OutPacketId
172 Возвращает Writer
```

<a id="sym-722466"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::SendBurst

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 175 · function

```
const FBitWriter & UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::SendBurst(int32 NumPackets,bool bResetWriter=true)
```

Границы Ctags · строки 175–188

```
177 Если (bResetWriter)
179   Вызывает Writer.Reset()
181 Цикл с условием — while (NumPackets > 0)
183   Вызывает Send(false)
184   Операция — --NumPackets
187 Возвращает Writer
```

<a id="sym-722467"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::Receive

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 192 · function

```
bool UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::Receive(const FBitWriter & IncomingData,const FTestNode * From=nullptr)
```

AST · строки 192–244

```
194 Объявляет — bool bSuccess = true;
196 Объявляет — auto HandlePacketNotification = [&](FNetPacketNotify::SequenceNumberT Seq, bool bDelivered) { ++LastNotifiedPacketId; // Sanity check if (!ensure(FNetPacketNotify::SequenceNumberT(FNetPacketNotify::SequenceNumberT::SequenceT(LastNotifiedPacketId)) == Seq)) { bSuccess = false; } if (bDelivered) { AcknowledgedPackets.Add(LastNotifiedPacketId); if (!ensure(!From || From->AcceptedInPackets.Contains(LastNotifiedPacketId))) { bSuccess = false; } } else { if (!ensure(!From || !From->AcceptedInPackets.Contains(LastNotifiedPacketId))) { bSuccess = false; } } };
223 Объявляет — FBitReader Reader(IncomingData.GetData(), IncomingData.GetNumBits());
225 Объявляет — FNetPacketNotify::FNotificationHeader Header;
226 Вызывает PacketNotify.ReadHeader(Header, Reader)
228 Объявляет — const uint32 SequenceDelta = PacketNotify.Update(Header, HandlePacketNotification);
229 Если (SequenceDelta > 0U)
231   Обновляет InPacketId операцией += с SequenceDelta
234   Вызывает check(FNetPacketNotify::SequenceNumberT(FNetPacketNotify::SequenceNumberT::SequenceT(InPacketId)) == PacketNotify.InSeq)
236   Если (!PacketNotify.IsWaitingForSequenceHistoryFlush())
238     Вызывает PacketNotify.AckSeq(FNetPacketNotify::SequenceNumberT::SequenceT(InPacketId))
239     Вызывает AcceptedInPackets.Add(InPacketId)
243 Возвращает bSuccess
```

<a id="sym-722468"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::Receive::__anondef4b3330402

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 197 · function

```
UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::Receive::__anondef4b3330402(FNetPacketNotify::SequenceNumberT Seq, bool bDelivered)
```

Лямбда AST · строки 197–221

```
196 Захват лямбды — [&]
198 Операция — ++LastNotifiedPacketId
201 Если (!ensure(FNetPacketNotify::SequenceNumberT(FNetPacketNotify::SequenceNumberT::SequenceT(LastNotifiedPacketId)) == Seq))
203   Записывает в bSuccess значение false
206 Если (bDelivered)
208   Вызывает AcknowledgedPackets.Add(LastNotifiedPacketId)
209   Если (!ensure(!From || From->AcceptedInPackets.Contains(LastNotifiedPacketId)))
211     Записывает в bSuccess значение false
214 Иначе
216   Если (!ensure(!From || !From->AcceptedInPackets.Contains(LastNotifiedPacketId)))
218     Записывает в bSuccess значение false
```

<a id="sym-722469"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::ReceiveBurst

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 248 · function

```
bool UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::ReceiveBurst(const FBitWriter & IncomingData,const FTestNode * From=nullptr)
```

AST · строки 248–303

```
250 Объявляет — bool bSuccess = true;
252 Объявляет — auto HandlePacketNotification = [&](FNetPacketNotify::SequenceNumberT Seq, bool bDelivered) { ++LastNotifiedPacketId; // Sanity check if (!ensure(FNetPacketNotify::SequenceNumberT(FNetPacketNotify::SequenceNumberT::SequenceT(LastNotifiedPacketId)) == Seq)) { bSuccess = false; } if (bDelivered) { AcknowledgedPackets.Add(LastNotifiedPacketId); if (!ensure(!From || From->AcceptedInPackets.Contains(LastNotifiedPacketId))) { bSuccess = false; } } else { if (!ensure(!From || !From->AcceptedInPackets.Contains(LastNotifiedPacketId))) { bSuccess = false; } } };
279 Объявляет — FBitReader Reader(IncomingData.GetData(), IncomingData.GetNumBits());
281 Цикл с условием — while (Reader.GetBytesLeft() > 0)
283   Объявляет — FNetPacketNotify::FNotificationHeader Header;
284   Вызывает PacketNotify.ReadHeader(Header, Reader)
286   Объявляет — const uint32 SequenceDelta = PacketNotify.Update(Header, HandlePacketNotification);
287   Если (SequenceDelta > 0U)
289     Обновляет InPacketId операцией += с SequenceDelta
292     Вызывает check(FNetPacketNotify::SequenceNumberT(FNetPacketNotify::SequenceNumberT::SequenceT(InPacketId)) == PacketNotify.InSeq)
294     Если (!PacketNotify.IsWaitingForSequenceHistoryFlush())
296       Вызывает PacketNotify.AckSeq(FNetPacketNotify::SequenceNumberT::SequenceT(InPacketId))
297       Вызывает AcceptedInPackets.Add(InPacketId)
302 Возвращает bSuccess
```

<a id="sym-722470"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::ReceiveBurst::__anondef4b3330502

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 253 · function

```
UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::ReceiveBurst::__anondef4b3330502(FNetPacketNotify::SequenceNumberT Seq, bool bDelivered)
```

Лямбда AST · строки 253–277

```
252 Захват лямбды — [&]
254 Операция — ++LastNotifiedPacketId
257 Если (!ensure(FNetPacketNotify::SequenceNumberT(FNetPacketNotify::SequenceNumberT::SequenceT(LastNotifiedPacketId)) == Seq))
259   Записывает в bSuccess значение false
262 Если (bDelivered)
264   Вызывает AcknowledgedPackets.Add(LastNotifiedPacketId)
265   Если (!ensure(!From || From->AcceptedInPackets.Contains(LastNotifiedPacketId)))
267     Записывает в bSuccess значение false
270 Иначе
272   Если (!ensure(!From || !From->AcceptedInPackets.Contains(LastNotifiedPacketId)))
274     Записывает в bSuccess значение false
```

<a id="sym-722471"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::ReceiveWithCallback

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 308 · function

```
bool UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::ReceiveWithCallback(const FBitWriter & IncomingData,T && Functor,const FTestNode * From=nullptr)
```

AST · строки 308–363

```
310 Объявляет — bool bSuccess = true;
312 Объявляет — auto HandlePacketNotification = [&](FNetPacketNotify::SequenceNumberT Seq, bool bDelivered) { ++LastNotifiedPacketId; // Sanity check if (!ensure(FNetPacketNotify::SequenceNumberT(FNetPacketNotify::SequenceNumberT::SequenceT(LastNotifiedPacketId)) == Seq)) { bSuccess = false; } if (bDelivered) { AcknowledgedPackets.Add(LastNotifiedPacketId); if (!ensure(!From || From->AcceptedInPackets.Contains(LastNotifiedPacketId))) { bSuccess = false; } } else { if (!ensure(!From || !From->AcceptedInPackets.Contains(LastNotifiedPacketId))) { bSuccess = false; } } };
339 Объявляет — FBitReader Reader(IncomingData.GetData(), IncomingData.GetNumBits());
341 Объявляет — FNetPacketNotify::FNotificationHeader Header;
342 Вызывает PacketNotify.ReadHeader(Header, Reader)
344 Объявляет — const uint32 SequenceDelta = PacketNotify.Update(Header, HandlePacketNotification);
345 Если (SequenceDelta > 0U)
347   Обновляет InPacketId операцией += с SequenceDelta
350   Вызывает check(FNetPacketNotify::SequenceNumberT(FNetPacketNotify::SequenceNumberT::SequenceT(InPacketId)) == PacketNotify.InSeq)
352   Если (!PacketNotify.IsWaitingForSequenceHistoryFlush())
355     Вызывает Functor()
357     Вызывает PacketNotify.AckSeq(FNetPacketNotify::SequenceNumberT::SequenceT(InPacketId))
358     Вызывает AcceptedInPackets.Add(InPacketId)
362 Возвращает bSuccess
```

<a id="sym-722472"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::ReceiveWithCallback::__anondef4b3330602

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 313 · function

```
UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::ReceiveWithCallback::__anondef4b3330602(FNetPacketNotify::SequenceNumberT Seq, bool bDelivered)
```

Лямбда AST · строки 313–337

```
312 Захват лямбды — [&]
314 Операция — ++LastNotifiedPacketId
317 Если (!ensure(FNetPacketNotify::SequenceNumberT(FNetPacketNotify::SequenceNumberT::SequenceT(LastNotifiedPacketId)) == Seq))
319   Записывает в bSuccess значение false
322 Если (bDelivered)
324   Вызывает AcknowledgedPackets.Add(LastNotifiedPacketId)
325   Если (!ensure(!From || From->AcceptedInPackets.Contains(LastNotifiedPacketId)))
327     Записывает в bSuccess значение false
330 Иначе
332   Если (!ensure(!From || !From->AcceptedInPackets.Contains(LastNotifiedPacketId)))
334     Записывает в bSuccess значение false
```

<a id="sym-722473"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::SendAndDeliverTo

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 365 · function

```
void UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::SendAndDeliverTo(FTestNode & Target)
```

AST · строки 365–368

```
367 Вызывает Target.Receive(Send())
```

<a id="sym-722474"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::SendRange

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 370 · function

```
void UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::SendRange(TArrayView<const uint32> PacketIds,bool bResetWriter=true)
```

AST · строки 370–387

```
372 Если (bResetWriter)
374   Вызывает Writer.Reset()
376 Перебор — for (const uint32 PacketId : PacketIds)
379   Объявляет — FBitWriterMark Mark(Writer);
380   Цикл с условием — while (PacketId != OutPacketId)
382     Вызывает Send(false)
384   Вызывает Mark.Pop(Writer)
385   Вызывает Send(false)
```

<a id="sym-722475"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::SendAndDeliverTo

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 389 · function

```
void UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::SendAndDeliverTo(FTestNode & Target,TArrayView<const uint32> PacketIds)
```

AST · строки 389–393

```
391 Вызывает SendRange(PacketIds)
392 Вызывает Target.ReceiveBurst(Writer)
```

<a id="sym-722476"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::ValidateAcknowledgedPackets

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 395 · function

```
bool UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::ValidateAcknowledgedPackets(TArrayView<const uint32> ExpectedPacketIds) const
```

AST · строки 395–411

```
397 Если (AcknowledgedPackets.Num() != ExpectedPacketIds.Num())
399   Возвращает false
401 Объявляет — const int32 MaxCount = FMath::Min(AcknowledgedPackets.Num(), ExpectedPacketIds.Num());
402 Цикл — for (int32 I = 0; I < MaxCount; ++I)
404   Если (AcknowledgedPackets[I] != ExpectedPacketIds[I])
406     Вызывает UE_LOGF(LogNetTraffic, Error, "Ack %u != Exp %u index %u", AcknowledgedPackets[I], ExpectedPacketIds[I], I)
407     Возвращает false
410 Возвращает true
```

<a id="sym-722477"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::ValidateAcceptedPackets

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 413 · function

```
bool UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::ValidateAcceptedPackets(TArrayView<const uint32> ExpectedPacketIds) const
```

Результат определяет оператор == для левого операнда AcceptedInPackets и правого операнда ExpectedPacketIds.

AST · строки 413–416

```
415 Возвращает AcceptedInPackets == ExpectedPacketIds
```

<a id="sym-722478"></a>

## UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::ValidateExpectedAcceptedPackets

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 418 · function

```
bool UE::Net::Private::FNetPacketNotifyTestUtil::FTestNode::ValidateExpectedAcceptedPackets()
```

AST · строки 418–421

```
420 Возвращает ValidateAcceptedPackets(MakeArrayView(ExpectedAcceptedInPackets))
```

<a id="sym-722479"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 425 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,Fill)
```

AST · строки 425–442

```
427 Объявляет — FNetPacketNotify Acks = DefaultNotify;
429 Объявляет — FNetPacketNotify::SequenceNumberT ExpectedInSeq(30);
430 Объявляет — FNetPacketNotify::SequenceHistoryT ExpectedInSeqHistory(0x55555555u, 1);
432 Цикл — for (FNetPacketNotify::SequenceNumberT::SequenceT I = 0U; I < 16U; ++I)
434   Вызывает FNetPacketNotifyTestUtil::PretendReceiveSeq(Acks, I * 2U)
438 Вызывает UE_NET_ASSERT_EQ(Acks.GetInSeq(), ExpectedInSeq)
441 Вызывает UE_NET_ASSERT_EQ(Acks.GetInSeqHistory(), ExpectedInSeqHistory)
```

<a id="sym-722480"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 444 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,DropEveryOther)
```

AST · строки 444–461

```
446 Объявляет — FNetPacketNotify Acks = DefaultNotify;
448 Объявляет — FNetPacketNotify::SequenceNumberT ExpectedInSeq(31U);
449 Объявляет — FNetPacketNotify::SequenceHistoryT ExpectedInSeqHistory(0xffffffffu, 1U);
451 Цикл — for (FNetPacketNotify::SequenceNumberT::SequenceT I=0U; I<32U; ++I)
453   Вызывает FNetPacketNotifyTestUtil::PretendReceiveSeq(Acks, I, true)
457 Вызывает UE_NET_ASSERT_EQ(Acks.GetInSeq(), ExpectedInSeq)
460 Вызывает UE_NET_ASSERT_EQ(Acks.GetInSeqHistory(), ExpectedInSeqHistory)
```

<a id="sym-722481"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 463 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,SequenceNumberOverflow)
```

AST · строки 463–498

```
465 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogNetTraffic, ELogVerbosity::Error)
467 Объявляет — FNetPacketNotify Acks = DefaultNotify;
469 Объявляет — const FNetPacketNotify::SequenceNumberT MaxWindowSeq(FNetPacketNotify::SequenceNumberT::SeqNumberHalf);
470 Объявляет — const FNetPacketNotify::SequenceNumberT ExpectedInSeq(0);
473 Вызывает UE_NET_ASSERT_NE(Acks.GetInSeq(), ExpectedInSeq)
476 Вызывает FNetPacketNotifyTestUtil::PretendReceiveSeq(Acks, ExpectedInSeq, true)
479 Вызывает UE_NET_ASSERT_EQ(Acks.GetInSeq(), ExpectedInSeq)
480 Вызывает UE_NET_ASSERT_EQ(Acks.GetInAckSeq(), ExpectedInSeq)
483 Вызывает FNetPacketNotifyTestUtil::PretendReceiveSeq(Acks, MaxWindowSeq, true)
484 Вызывает UE_NET_ASSERT_EQ(Acks.GetInSeq(), ExpectedInSeq)
485 Вызывает UE_NET_ASSERT_EQ(Acks.GetInAckSeq(), ExpectedInSeq)
488 Объявляет — const FNetPacketNotify::SequenceNumberT NextExpectedInSeq(1);
489 Вызывает FNetPacketNotifyTestUtil::PretendReceiveSeq(Acks, NextExpectedInSeq, true)
490 Вызывает UE_NET_ASSERT_EQ(Acks.GetInSeq(), NextExpectedInSeq)
491 Вызывает UE_NET_ASSERT_EQ(Acks.GetInAckSeq(), NextExpectedInSeq)
494 Вызывает FNetPacketNotifyTestUtil::PretendReceiveSeq(Acks, MaxWindowSeq, true)
495 Вызывает UE_NET_ASSERT_GT(Acks.GetInSeq(), NextExpectedInSeq)
496 Вызывает UE_NET_ASSERT_GT(Acks.GetInAckSeq(), NextExpectedInSeq)
497 Вызывает UE_NET_ASSERT_TRUE(Acks.IsWaitingForSequenceHistoryFlush())
```

<a id="sym-722482"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 500 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,BurstDrop)
```

AST · строки 500–517

```
502 Объявляет — FNetPacketNotify Acks = DefaultNotify;
504 Объявляет — FNetPacketNotify::SequenceNumberT ExpectedInSeq(128);
505 Объявляет — FNetPacketNotify::SequenceHistoryT ExpectedInSeqHistory;
506 Объявляет — uint32 ExpectedArray[] = {0x1, 0, 0, 0x20000000 };
507 Вызывает FNetPacketNotifyTestUtil::InitHistory(ExpectedInSeqHistory, ExpectedArray )
510 Вызывает FNetPacketNotifyTestUtil::PretendReceiveSeq(Acks, 3)
513 Вызывает FNetPacketNotifyTestUtil::PretendReceiveSeq(Acks, 128)
515 Вызывает UE_NET_ASSERT_EQ(Acks.GetInSeq(), ExpectedInSeq)
516 Вызывает UE_NET_ASSERT_EQ(Acks.GetInSeqHistory(), ExpectedInSeqHistory)
```

<a id="sym-722483"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 519 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,CreateHistory)
```

AST · строки 519–533

```
521 Объявляет — FNetPacketNotify Acks = DefaultNotify;
523 Объявляет — const FNetPacketNotify::SequenceNumberT ExpectedInSeq(18);
524 Объявляет — const FNetPacketNotify::SequenceHistoryT ExpectedInSeqHistory(0x8853u);
526 Объявляет — const FNetPacketNotify::SequenceNumberT AckdPacketIds[] = {3, 7, 12, 14, 17, 18};
527 Объявляет — const SIZE_T ExpectedCount = sizeof(AckdPacketIds)/sizeof((AckdPacketIds)[0]);
529 Вызывает FNetPacketNotifyTestUtil::PretendAckSequenceNumbers(Acks, AckdPacketIds)
531 Вызывает UE_NET_ASSERT_EQ(Acks.GetInSeq(), ExpectedInSeq)
532 Вызывает UE_NET_ASSERT_EQ(Acks.GetInSeqHistory(), ExpectedInSeqHistory)
```

<a id="sym-722484"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 535 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,Notifications)
```

AST · строки 535–562

```
537 Объявляет — FNetPacketNotify Acks = DefaultNotify;
539 Объявляет — static const FNetPacketNotify::SequenceNumberT ExpectedAckdPacketIds[] = {3, 7, 12, 14, 17, 18};
540 Объявляет — static const SIZE_T ExpectedCount = sizeof(ExpectedAckdPacketIds)/sizeof((ExpectedAckdPacketIds)[0]);
542 Объявляет — FNetPacketNotify::SequenceNumberT RcvdAcks[ExpectedCount] = { 0 };
543 Объявляет — SIZE_T RcvdCount = 0;
546 Объявляет — FNetPacketNotify::FNotificationHeader Data;
547 Записывает в Data.Seq значение FNetPacketNotify::SequenceNumberT(0)
548 Записывает в Data.AckedSeq значение FNetPacketNotify::SequenceNumberT(18)
549 Записывает в Data.History значение FNetPacketNotify::SequenceHistoryT(0x8853u)
550 Записывает в Data.HistoryWordCount значение 1
553 Цикл — for (SIZE_T It=0; It <= 18; ++It)
555   Вызывает FNetPacketNotifyTestUtil::PretendSendSeq(Acks, 0)
558 Объявляет — SIZE_T DeltaSeq = FNetPacketNotifyTestUtil::PretendReceivedPacket(Acks, Data, RcvdAcks);
560 Вызывает UE_NET_ASSERT_EQ(DeltaSeq, SIZE_T(1))
561 Вызывает UE_NET_ASSERT_EQ(FPlatformMemory::Memcmp(ExpectedAckdPacketIds, RcvdAcks, sizeof(ExpectedAckdPacketIds)), 0)
```

<a id="sym-722485"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 564 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,ReceiveInvalidAck)
```

AST · строки 564–590

```
566 Объявляет — FNetPacketNotify Acks = DefaultNotify;
568 Объявляет — static const FNetPacketNotify::SequenceNumberT ExpectedAckdPacketIds[] = {3, 7, 12, 14, 17, 18};
569 Объявляет — static const SIZE_T ExpectedCount = sizeof(ExpectedAckdPacketIds)/sizeof((ExpectedAckdPacketIds)[0]);
571 Объявляет — FNetPacketNotify::SequenceNumberT RcvdAcks[ExpectedCount] = { 0 };
572 Объявляет — SIZE_T RcvdCount = 0;
575 Объявляет — FNetPacketNotify::FNotificationHeader Data;
576 Записывает в Data.Seq значение FNetPacketNotify::SequenceNumberT(0)
577 Записывает в Data.AckedSeq значение FNetPacketNotify::SequenceNumberT(19)
578 Записывает в Data.History значение FNetPacketNotify::SequenceHistoryT(0x8853u)
579 Записывает в Data.HistoryWordCount значение 1
582 Цикл — for (SIZE_T It=0; It <= 18; ++It)
584   Вызывает FNetPacketNotifyTestUtil::PretendSendSeq(Acks, FNetPacketNotify::SequenceNumberT(0U))
587 Объявляет — SIZE_T DeltaSeq = FNetPacketNotifyTestUtil::PretendReceivedPacket(Acks, Data, RcvdAcks);
589 Вызывает UE_NET_ASSERT_EQ(DeltaSeq, SIZE_T(0))
```

<a id="sym-722486"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 592 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,FillSeqWindowWitNoMargin)
```

AST · строки 592–624

```
594 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogNetTraffic, ELogVerbosity::Error)
597 Перебор — for (FNetPacketNotify::SequenceNumberT SeqOffset : {FNetPacketNotify::SequenceNumberT(0), FNetPacketNotify::SequenceNumberT(3)})
599   Объявляет — FNetPacketNotify PacketNotify = DefaultNotify;
600   Цикл — for (FNetPacketNotify::SequenceNumberT It = 0; It < FNetPacketNotify::MaxSequenceHistoryLength - 1; ++It)
602     Вызывает PretendSendSeq(PacketNotify, SeqOffset)
604   Вызывает UE_NET_ASSERT_FALSE_MSG(PacketNotify.IsSequenceWindowFull(), "Test SeqWindowFull {0, MaxSequenceHistoryLength - 2}")
607   Вызывает FNetPacketNotifyTestUtil::PretendSendSeq(PacketNotify, SeqOffset)
608   Вызывает UE_NET_ASSERT_TRUE_MSG(PacketNotify.IsSequenceWindowFull(), "Test SeqWindowFull {0, MaxSequenceHistoryLength - 1}")
612   Объявляет — FNetPacketNotify::FNotificationHeader NotificationData;
613   Записывает в NotificationData.Seq значение 0
614   Записывает в NotificationData.AckedSeq значение PacketNotify.GetOutSeq() - 1
615   Записывает в NotificationData.History значение FNetPacketNotify::SequenceHistoryT(0xFFFFFFFFU, FNetPacketNotify::SequenceHistoryT::WordCount)
616   Записывает в NotificationData.HistoryWordCount значение FNetPacketNotify::SequenceHistoryT::WordCount
618   Вызывает PacketNotify.Update(NotificationData, [this](FNetPacketNotify::SequenceNumberT, bool bWasDelivered) { UE_NET_ASSERT_TRUE_MSG(bWasDelivered, "Test SeqWindowFull all delivered"); })
```

<a id="sym-722487"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE::__anondef4b3330702

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 619 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE::__anondef4b3330702(FNetPacketNotify::SequenceNumberT, bool bWasDelivered)
```

Лямбда AST · строки 619–621

```
618 Захват лямбды — [this]
620 Вызывает UE_NET_ASSERT_TRUE_MSG(bWasDelivered, "Test SeqWindowFull all delivered")
```

<a id="sym-722488"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 626 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,FillSeqWindowWitSafetyMargin)
```

AST · строки 626–639

```
629 Объявляет — constexpr unsigned SafetyMargin = 3;
630 Объявляет — FNetPacketNotify PacketNotify = DefaultNotify;
631 Цикл — for (SIZE_T It = 0; It < FNetPacketNotify::MaxSequenceHistoryLength - 1 - SafetyMargin; ++It)
633   Вызывает FNetPacketNotifyTestUtil::PretendSendSeq(PacketNotify, 0)
635 Вызывает UE_NET_ASSERT_FALSE_MSG(PacketNotify.IsSequenceWindowFull(SafetyMargin), "Test SeqWindowFull Margin 3 {0, MaxSequenceHistoryLength - 2}")
637 Вызывает FNetPacketNotifyTestUtil::PretendSendSeq(PacketNotify, 0)
638 Вызывает UE_NET_ASSERT_TRUE_MSG(PacketNotify.IsSequenceWindowFull(SafetyMargin), "Test SeqWindowFull Margin 3 {0, MaxSequenceHistoryLength - 1}")
```

<a id="sym-722489"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 641 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,TestSendAndReceive)
```

AST · строки 641–653

```
643 Объявляет — FTestNode Src;
644 Объявляет — FTestNode Dst;
647 Вызывает Src.SendAndDeliverTo(Dst)
648 Вызывает Dst.SendAndDeliverTo(Src)
651 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateAcknowledgedPackets({0}))
652 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateAcceptedPackets({0}))
```

<a id="sym-722490"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 655 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,TestIgnoresOutOfBound)
```

AST · строки 655–668

```
658 Объявляет — FTestNode Src(FNetPacketNotify::SequenceNumberT::SeqNumberHalf);
659 Объявляет — FTestNode Dst;
662 Вызывает Src.SendAndDeliverTo(Dst)
663 Вызывает Dst.SendAndDeliverTo(Src)
666 Вызывает UE_NET_ASSERT_EQ(Dst.AcceptedInPackets.Num(), 0)
667 Вызывает UE_NET_ASSERT_EQ(Src.AcknowledgedPackets.Num(), 0)
```

<a id="sym-722491"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 670 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,TestOutOfBoundDoesNotTriggerFlush)
```

AST · строки 670–683

```
672 Объявляет — FTestNode Src;
673 Объявляет — FTestNode Dst;
676 Вызывает Src.SendAndDeliverTo(Dst , {FNetPacketNotify::SequenceNumberT::SeqNumberMax, FNetPacketNotify::SequenceNumberT::SeqNumberMax + 1U})
677 Вызывает Dst.SendAndDeliverTo(Src)
680 Вызывает UE_NET_ASSERT_FALSE(Dst.PacketNotify.IsWaitingForSequenceHistoryFlush())
681 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateAcknowledgedPackets({0}))
682 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateAcceptedPackets({0}))
```

<a id="sym-722492"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 685 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,TestBurstReceiveValidRangeWrapAround)
```

AST · строки 685–704

```
687 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogNetTraffic, ELogVerbosity::Error)
690 Объявляет — FTestNode Src(FNetPacketNotify::SequenceNumberT::SeqNumberHalf + 2);
691 Объявляет — FTestNode Dst(FNetPacketNotify::SequenceNumberT::SeqNumberHalf + 2);
694 Вызывает Dst.ExpectedAcceptedInPackets.Add(FNetPacketNotify::SequenceNumberT::SeqNumberMax)
695 Вызывает Dst.ExpectedAcceptedInPackets.Add(FNetPacketNotify::SequenceNumberT::SeqNumberMax + 1U)
697 Вызывает Src.SendAndDeliverTo(Dst, MakeArrayView(Dst.ExpectedAcceptedInPackets))
698 Вызывает Dst.SendAndDeliverTo(Src)
701 Вызывает UE_NET_ASSERT_FALSE(Dst.PacketNotify.IsWaitingForSequenceHistoryFlush())
702 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateExpectedAcceptedPackets())
703 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateAcknowledgedPackets(MakeArrayView(Dst.AcceptedInPackets)))
```

<a id="sym-722493"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 706 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,TestAcceptsHugeDeltaWithNoPreviousAcks)
```

AST · строки 706–723

```
708 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogNetTraffic, ELogVerbosity::Error)
711 Объявляет — const FNetPacketNotify::SequenceNumberT FirstOutSeq(FNetPacketNotify::SequenceNumberT::SeqNumberHalf - 2);
713 Объявляет — FTestNode Src(-1, FirstOutSeq);
714 Объявляет — FTestNode Dst;
717 Вызывает Src.SendAndDeliverTo(Dst)
718 Вызывает Dst.SendAndDeliverTo(Src)
721 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateAcknowledgedPackets({FirstOutSeq.Get()}))
722 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateAcceptedPackets({FirstOutSeq.Get()}))
```

<a id="sym-722494"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 725 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,TestBurstReceiveValidRange)
```

AST · строки 725–739

```
727 Объявляет — FTestNode Src;
728 Объявляет — FTestNode Dst;
731 Вызывает Src.SendAndDeliverTo(Dst, {0U, LastValidSequenceHistoryIndex})
734 Вызывает Dst.SendAndDeliverTo(Src)
737 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateAcknowledgedPackets({0U, LastValidSequenceHistoryIndex}))
738 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateAcceptedPackets({0U, LastValidSequenceHistoryIndex}))
```

<a id="sym-722495"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 741 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,TestBurstReceiveTriggersWaitForSequenceWindowFlush)
```

AST · строки 741–760

```
743 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogNetTraffic, ELogVerbosity::Error)
745 Объявляет — FTestNode Src;
746 Объявляет — FTestNode Dst;
749 Вызывает Src.SendAndDeliverTo(Dst, {0U, FNetPacketNotify::MaxSequenceHistoryLength})
752 Вызывает Dst.SendAndDeliverTo(Src)
755 Вызывает UE_NET_ASSERT_TRUE(Dst.PacketNotify.IsWaitingForSequenceHistoryFlush())
758 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateAcknowledgedPackets({0U}))
759 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateAcceptedPackets({0U}))
```

<a id="sym-722496"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 762 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,TestReceiveDoesNotTriggersWaitForSequenceWindowFlushIfNoAcks)
```

AST · строки 762–782

```
764 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogNetTraffic, ELogVerbosity::Error)
766 Объявляет — FTestNode Src;
767 Объявляет — FTestNode Dst;
771 Вызывает Src.SendAndDeliverTo(Dst, {FNetPacketNotify::MaxSequenceHistoryLength + 1, FNetPacketNotify::MaxSequenceHistoryLength + 2})
774 Вызывает Dst.SendAndDeliverTo(Src)
777 Вызывает UE_NET_ASSERT_FALSE(Dst.PacketNotify.IsWaitingForSequenceHistoryFlush())
780 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateAcknowledgedPackets({FNetPacketNotify::MaxSequenceHistoryLength + 1, FNetPacketNotify::MaxSequenceHistoryLength + 2}))
781 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateAcceptedPackets({FNetPacketNotify::MaxSequenceHistoryLength + 1, FNetPacketNotify::MaxSequenceHistoryLength + 2}))
```

<a id="sym-722497"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 784 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,TestCanRecoverFromsWaitForSequenceWindowFlush)
```

AST · строки 784–816

```
786 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogNetTraffic, ELogVerbosity::Error)
788 Объявляет — FTestNode Src;
789 Объявляет — FTestNode Dst;
792 Вызывает Src.SendAndDeliverTo(Dst, {0U, FNetPacketNotify::MaxSequenceHistoryLength})
795 Вызывает Dst.SendAndDeliverTo(Src)
798 Вызывает UE_NET_ASSERT_TRUE(Dst.PacketNotify.IsWaitingForSequenceHistoryFlush())
801 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateAcknowledgedPackets({0U}))
802 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateAcceptedPackets({0U}))
805 Вызывает Src.SendAndDeliverTo(Dst, {FNetPacketNotify::MaxSequenceHistoryLength + 1, FNetPacketNotify::MaxSequenceHistoryLength + 2})
808 Вызывает UE_NET_ASSERT_FALSE(Dst.PacketNotify.IsWaitingForSequenceHistoryFlush())
811 Вызывает Dst.SendAndDeliverTo(Src)
814 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateAcknowledgedPackets({0U, FNetPacketNotify::MaxSequenceHistoryLength + 1, FNetPacketNotify::MaxSequenceHistoryLength + 2}))
815 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateAcceptedPackets({0U, FNetPacketNotify::MaxSequenceHistoryLength + 1, FNetPacketNotify::MaxSequenceHistoryLength + 2}))
```

<a id="sym-722498"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 818 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,TestGetBothEndsWaitForSequenceWindowFlush)
```

AST · строки 818–858

```
820 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogNetTraffic, ELogVerbosity::Error)
822 Объявляет — FTestNode Src;
823 Объявляет — FTestNode Dst;
826 Вызывает Src.SendAndDeliverTo(Dst, {0U, FNetPacketNotify::MaxSequenceHistoryLength})
827 Вызывает Dst.SendAndDeliverTo(Src, {0U, FNetPacketNotify::MaxSequenceHistoryLength})
830 Вызывает UE_NET_ASSERT_TRUE(Dst.PacketNotify.IsWaitingForSequenceHistoryFlush())
831 Вызывает UE_NET_ASSERT_TRUE(Src.PacketNotify.IsWaitingForSequenceHistoryFlush())
834 Вызывает Src.SendAndDeliverTo(Dst, {FNetPacketNotify::MaxSequenceHistoryLength + 1, FNetPacketNotify::MaxSequenceHistoryLength + 2})
837 Вызывает UE_NET_ASSERT_FALSE(Dst.PacketNotify.IsWaitingForSequenceHistoryFlush())
840 Вызывает UE_NET_ASSERT_TRUE(Src.PacketNotify.IsWaitingForSequenceHistoryFlush())
843 Вызывает Dst.SendAndDeliverTo(Src, {FNetPacketNotify::MaxSequenceHistoryLength + 1, FNetPacketNotify::MaxSequenceHistoryLength + 2})
846 Вызывает UE_NET_ASSERT_FALSE(Src.PacketNotify.IsWaitingForSequenceHistoryFlush())
847 Вызывает UE_NET_ASSERT_FALSE(Dst.PacketNotify.IsWaitingForSequenceHistoryFlush())
850 Вызывает Src.SendAndDeliverTo(Src)
851 Вызывает Dst.SendAndDeliverTo(Dst)
854 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateAcknowledgedPackets({0, FNetPacketNotify::MaxSequenceHistoryLength + 1, FNetPacketNotify::MaxSequenceHistoryLength + 2}))
855 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateAcceptedPackets({0, FNetPacketNotify::MaxSequenceHistoryLength + 1, FNetPacketNotify::MaxSequenceHistoryLength + 2, FNetPacketNotify::MaxSequenceHistoryLength + 3}))
856 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateAcknowledgedPackets({0, FNetPacketNotify::MaxSequenceHistoryLength + 1, FNetPacketNotify::MaxSequenceHistoryLength + 2}))
857 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateAcceptedPackets({0, FNetPacketNotify::MaxSequenceHistoryLength + 1, FNetPacketNotify::MaxSequenceHistoryLength + 2, FNetPacketNotify::MaxSequenceHistoryLength + 3}))
```

<a id="sym-722499"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 860 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,TestGetBothEndsWaitForSequenceWindowFlushDueToSendWindowOverflow)
```

AST · строки 860–905

```
862 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogNetTraffic, ELogVerbosity::Error)
864 Объявляет — FNetPacketNotify::SequenceNumberT SrcStartingSeq(1024);
865 Объявляет — FNetPacketNotify::SequenceNumberT DstStartingSeq(0);
867 Объявляет — FTestNode Src(DstStartingSeq, SrcStartingSeq + 1);
868 Объявляет — FTestNode Dst(SrcStartingSeq, DstStartingSeq + 1);
871 Вызывает Src.SendBurst(FNetPacketNotify::MaxSequenceHistoryLength + 1)
872 Вызывает Dst.SendBurst(FNetPacketNotify::MaxSequenceHistoryLength + 1)
875 Вызывает Dst.ReceiveBurst(Src.Writer, &Src)
876 Вызывает Src.ReceiveBurst(Dst.Writer, &Dst)
879 Вызывает UE_NET_ASSERT_TRUE(Src.PacketNotify.IsWaitingForSequenceHistoryFlush())
880 Вызывает UE_NET_ASSERT_TRUE(Dst.PacketNotify.IsWaitingForSequenceHistoryFlush())
883 Вызывает Src.SendBurst(1)
884 Вызывает Dst.SendBurst(1)
885 Вызывает Src.ReceiveBurst(Dst.Writer, &Dst)
886 Вызывает Dst.ReceiveBurst(Src.Writer, &Src)
888 Вызывает Src.SendBurst(1)
889 Вызывает Dst.SendBurst(1)
890 Вызывает Src.ReceiveBurst(Dst.Writer, &Dst)
891 Вызывает Dst.ReceiveBurst(Src.Writer, &Src)
894 Вызывает UE_NET_ASSERT_FALSE(Src.PacketNotify.IsWaitingForSequenceHistoryFlush())
895 Вызывает UE_NET_ASSERT_FALSE(Dst.PacketNotify.IsWaitingForSequenceHistoryFlush())
898 Вызывает Src.SendAndDeliverTo(Dst)
899 Вызывает Dst.SendAndDeliverTo(Src)
902 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateAcknowledgedPackets(Dst.AcceptedInPackets))
904 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateAcknowledgedPackets(MakeArrayView(Src.AcceptedInPackets.GetData(), Src.AcceptedInPackets.Num() - 1)))
```

<a id="sym-722500"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 907 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,TestGetBothEndsWaitForSequenceWindowFlushDueToBurstPacketLoss)
```

AST · строки 907–936

```
909 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogNetTraffic, ELogVerbosity::Error)
911 Объявляет — FNetPacketNotify::SequenceNumberT SrcStartingSeq(1024);
912 Объявляет — FNetPacketNotify::SequenceNumberT DstStartingSeq(0);
914 Объявляет — FTestNode Src(DstStartingSeq, SrcStartingSeq + 1);
915 Объявляет — FTestNode Dst(SrcStartingSeq, DstStartingSeq + 1);
918 Вызывает Src.SendBurst(FNetPacketNotify::MaxSequenceHistoryLength + 1)
919 Вызывает Dst.SendBurst(FNetPacketNotify::MaxSequenceHistoryLength + 1)
922 Вызывает Src.SendBurst(1)
923 Вызывает Dst.SendBurst(1)
926 Вызывает Dst.ReceiveBurst(Src.Writer)
927 Вызывает Src.ReceiveBurst(Dst.Writer)
930 Вызывает UE_NET_ASSERT_FALSE(Src.PacketNotify.IsWaitingForSequenceHistoryFlush())
931 Вызывает UE_NET_ASSERT_FALSE(Dst.PacketNotify.IsWaitingForSequenceHistoryFlush())
934 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateAcceptedPackets({DstStartingSeq.Get() + FNetPacketNotify::MaxSequenceHistoryLength + 2U}))
935 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateAcceptedPackets({SrcStartingSeq.Get() + FNetPacketNotify::MaxSequenceHistoryLength + 2U}))
```

<a id="sym-722501"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 938 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,TestGetBothEndsWaitForSequenceWindowFlushWithPartiallyFullHistory)
```

AST · строки 938–999

```
940 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogNetTraffic, ELogVerbosity::Error)
942 Объявляет — FNetPacketNotify::SequenceNumberT SrcStartingSeq(1024);
943 Объявляет — FNetPacketNotify::SequenceNumberT DstStartingSeq(0);
945 Объявляет — FTestNode Src(DstStartingSeq, SrcStartingSeq + 1);
946 Объявляет — FTestNode Dst(SrcStartingSeq, DstStartingSeq + 1);
949 Вызывает Src.SendRange({SrcStartingSeq.Get() + FNetPacketNotify::MaxSequenceHistoryLength/2U, SrcStartingSeq.Get() + FNetPacketNotify::MaxSequenceHistoryLength + 1U})
950 Вызывает Dst.SendRange({DstStartingSeq.Get() + FNetPacketNotify::MaxSequenceHistoryLength/2U, DstStartingSeq.Get() + FNetPacketNotify::MaxSequenceHistoryLength + 1U})
953 Вызывает Dst.ReceiveBurst(Src.Writer)
954 Вызывает Src.ReceiveBurst(Dst.Writer)
957 Вызывает Src.ExpectedAcceptedInPackets.Add(DstStartingSeq.Get() + FNetPacketNotify::MaxSequenceHistoryLength/2U)
958 Вызывает Dst.ExpectedAcceptedInPackets.Add(SrcStartingSeq.Get() + FNetPacketNotify::MaxSequenceHistoryLength/2U)
961 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateExpectedAcceptedPackets())
962 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateExpectedAcceptedPackets())
965 Вызывает UE_NET_ASSERT_TRUE(Src.PacketNotify.IsWaitingForSequenceHistoryFlush())
966 Вызывает UE_NET_ASSERT_TRUE(Dst.PacketNotify.IsWaitingForSequenceHistoryFlush())
969 Вызывает Src.SendBurst(1)
970 Вызывает Dst.SendBurst(1)
971 Вызывает Dst.ReceiveBurst(Src.Writer, &Src)
972 Вызывает Src.ReceiveBurst(Dst.Writer, &Dst)
975 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateExpectedAcceptedPackets())
976 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateExpectedAcceptedPackets())
979 Вызывает Src.SendBurst(FNetPacketNotify::MaxSequenceHistoryLength)
980 Вызывает Dst.SendBurst(FNetPacketNotify::MaxSequenceHistoryLength)
983 Вызывает Src.ExpectedAcceptedInPackets.Add(Dst.OutPacketId)
984 Вызывает Dst.ExpectedAcceptedInPackets.Add(Src.OutPacketId)
987 Вызывает Src.SendBurst(1)
988 Вызывает Dst.SendBurst(1)
989 Вызывает Dst.ReceiveBurst(Src.Writer, &Src)
990 Вызывает Src.ReceiveBurst(Dst.Writer, &Dst)
993 Вызывает UE_NET_ASSERT_FALSE(Src.PacketNotify.IsWaitingForSequenceHistoryFlush())
994 Вызывает UE_NET_ASSERT_FALSE(Dst.PacketNotify.IsWaitingForSequenceHistoryFlush())
997 Вызывает UE_NET_ASSERT_TRUE(Src.ValidateExpectedAcceptedPackets())
998 Вызывает UE_NET_ASSERT_TRUE(Dst.ValidateExpectedAcceptedPackets())
```

<a id="sym-722502"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 1001 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FNetPacketNotifyTestUtil,TestSendWithDeferredAck)
```

AST · строки 1001–1013

```
1003 Объявляет — FTestNode Src;
1004 Объявляет — FTestNode Dst;
1006 Вызывает Src.SendBurst(1)
1007 Вызывает Dst.ReceiveWithCallback(Src.Writer, [&Dst]() { Dst.SendBurst(1); }, &Src)
1012 Вызывает Src.Receive(Dst.Writer, &Dst)
```

<a id="sym-722503"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE::__anondef4b3330802

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestNetPacketNotify.cpp, строка 1008 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE::__anondef4b3330802()
```

Лямбда AST · строки 1008–1010

```
1008 Захват лямбды — [&Dst]
1009 Вызывает Dst.SendBurst(1)
```

<a id="sym-722504"></a>

## UE::Net::Private::FTestParallelTaskFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestParallelTask.cpp, строка 16 · function

```
void UE::Net::Private::FTestParallelTaskFixture::SetUp()
```

AST · строки 16–24

```
18 Записывает в ServerParamsOverride.bAllowParallelTasks значение true
20 Вызывает FReplicationSystemServerClientTestFixture::SetUp()
23 Записывает в Client значение CreateClient()
```

<a id="sym-722505"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Core/TestParallelTask.cpp, строка 29 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestParallelTaskFixture,PollTask)
```

AST · строки 29–59

```
33 Объявляет — const uint32 NumReplicatedTestObjects = 2048;
34 Цикл — for (uint32 i = 0; i < NumReplicatedTestObjects; ++i)
36   Объявляет — UReplicatedTestObject* ServerObject = Server->CreateObject(0, 0);
39 Вызывает Server->NetUpdate()
41 Объявляет — const FNetRefHandleManager& NetRefHandleManager = Server->GetReplicationSystem()->GetReplicationSystemInternal()->GetNetRefHandleManager();
42 Объявляет — FNetBitArrayView ObjectsConsideredForPolling = NetRefHandleManager.GetAssignedInternalIndicesView();
43 Вызывает ensure(ObjectsConsideredForPolling.IsAnyBitSet())
47 Объявляет — FObjectPoller::FInitParams PollerInitParams;
48 Записывает в PollerInitParams.ObjectReplicationBridge значение Server->GetReplicationBridge()
49 Записывает в PollerInitParams.ReplicationSystemInternal значение Server->GetReplicationSystem()->GetReplicationSystemInternal()
51 Объявляет — FObjectPoller Poller(PollerInitParams);
52 Вызывает Poller.PollAndCopyObjects(ObjectsConsideredForPolling)
54 Объявляет — FObjectPoller::FPreUpdateAndPollStats PollStats = Poller.GetPollStats();
56 Вызывает UE_NET_ASSERT_EQ(NumReplicatedTestObjects, PollStats.PolledObjectCount)
58 Вызывает Server->PostSendUpdate()
```

<a id="sym-722506"></a>

## UMockDataStream::UMockDataStream

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/MockDataStream.cpp, строка 8 · function

```
UMockDataStream::UMockDataStream()
```

AST · строки 8–13

```
9 Инициализирует — : UDataStream() , CallStatus({}) , CallSetup({})
12 Пустое тело функции.
```

<a id="sym-722507"></a>

## UMockDataStream::WriteData

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/MockDataStream.cpp, строка 15 · function

```
UDataStream::EWriteResult UMockDataStream::WriteData(UE::Net::FNetSerializationContext & Context,FDataStreamRecord const * & OutRecord)
```

AST · строки 15–33

```
17 Операция — ++CallStatus.WriteDataCallCount
19 Объявляет — UE::Net::FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
20 Если (CallSetup.WriteDataBitCount > 0)
22   Вызывает Writer->Seek(Writer->GetPosBits() + CallSetup.WriteDataBitCount)
25 Если (CallSetup.WriteDataReturnValue != EWriteResult::NoData)
27   Объявляет — FRecord& Record = Records.Enqueue();
28   Записывает в Record.MagicValue значение CallSetup.WriteDataRecordMagicValue
29   Записывает в OutRecord значение &Record
32 Возвращает CallSetup.WriteDataReturnValue
```

<a id="sym-722508"></a>

## UMockDataStream::ReadData

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/MockDataStream.cpp, строка 35 · function

```
void UMockDataStream::ReadData(UE::Net::FNetSerializationContext & Context)
```

AST · строки 35–44

```
37 Операция — ++CallStatus.ReadDataCallCount
39 Объявляет — UE::Net::FNetBitStreamReader* Reader = Context.GetBitStreamReader();
40 Если (CallSetup.ReadDataBitCount > 0)
42   Вызывает Reader->Seek(Reader->GetPosBits() + CallSetup.ReadDataBitCount)
```

<a id="sym-722509"></a>

## UMockDataStream::ProcessPacketDeliveryStatus

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/MockDataStream.cpp, строка 46 · function

```
void UMockDataStream::ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus Status,FDataStreamRecord const * InRecord)
```

AST · строки 46–55

```
48 Операция — ++CallStatus.ProcessPacketDeliveryStatusCallCount
50 Вызывает check(InRecord != nullptr)
51 Объявляет — const FRecord* Record = static_cast<const FRecord*>(InRecord);
52 Вызывает check(&Records.Peek() == Record)
53 Вызывает Records.Pop()
54 Записывает в CallStatus.ProcessPacketDeliveryStatusMagicValue значение Record->MagicValue
```

<a id="sym-722510"></a>

## UMockDataStream::HasAcknowledgedAllReliableData

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/MockDataStream.cpp, строка 57 · function

```
bool UMockDataStream::HasAcknowledgedAllReliableData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–60

```
59 Возвращает true
```

<a id="sym-722511"></a>

## UMockDataStream::Update

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/MockDataStream.cpp, строка 62 · function

```
void UMockDataStream::Update(const FUpdateParameters & Params)
```

AST · строки 62–65

```
64 Операция — ++CallStatus.UpdateCallCount
```

<a id="sym-722512"></a>

## UMockDataStream::SetFunctionCallSetup

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/MockDataStream.h, строка 35 · function

```
void UMockDataStream::SetFunctionCallSetup(const FFunctionCallSetup & Setup)
```

Выполняет присваивание CallSetup из Setup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в CallSetup значение Setup
```

<a id="sym-722513"></a>

## UMockDataStream::GetFunctionCallStatus

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/MockDataStream.h, строка 36 · function

```
const FFunctionCallStatus & UMockDataStream::GetFunctionCallStatus() const
```

Границы Ctags · строки 36–36

```
36 Возвращает CallStatus
```

<a id="sym-722514"></a>

## UMockDataStream::ResetFunctionCallStatus

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/MockDataStream.h, строка 37 · function

```
void UMockDataStream::ResetFunctionCallStatus()
```

AST · строки 37–37

```
37 Записывает в CallStatus значение FFunctionCallStatus({})
```

<a id="sym-722515"></a>

## UMockDataStream::WriteData

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/MockDataStream.h, строка 40 · prototype

```
EWriteResult UMockDataStream::WriteData(UE::Net::FNetSerializationContext & context,FDataStreamRecord const * & OutRecord)
```

[Разбор связанной реализации](symbols-0723.md#sym-722507)

<a id="sym-722516"></a>

## UMockDataStream::ReadData

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/MockDataStream.h, строка 41 · prototype

```
void UMockDataStream::ReadData(UE::Net::FNetSerializationContext & context)
```

[Разбор связанной реализации](symbols-0723.md#sym-722508)

<a id="sym-722517"></a>

## UMockDataStream::ProcessPacketDeliveryStatus

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/MockDataStream.h, строка 42 · prototype

```
void UMockDataStream::ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus Status,FDataStreamRecord const * Record)
```

[Разбор связанной реализации](symbols-0723.md#sym-722509)

<a id="sym-722518"></a>

## UMockDataStream::HasAcknowledgedAllReliableData

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/MockDataStream.h, строка 43 · prototype

```
bool UMockDataStream::HasAcknowledgedAllReliableData() const
```

[Разбор связанной реализации](symbols-0723.md#sym-722510)

<a id="sym-722519"></a>

## UMockDataStream::Update

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/MockDataStream.h, строка 44 · prototype

```
void UMockDataStream::Update(const FUpdateParameters & Params)
```

[Разбор связанной реализации](symbols-0723.md#sym-722511)

<a id="sym-722520"></a>

## UMockDataStream::UMockDataStream

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/MockDataStream.h, строка 52 · prototype

```
UMockDataStream::UMockDataStream()
```

[Разбор связанной реализации](symbols-0723.md#sym-722506)

<a id="sym-722521"></a>

## UE::Net::Private::FTestChunkedDataStreamFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestChunkedDataStream.cpp, строка 34 · function

```
void UE::Net::Private::FTestChunkedDataStreamFixture::SetUp()
```

AST · строки 34–56

```
36 Вызывает FReplicationSystemServerClientTestFixture::SetUp()
39 Вызывает DataStreamUtil.SetUp()
43 Объявляет — FDataStreamTestUtil::FAddDataStreamDefinitionParams Params;
44 Записывает в Params.bDynamicCreate значение true
45 Вызывает DataStreamUtil.AddDataStreamDefinition(TEXT("ChunkedData"), TEXT("/Script/IrisCore.ChunkedDataStream"), Params)
49 Вызывает DataStreamUtil.AddDataStreamDefinition(TEXT("Replication"), TEXT("/Script/IrisCore.ReplicationDataStream"))
52 Вызывает DataStreamUtil.FixupDefinitions()
55 Записывает в Client значение CreateClient()
```

<a id="sym-722522"></a>

## UE::Net::Private::FTestChunkedDataStreamFixture::GetDataStreamStateOnServer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestChunkedDataStream.cpp, строка 58 · function

```
UDataStream::EDataStreamState UE::Net::Private::FTestChunkedDataStreamFixture::GetDataStreamStateOnServer() const
```

AST · строки 58–61

```
60 Возвращает Server->GetConnectionInfo(Client->ConnectionIdOnServer).DataStreamManager->GetStreamState(DataStreamName)
```

<a id="sym-722523"></a>

## UE::Net::Private::FTestChunkedDataStreamFixture::GetDataStreamStateOnClient

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestChunkedDataStream.cpp, строка 63 · function

```
UDataStream::EDataStreamState UE::Net::Private::FTestChunkedDataStreamFixture::GetDataStreamStateOnClient() const
```

AST · строки 63–66

```
65 Возвращает Client->GetConnectionInfo(Client->LocalConnectionId).DataStreamManager->GetStreamState(DataStreamName)
```

<a id="sym-722524"></a>

## UE::Net::Private::FTestChunkedDataStreamFixture::RoundTrip

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestChunkedDataStream.cpp, строка 68 · function

```
void UE::Net::Private::FTestChunkedDataStreamFixture::RoundTrip(bool bDeliver=true)
```

AST · строки 68–72

```
70 Вызывает Server->UpdateAndSend({Client}, bDeliver)
71 Вызывает Client->UpdateAndSend(Server, true)
```

<a id="sym-722525"></a>

## UE::Net::Private::FTestChunkedDataStreamFixture::RoundTripWithLatencyAndDeliverPercentage

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestChunkedDataStream.cpp, строка 74 · function

```
void UE::Net::Private::FTestChunkedDataStreamFixture::RoundTripWithLatencyAndDeliverPercentage(uint32 InFlightCount=1,int32 DropPercentage=10,int32 PacketMinSize=128,int32 PacketMaxSize=2048)
```

AST · строки 74–94

```
76 Объявляет — uint32 SentCount = 0U;
77 Цикл — for (uint32 It = 0; It <= InFlightCount; ++It)
79   Вызывает Server->SetMaxSendPacketSize(FMath::RandRange(PacketMinSize, PacketMaxSize) & ~0x3)
80   Вызывает Server->NetUpdate()
82   Обновляет SentCount операцией += с Server->SendTo(Client) ? 1U : 0U
84   Вызывает Server->PostSendUpdate()
87 Цикл с условием — while (SentCount--)
89   Объявляет — const bool bDeliver = FMath::RandRange(0, 100) > DropPercentage;
90   Вызывает Server->DeliverTo(Client, bDeliver)
93 Вызывает Client->UpdateAndSend(Server, true)
```

<a id="sym-722526"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestChunkedDataStream.cpp, строка 102 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestChunkedDataStreamFixture,TestChunkedDataStream)
```

AST · строки 102–145

```
104 Объявляет — UReplicationSystem* ServerReplicationSystem = Server->ReplicationSystem;
105 Объявляет — UReplicationSystem* ClientReplicationSystem = Client->ReplicationSystem;
108 Объявляет — UChunkedDataStream* ServerStream = Cast<UChunkedDataStream>(ServerReplicationSystem->OpenDataStream(Client->ConnectionIdOnServer, DataStreamName));
111 Вызывает RoundTrip()
112 Вызывает RoundTrip()
114 Объявляет — UChunkedDataStream* ClientStream = Cast<UChunkedDataStream>(ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName));
117 Вызывает UE_NET_ASSERT_TRUE(ClientStream->GetState() == UDataStream::EDataStreamState::Open)
120 Объявляет — TSharedRef<TArray64<uint8>> Payload = MakeShared<TArray64<uint8>>();
121 Вызывает Payload->SetNumZeroed(1567)
122 Вызывает ServerStream->EnqueuePayload(Payload)
125 Вызывает RoundTrip()
126 Вызывает RoundTrip()
129 Вызывает UE_NET_ASSERT_EQ(ClientStream->GetNumReceivedPayloadsPendingDispatch(), 1U)
132 Объявляет — bool bHasReceivedPayload = false;
135 Вызывает ClientStream->DispatchReceivedPayload([this, &Payload, &bHasReceivedPayload](TConstArrayView64<uint8> ReceivedPayload) { bHasReceivedPayload = true; UE_NET_ASSERT_EQ(ReceivedPayload.Num(), Payload->Num()); })
141 Вызывает UE_NET_ASSERT_TRUE(bHasReceivedPayload)
144 Вызывает UE_NET_ASSERT_EQ(ClientStream->GetNumReceivedPayloadsPendingDispatch(), 0U)
```

<a id="sym-722527"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE::__anon44248f600102

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestChunkedDataStream.cpp, строка 136 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE::__anon44248f600102(TConstArrayView64<uint8> ReceivedPayload)
```

Лямбда AST · строки 136–139

```
135 Захват лямбды — [this, &Payload, &bHasReceivedPayload]
137 Записывает в bHasReceivedPayload значение true
138 Вызывает UE_NET_ASSERT_EQ(ReceivedPayload.Num(), Payload->Num())
```

<a id="sym-722528"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestChunkedDataStream.cpp, строка 148 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestChunkedDataStreamFixture,TestChunkedDataStream_RequestCloseFromClient)
```

AST · строки 148–184

```
150 Объявляет — UReplicationSystem* ServerReplicationSystem = Server->ReplicationSystem;
151 Объявляет — UReplicationSystem* ClientReplicationSystem = Client->ReplicationSystem;
154 Объявляет — UChunkedDataStream* ServerStream = Cast<UChunkedDataStream>(ServerReplicationSystem->OpenDataStream(Client->ConnectionIdOnServer, DataStreamName));
156 Вызывает RoundTrip()
157 Вызывает RoundTrip()
159 Объявляет — UChunkedDataStream* ClientStream = Cast<UChunkedDataStream>(ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName));
162 Вызывает UE_NET_ASSERT_TRUE(ClientStream != nullptr)
165 Вызывает ClientStream->RequestClose()
168 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Open)
169 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::PendingClose)
172 Вызывает Client->UpdateAndSend(Server, true)
174 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::PendingClose)
175 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::WaitOnCloseConfirmation)
178 Вызывает RoundTrip()
179 Вызывает RoundTrip()
182 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Invalid)
183 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::Invalid)
```

<a id="sym-722529"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestChunkedDataStream.cpp, строка 187 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestChunkedDataStreamFixture,TestChunkedDataStream_SendManyWithVaryingPacketSizes)
```

AST · строки 187–223

```
189 Объявляет — UReplicationSystem* ServerReplicationSystem = Server->ReplicationSystem;
190 Объявляет — UReplicationSystem* ClientReplicationSystem = Client->ReplicationSystem;
193 Объявляет — UChunkedDataStream* ServerStream = Cast<UChunkedDataStream>(ServerReplicationSystem->OpenDataStream(Client->ConnectionIdOnServer, DataStreamName));
194 Вызывает RoundTrip()
195 Вызывает RoundTrip()
196 Объявляет — UChunkedDataStream* ClientStream = Cast<UChunkedDataStream>(ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName));
199 Объявляет — const uint32 NumPayloads = 313;
200 Объявляет — TSharedPtr<TArray64<uint8>> Payloads[NumPayloads];
201 Цикл — for (uint32 It=0; It<NumPayloads; ++It)
203   Записывает в Payloads[It] значение MakeShared<TArray64<uint8>>()
204   Вызывает Payloads[It]->SetNumZeroed(FMath::RandRange(10, 5000))
205   Вызывает ServerStream->EnqueuePayload(Payloads[It])
209 Объявляет — uint32 NumRecvdPayloads = 0;
210 Цикл с условием — while (NumRecvdPayloads < NumPayloads)
213   Вызывает RoundTripWithLatencyAndDeliverPercentage(128)
216   Вызывает ClientStream->DispatchReceivedPayloads([this, &Payloads, &NumRecvdPayloads](TConstArrayView64<uint8> Data) { UE_NET_ASSERT_EQ(Data.Num(), Payloads[NumRecvdPayloads]->Num()); ++NumRecvdPayloads; })
222 Вызывает UE_NET_ASSERT_EQ(NumRecvdPayloads, NumPayloads)
```

<a id="sym-722530"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE::__anon44248f600202

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestChunkedDataStream.cpp, строка 217 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE::__anon44248f600202(TConstArrayView64<uint8> Data)
```

Лямбда AST · строки 217–220

```
216 Захват лямбды — [this, &Payloads, &NumRecvdPayloads]
218 Вызывает UE_NET_ASSERT_EQ(Data.Num(), Payloads[NumRecvdPayloads]->Num())
219 Операция — ++NumRecvdPayloads
```

<a id="sym-722531"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestChunkedDataStream.cpp, строка 226 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestChunkedDataStreamFixture,TestChunkedDataStream_SendManyWithVaryingPacketSizesAndExports)
```

AST · строки 226–315

```
228 Объявляет — UReplicationSystem* ServerReplicationSystem = Server->ReplicationSystem;
229 Объявляет — UReplicationSystem* ClientReplicationSystem = Client->ReplicationSystem;
232 Объявляет — UChunkedDataStream* ServerStream = Cast<UChunkedDataStream>(ServerReplicationSystem->OpenDataStream(Client->ConnectionIdOnServer, DataStreamName));
233 Вызывает RoundTrip()
234 Вызывает RoundTrip()
235 Объявляет — UChunkedDataStream* ClientStream = Cast<UChunkedDataStream>(ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName));
238 Объявляет — UObject* ObjectRefs[] = { nullptr, UTestReplicatedIrisObject::StaticClass(), UReplicationSystem::StaticClass(), UReplicatedTestObject::StaticClass() };
245 Объявляет — const int32 MaxObjectRefsIndex = UE_ARRAY_COUNT(ObjectRefs);
248 Объявляет — const uint32 NumPayloads = 64;
249 Объявляет — TSharedPtr<TArray64<uint8>> Payloads[NumPayloads];
250 Объявляет — TArray<uint32> WrittenExportIndices[NumPayloads];
252 Цикл — for (uint32 It=0; It<NumPayloads; ++It)
255   Объявляет — FChunkedDataStreamExportWriteScope ScopedExports(ServerStream);
257   Записывает в Payloads[It] значение MakeShared<TArray64<uint8>>()
258   Вызывает Payloads[It]->SetNumZeroed(FMath::RandRange(10, 5000))
262   Объявляет — FMemoryWriter64 Ar(*Payloads[It]);
264   Объявляет — int32 ReferenceCount = FMath::RandRange(0, MaxObjectRefsIndex);
265   Операция — Ar << ReferenceCount
266   Цикл — for (int32 RefIt = 0; RefIt < ReferenceCount; ++RefIt)
268     Объявляет — const int32 ReferenceIndex = FMath::RandRange(0, MaxObjectRefsIndex - 1);
269     Вызывает WrittenExportIndices[It].Add(ReferenceIndex)
270     Вызывает ScopedExports.GetPackageMap()->SerializeObject(Ar, UObject::StaticClass(), ObjectRefs[ReferenceIndex], nullptr)
274   Вызывает ServerStream->EnqueuePayload(Payloads[It])
277 Объявляет — uint32 NumRecvdPayloads = 0;
278 Цикл с условием — while (NumRecvdPayloads < NumPayloads)
280   Вызывает RoundTripWithLatencyAndDeliverPercentage(0, 0, 1500, 1500)
283   Объявляет — FChunkedDataStreamExportReadScope ScopedExports(ClientStream);
285   Вызывает ClientStream->DispatchReceivedPayloads([this, &ScopedExports, &Payloads, &ObjectRefs, &WrittenExportIndices, &NumRecvdPayloads](TConstArrayView64<uint8> Data) { UE_NET_ASSERT_EQ(Data.Num(), Payloads[NumRecvdPayloads]->Num()); // Read payload including references and validate them. { FMemoryReaderView Ar(MakeMemoryView(Data.GetData(), Data.Num())); // Read reference count. int32 ReferenceCount = 0U; Ar << ReferenceCount; // Validate that we recevied the expected number of references UE_NET_ASSERT_EQ(ReferenceCount, WrittenExportIndices[NumRecvdPayloads].Num()); // Validate references for (int32 RefIt = 0; RefIt < ReferenceCount; ++RefIt) { UObject* SomePtr = nullptr; ScopedExports.GetPackageMap()->SerializeObject(Ar, UObject::StaticClass(), SomePtr, nullptr); const int32 ReferenceIndex = WrittenExportIndices[NumRecvdPayloads][RefIt]; UE_NET_ASSERT_EQ(SomePtr, ObjectRefs[ReferenceIndex]); } } ++NumRecvdPayloads; })
314 Вызывает UE_NET_ASSERT_EQ(NumRecvdPayloads, NumPayloads)
```

<a id="sym-722532"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE::__anon44248f600302

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestChunkedDataStream.cpp, строка 286 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE::__anon44248f600302(TConstArrayView64<uint8> Data)
```

Лямбда AST · строки 286–312

```
285 Захват лямбды — [this, &ScopedExports, &Payloads, &ObjectRefs, &WrittenExportIndices, &NumRecvdPayloads]
287 Вызывает UE_NET_ASSERT_EQ(Data.Num(), Payloads[NumRecvdPayloads]->Num())
291 Объявляет — FMemoryReaderView Ar(MakeMemoryView(Data.GetData(), Data.Num()));
294 Объявляет — int32 ReferenceCount = 0U;
295 Операция — Ar << ReferenceCount
298 Вызывает UE_NET_ASSERT_EQ(ReferenceCount, WrittenExportIndices[NumRecvdPayloads].Num())
301 Цикл — for (int32 RefIt = 0; RefIt < ReferenceCount; ++RefIt)
303   Объявляет — UObject* SomePtr = nullptr;
304   Вызывает ScopedExports.GetPackageMap()->SerializeObject(Ar, UObject::StaticClass(), SomePtr, nullptr)
306   Объявляет — const int32 ReferenceIndex = WrittenExportIndices[NumRecvdPayloads][RefIt];
307   Вызывает UE_NET_ASSERT_EQ(SomePtr, ObjectRefs[ReferenceIndex])
311 Операция — ++NumRecvdPayloads
```

<a id="sym-722533"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestChunkedDataStream.cpp, строка 317 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestChunkedDataStreamFixture,TestChunkedDataStream_CannotEnqueueMoreThanMaxEnqueuedPayloadBytes)
```

AST · строки 317–350

```
319 Объявляет — UReplicationSystem* ServerReplicationSystem = Server->ReplicationSystem;
320 Объявляет — UReplicationSystem* ClientReplicationSystem = Client->ReplicationSystem;
323 Объявляет — UChunkedDataStream* ServerStream = Cast<UChunkedDataStream>(ServerReplicationSystem->OpenDataStream(Client->ConnectionIdOnServer, DataStreamName));
324 Вызывает RoundTrip()
325 Вызывает RoundTrip()
327 Объявляет — UChunkedDataStream* ClientStream = Cast<UChunkedDataStream>(ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName));
330 Вызывает ServerStream->SetMaxEnqueuedPayloadBytes(1500)
334 Объявляет — TSharedRef<TArray64<uint8>> Payload = MakeShared<TArray64<uint8>>();
335 Вызывает Payload->SetNumZeroed(1024)
336 Объявляет — const bool bResult = ServerStream->EnqueuePayload(Payload);
337 Вызывает UE_NET_ASSERT_TRUE(bResult)
341 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogIrisChunkedDataStream, ELogVerbosity::Fatal)
345 Объявляет — TSharedRef<TArray64<uint8>> Payload = MakeShared<TArray64<uint8>>();
346 Вызывает Payload->SetNumZeroed(1024)
347 Объявляет — const bool bResult = ServerStream->EnqueuePayload(Payload);
348 Вызывает UE_NET_ASSERT_FALSE(bResult)
```

<a id="sym-722534"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestChunkedDataStream.cpp, строка 352 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestChunkedDataStreamFixture,TestChunkedDataStream_ClientWillSetErrorIfTooManyUndispatchedPayloadBytes)
```

AST · строки 352–416

```
354 Объявляет — UReplicationSystem* ServerReplicationSystem = Server->ReplicationSystem;
355 Объявляет — UReplicationSystem* ClientReplicationSystem = Client->ReplicationSystem;
358 Объявляет — UChunkedDataStream* ServerStream = Cast<UChunkedDataStream>(ServerReplicationSystem->OpenDataStream(Client->ConnectionIdOnServer, DataStreamName));
359 Вызывает RoundTrip()
360 Вызывает RoundTrip()
362 Объявляет — UChunkedDataStream* ClientStream = Cast<UChunkedDataStream>(ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName));
365 Вызывает ClientStream->SetMaxUndispatchedPayloadBytes(2500)
369 Объявляет — TSharedRef<TArray64<uint8>> Payload = MakeShared<TArray64<uint8>>();
370 Вызывает Payload->SetNumZeroed(1024)
371 Вызывает ServerStream->EnqueuePayload(Payload)
374 Объявляет — TSharedRef<TArray64<uint8>> Payload = MakeShared<TArray64<uint8>>();
375 Вызывает Payload->SetNumZeroed(1024)
376 Вызывает ServerStream->EnqueuePayload(Payload)
380 Вызывает RoundTrip()
381 Вызывает RoundTrip()
384 Вызывает UE_NET_ASSERT_EQ(ClientStream->GetNumReceivedPayloadsPendingDispatch(), 2U)
387 Вызывает UE_NET_ASSERT_FALSE(ClientStream->HasError())
391 Объявляет — TSharedRef<TArray64<uint8>> Payload = MakeShared<TArray64<uint8>>();
392 Вызывает Payload->SetNumZeroed(10000)
393 Вызывает ServerStream->EnqueuePayload(Payload)
398 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogIrisChunkedDataStream, ELogVerbosity::Fatal)
401 Вызывает RoundTrip()
404 Вызывает UE_NET_ASSERT_TRUE(ClientStream->HasError())
407 Вызывает RoundTrip()
408 Вызывает RoundTrip()
409 Вызывает RoundTrip()
410 Вызывает RoundTrip()
411 Вызывает RoundTrip()
412 Вызывает RoundTrip()
415 Вызывает UE_NET_ASSERT_EQ(ClientStream->GetNumReceivedPayloadsPendingDispatch(), 2U)
```

<a id="sym-722535"></a>

## UE::Net::Private::FTestDataStream::FTestDataStream

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 29 · prototype

```
UE::Net::Private::FTestDataStream::FTestDataStream()
```

[Разбор связанной реализации](symbols-0723.md#sym-722554)

<a id="sym-722536"></a>

## UE::Net::Private::FTestDataStream::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 31 · prototype

```
void UE::Net::Private::FTestDataStream::SetUp()
```

[Разбор связанной реализации](symbols-0723.md#sym-722555)

<a id="sym-722537"></a>

## UE::Net::Private::FTestDataStream::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 32 · prototype

```
void UE::Net::Private::FTestDataStream::TearDown()
```

[Разбор связанной реализации](symbols-0723.md#sym-722556)

<a id="sym-722538"></a>

## UE::Net::Private::FTestDataStream::UMyDataStreamDefinitions::FixupDefinitions

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 38 · function

```
void UE::Net::Private::FTestDataStream::UMyDataStreamDefinitions::FixupDefinitions()
```

Возвращает результат UDataStreamDefinitions::FixupDefinitions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает UDataStreamDefinitions::FixupDefinitions()
```

<a id="sym-722539"></a>

## UE::Net::Private::FTestDataStream::StoreDataStreamDefinitions

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 41 · prototype

```
void UE::Net::Private::FTestDataStream::StoreDataStreamDefinitions()
```

[Разбор связанной реализации](symbols-0723.md#sym-722557)

<a id="sym-722540"></a>

## UE::Net::Private::FTestDataStream::RestoreDataStreamDefinitions

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 42 · prototype

```
void UE::Net::Private::FTestDataStream::RestoreDataStreamDefinitions()
```

[Разбор связанной реализации](symbols-0723.md#sym-722558)

<a id="sym-722541"></a>

## UE::Net::Private::FTestDataStream::CreateMockDataStreamDefinition

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 43 · prototype

```
void UE::Net::Private::FTestDataStream::CreateMockDataStreamDefinition(FDataStreamDefinition & Definition,bool bValid)
```

[Разбор связанной реализации](symbols-0723.md#sym-722559)

<a id="sym-722542"></a>

## UE::Net::Private::FTestDataStream::AddMockDataStreamDefinition

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 46 · prototype

```
void UE::Net::Private::FTestDataStream::AddMockDataStreamDefinition(bool bValid=true)
```

[Разбор связанной реализации](symbols-0723.md#sym-722560)

<a id="sym-722543"></a>

## UE::Net::Private::FTestDataStream::CreateMockStream

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 47 · prototype

```
UMockDataStream * UE::Net::Private::FTestDataStream::CreateMockStream(const UMockDataStream::FFunctionCallSetup * Setup=nullptr)
```

[Разбор связанной реализации](symbols-0723.md#sym-722561)

<a id="sym-722544"></a>

## UE::Net::Private::FTestDataStream::CreateDataStreamContext

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 48 · prototype

```
FNetSerializationContext & UE::Net::Private::FTestDataStream::CreateDataStreamContext()
```

[Разбор связанной реализации](symbols-0723.md#sym-722562)

<a id="sym-722545"></a>

## UE::Net::Private::FTestDataStream::InitBitStreamReaderFromWriter

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 49 · prototype

```
void UE::Net::Private::FTestDataStream::InitBitStreamReaderFromWriter()
```

[Разбор связанной реализации](symbols-0723.md#sym-722563)

<a id="sym-722546"></a>

## UE::Net::Private::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 64 · prototype

```
FTestMessage & UE::Net::Private::operator <<(FTestMessage & Ar,const UDataStream::EWriteResult WriteResult)
```

[Разбор связанной реализации](symbols-0723.md#sym-722564)

<a id="sym-722547"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 68 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDataStream,CanCreateDataStream)
```

AST · строки 68–75

```
70 Объявляет — constexpr bool bAddValidDefinition = true;
71 Вызывает AddMockDataStreamDefinition(bAddValidDefinition)
73 Объявляет — ECreateDataStreamResult Result = DataStreamManager->CreateStream("Mock");
74 Вызывает UE_NET_ASSERT_EQ(unsigned(Result), unsigned(ECreateDataStreamResult::Success))
```

<a id="sym-722548"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 77 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDataStream,CannotCreateSameDataStreamTwice)
```

AST · строки 77–88

```
79 Объявляет — constexpr bool bAddValidDefinition = true;
80 Вызывает AddMockDataStreamDefinition(bAddValidDefinition)
82 Вызывает DataStreamManager->CreateStream("Mock")
85 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogIris, ELogVerbosity::Fatal)
86 Объявляет — ECreateDataStreamResult Result = DataStreamManager->CreateStream("Mock");
87 Вызывает UE_NET_ASSERT_EQ(unsigned(Result), unsigned(ECreateDataStreamResult::Error_Duplicate))
```

<a id="sym-722549"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 90 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDataStream,CannotCreateInvalidDataStream)
```

AST · строки 90–102

```
92 Объявляет — constexpr bool bAddValidDefinition = false;
96 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogIris, ELogVerbosity::Fatal)
97 Вызывает AddMockDataStreamDefinition(bAddValidDefinition)
100 Объявляет — ECreateDataStreamResult Result = DataStreamManager->CreateStream("Mock");
101 Вызывает UE_NET_ASSERT_EQ(unsigned(Result), unsigned(ECreateDataStreamResult::Error_InvalidDefinition))
```

<a id="sym-722550"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 104 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDataStream,DataStreamGetsWriteDataCall)
```

AST · строки 104–131

```
106 Объявляет — UMockDataStream::FFunctionCallSetup MockSetup = {};
107 Записывает в MockSetup.WriteDataBitCount значение 0
108 Записывает в MockSetup.WriteDataReturnValue значение UDataStream::EWriteResult::NoData
110 Объявляет — UMockDataStream* Mock = CreateMockStream(&MockSetup);
112 Объявляет — FNetSerializationContext& Context = CreateDataStreamContext();
113 Объявляет — const FDataStreamRecord* Record = nullptr;
114 Объявляет — UDataStream::EWriteResult Result = DataStreamManager->WriteData(Context, Record);
118 Объявляет — const UMockDataStream::FFunctionCallStatus& CallStatus = Mock->GetFunctionCallStatus();
119 Вызывает UE_NET_ASSERT_EQ(CallStatus.WriteDataCallCount, 1U)
123 Если (Result != UDataStream::EWriteResult::NoData)
125   Вызывает DataStreamManager->ProcessPacketDeliveryStatus(EPacketDeliveryStatus::Discard, Record)
128   Объявляет — const UMockDataStream::FFunctionCallStatus& CallStatus = Mock->GetFunctionCallStatus();
129   Вызывает UE_NET_ASSERT_EQ(CallStatus.ProcessPacketDeliveryStatusCallCount, 0U)
```

<a id="sym-722551"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 133 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDataStream,DataStreamGetsProcessPacketDeliveryStatusCall)
```

AST · строки 133–167

```
135 Объявляет — UMockDataStream* Mock = CreateMockStream();
139 Объявляет — const uint32 MagicValues[] = {0x35373931U, 0x32312D, 0x36312D};
140 Объявляет — constexpr uint32 MagicValueCount = UE_ARRAY_COUNT(MagicValues);
141 Объявляет — const FDataStreamRecord* Records[MagicValueCount] = {};
142 Цикл — for (SIZE_T It = 0, EndIt = MagicValueCount; It != EndIt; ++It)
144   Объявляет — FNetSerializationContext& Context = CreateDataStreamContext();
146   Объявляет — UMockDataStream::FFunctionCallSetup MockSetup = {};
147   Записывает в MockSetup.WriteDataBitCount значение 3
148   Записывает в MockSetup.WriteDataReturnValue значение UDataStream::EWriteResult::Ok
149   Записывает в MockSetup.WriteDataRecordMagicValue значение MagicValues[It]
150   Вызывает Mock->SetFunctionCallSetup(MockSetup)
151   Объявляет — UDataStream::EWriteResult Result = DataStreamManager->WriteData(Context, Records[It]);
156 Объявляет — const UMockDataStream::FFunctionCallStatus& CallStatus = Mock->GetFunctionCallStatus();
157 Вызывает UE_NET_ASSERT_EQ(CallStatus.WriteDataCallCount, MagicValueCount)
160 Цикл — for (SIZE_T It = 0, EndIt = MagicValueCount; It != EndIt; ++It)
162   Вызывает DataStreamManager->ProcessPacketDeliveryStatus(EPacketDeliveryStatus::Discard, Records[It])
163   Объявляет — const UMockDataStream::FFunctionCallStatus& CallStatus = Mock->GetFunctionCallStatus();
164   Вызывает UE_NET_ASSERT_EQ(CallStatus.ProcessPacketDeliveryStatusCallCount, uint32(It + 1))
165   Вызывает UE_NET_ASSERT_EQ(CallStatus.ProcessPacketDeliveryStatusMagicValue, MagicValues[It])
```

<a id="sym-722552"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 169 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDataStream,DataStreamGetsReadDataCall)
```

AST · строки 169–199

```
171 Объявляет — UMockDataStream::FFunctionCallSetup MockSetup = {};
172 Записывает в MockSetup.WriteDataBitCount значение 15
173 Записывает в MockSetup.WriteDataReturnValue значение UDataStream::EWriteResult::Ok
174 Записывает в MockSetup.ReadDataBitCount значение MockSetup.WriteDataBitCount
176 Объявляет — UMockDataStream* Mock = CreateMockStream(&MockSetup);
178 Объявляет — FNetSerializationContext& Context = CreateDataStreamContext();
179 Объявляет — const FDataStreamRecord* Record = nullptr;
180 Вызывает DataStreamManager->WriteData(Context, Record)
184 Объявляет — const uint32 WriterBitStreamPos = Context.GetBitStreamWriter()->GetPosBits();
185 Вызывает InitBitStreamReaderFromWriter()
186 Вызывает DataStreamManager->ReadData(Context)
188 Объявляет — const UMockDataStream::FFunctionCallStatus& CallStatus = Mock->GetFunctionCallStatus();
189 Вызывает UE_NET_ASSERT_EQ(CallStatus.ReadDataCallCount, 1U)
191 Вызывает UE_NET_ASSERT_FALSE(Context.HasErrorOrOverflow())
193 Объявляет — const uint32 ReaderBitStreamPos = Context.GetBitStreamReader()->GetPosBits();
194 Вызывает UE_NET_ASSERT_EQ(WriterBitStreamPos, ReaderBitStreamPos)
198 Вызывает DataStreamManager->ProcessPacketDeliveryStatus(EPacketDeliveryStatus::Discard, Record)
```

<a id="sym-722553"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 201 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDataStream,DataStreamGetsUpdateCall)
```

AST · строки 201–217

```
203 Объявляет — UMockDataStream::FFunctionCallSetup MockSetup = {};
205 Объявляет — UMockDataStream* Mock = CreateMockStream(&MockSetup);
207 Объявляет — FNetSerializationContext& Context = CreateDataStreamContext();
209 Объявляет — UDataStream::FUpdateParameters DataStreamUpdateParams = { .UpdateType = UDataStream::EUpdateType::PreSendUpdate };
210 Вызывает DataStreamManager->Update(DataStreamUpdateParams)
214 Объявляет — const UMockDataStream::FFunctionCallStatus& CallStatus = Mock->GetFunctionCallStatus();
215 Вызывает UE_NET_ASSERT_EQ(CallStatus.UpdateCallCount, 1U)
```

<a id="sym-722554"></a>

## UE::Net::Private::FTestDataStream::FTestDataStream

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 220 · function

```
UE::Net::Private::FTestDataStream::FTestDataStream()
```

AST · строки 220–227

```
221 Инициализирует — : FNetworkAutomationTestSuiteFixture() , DataStreamManager(nullptr) , DataStreamDefinitions(nullptr) , CurrentDataStreamDefinitions(nullptr) , DataStreamContext(&BitStreamReader, &BitStreamWriter)
226 Пустое тело функции.
```

<a id="sym-722555"></a>

## UE::Net::Private::FTestDataStream::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 229 · function

```
void UE::Net::Private::FTestDataStream::SetUp()
```

AST · строки 229–236

```
231 Объявляет — UDataStreamManager::FInitParameters InitParams;
232 Записывает в InitParams.PacketWindowSize значение 256
233 Записывает в DataStreamManager значение NewObject<UDataStreamManager>()
234 Вызывает DataStreamManager->Init(InitParams)
235 Вызывает StoreDataStreamDefinitions()
```

<a id="sym-722556"></a>

## UE::Net::Private::FTestDataStream::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 238 · function

```
void UE::Net::Private::FTestDataStream::TearDown()
```

AST · строки 238–244

```
240 Вызывает RestoreDataStreamDefinitions()
241 Вызывает DataStreamManager->Deinit()
242 Вызывает DataStreamManager->MarkAsGarbage()
243 Записывает в DataStreamManager значение nullptr
```

<a id="sym-722557"></a>

## UE::Net::Private::FTestDataStream::StoreDataStreamDefinitions

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 246 · function

```
void UE::Net::Private::FTestDataStream::StoreDataStreamDefinitions()
```

AST · строки 246–256

```
248 Записывает в DataStreamDefinitions значение static_cast<UMyDataStreamDefinitions*>(GetMutableDefault<UDataStreamDefinitions>())
249 Вызывает check(DataStreamDefinitions != nullptr)
250 Записывает в CurrentDataStreamDefinitions значение &DataStreamDefinitions->ReadWriteDataStreamDefinitions()
251 Записывает в PointerToFixupComplete значение &DataStreamDefinitions->ReadWriteFixupComplete()
253 Вызывает PreviousDataStreamDefinitions.Empty()
254 Вызывает Swap(*CurrentDataStreamDefinitions, PreviousDataStreamDefinitions)
255 Записывает в *PointerToFixupComplete значение false
```

<a id="sym-722558"></a>

## UE::Net::Private::FTestDataStream::RestoreDataStreamDefinitions

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 258 · function

```
void UE::Net::Private::FTestDataStream::RestoreDataStreamDefinitions()
```

AST · строки 258–262

```
260 Вызывает Swap(*CurrentDataStreamDefinitions, PreviousDataStreamDefinitions)
261 Записывает в *PointerToFixupComplete значение false
```

<a id="sym-722559"></a>

## UE::Net::Private::FTestDataStream::CreateMockDataStreamDefinition

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 264 · function

```
void UE::Net::Private::FTestDataStream::CreateMockDataStreamDefinition(FDataStreamDefinition & Definition,bool bValid)
```

AST · строки 264–271

```
266 Записывает в Definition.DataStreamName значение FName("Mock")
267 Записывает в Definition.ClassName значение bValid ? FName("/Script/ReplicationSystemTestPlugin.MockDataStream") : FName()
268 Записывает в Definition.Class значение nullptr
269 Записывает в Definition.DefaultSendStatus значение EDataStreamSendStatus::Send
270 Записывает в Definition.bAutoCreate значение false
```

<a id="sym-722560"></a>

## UE::Net::Private::FTestDataStream::AddMockDataStreamDefinition

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 273 · function

```
void UE::Net::Private::FTestDataStream::AddMockDataStreamDefinition(bool bValid)
```

AST · строки 273–279

```
275 Объявляет — FDataStreamDefinition Definition = {};
276 Вызывает CreateMockDataStreamDefinition(Definition, bValid)
277 Вызывает CurrentDataStreamDefinitions->Add(Definition)
278 Вызывает DataStreamDefinitions->FixupDefinitions()
```

<a id="sym-722561"></a>

## UE::Net::Private::FTestDataStream::CreateMockStream

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 281 · function

```
UMockDataStream * UE::Net::Private::FTestDataStream::CreateMockStream(const UMockDataStream::FFunctionCallSetup * Setup)
```

AST · строки 281–292

```
283 Вызывает AddMockDataStreamDefinition(true)
284 Вызывает DataStreamManager->CreateStream("Mock")
285 Объявляет — UMockDataStream* Stream = StaticCast<UMockDataStream*>(DataStreamManager->GetStream("Mock"));
286 Если (Stream != nullptr && Setup != nullptr)
288   Вызывает Stream->SetFunctionCallSetup(*Setup)
291 Возвращает Stream
```

<a id="sym-722562"></a>

## UE::Net::Private::FTestDataStream::CreateDataStreamContext

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 294 · function

```
FNetSerializationContext & UE::Net::Private::FTestDataStream::CreateDataStreamContext()
```

Границы Ctags · строки 294–301

```
296 Вызывает BitStreamWriter.InitBytes(BitStreamStorage, sizeof(BitStreamStorage))
298 Вызывает BitStreamReader.InitBits(BitStreamStorage, 0U)
300 Возвращает DataStreamContext
```

<a id="sym-722563"></a>

## UE::Net::Private::FTestDataStream::InitBitStreamReaderFromWriter

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 303 · function

```
void UE::Net::Private::FTestDataStream::InitBitStreamReaderFromWriter()
```

AST · строки 303–307

```
305 Вызывает BitStreamWriter.CommitWrites()
306 Вызывает BitStreamReader.InitBits(BitStreamStorage, BitStreamWriter.GetPosBits())
```

<a id="sym-722564"></a>

## UE::Net::Private::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 309 · function

```
FTestMessage & UE::Net::Private::operator <<(FTestMessage & TestMessage,const UDataStream::EWriteResult WriteResult)
```

Границы Ctags · строки 309–323

```
311 Выбор ветви — switch (WriteResult)
313   Ветка UDataStream::EWriteResult::NoData
314     Возвращает TestMessage << TEXT("")
315   Ветка UDataStream::EWriteResult::Ok
316     Возвращает TestMessage << TEXT("Ok")
317   Ветка UDataStream::EWriteResult::HasMoreData
318     Возвращает TestMessage << TEXT("HasMoreData")
319   Ветка default
320     Вызывает check(false)
321     Возвращает TestMessage << TEXT("")
```

<a id="sym-722565"></a>

## UE::Net::Private::FTestDynamicCreateDataStreamFixture::SetUp

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 328 · function

```
void UE::Net::Private::FTestDynamicCreateDataStreamFixture::SetUp()
```

AST · строки 328–365

```
330 Вызывает FReplicationSystemServerClientTestFixture::SetUp()
333 Вызывает DataStreamUtil.SetUp()
337 Объявляет — FDataStreamTestUtil::FAddDataStreamDefinitionParams Params;
338 Записывает в Params.bDynamicCreate значение true
339 Вызывает DataStreamUtil.AddDataStreamDefinition(TEXT("DynamicNetToken"), TEXT("/Script/IrisCore.NetTokenDataStream"), Params)
343 Вызывает DataStreamUtil.AddDataStreamDefinition(TEXT("Replication"), TEXT("/Script/IrisCore.ReplicationDataStream"))
346 Вызывает DataStreamUtil.FixupDefinitions()
349 Записывает в Client значение CreateClient()
354 Объявляет — FNetTokenStore* TokenStore = Server->GetReplicationSystem()->GetNetTokenStore();
355 Записывает в ServerStringTokenStore значение TokenStore->GetDataStore<FStringTokenStore>()
356 Записывает в ServerRemoteNetTokenStoreState значение TokenStore->GetRemoteNetTokenStoreState(Client->ConnectionIdOnServer)
361 Объявляет — FNetTokenStore* TokenStore = Client->GetReplicationSystem()->GetNetTokenStore();
362 Записывает в ClientStringTokenStore значение TokenStore->GetDataStore<FStringTokenStore>()
363 Записывает в ClientRemoteNetTokenStoreState значение TokenStore->GetRemoteNetTokenStoreState(Client->LocalConnectionId)
```

<a id="sym-722566"></a>

## UE::Net::Private::FTestDynamicCreateDataStreamFixture::CreateAndExportTokenToClient

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 367 · function

```
FNetToken UE::Net::Private::FTestDynamicCreateDataStreamFixture::CreateAndExportTokenToClient(const FString & TokenString)
```

AST · строки 367–378

```
369 Объявляет — const FNetToken Token = ServerStringTokenStore->GetOrCreateToken(TokenString);
370 Объявляет — UNetTokenDataStream* NetTokenDataStream = Cast<UNetTokenDataStream>(Server->GetReplicationSystem()->GetDataStream(Client->ConnectionIdOnServer, DataStreamName));
372 Если (NetTokenDataStream)
374   Вызывает NetTokenDataStream->AddNetTokenForExplicitExport(Token)
377 Возвращает Token
```

<a id="sym-722567"></a>

## UE::Net::Private::FTestDynamicCreateDataStreamFixture::CreateAndExportTokenToServer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 380 · function

```
FNetToken UE::Net::Private::FTestDynamicCreateDataStreamFixture::CreateAndExportTokenToServer(const FString & TokenString)
```

AST · строки 380–391

```
382 Объявляет — const FNetToken Token = ClientStringTokenStore->GetOrCreateToken(TokenString);
383 Объявляет — UNetTokenDataStream* NetTokenDataStream = Cast<UNetTokenDataStream>(Client->GetReplicationSystem()->GetDataStream(Client->LocalConnectionId, DataStreamName));
385 Если (NetTokenDataStream)
387   Вызывает NetTokenDataStream->AddNetTokenForExplicitExport(Token)
390 Возвращает Token
```

<a id="sym-722568"></a>

## UE::Net::Private::FTestDynamicCreateDataStreamFixture::GetDataStreamStateOnServer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 393 · function

```
UDataStream::EDataStreamState UE::Net::Private::FTestDynamicCreateDataStreamFixture::GetDataStreamStateOnServer() const
```

AST · строки 393–396

```
395 Возвращает Server->GetConnectionInfo(Client->ConnectionIdOnServer).DataStreamManager->GetStreamState(DataStreamName)
```

<a id="sym-722569"></a>

## UE::Net::Private::FTestDynamicCreateDataStreamFixture::GetDataStreamStateOnClient

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 398 · function

```
UDataStream::EDataStreamState UE::Net::Private::FTestDynamicCreateDataStreamFixture::GetDataStreamStateOnClient() const
```

AST · строки 398–401

```
400 Возвращает Client->GetConnectionInfo(Client->LocalConnectionId).DataStreamManager->GetStreamState(DataStreamName)
```

<a id="sym-722570"></a>

## UE::Net::Private::FTestDynamicCreateDataStreamFixture::RoundTrip

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 403 · function

```
void UE::Net::Private::FTestDynamicCreateDataStreamFixture::RoundTrip()
```

AST · строки 403–407

```
405 Вызывает Server->UpdateAndSend({Client}, true)
406 Вызывает Client->UpdateAndSend(Server, true)
```

<a id="sym-722571"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 425 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicCreateDataStreamFixture,TestDynamicDataStream)
```

AST · строки 425–516

```
427 Объявляет — UReplicationSystem* ServerReplicationSystem = Server->ReplicationSystem;
428 Объявляет — UReplicationSystem* ClientReplicationSystem = Client->ReplicationSystem;
432 Объявляет — UDataStream* ServerNetTokenStream = ServerReplicationSystem->GetDataStream(Client->ConnectionIdOnServer, DataStreamName);
433 Объявляет — UDataStream* ClientNetTokenStream = ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName);
436 Вызывает UE_NET_ASSERT_EQ(ServerNetTokenStream, nullptr)
437 Вызывает UE_NET_ASSERT_EQ(ClientNetTokenStream, nullptr)
439 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Invalid)
440 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::Invalid)
445 Объявляет — UDataStream* ServerNetTokenStream = ServerReplicationSystem->OpenDataStream(Client->ConnectionIdOnServer, DataStreamName);
446 Объявляет — UDataStream* ClientNetTokenStream = ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName);
449 Вызывает UE_NET_ASSERT_NE(ServerNetTokenStream, nullptr)
450 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::PendingCreate)
453 Вызывает UE_NET_ASSERT_EQ(ClientNetTokenStream, nullptr)
457 Вызывает RoundTrip()
461 Объявляет — UDataStream* ServerNetTokenStream = ServerReplicationSystem->GetDataStream(Client->ConnectionIdOnServer, DataStreamName);
462 Объявляет — UDataStream* ClientNetTokenStream = ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName);
465 Вызывает UE_NET_ASSERT_NE(ServerNetTokenStream, nullptr)
466 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Open)
469 Вызывает UE_NET_ASSERT_NE(ClientNetTokenStream, nullptr)
470 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::WaitOnCreateConfirmation)
474 Объявляет — FNetToken ServerHelloToken = CreateAndExportTokenToClient(TEXT("Hello"));
477 Вызывает RoundTrip()
482 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::Open)
484 Объявляет — const TCHAR* RcvdTokenString = ClientStringTokenStore->ResolveToken(ServerHelloToken, ClientRemoteNetTokenStoreState);
485 Вызывает UE_NET_ASSERT_NE(RcvdTokenString, nullptr)
489 Объявляет — FNetToken ClientHelloToken = CreateAndExportTokenToServer(TEXT("HelloFromClient"));
492 Вызывает RoundTrip()
496 Объявляет — const TCHAR* RcvdTokenString = ServerStringTokenStore->ResolveToken(ClientHelloToken, ServerRemoteNetTokenStoreState);
497 Вызывает UE_NET_ASSERT_NE(RcvdTokenString, nullptr)
501 Вызывает ServerReplicationSystem->CloseDataStream(Client->ConnectionIdOnServer, DataStreamName)
504 Вызывает RoundTrip()
505 Вызывает RoundTrip()
509 Объявляет — UDataStream* ServerNetTokenStream = ServerReplicationSystem->GetDataStream(Client->ConnectionIdOnServer, DataStreamName);
510 Объявляет — UDataStream* ClientNetTokenStream = ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName);
513 Вызывает UE_NET_ASSERT_EQ(ServerNetTokenStream, nullptr)
514 Вызывает UE_NET_ASSERT_EQ(ClientNetTokenStream, nullptr)
```

<a id="sym-722572"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 519 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicCreateDataStreamFixture,TestDynamicDataStream_DropPendingCreateFromServer)
```

AST · строки 519–550

```
521 Объявляет — UReplicationSystem* ServerReplicationSystem = Server->ReplicationSystem;
522 Объявляет — UReplicationSystem* ClientReplicationSystem = Client->ReplicationSystem;
526 Объявляет — UDataStream* ServerNetTokenStream = ServerReplicationSystem->OpenDataStream(Client->ConnectionIdOnServer, DataStreamName);
527 Объявляет — UDataStream* ClientNetTokenStream = ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName);
529 Вызывает UE_NET_ASSERT_NE(ServerNetTokenStream, nullptr)
530 Вызывает UE_NET_ASSERT_EQ(ClientNetTokenStream, nullptr)
534 Вызывает Server->UpdateAndSend({Client}, false)
538 Объявляет — UDataStream* ClientNetTokenStream = ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName);
539 Вызывает UE_NET_ASSERT_EQ(ClientNetTokenStream, nullptr)
543 Вызывает Server->UpdateAndSend({Client}, true)
547 Объявляет — UDataStream* ClientNetTokenStream = ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName);
548 Вызывает UE_NET_ASSERT_NE(ClientNetTokenStream, nullptr)
```

<a id="sym-722573"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 553 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicCreateDataStreamFixture,TestDynamicDataStream_DropPendingCreateFromClient)
```

AST · строки 553–598

```
555 Объявляет — UReplicationSystem* ServerReplicationSystem = Server->ReplicationSystem;
556 Объявляет — UReplicationSystem* ClientReplicationSystem = Client->ReplicationSystem;
560 Объявляет — UDataStream* ServerNetTokenStream = ServerReplicationSystem->OpenDataStream(Client->ConnectionIdOnServer, DataStreamName);
561 Объявляет — UDataStream* ClientNetTokenStream = ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName);
564 Вызывает UE_NET_ASSERT_NE(ServerNetTokenStream, nullptr)
566 Вызывает UE_NET_ASSERT_EQ(ClientNetTokenStream, nullptr)
570 Вызывает Server->UpdateAndSend({Client}, true)
574 Объявляет — UDataStream* ClientNetTokenStream = ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName);
575 Вызывает UE_NET_ASSERT_NE(ClientNetTokenStream, nullptr)
579 Вызывает Client->UpdateAndSend(Server, false)
582 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::WaitOnCreateConfirmation)
585 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::PendingCreate)
588 Вызывает Client->UpdateAndSend(Server, true)
591 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Open)
594 Вызывает Server->UpdateAndSend({Client}, true)
597 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::Open)
```

<a id="sym-722574"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 601 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicCreateDataStreamFixture,TestDynamicDataStream_RequestCloseFromClient)
```

AST · строки 601–635

```
603 Объявляет — UReplicationSystem* ServerReplicationSystem = Server->ReplicationSystem;
604 Объявляет — UReplicationSystem* ClientReplicationSystem = Client->ReplicationSystem;
606 Объявляет — UDataStream* ServerNetTokenStream = ServerReplicationSystem->OpenDataStream(Client->ConnectionIdOnServer, DataStreamName);
608 Вызывает RoundTrip()
609 Вызывает RoundTrip()
612 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Open)
613 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::Open)
616 Вызывает ClientReplicationSystem->CloseDataStream(Client->ConnectionIdOnServer, DataStreamName)
619 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Open)
620 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::PendingClose)
623 Вызывает Client->UpdateAndSend(Server, true)
625 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::PendingClose)
626 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::WaitOnCloseConfirmation)
629 Вызывает RoundTrip()
630 Вызывает RoundTrip()
633 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Invalid)
634 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::Invalid)
```

<a id="sym-722575"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 638 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicCreateDataStreamFixture,TestDynamicDataStream_RequestCloseOnStreamFromClient)
```

AST · строки 638–673

```
640 Объявляет — UReplicationSystem* ServerReplicationSystem = Server->ReplicationSystem;
641 Объявляет — UReplicationSystem* ClientReplicationSystem = Client->ReplicationSystem;
643 Объявляет — UDataStream* ServerNetTokenStream = ServerReplicationSystem->OpenDataStream(Client->ConnectionIdOnServer, DataStreamName);
645 Вызывает RoundTrip()
646 Вызывает RoundTrip()
649 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Open)
650 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::Open)
653 Объявляет — UNetTokenDataStream* ClientNetTokenStream = Cast<UNetTokenDataStream>(ClientReplicationSystem->GetDataStream(Client->LocalConnectionId, DataStreamName));
654 Вызывает ClientNetTokenStream->RequestClose()
657 Вызывает UE_NET_ASSERT_TRUE(ServerNetTokenStream->GetState() == UDataStream::EDataStreamState::Open)
658 Вызывает UE_NET_ASSERT_TRUE(ClientNetTokenStream->GetState() == UDataStream::EDataStreamState::PendingClose)
661 Вызывает Client->UpdateAndSend(Server, true)
663 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::PendingClose)
664 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::WaitOnCloseConfirmation)
667 Вызывает RoundTrip()
668 Вызывает RoundTrip()
671 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Invalid)
672 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::Invalid)
```

<a id="sym-722576"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 676 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicCreateDataStreamFixture,TestDynamicDataStream_RequestCloseFromClientIsResentIfDropped)
```

AST · строки 676–718

```
678 Объявляет — UReplicationSystem* ServerReplicationSystem = Server->ReplicationSystem;
679 Объявляет — UReplicationSystem* ClientReplicationSystem = Client->ReplicationSystem;
681 Объявляет — UDataStream* ServerNetTokenStream = ServerReplicationSystem->OpenDataStream(Client->ConnectionIdOnServer, DataStreamName);
683 Вызывает RoundTrip()
684 Вызывает RoundTrip()
687 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Open)
688 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::Open)
691 Вызывает ClientReplicationSystem->CloseDataStream(Client->ConnectionIdOnServer, DataStreamName)
694 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Open)
695 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::PendingClose)
698 Вызывает Client->UpdateAndSend(Server, false)
701 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Open)
702 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::PendingClose)
705 Вызывает Client->UpdateAndSend(Server, true)
708 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::PendingClose)
709 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::WaitOnCloseConfirmation)
712 Вызывает RoundTrip()
713 Вызывает RoundTrip()
716 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Invalid)
717 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::Invalid)
```

<a id="sym-722577"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 721 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicCreateDataStreamFixture,TestDynamicDataStream_CloseWhileWaitingForCreateConfirmation)
```

AST · строки 721–761

```
723 Объявляет — UReplicationSystem* ServerReplicationSystem = Server->ReplicationSystem;
724 Объявляет — UReplicationSystem* ClientReplicationSystem = Client->ReplicationSystem;
727 Объявляет — UDataStream* ServerNetTokenStream = ServerReplicationSystem->OpenDataStream(Client->ConnectionIdOnServer, DataStreamName);
730 Вызывает Server->NetUpdate()
731 Вызывает Server->SendTo(Client)
732 Вызывает Server->PostSendUpdate()
735 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::WaitOnCreateConfirmation)
738 Вызывает ServerReplicationSystem->CloseDataStream(Client->ConnectionIdOnServer, DataStreamName)
741 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::PendingClose)
744 Вызывает Server->NetUpdate()
745 Вызывает Server->SendTo(Client)
746 Вызывает Server->PostSendUpdate()
749 Вызывает Server->DeliverTo(Client, true)
752 Вызывает Server->DeliverTo(Client, true)
755 Вызывает RoundTrip()
756 Вызывает RoundTrip()
759 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Invalid)
760 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::Invalid)
```

<a id="sym-722578"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 764 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicCreateDataStreamFixture,TestDynamicDataStream_CloseBeforeFirstSend)
```

AST · строки 764–781

```
766 Объявляет — UReplicationSystem* ServerReplicationSystem = Server->ReplicationSystem;
767 Объявляет — UReplicationSystem* ClientReplicationSystem = Client->ReplicationSystem;
770 Объявляет — UDataStream* ServerNetTokenStream = ServerReplicationSystem->OpenDataStream(Client->ConnectionIdOnServer, DataStreamName);
772 Вызывает ServerReplicationSystem->CloseDataStream(Client->ConnectionIdOnServer, DataStreamName)
775 Вызывает RoundTrip()
776 Вызывает RoundTrip()
779 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Invalid)
780 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::Invalid)
```

<a id="sym-722579"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/DataStream/TestDataStream.cpp, строка 783 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicCreateDataStreamFixture,TestDynamicDataStreamCloseRespectsHasAcknowledgedAllReliableData)
```

AST · строки 783–850

```
785 Объявляет — UReplicationSystem* ServerReplicationSystem = Server->ReplicationSystem;
786 Объявляет — UReplicationSystem* ClientReplicationSystem = Client->ReplicationSystem;
789 Объявляет — UDataStream* ServerNetTokenStream = ServerReplicationSystem->OpenDataStream(Client->ConnectionIdOnServer, DataStreamName);
792 Вызывает RoundTrip()
795 Объявляет — FNetToken ServerHelloToken = CreateAndExportTokenToClient(TEXT("Hello"));
796 Вызывает Server->NetUpdate()
797 Вызывает Server->SendTo(Client, TEXT("Hello"))
798 Вызывает Server->PostSendUpdate()
800 Объявляет — FNetToken ServerHello2Token = CreateAndExportTokenToClient(TEXT("Hello2"));
801 Вызывает Server->NetUpdate()
802 Вызывает Server->SendTo(Client, TEXT("Hello2"))
803 Вызывает Server->PostSendUpdate()
805 Объявляет — FNetToken ServerHello3Token = CreateAndExportTokenToClient(TEXT("Hello3"));
806 Вызывает Server->NetUpdate()
807 Вызывает Server->SendTo(Client, TEXT("Hello3"))
808 Вызывает Server->PostSendUpdate()
811 Вызывает ServerReplicationSystem->CloseDataStream(Client->ConnectionIdOnServer, DataStreamName)
812 Вызывает Server->NetUpdate()
813 Вызывает Server->SendTo(Client, TEXT("Close"))
814 Вызывает Server->PostSendUpdate()
817 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::PendingClose)
820 Вызывает Server->DeliverTo(Client, false)
821 Вызывает Server->DeliverTo(Client, false)
822 Вызывает Server->DeliverTo(Client, false)
825 Вызывает Server->DeliverTo(Client, true)
828 Вызывает Client->UpdateAndSend(Server, true)
831 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::PendingClose)
834 Вызывает Server->UpdateAndSend({Client}, true)
837 Вызывает Client->UpdateAndSend(Server, true)
840 Вызывает RoundTrip()
843 Вызывает UE_NET_ASSERT_NE(ClientStringTokenStore->ResolveToken(ServerHelloToken, ClientRemoteNetTokenStoreState), nullptr)
844 Вызывает UE_NET_ASSERT_NE(ClientStringTokenStore->ResolveToken(ServerHello2Token, ClientRemoteNetTokenStoreState), nullptr)
845 Вызывает UE_NET_ASSERT_NE(ClientStringTokenStore->ResolveToken(ServerHello3Token, ClientRemoteNetTokenStoreState), nullptr)
848 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnServer() == UDataStream::EDataStreamState::Invalid)
849 Вызывает UE_NET_ASSERT_TRUE(GetDataStreamStateOnClient() == UDataStream::EDataStreamState::Invalid)
```

<a id="sym-722580"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Engine/TestNetIDVariant.cpp, строка 12 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FNetIDVariant & NetID)
```

Границы Ctags · строки 12–15

```
14 Возвращает Message << *NetID.ToString()
```

<a id="sym-722581"></a>

## UE::Net::operator <<

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Engine/TestNetIDVariant.cpp, строка 17 · function

```
FTestMessage & UE::Net::operator <<(FTestMessage & Message,const FNetworkGUID & NetGUID)
```

Границы Ctags · строки 17–20

```
19 Возвращает Message << *NetGUID.ToString()
```

<a id="sym-722582"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Engine/TestNetIDVariant.cpp, строка 26 · function

```
UE::Net::Private::UE_NET_TEST(NetIDVariant,Empty)
```

AST · строки 26–42

```
28 Объявляет — FNetIDVariant DefaultVariant;
30 Вызывает UE_NET_ASSERT_FALSE(DefaultVariant.GetVariant().IsType<FNetworkGUID>())
31 Вызывает UE_NET_ASSERT_FALSE(DefaultVariant.GetVariant().IsType<FNetRefHandle>())
34 Объявляет — FNetBitWriter TempWriter(1024);
35 Операция — TempWriter << DefaultVariant
37 Объявляет — FNetBitReader TempReader(nullptr, TempWriter.GetData(), TempWriter.GetNumBits());
38 Объявляет — FNetIDVariant DeserializedDefaultVariant;
39 Операция — TempReader << DeserializedDefaultVariant
41 Вызывает UE_NET_ASSERT_TRUE(DeserializedDefaultVariant.GetVariant().IsType<FNetIDVariant::FEmptyID>())
```

<a id="sym-722583"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Engine/TestNetIDVariant.cpp, строка 44 · function

```
UE::Net::Private::UE_NET_TEST(NetIDVariant,Hashing)
```

AST · строки 44–107

```
47 Объявляет — FNetIDVariant DefaultVariant;
48 Объявляет — FNetIDVariant InvalidGUID{FNetworkGUID()};
49 Объявляет — FNetIDVariant InvalidRefHandle{FNetRefHandle()};
51 Объявляет — const uint32 DefaultHash = GetTypeHash(DefaultVariant);
52 Объявляет — const uint32 InvalidGUIDHash = GetTypeHash(InvalidGUID);
53 Объявляет — const uint32 InvalidRefHandleHash = GetTypeHash(InvalidRefHandle);
56 Вызывает UE_NET_ASSERT_NE(DefaultHash, InvalidGUIDHash)
57 Вызывает UE_NET_ASSERT_NE(DefaultHash, InvalidRefHandleHash)
58 Вызывает UE_NET_ASSERT_NE(InvalidGUIDHash, InvalidRefHandleHash)
61 Объявляет — TSet<FNetIDVariant> SetTest;
62 Вызывает SetTest.Add(DefaultVariant)
63 Вызывает SetTest.Add(InvalidGUID)
64 Вызывает SetTest.Add(InvalidRefHandle)
65 Вызывает UE_NET_ASSERT_EQ(SetTest.Num(), 3)
68 Вызывает SetTest.Add(DefaultVariant)
69 Вызывает SetTest.Add(InvalidGUID)
70 Вызывает SetTest.Add(InvalidRefHandle)
71 Вызывает UE_NET_ASSERT_EQ(SetTest.Num(), 3)
73 Объявляет — FNetIDVariant ValidGUID1{FNetworkGUID::CreateFromIndex(1, false)};
74 Объявляет — FNetIDVariant ValidGUID2{FNetworkGUID::CreateFromIndex(2, false)};
76 Объявляет — const uint32 ValidGUID1Hash = GetTypeHash(ValidGUID1);
77 Объявляет — const uint32 ValidGUID2Hash = GetTypeHash(ValidGUID2);
79 Вызывает UE_NET_ASSERT_NE(ValidGUID1Hash, ValidGUID2Hash)
82 Объявляет — UE::Net::FReplicationSystemTestNode TestNode(true, TEXT("NetIDVariantSetTest"));
83 Объявляет — UTestReplicatedIrisObject* TestObject1 = TestNode.CreateObject(0, 0);
84 Объявляет — UTestReplicatedIrisObject* TestObject2 = TestNode.CreateObject(0, 0);
86 Объявляет — FNetIDVariant ValidRefHandle1{TestNode.GetReplicationBridge()->BeginReplication(TestObject1)};
87 Объявляет — FNetIDVariant ValidRefHandle2{TestNode.GetReplicationBridge()->BeginReplication(TestObject2)};
89 Объявляет — const uint32 ValidRefHandle1Hash = GetTypeHash(ValidRefHandle1);
90 Объявляет — const uint32 ValidRefHandle2Hash = GetTypeHash(ValidRefHandle2);
92 Вызывает UE_NET_ASSERT_NE(ValidRefHandle1Hash, ValidRefHandle2Hash)
95 Вызывает SetTest.Add(ValidGUID1)
96 Вызывает SetTest.Add(ValidGUID2)
97 Вызывает SetTest.Add(ValidRefHandle1)
98 Вызывает SetTest.Add(ValidRefHandle2)
99 Вызывает UE_NET_ASSERT_EQ(SetTest.Num(), 7)
102 Вызывает SetTest.Add(ValidGUID1)
103 Вызывает SetTest.Add(ValidGUID2)
104 Вызывает SetTest.Add(ValidRefHandle1)
105 Вызывает SetTest.Add(ValidRefHandle2)
106 Вызывает UE_NET_ASSERT_EQ(SetTest.Num(), 7)
```

<a id="sym-722584"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Engine/TestNetIDVariant.cpp, строка 109 · function

```
UE::Net::Private::UE_NET_TEST(NetIDVariant,NetworkGUID)
```

AST · строки 109–145

```
111 Объявляет — const FNetworkGUID ValidGUID = FNetworkGUID::CreateFromIndex(100, false);
112 Объявляет — FNetIDVariant ValidVariantGUID(ValidGUID);
114 Объявляет — const FNetworkGUID InvalidGUID;
115 Объявляет — FNetIDVariant InvalidVariantGUID(InvalidGUID);
118 Объявляет — FNetworkGUID ValidOutputGUID = ValidVariantGUID.GetVariant().Get<FNetworkGUID>();
119 Вызывает UE_NET_ASSERT_EQ(ValidGUID, ValidOutputGUID)
121 Объявляет — FNetworkGUID InvalidOutputGUID = InvalidVariantGUID.GetVariant().Get<FNetworkGUID>();
122 Вызывает UE_NET_ASSERT_EQ(InvalidGUID, InvalidOutputGUID)
125 Вызывает UE_NET_ASSERT_EQ(ValidGUID.IsValid(), ValidVariantGUID.IsValid())
126 Вызывает UE_NET_ASSERT_EQ(InvalidGUID.IsValid(), InvalidVariantGUID.IsValid())
129 Объявляет — FNetBitWriter TempWriter(1024);
130 Операция — TempWriter << ValidVariantGUID
131 Операция — TempWriter << InvalidVariantGUID
133 Объявляет — FNetBitReader TempReader(nullptr, TempWriter.GetData(), TempWriter.GetNumBits());
134 Объявляет — FNetIDVariant DeserializedValidVariant;
135 Операция — TempReader << DeserializedValidVariant
137 Объявляет — FNetIDVariant DeserializedInvalidVariant;
138 Операция — TempReader << DeserializedInvalidVariant
140 Вызывает UE_NET_ASSERT_TRUE(DeserializedValidVariant.GetVariant().IsType<FNetworkGUID>())
141 Вызывает UE_NET_ASSERT_EQ(DeserializedValidVariant.GetVariant().Get<FNetworkGUID>(), ValidGUID)
143 Вызывает UE_NET_ASSERT_TRUE(DeserializedInvalidVariant.GetVariant().IsType<FNetworkGUID>())
144 Вызывает UE_NET_ASSERT_EQ(DeserializedInvalidVariant.GetVariant().Get<FNetworkGUID>(), InvalidGUID)
```

<a id="sym-722585"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Engine/TestNetIDVariant.cpp, строка 147 · function

```
UE::Net::Private::UE_NET_TEST(NetIDVariant,NetRefHandle)
```

AST · строки 147–187

```
150 Объявляет — UE::Net::FReplicationSystemTestNode TestNode(true, TEXT("NetIDVariantTest"));
151 Объявляет — UTestReplicatedIrisObject* TestObject = TestNode.CreateObject(0, 0);
153 Объявляет — FNetRefHandle ValidRefHandle = TestNode.GetReplicationBridge()->BeginReplication(TestObject);
154 Объявляет — FNetIDVariant ValidVariantRefHandle(ValidRefHandle);
156 Объявляет — FNetRefHandle InvalidRefHandle;
157 Объявляет — FNetIDVariant InvalidVariantRefHandle(InvalidRefHandle);
160 Объявляет — FNetRefHandle ValidOutputRefHandle = ValidVariantRefHandle.GetVariant().Get<FNetRefHandle>();
161 Вызывает UE_NET_ASSERT_EQ(ValidRefHandle, ValidOutputRefHandle)
163 Объявляет — FNetRefHandle InvalidOutputRefHandle = InvalidVariantRefHandle.GetVariant().Get<FNetRefHandle>();
164 Вызывает UE_NET_ASSERT_EQ(InvalidRefHandle, InvalidOutputRefHandle)
167 Вызывает UE_NET_ASSERT_EQ(ValidRefHandle.IsValid(), ValidVariantRefHandle.IsValid())
168 Вызывает UE_NET_ASSERT_EQ(InvalidRefHandle.IsValid(), InvalidVariantRefHandle.IsValid())
171 Объявляет — FNetBitWriter TempWriter(1024);
172 Операция — TempWriter << ValidVariantRefHandle
173 Операция — TempWriter << InvalidVariantRefHandle
175 Объявляет — FNetBitReader TempReader(nullptr, TempWriter.GetData(), TempWriter.GetNumBits());
176 Объявляет — FNetIDVariant DeserializedValidVariant;
177 Операция — TempReader << DeserializedValidVariant
179 Объявляет — FNetIDVariant DeserializedInvalidVariant;
180 Операция — TempReader << DeserializedInvalidVariant
182 Вызывает UE_NET_ASSERT_TRUE(DeserializedValidVariant.GetVariant().IsType<FNetRefHandle>())
183 Вызывает UE_NET_ASSERT_EQ(DeserializedValidVariant.GetVariant().Get<FNetRefHandle>(), ValidRefHandle)
185 Вызывает UE_NET_ASSERT_TRUE(DeserializedInvalidVariant.GetVariant().IsType<FNetRefHandle>())
186 Вызывает UE_NET_ASSERT_EQ(DeserializedInvalidVariant.GetVariant().Get<FNetRefHandle>(), InvalidRefHandle)
```

<a id="sym-722586"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Engine/TestNetSerialization.cpp, строка 13 · function

```
UE::Net::Private::UE_NET_TEST(NetSerialization,PackedVectorFloat10)
```

AST · строки 13–66

```
16 Объявляет — const float Quantize10_Values[] = { 0.0f, -180817.42f, 47.11f, -FMath::Exp2(25.0f), std::numeric_limits<float>::infinity(), // non-finite };
25 Объявляет — const int32 ValueCount = UE_ARRAY_COUNT(Quantize10_Values);
28 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogCore, ELogVerbosity::Fatal)
30 Объявляет — constexpr bool bAllowResize = false;
31 Объявляет — FBitWriter Writer(128, bAllowResize);
33 Цикл — for (size_t ValueIt = 0, ValueEndIt = ValueCount; ValueIt != ValueEndIt; ++ValueIt)
35   Вызывает Writer.Reset()
37   Объявляет — const float ScalarValue = Quantize10_Values[ValueIt];
38   Объявляет — const FVector3f WriteValue(ScalarValue);
39   Объявляет — FVector3f ReadValue;
41   Объявляет — const bool bOverflowOrNan = !WritePackedVector<10, 24>(WriteValue, Writer);
43   Вызывает UE_NET_ASSERT_FALSE(Writer.GetError())
45   Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
46   Вызывает ReadPackedVector<10, 24>(ReadValue, Reader)
48   Вызывает UE_NET_ASSERT_FALSE(Reader.GetError())
50   Вызывает UE_NET_ASSERT_EQ(ReadValue.X, ReadValue.Y)
51   Вызывает UE_NET_ASSERT_EQ(ReadValue.X, ReadValue.Z)
54   Если (bOverflowOrNan)
56     Вызывает UE_NET_ASSERT_TRUE(WriteValue.ContainsNaN())
57     Вызывает UE_NET_ASSERT_EQ(ReadValue, FVector3f::ZeroVector)
59   Иначе
61     Объявляет — const float ValueDiff = FMath::Abs(ReadValue.X - WriteValue.X);
62     Вызывает UE_NET_ASSERT_LT(ValueDiff, 2.0f / 10)
```

<a id="sym-722587"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Engine/TestNetSerialization.cpp, строка 68 · function

```
UE::Net::Private::UE_NET_TEST(NetSerialization,PackedVectorFloat100)
```

AST · строки 68–121

```
71 Объявляет — const float Quantize100_Values[] = { 0.0f, +180720.42f, -19751216.0f, FMath::Exp2(31.0f), -std::numeric_limits<float>::infinity(), };
80 Объявляет — const int32 ValueCount = UE_ARRAY_COUNT(Quantize100_Values);
83 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogCore, ELogVerbosity::Fatal)
85 Объявляет — constexpr bool bAllowResize = false;
86 Объявляет — FBitWriter Writer(128, bAllowResize);
88 Цикл — for (size_t ValueIt = 0, ValueEndIt = ValueCount; ValueIt != ValueEndIt; ++ValueIt)
90   Вызывает Writer.Reset()
92   Объявляет — const float ScalarValue = Quantize100_Values[ValueIt];
93   Объявляет — const FVector3f WriteValue(ScalarValue);
94   Объявляет — FVector3f ReadValue;
96   Объявляет — const bool bOverflowOrNan = !WritePackedVector<100, 30>(WriteValue, Writer);
98   Вызывает UE_NET_ASSERT_FALSE(Writer.GetError())
100   Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
101   Вызывает ReadPackedVector<100, 30>(ReadValue, Reader)
103   Вызывает UE_NET_ASSERT_FALSE(Reader.GetError())
105   Вызывает UE_NET_ASSERT_EQ(ReadValue.X, ReadValue.Y)
106   Вызывает UE_NET_ASSERT_EQ(ReadValue.X, ReadValue.Z)
109   Если (bOverflowOrNan)
111     Вызывает UE_NET_ASSERT_TRUE(WriteValue.ContainsNaN())
112     Вызывает UE_NET_ASSERT_EQ(ReadValue, FVector3f::ZeroVector)
114   Иначе
116     Объявляет — const float ValueDiff = FMath::Abs(ReadValue.X - WriteValue.X);
117     Вызывает UE_NET_ASSERT_LT(ValueDiff, 2.0f / 100)
```

<a id="sym-722588"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Engine/TestNetSerialization.cpp, строка 123 · function

```
UE::Net::Private::UE_NET_TEST(NetSerialization,PackedVectorDouble10)
```

AST · строки 123–176

```
126 Объявляет — const double Quantize10_Values[] = { 0.0f, -180817.42, 47.11f, -FMath::Exp2(25.0), std::numeric_limits<double>::infinity(), // non-finite };
135 Объявляет — const int32 ValueCount = UE_ARRAY_COUNT(Quantize10_Values);
138 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogCore, ELogVerbosity::Fatal)
140 Объявляет — constexpr bool bAllowResize = false;
141 Объявляет — FBitWriter Writer(512, bAllowResize);
143 Цикл — for (size_t ValueIt = 0, ValueEndIt = ValueCount; ValueIt != ValueEndIt; ++ValueIt)
145   Вызывает Writer.Reset()
147   Объявляет — const double ScalarValue = Quantize10_Values[ValueIt];
148   Объявляет — const FVector3d WriteValue(ScalarValue);
149   Объявляет — FVector3d ReadValue;
151   Объявляет — const bool bOverflowOrNan = !WritePackedVector<10, 24>(WriteValue, Writer);
153   Вызывает UE_NET_ASSERT_FALSE(Writer.GetError())
155   Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
156   Вызывает ReadPackedVector<10, 24>(ReadValue, Reader)
158   Вызывает UE_NET_ASSERT_FALSE(Reader.GetError())
160   Вызывает UE_NET_ASSERT_EQ(ReadValue.X, ReadValue.Y)
161   Вызывает UE_NET_ASSERT_EQ(ReadValue.X, ReadValue.Z)
164   Если (bOverflowOrNan)
166     Вызывает UE_NET_ASSERT_TRUE(WriteValue.ContainsNaN())
167     Вызывает UE_NET_ASSERT_EQ(ReadValue, FVector3d::ZeroVector)
169   Иначе
171     Объявляет — const double ValueDiff = FMath::Abs(ReadValue.X - WriteValue.X);
172     Вызывает UE_NET_ASSERT_LT(ValueDiff, 2.0 / 10)
```

<a id="sym-722589"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Engine/TestNetSerialization.cpp, строка 178 · function

```
UE::Net::Private::UE_NET_TEST(NetSerialization,PackedVectorDouble100)
```

AST · строки 178–232

```
181 Объявляет — const double Quantize100_Values[] = { 0.0f, +180720.42, -19751216.0, FMath::Exp2(40.0), FMath::Exp2(59.0), -std::numeric_limits<double>::infinity(), };
191 Объявляет — const int32 ValueCount = UE_ARRAY_COUNT(Quantize100_Values);
194 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogCore, ELogVerbosity::Fatal)
196 Объявляет — constexpr bool bAllowResize = false;
197 Объявляет — FBitWriter Writer(512, bAllowResize);
199 Цикл — for (size_t ValueIt = 0, ValueEndIt = ValueCount; ValueIt != ValueEndIt; ++ValueIt)
201   Вызывает Writer.Reset()
203   Объявляет — const double ScalarValue = Quantize100_Values[ValueIt];
204   Объявляет — const FVector3d WriteValue(ScalarValue);
205   Объявляет — FVector3d ReadValue;
207   Объявляет — const bool bOverflowOrNan = !WritePackedVector<100, 30>(WriteValue, Writer);
209   Вызывает UE_NET_ASSERT_FALSE(Writer.GetError())
211   Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
212   Вызывает ReadPackedVector<100, 30>(ReadValue, Reader)
214   Вызывает UE_NET_ASSERT_FALSE(Reader.GetError())
216   Вызывает UE_NET_ASSERT_EQ(ReadValue.X, ReadValue.Y)
217   Вызывает UE_NET_ASSERT_EQ(ReadValue.X, ReadValue.Z)
220   Если (bOverflowOrNan)
222     Вызывает UE_NET_ASSERT_TRUE(WriteValue.ContainsNaN())
223     Вызывает UE_NET_ASSERT_EQ(ReadValue, FVector3d::ZeroVector)
225   Иначе
227     Объявляет — const double ValueDiff = FMath::Abs(ReadValue.X - WriteValue.X);
228     Вызывает UE_NET_ASSERT_LT(ValueDiff, 2.0 / 100)
```

<a id="sym-722590"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/Engine/TestNetSerialization.cpp, строка 234 · function

```
UE::Net::Private::UE_NET_TEST(NetSerialization,PackedVectorWriteDoubleReadFloat)
```

AST · строки 234–288

```
237 Объявляет — const double Quantize100_Values[] = { 0.0f, +180720.42, -19751216.0, FMath::Exp2(40.0), FMath::Exp2(59.0), -std::numeric_limits<double>::infinity(), };
247 Объявляет — const int32 ValueCount = UE_ARRAY_COUNT(Quantize100_Values);
250 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogCore, ELogVerbosity::Fatal)
252 Объявляет — constexpr bool bAllowResize = false;
253 Объявляет — FBitWriter Writer(512, bAllowResize);
255 Цикл — for (size_t ValueIt = 0, ValueEndIt = ValueCount; ValueIt != ValueEndIt; ++ValueIt)
257   Вызывает Writer.Reset()
259   Объявляет — const double ScalarValue = Quantize100_Values[ValueIt];
260   Объявляет — const FVector3d WriteValue(ScalarValue);
261   Объявляет — FVector3f ReadValue;
263   Объявляет — const bool bOverflowOrNan = !WritePackedVector<100, 30>(WriteValue, Writer);
265   Вызывает UE_NET_ASSERT_FALSE(Writer.GetError())
267   Объявляет — FBitReader Reader(Writer.GetData(), Writer.GetNumBits());
268   Вызывает ReadPackedVector<100, 30>(ReadValue, Reader)
270   Вызывает UE_NET_ASSERT_FALSE(Reader.GetError())
272   Вызывает UE_NET_ASSERT_EQ(ReadValue.X, ReadValue.Y)
273   Вызывает UE_NET_ASSERT_EQ(ReadValue.X, ReadValue.Z)
276   Если (bOverflowOrNan)
278     Вызывает UE_NET_ASSERT_TRUE(WriteValue.ContainsNaN())
279     Вызывает UE_NET_ASSERT_EQ(ReadValue, FVector3f::ZeroVector)
281   Иначе
283     Объявляет — const double ValueDiff = FMath::Abs(ReadValue.X - WriteValue.X);
284     Вызывает UE_NET_ASSERT_LT(ValueDiff, 2.0 / 100)
```

<a id="sym-722591"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Serialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 33 · prototype

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722627)

<a id="sym-722592"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Deserialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 34 · prototype

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722628)

<a id="sym-722593"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Quantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 36 · prototype

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722629)

<a id="sym-722594"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Dequantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 37 · prototype

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722630)

<a id="sym-722595"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::IsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 39 · prototype

```
bool UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722631)

<a id="sym-722596"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 45 · prototype

```
UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0723.md#sym-722632)

<a id="sym-722597"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 48 · prototype

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0723.md#sym-722633)

<a id="sym-722598"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::FNetSerializerRegistryDelegates::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 51 · prototype

```
UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::FNetSerializerRegistryDelegates::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_TestDerivedStruct_Inherited_WithNetSerializer,FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-722599"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 56 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SERIALIZER(FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-722600"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Serialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 75 · prototype

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722634)

<a id="sym-722601"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Deserialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 76 · prototype

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722635)

<a id="sym-722602"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Quantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 78 · prototype

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722636)

<a id="sym-722603"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Dequantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 79 · prototype

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722637)

<a id="sym-722604"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::IsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 81 · prototype

```
bool UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722638)

<a id="sym-722605"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Apply

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 83 · prototype

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Apply(FNetSerializationContext &,const FNetApplyArgs &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722639)

<a id="sym-722606"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 88 · prototype

```
UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0723.md#sym-722640)

<a id="sym-722607"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 91 · prototype

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0723.md#sym-722641)

<a id="sym-722608"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::FNetSerializerRegistryDelegates::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 94 · prototype

```
UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::FNetSerializerRegistryDelegates::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_TestDerivedStruct_Inherited_WithNetSerializerWithApply,FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-722609"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 99 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_SERIALIZER(FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-722610"></a>

## UE::Net::Private::FTestDerivedStructInObjectFixture::CreateObjectWithMember

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 108 · prototype

```
UTestDerivedStruct_TestObject_Member * UE::Net::Private::FTestDerivedStructInObjectFixture::CreateObjectWithMember()
```

[Разбор связанной реализации](symbols-0723.md#sym-722643)

<a id="sym-722611"></a>

## UE::Net::Private::FTestDerivedStructInObjectFixture::CreateObjectWithArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 109 · prototype

```
UTestDerivedStruct_TestObject_Array * UE::Net::Private::FTestDerivedStructInObjectFixture::CreateObjectWithArray()
```

[Разбор связанной реализации](symbols-0723.md#sym-722644)

<a id="sym-722612"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 113 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDerivedStructFixture,VerifyTestAssumptions)
```

AST · строки 113–116

```
115 Вызывает UE_NET_EXPECT_EQ_MSG(sizeof(FTestDerivedStruct_Inherited_WithNetSerializer), sizeof(FTestDerivedStruct_Inherited_WithNetSerializer_Inherited_WithoutNetSerializer), "Expected FTestDerivedStruct_Inherited_WithNetSerializer to have same size as FTestDerivedStruct_Inherited_WithNetSerializer_Inherited_WithoutNetSerializer.")
```

<a id="sym-722613"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 118 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDerivedStructFixture,StructWithNetSerializerGetsNetSerializer)
```

AST · строки 118–122

```
120 Объявляет — TRefCountPtr<const FReplicationStateDescriptor> StructDescriptor = FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(FTestDerivedStruct_Inherited_WithNetSerializer::StaticStruct());
121 Вызывает UE_NET_ASSERT_EQ(StructDescriptor->MemberCount, uint16(1))
```

<a id="sym-722614"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 124 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDerivedStructFixture,DerivedStructWithoutNetSerializerMakesUseOfParentNetSerializer)
```

AST · строки 124–132

```
126 Объявляет — TRefCountPtr<const FReplicationStateDescriptor> StructDescriptor = FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(FTestDerivedStruct_Inherited_WithNetSerializer_Inherited_WithoutNetSerializer::StaticStruct());
129 Вызывает UE_NET_ASSERT_EQ(StructDescriptor->MemberCount, uint16(2))
130 Вызывает UE_NET_ASSERT_EQ(StructDescriptor->MemberSerializerDescriptors[0].Serializer, &UE_NET_GET_SERIALIZER(FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer))
131 Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(StructDescriptor->Traits, EReplicationStateTraits::IsDerivedFromStructWithCustomSerializer))
```

<a id="sym-722615"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 134 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDerivedStructFixture,DerivedStructHasValidDebugDescriptor)
```

AST · строки 134–146

```
136 Объявляет — TRefCountPtr<const FReplicationStateDescriptor> StructDescriptor = FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(FTestDerivedStruct_Inherited_WithNetSerializer_Inherited_WithoutNetSerializer::StaticStruct());
138 Объявляет — const FReplicationStateMemberDebugDescriptor* DebugDescriptors = StructDescriptor->MemberDebugDescriptors;
139 Вызывает UE_NET_ASSERT_NE(DebugDescriptors, nullptr)
141 Перебор — for (const FReplicationStateMemberDebugDescriptor& MemberDebugDescriptor : MakeArrayView(DebugDescriptors, StructDescriptor->MemberCount))
143   Вызывает UE_NET_ASSERT_NE_MSG(MemberDebugDescriptor.DebugName, nullptr, FString().Appendf(TEXT("Member %u lacking DebugName"), (&MemberDebugDescriptor - DebugDescriptors)))
144   Вызывает UE_NET_ASSERT_NE_MSG(MemberDebugDescriptor.DebugName->Name, nullptr, FString().Appendf(TEXT("Member %u lacking DebugName.Name"), (&MemberDebugDescriptor - DebugDescriptors)))
```

<a id="sym-722616"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 148 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDerivedStructFixture,DeepInheritanceOfStructWithNetSerializerMakesUseOfParentNetSerializer)
```

AST · строки 148–161

```
150 Объявляет — TRefCountPtr<const FReplicationStateDescriptor> StructDescriptor = FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(FTestDerivedStruct_DeepInheritanceOfStructWithNetSerializer::StaticStruct());
152 Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(StructDescriptor->Traits, EReplicationStateTraits::IsDerivedFromStructWithCustomSerializer))
155 Вызывает UE_NET_ASSERT_EQ(StructDescriptor->MemberCount, uint16(3))
156 Вызывает UE_NET_ASSERT_EQ(StructDescriptor->MemberSerializerDescriptors[0].Serializer, &UE_NET_GET_SERIALIZER(FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer))
158 Объявляет — const FProperty* LastProperty = StructDescriptor->MemberProperties[StructDescriptor->MemberCount - 1];
159 Вызывает UE_NET_ASSERT_NE(LastProperty, nullptr)
160 Вызывает UE_NET_ASSERT_EQ(LastProperty->GetName(), FString(TEXT("YetAnotherMember")))
```

<a id="sym-722617"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 163 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDerivedStructFixture,DeepInheritanceAndStructWithNetSerializerUsesSerializer)
```

AST · строки 163–176

```
165 Объявляет — TRefCountPtr<const FReplicationStateDescriptor> StructDescriptor = FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(FTestDerivedStruct_DeepInheritanceOfStructWithNetSerializer::StaticStruct());
167 Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(StructDescriptor->Traits, EReplicationStateTraits::IsDerivedFromStructWithCustomSerializer))
170 Вызывает UE_NET_ASSERT_EQ(StructDescriptor->MemberCount, uint16(3))
171 Вызывает UE_NET_ASSERT_EQ(StructDescriptor->MemberSerializerDescriptors[0].Serializer, &UE_NET_GET_SERIALIZER(FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer))
173 Объявляет — const FProperty* LastProperty = StructDescriptor->MemberProperties[StructDescriptor->MemberCount - 1];
174 Вызывает UE_NET_ASSERT_NE(LastProperty, nullptr)
175 Вызывает UE_NET_ASSERT_EQ(LastProperty->GetName(), FString(TEXT("YetAnotherMember")))
```

<a id="sym-722618"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 178 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDerivedStructFixture,StructUsesClosestNetSerializerInHierachy)
```

AST · строки 178–192

```
180 Объявляет — TRefCountPtr<const FReplicationStateDescriptor> StructDescriptor = FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(FTestDerivedStruct_Inherited_Inherited_WithNetSerializer_DeepInheritanceOfStructWithNetSerializer::StaticStruct());
182 Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(StructDescriptor->Traits, EReplicationStateTraits::IsDerivedFromStructWithCustomSerializer))
185 Вызывает UE_NET_ASSERT_EQ(StructDescriptor->MemberCount, uint16(2))
187 Вызывает UE_NET_ASSERT_EQ(StructDescriptor->MemberSerializerDescriptors[0].Serializer, &UE_NET_GET_SERIALIZER(FNopNetSerializer))
189 Объявляет — const FProperty* LastProperty = StructDescriptor->MemberProperties[StructDescriptor->MemberCount - 1];
190 Вызывает UE_NET_ASSERT_NE(LastProperty, nullptr)
191 Вызывает UE_NET_ASSERT_EQ(LastProperty->GetName(), FString(TEXT("ByteMember5")))
```

<a id="sym-722619"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 194 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDerivedStructInObjectFixture,CanReplicateDerivedStructMember)
```

AST · строки 194–211

```
196 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
198 Объявляет — UTestDerivedStruct_TestObject_Member* ServerObject = CreateObjectWithMember();
199 Обновляет ServerObject->DerivedStruct.ByteMember2 операцией ^= с 47
202 Вызывает Server->NetUpdate()
203 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
204 Вызывает Server->PostSendUpdate()
206 Объявляет — const UTestDerivedStruct_TestObject_Member* ClientObject = Cast<UTestDerivedStruct_TestObject_Member>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
207 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
210 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMember2, ServerObject->DerivedStruct.ByteMember2)
```

<a id="sym-722620"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 213 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDerivedStructInObjectFixture,CanReplicateDerivedStructArray)
```

AST · строки 213–247

```
215 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
217 Объявляет — UTestDerivedStruct_TestObject_Array* ServerObject = CreateObjectWithArray();
221 Объявляет — FTestDerivedStruct_Inherited_WithNetSerializer_Inherited_WithoutNetSerializer Item;
222 Обновляет Item.ByteMember2 операцией ^= с 11
223 Вызывает ServerObject->DerivedStructArray.Add(Item)
224 Обновляет Item.ByteMember2 операцией ^= с 47
225 Вызывает ServerObject->DerivedStructArray.Add(Item)
229 Вызывает Server->NetUpdate()
230 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
231 Вызывает Server->PostSendUpdate()
233 Объявляет — const UTestDerivedStruct_TestObject_Array* ClientObject = Cast<UTestDerivedStruct_TestObject_Array>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
234 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
238 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStructArray.Num(), ServerObject->DerivedStructArray.Num())
239 Объявляет — int32 MemberIt = 0;
240 Перебор — for (const FTestDerivedStruct_Inherited_WithNetSerializer_Inherited_WithoutNetSerializer& ServerItem : ServerObject->DerivedStructArray)
242   Объявляет — const FTestDerivedStruct_Inherited_WithNetSerializer_Inherited_WithoutNetSerializer& ClientItem = ClientObject->DerivedStructArray[MemberIt];
243   Операция — ++MemberIt
244   Вызывает UE_NET_ASSERT_EQ(ClientItem.ByteMember2, ServerItem.ByteMember2)
```

<a id="sym-722621"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 249 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDerivedStructInObjectFixture,NotReplicatedMemberInDerivedStructIsNotOverwritten)
```

AST · строки 249–282

```
251 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
253 Объявляет — UTestDerivedStruct_TestObject_Member* ServerObject = CreateObjectWithMember();
256 Вызывает Server->NetUpdate()
257 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
258 Вызывает Server->PostSendUpdate()
260 Объявляет — UTestDerivedStruct_TestObject_Member* ClientObject = Cast<UTestDerivedStruct_TestObject_Member>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
261 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
264 Объявляет — constexpr uint8 ClientModifiedNotReplicatedPropertyValue = 255U;
265 Записывает в ClientObject->DerivedStruct.ByteMember3_NotReplicated значение ClientModifiedNotReplicatedPropertyValue
268 Записывает в ServerObject->DerivedStruct.ByteMember0 значение 0
269 Записывает в ServerObject->DerivedStruct.ByteMember1 значение 1
270 Записывает в ServerObject->DerivedStruct.ByteMember2 значение 2
271 Записывает в ServerObject->DerivedStruct.ByteMember3_NotReplicated значение ClientModifiedNotReplicatedPropertyValue ^ 111
273 Вызывает Server->NetUpdate()
274 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
275 Вызывает Server->PostSendUpdate()
278 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMember0, ServerObject->DerivedStruct.ByteMember0)
279 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMember1, ServerObject->DerivedStruct.ByteMember1)
280 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMember2, ServerObject->DerivedStruct.ByteMember2)
281 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMember3_NotReplicated, ClientModifiedNotReplicatedPropertyValue)
```

<a id="sym-722622"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 284 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDerivedStructInObjectFixture,CanReplicateDerivedStructMembersInArbitraryOrder)
```

AST · строки 284–320

```
286 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
288 Объявляет — UTestDerivedStruct_TestObject_Member* ServerObject = CreateObjectWithMember();
291 Вызывает Server->NetUpdate()
292 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
293 Вызывает Server->PostSendUpdate()
295 Объявляет — const UTestDerivedStruct_TestObject_Member* ClientObject = Cast<UTestDerivedStruct_TestObject_Member>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
296 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
299 Обновляет ServerObject->DerivedStruct.ByteMember2 операцией ^= с 47
300 Вызывает Server->NetUpdate()
301 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
302 Вызывает Server->PostSendUpdate()
305 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMember0, ServerObject->DerivedStruct.ByteMember0)
306 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMember1, ServerObject->DerivedStruct.ByteMember1)
307 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMember2, ServerObject->DerivedStruct.ByteMember2)
310 Обновляет ServerObject->DerivedStruct.ByteMember0 операцией ^= с 13
311 Обновляет ServerObject->DerivedStruct.ByteMember1 операцией ^= с 37
312 Вызывает Server->NetUpdate()
313 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
314 Вызывает Server->PostSendUpdate()
317 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMember0, ServerObject->DerivedStruct.ByteMember0)
318 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMember1, ServerObject->DerivedStruct.ByteMember1)
319 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMember2, ServerObject->DerivedStruct.ByteMember2)
```

<a id="sym-722623"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 322 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDerivedStructInObjectFixture,NotAppliedMemberInDerivedStructIsNotOverwritten)
```

AST · строки 322–353

```
324 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
326 Объявляет — UTestDerivedStructWithNetSerializerWithApply_TestObject_Member* ServerObject = Server->CreateObject<UTestDerivedStructWithNetSerializerWithApply_TestObject_Member>();
329 Вызывает Server->NetUpdate()
330 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
331 Вызывает Server->PostSendUpdate()
333 Объявляет — UTestDerivedStructWithNetSerializerWithApply_TestObject_Member* ClientObject = Cast<UTestDerivedStructWithNetSerializerWithApply_TestObject_Member>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
334 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
337 Объявляет — const uint8 ClientModifiedNotAppliedPropertyValue = ClientObject->DerivedStruct.ByteMemberNotSetOnApply ^ 123U;
338 Записывает в ClientObject->DerivedStruct.ByteMemberNotSetOnApply значение ClientModifiedNotAppliedPropertyValue
341 Обновляет ServerObject->DerivedStruct.ByteMember0 операцией ^= с 1U
342 Обновляет ServerObject->DerivedStruct.ByteMember1 операцией ^= с 2U
343 Записывает в ServerObject->DerivedStruct.ByteMemberNotSetOnApply значение ClientModifiedNotAppliedPropertyValue ^ 231U
345 Вызывает Server->NetUpdate()
346 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
347 Вызывает Server->PostSendUpdate()
350 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMember0, ServerObject->DerivedStruct.ByteMember0)
351 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMember1, ServerObject->DerivedStruct.ByteMember1)
352 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMemberNotSetOnApply, ClientModifiedNotAppliedPropertyValue)
```

<a id="sym-722624"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 355 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDerivedStructInObjectFixture,NotAppliedMemberInDerivedStructInArrayIsNotOverwritten)
```

AST · строки 355–405

```
357 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
359 Объявляет — UTestDerivedStructWithNetSerializerWithApply_TestObject_Array* ServerObject = Server->CreateObject<UTestDerivedStructWithNetSerializerWithApply_TestObject_Array>();
363 Объявляет — FTestDerivedStruct_Inherited_WithNetSerializerWithApply_Inherited_WithoutNetSerializer Item;
364 Цикл — for (int It = 0; It < 3; ++It)
366   Вызывает ServerObject->DerivedStructArray.Add(Item)
371 Вызывает Server->NetUpdate()
372 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
373 Вызывает Server->PostSendUpdate()
375 Объявляет — UTestDerivedStructWithNetSerializerWithApply_TestObject_Array* ClientObject = Cast<UTestDerivedStructWithNetSerializerWithApply_TestObject_Array>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
376 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
377 Вызывает UE_NET_ASSERT_GT(ClientObject->DerivedStructArray.Num(), 0)
380 Объявляет — const uint8 ClientModifiedNotAppliedPropertyBaseValue = ClientObject->DerivedStructArray[0].ByteMemberNotSetOnApply ^ 123U;
381 Перебор — for (auto& Element : ClientObject->DerivedStructArray)
383   Объявляет — const uint8 Index = IntCastChecked<uint8>(&Element - ClientObject->DerivedStructArray.GetData());
384   Записывает в Element.ByteMemberNotSetOnApply значение ClientModifiedNotAppliedPropertyBaseValue + Index
388 Перебор — for (auto& Element : ServerObject->DerivedStructArray)
390   Обновляет Element.ByteMember0 операцией ^= с 1U
391   Обновляет Element.ByteMember1 операцией ^= с 2U
392   Обновляет Element.ByteMemberNotSetOnApply операцией ^= с 231U
395 Вызывает Server->NetUpdate()
396 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
397 Вызывает Server->PostSendUpdate()
400 Перебор — for (const auto& Element : ClientObject->DerivedStructArray)
402   Объявляет — const uint8 Index = IntCastChecked<uint8>(&Element - ClientObject->DerivedStructArray.GetData());
403   Вызывает UE_NET_ASSERT_EQ(Element.ByteMemberNotSetOnApply, uint8(ClientModifiedNotAppliedPropertyBaseValue + Index))
```

<a id="sym-722625"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 407 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDerivedStructInObjectFixture,NotAppliedMemberInStructDerivedFromDerivedStructIsNotOverwritten)
```

AST · строки 407–438

```
409 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
411 Объявляет — UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Member* ServerObject = Server->CreateObject<UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Member>();
414 Вызывает Server->NetUpdate()
415 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
416 Вызывает Server->PostSendUpdate()
418 Объявляет — UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Member* ClientObject = Cast<UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Member>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
419 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
422 Объявляет — const uint8 ClientModifiedNotAppliedPropertyValue = ClientObject->DerivedStruct.ByteMemberNotSetOnApply ^ 123U;
423 Записывает в ClientObject->DerivedStruct.ByteMemberNotSetOnApply значение ClientModifiedNotAppliedPropertyValue
426 Обновляет ServerObject->DerivedStruct.ByteMember0 операцией ^= с 1U
427 Обновляет ServerObject->DerivedStruct.ByteMember2 операцией ^= с 2U
428 Записывает в ServerObject->DerivedStruct.ByteMemberNotSetOnApply значение ClientModifiedNotAppliedPropertyValue ^ 231U
430 Вызывает Server->NetUpdate()
431 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
432 Вызывает Server->PostSendUpdate()
435 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMember0, ServerObject->DerivedStruct.ByteMember0)
436 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMember2, ServerObject->DerivedStruct.ByteMember2)
437 Вызывает UE_NET_ASSERT_EQ(ClientObject->DerivedStruct.ByteMemberNotSetOnApply, ClientModifiedNotAppliedPropertyValue)
```

<a id="sym-722626"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 440 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDerivedStructInObjectFixture,NotAppliedMemberInStructDerivedFromDerivedStructInArrayIsNotOverwritten)
```

AST · строки 440–497

```
442 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
444 Объявляет — UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Array* ServerObject = Server->CreateObject<UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Array>();
448 Объявляет — FTestDerivedStruct_Inherited_WithNetSerializerWithApply_Inherited_WithoutNetSerializer Item;
449 Цикл — for (int It = 0; It < 3; ++It)
451   Вызывает ServerObject->DerivedStructArray.Add(Item)
456 Вызывает Server->NetUpdate()
457 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
458 Вызывает Server->PostSendUpdate()
460 Объявляет — UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Array* ClientObject = Cast<UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Array>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
461 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
462 Вызывает UE_NET_ASSERT_GT(ClientObject->DerivedStructArray.Num(), 0)
466 Объявляет — constexpr uint8 ClientModifiedNotReplicatedPropertyValue = 255U;
467 Объявляет — const uint8 ClientModifiedNotAppliedPropertyBaseValue = ClientObject->DerivedStructArray[0].ByteMemberNotSetOnApply ^ 123U;
468 Перебор — for (auto& Element : ClientObject->DerivedStructArray)
470   Объявляет — const uint8 Index = IntCastChecked<uint8>(&Element - ClientObject->DerivedStructArray.GetData());
471   Записывает в Element.ByteMemberNotSetOnApply значение ClientModifiedNotAppliedPropertyBaseValue + Index
472   Записывает в Element.ByteMember3_NotReplicated значение ClientModifiedNotReplicatedPropertyValue
476 Перебор — for (auto& Element : ServerObject->DerivedStructArray)
478   Обновляет Element.ByteMember0 операцией ^= с 1U
479   Обновляет Element.ByteMemberNotSetOnApply операцией ^= с 231U
480   Обновляет Element.ByteMember2 операцией ^= с 2U
481   Записывает в Element.ByteMember3_NotReplicated значение ClientModifiedNotReplicatedPropertyValue ^ 0x7FU
484 Вызывает Server->NetUpdate()
485 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
486 Вызывает Server->PostSendUpdate()
489 Перебор — for (const auto& Element : ClientObject->DerivedStructArray)
491   Объявляет — const uint8 Index = IntCastChecked<uint8>(&Element - ClientObject->DerivedStructArray.GetData());
492   Вызывает UE_NET_ASSERT_EQ(Element.ByteMember0, ServerObject->DerivedStructArray[Index].ByteMember0)
493   Вызывает UE_NET_ASSERT_EQ(Element.ByteMemberNotSetOnApply, uint8(ClientModifiedNotAppliedPropertyBaseValue + Index))
494   Вызывает UE_NET_ASSERT_EQ(Element.ByteMember2, ServerObject->DerivedStructArray[Index].ByteMember2)
495   Вызывает UE_NET_ASSERT_EQ(Element.ByteMember3_NotReplicated, ClientModifiedNotReplicatedPropertyValue)
```

<a id="sym-722627"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Serialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 500 · function

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 500–507

```
502 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
504 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
505 Вызывает Writer->WriteBits(Value.ByteMember0, 8U)
506 Вызывает Writer->WriteBits(Value.ByteMember1, 8U)
```

<a id="sym-722628"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Deserialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 509 · function

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 509–516

```
511 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
513 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
514 Записывает в Target.ByteMember0 значение IntCastChecked<uint8>(Reader->ReadBits(8U))
515 Записывает в Target.ByteMember1 значение IntCastChecked<uint8>(Reader->ReadBits(8U))
```

<a id="sym-722629"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Quantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 518 · function

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 518–525

```
520 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
521 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
523 Записывает в Target.ByteMember0 значение Source.ByteMember0
524 Записывает в Target.ByteMember1 значение Source.ByteMember1
```

<a id="sym-722630"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Dequantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 527 · function

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 527–534

```
529 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
530 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
532 Записывает в Target.ByteMember0 значение Source.ByteMember0
533 Записывает в Target.ByteMember1 значение Source.ByteMember1
```

<a id="sym-722631"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::IsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 536 · function

```
bool UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 536–550

```
538 Если (Args.bStateIsQuantized)
540   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
541   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
542   Возвращает Value0.ByteMember0 == Value1.ByteMember0 && Value0.ByteMember1 == Value1.ByteMember1
544 Иначе
546   Объявляет — const SourceType& Value0 = *reinterpret_cast<const SourceType*>(Args.Source0);
547   Объявляет — const SourceType& Value1 = *reinterpret_cast<const SourceType*>(Args.Source1);
548   Возвращает Value0.ByteMember0 == Value1.ByteMember0 && Value0.ByteMember1 == Value1.ByteMember1
```

<a id="sym-722632"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 552 · function

```
UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_TestDerivedStruct_Inherited_WithNetSerializer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 552–555

```
554 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_TestDerivedStruct_Inherited_WithNetSerializer)
```

<a id="sym-722633"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 557 · function

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializer_NetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_TestDerivedStruct_Inherited_WithNetSerializer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 557–561

```
559 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_TestDerivedStruct_Inherited_WithNetSerializer)
```

<a id="sym-722634"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Serialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 564 · function

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 564–573

```
566 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
568 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
569 Вызывает Writer->WriteBits(Value.ByteMember0, 8U)
570 Вызывает Writer->WriteBits(Value.ByteMember1, 8U)
572 Вызывает Writer->WriteBits(Value.ByteMemberNotSetOnApply, 8U)
```

<a id="sym-722635"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Deserialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 575 · function

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 575–583

```
577 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
579 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
580 Записывает в Target.ByteMember0 значение IntCastChecked<uint8>(Reader->ReadBits(8U))
581 Записывает в Target.ByteMember1 значение IntCastChecked<uint8>(Reader->ReadBits(8U))
582 Записывает в Target.ByteMemberNotSetOnApply значение IntCastChecked<uint8>(Reader->ReadBits(8U))
```

<a id="sym-722636"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Quantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 585 · function

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 585–593

```
587 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
588 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
590 Записывает в Target.ByteMember0 значение Source.ByteMember0
591 Записывает в Target.ByteMember1 значение Source.ByteMember1
592 Записывает в Target.ByteMemberNotSetOnApply значение Source.ByteMemberNotSetOnApply
```

<a id="sym-722637"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Dequantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 595 · function

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 595–603

```
597 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
598 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
600 Записывает в Target.ByteMember0 значение Source.ByteMember0
601 Записывает в Target.ByteMember1 значение Source.ByteMember1
602 Записывает в Target.ByteMemberNotSetOnApply значение Source.ByteMemberNotSetOnApply
```

<a id="sym-722638"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::IsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 605 · function

```
bool UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 605–619

```
607 Если (Args.bStateIsQuantized)
609   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
610   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
611   Возвращает Value0.ByteMember0 == Value1.ByteMember0 && Value0.ByteMember1 == Value1.ByteMember1 && Value0.ByteMemberNotSetOnApply == Value1.ByteMemberNotSetOnApply
613 Иначе
615   Объявляет — const SourceType& Value0 = *reinterpret_cast<const SourceType*>(Args.Source0);
616   Объявляет — const SourceType& Value1 = *reinterpret_cast<const SourceType*>(Args.Source1);
617   Возвращает Value0.ByteMember0 == Value1.ByteMember0 && Value0.ByteMember1 == Value1.ByteMember1 && Value0.ByteMemberNotSetOnApply == Value1.ByteMemberNotSetOnApply
```

<a id="sym-722639"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Apply

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 621 · function

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::Apply(FNetSerializationContext &,const FNetApplyArgs & Args)
```

AST · строки 621–629

```
623 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
624 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
626 Записывает в Target.ByteMember0 значение Source.ByteMember0
627 Записывает в Target.ByteMember1 значение Source.ByteMember1
```

<a id="sym-722640"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 631 · function

```
UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_TestDerivedStruct_Inherited_WithNetSerializerWithApply. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 631–634

```
633 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_TestDerivedStruct_Inherited_WithNetSerializerWithApply)
```

<a id="sym-722641"></a>

## UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 636 · function

```
void UE::Net::Private::FTestDerivedStruct_Inherited_WithNetSerializerWithApply_NetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_TestDerivedStruct_Inherited_WithNetSerializerWithApply. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 636–640

```
638 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_TestDerivedStruct_Inherited_WithNetSerializerWithApply)
```

<a id="sym-722642"></a>

## UE::Net::Private::UE_NET_IMPLEMENT_FORWARDING_NETSERIALIZER_AND_REGISTRY_DELEGATES

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 643 · prototype

```
UE::Net::Private::UE_NET_IMPLEMENT_FORWARDING_NETSERIALIZER_AND_REGISTRY_DELEGATES(TestDerivedStruct_Inherited_WithNetSerializer_DeepInheritanceOfStructWithNetSerializer,FNopNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1956)

Комментарий исходника

```
FTestDerivedStruct_Inherited_WithNetSerializer_DeepInheritanceOfStructWithNetSerializer will not be used for replication testing so it's ok to use the NopNetSerializer.
```

<a id="sym-722643"></a>

## UE::Net::Private::FTestDerivedStructInObjectFixture::CreateObjectWithMember

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 645 · function

```
UTestDerivedStruct_TestObject_Member * UE::Net::Private::FTestDerivedStructInObjectFixture::CreateObjectWithMember()
```

AST · строки 645–648

```
647 Возвращает Server->CreateObject<UTestDerivedStruct_TestObject_Member>()
```

<a id="sym-722644"></a>

## UE::Net::Private::FTestDerivedStructInObjectFixture::CreateObjectWithArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 650 · function

```
UTestDerivedStruct_TestObject_Array * UE::Net::Private::FTestDerivedStructInObjectFixture::CreateObjectWithArray()
```

AST · строки 650–653

```
652 Возвращает Server->CreateObject<UTestDerivedStruct_TestObject_Array>()
```

<a id="sym-722645"></a>

## FTestDerivedStruct_Base::~FTestDerivedStruct_Base

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 657 · prototype

```
FTestDerivedStruct_Base::~FTestDerivedStruct_Base()
```

Явное объявление · строки 657–657

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-722646"></a>

## UTestDerivedStruct_TestObject_Member::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 659 · function

```
void UTestDerivedStruct_TestObject_Member::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 659–665

```
661 Объявляет — FDoRepLifetimeParams Params;
662 Записывает в Params.bIsPushBased значение false
664 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, DerivedStruct, Params)
```

<a id="sym-722647"></a>

## UTestDerivedStruct_TestObject_Member::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 667 · function

```
void UTestDerivedStruct_TestObject_Member::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

Передаёт управление UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject с аргументами this, Context, RegistrationFlags. Сам вызов записан как отдельная инструкция.

AST · строки 667–670

```
669 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-722648"></a>

## UTestDerivedStruct_TestObject_Array::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 672 · function

```
void UTestDerivedStruct_TestObject_Array::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 672–678

```
674 Объявляет — FDoRepLifetimeParams Params;
675 Записывает в Params.bIsPushBased значение false
677 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, DerivedStructArray, Params)
```

<a id="sym-722649"></a>

## UTestDerivedStruct_TestObject_Array::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 680 · function

```
void UTestDerivedStruct_TestObject_Array::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

Передаёт управление UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject с аргументами this, Context, RegistrationFlags. Сам вызов записан как отдельная инструкция.

AST · строки 680–683

```
682 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-722650"></a>

## UTestDerivedStructWithNetSerializerWithApply_TestObject_Member::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 685 · function

```
void UTestDerivedStructWithNetSerializerWithApply_TestObject_Member::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 685–691

```
687 Объявляет — FDoRepLifetimeParams Params;
688 Записывает в Params.bIsPushBased значение false
690 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, DerivedStruct, Params)
```

<a id="sym-722651"></a>

## UTestDerivedStructWithNetSerializerWithApply_TestObject_Member::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 693 · function

```
void UTestDerivedStructWithNetSerializerWithApply_TestObject_Member::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

Передаёт управление UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject с аргументами this, Context, RegistrationFlags. Сам вызов записан как отдельная инструкция.

AST · строки 693–696

```
695 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-722652"></a>

## UTestDerivedStructWithNetSerializerWithApply_TestObject_Array::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 698 · function

```
void UTestDerivedStructWithNetSerializerWithApply_TestObject_Array::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 698–704

```
700 Объявляет — FDoRepLifetimeParams Params;
701 Записывает в Params.bIsPushBased значение false
703 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, DerivedStructArray, Params)
```

<a id="sym-722653"></a>

## UTestDerivedStructWithNetSerializerWithApply_TestObject_Array::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 706 · function

```
void UTestDerivedStructWithNetSerializerWithApply_TestObject_Array::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

Передаёт управление UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject с аргументами this, Context, RegistrationFlags. Сам вызов записан как отдельная инструкция.

AST · строки 706–709

```
708 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-722654"></a>

## UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Member::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 711 · function

```
void UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Member::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 711–717

```
713 Объявляет — FDoRepLifetimeParams Params;
714 Записывает в Params.bIsPushBased значение false
716 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, DerivedStruct, Params)
```

<a id="sym-722655"></a>

## UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Member::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 719 · function

```
void UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Member::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

Передаёт управление UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject с аргументами this, Context, RegistrationFlags. Сам вызов записан как отдельная инструкция.

AST · строки 719–722

```
721 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-722656"></a>

## UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Array::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 724 · function

```
void UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Array::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 724–730

```
726 Объявляет — FDoRepLifetimeParams Params;
727 Записывает в Params.bIsPushBased значение false
729 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, DerivedStructArray, Params)
```

<a id="sym-722657"></a>

## UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Array::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.cpp, строка 732 · function

```
void UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Array::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

Передаёт управление UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject с аргументами this, Context, RegistrationFlags. Сам вызов записан как отдельная инструкция.

AST · строки 732–735

```
734 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-722658"></a>

## FTestDerivedStruct_Base::~FTestDerivedStruct_Base

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.h, строка 16 · prototype

```
FTestDerivedStruct_Base::~FTestDerivedStruct_Base()
```

[Разбор связанной реализации](symbols-0723.md#sym-722645)

<a id="sym-722659"></a>

## UTestDerivedStruct_TestObject_Member::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.h, строка 105 · prototype

```
void UTestDerivedStruct_TestObject_Member::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0723.md#sym-722646)

<a id="sym-722660"></a>

## UTestDerivedStruct_TestObject_Member::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.h, строка 106 · prototype

```
void UTestDerivedStruct_TestObject_Member::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-0723.md#sym-722647)

<a id="sym-722661"></a>

## UTestDerivedStruct_TestObject_Array::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.h, строка 119 · prototype

```
void UTestDerivedStruct_TestObject_Array::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0723.md#sym-722648)

<a id="sym-722662"></a>

## UTestDerivedStruct_TestObject_Array::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.h, строка 120 · prototype

```
void UTestDerivedStruct_TestObject_Array::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-0723.md#sym-722649)

<a id="sym-722663"></a>

## UTestDerivedStructWithNetSerializerWithApply_TestObject_Member::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.h, строка 133 · prototype

```
void UTestDerivedStructWithNetSerializerWithApply_TestObject_Member::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0723.md#sym-722650)

<a id="sym-722664"></a>

## UTestDerivedStructWithNetSerializerWithApply_TestObject_Member::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.h, строка 134 · prototype

```
void UTestDerivedStructWithNetSerializerWithApply_TestObject_Member::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-0723.md#sym-722651)

<a id="sym-722665"></a>

## UTestDerivedStructWithNetSerializerWithApply_TestObject_Array::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.h, строка 147 · prototype

```
void UTestDerivedStructWithNetSerializerWithApply_TestObject_Array::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0723.md#sym-722652)

<a id="sym-722666"></a>

## UTestDerivedStructWithNetSerializerWithApply_TestObject_Array::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.h, строка 148 · prototype

```
void UTestDerivedStructWithNetSerializerWithApply_TestObject_Array::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-0723.md#sym-722653)

<a id="sym-722667"></a>

## UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Member::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.h, строка 161 · prototype

```
void UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Member::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0723.md#sym-722654)

<a id="sym-722668"></a>

## UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Member::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.h, строка 162 · prototype

```
void UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Member::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-0723.md#sym-722655)

<a id="sym-722669"></a>

## UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Array::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.h, строка 175 · prototype

```
void UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Array::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0723.md#sym-722656)

<a id="sym-722670"></a>

## UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Array::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestDerivedStruct.h, строка 176 · prototype

```
void UTestDerivedStructWithNetSerializerWithApply_Inherited_TestObject_Array::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-0723.md#sym-722657)

<a id="sym-722671"></a>

## UTestFastArrayReplicationState_FastArray_TestClassFastArray::UTestFastArrayReplicationState_FastArray_TestClassFastArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 21 · function

```
UTestFastArrayReplicationState_FastArray_TestClassFastArray::UTestFastArrayReplicationState_FastArray_TestClassFastArray()
```

AST · строки 21–24

```
22 Инициализирует — : UReplicatedTestObject()
23 Пустое тело функции.
```

<a id="sym-722672"></a>

## UTestFastArrayReplicationState_FastArray_TestClassFastArray::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 26 · function

```
void UTestFastArrayReplicationState_FastArray_TestClassFastArray::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 26–33

```
28 Объявляет — FDoRepLifetimeParams Params;
29 Записывает в Params.bIsPushBased значение true
31 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UTestFastArrayReplicationState_FastArray_TestClassFastArray, FastArray, Params)
```

<a id="sym-722673"></a>

## UTestFastArrayReplicationState_FastArray_TestClassFastArray::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 35 · function

```
void UTestFastArrayReplicationState_FastArray_TestClassFastArray::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

Передаёт управление UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject с аргументами this, Context, RegistrationFlags. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-722674"></a>

## UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty::UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 40 · function

```
UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty::UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty()
```

AST · строки 40–43

```
41 Инициализирует — : UReplicatedTestObject()
42 Пустое тело функции.
```

<a id="sym-722675"></a>

## FTestFastArrayReplicationState_FastArrayWithExtraProperty::FastArrayWithExtraPropertiesReplicationFragment::FastArrayWithExtraPropertiesReplicationFragment

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 54 · function

```
FTestFastArrayReplicationState_FastArrayWithExtraProperty::FastArrayWithExtraPropertiesReplicationFragment::FastArrayWithExtraPropertiesReplicationFragment(UE::Net::EReplicationFragmentTraits InTraits,UObject * InOwner,const UE::Net::FReplicationStateDescriptor * InDescriptor)
```

AST · строки 54–57

```
55 Инициализирует — : SuperT(InTraits, InOwner, InDescriptor, EAllowAdditionalPropertiesType::AllowAdditionalProperties)
56 Пустое тело функции.
```

<a id="sym-722676"></a>

## FTestFastArrayReplicationState_FastArrayWithExtraProperty::FastArrayWithExtraPropertiesReplicationFragment::ApplyReplicatedState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 59 · function

```
void FTestFastArrayReplicationState_FastArrayWithExtraProperty::FastArrayWithExtraPropertiesReplicationFragment::ApplyReplicatedState(UE::Net::FReplicationStateApplyContext & Context) const
```

AST · строки 59–69

```
61 Объявляет — using namespace UE::Net;
62 Объявляет — using namespace UE::Net::Private;
65 Вызывает SuperT::ApplyReplicatedState(Context)
68 Вызывает SuperT::ApplyReplicatedStateForExtraProperties(Context)
```

<a id="sym-722677"></a>

## FTestFastArrayReplicationState_FastArrayWithExtraProperty::FastArrayWithExtraPropertiesReplicationFragment::PollReplicatedState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 71 · function

```
bool FTestFastArrayReplicationState_FastArrayWithExtraProperty::FastArrayWithExtraPropertiesReplicationFragment::PollReplicatedState(UE::Net::EReplicationFragmentPollFlags PollOption)
```

AST · строки 71–87

```
74 Объявляет — FTestFastArrayReplicationState_FastArrayWithExtraProperty* SrcArraySerializer = this->GetFastArraySerializerFromOwner();
77 Объявляет — FTestFastArrayReplicationState_FastArrayWithExtraProperty* DstArraySerializer = this->GetFastArraySerializerFromReplicationState();
80 Если (SrcArraySerializer->ExtraInt != DstArraySerializer->ExtraInt)
82   Вызывает this->MarkDirty()
84 Записывает в DstArraySerializer->ExtraInt значение SrcArraySerializer->ExtraInt
86 Возвращает SuperT::PollReplicatedState(PollOption)
```

<a id="sym-722678"></a>

## FTestFastArrayReplicationState_FastArrayWithExtraProperty::CreateAndRegisterReplicationFragment

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 90 · function

```
UE::Net::FReplicationFragment * FTestFastArrayReplicationState_FastArrayWithExtraProperty::CreateAndRegisterReplicationFragment(UObject * Owner,const UE::Net::FReplicationStateDescriptor * Descriptor,UE::Net::FFragmentRegistrationContext & Context)
```

AST · строки 90–101

```
92 Объявляет — using namespace UE::Net;
93 Операция — static_assert(TFastArrayTypeHelper<FTestFastArrayReplicationState_FastArrayWithExtraProperty>::HasValidFastArrayItemType(), "Invalid FastArrayItemType detected. Make sure that FastArraySerializer has a single replicated dynamic array");
95 Если (FTestFastArrayReplicationState_FastArrayWithExtraProperty::FastArrayWithExtraPropertiesReplicationFragment* Fragment = new FTestFastArrayReplicationState_FastArrayWithExtraProperty::FastArrayWithExtraPropertiesReplicationFragment(Context.GetFragmentTraits(), Owner, Descriptor))
97   Вызывает Fragment->Register(Context, EReplicationFragmentTraits::DeleteWithInstanceProtocol)
98   Возвращает Fragment
100 Возвращает nullptr
```

<a id="sym-722679"></a>

## UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 105 · function

```
void UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 105–110

```
107 Объявляет — FDoRepLifetimeParams Params;
108 Записывает в Params.CreateAndRegisterReplicationFragmentFunction значение &FTestFastArrayReplicationState_FastArrayWithExtraProperty::CreateAndRegisterReplicationFragment
109 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty, FastArray, Params)
```

<a id="sym-722680"></a>

## UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 112 · function

```
void UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

Передаёт управление UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject с аргументами this, Context, RegistrationFlags | UE::Net::EFragmentRegistrationFlags::AllowFastArraysWithAdditionalProperties. Сам вызов записан как отдельная инструкция.

AST · строки 112–116

```
115 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags | UE::Net::EFragmentRegistrationFlags::AllowFastArraysWithAdditionalProperties)
```

<a id="sym-722681"></a>

## FTestFastArrayReplicationState_FastArrayItem::PostReplicatedAdd

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 118 · function

```
void FTestFastArrayReplicationState_FastArrayItem::PostReplicatedAdd(const struct FTestFastArrayReplicationState_FastArraySerializer & InArraySerializer)
```

AST · строки 118–121

```
120 Записывает в const_cast<FTestFastArrayReplicationState_FastArraySerializer&>(InArraySerializer).bHitReplicatedAdd значение true
```

<a id="sym-722682"></a>

## FTestFastArrayReplicationState_FastArrayItem::PostReplicatedChange

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 123 · function

```
void FTestFastArrayReplicationState_FastArrayItem::PostReplicatedChange(const struct FTestFastArrayReplicationState_FastArraySerializer & InArraySerializer)
```

AST · строки 123–126

```
125 Записывает в const_cast<FTestFastArrayReplicationState_FastArraySerializer&>(InArraySerializer).bHitReplicatedChange значение true
```

<a id="sym-722683"></a>

## FTestFastArrayReplicationState_FastArrayItem::PreReplicatedRemove

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 128 · function

```
void FTestFastArrayReplicationState_FastArrayItem::PreReplicatedRemove(const struct FTestFastArrayReplicationState_FastArraySerializer & InArraySerializer)
```

AST · строки 128–131

```
130 Записывает в const_cast<FTestFastArrayReplicationState_FastArraySerializer&>(InArraySerializer).bHitReplicatedRemove значение true
```

<a id="sym-722684"></a>

## UE::Net::Private::FTestFastArrayReplicationStateContext::InitDescriptor

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 140 · function

```
void UE::Net::Private::FTestFastArrayReplicationStateContext::InitDescriptor(UClass * StaticClass,int32 RepIndex=-1)
```

AST · строки 140–154

```
142 Объявляет — FReplicationStateDescriptorBuilder::FParameters BuilderParameters;
143 Записывает в BuilderParameters.DescriptorRegistry значение nullptr
144 Записывает в BuilderParameters.SinglePropertyIndex значение RepIndex
146 Если (FReplicationStateDescriptorBuilder::CreateDescriptorsForClass(Descriptors, StaticClass, BuilderParameters))
148   Записывает в Descriptor значение Descriptors[0]
150 Иначе
152   Записывает в Descriptor значение nullptr
```

<a id="sym-722685"></a>

## UE::Net::Private::FTestFastArrayReplicationStateContext::ValidateFastArrayDescriptor

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 156 · function

```
void UE::Net::Private::FTestFastArrayReplicationStateContext::ValidateFastArrayDescriptor(const FReplicationStateDescriptor * FastArrayDescriptor)
```

AST · строки 156–176

```
159 Вызывает UE_NET_ASSERT_TRUE(FastArrayDescriptor != nullptr)
160 Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(FastArrayDescriptor->Traits, EReplicationStateTraits::IsFastArrayReplicationState))
161 Вызывает UE_NET_ASSERT_EQ((uint32)FastArrayDescriptor->MemberCount, 1U)
162 Вызывает UE_NET_ASSERT_TRUE(IsUsingStructNetSerializer(FastArrayDescriptor->MemberSerializerDescriptors[0]))
165 Объявляет — const FReplicationStateDescriptor* FastArrayStructDescriptor = static_cast<const FStructNetSerializerConfig*>(FastArrayDescriptor->MemberSerializerDescriptors[0].SerializerConfig)->StateDescriptor;
166 Вызывает UE_NET_ASSERT_EQ((uint32)FastArrayStructDescriptor->MemberCount, 1U)
169 Вызывает UE_NET_ASSERT_TRUE(IsUsingArrayPropertyNetSerializer(FastArrayStructDescriptor->MemberSerializerDescriptors[0]))
170 Объявляет — const FReplicationStateDescriptor* FastArrayItemsDescriptor = static_cast<const FArrayPropertyNetSerializerConfig*>(FastArrayStructDescriptor->MemberSerializerDescriptors[0].SerializerConfig)->StateDescriptor;
171 Вызывает UE_NET_ASSERT_EQ((uint32)FastArrayItemsDescriptor->MemberCount, 1U)
173 Вызывает UE_NET_ASSERT_TRUE(IsUsingStructNetSerializer(FastArrayItemsDescriptor->MemberSerializerDescriptors[0]))
174 Объявляет — const FReplicationStateDescriptor* FastArrayItemDescriptor = static_cast<const FStructNetSerializerConfig*>(FastArrayItemsDescriptor->MemberSerializerDescriptors[0].SerializerConfig)->StateDescriptor;
175 Вызывает UE_NET_ASSERT_EQ((uint32)FastArrayItemDescriptor->MemberCount, 4U)
```

<a id="sym-722686"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 179 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestFastArrayReplicationStateContext,BuildClassDescriptorForSingleProperty)
```

AST · строки 179–184

```
181 Вызывает InitDescriptor(UTestFastArrayReplicationState_FastArray_TestClassFastArray::StaticClass(), (int32)UTestFastArrayReplicationState_FastArray_TestClassFastArray::ENetFields_Private::FastArray)
183 Вызывает ValidateFastArrayDescriptor(Descriptor)
```

<a id="sym-722687"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 186 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestFastArrayReplicationStateContext,BuildClassDescriptorForSinglePropertyForFastArrayWithExtraProperty)
```

AST · строки 186–194

```
190 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogIris, ELogVerbosity::Fatal)
191 Вызывает InitDescriptor(UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty::StaticClass(), (int32)UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty::ENetFields_Private::FastArray)
193 Вызывает UE_NET_ASSERT_FALSE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::IsFastArrayReplicationState))
```

<a id="sym-722688"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 196 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestAddItem)
```

AST · строки 196–242

```
198 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ServerObject = Server->CreateObject<UTestFastArrayReplicationState_FastArray_TestClassFastArray>();
201 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
204 Вызывает Server->UpdateAndSend({Client})
207 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ClientObject = Cast<UTestFastArrayReplicationState_FastArray_TestClassFastArray>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
210 Вызывает UE_NET_ASSERT_TRUE(ClientObject!= nullptr)
211 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedAdd)
212 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
213 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
216 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
219 Объявляет — FTestFastArrayReplicationState_FastArrayItem NewEntry;
220 Записывает в NewEntry.bRepBool значение false
221 Записывает в NewEntry.RepInt32 значение 0U
223 Вызывает ServerObject->FastArray.Edit().Add(NewEntry)
225 Записывает в NewEntry.bRepBool значение true
226 Записывает в NewEntry.RepInt32 значение 1U
228 Вызывает ServerObject->FastArray.Edit().Add(NewEntry)
231 Вызывает Server->UpdateAndSend({Client})
234 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
237 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
239 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedAdd)
240 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
241 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
```

<a id="sym-722689"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 244 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestRemoveItem)
```

AST · строки 244–304

```
246 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ServerObject = Server->CreateObject<UTestFastArrayReplicationState_FastArray_TestClassFastArray>();
249 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
252 Вызывает Server->UpdateAndSend({Client})
255 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ClientObject = Cast<UTestFastArrayReplicationState_FastArray_TestClassFastArray>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
258 Вызывает UE_NET_ASSERT_TRUE(ClientObject!= nullptr)
259 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedAdd)
260 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
261 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
264 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
267 Объявляет — FTestFastArrayReplicationState_FastArrayItem NewEntry;
268 Записывает в NewEntry.bRepBool значение false
269 Записывает в NewEntry.RepInt32 значение 0U
271 Вызывает ServerObject->FastArray.Edit().Add(NewEntry)
273 Записывает в NewEntry.bRepBool значение true
274 Записывает в NewEntry.RepInt32 значение 1U
276 Вызывает ServerObject->FastArray.Edit().Add(NewEntry)
279 Вызывает Server->UpdateAndSend({Client})
282 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
285 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
287 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedAdd)
288 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
289 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
292 Вызывает ServerObject->FastArray.Edit().Remove(0)
295 Вызывает Server->UpdateAndSend({Client})
298 Вызывает UE_NET_ASSERT_TRUE(ClientObject!= nullptr)
299 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
301 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedAdd)
302 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
303 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedRemove)
```

<a id="sym-722690"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 306 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestLocalItemArePreserved)
```

AST · строки 306–380

```
308 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ServerObject = Server->CreateObject<UTestFastArrayReplicationState_FastArray_TestClassFastArray>();
311 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
314 Вызывает Server->UpdateAndSend({Client})
317 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ClientObject = Cast<UTestFastArrayReplicationState_FastArray_TestClassFastArray>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
320 Вызывает UE_NET_ASSERT_TRUE(ClientObject!= nullptr)
321 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedAdd)
322 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
323 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
326 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
330 Объявляет — FTestFastArrayReplicationState_FastArrayItem NewEntry;
331 Записывает в NewEntry.bRepBool значение false
332 Записывает в NewEntry.RepInt32 значение 0U
334 Вызывает ClientObject->FastArray.Edit().AddLocal(NewEntry)
338 Объявляет — FTestFastArrayReplicationState_FastArrayItem NewEntry;
339 Записывает в NewEntry.bRepBool значение true
340 Записывает в NewEntry.RepInt32 значение 1U
342 Вызывает ServerObject->FastArray.Edit().Add(NewEntry)
344 Записывает в NewEntry.bRepBool значение true
345 Записывает в NewEntry.RepInt32 значение 2U
347 Вызывает ServerObject->FastArray.Edit().Add(NewEntry)
350 Вызывает Server->UpdateAndSend({Client})
353 Вызывает UE_NET_ASSERT_EQ(3, ClientObject->FastArray.GetItemArray().Num())
356 Вызывает UE_NET_ASSERT_EQ(0, ClientObject->FastArray.GetItemArray()[0].RepInt32)
357 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[1].RepInt32)
358 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[1].RepInt32, ClientObject->FastArray.GetItemArray()[2].RepInt32)
360 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedAdd)
361 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
362 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
365 Вызывает ServerObject->FastArray.Edit().Remove(0)
368 Вызывает Server->UpdateAndSend({Client})
371 Вызывает UE_NET_ASSERT_EQ(2, ClientObject->FastArray.GetItemArray().Num())
374 Вызывает UE_NET_ASSERT_EQ(0, ClientObject->FastArray.GetItemArray()[0].RepInt32)
375 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[1].RepInt32)
377 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedAdd)
378 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
379 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedRemove)
```

<a id="sym-722691"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 383 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestModifyItem)
```

AST · строки 383–447

```
385 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ServerObject = Server->CreateObject<UTestFastArrayReplicationState_FastArray_TestClassFastArray>();
388 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
391 Вызывает Server->UpdateAndSend({Client})
394 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ClientObject = Cast<UTestFastArrayReplicationState_FastArray_TestClassFastArray>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
397 Вызывает UE_NET_ASSERT_TRUE(ClientObject!= nullptr)
398 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedAdd)
399 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
400 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
403 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
406 Объявляет — FTestFastArrayReplicationState_FastArrayItem NewEntry;
407 Записывает в NewEntry.bRepBool значение false
408 Записывает в NewEntry.RepInt32 значение 0U
410 Вызывает ServerObject->FastArray.Edit().Add(NewEntry)
412 Записывает в NewEntry.bRepBool значение true
413 Записывает в NewEntry.RepInt32 значение 1U
415 Вызывает ServerObject->FastArray.Edit().Add(NewEntry)
418 Вызывает Server->UpdateAndSend({Client})
421 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
424 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
426 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedAdd)
427 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
428 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
430 Записывает в ClientObject->FastArray.bHitReplicatedAdd значение false
431 Записывает в ClientObject->FastArray.bHitReplicatedChange значение false
432 Записывает в ClientObject->FastArray.bHitReplicatedRemove значение false
435 Записывает в ServerObject->FastArray.Edit()[0].RepInt32 значение 3U
438 Вызывает Server->UpdateAndSend({Client})
440 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedAdd)
441 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedChange)
442 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
445 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
446 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
```

<a id="sym-722692"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 450 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestInsertItem)
```

AST · строки 450–522

```
452 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ServerObject = Server->CreateObject<UTestFastArrayReplicationState_FastArray_TestClassFastArray>();
455 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
458 Вызывает Server->UpdateAndSend({Client})
461 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ClientObject = Cast<UTestFastArrayReplicationState_FastArray_TestClassFastArray>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
464 Вызывает UE_NET_ASSERT_TRUE(ClientObject!= nullptr)
465 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedAdd)
466 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
467 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
470 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
473 Объявляет — FTestFastArrayReplicationState_FastArrayItem NewEntry;
474 Записывает в NewEntry.bRepBool значение false
475 Записывает в NewEntry.RepInt32 значение 0U
477 Вызывает ServerObject->FastArray.Edit().Add(NewEntry)
479 Записывает в NewEntry.bRepBool значение false
480 Записывает в NewEntry.RepInt32 значение 12U
482 Вызывает ServerObject->FastArray.Edit().AddLocal(NewEntry)
484 Записывает в NewEntry.bRepBool значение true
485 Записывает в NewEntry.RepInt32 значение 1U
487 Вызывает ServerObject->FastArray.Edit().Add(NewEntry)
490 Записывает в ServerObject->FastArray.Edit()[1].RepInt32 значение 13U
493 Вызывает Server->UpdateAndSend({Client})
496 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
499 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
501 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedAdd)
502 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
503 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
505 Записывает в ClientObject->FastArray.bHitReplicatedAdd значение false
506 Записывает в ClientObject->FastArray.bHitReplicatedChange значение false
507 Записывает в ClientObject->FastArray.bHitReplicatedRemove значение false
510 Записывает в ServerObject->FastArray.Edit()[0].RepInt32 значение 3U
513 Вызывает Server->UpdateAndSend({Client})
515 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedAdd)
516 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedChange)
517 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
520 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
521 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
```

<a id="sym-722693"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 526 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestModifyItemDoesNotEverwriteLocalVariables)
```

AST · строки 526–600

```
528 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ServerObject = Server->CreateObject<UTestFastArrayReplicationState_FastArray_TestClassFastArray>();
531 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
534 Вызывает Server->UpdateAndSend({Client})
537 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ClientObject = Cast<UTestFastArrayReplicationState_FastArray_TestClassFastArray>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
540 Вызывает UE_NET_ASSERT_TRUE(ClientObject!= nullptr)
541 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedAdd)
542 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
543 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
546 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
549 Объявляет — auto FastArrayEditor = ServerObject->FastArray.Edit();
552 Объявляет — FTestFastArrayReplicationState_FastArrayItem NewEntry;
553 Записывает в NewEntry.bRepBool значение false
554 Записывает в NewEntry.RepInt32 значение 0U
556 Вызывает FastArrayEditor.Add(NewEntry)
558 Записывает в NewEntry.bRepBool значение true
559 Записывает в NewEntry.RepInt32 значение 1U
561 Вызывает FastArrayEditor.Add(NewEntry)
564 Вызывает Server->UpdateAndSend({Client})
567 Вызывает UE_NET_ASSERT_EQ(FastArrayEditor.Num(), ClientObject->FastArray.GetItemArray().Num())
570 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
572 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedAdd)
573 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
574 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
577 Объявляет — const int32 LocallyStoredInt32 = 32;
578 Записывает в ClientObject->FastArray.Edit().EditLocal(0).NotRepInt32 значение LocallyStoredInt32
580 Записывает в ClientObject->FastArray.bHitReplicatedAdd значение false
581 Записывает в ClientObject->FastArray.bHitReplicatedChange значение false
582 Записывает в ClientObject->FastArray.bHitReplicatedRemove значение false
585 Записывает в FastArrayEditor.Edit(0).RepInt32 значение 3
588 Вызывает Server->UpdateAndSend({Client})
590 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedAdd)
591 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedChange)
592 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
595 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
596 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
599 Вызывает UE_NET_ASSERT_EQ(LocallyStoredInt32, ClientObject->FastArray.GetItemArray()[0].NotRepInt32)
```

<a id="sym-722694"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 602 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestAddItemWithoutMarkDirty)
```

AST · строки 602–644

```
604 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ServerObject = Server->CreateObject<UTestFastArrayReplicationState_FastArray_TestClassFastArray>();
606 Объявляет — FTestFastArrayReplicationState_FastArrayItem NewEntry;
607 Записывает в NewEntry.bRepBool значение false
608 Записывает в NewEntry.RepInt32 значение 0U
610 Вызывает ServerObject->FastArray.Edit().Add(NewEntry)
612 Записывает в NewEntry.bRepBool значение true
613 Записывает в NewEntry.RepInt32 значение 1U
616 Вызывает ServerObject->FastArray.Edit().AddLocal(NewEntry)
619 Вызывает UE_NET_ASSERT_NE(ServerObject->FastArray.GetItemArray()[0].ReplicationID, -1)
620 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[1].ReplicationID, -1)
623 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
626 Вызывает Server->NetUpdate()
629 Вызывает UE_NET_ASSERT_NE(ServerObject->FastArray.GetItemArray()[0].ReplicationID, -1)
630 Вызывает UE_NET_ASSERT_NE(ServerObject->FastArray.GetItemArray()[1].ReplicationID, -1)
632 Вызывает Server->SendAndDeliverTo(Client, true)
633 Вызывает Server->PostSendUpdate()
636 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ClientObject = Cast<UTestFastArrayReplicationState_FastArray_TestClassFastArray>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
639 Вызывает UE_NET_ASSERT_TRUE(ClientObject!= nullptr)
640 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
643 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
```

<a id="sym-722695"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 646 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestChangeMaskWrapAround)
```

AST · строки 646–736

```
648 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ServerObject = Server->CreateObject<UTestFastArrayReplicationState_FastArray_TestClassFastArray>();
651 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
654 Вызывает Server->UpdateAndSend({Client})
657 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ClientObject = Cast<UTestFastArrayReplicationState_FastArray_TestClassFastArray>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
660 Вызывает UE_NET_ASSERT_TRUE(ClientObject!= nullptr)
661 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedAdd)
662 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
663 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
666 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
669 Объявляет — auto FastArrayEditor = ServerObject->FastArray.Edit();
672 Объявляет — constexpr int32 InitialItemCount = 32;
673 Цикл — for (int32 ItemIt = 0; ItemIt < InitialItemCount; ++ItemIt)
675   Объявляет — FTestFastArrayReplicationState_FastArrayItem NewEntry;
676   Записывает в NewEntry.bRepBool значение false
677   Записывает в NewEntry.RepInt32 значение ItemIt
679   Вызывает FastArrayEditor.Add(NewEntry)
681 Объявляет — int32 CurrentItemCount = FastArrayEditor.Num();
684 Вызывает Server->UpdateAndSend({Client})
687 Вызывает UE_NET_ASSERT_EQ(CurrentItemCount, ClientObject->FastArray.GetItemArray().Num())
690 Цикл — for (int32 ItemIt = 0; ItemIt < InitialItemCount; ++ItemIt)
692   Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[ItemIt].RepInt32, ClientObject->FastArray.GetItemArray()[ItemIt].RepInt32)
695 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedAdd)
696 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
697 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
701 Объявляет — FTestFastArrayReplicationState_FastArrayItem NewEntry;
702 Записывает в NewEntry.bRepBool значение true
703 Записывает в NewEntry.RepInt32 значение 32
705 Вызывает FastArrayEditor.Add(NewEntry)
706 Операция — ++CurrentItemCount
710 Вызывает Server->UpdateAndSend({Client})
712 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[CurrentItemCount - 1].RepInt32, ClientObject->FastArray.GetItemArray()[CurrentItemCount - 1].RepInt32)
716 Объявляет — FTestFastArrayReplicationState_FastArrayItem NewEntry;
717 Записывает в NewEntry.bRepBool значение true
718 Записывает в NewEntry.RepInt32 значение 33
720 Вызывает FastArrayEditor.Add(NewEntry)
721 Операция — ++CurrentItemCount
723 Записывает в FastArrayEditor.Edit(1).bRepBool значение true
727 Вызывает Server->UpdateAndSend({Client})
730 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedAdd)
731 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedChange)
732 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
734 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[CurrentItemCount - 1].RepInt32, ClientObject->FastArray.GetItemArray()[CurrentItemCount - 1].RepInt32)
735 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[1].bRepBool, ClientObject->FastArray.GetItemArray()[1].bRepBool)
```

<a id="sym-722696"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 741 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestPostReplicatedReceiveCallback)
```

AST · строки 741–823

```
744 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
747 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ServerObject = Server->CreateObject<UTestFastArrayReplicationState_FastArray_TestClassFastArray>();
750 Объявляет — UReplicatedTestObject* ServerReferencedObjectA = Server->CreateObject(0 ,0);
751 Объявляет — UReplicatedTestObject* ServerReferencedObjectB = Server->CreateObject(0 ,0);
752 Объявляет — UReplicatedTestObject* ServerReferencedObjectC = Server->CreateObject(0 ,0);
755 Объявляет — auto FastArrayEditor = ServerObject->FastArray.Edit();
757 Объявляет — FTestFastArrayReplicationState_FastArrayItem Item;
758 Записывает в Item.ObjectRef значение ServerReferencedObjectA
759 Вызывает FastArrayEditor.Add(Item)
761 Записывает в Item.ObjectRef значение ServerReferencedObjectB
762 Вызывает FastArrayEditor.Add(Item)
765 Вызывает Server->ReplicationSystem->AddToGroup(Server->GetReplicationSystem()->GetNotReplicatedNetObjectGroup(), ServerReferencedObjectA->NetRefHandle)
766 Вызывает Server->ReplicationSystem->AddToGroup(Server->GetReplicationSystem()->GetNotReplicatedNetObjectGroup(), ServerReferencedObjectB->NetRefHandle)
769 Вызывает Server->UpdateAndSend({Client})
772 Объявляет — auto ClientObject = Client->GetObjectAs<UTestFastArrayReplicationState_FastArray_TestClassFastArray>(ServerObject->NetRefHandle);
773 Вызывает UE_NET_ASSERT_TRUE(ClientObject != nullptr)
775 Объявляет — auto& ClientFastArray = ClientObject->FastArray;
778 Вызывает UE_NET_ASSERT_EQ(2, ClientFastArray.GetItemArray().Num())
781 Вызывает UE_NET_ASSERT_TRUE(ClientFastArray.GetItemArray()[0].ObjectRef == nullptr)
782 Вызывает UE_NET_ASSERT_TRUE(ClientFastArray.GetItemArray()[1].ObjectRef == nullptr)
785 Вызывает UE_NET_ASSERT_TRUE(ClientFastArray.bHitPostReplicatedReceive)
786 Вызывает UE_NET_ASSERT_TRUE(ClientFastArray.bHitDerivedPostReplicatedReceive)
787 Вызывает UE_NET_ASSERT_TRUE(ClientFastArray.bPostReplicatedReceiveWasHitWithUnresolvedReferences)
790 Записывает в ClientFastArray.bHitPostReplicatedReceive значение false
791 Записывает в ClientFastArray.bPostReplicatedReceiveWasHitWithUnresolvedReferences значение false
794 Вызывает Server->ReplicationSystem->RemoveFromGroup(Server->GetReplicationSystem()->GetNotReplicatedNetObjectGroup(), ServerReferencedObjectA->NetRefHandle)
797 Вызывает Server->UpdateAndSend({Client})
800 Вызывает UE_NET_ASSERT_TRUE(ClientFastArray.GetItemArray()[0].ObjectRef != nullptr)
801 Вызывает UE_NET_ASSERT_TRUE(ClientFastArray.GetItemArray()[1].ObjectRef == nullptr)
803 Вызывает UE_NET_ASSERT_TRUE(ClientFastArray.bHitPostReplicatedReceive)
804 Вызывает UE_NET_ASSERT_TRUE(ClientFastArray.bPostReplicatedReceiveWasHitWithUnresolvedReferences)
807 Записывает в ClientFastArray.bHitPostReplicatedReceive значение false
808 Записывает в ClientFastArray.bPostReplicatedReceiveWasHitWithUnresolvedReferences значение false
811 Вызывает Server->ReplicationSystem->RemoveFromGroup(Server->GetReplicationSystem()->GetNotReplicatedNetObjectGroup(), ServerReferencedObjectB->NetRefHandle)
814 Вызывает Server->UpdateAndSend({Client})
817 Вызывает UE_NET_ASSERT_TRUE(ClientFastArray.GetItemArray()[0].ObjectRef != nullptr)
818 Вызывает UE_NET_ASSERT_TRUE(ClientFastArray.GetItemArray()[1].ObjectRef != nullptr)
821 Вызывает UE_NET_ASSERT_TRUE(ClientFastArray.bHitPostReplicatedReceive)
822 Вызывает UE_NET_ASSERT_FALSE(ClientFastArray.bPostReplicatedReceiveWasHitWithUnresolvedReferences)
```

<a id="sym-722697"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 825 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestFastArrayWithExtraProperty)
```

AST · строки 825–882

```
828 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
830 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty* ServerObject = Server->CreateObject<UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty>();
833 Вызывает Server->UpdateAndSend({Client})
836 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty* ClientObject = Cast<UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
839 Вызывает UE_NET_ASSERT_TRUE(ClientObject!= nullptr)
840 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedAdd)
841 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
842 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
845 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
846 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.ExtraInt, ClientObject->FastArray.ExtraInt)
849 Объявляет — FTestFastArrayReplicationState_FastArrayItem NewEntry;
850 Записывает в NewEntry.bRepBool значение false
851 Записывает в NewEntry.RepInt32 значение 0U
853 Вызывает ServerObject->FastArray.Edit().Add(NewEntry)
855 Записывает в NewEntry.bRepBool значение true
856 Записывает в NewEntry.RepInt32 значение 1U
858 Вызывает ServerObject->FastArray.Edit().Add(NewEntry)
861 Вызывает Server->UpdateAndSend({Client})
864 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
865 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.ExtraInt, ClientObject->FastArray.ExtraInt)
868 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
870 Вызывает UE_NET_ASSERT_TRUE(ClientObject->FastArray.bHitReplicatedAdd)
871 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedChange)
872 Вызывает UE_NET_ASSERT_FALSE(ClientObject->FastArray.bHitReplicatedRemove)
875 Записывает в ServerObject->FastArray.ExtraInt значение 3
878 Вызывает Server->UpdateAndSend({Client})
881 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.ExtraInt, ClientObject->FastArray.ExtraInt)
```

<a id="sym-722698"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 884 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestLostDataDirtiesPropertyBitWithDataInFlight)
```

AST · строки 884–932

```
886 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ServerObject = Server->CreateObject<UTestFastArrayReplicationState_FastArray_TestClassFastArray>();
889 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
892 Вызывает Server->UpdateAndSend({Client})
895 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ClientObject = Cast<UTestFastArrayReplicationState_FastArray_TestClassFastArray>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
898 Объявляет — FTestFastArrayReplicationState_FastArrayItem NewEntry;
899 Записывает в NewEntry.bRepBool значение false
900 Записывает в NewEntry.RepInt32 значение 0U
901 Вызывает ServerObject->FastArray.Edit().Add(NewEntry)
902 Записывает в NewEntry.bRepBool значение false
903 Записывает в NewEntry.RepInt32 значение 3U
904 Вызывает ServerObject->FastArray.Edit().Add(NewEntry)
907 Вызывает Server->NetUpdate()
908 Вызывает Server->SendTo(Client)
909 Вызывает Server->PostSendUpdate()
912 Операция — ++ServerObject->FastArray.Edit()[0].RepInt32
915 Вызывает Server->NetUpdate()
916 Вызывает Server->SendTo(Client)
917 Вызывает Server->PostSendUpdate()
920 Вызывает Server->DeliverTo(Client, false)
923 Вызывает Server->DeliverTo(Client, true)
926 Вызывает Server->UpdateAndSend({Client})
929 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray().Num(), ClientObject->FastArray.GetItemArray().Num())
930 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
931 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[1].RepInt32, ClientObject->FastArray.GetItemArray()[1].RepInt32)
```

<a id="sym-722699"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 934 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestNativeFastArrayWithNotReplicatedItems)
```

AST с фрагментами · строки 934–1051

```
936 Объявляет — IConsoleVariable* CVarToOverride = IConsoleManager::Get().FindConsoleVariable(TEXT("net.Iris.UseNativeFastArray"));
937 Вызывает UE_NET_ASSERT_NE(CVarToOverride, nullptr)
938 Вызывает UE_NET_ASSERT_TRUE(CVarToOverride->IsVariableBool())
939 Объявляет — const bool bPrevUseNativeFastArray = CVarToOverride->GetBool();
940 Операция — ON_SCOPE_EXIT { CVarToOverride->Set(bPrevUseNativeFastArray, ECVF_SetByCode); }
946 Вызывает CVarToOverride->Set(true, ECVF_SetByCode)
948 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ServerObject = Server->CreateObject<UTestFastArrayReplicationState_FastArray_TestClassFastArray>();
951 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
954 Вызывает Server->UpdateAndSend({Client})
957 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ClientObject = Cast<UTestFastArrayReplicationState_FastArray_TestClassFastArray>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
960 Вызывает UE_NET_ASSERT_TRUE(ClientObject!= nullptr)
964 Объявляет — FTestFastArrayReplicationState_FastArrayItem ReplicatedEntry;
965 Записывает в ReplicatedEntry.RepInt32 значение 0U
966 Вызывает ServerObject->FastArray.Edit().Add(ReplicatedEntry)
971 Объявляет — FTestFastArrayReplicationState_FastArrayItem ReplicatedEntry;
972 Записывает в ReplicatedEntry.bSkipWriteFastArrayItem значение true
973 Записывает в ReplicatedEntry.RepInt32 значение 1000U
974 Вызывает ServerObject->FastArray.Edit().AddLocal(ReplicatedEntry)
979 Объявляет — FTestFastArrayReplicationState_FastArrayItem ReplicatedEntry;
980 Записывает в ReplicatedEntry.RepInt32 значение 1U
981 Вызывает ServerObject->FastArray.Edit().Add(ReplicatedEntry)
986 Объявляет — FTestFastArrayReplicationState_FastArrayItem ReplicatedEntry;
987 Записывает в ReplicatedEntry.bSkipWriteFastArrayItem значение true
988 Записывает в ReplicatedEntry.RepInt32 значение 1000U
989 Вызывает ServerObject->FastArray.Edit().AddLocal(ReplicatedEntry)
994 Объявляет — FTestEnsureScope SuppressEnsureScope;
997 Вызывает Server->UpdateAndSend({Client})
1001 Вызывает UE_NET_ASSERT_EQ(ClientObject->FastArray.GetItemArray().Num(), 2)
1002 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
1003 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[2].RepInt32, ClientObject->FastArray.GetItemArray()[1].RepInt32)
1006 Вызывает ServerObject->FastArray.Edit().Remove(1)
1009 Вызывает ServerObject->FastArray.Edit().Remove(0)
1013 Объявляет — FTestEnsureScope SuppressEnsureScope;
1016 Вызывает Server->UpdateAndSend({Client})
1020 Вызывает UE_NET_ASSERT_EQ(ClientObject->FastArray.GetItemArray().Num(), 1)
1021 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
1024 Вызывает ServerObject->FastArray.Edit().Remove(1)
1028 Объявляет — FTestEnsureScope SuppressEnsureScope;
1031 Вызывает Server->UpdateAndSend({Client})
1035 Вызывает UE_NET_ASSERT_EQ(ClientObject->FastArray.GetItemArray().Num(), 1)
1036 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
1039 Вызывает ServerObject->FastArray.Edit().Remove(0)
1043 Объявляет — FTestEnsureScope SuppressEnsureScope;
1046 Вызывает Server->UpdateAndSend({Client})
1050 Вызывает UE_NET_ASSERT_EQ(ClientObject->FastArray.GetItemArray().Num(), 0)
```

<a id="sym-722700"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.cpp, строка 1053 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FReplicationSystemServerClientTestFixture,TestFastArrayWithNotReplicatedItems)
```

AST с фрагментами · строки 1053–1151

```
1055 Объявляет — IConsoleVariable* CVarToOverride = IConsoleManager::Get().FindConsoleVariable(TEXT("net.Iris.UseNativeFastArray"));
1056 Вызывает UE_NET_ASSERT_NE(CVarToOverride, nullptr)
1057 Вызывает UE_NET_ASSERT_TRUE(CVarToOverride->IsVariableBool())
1058 Объявляет — const bool bPrevUseNativeFastArray = CVarToOverride->GetBool();
1059 Операция — ON_SCOPE_EXIT { CVarToOverride->Set(bPrevUseNativeFastArray, ECVF_SetByCode); }
1065 Вызывает CVarToOverride->Set(false, ECVF_SetByCode)
1067 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ServerObject = Server->CreateObject<UTestFastArrayReplicationState_FastArray_TestClassFastArray>();
1070 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
1073 Вызывает Server->UpdateAndSend({Client})
1076 Объявляет — UTestFastArrayReplicationState_FastArray_TestClassFastArray* ClientObject = Cast<UTestFastArrayReplicationState_FastArray_TestClassFastArray>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
1079 Вызывает UE_NET_ASSERT_TRUE(ClientObject!= nullptr)
1083 Объявляет — FTestFastArrayReplicationState_FastArrayItem ReplicatedEntry;
1084 Записывает в ReplicatedEntry.RepInt32 значение 0U
1085 Вызывает ServerObject->FastArray.Edit().Add(ReplicatedEntry)
1090 Объявляет — FTestFastArrayReplicationState_FastArrayItem ReplicatedEntry;
1091 Записывает в ReplicatedEntry.bSkipWriteFastArrayItem значение true
1092 Записывает в ReplicatedEntry.RepInt32 значение 1000U
1093 Вызывает ServerObject->FastArray.Edit().AddLocal(ReplicatedEntry)
1098 Объявляет — FTestFastArrayReplicationState_FastArrayItem ReplicatedEntry;
1099 Записывает в ReplicatedEntry.RepInt32 значение 1U
1100 Вызывает ServerObject->FastArray.Edit().Add(ReplicatedEntry)
1105 Объявляет — FTestFastArrayReplicationState_FastArrayItem ReplicatedEntry;
1106 Записывает в ReplicatedEntry.bSkipWriteFastArrayItem значение true
1107 Записывает в ReplicatedEntry.RepInt32 значение 1000U
1108 Вызывает ServerObject->FastArray.Edit().AddLocal(ReplicatedEntry)
1112 Вызывает Server->UpdateAndSend({Client})
1115 Вызывает UE_NET_ASSERT_EQ(ClientObject->FastArray.GetItemArray().Num(), 2)
1116 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
1117 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[2].RepInt32, ClientObject->FastArray.GetItemArray()[1].RepInt32)
1120 Вызывает ServerObject->FastArray.Edit().Remove(1)
1123 Вызывает ServerObject->FastArray.Edit().Remove(0)
1126 Вызывает Server->UpdateAndSend({Client})
1129 Вызывает UE_NET_ASSERT_EQ(ClientObject->FastArray.GetItemArray().Num(), 1)
1130 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
1133 Вызывает ServerObject->FastArray.Edit().Remove(1)
1136 Вызывает Server->UpdateAndSend({Client})
1139 Вызывает UE_NET_ASSERT_EQ(ClientObject->FastArray.GetItemArray().Num(), 1)
1140 Вызывает UE_NET_ASSERT_EQ(ServerObject->FastArray.GetItemArray()[0].RepInt32, ClientObject->FastArray.GetItemArray()[0].RepInt32)
1143 Вызывает ServerObject->FastArray.Edit().Remove(0)
1146 Вызывает Server->UpdateAndSend({Client})
1149 Вызывает UE_NET_ASSERT_EQ(ClientObject->FastArray.GetItemArray().Num(), 0)
```

<a id="sym-722701"></a>

## FTestFastArrayReplicationState_FastArrayItem::PostReplicatedAdd

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 35 · prototype

```
void FTestFastArrayReplicationState_FastArrayItem::PostReplicatedAdd(const struct FTestFastArrayReplicationState_FastArraySerializer & InArraySerializer)
```

[Разбор связанной реализации](symbols-0723.md#sym-722681)

Комментарий исходника

```
Callbacks
```

<a id="sym-722702"></a>

## FTestFastArrayReplicationState_FastArrayItem::PostReplicatedChange

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 36 · prototype

```
void FTestFastArrayReplicationState_FastArrayItem::PostReplicatedChange(const struct FTestFastArrayReplicationState_FastArraySerializer & InArraySerializer)
```

[Разбор связанной реализации](symbols-0723.md#sym-722682)

<a id="sym-722703"></a>

## FTestFastArrayReplicationState_FastArrayItem::PreReplicatedRemove

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 37 · prototype

```
void FTestFastArrayReplicationState_FastArrayItem::PreReplicatedRemove(const struct FTestFastArrayReplicationState_FastArraySerializer & InArraySerializer)
```

[Разбор связанной реализации](symbols-0723.md#sym-722683)

<a id="sym-722704"></a>

## FTestFastArrayReplicationState_FastArraySerializer::FTestFastArrayReplicationState_FastArraySerializer

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 45 · function

```
FTestFastArrayReplicationState_FastArraySerializer::FTestFastArrayReplicationState_FastArraySerializer()
```

AST · строки 45–53

```
46 Инициализирует — : FIrisFastArraySerializer() , bHitReplicatedAdd(false) , bHitReplicatedChange(false) , bHitReplicatedRemove(false) , bHitPostReplicatedReceive(false) , bPostReplicatedReceiveWasHitWithUnresolvedReferences(false)
52 Пустое тело функции.
```

<a id="sym-722705"></a>

## FTestFastArrayReplicationState_FastArraySerializer::GetItemArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 57 · function

```
const ItemArrayType & FTestFastArrayReplicationState_FastArraySerializer::GetItemArray() const
```

Границы Ctags · строки 57–57

```
57 Возвращает Items
```

<a id="sym-722706"></a>

## FTestFastArrayReplicationState_FastArraySerializer::GetItemArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 58 · function

```
ItemArrayType & FTestFastArrayReplicationState_FastArraySerializer::GetItemArray()
```

Границы Ctags · строки 58–58

```
58 Возвращает Items
```

<a id="sym-722707"></a>

## FTestFastArrayReplicationState_FastArraySerializer::Edit

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 61 · function

```
FFastArrayEditor FTestFastArrayReplicationState_FastArraySerializer::Edit()
```

Возвращает результат FFastArrayEditor с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает FFastArrayEditor(*this)
```

<a id="sym-722708"></a>

## FTestFastArrayReplicationState_FastArraySerializer::ShouldWriteFastArrayItem

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 72 · function

```
bool FTestFastArrayReplicationState_FastArraySerializer::ShouldWriteFastArrayItem(const Type & Item,const bool bIsWritingOnClient) const
```

AST · строки 72–85

```
74 Если (Item.bSkipWriteFastArrayItem)
76   Возвращает false
79 Если (bIsWritingOnClient)
81   Возвращает Item.ReplicationID != INDEX_NONE
84 Возвращает true
```

<a id="sym-722709"></a>

## FTestFastArrayReplicationState_FastArraySerializer::PostReplicatedReceive

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 87 · function

```
void FTestFastArrayReplicationState_FastArraySerializer::PostReplicatedReceive(const FFastArraySerializer::FPostReplicatedReceiveParameters & Parameters)
```

AST с фрагментами · строки 87–93

```
89 Записывает в bHitPostReplicatedReceive значение 1U
90 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bPostReplicatedReceiveWasHitWithUnresolvedReferences = Parameters.bHasMoreUnmappedReferences;
92 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-722710"></a>

## FTestFastArrayReplicationState_FastArray::FTestFastArrayReplicationState_FastArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 109 · function

```
FTestFastArrayReplicationState_FastArray::FTestFastArrayReplicationState_FastArray()
```

AST · строки 109–111

```
109 Инициализирует — : FTestFastArrayReplicationState_FastArraySerializer()
110 Пустое тело функции.
```

<a id="sym-722711"></a>

## FTestFastArrayReplicationState_FastArray::NetDeltaSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 113 · function

```
bool FTestFastArrayReplicationState_FastArray::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms)
```

AST · строки 113–116

```
115 Возвращает FFastArraySerializer::FastArrayDeltaSerialize<FTestFastArrayReplicationState_FastArrayItem, FTestFastArrayReplicationState_FastArray>(Items, DeltaParms, *this)
```

<a id="sym-722712"></a>

## FTestFastArrayReplicationState_FastArray::PostReplicatedReceive

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 118 · function

```
void FTestFastArrayReplicationState_FastArray::PostReplicatedReceive(const FFastArraySerializer::FPostReplicatedReceiveParameters & Parameters)
```

AST · строки 118–122

```
120 Вызывает Super::PostReplicatedReceive(Parameters)
121 Записывает в bHitDerivedPostReplicatedReceive значение true
```

<a id="sym-722713"></a>

## FTestFastArrayReplicationState_FastArrayWithExtraProperty::FTestFastArrayReplicationState_FastArrayWithExtraProperty

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 139 · function

```
FTestFastArrayReplicationState_FastArrayWithExtraProperty::FTestFastArrayReplicationState_FastArrayWithExtraProperty()
```

AST · строки 139–142

```
140 Инициализирует — : FTestFastArrayReplicationState_FastArraySerializer()
141 Пустое тело функции.
```

<a id="sym-722714"></a>

## FTestFastArrayReplicationState_FastArrayWithExtraProperty::NetDeltaSerialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 147 · function

```
bool FTestFastArrayReplicationState_FastArrayWithExtraProperty::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms)
```

AST · строки 147–150

```
149 Возвращает FFastArraySerializer::FastArrayDeltaSerialize<FTestFastArrayReplicationState_FastArrayItem, FTestFastArrayReplicationState_FastArrayWithExtraProperty>(Items, DeltaParms, *this)
```

<a id="sym-722715"></a>

## FTestFastArrayReplicationState_FastArrayWithExtraProperty::CreateAndRegisterReplicationFragment

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 155 · prototype

```
UE::Net::FReplicationFragment * FTestFastArrayReplicationState_FastArrayWithExtraProperty::CreateAndRegisterReplicationFragment(UObject * Owner,const UE::Net::FReplicationStateDescriptor * Descriptor,UE::Net::FFragmentRegistrationContext & Context)
```

[Разбор связанной реализации](symbols-0723.md#sym-722678)

<a id="sym-722716"></a>

## UTestFastArrayReplicationState_FastArray_TestClassFastArray::UTestFastArrayReplicationState_FastArray_TestClassFastArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 172 · prototype

```
UTestFastArrayReplicationState_FastArray_TestClassFastArray::UTestFastArrayReplicationState_FastArray_TestClassFastArray()
```

[Разбор связанной реализации](symbols-0723.md#sym-722671)

<a id="sym-722717"></a>

## UTestFastArrayReplicationState_FastArray_TestClassFastArray::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 174 · prototype

```
void UTestFastArrayReplicationState_FastArray_TestClassFastArray::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Fragments,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-0723.md#sym-722673)

<a id="sym-722718"></a>

## UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty::UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 185 · prototype

```
UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty::UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty()
```

[Разбор связанной реализации](symbols-0723.md#sym-722674)

<a id="sym-722719"></a>

## UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestFastArrayReplicationState.h, строка 187 · prototype

```
void UTestFastArrayReplicationState_FastArray_TestClassFastArrayWithExtraProperty::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Fragments,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-0723.md#sym-722680)

<a id="sym-722720"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestGeneratedReplicationState.cpp, строка 68 · function

```
UE::Net::Private::UE_NET_TEST(FTestTypedReplicationState,ValidateDescriptor)
```

AST · строки 68–84

```
70 Вызывает UE_NET_EXPECT_TRUE(FIrisTestReplicationState::GetReplicationStateDescriptor() != nullptr)
72 Объявляет — const FReplicationStateDescriptor* Descriptor = FIrisTestReplicationState::GetReplicationStateDescriptor();
74 Вызывает UE_NET_ASSERT_EQ(4u, (uint32)Descriptor->MemberCount)
75 Вызывает UE_NET_ASSERT_EQ(0u, (uint32)Descriptor->TagCount)
76 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberTagDescriptors, nullptr)
77 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberProperties, nullptr)
78 Вызывает UE_NET_ASSERT_EQ(Align(40u + static_cast<uint32>(sizeof(FReplicationStateHeader)), 8U), Descriptor->ExternalSize)
79 Вызывает UE_NET_ASSERT_EQ(40u, Descriptor->InternalSize)
80 Вызывает UE_NET_ASSERT_EQ(8u, (uint32)Descriptor->ExternalAlignment)
81 Вызывает UE_NET_ASSERT_EQ(8u, (uint32)Descriptor->InternalAlignment)
82 Вызывает UE_NET_ASSERT_EQ(4u, (uint32)Descriptor->ChangeMaskBitCount)
83 Вызывает UE_NET_ASSERT_EQ(static_cast<uint32>(sizeof(FReplicationStateHeader)), Descriptor->ChangeMasksExternalOffset)
```

<a id="sym-722721"></a>

## UE::Net::Private::UE_NET_TEST

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestGeneratedReplicationState.cpp, строка 86 · function

```
UE::Net::Private::UE_NET_TEST(FTestTypedReplicationState,ValidateState)
```

AST · строки 86–130

```
88 Объявляет — FIrisTestReplicationState State;
90 Вызывает UE_NET_EXPECT_TRUE(State.GetReplicationStateDescriptor() != nullptr)
94 Объявляет — const UE::Net::FReplicationStateHeader& Header = UE::Net::Private::GetReplicationStateHeader(reinterpret_cast<uint8*>(&State), State.GetReplicationStateDescriptor());
96 Вызывает UE_NET_ASSERT_EQ(FReplicationStateHeaderAccessor::GetNetHandleId(Header), 0ULL)
97 Вызывает UE_NET_ASSERT_FALSE(FReplicationStateHeaderAccessor::GetIsInitStateDirty(Header))
98 Вызывает UE_NET_ASSERT_FALSE(FReplicationStateHeaderAccessor::GetIsStateDirty(Header))
101 Объявляет — const int32 ExpectedDefaultValue = 0;
102 Вызывает UE_NET_ASSERT_EQ(ExpectedDefaultValue, State.GetIntA())
103 Вызывает UE_NET_ASSERT_EQ(ExpectedDefaultValue, State.GetIntB())
104 Вызывает UE_NET_ASSERT_EQ(ExpectedDefaultValue, State.GetIntC())
106 Вызывает UE_NET_ASSERT_FALSE(State.IsIntADirty())
107 Вызывает UE_NET_ASSERT_FALSE(State.IsIntBDirty())
108 Вызывает UE_NET_ASSERT_FALSE(State.IsIntBDirty())
109 Вызывает UE_NET_ASSERT_FALSE(State.IsPosDirty())
111 Объявляет — const int32 ExpectedIntAValue = 3;
112 Вызывает State.SetIntA(ExpectedIntAValue)
114 Вызывает UE_NET_ASSERT_TRUE(State.IsIntADirty())
115 Вызывает UE_NET_ASSERT_FALSE(State.IsIntBDirty())
116 Вызывает UE_NET_ASSERT_FALSE(State.IsIntBDirty())
117 Вызывает UE_NET_ASSERT_FALSE(State.IsPosDirty())
119 Вызывает UE_NET_ASSERT_EQ(ExpectedIntAValue, State.GetIntA())
121 Объявляет — const FVector ExpectedPosValue(FVector::OneVector);
122 Вызывает State.SetPos(ExpectedPosValue)
124 Вызывает UE_NET_ASSERT_TRUE(State.IsIntADirty())
125 Вызывает UE_NET_ASSERT_FALSE(State.IsIntBDirty())
126 Вызывает UE_NET_ASSERT_FALSE(State.IsIntBDirty())
127 Вызывает UE_NET_ASSERT_TRUE(State.IsPosDirty())
129 Вызывает UE_NET_ASSERT_EQ(ExpectedPosValue, State.GetPos())
```

<a id="sym-722722"></a>

## FIrisTestReplicationState::IRIS_GENERATED_SECTION_FOR_FIrisTestReplicationState

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestGeneratedReplicationState.h, строка 48 · prototype

```
FIrisTestReplicationState::IRIS_GENERATED_SECTION_FOR_FIrisTestReplicationState()
```

[Одноимённые определения макроса](macros.md#macro-706)

<a id="sym-722723"></a>

## UTestPropertyReplicationState_TestClass::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 19 · function

```
void UTestPropertyReplicationState_TestClass::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 19–24

```
21 Вызывает DOREPLIFETIME(ThisClass, IntA)
22 Вызывает DOREPLIFETIME(ThisClass, IntB)
23 Вызывает DOREPLIFETIME(ThisClass, IntC)
```

<a id="sym-722724"></a>

## UTestPropertyReplicationState_TestClassWithRepNotify::OnRep_IntA

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 26 · function

```
void UTestPropertyReplicationState_TestClassWithRepNotify::OnRep_IntA(int32 OldInt)
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-722725"></a>

## UTestPropertyReplicationState_TestClassWithRepNotify::OnRep_IntB

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 30 · function

```
void UTestPropertyReplicationState_TestClassWithRepNotify::OnRep_IntB(int32 OldInt)
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-722726"></a>

## UTestPropertyReplicationState_TestClassWithRepNotify::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 34 · function

```
void UTestPropertyReplicationState_TestClassWithRepNotify::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 34–38

```
36 Вызывает DOREPLIFETIME_CONDITION_NOTIFY(ThisClass, IntA, COND_None, REPNOTIFY_Always)
37 Вызывает DOREPLIFETIME_CONDITION_NOTIFY(ThisClass, IntB, COND_None, REPNOTIFY_OnChanged)
```

<a id="sym-722727"></a>

## UTestPropertyReplicationState_TestClassWithInitAndCArrays::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 40 · function

```
void UTestPropertyReplicationState_TestClassWithInitAndCArrays::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 40–47

```
42 Вызывает DOREPLIFETIME_CONDITION(ThisClass, InitArrayOfFullyReplicatedStruct, COND_InitialOnly)
43 Вызывает DOREPLIFETIME_CONDITION(ThisClass, InitArrayOfNotFullyReplicatedStruct, COND_InitialOnly)
44 Вызывает DOREPLIFETIME_CONDITION(ThisClass, ArrayOfFullyReplicatedStruct, COND_None)
45 Вызывает DOREPLIFETIME_CONDITION(ThisClass, ArrayOfNotFullyReplicatedStruct, COND_None)
46 Вызывает DOREPLIFETIME(ThisClass, StructWithArrayOfNotFullyReplicatedStruct)
```

<a id="sym-722728"></a>

## UTestPropertyReplicationState_TestClassWithTArray::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 49 · function

```
void UTestPropertyReplicationState_TestClassWithTArray::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 49–53

```
51 Вызывает DOREPLIFETIME(ThisClass, ReferencedObjects)
52 Вызывает DOREPLIFETIME(ThisClass, ForceReplication)
```

<a id="sym-722729"></a>

## UTestPropertyReplicationState_TestClassWithTArray::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 55 · function

```
void UTestPropertyReplicationState_TestClassWithTArray::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

Передаёт управление UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject с аргументами this, Context, RegistrationFlags. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-722730"></a>

## UTestPropertyReplicationState_TestClassWithTArray::OnRep_ReferencedObjects

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 60 · function

```
void UTestPropertyReplicationState_TestClassWithTArray::OnRep_ReferencedObjects()
```

Выполняет присваивание bOnRepWasCalled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в bOnRepWasCalled значение true
```

<a id="sym-722731"></a>

## UTestPropertyReplicationState_NoRegisterFragments::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 65 · function

```
void UTestPropertyReplicationState_NoRegisterFragments::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление DOREPLIFETIME с аргументами ThisClass, IntA. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает DOREPLIFETIME(ThisClass, IntA)
```

<a id="sym-722732"></a>

## UE::Net::Private::FTestPropertyReplicationStateContext::InitDescriptorsFromClass

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 79 · function

```
void UE::Net::Private::FTestPropertyReplicationStateContext::InitDescriptorsFromClass(UClass * StaticClass)
```

AST · строки 79–86

```
81 Вызывает FReplicationStateDescriptorBuilder::CreateDescriptorsForClass(Descriptors, StaticClass)
83 Записывает в Descriptor значение Descriptors[0]
85 Вызывает UE_NET_ASSERT_NE(Descriptor, nullptr)
```

<a id="sym-722733"></a>

## UE::Net::Private::FTestPropertyReplicationStateContext::GenerateNetHandle

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 88 · function

```
FNetHandle UE::Net::Private::FTestPropertyReplicationStateContext::GenerateNetHandle()
```

AST · строки 88–93

```
90 Объявляет — UObject* Object = NewObject<UTestPropertyReplicationState_TestClass>();
91 Объявляет — FNetHandle NetHandle = FNetHandleManager::GetOrCreateNetHandle(Object);
92 Возвращает NetHandle
```

<a id="sym-722734"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 96 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,ConstructAndDestructPropertyReplicationStateBuffer)
```

AST · строки 96–105

```
98 Вызывает InitDescriptorsFromClass(UTestPropertyReplicationState_TestClass::StaticClass())
100 Объявляет — uint8 Buffer[1024];
102 Вызывает ConstructPropertyReplicationState(Buffer, Descriptors[0].GetReference())
104 Вызывает DestructPropertyReplicationState(Buffer, Descriptors[0].GetReference())
```

<a id="sym-722735"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 107 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,PropertyReplicationState_Construct)
```

AST · строки 107–120

```
109 Вызывает InitDescriptorsFromClass(UTestPropertyReplicationState_TestClass::StaticClass())
111 Объявляет — FPropertyReplicationState ReplicationState(Descriptor);
113 Вызывает UE_NET_ASSERT_TRUE(ReplicationState.IsValid())
116 Цикл — for (uint32 MemberIt = 0; MemberIt < ReplicationState.GetReplicationStateDescriptor()->MemberCount; ++MemberIt)
118   Вызывает UE_NET_ASSERT_FALSE(ReplicationState.IsDirty(MemberIt))
```

<a id="sym-722736"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 122 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,PropertyReplicationState_SetAndGetProperties)
```

AST · строки 122–143

```
124 Вызывает InitDescriptorsFromClass(UTestPropertyReplicationState_TestClass::StaticClass())
126 Объявляет — FPropertyReplicationState ReplicationState(Descriptor);
128 Вызывает UE_NET_ASSERT_TRUE(ReplicationState.IsValid())
130 Объявляет — const int IntCIndex = 2;
132 Объявляет — const int SrcValue = 3;
133 Объявляет — int DstValue = 0;
135 Вызывает UE_NET_ASSERT_NE(SrcValue, DstValue)
137 Вызывает UE_NET_ASSERT_FALSE(ReplicationState.IsDirty(IntCIndex))
138 Вызывает ReplicationState.SetPropertyValue(IntCIndex, &SrcValue)
139 Вызывает UE_NET_ASSERT_TRUE(ReplicationState.IsDirty(2))
140 Вызывает ReplicationState.GetPropertyValue(IntCIndex, &DstValue)
142 Вызывает UE_NET_ASSERT_EQ(SrcValue, DstValue)
```

<a id="sym-722737"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 154 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,PropertyReplicationState_PollPropertyReplicationState)
```

AST · строки 154–190

```
156 Объявляет — TStrongObjectPtr<UTestPropertyReplicationState_TestClass> SrcClassPtr(NewObject<UTestPropertyReplicationState_TestClass>());
157 Объявляет — UTestPropertyReplicationState_TestClass& SrcClass = *SrcClassPtr;
159 Вызывает InitDescriptorsFromClass(UTestPropertyReplicationState_TestClass::StaticClass())
161 Объявляет — FPropertyReplicationState ReplicationState(Descriptor);
164 Операция — enum { IntAIndex = 0, IntBIndex, IntCIndex, IntArrayIndex }
167 Вызывает ReplicationState.PollPropertyReplicationState(&SrcClass)
170 Вызывает UE_NET_TEST_VERIFY_MEMBER(SrcClass, ReplicationState, IntA, false)
171 Вызывает UE_NET_TEST_VERIFY_MEMBER(SrcClass, ReplicationState, IntB, false)
172 Вызывает UE_NET_TEST_VERIFY_MEMBER(SrcClass, ReplicationState, IntC, false)
175 Объявляет — const int ExpectedValueIntC = 3;
176 Записывает в SrcClass.IntC значение ExpectedValueIntC
179 Вызывает ReplicationState.PollPropertyReplicationState(&SrcClass)
182 Вызывает UE_NET_TEST_VERIFY_MEMBER(SrcClass, ReplicationState, IntA, false)
183 Вызывает UE_NET_TEST_VERIFY_MEMBER(SrcClass, ReplicationState, IntB, false)
184 Вызывает UE_NET_TEST_VERIFY_MEMBER(SrcClass, ReplicationState, IntC, true)
186 Объявляет — int TestValueIntC = 0;
187 Вызывает ReplicationState.GetPropertyValue(IntCIndex, &TestValueIntC)
189 Вызывает UE_NET_ASSERT_EQ(ExpectedValueIntC, TestValueIntC)
```

<a id="sym-722738"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 192 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,ConstructByInjectingExternalBuffer)
```

AST · строки 192–217

```
194 Вызывает InitDescriptorsFromClass(UTestPropertyReplicationState_TestClass::StaticClass())
196 Объявляет — uint8 Buffer[1024];
198 Вызывает ConstructPropertyReplicationState(Buffer, Descriptor)
201 Объявляет — FPropertyReplicationState ReplicationState(Descriptor, Buffer);
204 Объявляет — TStrongObjectPtr<UTestPropertyReplicationState_TestClass> SrcClassPtr(NewObject<UTestPropertyReplicationState_TestClass>());
205 Объявляет — UTestPropertyReplicationState_TestClass& SrcClass = *SrcClassPtr;
207 Операция — enum { IntAIndex = 0, IntBIndex, IntCIndex, IntArrayIndex }
209 Вызывает UE_NET_ASSERT_TRUE(ReplicationState.IsValid())
211 Вызывает UE_NET_TEST_VERIFY_MEMBER(SrcClass, ReplicationState, IntA, false)
212 Вызывает UE_NET_TEST_VERIFY_MEMBER(SrcClass, ReplicationState, IntB, false)
213 Вызывает UE_NET_TEST_VERIFY_MEMBER(SrcClass, ReplicationState, IntC, false)
216 Вызывает DestructPropertyReplicationState(Buffer, Descriptor)
```

<a id="sym-722739"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 220 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,PropertyReplicationState_CopyConstruct)
```

AST · строки 220–247

```
222 Вызывает InitDescriptorsFromClass(UTestPropertyReplicationState_TestClass::StaticClass())
224 Объявляет — FPropertyReplicationState ReplicationState(Descriptor);
226 Вызывает UE_NET_ASSERT_TRUE(ReplicationState.IsValid())
229 Объявляет — const int IntCIndex = 2;
230 Объявляет — const int8 SrcValue = 3;
232 Вызывает ReplicationState.SetPropertyValue(IntCIndex, &SrcValue)
235 Объявляет — FPropertyReplicationState CopyConstructedState(ReplicationState);
238 Вызывает UE_NET_ASSERT_FALSE(CopyConstructedState.IsDirty(0))
239 Вызывает UE_NET_ASSERT_FALSE(CopyConstructedState.IsDirty(1))
240 Вызывает UE_NET_ASSERT_TRUE(CopyConstructedState.IsDirty(IntCIndex))
243 Объявляет — int8 CopiedValue = 0;
244 Вызывает CopyConstructedState.GetPropertyValue(IntCIndex, &CopiedValue)
246 Вызывает UE_NET_ASSERT_EQ(CopiedValue, SrcValue)
```

<a id="sym-722740"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 249 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,PropertyReplicationState_AssignToBoundStateDoesNotOverwriteInternals)
```

AST · строки 249–283

```
251 Вызывает InitDescriptorsFromClass(UTestPropertyReplicationState_TestClass::StaticClass())
254 Объявляет — FPropertyReplicationState BoundState(Descriptor);
257 Вызывает BoundState.MarkDirty(0)
258 Вызывает BoundState.MarkDirty(1)
261 Объявляет — const FNetHandle NetHandle = GenerateNetHandle();
262 Вызывает FReplicationStateHeaderAccessor::SetNetHandleId(GetReplicationStateHeader(BoundState.GetStateBuffer(), Descriptor), NetHandle)
265 Объявляет — FPropertyReplicationState OtherState(Descriptor);
268 Объявляет — const int IntCIndex = 2;
269 Объявляет — const int8 SrcValue = 3;
271 Вызывает OtherState.SetPropertyValue(IntCIndex, &SrcValue)
274 Записывает в BoundState значение OtherState
277 Вызывает UE_NET_ASSERT_EQ(Private::FReplicationStateHeaderAccessor::GetNetHandleId(GetReplicationStateHeader(BoundState.GetStateBuffer(), Descriptor)), NetHandle.GetId())
280 Вызывает UE_NET_ASSERT_TRUE(BoundState.IsDirty(0))
281 Вызывает UE_NET_ASSERT_TRUE(BoundState.IsDirty(1))
282 Вызывает UE_NET_ASSERT_TRUE(BoundState.IsDirty(2))
```

<a id="sym-722741"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 285 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,PropertyReplicationState_CopyFromBoundStateDoesNotIncludeInternals)
```

AST · строки 285–326

```
287 Вызывает InitDescriptorsFromClass(UTestPropertyReplicationState_TestClass::StaticClass())
290 Объявляет — FPropertyReplicationState BoundState(Descriptor);
293 Вызывает BoundState.MarkDirty(0)
294 Вызывает BoundState.MarkDirty(1)
297 Объявляет — const FNetHandle NetHandle = GenerateNetHandle();
298 Вызывает FReplicationStateHeaderAccessor::SetNetHandleId(GetReplicationStateHeader(BoundState.GetStateBuffer(), Descriptor), NetHandle)
301 Объявляет — FPropertyReplicationState OtherState(Descriptor);
304 Объявляет — const int IntCIndex = 2;
305 Объявляет — const int8 SrcValue = 3;
307 Вызывает OtherState.SetPropertyValue(IntCIndex, &SrcValue)
310 Записывает в OtherState значение BoundState
313 Вызывает UE_NET_ASSERT_EQ(FReplicationStateHeaderAccessor::GetNetHandleId(GetReplicationStateHeader(OtherState.GetStateBuffer(), Descriptor)), 0ULL)
316 Вызывает UE_NET_ASSERT_TRUE(OtherState.IsDirty(0))
317 Вызывает UE_NET_ASSERT_TRUE(OtherState.IsDirty(1))
318 Вызывает UE_NET_ASSERT_FALSE(OtherState.IsDirty(2))
321 Объявляет — const int8 ExpectedValue = 0;
322 Объявляет — int8 CopiedValue = 0;
323 Вызывает OtherState.GetPropertyValue(IntCIndex, &CopiedValue)
325 Вызывает UE_NET_ASSERT_EQ(ExpectedValue, CopiedValue)
```

<a id="sym-722742"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 329 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,PropertyReplicationState_Set)
```

AST · строки 329–355

```
331 Вызывает InitDescriptorsFromClass(UTestPropertyReplicationState_TestClass::StaticClass())
333 Объявляет — FPropertyReplicationState ReplicationState(Descriptor);
334 Объявляет — FPropertyReplicationState ReplicationStateB(Descriptor);
337 Объявляет — const int IntCIndex = 2;
338 Объявляет — const int8 SrcValue = 3;
340 Вызывает ReplicationState.SetPropertyValue(IntCIndex, &SrcValue)
343 Вызывает ReplicationStateB.Set(ReplicationState)
346 Вызывает UE_NET_ASSERT_FALSE(ReplicationStateB.IsDirty(0))
347 Вызывает UE_NET_ASSERT_FALSE(ReplicationStateB.IsDirty(1))
348 Вызывает UE_NET_ASSERT_TRUE(ReplicationStateB.IsDirty(IntCIndex))
351 Объявляет — int8 CopiedValue = 0;
352 Вызывает ReplicationStateB.GetPropertyValue(IntCIndex, &CopiedValue)
354 Вызывает UE_NET_ASSERT_EQ(CopiedValue, SrcValue)
```

<a id="sym-722743"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 357 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,PropertyReplicationState_RepNotify)
```

AST · строки 357–367

```
359 Вызывает InitDescriptorsFromClass(UTestPropertyReplicationState_TestClassWithRepNotify::StaticClass())
361 Вызывает UE_NET_ASSERT_TRUE(EnumHasAllFlags(Descriptor->Traits, EReplicationStateTraits::HasRepNotifies | EReplicationStateTraits::KeepPreviousState))
362 Вызывает UE_NET_ASSERT_TRUE(EnumHasAllFlags(Descriptor->MemberTraitsDescriptors[0].Traits, EReplicationStateMemberTraits::HasRepNotifyAlways))
363 Вызывает UE_NET_ASSERT_NE(Descriptor->MemberPropertyDescriptors[0].RepNotifyFunction, nullptr)
365 Вызывает UE_NET_ASSERT_FALSE(EnumHasAllFlags(Descriptor->MemberTraitsDescriptors[1].Traits, EReplicationStateMemberTraits::HasRepNotifyAlways))
366 Вызывает UE_NET_ASSERT_NE(Descriptor->MemberPropertyDescriptors[1].RepNotifyFunction, nullptr)
```

<a id="sym-722744"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 369 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,PropertyReplicationState_SetInitArray)
```

AST · строки 369–395

```
371 Вызывает InitDescriptorsFromClass(UTestPropertyReplicationState_TestClassWithInitAndCArrays::StaticClass())
373 Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::InitOnly))
375 Объявляет — FPropertyReplicationState ReplicationState(Descriptor);
376 Объявляет — FPropertyReplicationState ReplicationStateB(Descriptor);
379 Объявляет — constexpr SIZE_T FullyReplicatedArrayElementIndex = 1;
380 Объявляет — FTestPropertyReplicationState_FullyReplicatedStruct FullyReplicatedArrayElementValue = {};
381 Записывает в FullyReplicatedArrayElementValue.IntB значение 1
382 Вызывает ReplicationState.SetPropertyValue(FullyReplicatedArrayElementIndex, &FullyReplicatedArrayElementValue)
384 Объявляет — constexpr SIZE_T NotFullyReplicatedArrayElementIndex = 4;
385 Объявляет — FTestPropertyReplicationState_NotFullyReplicatedStruct NotFullyReplicatedArrayElementValue = {};
386 Записывает в NotFullyReplicatedArrayElementValue.IntC значение 1
387 Вызывает ReplicationState.SetPropertyValue(NotFullyReplicatedArrayElementIndex, &NotFullyReplicatedArrayElementValue)
389 Вызывает ReplicationStateB.Set(ReplicationState)
390 Цикл — for (uint32 MemberIt = 0, MemberEndIt = Descriptor->MemberCount; MemberIt != MemberEndIt; ++MemberIt)
393   Вызывает UE_NET_ASSERT_TRUE_MSG(ReplicationStateB.IsDirty(MemberIt), "Member '" << Descriptor->MemberProperties[MemberIt]->GetName() << "' index " << MemberIt)
```

<a id="sym-722745"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 397 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,PropertyReplicationState_SetDifferentValueInArray)
```

AST · строки 397–432

```
399 Вызывает InitDescriptorsFromClass(UTestPropertyReplicationState_TestClassWithInitAndCArrays::StaticClass())
401 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 2)
403 Записывает в Descriptor значение Descriptors[1]
404 Вызывает UE_NET_ASSERT_FALSE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::InitOnly))
406 Объявляет — FPropertyReplicationState ReplicationState(Descriptor);
407 Объявляет — FPropertyReplicationState ReplicationStateB(Descriptor);
410 Объявляет — constexpr SIZE_T FullyReplicatedArrayElementIndex = 1;
411 Объявляет — FTestPropertyReplicationState_FullyReplicatedStruct FullyReplicatedArrayElementValue = {};
412 Записывает в FullyReplicatedArrayElementValue.IntB значение 1
413 Вызывает ReplicationState.SetPropertyValue(FullyReplicatedArrayElementIndex, &FullyReplicatedArrayElementValue)
415 Объявляет — constexpr SIZE_T NotFullyReplicatedArrayElementIndex = 4;
416 Объявляет — FTestPropertyReplicationState_NotFullyReplicatedStruct NotFullyReplicatedArrayElementValue = {};
417 Записывает в NotFullyReplicatedArrayElementValue.IntC значение 1
418 Вызывает ReplicationState.SetPropertyValue(NotFullyReplicatedArrayElementIndex, &NotFullyReplicatedArrayElementValue)
420 Вызывает ReplicationStateB.Set(ReplicationState)
421 Цикл — for (uint32 MemberIt = 0, MemberEndIt = Descriptor->MemberCount; MemberIt != MemberEndIt; ++MemberIt)
423   Если (MemberIt == FullyReplicatedArrayElementIndex || (MemberIt == NotFullyReplicatedArrayElementIndex))
425     Вызывает UE_NET_ASSERT_TRUE_MSG(ReplicationStateB.IsDirty(MemberIt), "Member '" << Descriptor->MemberProperties[MemberIt]->GetName() << "' index " << MemberIt)
427   Иначе
429     Вызывает UE_NET_ASSERT_FALSE_MSG(ReplicationStateB.IsDirty(MemberIt), "Member '" << Descriptor->MemberProperties[MemberIt]->GetName() << "' index " << MemberIt)
```

<a id="sym-722746"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 434 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,PropertyReplicationState_SetSameValueInArray)
```

AST · строки 434–462

```
436 Вызывает InitDescriptorsFromClass(UTestPropertyReplicationState_TestClassWithInitAndCArrays::StaticClass())
438 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 2)
440 Записывает в Descriptor значение Descriptors[1]
441 Вызывает UE_NET_ASSERT_FALSE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::InitOnly))
443 Объявляет — FPropertyReplicationState ReplicationState(Descriptor);
444 Объявляет — FPropertyReplicationState ReplicationStateB(Descriptor);
447 Объявляет — constexpr SIZE_T FullyReplicatedArrayElementIndex = 1;
448 Объявляет — FTestPropertyReplicationState_FullyReplicatedStruct FullyReplicatedArrayElementValue;
449 Вызывает ReplicationState.GetPropertyValue(FullyReplicatedArrayElementIndex, &FullyReplicatedArrayElementValue)
450 Вызывает ReplicationState.SetPropertyValue(FullyReplicatedArrayElementIndex, &FullyReplicatedArrayElementValue)
452 Объявляет — constexpr SIZE_T NotFullyReplicatedArrayElementIndex = 4;
453 Объявляет — FTestPropertyReplicationState_NotFullyReplicatedStruct NotFullyReplicatedArrayElementValue;
454 Вызывает ReplicationState.GetPropertyValue(NotFullyReplicatedArrayElementIndex, &NotFullyReplicatedArrayElementValue)
455 Вызывает ReplicationState.SetPropertyValue(NotFullyReplicatedArrayElementIndex, &NotFullyReplicatedArrayElementValue)
457 Вызывает ReplicationStateB.Set(ReplicationState)
458 Цикл — for (uint32 MemberIt = 0, MemberEndIt = Descriptor->MemberCount; MemberIt != MemberEndIt; ++MemberIt)
460   Вызывает UE_NET_ASSERT_FALSE_MSG(ReplicationStateB.IsDirty(MemberIt), "Member '" << Descriptor->MemberProperties[MemberIt]->GetName() << "' index " << MemberIt)
```

<a id="sym-722747"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 464 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,PropertyReplicationState_SetValueInArrayComplex)
```

AST · строки 464–505

```
466 Вызывает InitDescriptorsFromClass(UTestPropertyReplicationState_TestClassWithInitAndCArrays::StaticClass())
468 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 2)
470 Записывает в Descriptor значение Descriptors[1]
471 Вызывает UE_NET_ASSERT_FALSE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::InitOnly))
473 Объявляет — FPropertyReplicationState ReplicationState(Descriptor);
474 Объявляет — FPropertyReplicationState ReplicationStateB(Descriptor);
477 Объявляет — constexpr SIZE_T FullyReplicatedArrayElementIndex = 1;
478 Объявляет — FTestPropertyReplicationState_FullyReplicatedStruct FullyReplicatedArrayElementValue0 = {};
479 Записывает в FullyReplicatedArrayElementValue0.IntB значение 1
480 Объявляет — FTestPropertyReplicationState_FullyReplicatedStruct FullyReplicatedArrayElementValue1;
481 Вызывает ReplicationState.SetPropertyValue(FullyReplicatedArrayElementIndex, &FullyReplicatedArrayElementValue0)
482 Вызывает ReplicationState.GetPropertyValue(FullyReplicatedArrayElementIndex + 1, &FullyReplicatedArrayElementValue1)
483 Вызывает ReplicationState.SetPropertyValue(FullyReplicatedArrayElementIndex + 1, &FullyReplicatedArrayElementValue1)
485 Объявляет — constexpr SIZE_T NotFullyReplicatedArrayElementIndex = 4;
486 Объявляет — FTestPropertyReplicationState_NotFullyReplicatedStruct NotFullyReplicatedArrayElementValue0 = {};
487 Записывает в NotFullyReplicatedArrayElementValue0.IntC значение 1
488 Объявляет — FTestPropertyReplicationState_NotFullyReplicatedStruct NotFullyReplicatedArrayElementValue1;
489 Вызывает ReplicationState.SetPropertyValue(NotFullyReplicatedArrayElementIndex, &NotFullyReplicatedArrayElementValue0)
490 Вызывает ReplicationState.GetPropertyValue(NotFullyReplicatedArrayElementIndex, &NotFullyReplicatedArrayElementValue1)
491 Вызывает ReplicationState.SetPropertyValue(NotFullyReplicatedArrayElementIndex, &NotFullyReplicatedArrayElementValue1)
493 Вызывает ReplicationStateB.Set(ReplicationState)
494 Цикл — for (uint32 MemberIt = 0, MemberEndIt = Descriptor->MemberCount; MemberIt != MemberEndIt; ++MemberIt)
496   Если (MemberIt == FullyReplicatedArrayElementIndex || (MemberIt == NotFullyReplicatedArrayElementIndex))
498     Вызывает UE_NET_ASSERT_TRUE_MSG(ReplicationStateB.IsDirty(MemberIt), "Member '" << Descriptor->MemberProperties[MemberIt]->GetName() << "' index " << MemberIt)
500   Иначе
502     Вызывает UE_NET_ASSERT_FALSE_MSG(ReplicationStateB.IsDirty(MemberIt), "Member '" << Descriptor->MemberProperties[MemberIt]->GetName() << "' index " << MemberIt)
```

<a id="sym-722748"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 508 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,TestArrayOnRepWithUnresolvedReferences)
```

AST с фрагментами · строки 508–629

```
510 Объявляет — IConsoleVariable* CVarbApplyPreviouslyReceivedState = IConsoleManager::Get().FindConsoleVariable(TEXT("net.Iris.DispatchUnresolvedPreviouslyReceivedChanges"), false);
511 Вызывает UE_NET_ASSERT_NE(CVarbApplyPreviouslyReceivedState, nullptr)
512 Вызывает UE_NET_ASSERT_TRUE(CVarbApplyPreviouslyReceivedState->IsVariableBool())
514 Объявляет — const bool bOldApplyPreviouslyReceivedState = CVarbApplyPreviouslyReceivedState->GetBool();
515 Операция — ON_SCOPE_EXIT { CVarbApplyPreviouslyReceivedState->Set(bOldApplyPreviouslyReceivedState, ECVF_SetByCode); }
517 Перебор — for (const bool bApplyPreviouslyReceivedState : {false, true})
519   Вызывает CVarbApplyPreviouslyReceivedState->Set(bApplyPreviouslyReceivedState, ECVF_SetByCode)
522   Объявляет — FReplicationSystemTestClient* Client = CreateClient();
525   Объявляет — UTestPropertyReplicationState_TestClassWithTArray* ServerObject = Server->CreateObject<UTestPropertyReplicationState_TestClassWithTArray>();
528   Объявляет — UReplicatedTestObject* ServerReferencedObjectA = Server->CreateObject(UTestReplicatedIrisObject::FComponents{});
529   Объявляет — UReplicatedTestObject* ServerReferencedObjectB = Server->CreateObject(UTestReplicatedIrisObject::FComponents{});
530   Объявляет — UReplicatedTestObject* ServerReferencedObjectC = Server->CreateObject(UTestReplicatedIrisObject::FComponents{});
531   Объявляет — UReplicatedTestObject* ServerReferencedObjectD = Server->CreateObject(UTestReplicatedIrisObject::FComponents{});
534   Объявляет — FNetObjectGroupHandle NotReplicatedGroupHandle = Server->GetReplicationSystem()->GetNotReplicatedNetObjectGroup();
535   Вызывает Server->ReplicationSystem->AddToGroup(NotReplicatedGroupHandle, ServerReferencedObjectC->NetRefHandle)
536   Вызывает Server->ReplicationSystem->AddToGroup(NotReplicatedGroupHandle, ServerReferencedObjectD->NetRefHandle)
538   Объявляет — UTestPropertyReplicationState_TestClassWithTArray* ClientObject = nullptr;
542   Вызывает ServerObject->ReferencedObjects.Add(ServerReferencedObjectA)
545   Вызывает Server->UpdateAndSend({ Client })
547   Записывает в ClientObject значение Cast<UTestPropertyReplicationState_TestClassWithTArray>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle))
548   Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
549   Вызывает UE_NET_ASSERT_FALSE(ClientObject->ReferencedObjects.IsEmpty())
550   Вызывает UE_NET_ASSERT_NE(ClientObject->ReferencedObjects[0].Get(), nullptr)
556   Вызывает ServerObject->ReferencedObjects.Add(ServerReferencedObjectC)
557   Вызывает ServerObject->ReferencedObjects.Add(ServerReferencedObjectD)
560   Вызывает Server->UpdateAndSend({ Client })
562   Записывает в ClientObject значение Cast<UTestPropertyReplicationState_TestClassWithTArray>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle))
563   Вызывает UE_NET_ASSERT_EQ(ClientObject->ReferencedObjects.Num(), 3)
564   Вызывает UE_NET_ASSERT_EQ(ClientObject->ReferencedObjects[0].Get(), Client->GetReplicationBridge()->GetReplicatedObject(ServerReferencedObjectA->NetRefHandle))
565   Вызывает UE_NET_ASSERT_EQ(ClientObject->ReferencedObjects[1].Get(), nullptr)
566   Вызывает UE_NET_ASSERT_EQ(ClientObject->ReferencedObjects[2].Get(), nullptr)
571   Операция — ++ServerObject->ForceReplication
572   Записывает в ClientObject->bOnRepWasCalled значение false
573   Записывает в ClientObject->ReferencedObjects[0] значение nullptr
576   Вызывает Server->UpdateAndSend({ Client })
578   Вызывает UE_NET_ASSERT_EQ(ClientObject->bOnRepWasCalled, bApplyPreviouslyReceivedState)
583   Вызывает Server->ReplicationSystem->RemoveFromGroup(NotReplicatedGroupHandle, ServerReferencedObjectC->NetRefHandle)
585   Записывает в ClientObject->bOnRepWasCalled значение false
587   Вызывает Server->UpdateAndSend({ Client })
589   Вызывает UE_NET_ASSERT_TRUE(ClientObject->bOnRepWasCalled)
590   Вызывает UE_NET_ASSERT_EQ(ClientObject->ReferencedObjects[1].Get(), Client->GetReplicationBridge()->GetReplicatedObject(ServerReferencedObjectC->NetRefHandle))
595   Вызывает Server->ReplicationSystem->RemoveFromGroup(NotReplicatedGroupHandle, ServerReferencedObjectD->NetRefHandle)
597   Записывает в ClientObject->bOnRepWasCalled значение false
599   Вызывает Server->UpdateAndSend({ Client })
601   Вызывает UE_NET_ASSERT_TRUE(ClientObject->bOnRepWasCalled)
602   Вызывает UE_NET_ASSERT_EQ(ClientObject->ReferencedObjects[2].Get(), Client->GetReplicationBridge()->GetReplicatedObject(ServerReferencedObjectD->NetRefHandle))
607   Вызывает ServerObject->ReferencedObjects.SetNum(1)
609   Записывает в ClientObject->bOnRepWasCalled значение false
611   Вызывает Server->UpdateAndSend({ Client })
613   Вызывает UE_NET_ASSERT_TRUE(ClientObject->bOnRepWasCalled)
618   Операция — ++ServerObject->ForceReplication
620   Записывает в ClientObject->bOnRepWasCalled значение false
621   Записывает в ClientObject->ReferencedObjects[0] значение nullptr
624   Вызывает Server->UpdateAndSend({ Client })
626   Вызывает UE_NET_ASSERT_FALSE(ClientObject->bOnRepWasCalled)
```

<a id="sym-722749"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.cpp, строка 632 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestPropertyReplicationStateContext,TestClassDefaultRegisterFragments)
```

AST · строки 632–658

```
634 Объявляет — using namespace UE::Net;
637 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
640 Объявляет — UTestPropertyReplicationState_NoRegisterFragments* ServerObject = Server->CreateObject<UTestPropertyReplicationState_NoRegisterFragments>();
643 Вызывает Server->UpdateAndSend({ Client })
646 Объявляет — const FNetRefHandle ServerHandle = Server->GetReplicationBridge()->GetReplicatedRefHandle(ServerObject);
647 Объявляет — UTestPropertyReplicationState_NoRegisterFragments* ClientObject = Cast<UTestPropertyReplicationState_NoRegisterFragments>(Client->GetReplicationBridge()->GetReplicatedObject(ServerHandle));
648 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
651 Записывает в ServerObject->IntA значение 0xAA
654 Вызывает Server->UpdateAndSend({ Client })
657 Вызывает UE_NET_ASSERT_EQ(ClientObject->IntA, 0xAA)
```

<a id="sym-722750"></a>

## UTestPropertyReplicationState_TestClass::UTestPropertyReplicationState_TestClass

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.h, строка 16 · function

```
UTestPropertyReplicationState_TestClass::UTestPropertyReplicationState_TestClass()
```

AST · строки 16–16

```
16 Инициализирует — : UObject()
16 Пустое тело функции.
```

<a id="sym-722751"></a>

## UTestPropertyReplicationState_TestClassWithRepNotify::UTestPropertyReplicationState_TestClassWithRepNotify

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.h, строка 33 · function

```
UTestPropertyReplicationState_TestClassWithRepNotify::UTestPropertyReplicationState_TestClassWithRepNotify()
```

AST · строки 33–33

```
33 Инициализирует — : UObject()
33 Пустое тело функции.
```

<a id="sym-722752"></a>

## UTestPropertyReplicationState_TestClassWithRepNotify::OnRep_IntA

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.h, строка 36 · prototype

```
void UTestPropertyReplicationState_TestClassWithRepNotify::OnRep_IntA(int32 OldInt)
```

[Разбор связанной реализации](symbols-0723.md#sym-722724)

<a id="sym-722753"></a>

## UTestPropertyReplicationState_TestClassWithRepNotify::OnRep_IntB

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.h, строка 39 · prototype

```
void UTestPropertyReplicationState_TestClassWithRepNotify::OnRep_IntB(int32 OldInt)
```

[Разбор связанной реализации](symbols-0723.md#sym-722725)

<a id="sym-722754"></a>

## FTestPropertyReplicationState_FullyReplicatedStruct::operator ==

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.h, строка 60 · function

```
bool FTestPropertyReplicationState_FullyReplicatedStruct::operator ==(const FTestPropertyReplicationState_FullyReplicatedStruct & Other) const
```

AST · строки 60–63

```
62 Возвращает (IntA == Other.IntA) & (IntB == Other.IntB)
```

<a id="sym-722755"></a>

## UTestPropertyReplicationState_TestClassWithInitAndCArrays::UTestPropertyReplicationState_TestClassWithInitAndCArrays

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.h, строка 106 · function

```
UTestPropertyReplicationState_TestClassWithInitAndCArrays::UTestPropertyReplicationState_TestClassWithInitAndCArrays()
```

AST · строки 106–106

```
106 Инициализирует — : UObject()
106 Пустое тело функции.
```

<a id="sym-722756"></a>

## UTestPropertyReplicationState_TestClassWithTArray::UTestPropertyReplicationState_TestClassWithTArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.h, строка 130 · function

```
UTestPropertyReplicationState_TestClassWithTArray::UTestPropertyReplicationState_TestClassWithTArray()
```

AST · строки 130–130

```
130 Инициализирует — : UReplicatedTestObject()
130 Пустое тело функции.
```

<a id="sym-722757"></a>

## UTestPropertyReplicationState_TestClassWithTArray::RegisterReplicationFragments

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.h, строка 141 · prototype

```
void UTestPropertyReplicationState_TestClassWithTArray::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-0723.md#sym-722729)

<a id="sym-722758"></a>

## UTestPropertyReplicationState_TestClassWithTArray::OnRep_ReferencedObjects

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestPropertyReplicationState.h, строка 144 · prototype

```
void UTestPropertyReplicationState_TestClassWithTArray::OnRep_ReferencedObjects()
```

[Разбор связанной реализации](symbols-0723.md#sym-722730)

<a id="sym-722759"></a>

## UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::FTestReplicationStateDescriptorBuilderFixture

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 23 · function

```
UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::FTestReplicationStateDescriptorBuilderFixture()
```

AST · строки 23–23

```
23 Инициализирует — : Descriptor(nullptr)
23 Пустое тело функции.
```

<a id="sym-722760"></a>

## UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::TearDown

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 26 · function

```
void UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::TearDown()
```

AST · строки 26–30

```
28 Записывает в Descriptor значение nullptr
29 Вызывает Descriptors.Reset()
```

<a id="sym-722761"></a>

## UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::InitDescriptorsFromClass

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 32 · function

```
void UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::InitDescriptorsFromClass(UClass * StaticClass,bool IncludeSuper=true)
```

AST · строки 32–40

```
34 Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
35 Записывает в Params.IncludeSuper значение IncludeSuper ? 1 : 0
37 Вызывает FReplicationStateDescriptorBuilder::CreateDescriptorsForClass(Descriptors, StaticClass, Params)
39 Записывает в Descriptor значение (Descriptors.Num() > 0 ? Descriptors[0] : nullptr)
```

<a id="sym-722762"></a>

## UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::InitDescriptorFromStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 42 · function

```
void UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::InitDescriptorFromStruct(UStruct * StaticStruct)
```

AST · строки 42–51

```
44 Объявляет — TRefCountPtr<const FReplicationStateDescriptor> StructDescriptor = FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(StaticStruct);
45 Если (StructDescriptor.IsValid())
47   Вызывает Descriptors.Add(StructDescriptor)
49   Записывает в Descriptor значение StructDescriptor
```

<a id="sym-722763"></a>

## UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::InitDescriptorFromFunction

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 53 · function

```
void UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::InitDescriptorFromFunction(const UFunction * Function)
```

AST · строки 53–61

```
55 Объявляет — TRefCountPtr<const FReplicationStateDescriptor> FunctionDescriptor = FReplicationStateDescriptorBuilder::CreateDescriptorForFunction(Function);
56 Если (FunctionDescriptor.IsValid())
58   Вызывает Descriptors.Add(FunctionDescriptor)
59   Записывает в Descriptor значение FunctionDescriptor
```

<a id="sym-722764"></a>

## UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::GetDescriptorWithTraits

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 63 · function

```
const FReplicationStateDescriptor * UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::GetDescriptorWithTraits(EReplicationStateTraits Traits) const
```

AST · строки 63–74

```
65 Перебор — for (const TRefCountPtr<const FReplicationStateDescriptor>& Desc : Descriptors)
67   Если (EnumHasAllFlags(Desc->Traits, Traits))
69     Возвращает Desc.GetReference()
73 Возвращает nullptr
```

<a id="sym-722765"></a>

## UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::ValidateMemberDescriptors

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 76 · function

```
void UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::ValidateMemberDescriptors(const FReplicationStateDescriptor * Expected,const FReplicationStateDescriptor * Value)
```

AST · строки 76–85

```
78 Вызывает UE_NET_ASSERT_EQ(Expected->MemberCount, Value->MemberCount)
80 Цикл — for (uint32 It = 0; It < Value->MemberCount; ++It)
82   Вызывает UE_NET_ASSERT_EQ(Expected->MemberDescriptors[It].ExternalMemberOffset, Value->MemberDescriptors[It].ExternalMemberOffset)
83   Вызывает UE_NET_ASSERT_EQ(Expected->MemberDescriptors[It].InternalMemberOffset, Value->MemberDescriptors[It].InternalMemberOffset)
```

<a id="sym-722766"></a>

## UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::ValidateMemberSerializerDescriptors

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 87 · function

```
void UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::ValidateMemberSerializerDescriptors(const FReplicationStateDescriptor * Expected,const FReplicationStateDescriptor * Value)
```

AST · строки 87–96

```
89 Вызывает UE_NET_ASSERT_EQ(Expected->MemberCount, Value->MemberCount)
91 Цикл — for (uint32 It = 0; It < Value->MemberCount; ++It)
93   Вызывает UE_NET_ASSERT_EQ(Expected->MemberSerializerDescriptors[It].Serializer, Value->MemberSerializerDescriptors[It].Serializer)
```

<a id="sym-722767"></a>

## UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::ValidateMemberChangeMaskDescriptors

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 98 · function

```
void UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::ValidateMemberChangeMaskDescriptors(const FReplicationStateDescriptor * Expected,const FReplicationStateDescriptor * Value)
```

AST · строки 98–116

```
100 Вызывает UE_NET_ASSERT_EQ(Expected->MemberCount, Value->MemberCount)
101 Вызывает UE_NET_ASSERT_EQ(Expected->ChangeMaskBitCount, Value->ChangeMaskBitCount)
102 Вызывает UE_NET_ASSERT_EQ(Expected->ChangeMasksExternalOffset, Value->ChangeMasksExternalOffset)
104 Если (Expected->MemberChangeMaskDescriptors)
106   Цикл — for (uint32 It = 0; It < Value->MemberCount; ++It)
108     Вызывает UE_NET_ASSERT_EQ(Expected->MemberChangeMaskDescriptors[It].BitCount, Value->MemberChangeMaskDescriptors[It].BitCount)
109     Вызывает UE_NET_ASSERT_EQ(Expected->MemberChangeMaskDescriptors[It].BitOffset, Value->MemberChangeMaskDescriptors[It].BitOffset)
112 Иначе
114   Вызывает UE_NET_ASSERT_TRUE(Value->MemberChangeMaskDescriptors == nullptr)
```

<a id="sym-722768"></a>

## UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::ValidateReplicationStateDescriptor

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 118 · function

```
void UE::Net::Private::FTestReplicationStateDescriptorBuilderFixture::ValidateReplicationStateDescriptor(const FReplicationStateDescriptor * Expected,const FReplicationStateDescriptor * Value)
```

AST · строки 118–137

```
120 Вызывает UE_NET_ASSERT_EQ(Expected->ExternalSize, Value->ExternalSize)
121 Вызывает UE_NET_ASSERT_EQ(Expected->InternalSize, Value->InternalSize)
122 Вызывает UE_NET_ASSERT_EQ(Expected->ExternalAlignment, Value->ExternalAlignment)
123 Вызывает UE_NET_ASSERT_EQ(Expected->InternalAlignment, Value->InternalAlignment)
124 Вызывает UE_NET_ASSERT_EQ(Expected->MemberCount, Value->MemberCount)
125 Вызывает UE_NET_ASSERT_EQ(Expected->ChangeMaskBitCount, Value->ChangeMaskBitCount)
126 Вызывает UE_NET_ASSERT_EQ(Expected->ChangeMasksExternalOffset, Value->ChangeMasksExternalOffset)
129 Вызывает UE_NET_ASSERT_EQ(Expected->ConstructReplicationState, Value->ConstructReplicationState)
130 Вызывает UE_NET_ASSERT_EQ(Expected->DestructReplicationState, Value->DestructReplicationState)
132 Вызывает UE_NET_ASSERT_EQ(uint64(Expected->Traits), uint64(Value->Traits))
134 Вызывает ValidateMemberDescriptors(Expected, Value)
135 Вызывает ValidateMemberSerializerDescriptors(Expected, Value)
136 Вызывает ValidateMemberChangeMaskDescriptors(Expected, Value)
```

<a id="sym-722769"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 373 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClass)
```

AST · строки 373–377

```
375 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClass::StaticClass())
376 Вызывает ValidateReplicationStateDescriptor(&TestReplicationStateDescriptor_FakeDescriptorData::TestClassReplictionStateDescriptor, Descriptor)
```

<a id="sym-722770"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 379 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,FTestReplicationStateDescriptor_TestStruct)
```

AST · строки 379–390

```
381 Вызывает InitDescriptorFromStruct(FTestReplicationStateDescriptor_TestStruct::StaticStruct())
383 Вызывает ValidateReplicationStateDescriptor(&TestReplicationStateDescriptor_FakeDescriptorData::TestStructReplictionStateDescriptor, Descriptor)
385 Объявляет — FString Temp;
386 Вызывает Temp.Reserve(1024)
387 Вызывает DescribeReplicationDescriptor(Temp, Descriptor)
389 Вызывает UE_NET_LOG(*Temp)
```

<a id="sym-722771"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 393 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithNonReplicatedData)
```

AST · строки 393–397

```
395 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithNonReplicatedData::StaticClass())
396 Вызывает ValidateReplicationStateDescriptor(&TestReplicationStateDescriptor_FakeDescriptorData::TestClassWithNonReplicatedDataReplicationStateDescriptor, Descriptor)
```

<a id="sym-722772"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 495 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithInheritance)
```

AST · строки 495–499

```
497 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithInheritance::StaticClass())
498 Вызывает ValidateReplicationStateDescriptor(&TestReplicationStateDescriptor_FakeDescriptorData::TestClassWithInheritanceReplictionStateDescriptor, Descriptor)
```

<a id="sym-722773"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 569 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithInheritanceNoSuper)
```

AST · строки 569–573

```
571 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithInheritance::StaticClass(), false)
572 Вызывает ValidateReplicationStateDescriptor(&TestReplicationStateDescriptor_FakeDescriptorData::TestClassWithInheritanceNoSuperReplictionStateDescriptor, Descriptor)
```

<a id="sym-722774"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 640 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithReplicatedStruct)
```

AST · строки 640–644

```
642 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithReplicatedStruct::StaticClass())
643 Вызывает ValidateReplicationStateDescriptor(&TestReplicationStateDescriptor_FakeDescriptorData::TestClassWithReplicatedStructReplictionStateDescriptor, Descriptor)
```

<a id="sym-722775"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 646 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithTArray)
```

AST · строки 646–654

```
648 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithTArray::StaticClass())
649 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
650 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberSerializerDescriptors[0].Serializer, &UE_NET_GET_SERIALIZER(FArrayPropertyNetSerializer))
651 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberSerializerDescriptors[1].Serializer, &UE_NET_GET_SERIALIZER(FArrayPropertyNetSerializer))
652 Вызывает UE_NET_ASSERT_EQ(uint32(Descriptor->MemberTraitsDescriptors[0].Traits), uint32(EReplicationStateMemberTraits::HasDynamicState))
653 Вызывает UE_NET_ASSERT_EQ(uint32(Descriptor->MemberTraitsDescriptors[1].Traits), uint32(EReplicationStateMemberTraits::HasDynamicState))
```

<a id="sym-722776"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 656 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithStructWithTArray)
```

AST · строки 656–661

```
658 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithStructWithTArray::StaticClass())
659 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
660 Вызывает UE_NET_ASSERT_EQ(uint32(Descriptor->MemberTraitsDescriptors[0].Traits), uint32(EReplicationStateMemberTraits::HasDynamicState))
```

<a id="sym-722777"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 663 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithCArray)
```

AST · строки 663–694

```
665 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithCArray::StaticClass())
666 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
669 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(2*UTestReplicationStateDescriptor_TestClassWithCArray::ArrayElementCount))
671 Вызывает UE_NET_ASSERT_EQ(Descriptor->ChangeMaskBitCount, uint16(2*UTestReplicationStateDescriptor_TestClassWithCArray::ArrayElementCount))
673 Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = Descriptor->MemberPropertyDescriptors;
675 Цикл — for (SIZE_T MemberIt = 0, MemberEndIt = 2 * UTestReplicationStateDescriptor_TestClassWithCArray::ArrayElementCount; MemberIt != MemberEndIt; ++MemberIt)
677   Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[MemberIt];
678   Объявляет — const uint16 ExpectedArrayIndex = (MemberIt % UTestReplicationStateDescriptor_TestClassWithCArray::ArrayElementCount);
679   Вызывает UE_NET_ASSERT_EQ(MemberPropertyDescriptor.ArrayIndex, ExpectedArrayIndex)
683 Вызывает UE_NET_ASSERT_EQ(uint32(Descriptor->RepIndexCount), 2U*UTestReplicationStateDescriptor_TestClassWithCArray::ArrayElementCount)
687 Объявляет — const FReplicationStateMemberRepIndexToMemberIndexDescriptor* RepIndexDescriptor = Descriptor->MemberRepIndexToMemberIndexDescriptors;
688 Вызывает UE_NET_ASSERT_NE(RepIndexDescriptor, nullptr)
689 Цикл — for (uint16 RepIndexIt = 0, RepIndexEndIt = 2*UTestReplicationStateDescriptor_TestClassWithCArray::ArrayElementCount; RepIndexIt != RepIndexEndIt; ++RepIndexIt)
691   Вызывает UE_NET_ASSERT_EQ(RepIndexDescriptor[RepIndexIt].MemberIndex, RepIndexIt)
```

<a id="sym-722778"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 696 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithStructWithCArray)
```

AST · строки 696–709

```
698 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithStructWithCArray::StaticClass())
699 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
701 Вызывает UE_NET_ASSERT_GE(Descriptor->MemberCount, uint16(1))
702 Вызывает UE_NET_ASSERT_EQ(Descriptor->ChangeMaskBitCount, uint16(1))
704 Объявляет — const FReplicationStateMemberSerializerDescriptor* SerializerDescriptors = Descriptor->MemberSerializerDescriptors;
705 Вызывает UE_NET_ASSERT_TRUE(IsUsingStructNetSerializer(SerializerDescriptors[0]))
707 Объявляет — const FReplicationStateDescriptor* StructDescriptor = static_cast<const FStructNetSerializerConfig*>(SerializerDescriptors[0].SerializerConfig)->StateDescriptor;
708 Вызывает UE_NET_ASSERT_EQ(StructDescriptor->MemberCount, uint16(FTestReplicationStateDescriptor_TestStructWithCArray::ArrayElementCount + 2U))
```

<a id="sym-722779"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 714 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithEnums)
```

AST · строки 714–737

```
716 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithEnums::StaticClass())
717 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
719 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(9))
721 Объявляет — const FReplicationStateMemberSerializerDescriptor* SerializerDescriptors = Descriptor->MemberSerializerDescriptors;
724 Вызывает UE_NET_ASSERT_EQ(SerializerDescriptors[0].Serializer, &UE_NET_GET_SERIALIZER(FEnumInt8NetSerializer))
725 Вызывает UE_NET_ASSERT_EQ(SerializerDescriptors[1].Serializer, &UE_NET_GET_SERIALIZER(FEnumInt16NetSerializer))
726 Вызывает UE_NET_ASSERT_EQ(SerializerDescriptors[2].Serializer, &UE_NET_GET_SERIALIZER(FEnumInt32NetSerializer))
727 Вызывает UE_NET_ASSERT_EQ(SerializerDescriptors[3].Serializer, &UE_NET_GET_SERIALIZER(FEnumInt64NetSerializer))
730 Вызывает UE_NET_ASSERT_EQ(SerializerDescriptors[4].Serializer, &UE_NET_GET_SERIALIZER(FEnumUint8NetSerializer))
733 Вызывает UE_NET_ASSERT_EQ(SerializerDescriptors[5].Serializer, &UE_NET_GET_SERIALIZER(FEnumUint8NetSerializer))
734 Вызывает UE_NET_ASSERT_EQ(SerializerDescriptors[6].Serializer, &UE_NET_GET_SERIALIZER(FEnumUint16NetSerializer))
735 Вызывает UE_NET_ASSERT_EQ(SerializerDescriptors[7].Serializer, &UE_NET_GET_SERIALIZER(FEnumUint32NetSerializer))
736 Вызывает UE_NET_ASSERT_EQ(SerializerDescriptors[8].Serializer, &UE_NET_GET_SERIALIZER(FEnumUint64NetSerializer))
```

<a id="sym-722780"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 740 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestStructWithRoleAndRemoteRole)
```

AST · строки 740–755

```
742 Вызывает InitDescriptorFromStruct(StaticStruct<FTestReplicationStateDescriptor_TestStructWithRoleAndRemoteRole>())
743 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
745 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(2))
747 Объявляет — const FReplicationStateMemberSerializerDescriptor* SerializerDescriptors = Descriptor->MemberSerializerDescriptors;
750 Вызывает UE_NET_ASSERT_NE(SerializerDescriptors[0].Serializer, &UE_NET_GET_SERIALIZER(FNetRoleNetSerializer))
751 Вызывает UE_NET_ASSERT_NE(SerializerDescriptors[1].Serializer, &UE_NET_GET_SERIALIZER(FNetRoleNetSerializer))
753 Вызывает UE_NET_EXPECT_EQ(SerializerDescriptors[0].Serializer, &UE_NET_GET_SERIALIZER(FEnumUint8NetSerializer))
754 Вызывает UE_NET_EXPECT_EQ(SerializerDescriptors[1].Serializer, &UE_NET_GET_SERIALIZER(FEnumUint8NetSerializer))
```

<a id="sym-722781"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 757 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithRoleAndRemoteRole)
```

AST · строки 757–782

```
759 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithRoleAndRemoteRole::StaticClass())
760 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
762 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(2))
764 Объявляет — const FReplicationStateMemberSerializerDescriptor* SerializerDescriptors = Descriptor->MemberSerializerDescriptors;
767 Вызывает UE_NET_ASSERT_EQ(SerializerDescriptors[0].Serializer, &UE_NET_GET_SERIALIZER(FNetRoleNetSerializer))
768 Вызывает UE_NET_ASSERT_EQ(SerializerDescriptors[1].Serializer, &UE_NET_GET_SERIALIZER(FNetRoleNetSerializer))
771 Объявляет — const FNetRoleNetSerializerConfig* FirstRoleConfig = static_cast<const FNetRoleNetSerializerConfig*>(SerializerDescriptors[0].SerializerConfig);
772 Объявляет — const FNetRoleNetSerializerConfig* SecondRoleConfig = static_cast<const FNetRoleNetSerializerConfig*>(SerializerDescriptors[1].SerializerConfig);
774 Вызывает UE_NET_ASSERT_NE(FirstRoleConfig->RelativeInternalOffsetToOtherRole, 0)
775 Вызывает UE_NET_ASSERT_NE(FirstRoleConfig->RelativeExternalOffsetToOtherRole, 0)
777 Вызывает UE_NET_ASSERT_NE(SecondRoleConfig->RelativeInternalOffsetToOtherRole, 0)
778 Вызывает UE_NET_ASSERT_NE(SecondRoleConfig->RelativeExternalOffsetToOtherRole, 0)
780 Вызывает UE_NET_ASSERT_EQ_MSG(FirstRoleConfig->RelativeInternalOffsetToOtherRole, -SecondRoleConfig->RelativeInternalOffsetToOtherRole, "Roles aren't referring to each other")
781 Вызывает UE_NET_ASSERT_EQ_MSG(FirstRoleConfig->RelativeExternalOffsetToOtherRole, -SecondRoleConfig->RelativeExternalOffsetToOtherRole, "Roles aren't referring to each other")
```

<a id="sym-722782"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 784 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithManyRoles)
```

AST · строки 784–802

```
786 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithManyRoles::StaticClass())
787 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
789 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(3))
791 Объявляет — const FReplicationStateMemberSerializerDescriptor* SerializerDescriptors = Descriptor->MemberSerializerDescriptors;
794 Вызывает UE_NET_ASSERT_EQ(SerializerDescriptors[0].Serializer, &UE_NET_GET_SERIALIZER(FNetRoleNetSerializer))
795 Вызывает UE_NET_ASSERT_NE(SerializerDescriptors[1].Serializer, &UE_NET_GET_SERIALIZER(FNetRoleNetSerializer))
796 Вызывает UE_NET_ASSERT_NE(SerializerDescriptors[2].Serializer, &UE_NET_GET_SERIALIZER(FNetRoleNetSerializer))
798 Объявляет — const FNetRoleNetSerializerConfig* RoleConfig = static_cast<const FNetRoleNetSerializerConfig*>(SerializerDescriptors[0].SerializerConfig);
800 Вызывает UE_NET_ASSERT_EQ(RoleConfig->RelativeInternalOffsetToOtherRole, 0)
801 Вызывает UE_NET_ASSERT_EQ(RoleConfig->RelativeExternalOffsetToOtherRole, 0)
```

<a id="sym-722783"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 804 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithRPCs)
```

AST · строки 804–821

```
807 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithRPCs::StaticClass())
808 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 2)
810 Вызывает UE_NET_ASSERT_EQ(Descriptor->FunctionCount, uint16(5))
813 Перебор — for (const FReplicationStateMemberFunctionDescriptor& FunctionDescriptor : MakeArrayView(Descriptor->MemberFunctionDescriptors, Descriptor->FunctionCount))
815   Вызывает UE_NET_ASSERT_NE(FunctionDescriptor.Function, nullptr)
816   Вызывает UE_NET_ASSERT_NE(FunctionDescriptor.Descriptor, nullptr)
818   Вызывает UE_NET_ASSERT_GE(FunctionDescriptor.Descriptor->ExternalSize, uint32(FunctionDescriptor.Function->ParmsSize))
819   Вызывает UE_NET_ASSERT_GE(FunctionDescriptor.Descriptor->ExternalAlignment, uint16(FunctionDescriptor.Function->GetMinAlignment()))
```

<a id="sym-722784"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 823 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_InheritedTestClassWithRPCs)
```

AST · строки 823–840

```
826 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_InheritedTestClassWithRPCs::StaticClass())
827 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 2)
829 Вызывает UE_NET_ASSERT_EQ(Descriptor->FunctionCount, uint16(6))
832 Перебор — for (const FReplicationStateMemberFunctionDescriptor& FunctionDescriptor : MakeArrayView(Descriptor->MemberFunctionDescriptors, Descriptor->FunctionCount))
834   Вызывает UE_NET_ASSERT_NE(FunctionDescriptor.Function, nullptr)
835   Вызывает UE_NET_ASSERT_NE(FunctionDescriptor.Descriptor, nullptr)
837   Вызывает UE_NET_ASSERT_GE(FunctionDescriptor.Descriptor->ExternalSize, uint32(FunctionDescriptor.Function->ParmsSize))
838   Вызывает UE_NET_ASSERT_GE(FunctionDescriptor.Descriptor->ExternalAlignment, uint16(FunctionDescriptor.Function->GetMinAlignment()))
```

<a id="sym-722785"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 842 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestFunctionWithPODParameters)
```

AST · строки 842–852

```
844 Объявляет — const UFunction* Function = *TFieldIterator<const UFunction>(UTestReplicationStateDescriptor_TestFunctionWithPODParameters::StaticClass(), EFieldIteratorFlags::ExcludeSuper);
845 Вызывает InitDescriptorFromFunction(Function)
847 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
849 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(3))
851 Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::IsSourceTriviallyDestructible))
```

<a id="sym-722786"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 854 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestFunctionWithNonPODParameters)
```

AST · строки 854–864

```
856 Объявляет — const UFunction* Function = *TFieldIterator<const UFunction>(UTestReplicationStateDescriptor_TestFunctionWithNonPODParameters::StaticClass(), EFieldIteratorFlags::ExcludeSuper);
857 Вызывает InitDescriptorFromFunction(Function)
859 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
861 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(4))
863 Вызывает UE_NET_ASSERT_FALSE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::IsSourceTriviallyDestructible))
```

<a id="sym-722787"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 866 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestFunctionWithNotReplicatedNonPODParameters)
```

AST · строки 866–876

```
868 Объявляет — const UFunction* Function = *TFieldIterator<const UFunction>(UTestReplicationStateDescriptor_TestFunctionWithNotReplicatedNonPODParameters::StaticClass(), EFieldIteratorFlags::ExcludeSuper);
869 Вызывает InitDescriptorFromFunction(Function)
871 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
873 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(3))
875 Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::IsSourceTriviallyDestructible))
```

<a id="sym-722788"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 878 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithRef)
```

AST · строки 878–891

```
880 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithRef::StaticClass())
881 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
883 Вызывает UE_NET_ASSERT_EQ(Descriptor->ObjectReferenceCount, uint16(1))
885 Перебор — for (const FReplicationStateMemberReferenceDescriptor& ReferenceDescriptor : MakeArrayView(Descriptor->MemberReferenceDescriptors, Descriptor->ObjectReferenceCount))
887   Вызывает UE_NET_ASSERT_TRUE(ReferenceDescriptor.Info.ResolveType == FNetReferenceInfo::EResolveType::ResolveOnClient)
888   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.MemberIndex, uint16(0U))
889   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.InnerReferenceIndex, MAX_uint16)
```

<a id="sym-722789"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 893 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithRefInStruct)
```

AST · строки 893–906

```
895 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithRefInStruct::StaticClass())
896 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
898 Вызывает UE_NET_ASSERT_EQ(Descriptor->ObjectReferenceCount, uint16(1))
900 Перебор — for (const FReplicationStateMemberReferenceDescriptor& ReferenceDescriptor : MakeArrayView(Descriptor->MemberReferenceDescriptors, Descriptor->ObjectReferenceCount))
902   Вызывает UE_NET_ASSERT_TRUE(ReferenceDescriptor.Info.ResolveType == FNetReferenceInfo::EResolveType::ResolveOnClient)
903   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.MemberIndex, uint16(0U))
904   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.InnerReferenceIndex, uint16(0U))
```

<a id="sym-722790"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 908 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedCArray)
```

AST · строки 908–924

```
910 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedCArray::StaticClass())
911 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
913 Вызывает UE_NET_ASSERT_EQ(Descriptor->ObjectReferenceCount, uint16(3))
915 Объявляет — uint16 ExpectedInnerReferenceIndex = 0;
916 Перебор — for (const FReplicationStateMemberReferenceDescriptor& ReferenceDescriptor : MakeArrayView(Descriptor->MemberReferenceDescriptors, Descriptor->ObjectReferenceCount))
918   Вызывает UE_NET_ASSERT_TRUE(ReferenceDescriptor.Info.ResolveType == FNetReferenceInfo::EResolveType::ResolveOnClient)
919   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.MemberIndex, uint16(0U))
920   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.InnerReferenceIndex, uint16(ExpectedInnerReferenceIndex))
922   Операция — ++ExpectedInnerReferenceIndex
```

<a id="sym-722791"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 926 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedTArray)
```

AST · строки 926–939

```
928 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedTArray::StaticClass())
929 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
931 Вызывает UE_NET_ASSERT_EQ(Descriptor->ObjectReferenceCount, uint16(1))
933 Перебор — for (const FReplicationStateMemberReferenceDescriptor& ReferenceDescriptor : MakeArrayView(Descriptor->MemberReferenceDescriptors, Descriptor->ObjectReferenceCount))
935   Вызывает UE_NET_ASSERT_TRUE(ReferenceDescriptor.Info.ResolveType == FNetReferenceInfo::EResolveType::Invalid)
936   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.MemberIndex, uint16(0U))
937   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.InnerReferenceIndex, uint16(0))
```

<a id="sym-722792"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 941 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithRefInCArray)
```

AST · строки 941–957

```
943 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithRefInCArray::StaticClass())
944 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
946 Вызывает UE_NET_ASSERT_EQ(Descriptor->ObjectReferenceCount, uint16(3))
948 Объявляет — uint16 ExpectedMemberIndex = 0;
949 Перебор — for (const FReplicationStateMemberReferenceDescriptor& ReferenceDescriptor : MakeArrayView(Descriptor->MemberReferenceDescriptors, Descriptor->ObjectReferenceCount))
951   Вызывает UE_NET_ASSERT_TRUE(ReferenceDescriptor.Info.ResolveType == FNetReferenceInfo::EResolveType::ResolveOnClient)
952   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.MemberIndex, ExpectedMemberIndex)
953   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.InnerReferenceIndex, MAX_uint16)
955   Операция — ++ExpectedMemberIndex
```

<a id="sym-722793"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 959 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithRefInTArray)
```

AST · строки 959–973

```
961 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithRefInTArray::StaticClass())
962 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
964 Вызывает UE_NET_ASSERT_EQ(Descriptor->ObjectReferenceCount, uint16(1))
967 Перебор — for (const FReplicationStateMemberReferenceDescriptor& ReferenceDescriptor : MakeArrayView(Descriptor->MemberReferenceDescriptors, Descriptor->ObjectReferenceCount))
969   Вызывает UE_NET_ASSERT_TRUE(ReferenceDescriptor.Info.ResolveType == FNetReferenceInfo::EResolveType::Invalid)
970   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.MemberIndex, uint16(0U))
971   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.InnerReferenceIndex, MAX_uint16)
```

<a id="sym-722794"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 975 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithRefInStructCArray)
```

AST · строки 975–991

```
977 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithRefInStructCArray::StaticClass())
978 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
980 Вызывает UE_NET_ASSERT_EQ(Descriptor->ObjectReferenceCount, uint16(3))
982 Объявляет — uint16 ExpectedMemberIndex = 0;
983 Перебор — for (const FReplicationStateMemberReferenceDescriptor& ReferenceDescriptor : MakeArrayView(Descriptor->MemberReferenceDescriptors, Descriptor->ObjectReferenceCount))
985   Вызывает UE_NET_ASSERT_TRUE(ReferenceDescriptor.Info.ResolveType == FNetReferenceInfo::EResolveType::ResolveOnClient)
986   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.MemberIndex, ExpectedMemberIndex)
987   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.InnerReferenceIndex, uint16(0))
989   Операция — ++ExpectedMemberIndex
```

<a id="sym-722795"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 993 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithRefInStructTArray)
```

AST · строки 993–1009

```
995 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithRefInStructTArray::StaticClass())
996 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
998 Вызывает UE_NET_ASSERT_EQ(Descriptor->ObjectReferenceCount, uint16(1))
1000 Объявляет — uint16 ExpectedMemberIndex = 0;
1001 Перебор — for (const FReplicationStateMemberReferenceDescriptor& ReferenceDescriptor : MakeArrayView(Descriptor->MemberReferenceDescriptors, Descriptor->ObjectReferenceCount))
1003   Вызывает UE_NET_ASSERT_TRUE(ReferenceDescriptor.Info.ResolveType == FNetReferenceInfo::EResolveType::Invalid)
1004   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.MemberIndex, ExpectedMemberIndex)
1005   Вызывает UE_NET_ASSERT_EQ(ReferenceDescriptor.InnerReferenceIndex, MAX_uint16)
1007   Операция — ++ExpectedMemberIndex
```

<a id="sym-722796"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1011 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithCondition_InitialOnly)
```

AST · строки 1011–1020

```
1013 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithCondition_InitialOnly::StaticClass())
1014 Вызывает UE_NET_ASSERT_GE(Descriptors.Num(), 2)
1016 Объявляет — const FReplicationStateDescriptor* InitOnlyDesc = GetDescriptorWithTraits(EReplicationStateTraits::InitOnly);
1017 Вызывает UE_NET_ASSERT_NE(InitOnlyDesc, nullptr)
1018 Вызывает UE_NET_ASSERT_TRUE(EnumHasAllFlags(InitOnlyDesc->Traits, EReplicationStateTraits::InitOnly))
1019 Вызывает UE_NET_ASSERT_FALSE(EnumHasAnyFlags(InitOnlyDesc->Traits, EReplicationStateTraits::HasLifetimeConditionals))
```

<a id="sym-722797"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1022 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithCondition_InitialOrOwner)
```

AST · строки 1022–1035

```
1024 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithCondition_InitialOrOwner::StaticClass())
1025 Вызывает UE_NET_ASSERT_GE(Descriptors.Num(), 2)
1032 Объявляет — const FReplicationStateDescriptor* LifetimeConditionalsDesc = GetDescriptorWithTraits(EReplicationStateTraits::HasLifetimeConditionals);
1033 Вызывает UE_NET_ASSERT_NE(LifetimeConditionalsDesc, nullptr)
1034 Вызывает UE_NET_ASSERT_TRUE(EnumHasAllFlags(LifetimeConditionalsDesc->Traits, EReplicationStateTraits::HasLifetimeConditionals))
```

<a id="sym-722798"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1037 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithCondition_ToOwner)
```

AST · строки 1037–1045

```
1039 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithCondition_ToOwner::StaticClass())
1040 Вызывает UE_NET_ASSERT_GE(Descriptors.Num(), 2)
1042 Объявляет — const FReplicationStateDescriptor* ToOwnerDesc = GetDescriptorWithTraits(EReplicationStateTraits::HasLifetimeConditionals);
1043 Вызывает UE_NET_ASSERT_NE(ToOwnerDesc, nullptr)
1044 Вызывает UE_NET_ASSERT_TRUE(EnumHasAllFlags(ToOwnerDesc->Traits, EReplicationStateTraits::HasLifetimeConditionals))
```

<a id="sym-722799"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1047 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithCondition_SkipOwner)
```

AST · строки 1047–1055

```
1049 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithCondition_SkipOwner::StaticClass())
1050 Вызывает UE_NET_ASSERT_GE(Descriptors.Num(), 2)
1052 Объявляет — const FReplicationStateDescriptor* SkipOwnerDesc = GetDescriptorWithTraits(EReplicationStateTraits::HasLifetimeConditionals);
1053 Вызывает UE_NET_ASSERT_NE(SkipOwnerDesc, nullptr)
1054 Вызывает UE_NET_ASSERT_TRUE(EnumHasAllFlags(SkipOwnerDesc->Traits, EReplicationStateTraits::HasLifetimeConditionals))
```

<a id="sym-722800"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1057 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithCondition_LifetimeConditionals)
```

AST · строки 1057–1074

```
1059 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithCondition_LifetimeConditionals::StaticClass())
1060 Вызывает UE_NET_ASSERT_GE(Descriptors.Num(), 2)
1062 Объявляет — const FReplicationStateDescriptor* LifetimeConditionalsDesc = GetDescriptorWithTraits(EReplicationStateTraits::HasLifetimeConditionals);
1063 Вызывает UE_NET_ASSERT_NE(LifetimeConditionalsDesc, nullptr)
1064 Вызывает UE_NET_ASSERT_TRUE(EnumHasAllFlags(LifetimeConditionalsDesc->Traits, EReplicationStateTraits::HasLifetimeConditionals))
1066 Вызывает UE_NET_ASSERT_EQ(LifetimeConditionalsDesc->MemberCount, uint16(5))
1068 Вызывает UE_NET_ASSERT_NE(LifetimeConditionalsDesc->MemberLifetimeConditionDescriptors, nullptr)
1069 Перебор — for (const FReplicationStateMemberLifetimeConditionDescriptor& ConditionDesc : MakeArrayView(LifetimeConditionalsDesc->MemberLifetimeConditionDescriptors, LifetimeConditionalsDesc->MemberCount))
1071   Объявляет — const SIZE_T MemberIndex = &ConditionDesc - LifetimeConditionalsDesc->MemberLifetimeConditionDescriptors;
1072   Вызывает UE_NET_ASSERT_NE_MSG(ConditionDesc.Condition, int8(COND_None), "Unexpected lifetime condition for property " << LifetimeConditionalsDesc->MemberProperties[MemberIndex]->GetName())
```

<a id="sym-722801"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1076 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithCondition_CustomConditionals)
```

AST · строки 1076–1109

```
1078 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithCondition_CustomConditionals::StaticClass())
1079 Вызывает UE_NET_ASSERT_GE(Descriptors.Num(), 1)
1081 Объявляет — const FReplicationStateDescriptor* CustomConditionalsDesc = GetDescriptorWithTraits(EReplicationStateTraits::HasLifetimeConditionals);
1082 Вызывает UE_NET_ASSERT_NE(CustomConditionalsDesc, nullptr)
1083 Вызывает UE_NET_ASSERT_TRUE(EnumHasAllFlags(CustomConditionalsDesc->Traits, EReplicationStateTraits::HasLifetimeConditionals))
1085 Вызывает UE_NET_ASSERT_EQ(CustomConditionalsDesc->MemberCount, uint16(1))
1088 Вызывает UE_NET_ASSERT_GE(CustomConditionalsDesc->RepIndexCount, uint16(4))
1089 Вызывает UE_NET_ASSERT_NE(CustomConditionalsDesc->MemberRepIndexToMemberIndexDescriptors, nullptr)
1092 Объявляет — uint32 MemberWithCustomConditionCount = 0;
1093 Перебор — for (const FReplicationStateMemberLifetimeConditionDescriptor& MemberLifetimeConditionDescriptor : MakeArrayView(CustomConditionalsDesc->MemberLifetimeConditionDescriptors, CustomConditionalsDesc->MemberCount))
1095   Если (MemberLifetimeConditionDescriptor.Condition != COND_Custom)
1097     Переходит к следующей итерации — continue;
1100   Операция — ++MemberWithCustomConditionCount
1102   Объявляет — const SIZE_T MemberIndex = &MemberLifetimeConditionDescriptor - CustomConditionalsDesc->MemberLifetimeConditionDescriptors;
1103   Объявляет — const uint32 RepIndex = CustomConditionalsDesc->MemberProperties[MemberIndex]->RepIndex;
1104   Объявляет — const FReplicationStateMemberRepIndexToMemberIndexDescriptor& RepIndexToMemberIndexDesc = CustomConditionalsDesc->MemberRepIndexToMemberIndexDescriptors[RepIndex];
1105   Вызывает UE_NET_ASSERT_EQ((SIZE_T)RepIndexToMemberIndexDesc.MemberIndex, MemberIndex)
1108 Вызывает UE_NET_ASSERT_EQ(MemberWithCustomConditionCount, 1U)
```

<a id="sym-722802"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1111 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithCondition_Never)
```

AST · строки 1111–1117

```
1113 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithCondition_Never::StaticClass())
1114 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
1115 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(1))
1116 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberProperties[0]->RepIndex, uint16(0))
```

<a id="sym-722803"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1119 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,FTestReplicationStateDescriptor_NotFullyReplicatedStruct)
```

AST · строки 1119–1125

```
1121 Вызывает InitDescriptorFromStruct(StaticStruct<FTestReplicationStateDescriptor_NotFullyReplicatedStruct>())
1122 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
1123 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(2))
1124 Вызывает UE_NET_ASSERT_FALSE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
```

<a id="sym-722804"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1127 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,FTestReplicationStateDescriptor_FullyReplicatedStruct)
```

AST · строки 1127–1133

```
1129 Вызывает InitDescriptorFromStruct(StaticStruct<FTestReplicationStateDescriptor_FullyReplicatedStruct>())
1130 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
1131 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(3))
1132 Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
```

<a id="sym-722805"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1135 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,FTestReplicationStateDescriptor_StructWithCustomSerializerWithApply)
```

AST · строки 1135–1141

```
1137 Вызывает InitDescriptorFromStruct(StaticStruct<FTestReplicationStateDescriptor_StructWithCustomSerializerWithApply>())
1138 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
1139 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(1))
1140 Вызывает UE_NET_ASSERT_FALSE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
```

<a id="sym-722806"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1143 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,FTestReplicationStateDescriptor_StructWithArrayOfNotFullyReplicatedStruct)
```

AST · строки 1143–1149

```
1145 Вызывает InitDescriptorFromStruct(StaticStruct<FTestReplicationStateDescriptor_StructWithArrayOfNotFullyReplicatedStruct>())
1146 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
1147 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(1))
1148 Вызывает UE_NET_ASSERT_FALSE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
```

<a id="sym-722807"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1151 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,FTestReplicationStateDescriptor_StructWithArrayOfFullyReplicatedStruct)
```

AST · строки 1151–1157

```
1153 Вызывает InitDescriptorFromStruct(StaticStruct<FTestReplicationStateDescriptor_StructWithArrayOfFullyReplicatedStruct>())
1154 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
1155 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(1))
1156 Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
```

<a id="sym-722808"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1159 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,FTestReplicationStateDescriptor_StructWithArrayOfStructWithCustomSerializerWithApply)
```

AST · строки 1159–1165

```
1161 Вызывает InitDescriptorFromStruct(StaticStruct<FTestReplicationStateDescriptor_StructWithArrayOfStructWithCustomSerializerWithApply>())
1162 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
1163 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(1))
1164 Вызывает UE_NET_ASSERT_FALSE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
```

<a id="sym-722809"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1167 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithNotFullyReplicatedStructAndArrays)
```

AST · строки 1167–1174

```
1169 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithNotFullyReplicatedStructAndArrays::StaticClass())
1170 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
1172 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(2))
1173 Вызывает UE_NET_ASSERT_FALSE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
```

<a id="sym-722810"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1176 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithFullyReplicatedStructAndArrays)
```

AST · строки 1176–1185

```
1178 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithFullyReplicatedStructAndArrays::StaticClass())
1179 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
1181 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(2))
1184 Вызывает UE_NET_ASSERT_FALSE(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::AllMembersAreReplicated))
```

<a id="sym-722811"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1187 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithFieldPathProperty)
```

AST · строки 1187–1197

```
1189 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithFieldPathProperty::StaticClass())
1190 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
1192 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(1))
1194 Объявляет — const FReplicationStateMemberSerializerDescriptor* SerializerDescriptors = Descriptor->MemberSerializerDescriptors;
1196 Вызывает UE_NET_ASSERT_EQ(SerializerDescriptors[0].Serializer, &UE_NET_GET_SERIALIZER(FFieldPathNetSerializer))
```

<a id="sym-722812"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1199 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithRemoteObjectReferenceProperty)
```

AST · строки 1199–1209

```
1201 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithRemoteObjectReferenceProperty::StaticClass())
1202 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
1204 Вызывает UE_NET_ASSERT_EQ(Descriptor->MemberCount, uint16(1))
1206 Объявляет — const FReplicationStateMemberSerializerDescriptor* SerializerDescriptors = Descriptor->MemberSerializerDescriptors;
1208 Вызывает UE_NET_ASSERT_EQ(SerializerDescriptors[0].Serializer, &UE_NET_GET_SERIALIZER(FRemoteObjectReferenceNetSerializer))
```

<a id="sym-722813"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1211 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,TestClassWithOnlyPushBasedPropertiesHasPushBasedDirtinessTrait)
```

AST · строки 1211–1220

```
1213 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithOnlyPushBasedProperties::StaticClass())
1214 Вызывает UE_NET_ASSERT_GE(Descriptors.Num(), 1)
1216 Перебор — for (const FReplicationStateDescriptor* TheDescriptor : Descriptors)
1218   Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(TheDescriptor->Traits, EReplicationStateTraits::HasPushBasedDirtiness))
```

<a id="sym-722814"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1222 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,TestClassWithNeverReplicatePropertiesHasPushBasedDirtinessTrait)
```

AST · строки 1222–1231

```
1224 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithOnlyPropertiesThatNeverReplicates::StaticClass())
1227 Перебор — for (const FReplicationStateDescriptor* TheDescriptor : Descriptors)
1229   Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(TheDescriptor->Traits, EReplicationStateTraits::HasPushBasedDirtiness))
```

<a id="sym-722815"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1233 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,TestClassWithPushBasedPropertiesAndNeverReplicatedPropertiesHasFullPushBasedDirtinessTrait)
```

AST · строки 1233–1243

```
1235 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithPushBasedPropertiesAndNeverReplicatedProperties::StaticClass())
1236 Вызывает UE_NET_ASSERT_GE(Descriptors.Num(), 1)
1238 Перебор — for (const FReplicationStateDescriptor* TheDescriptor : Descriptors)
1240   Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(TheDescriptor->Traits, EReplicationStateTraits::HasPushBasedDirtiness))
1241   Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(TheDescriptor->Traits, EReplicationStateTraits::HasFullPushBasedDirtiness))
```

<a id="sym-722816"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1245 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,TestClassWithPushBasedPropertiesAndNeverReplicatedPropertiesAndFunctionsHasFullPushBasedDirtinessTrait)
```

AST · строки 1245–1255

```
1247 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithPushBasedPropertiesAndNeverReplicatedPropertiesAndFunctions::StaticClass())
1248 Вызывает UE_NET_ASSERT_GE(Descriptors.Num(), 2)
1250 Перебор — for (const FReplicationStateDescriptor* TheDescriptor : Descriptors)
1252   Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(TheDescriptor->Traits, EReplicationStateTraits::HasPushBasedDirtiness))
1253   Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(TheDescriptor->Traits, EReplicationStateTraits::HasFullPushBasedDirtiness))
```

<a id="sym-722817"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1257 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestReplicationStateDescriptorBuilderFixture,UTestReplicationStateDescriptor_TestClassWithPushBasedAndNonPushBasedPropertiesDoesNotHavePushBasedDirtinessTrait)
```

AST · строки 1257–1267

```
1259 Вызывает InitDescriptorsFromClass(UTestReplicationStateDescriptor_TestClassWithPushBasedAndNonPushBasedProperties::StaticClass())
1260 Вызывает UE_NET_ASSERT_EQ(Descriptors.Num(), 1)
1262 Перебор — for (const FReplicationStateDescriptor* TheDescriptor : Descriptors)
1264   Вызывает UE_NET_ASSERT_TRUE(EnumHasAnyFlags(TheDescriptor->Traits, EReplicationStateTraits::HasPushBasedDirtiness))
1265   Вызывает UE_NET_ASSERT_FALSE(EnumHasAnyFlags(TheDescriptor->Traits, EReplicationStateTraits::HasFullPushBasedDirtiness))
```

<a id="sym-722818"></a>

## UTestReplicationStateDescriptor_TestClass::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1272 · function

```
void UTestReplicationStateDescriptor_TestClass::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1272–1281

```
1274 Вызывает DOREPLIFETIME(ThisClass, Int8)
1275 Вызывает DOREPLIFETIME(ThisClass, Int16)
1276 Вызывает DOREPLIFETIME(ThisClass, Int32)
1277 Вызывает DOREPLIFETIME(ThisClass, Int64)
1278 Вызывает DOREPLIFETIME(ThisClass, bBitFieldBoolA)
1279 Вызывает DOREPLIFETIME(ThisClass, bBitFieldBoolB)
1280 Вызывает DOREPLIFETIME(ThisClass, bNativeBool)
```

<a id="sym-722819"></a>

## UTestReplicationStateDescriptor_TestClassWithNonReplicatedData::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1283 · function

```
void UTestReplicationStateDescriptor_TestClassWithNonReplicatedData::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1283–1292

```
1285 Вызывает DOREPLIFETIME(ThisClass, Int8)
1286 Вызывает DOREPLIFETIME(ThisClass, Int16)
1287 Вызывает DOREPLIFETIME(ThisClass, Int32)
1288 Вызывает DOREPLIFETIME(ThisClass, Int64)
1289 Вызывает DOREPLIFETIME(ThisClass, bBitFieldBoolA)
1290 Вызывает DOREPLIFETIME(ThisClass, bBitFieldBoolB)
1291 Вызывает DOREPLIFETIME(ThisClass, bNativeBool)
```

<a id="sym-722820"></a>

## UTestReplicationStateDescriptor_TestClassWithInheritance::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1294 · function

```
void UTestReplicationStateDescriptor_TestClassWithInheritance::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1294–1300

```
1296 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
1298 Вызывает DOREPLIFETIME(ThisClass, UInt8)
1299 Вызывает DOREPLIFETIME(ThisClass, UInt16)
```

<a id="sym-722821"></a>

## UTestReplicationStateDescriptor_TestClassWithReplicatedStruct::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1302 · function

```
void UTestReplicationStateDescriptor_TestClassWithReplicatedStruct::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление DOREPLIFETIME с аргументами ThisClass, ReplicatedStruct. Сам вызов записан как отдельная инструкция.

AST · строки 1302–1305

```
1304 Вызывает DOREPLIFETIME(ThisClass, ReplicatedStruct)
```

<a id="sym-722822"></a>

## UTestReplicationStateDescriptor_TestClassWithTArray::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1307 · function

```
void UTestReplicationStateDescriptor_TestClassWithTArray::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1307–1311

```
1309 Вызывает DOREPLIFETIME(ThisClass, ArrayWithStruct)
1310 Вызывает DOREPLIFETIME(ThisClass, ArrayWithPrimitiveType)
```

<a id="sym-722823"></a>

## UTestReplicationStateDescriptor_TestClassWithStructWithTArray::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1313 · function

```
void UTestReplicationStateDescriptor_TestClassWithStructWithTArray::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление DOREPLIFETIME с аргументами ThisClass, StructWithTArray. Сам вызов записан как отдельная инструкция.

AST · строки 1313–1316

```
1315 Вызывает DOREPLIFETIME(ThisClass, StructWithTArray)
```

<a id="sym-722824"></a>

## UTestReplicationStateDescriptor_TestClassWithCArray::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1318 · function

```
void UTestReplicationStateDescriptor_TestClassWithCArray::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1318–1322

```
1320 Вызывает DOREPLIFETIME(ThisClass, ArrayOfStruct)
1321 Вызывает DOREPLIFETIME(ThisClass, ArrayWithPrimitiveType)
```

<a id="sym-722825"></a>

## UTestReplicationStateDescriptor_TestClassWithStructWithCArray::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1324 · function

```
void UTestReplicationStateDescriptor_TestClassWithStructWithCArray::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление DOREPLIFETIME с аргументами ThisClass, StructWithCArray. Сам вызов записан как отдельная инструкция.

AST · строки 1324–1327

```
1326 Вызывает DOREPLIFETIME(ThisClass, StructWithCArray)
```

<a id="sym-722826"></a>

## UTestReplicationStateDescriptor_TestClassWithEnums::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1329 · function

```
void UTestReplicationStateDescriptor_TestClassWithEnums::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1329–1340

```
1331 Вызывает DOREPLIFETIME(ThisClass, Int8Enum)
1332 Вызывает DOREPLIFETIME(ThisClass, Int16Enum)
1333 Вызывает DOREPLIFETIME(ThisClass, Int32Enum)
1334 Вызывает DOREPLIFETIME(ThisClass, Int64Enum)
1335 Вызывает DOREPLIFETIME(ThisClass, EnumAsByteEnum)
1336 Вызывает DOREPLIFETIME(ThisClass, Uint8Enum)
1337 Вызывает DOREPLIFETIME(ThisClass, Uint16Enum)
1338 Вызывает DOREPLIFETIME(ThisClass, Uint32Enum)
1339 Вызывает DOREPLIFETIME(ThisClass, Uint64Enum)
```

<a id="sym-722827"></a>

## UTestReplicationStateDescriptor_TestClassWithRoleAndRemoteRole::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1342 · function

```
void UTestReplicationStateDescriptor_TestClassWithRoleAndRemoteRole::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1342–1346

```
1344 Вызывает DOREPLIFETIME(ThisClass, Role)
1345 Вызывает DOREPLIFETIME(ThisClass, RemoteRole)
```

<a id="sym-722828"></a>

## UTestReplicationStateDescriptor_TestClassWithManyRoles::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1348 · function

```
void UTestReplicationStateDescriptor_TestClassWithManyRoles::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1348–1353

```
1350 Вызывает DOREPLIFETIME(ThisClass, Role)
1351 Вызывает DOREPLIFETIME(ThisClass, OtherRole)
1352 Вызывает DOREPLIFETIME(ThisClass, YetAnotherRole)
```

<a id="sym-722829"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1355 · function

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление DOREPLIFETIME с аргументами ThisClass, Int. Сам вызов записан как отдельная инструкция.

AST · строки 1355–1358

```
1357 Вызывает DOREPLIFETIME(ThisClass, Int)
```

<a id="sym-722830"></a>

## UTestReplicationStateDescriptor_TestClassWithRef::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1360 · function

```
void UTestReplicationStateDescriptor_TestClassWithRef::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление DOREPLIFETIME с аргументами ThisClass, ObjectRef. Сам вызов записан как отдельная инструкция.

AST · строки 1360–1363

```
1362 Вызывает DOREPLIFETIME(ThisClass, ObjectRef)
```

<a id="sym-722831"></a>

## UTestReplicationStateDescriptor_TestClassWithRefInStruct::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1365 · function

```
void UTestReplicationStateDescriptor_TestClassWithRefInStruct::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление DOREPLIFETIME с аргументами ThisClass, StructWithRef. Сам вызов записан как отдельная инструкция.

AST · строки 1365–1368

```
1367 Вызывает DOREPLIFETIME(ThisClass, StructWithRef)
```

<a id="sym-722832"></a>

## UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedCArray::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1370 · function

```
void UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedCArray::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление DOREPLIFETIME с аргументами ThisClass, StructWithRef. Сам вызов записан как отдельная инструкция.

AST · строки 1370–1373

```
1372 Вызывает DOREPLIFETIME(ThisClass, StructWithRef)
```

<a id="sym-722833"></a>

## UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedTArray::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1375 · function

```
void UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedTArray::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление DOREPLIFETIME с аргументами ThisClass, StructWithRef. Сам вызов записан как отдельная инструкция.

AST · строки 1375–1378

```
1377 Вызывает DOREPLIFETIME(ThisClass, StructWithRef)
```

<a id="sym-722834"></a>

## UTestReplicationStateDescriptor_TestClassWithRefInCArray::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1380 · function

```
void UTestReplicationStateDescriptor_TestClassWithRefInCArray::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление DOREPLIFETIME с аргументами ThisClass, ObjectRef. Сам вызов записан как отдельная инструкция.

AST · строки 1380–1383

```
1382 Вызывает DOREPLIFETIME(ThisClass, ObjectRef)
```

<a id="sym-722835"></a>

## UTestReplicationStateDescriptor_TestClassWithRefInTArray::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1384 · function

```
void UTestReplicationStateDescriptor_TestClassWithRefInTArray::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление DOREPLIFETIME с аргументами ThisClass, ObjectRefInArray. Сам вызов записан как отдельная инструкция.

AST · строки 1384–1387

```
1386 Вызывает DOREPLIFETIME(ThisClass, ObjectRefInArray)
```

<a id="sym-722836"></a>

## UTestReplicationStateDescriptor_TestClassWithRefInStructCArray::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1388 · function

```
void UTestReplicationStateDescriptor_TestClassWithRefInStructCArray::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление DOREPLIFETIME с аргументами ThisClass, StructWithRef. Сам вызов записан как отдельная инструкция.

AST · строки 1388–1391

```
1390 Вызывает DOREPLIFETIME(ThisClass, StructWithRef)
```

<a id="sym-722837"></a>

## UTestReplicationStateDescriptor_TestClassWithRefInStructTArray::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1392 · function

```
void UTestReplicationStateDescriptor_TestClassWithRefInStructTArray::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление DOREPLIFETIME с аргументами ThisClass, StructWithRef. Сам вызов записан как отдельная инструкция.

AST · строки 1392–1395

```
1394 Вызывает DOREPLIFETIME(ThisClass, StructWithRef)
```

<a id="sym-722838"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnServerWithPrimitiveArgs_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1397 · function

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnServerWithPrimitiveArgs_Implementation(bool bBool,int InInt)
```

AST · строки 1397–1399

```
1398 Пустое тело функции.
```

<a id="sym-722839"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnClientWithPrimitiveArgs_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1401 · function

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnClientWithPrimitiveArgs_Implementation(bool bBool,FVector Vector)
```

AST · строки 1401–1403

```
1402 Пустое тело функции.
```

<a id="sym-722840"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnServerWithComplexArgs_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1405 · function

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnServerWithComplexArgs_Implementation(const TArray<bool> & Array,bool bMessingWithAlignment,const FTestReplicationStateDescriptor_TestStructWithTArray & OutStruct)
```

AST · строки 1405–1407

```
1406 Пустое тело функции.
```

<a id="sym-722841"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::ReliableMulticastRPCWithComplexArgs_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1409 · function

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::ReliableMulticastRPCWithComplexArgs_Implementation(bool bMessingWithAlignment,const FTestReplicationStateDescriptor_TestStructWithTArray & OutStruct) const
```

AST · строки 1409–1411

```
1410 Пустое тело функции.
```

<a id="sym-722842"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableVirtualFunction_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1413 · function

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableVirtualFunction_Implementation()
```

AST · строки 1413–1415

```
1414 Пустое тело функции.
```

<a id="sym-722843"></a>

## UTestReplicationStateDescriptor_InheritedTestClassWithRPCs::UnreliableVirtualFunction_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1417 · function

```
void UTestReplicationStateDescriptor_InheritedTestClassWithRPCs::UnreliableVirtualFunction_Implementation()
```

AST · строки 1417–1419

```
1418 Пустое тело функции.
```

<a id="sym-722844"></a>

## UTestReplicationStateDescriptor_InheritedTestClassWithRPCs::AnotherRPC_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1421 · function

```
void UTestReplicationStateDescriptor_InheritedTestClassWithRPCs::AnotherRPC_Implementation()
```

AST · строки 1421–1423

```
1422 Пустое тело функции.
```

<a id="sym-722845"></a>

## UTestReplicationStateDescriptor_TestFunctionWithPODParameters::FunctionWithPODParameters_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1425 · function

```
void UTestReplicationStateDescriptor_TestFunctionWithPODParameters::FunctionWithPODParameters_Implementation(int Param0,bool Param1,int Param2)
```

AST · строки 1425–1427

```
1426 Пустое тело функции.
```

<a id="sym-722846"></a>

## UTestReplicationStateDescriptor_TestFunctionWithNonPODParameters::FunctionWithNonPODParameters_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1429 · function

```
void UTestReplicationStateDescriptor_TestFunctionWithNonPODParameters::FunctionWithNonPODParameters_Implementation(int Param0,bool Param1,int Param2,const TArray<FTestReplicationStateDescriptor_TestStructWithRefCArray> & Param3)
```

AST · строки 1429–1431

```
1430 Пустое тело функции.
```

<a id="sym-722847"></a>

## UTestReplicationStateDescriptor_TestFunctionWithNotReplicatedNonPODParameters::FunctionWithNotReplicatedNonPODParameters_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1433 · function

```
void UTestReplicationStateDescriptor_TestFunctionWithNotReplicatedNonPODParameters::FunctionWithNotReplicatedNonPODParameters_Implementation(int Param0,bool Param1,int Param2,const TArray<FTestReplicationStateDescriptor_TestStructWithRefCArray> & Param3)
```

AST · строки 1433–1435

```
1434 Пустое тело функции.
```

<a id="sym-722848"></a>

## UTestReplicationStateDescriptor_TestClassWithCondition_InitialOnly::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1437 · function

```
void UTestReplicationStateDescriptor_TestClassWithCondition_InitialOnly::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1437–1441

```
1439 Вызывает DOREPLIFETIME(ThisClass, RegularInt)
1440 Вызывает DOREPLIFETIME_CONDITION(ThisClass, InitialOnlyInt, COND_InitialOnly)
```

<a id="sym-722849"></a>

## UTestReplicationStateDescriptor_TestClassWithCondition_ToOwner::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1443 · function

```
void UTestReplicationStateDescriptor_TestClassWithCondition_ToOwner::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1443–1447

```
1445 Вызывает DOREPLIFETIME(ThisClass, RegularInt)
1446 Вызывает DOREPLIFETIME_CONDITION(ThisClass, ToOwnerInt, COND_OwnerOnly)
```

<a id="sym-722850"></a>

## UTestReplicationStateDescriptor_TestClassWithCondition_SkipOwner::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1449 · function

```
void UTestReplicationStateDescriptor_TestClassWithCondition_SkipOwner::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1449–1453

```
1451 Вызывает DOREPLIFETIME(ThisClass, RegularInt)
1452 Вызывает DOREPLIFETIME_CONDITION(ThisClass, SkipOwnerInt, COND_SkipOwner)
```

<a id="sym-722851"></a>

## UTestReplicationStateDescriptor_TestClassWithCondition_InitialOrOwner::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1455 · function

```
void UTestReplicationStateDescriptor_TestClassWithCondition_InitialOrOwner::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1455–1459

```
1457 Вызывает DOREPLIFETIME(ThisClass, RegularInt)
1458 Вызывает DOREPLIFETIME_CONDITION(ThisClass, InitialOrOwnerInt, COND_InitialOrOwner)
```

<a id="sym-722852"></a>

## UTestReplicationStateDescriptor_TestClassWithCondition_LifetimeConditionals::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1461 · function

```
void UTestReplicationStateDescriptor_TestClassWithCondition_LifetimeConditionals::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1461–1469

```
1463 Вызывает DOREPLIFETIME(ThisClass, RegularInt)
1464 Вызывает DOREPLIFETIME_CONDITION(ThisClass, SimulatedOnlyInt, COND_SimulatedOnly)
1465 Вызывает DOREPLIFETIME_CONDITION(ThisClass, AutonomousOnlyInt, COND_AutonomousOnly)
1466 Вызывает DOREPLIFETIME_CONDITION(ThisClass, SimulatedOrPhysicsInt, COND_SimulatedOrPhysics)
1467 Вызывает DOREPLIFETIME_CONDITION(ThisClass, SimulatedOnlyNoReplayInt, COND_SimulatedOnlyNoReplay)
1468 Вызывает DOREPLIFETIME_CONDITION(ThisClass, SimulatedOrPhysicsNoReplayInt, COND_SimulatedOrPhysicsNoReplay)
```

<a id="sym-722853"></a>

## UTestReplicationStateDescriptor_TestClassWithCondition_CustomConditionals::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1471 · function

```
void UTestReplicationStateDescriptor_TestClassWithCondition_CustomConditionals::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1471–1478

```
1473 Вызывает DOREPLIFETIME(ThisClass, RegularInt1)
1474 Вызывает DOREPLIFETIME(ThisClass, RegularInt2)
1475 Вызывает DOREPLIFETIME(ThisClass, RegularInt3)
1476 Вызывает DOREPLIFETIME_CONDITION(ThisClass, CustomConditionInt, COND_Custom)
1477 Вызывает DOREPLIFETIME(ThisClass, RegularInt4)
```

<a id="sym-722854"></a>

## UTestReplicationStateDescriptor_TestClassWithCondition_Never::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1480 · function

```
void UTestReplicationStateDescriptor_TestClassWithCondition_Never::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1480–1484

```
1482 Вызывает DOREPLIFETIME(ThisClass, RegularInt1)
1483 Вызывает DISABLE_REPLICATED_PROPERTY(ThisClass, NeverReplicateInt)
```

<a id="sym-722855"></a>

## UTestReplicationStateDescriptor_TestClassWithNotFullyReplicatedStructAndArrays::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1486 · function

```
void UTestReplicationStateDescriptor_TestClassWithNotFullyReplicatedStructAndArrays::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1486–1490

```
1488 Вызывает DOREPLIFETIME(ThisClass, TArrayOfNotFullyReplicatedStruct)
1489 Вызывает DOREPLIFETIME(ThisClass, StructWithArrayOfNotFullyReplicatedStruct)
```

<a id="sym-722856"></a>

## UTestReplicationStateDescriptor_TestClassWithFullyReplicatedStructAndArrays::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1492 · function

```
void UTestReplicationStateDescriptor_TestClassWithFullyReplicatedStructAndArrays::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1492–1496

```
1494 Вызывает DOREPLIFETIME(ThisClass, TArrayOfFullyReplicatedStruct)
1495 Вызывает DOREPLIFETIME(ThisClass, StructWithArrayOfFullyReplicatedStruct)
```

<a id="sym-722857"></a>

## UTestReplicationStateDescriptor_TestClassWithFieldPathProperty::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1498 · function

```
void UTestReplicationStateDescriptor_TestClassWithFieldPathProperty::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление DOREPLIFETIME с аргументами ThisClass, FieldPathProperty. Сам вызов записан как отдельная инструкция.

AST · строки 1498–1501

```
1500 Вызывает DOREPLIFETIME(ThisClass, FieldPathProperty)
```

<a id="sym-722858"></a>

## UTestReplicationStateDescriptor_TestClassWithRemoteObjectReferenceProperty::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1503 · function

```
void UTestReplicationStateDescriptor_TestClassWithRemoteObjectReferenceProperty::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

Передаёт управление Super::GetLifetimeReplicatedProps с аргументами OutLifetimeProps. Сам вызов записан как отдельная инструкция.

AST · строки 1503–1506

```
1505 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
```

<a id="sym-722859"></a>

## UTestReplicationStateDescriptor_TestClassWithOnlyPushBasedProperties::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1508 · function

```
void UTestReplicationStateDescriptor_TestClassWithOnlyPushBasedProperties::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1508–1515

```
1510 Объявляет — FDoRepLifetimeParams LifetimeParams;
1511 Записывает в LifetimeParams.bIsPushBased значение true
1512 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntPushBasedA, LifetimeParams)
1513 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntPushBasedB, LifetimeParams)
1514 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntPushBasedC, LifetimeParams)
```

<a id="sym-722860"></a>

## UTestReplicationStateDescriptor_TestClassWithOnlyPropertiesThatNeverReplicates::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1517 · function

```
void UTestReplicationStateDescriptor_TestClassWithOnlyPropertiesThatNeverReplicates::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1517–1525

```
1519 Объявляет — FDoRepLifetimeParams LifetimeParams;
1520 Записывает в LifetimeParams.bIsPushBased значение false
1521 Записывает в LifetimeParams.Condition значение COND_Never
1522 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntNeverReplicatesA, LifetimeParams)
1523 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntNeverReplicatesB, LifetimeParams)
1524 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntNeverReplicatesC, LifetimeParams)
```

<a id="sym-722861"></a>

## UTestReplicationStateDescriptor_TestClassWithPushBasedPropertiesAndNeverReplicatedProperties::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1527 · function

```
void UTestReplicationStateDescriptor_TestClassWithPushBasedPropertiesAndNeverReplicatedProperties::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1527–1541

```
1529 Объявляет — FDoRepLifetimeParams LifetimeParams;
1530 Записывает в LifetimeParams.bIsPushBased значение true
1531 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntPushBasedA, LifetimeParams)
1532 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntPushBasedB, LifetimeParams)
1533 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntPushBasedC, LifetimeParams)
1536 Записывает в LifetimeParams.bIsPushBased значение false
1537 Записывает в LifetimeParams.Condition значение COND_Never
1538 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntNeverReplicatesA, LifetimeParams)
1539 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntNeverReplicatesB, LifetimeParams)
1540 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntNeverReplicatesC, LifetimeParams)
```

<a id="sym-722862"></a>

## UTestReplicationStateDescriptor_TestClassWithPushBasedPropertiesAndNeverReplicatedPropertiesAndFunctions::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1543 · function

```
void UTestReplicationStateDescriptor_TestClassWithPushBasedPropertiesAndNeverReplicatedPropertiesAndFunctions::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1543–1557

```
1545 Объявляет — FDoRepLifetimeParams LifetimeParams;
1546 Записывает в LifetimeParams.bIsPushBased значение true
1547 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntPushBasedA, LifetimeParams)
1548 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntPushBasedB, LifetimeParams)
1549 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntPushBasedC, LifetimeParams)
1552 Записывает в LifetimeParams.bIsPushBased значение false
1553 Записывает в LifetimeParams.Condition значение COND_Never
1554 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntNeverReplicatesA, LifetimeParams)
1555 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntNeverReplicatesB, LifetimeParams)
1556 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntNeverReplicatesC, LifetimeParams)
```

<a id="sym-722863"></a>

## UTestReplicationStateDescriptor_TestClassWithPushBasedPropertiesAndNeverReplicatedPropertiesAndFunctions::ClientUnrealiableFunction_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1559 · function

```
void UTestReplicationStateDescriptor_TestClassWithPushBasedPropertiesAndNeverReplicatedPropertiesAndFunctions::ClientUnrealiableFunction_Implementation(int32 Param)
```

AST · строки 1559–1561

```
1560 Пустое тело функции.
```

<a id="sym-722864"></a>

## UTestReplicationStateDescriptor_TestClassWithPushBasedPropertiesAndNeverReplicatedPropertiesAndFunctions::ServerReliableFunction_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1563 · function

```
void UTestReplicationStateDescriptor_TestClassWithPushBasedPropertiesAndNeverReplicatedPropertiesAndFunctions::ServerReliableFunction_Implementation(int32 Param)
```

AST · строки 1563–1565

```
1564 Пустое тело функции.
```

<a id="sym-722865"></a>

## UTestReplicationStateDescriptor_TestClassWithPushBasedAndNonPushBasedProperties::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1567 · function

```
void UTestReplicationStateDescriptor_TestClassWithPushBasedAndNonPushBasedProperties::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1567–1580

```
1569 Объявляет — FDoRepLifetimeParams LifetimeParams;
1570 Записывает в LifetimeParams.bIsPushBased значение true
1571 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntPushBasedA, LifetimeParams)
1572 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntPushBasedB, LifetimeParams)
1573 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntPushBasedC, LifetimeParams)
1576 Записывает в LifetimeParams.bIsPushBased значение false
1577 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntNotPushBasedA, LifetimeParams)
1578 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntNotPushBasedB, LifetimeParams)
1579 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ThisClass, IntNotPushBasedC, LifetimeParams)
```

<a id="sym-722866"></a>

## UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::Serialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1599 · function

```
void UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

AST · строки 1599–1601

```
1600 Пустое тело функции.
```

<a id="sym-722867"></a>

## UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::Deserialize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1603 · function

```
void UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

AST · строки 1603–1605

```
1604 Пустое тело функции.
```

<a id="sym-722868"></a>

## UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::Quantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1607 · function

```
void UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs &)
```

AST · строки 1607–1609

```
1608 Пустое тело функции.
```

<a id="sym-722869"></a>

## UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::Dequantize

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1611 · function

```
void UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs &)
```

AST · строки 1611–1613

```
1612 Пустое тело функции.
```

<a id="sym-722870"></a>

## UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::IsEqual

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1615 · function

```
bool UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1615–1618

```
1617 Возвращает true
```

<a id="sym-722871"></a>

## UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::Apply

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1620 · function

```
void UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::Apply(FNetSerializationContext &,const FNetApplyArgs &)
```

AST · строки 1620–1622

```
1621 Пустое тело функции.
```

<a id="sym-722872"></a>

## UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1628 · prototype

```
UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0723.md#sym-722876)

<a id="sym-722873"></a>

## UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1631 · prototype

```
void UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0723.md#sym-722877)

<a id="sym-722874"></a>

## UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::FNetSerializerRegistryDelegates::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1634 · prototype

```
UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::FNetSerializerRegistryDelegates::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(TestReplicationStateDescriptor_StructWithCustomSerializerWithApply,FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-722875"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1639 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-722876"></a>

## UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1641 · function

```
UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами TestReplicationStateDescriptor_StructWithCustomSerializerWithApply. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1641–1644

```
1643 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(TestReplicationStateDescriptor_StructWithCustomSerializerWithApply)
```

<a id="sym-722877"></a>

## UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.cpp, строка 1646 · function

```
void UE::Net::FTestReplicationStateDescriptor_StructWithCustomSerializerWithApplyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами TestReplicationStateDescriptor_StructWithCustomSerializerWithApply. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1646–1649

```
1648 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(TestReplicationStateDescriptor_StructWithCustomSerializerWithApply)
```

<a id="sym-722878"></a>

## UTestReplicationStateDescriptor_TestClass::UTestReplicationStateDescriptor_TestClass

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 91 · function

```
UTestReplicationStateDescriptor_TestClass::UTestReplicationStateDescriptor_TestClass()
```

AST · строки 91–91

```
91 Инициализирует — : UObject()
91 Пустое тело функции.
```

<a id="sym-722879"></a>

## UTestReplicationStateDescriptor_TestClassWithInheritance::UTestReplicationStateDescriptor_TestClassWithInheritance

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 121 · function

```
UTestReplicationStateDescriptor_TestClassWithInheritance::UTestReplicationStateDescriptor_TestClassWithInheritance()
```

AST · строки 121–121

```
121 Инициализирует — : UTestReplicationStateDescriptor_TestClass()
121 Пустое тело функции.
```

<a id="sym-722880"></a>

## UTestReplicationStateDescriptor_TestClassWithNonReplicatedData::UTestReplicationStateDescriptor_TestClassWithNonReplicatedData

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 136 · function

```
UTestReplicationStateDescriptor_TestClassWithNonReplicatedData::UTestReplicationStateDescriptor_TestClassWithNonReplicatedData()
```

AST · строки 136–136

```
136 Инициализирует — : UObject()
136 Пустое тело функции.
```

<a id="sym-722881"></a>

## UTestReplicationStateDescriptor_TestClassWithReplicatedStruct::UTestReplicationStateDescriptor_TestClassWithReplicatedStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 169 · function

```
UTestReplicationStateDescriptor_TestClassWithReplicatedStruct::UTestReplicationStateDescriptor_TestClassWithReplicatedStruct()
```

AST · строки 169–169

```
169 Инициализирует — : UObject()
169 Пустое тело функции.
```

<a id="sym-722882"></a>

## UTestReplicationStateDescriptor_TestClassWithTArray::UTestReplicationStateDescriptor_TestClassWithTArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 181 · function

```
UTestReplicationStateDescriptor_TestClassWithTArray::UTestReplicationStateDescriptor_TestClassWithTArray()
```

AST · строки 181–181

```
181 Инициализирует — : UObject()
181 Пустое тело функции.
```

<a id="sym-722883"></a>

## UTestReplicationStateDescriptor_TestClassWithStructWithTArray::UTestReplicationStateDescriptor_TestClassWithStructWithTArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 196 · function

```
UTestReplicationStateDescriptor_TestClassWithStructWithTArray::UTestReplicationStateDescriptor_TestClassWithStructWithTArray()
```

AST · строки 196–196

```
196 Инициализирует — : UObject()
196 Пустое тело функции.
```

<a id="sym-722884"></a>

## UTestReplicationStateDescriptor_TestClassWithCArray::UTestReplicationStateDescriptor_TestClassWithCArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 211 · function

```
UTestReplicationStateDescriptor_TestClassWithCArray::UTestReplicationStateDescriptor_TestClassWithCArray()
```

AST · строки 211–211

```
211 Инициализирует — : UObject()
211 Пустое тело функции.
```

<a id="sym-722885"></a>

## UTestReplicationStateDescriptor_TestClassWithStructWithCArray::UTestReplicationStateDescriptor_TestClassWithStructWithCArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 235 · function

```
UTestReplicationStateDescriptor_TestClassWithStructWithCArray::UTestReplicationStateDescriptor_TestClassWithStructWithCArray()
```

AST · строки 235–235

```
235 Инициализирует — : UObject()
235 Пустое тело функции.
```

<a id="sym-722886"></a>

## UTestReplicationStateDescriptor_TestClassWithEnums::UTestReplicationStateDescriptor_TestClassWithEnums

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 255 · function

```
UTestReplicationStateDescriptor_TestClassWithEnums::UTestReplicationStateDescriptor_TestClassWithEnums()
```

AST · строки 255–255

```
255 Инициализирует — : UObject()
255 Пустое тело функции.
```

<a id="sym-722887"></a>

## UTestReplicationStateDescriptor_TestClassWithRoleAndRemoteRole::UTestReplicationStateDescriptor_TestClassWithRoleAndRemoteRole

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 298 · function

```
UTestReplicationStateDescriptor_TestClassWithRoleAndRemoteRole::UTestReplicationStateDescriptor_TestClassWithRoleAndRemoteRole()
```

AST · строки 298–298

```
298 Инициализирует — : UObject()
298 Пустое тело функции.
```

<a id="sym-722888"></a>

## UTestReplicationStateDescriptor_TestClassWithManyRoles::UTestReplicationStateDescriptor_TestClassWithManyRoles

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 313 · function

```
UTestReplicationStateDescriptor_TestClassWithManyRoles::UTestReplicationStateDescriptor_TestClassWithManyRoles()
```

AST · строки 313–313

```
313 Инициализирует — : UObject()
313 Пустое тело функции.
```

<a id="sym-722889"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::UTestReplicationStateDescriptor_TestClassWithRPCs

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 331 · function

```
UTestReplicationStateDescriptor_TestClassWithRPCs::UTestReplicationStateDescriptor_TestClassWithRPCs()
```

AST · строки 331–331

```
331 Инициализирует — : UObject()
331 Пустое тело функции.
```

<a id="sym-722890"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnServerWithPrimitiveArgs

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 337 · prototype

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnServerWithPrimitiveArgs(bool bBool,int InInt)
```

Явное объявление · строки 337–337

```
337 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется UnreliableRPCOnServerWithPrimitiveArgs_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0723.md#sym-722838)

<a id="sym-722891"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnServerWithPrimitiveArgs_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 338 · prototype

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnServerWithPrimitiveArgs_Implementation(bool bBool,int InInt)
```

[Разбор связанной реализации](symbols-0723.md#sym-722838)

<a id="sym-722892"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnClientWithPrimitiveArgs

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 341 · prototype

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnClientWithPrimitiveArgs(bool bBool,FVector Vector)
```

Явное объявление · строки 341–341

```
341 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется UnreliableRPCOnClientWithPrimitiveArgs_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0723.md#sym-722839)

<a id="sym-722893"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnClientWithPrimitiveArgs_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 342 · prototype

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnClientWithPrimitiveArgs_Implementation(bool bBool,FVector Vector)
```

[Разбор связанной реализации](symbols-0723.md#sym-722839)

<a id="sym-722894"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnServerWithComplexArgs

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 345 · prototype

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnServerWithComplexArgs(const TArray<bool> & Array,bool bMessingWithAlignment,const FTestReplicationStateDescriptor_TestStructWithTArray & Struct)
```

Явное объявление · строки 345–345

```
345 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется UnreliableRPCOnServerWithComplexArgs_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0723.md#sym-722840)

<a id="sym-722895"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnServerWithComplexArgs_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 346 · prototype

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableRPCOnServerWithComplexArgs_Implementation(const TArray<bool> & Array,bool bMessingWithAlignment,const FTestReplicationStateDescriptor_TestStructWithTArray & Struct)
```

[Разбор связанной реализации](symbols-0723.md#sym-722840)

<a id="sym-722896"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::ReliableMulticastRPCWithComplexArgs

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 349 · prototype

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::ReliableMulticastRPCWithComplexArgs(bool bMessingWithAlignment,const FTestReplicationStateDescriptor_TestStructWithTArray & Struct) const
```

Явное объявление · строки 349–349

```
349 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется ReliableMulticastRPCWithComplexArgs_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0723.md#sym-722841)

<a id="sym-722897"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::ReliableMulticastRPCWithComplexArgs_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 350 · prototype

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::ReliableMulticastRPCWithComplexArgs_Implementation(bool bMessingWithAlignment,const FTestReplicationStateDescriptor_TestStructWithTArray & Struct) const
```

[Разбор связанной реализации](symbols-0723.md#sym-722841)

<a id="sym-722898"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableVirtualFunction

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 353 · prototype

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableVirtualFunction()
```

Явное объявление · строки 353–353

```
353 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется UnreliableVirtualFunction_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0723.md#sym-722842)

<a id="sym-722899"></a>

## UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableVirtualFunction_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 354 · prototype

```
void UTestReplicationStateDescriptor_TestClassWithRPCs::UnreliableVirtualFunction_Implementation()
```

[Разбор связанной реализации](symbols-0723.md#sym-722842)

<a id="sym-722900"></a>

## UTestReplicationStateDescriptor_InheritedTestClassWithRPCs::UnreliableVirtualFunction_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 363 · prototype

```
void UTestReplicationStateDescriptor_InheritedTestClassWithRPCs::UnreliableVirtualFunction_Implementation()
```

[Разбор связанной реализации](symbols-0723.md#sym-722843)

<a id="sym-722901"></a>

## UTestReplicationStateDescriptor_InheritedTestClassWithRPCs::AnotherRPC

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 366 · prototype

```
void UTestReplicationStateDescriptor_InheritedTestClassWithRPCs::AnotherRPC()
```

Явное объявление · строки 366–366

```
366 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется AnotherRPC_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0723.md#sym-722844)

<a id="sym-722902"></a>

## UTestReplicationStateDescriptor_InheritedTestClassWithRPCs::AnotherRPC_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 367 · prototype

```
void UTestReplicationStateDescriptor_InheritedTestClassWithRPCs::AnotherRPC_Implementation()
```

[Разбор связанной реализации](symbols-0723.md#sym-722844)

<a id="sym-722903"></a>

## UTestReplicationStateDescriptor_TestClassWithRef::UTestReplicationStateDescriptor_TestClassWithRef

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 408 · function

```
UTestReplicationStateDescriptor_TestClassWithRef::UTestReplicationStateDescriptor_TestClassWithRef()
```

AST · строки 408–408

```
408 Инициализирует — : UObject()
408 Пустое тело функции.
```

<a id="sym-722904"></a>

## UTestReplicationStateDescriptor_TestClassWithRefInStruct::UTestReplicationStateDescriptor_TestClassWithRefInStruct

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 420 · function

```
UTestReplicationStateDescriptor_TestClassWithRefInStruct::UTestReplicationStateDescriptor_TestClassWithRefInStruct()
```

AST · строки 420–420

```
420 Инициализирует — : UObject()
420 Пустое тело функции.
```

<a id="sym-722905"></a>

## UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedCArray::UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedCArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 432 · function

```
UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedCArray::UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedCArray()
```

AST · строки 432–432

```
432 Инициализирует — : UObject()
432 Пустое тело функции.
```

<a id="sym-722906"></a>

## UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedTArray::UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedTArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 444 · function

```
UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedTArray::UTestReplicationStateDescriptor_TestClassWithRefInStructWithNestedTArray()
```

AST · строки 444–444

```
444 Инициализирует — : UObject()
444 Пустое тело функции.
```

<a id="sym-722907"></a>

## UTestReplicationStateDescriptor_TestClassWithRefInCArray::UTestReplicationStateDescriptor_TestClassWithRefInCArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 460 · function

```
UTestReplicationStateDescriptor_TestClassWithRefInCArray::UTestReplicationStateDescriptor_TestClassWithRefInCArray()
```

AST · строки 460–460

```
460 Инициализирует — : UObject()
460 Пустое тело функции.
```

<a id="sym-722908"></a>

## UTestReplicationStateDescriptor_TestClassWithRefInTArray::UTestReplicationStateDescriptor_TestClassWithRefInTArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 472 · function

```
UTestReplicationStateDescriptor_TestClassWithRefInTArray::UTestReplicationStateDescriptor_TestClassWithRefInTArray()
```

AST · строки 472–472

```
472 Инициализирует — : UObject()
472 Пустое тело функции.
```

<a id="sym-722909"></a>

## UTestReplicationStateDescriptor_TestClassWithRefInStructCArray::UTestReplicationStateDescriptor_TestClassWithRefInStructCArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 489 · function

```
UTestReplicationStateDescriptor_TestClassWithRefInStructCArray::UTestReplicationStateDescriptor_TestClassWithRefInStructCArray()
```

AST · строки 489–489

```
489 Инициализирует — : UObject()
489 Пустое тело функции.
```

<a id="sym-722910"></a>

## UTestReplicationStateDescriptor_TestClassWithRefInStructTArray::UTestReplicationStateDescriptor_TestClassWithRefInStructTArray

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 506 · function

```
UTestReplicationStateDescriptor_TestClassWithRefInStructTArray::UTestReplicationStateDescriptor_TestClassWithRefInStructTArray()
```

AST · строки 506–506

```
506 Инициализирует — : UObject()
506 Пустое тело функции.
```

<a id="sym-722911"></a>

## UTestReplicationStateDescriptor_TestFunctionWithPODParameters::FunctionWithPODParameters

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 519 · prototype

```
void UTestReplicationStateDescriptor_TestFunctionWithPODParameters::FunctionWithPODParameters(int Param0,bool Param1,int Param2)
```

Явное объявление · строки 519–519

```
519 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется FunctionWithPODParameters_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0723.md#sym-722845)

<a id="sym-722912"></a>

## UTestReplicationStateDescriptor_TestFunctionWithPODParameters::FunctionWithPODParameters_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 520 · prototype

```
void UTestReplicationStateDescriptor_TestFunctionWithPODParameters::FunctionWithPODParameters_Implementation(int Param0,bool Param1,int Param2)
```

[Разбор связанной реализации](symbols-0723.md#sym-722845)

<a id="sym-722913"></a>

## UTestReplicationStateDescriptor_TestFunctionWithNonPODParameters::FunctionWithNonPODParameters

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 530 · prototype

```
void UTestReplicationStateDescriptor_TestFunctionWithNonPODParameters::FunctionWithNonPODParameters(int Param0,bool Param1,int Param2,const TArray<FTestReplicationStateDescriptor_TestStructWithRefCArray> & Param3)
```

Явное объявление · строки 530–530

```
530 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется FunctionWithNonPODParameters_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0723.md#sym-722846)

<a id="sym-722914"></a>

## UTestReplicationStateDescriptor_TestFunctionWithNonPODParameters::FunctionWithNonPODParameters_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 531 · prototype

```
void UTestReplicationStateDescriptor_TestFunctionWithNonPODParameters::FunctionWithNonPODParameters_Implementation(int Param0,bool Param1,int Param2,const TArray<FTestReplicationStateDescriptor_TestStructWithRefCArray> & Param3)
```

[Разбор связанной реализации](symbols-0723.md#sym-722846)

<a id="sym-722915"></a>

## UTestReplicationStateDescriptor_TestFunctionWithNotReplicatedNonPODParameters::FunctionWithNotReplicatedNonPODParameters

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 542 · prototype

```
void UTestReplicationStateDescriptor_TestFunctionWithNotReplicatedNonPODParameters::FunctionWithNotReplicatedNonPODParameters(int Param0,bool Param1,int Param2,const TArray<FTestReplicationStateDescriptor_TestStructWithRefCArray> & NotReplicatedParam3)
```

Комментарий исходника

```
Currently some features such as not replicating all parameters isn't allowed on regular RPCs
```

<a id="sym-722916"></a>

## UTestReplicationStateDescriptor_TestFunctionWithNotReplicatedNonPODParameters::FunctionWithNotReplicatedNonPODParameters_Implementation

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 543 · prototype

```
void UTestReplicationStateDescriptor_TestFunctionWithNotReplicatedNonPODParameters::FunctionWithNotReplicatedNonPODParameters_Implementation(int Param0,bool Param1,int Param2,const TArray<FTestReplicationStateDescriptor_TestStructWithRefCArray> & NotReplicatedParam3)
```

[Разбор связанной реализации](symbols-0723.md#sym-722847)

<a id="sym-722917"></a>

## UTestReplicationStateDescriptor_TestClassWithCondition_InitialOnly::UTestReplicationStateDescriptor_TestClassWithCondition_InitialOnly

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 553 · function

```
UTestReplicationStateDescriptor_TestClassWithCondition_InitialOnly::UTestReplicationStateDescriptor_TestClassWithCondition_InitialOnly()
```

AST · строки 553–553

```
553 Инициализирует — : UObject()
553 Пустое тело функции.
```

<a id="sym-722918"></a>

## UTestReplicationStateDescriptor_TestClassWithCondition_ToOwner::UTestReplicationStateDescriptor_TestClassWithCondition_ToOwner

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 568 · function

```
UTestReplicationStateDescriptor_TestClassWithCondition_ToOwner::UTestReplicationStateDescriptor_TestClassWithCondition_ToOwner()
```

AST · строки 568–568

```
568 Инициализирует — : UObject()
568 Пустое тело функции.
```

<a id="sym-722919"></a>

## UTestReplicationStateDescriptor_TestClassWithCondition_SkipOwner::UTestReplicationStateDescriptor_TestClassWithCondition_SkipOwner

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 583 · function

```
UTestReplicationStateDescriptor_TestClassWithCondition_SkipOwner::UTestReplicationStateDescriptor_TestClassWithCondition_SkipOwner()
```

AST · строки 583–583

```
583 Инициализирует — : UObject()
583 Пустое тело функции.
```

<a id="sym-722920"></a>

## UTestReplicationStateDescriptor_TestClassWithCondition_InitialOrOwner::UTestReplicationStateDescriptor_TestClassWithCondition_InitialOrOwner

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 598 · function

```
UTestReplicationStateDescriptor_TestClassWithCondition_InitialOrOwner::UTestReplicationStateDescriptor_TestClassWithCondition_InitialOrOwner()
```

AST · строки 598–598

```
598 Инициализирует — : UObject()
598 Пустое тело функции.
```

<a id="sym-722921"></a>

## UTestReplicationStateDescriptor_TestClassWithCondition_LifetimeConditionals::UTestReplicationStateDescriptor_TestClassWithCondition_LifetimeConditionals

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 613 · function

```
UTestReplicationStateDescriptor_TestClassWithCondition_LifetimeConditionals::UTestReplicationStateDescriptor_TestClassWithCondition_LifetimeConditionals()
```

AST · строки 613–613

```
613 Инициализирует — : UObject()
613 Пустое тело функции.
```

<a id="sym-722922"></a>

## UTestReplicationStateDescriptor_TestClassWithCondition_CustomConditionals::UTestReplicationStateDescriptor_TestClassWithCondition_CustomConditionals

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 640 · function

```
UTestReplicationStateDescriptor_TestClassWithCondition_CustomConditionals::UTestReplicationStateDescriptor_TestClassWithCondition_CustomConditionals()
```

AST · строки 640–640

```
640 Инициализирует — : UObject()
640 Пустое тело функции.
```

<a id="sym-722923"></a>

## UTestReplicationStateDescriptor_TestClassWithCondition_Never::UTestReplicationStateDescriptor_TestClassWithCondition_Never

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 664 · function

```
UTestReplicationStateDescriptor_TestClassWithCondition_Never::UTestReplicationStateDescriptor_TestClassWithCondition_Never()
```

AST · строки 664–664

```
664 Инициализирует — : UObject()
664 Пустое тело функции.
```

<a id="sym-722924"></a>

## UTestReplicationStateDescriptor_TestClassWithNotFullyReplicatedStructAndArrays::UTestReplicationStateDescriptor_TestClassWithNotFullyReplicatedStructAndArrays

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 745 · function

```
UTestReplicationStateDescriptor_TestClassWithNotFullyReplicatedStructAndArrays::UTestReplicationStateDescriptor_TestClassWithNotFullyReplicatedStructAndArrays()
```

AST · строки 745–745

```
745 Инициализирует — : UObject()
745 Пустое тело функции.
```

<a id="sym-722925"></a>

## UTestReplicationStateDescriptor_TestClassWithFullyReplicatedStructAndArrays::UTestReplicationStateDescriptor_TestClassWithFullyReplicatedStructAndArrays

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 760 · function

```
UTestReplicationStateDescriptor_TestClassWithFullyReplicatedStructAndArrays::UTestReplicationStateDescriptor_TestClassWithFullyReplicatedStructAndArrays()
```

AST · строки 760–760

```
760 Инициализирует — : UObject()
760 Пустое тело функции.
```

<a id="sym-722926"></a>

## UTestReplicationStateDescriptor_TestClassWithFieldPathProperty::UTestReplicationStateDescriptor_TestClassWithFieldPathProperty

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 775 · function

```
UTestReplicationStateDescriptor_TestClassWithFieldPathProperty::UTestReplicationStateDescriptor_TestClassWithFieldPathProperty()
```

AST · строки 775–775

```
775 Инициализирует — : UObject()
775 Пустое тело функции.
```

<a id="sym-722927"></a>

## UTestReplicationStateDescriptor_TestClassWithRemoteObjectReferenceProperty::UTestReplicationStateDescriptor_TestClassWithRemoteObjectReferenceProperty

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 787 · function

```
UTestReplicationStateDescriptor_TestClassWithRemoteObjectReferenceProperty::UTestReplicationStateDescriptor_TestClassWithRemoteObjectReferenceProperty()
```

AST · строки 787–787

```
787 Инициализирует — : UObject()
787 Пустое тело функции.
```

<a id="sym-722928"></a>

## UTestReplicationStateDescriptor_TestClassWithRemoteObjectReferenceProperty::GetLifetimeReplicatedProps

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 789 · prototype

```
void UTestReplicationStateDescriptor_TestClassWithRemoteObjectReferenceProperty::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0723.md#sym-722858)

<a id="sym-722929"></a>

## UTestReplicationStateDescriptor_TestClassWithPushBasedPropertiesAndNeverReplicatedPropertiesAndFunctions::ClientUnrealiableFunction

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 859 · prototype

```
void UTestReplicationStateDescriptor_TestClassWithPushBasedPropertiesAndNeverReplicatedPropertiesAndFunctions::ClientUnrealiableFunction(int32 Param)
```

Явное объявление · строки 859–859

```
859 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientUnrealiableFunction_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0723.md#sym-722863)

<a id="sym-722930"></a>

## UTestReplicationStateDescriptor_TestClassWithPushBasedPropertiesAndNeverReplicatedPropertiesAndFunctions::ServerReliableFunction

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationState/TestReplicationStateDescriptorBuilder.h, строка 862 · prototype

```
void UTestReplicationStateDescriptor_TestClassWithPushBasedPropertiesAndNeverReplicatedPropertiesAndFunctions::ServerReliableFunction(int32 Param)
```

Явное объявление · строки 862–862

```
862 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerReliableFunction_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0723.md#sym-722864)

<a id="sym-722931"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 20 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,ToOwnerStateIsReplicatedToOwner)
```

AST · строки 20–52

```
23 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
26 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
27 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
28 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
29 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
32 Записывает в ServerObject->ConnectionFilteredComponents[0]->ToOwnerA значение 13
33 Записывает в ServerObject->ConnectionFilteredComponents[0]->ToOwnerB значение 37
34 Записывает в ServerObject->ConnectionFilteredComponents[0]->ReplayOrOwner значение 47
37 Вызывает Server->ReplicationSystem->SetOwningNetConnection(ServerObject->NetRefHandle, Client->ConnectionIdOnServer)
40 Вызывает Server->NetUpdate()
41 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
42 Вызывает Server->PostSendUpdate()
45 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
46 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
49 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->ToOwnerA, ServerObject->ConnectionFilteredComponents[0]->ToOwnerA)
50 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->ToOwnerB, ServerObject->ConnectionFilteredComponents[0]->ToOwnerB)
51 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->ReplayOrOwner, ServerObject->ConnectionFilteredComponents[0]->ReplayOrOwner)
```

<a id="sym-722932"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 54 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,ToOwnerStateIsNotReplicatedToNonOwner)
```

AST · строки 54–85

```
57 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
60 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
61 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
62 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
63 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
66 Записывает в ServerObject->ConnectionFilteredComponents[0]->ToOwnerA значение 13
67 Записывает в ServerObject->ConnectionFilteredComponents[0]->ToOwnerB значение 37
68 Записывает в ServerObject->ConnectionFilteredComponents[0]->ReplayOrOwner значение 47
73 Вызывает Server->NetUpdate()
74 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
75 Вызывает Server->PostSendUpdate()
78 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
79 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
82 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->ToOwnerA, 0)
83 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->ToOwnerB, 0)
84 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->ReplayOrOwner, 0)
```

<a id="sym-722933"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 87 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,SkipOwnerStateIsNotReplicatedToOwner)
```

AST · строки 87–117

```
90 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
93 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
94 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
95 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
96 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
99 Записывает в ServerObject->ConnectionFilteredComponents[0]->SkipOwnerA значение 13
100 Записывает в ServerObject->ConnectionFilteredComponents[0]->SkipOwnerB значение 37
103 Вызывает Server->ReplicationSystem->SetOwningNetConnection(ServerObject->NetRefHandle, Client->ConnectionIdOnServer)
106 Вызывает Server->NetUpdate()
107 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
108 Вызывает Server->PostSendUpdate()
111 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
112 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
115 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SkipOwnerA, 0)
116 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SkipOwnerB, 0)
```

<a id="sym-722934"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 119 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,SkipOwnerStateIsReplicatedToNonOwner)
```

AST · строки 119–148

```
122 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
125 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
126 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
127 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
128 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
131 Записывает в ServerObject->ConnectionFilteredComponents[0]->SkipOwnerA значение 13
132 Записывает в ServerObject->ConnectionFilteredComponents[0]->SkipOwnerB значение 37
137 Вызывает Server->NetUpdate()
138 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
139 Вызывает Server->PostSendUpdate()
142 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
143 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
146 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SkipOwnerA, ServerObject->ConnectionFilteredComponents[0]->SkipOwnerA)
147 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SkipOwnerB, ServerObject->ConnectionFilteredComponents[0]->SkipOwnerB)
```

<a id="sym-722935"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 150 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,SimulatedIsReplicatedToSimulated)
```

AST · строки 150–183

```
153 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
156 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
157 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
158 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
159 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
162 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt значение 13
163 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt значение 37
164 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt значение 47
165 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt значение 11
170 Вызывает Server->NetUpdate()
171 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
172 Вызывает Server->PostSendUpdate()
175 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
176 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
179 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt)
180 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt)
181 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt)
182 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt)
```

<a id="sym-722936"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 185 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,SimulatedIsNotReplicatedToAutonomous)
```

AST · строки 185–219

```
188 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
191 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
192 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
193 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
194 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
197 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt значение 13
198 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt значение 37
199 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt значение 47
200 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt значение 11
203 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, Client->ConnectionIdOnServer, true)
206 Вызывает Server->NetUpdate()
207 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
208 Вызывает Server->PostSendUpdate()
211 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
212 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
215 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt, 0)
216 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt, 0)
217 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt, 0)
218 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt, 0)
```

<a id="sym-722937"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 221 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,AutonomousIsReplicatedToAutonomous)
```

AST · строки 221–249

```
224 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
227 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
228 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
229 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
230 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
233 Записывает в ServerObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt значение 13
236 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, Client->ConnectionIdOnServer, true)
239 Вызывает Server->NetUpdate()
240 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
241 Вызывает Server->PostSendUpdate()
244 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
245 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
248 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt, ServerObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt)
```

<a id="sym-722938"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 251 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,AutonomousIsNotReplicatedToSimulated)
```

AST · строки 251–281

```
254 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
256 Объявляет — FReplicationSystemTestClient* AutonomousClient = CreateClient();
259 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
260 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
261 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
262 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
265 Записывает в ServerObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt значение 13
268 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, AutonomousClient->ConnectionIdOnServer, true)
271 Вызывает Server->NetUpdate()
272 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
273 Вызывает Server->PostSendUpdate()
276 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
277 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
280 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt, 0)
```

<a id="sym-722939"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 283 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,SimulatedOrPhysicsIsReplicatedWhenPhysicsIsEnabled)
```

AST · строки 283–315

```
286 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
289 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
290 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
291 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
292 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
295 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt значение 37
296 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt значение 11
299 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, Client->ConnectionIdOnServer, true)
301 Вызывает Server->ReplicationSystem->SetReplicationCondition(ServerObject->NetRefHandle, EReplicationCondition::ReplicatePhysics, true)
304 Вызывает Server->NetUpdate()
305 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
306 Вызывает Server->PostSendUpdate()
309 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
310 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
313 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt)
314 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt)
```

<a id="sym-722940"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 317 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,SimulatedOrPhysicsIsNotReplicatedWhenPhysicsIsNotEnabled)
```

AST · строки 317–349

```
320 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
323 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
324 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
325 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
326 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
329 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt значение 37
330 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt значение 11
333 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, Client->ConnectionIdOnServer, true)
335 Вызывает Server->ReplicationSystem->SetReplicationCondition(ServerObject->NetRefHandle, EReplicationCondition::ReplicatePhysics, false)
338 Вызывает Server->NetUpdate()
339 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
340 Вызывает Server->PostSendUpdate()
343 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
344 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
347 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt, 0)
348 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt, 0)
```

<a id="sym-722941"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 351 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,CanToggleAutonomous)
```

AST · строки 351–396

```
354 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
357 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
358 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
359 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
360 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
363 Записывает в ServerObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt значение 13
366 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, Client->ConnectionIdOnServer, true)
369 Вызывает Server->NetUpdate()
370 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
371 Вызывает Server->PostSendUpdate()
374 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
375 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
378 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt, ServerObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt)
381 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, Client->ConnectionIdOnServer, false)
384 Записывает в ServerObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt значение 37
387 Объявляет — const int32 ExpectedAutonomousOnlyInt = ClientObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt;
390 Вызывает Server->NetUpdate()
391 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
392 Вызывает Server->PostSendUpdate()
395 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt, ExpectedAutonomousOnlyInt)
```

<a id="sym-722942"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 398 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,CanToggleSimulated)
```

AST · строки 398–457

```
401 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
404 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
405 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
406 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
407 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
412 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt значение 13
413 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt значение 37
414 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt значение 47
415 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt значение 11
418 Вызывает Server->NetUpdate()
419 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
420 Вызывает Server->PostSendUpdate()
423 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
424 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
427 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt)
428 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt)
429 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt)
430 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt)
433 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, Client->ConnectionIdOnServer, true)
436 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt значение 47
437 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt значение 11
438 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt значение 13
439 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt значение 37
442 Объявляет — const int32 ExpectedSimulatedOnlyInt = ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt;
443 Объявляет — const int32 ExpectedSimulatedOrPhysicsInt = ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt;
444 Объявляет — const int32 ExpectedSimulatedOnlyNoReplayInt = ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt;
445 Объявляет — const int32 ExpectedSimulatedOrPhysicsNoReplayInt = ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt;
448 Вызывает Server->NetUpdate()
449 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
450 Вызывает Server->PostSendUpdate()
453 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt, ExpectedSimulatedOnlyInt)
454 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt, ExpectedSimulatedOrPhysicsInt)
455 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt, ExpectedSimulatedOnlyNoReplayInt)
456 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt, ExpectedSimulatedOrPhysicsNoReplayInt)
```

<a id="sym-722943"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 459 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,CanMixConditions)
```

AST · строки 459–523

```
462 Объявляет — FReplicationSystemTestClient* ClientArray[] = {CreateClient(), CreateClient()};
463 Объявляет — constexpr uint32 AutonomousClientIndex = 1;
464 Объявляет — const uint32 AutonomousClientConnectionId = ClientArray[AutonomousClientIndex]->ConnectionIdOnServer;
467 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
468 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
469 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
470 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
473 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, AutonomousClientConnectionId, true)
475 Вызывает Server->ReplicationSystem->SetReplicationCondition(ServerObject->NetRefHandle, EReplicationCondition::ReplicatePhysics, true)
478 Записывает в ServerObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt значение 1
479 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt значение 13
480 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt значение 37
481 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt значение 47
482 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt значение 11
485 Вызывает Server->NetUpdate()
486 Перебор — for (FReplicationSystemTestClient* Client : ClientArray)
488   Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
490 Вызывает Server->PostSendUpdate()
493 Объявляет — const UTestReplicatedIrisObject* ClientObjectArray[sizeof(ClientArray)/sizeof(ClientArray[0])];
494 Перебор — for (FReplicationSystemTestClient*& Client : ClientArray)
496   Объявляет — const SIZE_T ClientIndex = &Client - ClientArray;
497   Записывает в ClientObjectArray[ClientIndex] значение Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle))
498   Вызывает UE_NET_ASSERT_NE(ClientObjectArray[ClientIndex], nullptr)
502 Перебор — for (FReplicationSystemTestClient*& Client : ClientArray)
504   Объявляет — const SIZE_T ClientIndex = &Client - ClientArray;
505   Объявляет — const UTestReplicatedIrisObject* ClientObject = ClientObjectArray[ClientIndex];
508   Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt)
509   Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt)
510   Если (Client->ConnectionIdOnServer == AutonomousClientConnectionId)
512     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt, ServerObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt)
513     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt, 0)
514     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt, 0)
516   Иначе
518     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt, 0)
519     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt)
520     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt)
```

<a id="sym-722944"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 525 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,CanSwitchAutonmousConnection)
```

AST · строки 525–614

```
528 Объявляет — FReplicationSystemTestClient* ClientArray[] = {CreateClient(), CreateClient()};
529 Объявляет — uint32 AutonomousClientIndex = 1;
530 Объявляет — uint32 AutonomousClientConnectionId = ClientArray[AutonomousClientIndex]->ConnectionIdOnServer;
533 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
534 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
535 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
536 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
539 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, AutonomousClientConnectionId, true)
542 Записывает в ServerObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt значение 1
543 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt значение 13
544 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt значение 37
545 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt значение 47
546 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt значение 11
549 Вызывает Server->NetUpdate()
550 Перебор — for (FReplicationSystemTestClient* Client : ClientArray)
552   Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
554 Вызывает Server->PostSendUpdate()
557 Объявляет — const UTestReplicatedIrisObject* ClientObjectArray[sizeof(ClientArray)/sizeof(ClientArray[0])];
558 Перебор — for (FReplicationSystemTestClient*& Client : ClientArray)
560   Объявляет — const SIZE_T ClientIndex = &Client - ClientArray;
561   Записывает в ClientObjectArray[ClientIndex] значение Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle))
562   Вызывает UE_NET_ASSERT_NE(ClientObjectArray[ClientIndex], nullptr)
566 Записывает в AutonomousClientIndex значение (AutonomousClientIndex + 1) % UE_ARRAY_COUNT(ClientArray)
567 Записывает в AutonomousClientConnectionId значение ClientArray[AutonomousClientIndex]->ConnectionIdOnServer
568 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, AutonomousClientConnectionId, true)
571 Записывает в ServerObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt значение 1+1
572 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt значение 13+1
573 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt значение 37+1
574 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt значение 47+1
575 Записывает в ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt значение 11+1
578 Вызывает Server->NetUpdate()
579 Перебор — for (FReplicationSystemTestClient* Client : ClientArray)
581   Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
583 Вызывает Server->PostSendUpdate()
586 Перебор — for (FReplicationSystemTestClient*& Client : ClientArray)
588   Объявляет — const SIZE_T ClientIndex = &Client - ClientArray;
589   Объявляет — const UTestReplicatedIrisObject* ClientObject = ClientObjectArray[ClientIndex];
591   Если (Client->ConnectionIdOnServer == AutonomousClientConnectionId)
594     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt, ServerObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt)
597     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt - 1)
598     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt - 1)
599     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt - 1)
600     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt - 1)
602   Иначе
605     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt, ServerObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt - 1)
608     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt)
609     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt)
610     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt)
611     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt)
```

<a id="sym-722945"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 617 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,SubObjectConditionsMatchesParentObject)
```

AST · строки 617–692

```
620 Объявляет — FReplicationSystemTestClient* ClientArray[] = {CreateClient(), CreateClient()};
621 Объявляет — constexpr uint32 AutonomousClientIndex = 1;
622 Объявляет — const uint32 AutonomousClientConnectionId = ClientArray[AutonomousClientIndex]->ConnectionIdOnServer;
625 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
626 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
627 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
628 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
629 Объявляет — UTestReplicatedIrisObject* ServerSubObject = Server->CreateSubObject(ServerObject->NetRefHandle, ObjectComponents);
633 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, AutonomousClientConnectionId, true)
635 Вызывает Server->ReplicationSystem->SetReplicationCondition(ServerObject->NetRefHandle, EReplicationCondition::ReplicatePhysics, true)
638 Перебор — for (UTestReplicatedIrisObject* Object : {ServerObject, ServerSubObject})
640   Записывает в Object->ConnectionFilteredComponents[0]->AutonomousOnlyInt значение 1
641   Записывает в Object->ConnectionFilteredComponents[0]->SimulatedOnlyInt значение 13
642   Записывает в Object->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt значение 37
643   Записывает в Object->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt значение 47
644   Записывает в Object->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt значение 11
648 Вызывает Server->NetUpdate()
649 Перебор — for (FReplicationSystemTestClient* Client : ClientArray)
651   Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
653 Вызывает Server->PostSendUpdate()
656 Объявляет — const UTestReplicatedIrisObject* ClientObjectArray[sizeof(ClientArray)/sizeof(ClientArray[0])];
657 Объявляет — const UTestReplicatedIrisObject* ClientSubObjectArray[sizeof(ClientArray)/sizeof(ClientArray[0])];
658 Перебор — for (FReplicationSystemTestClient*& Client : ClientArray)
660   Объявляет — const SIZE_T ClientIndex = &Client - ClientArray;
661   Записывает в ClientObjectArray[ClientIndex] значение Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle))
662   Вызывает UE_NET_ASSERT_NE(ClientObjectArray[ClientIndex], nullptr)
663   Записывает в ClientSubObjectArray[ClientIndex] значение Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubObject->NetRefHandle))
664   Вызывает UE_NET_ASSERT_NE(ClientSubObjectArray[ClientIndex], nullptr)
668 Перебор — for (FReplicationSystemTestClient*& Client : ClientArray)
670   Объявляет — const SIZE_T ClientIndex = &Client - ClientArray;
672   Перебор — for (const UTestReplicatedIrisObject* ClientObject : {ClientObjectArray[ClientIndex], ClientSubObjectArray[ClientIndex]})
675     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsInt)
676     Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOrPhysicsNoReplayInt)
678     Если (Client->ConnectionIdOnServer == AutonomousClientConnectionId)
680       Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt, ServerObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt)
681       Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt, 0)
682       Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt, 0)
684     Иначе
686       Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->AutonomousOnlyInt, 0)
687       Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyInt)
688       Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt, ServerObject->ConnectionFilteredComponents[0]->SimulatedOnlyNoReplayInt)
```

<a id="sym-722946"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 697 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,WithSkipOwnerSubObjectIsNotReplicatedToOwner)
```

AST · строки 697–726

```
700 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
703 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(0, 0);
704 Объявляет — UTestReplicatedIrisObject* ServerSubObject = Server->CreateSubObject(ServerObject->NetRefHandle, 0, 0);
706 Вызывает Server->ReplicationBridge->SetSubObjectNetCondition(ServerSubObject->NetRefHandle, ELifetimeCondition::COND_SkipOwner)
709 Вызывает Server->ReplicationSystem->SetOwningNetConnection(ServerObject->NetRefHandle, Client->ConnectionIdOnServer)
712 Записывает в ServerSubObject->IntA значение 13
715 Вызывает Server->NetUpdate()
716 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
717 Вызывает Server->PostSendUpdate()
720 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
721 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
724 Объявляет — const UTestReplicatedIrisObject* ClientSubObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubObject->NetRefHandle));
725 Вызывает UE_NET_ASSERT_EQ(ClientSubObject, nullptr)
```

<a id="sym-722947"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 728 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,WithSkipOwnerSubObjectReplicatedToOther)
```

AST · строки 728–771

```
731 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
732 Объявляет — FReplicationSystemTestClient* OtherClient = CreateClient();
735 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(0, 0);
736 Объявляет — UTestReplicatedIrisObject* ServerSubObject = Server->CreateSubObject(ServerObject->NetRefHandle, 0, 0);
738 Вызывает Server->ReplicationBridge->SetSubObjectNetCondition(ServerSubObject->NetRefHandle, ELifetimeCondition::COND_SkipOwner)
741 Вызывает Server->ReplicationSystem->SetOwningNetConnection(ServerObject->NetRefHandle, Client->ConnectionIdOnServer)
744 Записывает в ServerSubObject->IntA значение 13
747 Вызывает Server->NetUpdate()
748 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
749 Вызывает Server->PostSendUpdate()
752 Вызывает Server->NetUpdate()
753 Вызывает Server->SendAndDeliverTo(OtherClient, DeliverPacket)
754 Вызывает Server->PostSendUpdate()
757 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
758 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
761 Объявляет — const UTestReplicatedIrisObject* OtherClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
762 Вызывает UE_NET_ASSERT_NE(OtherClientObject, nullptr)
765 Объявляет — const UTestReplicatedIrisObject* ClientSubObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubObject->NetRefHandle));
766 Вызывает UE_NET_ASSERT_EQ(ClientSubObject, nullptr)
769 Объявляет — const UTestReplicatedIrisObject* OtherClientSubObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubObject->NetRefHandle));
770 Вызывает UE_NET_ASSERT_EQ(OtherClientSubObject, nullptr)
```

<a id="sym-722948"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 773 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,WithSkipOwnerSubObjectCanBeChanged)
```

AST · строки 773–820

```
776 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
779 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(0, 0);
780 Объявляет — UTestReplicatedIrisObject* ServerSubObject = Server->CreateSubObject(ServerObject->NetRefHandle, 0, 0);
782 Вызывает Server->ReplicationBridge->SetSubObjectNetCondition(ServerSubObject->NetRefHandle, ELifetimeCondition::COND_SkipOwner)
785 Вызывает Server->ReplicationSystem->SetOwningNetConnection(ServerObject->NetRefHandle, Client->ConnectionIdOnServer)
788 Записывает в ServerSubObject->IntA значение 13
791 Вызывает Server->NetUpdate()
792 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
793 Вызывает Server->PostSendUpdate()
796 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
797 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
801 Объявляет — const UTestReplicatedIrisObject* ClientSubObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubObject->NetRefHandle));
802 Вызывает UE_NET_ASSERT_EQ(ClientSubObject, nullptr)
806 Вызывает Server->ReplicationBridge->SetSubObjectNetCondition(ServerSubObject->NetRefHandle, ELifetimeCondition::COND_None)
809 Вызывает Server->NetUpdate()
810 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
811 Вызывает Server->PostSendUpdate()
815 Объявляет — const UTestReplicatedIrisObject* ClientSubObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubObject->NetRefHandle));
816 Вызывает UE_NET_ASSERT_NE(ClientSubObject, nullptr)
818 Вызывает UE_NET_ASSERT_EQ(ServerSubObject->IntA, ClientSubObject->IntA)
```

<a id="sym-722949"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 823 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,WithSkipOwnerSubObjectOwnerCanBeChangedWithDataInFlight)
```

AST · строки 823–883

```
826 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
829 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(0, 0);
830 Объявляет — UTestReplicatedIrisObject* ServerSubObject = Server->CreateSubObject(ServerObject->NetRefHandle, 0, 0);
832 Вызывает Server->ReplicationBridge->SetSubObjectNetCondition(ServerSubObject->NetRefHandle, ELifetimeCondition::COND_SkipOwner)
835 Вызывает Server->ReplicationSystem->SetOwningNetConnection(ServerObject->NetRefHandle, Client->ConnectionIdOnServer)
838 Записывает в ServerSubObject->IntA значение 13
841 Вызывает Server->NetUpdate()
842 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
843 Вызывает Server->PostSendUpdate()
846 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
847 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
851 Объявляет — const UTestReplicatedIrisObject* ClientSubObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubObject->NetRefHandle));
852 Вызывает UE_NET_ASSERT_EQ(ClientSubObject, nullptr)
856 Вызывает Server->ReplicationSystem->SetOwningNetConnection(ServerObject->NetRefHandle, 0)
859 Вызывает Server->NetUpdate()
860 Вызывает Server->SendTo(Client)
861 Вызывает Server->PostSendUpdate()
865 Вызывает Server->ReplicationSystem->SetOwningNetConnection(ServerObject->NetRefHandle, Client->ConnectionIdOnServer)
866 Вызывает Server->ReplicationSystem->SetOwningNetConnection(ServerObject->NetRefHandle, 0)
869 Вызывает Server->NetUpdate()
870 Вызывает Server->SendTo(Client)
871 Вызывает Server->PostSendUpdate()
873 Вызывает Server->DeliverTo(Client, true)
874 Вызывает Server->DeliverTo(Client, true)
878 Объявляет — const UTestReplicatedIrisObject* ClientSubObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubObject->NetRefHandle));
879 Вызывает UE_NET_ASSERT_NE(ClientSubObject, nullptr)
881 Вызывает UE_NET_ASSERT_EQ(ServerSubObject->IntA, ClientSubObject->IntA)
```

<a id="sym-722950"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 886 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,HierarchicalSubObjectIsNotReplicatedToOwnerUnlessParentIs)
```

AST · строки 886–963

```
889 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
892 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(0, 0);
893 Объявляет — UTestReplicatedIrisObject* ServerSubObject = Server->CreateSubObject(ServerObject->NetRefHandle, 0, 0);
894 Объявляет — UTestReplicatedIrisObject* ServerSubSubObject = Server->CreateSubObjectWithParams<UTestReplicatedIrisObject>( { .RootObjectHandle = ServerObject->NetRefHandle, .ParentSubObjectHandle = ServerSubObject->NetRefHandle, });
901 Вызывает Server->ReplicationBridge->SetSubObjectNetCondition(ServerSubObject->NetRefHandle, ELifetimeCondition::COND_SkipOwner)
904 Вызывает Server->ReplicationSystem->SetOwningNetConnection(ServerObject->NetRefHandle, Client->ConnectionIdOnServer)
907 Записывает в ServerSubObject->IntA значение 13
910 Вызывает Server->NetUpdate()
911 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
912 Вызывает Server->PostSendUpdate()
915 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
916 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
920 Объявляет — const UTestReplicatedIrisObject* ClientSubObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubObject->NetRefHandle));
921 Вызывает UE_NET_ASSERT_EQ(ClientSubObject, nullptr)
923 Объявляет — const UTestReplicatedIrisObject* ClientSubSubObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubSubObject->NetRefHandle));
924 Вызывает UE_NET_ASSERT_EQ(ClientSubSubObject, nullptr)
928 Вызывает Server->ReplicationBridge->SetSubObjectNetCondition(ServerSubObject->NetRefHandle, ELifetimeCondition::COND_None)
930 Вызывает Server->ReplicationBridge->SetSubObjectNetCondition(ServerSubSubObject->NetRefHandle, ELifetimeCondition::COND_SkipOwner)
933 Вызывает Server->NetUpdate()
934 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
935 Вызывает Server->PostSendUpdate()
939 Объявляет — const UTestReplicatedIrisObject* ClientSubObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubObject->NetRefHandle));
940 Вызывает UE_NET_ASSERT_NE(ClientSubObject, nullptr)
942 Объявляет — const UTestReplicatedIrisObject* ClientSubSubObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubSubObject->NetRefHandle));
943 Вызывает UE_NET_ASSERT_EQ(ClientSubSubObject, nullptr)
947 Вызывает Server->ReplicationBridge->SetSubObjectNetCondition(ServerSubSubObject->NetRefHandle, ELifetimeCondition::COND_None)
950 Вызывает Server->NetUpdate()
951 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
952 Вызывает Server->PostSendUpdate()
956 Объявляет — const UTestReplicatedIrisObject* ClientSubObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubObject->NetRefHandle));
957 Вызывает UE_NET_ASSERT_NE(ClientSubObject, nullptr)
959 Объявляет — const UTestReplicatedIrisObject* ClientSubSubObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubSubObject->NetRefHandle));
960 Вызывает UE_NET_ASSERT_NE(ClientSubSubObject, nullptr)
```

<a id="sym-722951"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 965 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,SubObjectWithCustomOrderGetsCorrectConditional)
```

AST · строки 965–1001

```
968 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
971 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(0, 0);
972 Объявляет — UTestReplicatedIrisObject* ServerSubObject0 = Server->CreateSubObject(ServerObject->NetRefHandle, 0, 0);
974 Вызывает Server->ReplicationBridge->SetSubObjectNetCondition(ServerSubObject0->NetRefHandle, ELifetimeCondition::COND_Never)
977 Объявляет — UTestReplicatedIrisObject* ServerSubObject1 = Server->CreateSubObjectWithParams<UTestReplicatedIrisObject>( { .RootObjectHandle = ServerObject->NetRefHandle, .InsertionOrder = ESubObjectInsertionOrder::InsertAtStart });
984 Записывает в ServerSubObject0->IntA значение 1
985 Записывает в ServerSubObject1->IntA значение 2
988 Вызывает Server->UpdateAndSend({Client})
991 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
992 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
995 Объявляет — const UTestReplicatedIrisObject* ClientSubObject0 = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubObject0->NetRefHandle));
996 Вызывает UE_NET_ASSERT_EQ(ClientSubObject0, nullptr)
999 Объявляет — const UTestReplicatedIrisObject* ClientSubObject1 = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerSubObject1->NetRefHandle));
1000 Вызывает UE_NET_ASSERT_NE(ClientSubObject1, nullptr)
```

<a id="sym-722952"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 1003 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,NoneIsReplicated)
```

AST · строки 1003–1030

```
1006 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
1009 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
1010 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
1011 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
1012 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
1015 Записывает в ServerObject->ConnectionFilteredComponents[0]->NoneInt значение 13
1020 Вызывает Server->NetUpdate()
1021 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
1022 Вызывает Server->PostSendUpdate()
1025 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
1026 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
1029 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->NoneInt, ServerObject->ConnectionFilteredComponents[0]->NoneInt)
```

<a id="sym-722953"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 1032 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,NeverIsNotReplicated)
```

AST · строки 1032–1061

```
1035 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
1038 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
1039 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
1040 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
1041 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
1043 Объявляет — const int32 ExpectedClientValue = ServerObject->ConnectionFilteredComponents[0]->NeverInt;
1046 Записывает в ServerObject->ConnectionFilteredComponents[0]->NeverInt значение 13
1051 Вызывает Server->NetUpdate()
1052 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
1053 Вызывает Server->PostSendUpdate()
1056 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
1057 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
1060 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->NeverInt, ExpectedClientValue)
```

<a id="sym-722954"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 1063 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,SkipReplayIsReplicatedToRegularConnection)
```

AST · строки 1063–1088

```
1066 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
1069 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
1070 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
1071 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
1072 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
1075 Записывает в ServerObject->ConnectionFilteredComponents[0]->SkipReplayInt значение 13
1078 Вызывает Server->NetUpdate()
1079 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
1080 Вызывает Server->PostSendUpdate()
1083 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
1084 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
1087 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->SkipReplayInt, ServerObject->ConnectionFilteredComponents[0]->SkipReplayInt)
```

<a id="sym-722955"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 1090 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,ReplayOnlyIsNotReplicatedToRegularConnection)
```

AST · строки 1090–1119

```
1093 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
1096 Объявляет — constexpr uint32 ConnectionFilteredComponentCount = 1;
1097 Объявляет — UTestReplicatedIrisObject::FComponents ObjectComponents;
1098 Записывает в ObjectComponents.ConnectionFilteredComponentCount значение ConnectionFilteredComponentCount
1099 Объявляет — UTestReplicatedIrisObject* ServerObject = Server->CreateObject(ObjectComponents);
1101 Объявляет — const int32 ExpectedClientValue = ServerObject->ConnectionFilteredComponents[0]->NeverInt;
1104 Записывает в ServerObject->ConnectionFilteredComponents[0]->ReplayOnlyInt значение 13
1109 Вызывает Server->NetUpdate()
1110 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
1111 Вызывает Server->PostSendUpdate()
1114 Объявляет — const UTestReplicatedIrisObject* ClientObject = Cast<UTestReplicatedIrisObject>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
1115 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
1118 Вызывает UE_NET_ASSERT_EQ(ClientObject->ConnectionFilteredComponents[0]->ReplayOnlyInt, ExpectedClientValue)
```

<a id="sym-722956"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 1121 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,PushBased_COND_InitialOrOwner)
```

AST · строки 1121–1191

```
1124 Объявляет — FReplicationSystemTestClient* SomeClients[] = { CreateClient(), CreateClient() };
1125 Объявляет — constexpr SIZE_T NonOwnerClientIndex = 0;
1126 Объявляет — constexpr SIZE_T OwnerClientIndex = 1;
1128 Объявляет — UTestReplicatedIrisPushModelObject* ServerObject = Server->CreateObject<UTestReplicatedIrisPushModelObject>();
1131 Вызывает ServerObject->SetInitialOrOwnerInt(13)
1134 Вызывает Server->ReplicationSystem->SetOwningNetConnection(ServerObject->NetRefHandle, SomeClients[OwnerClientIndex]->ConnectionIdOnServer)
1137 Перебор — for (auto Client : SomeClients)
1139   Вызывает Server->NetUpdate()
1140   Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
1141   Вызывает Server->PostSendUpdate()
1146 Объявляет — const UTestReplicatedIrisPushModelObject* ClientObject = Cast<UTestReplicatedIrisPushModelObject>(SomeClients[OwnerClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
1147 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
1150 Вызывает UE_NET_ASSERT_EQ(ClientObject->GetInitialOrOwnerInt(), ServerObject->GetInitialOrOwnerInt())
1155 Объявляет — const UTestReplicatedIrisPushModelObject* ClientObject = Cast<UTestReplicatedIrisPushModelObject>(SomeClients[NonOwnerClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
1156 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
1159 Вызывает UE_NET_ASSERT_EQ(ClientObject->GetInitialOrOwnerInt(), ServerObject->GetInitialOrOwnerInt())
1163 Объявляет — const int32 PrevValue = ServerObject->GetInitialOrOwnerInt();
1164 Вызывает ServerObject->SetInitialOrOwnerInt(PrevValue + 13)
1167 Перебор — for (auto Client : SomeClients)
1169   Вызывает Server->NetUpdate()
1170   Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
1171   Вызывает Server->PostSendUpdate()
1176 Объявляет — const UTestReplicatedIrisPushModelObject* ClientObject = Cast<UTestReplicatedIrisPushModelObject>(SomeClients[OwnerClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
1177 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
1180 Вызывает UE_NET_ASSERT_EQ(ClientObject->GetInitialOrOwnerInt(), ServerObject->GetInitialOrOwnerInt())
1185 Объявляет — const UTestReplicatedIrisPushModelObject* ClientObject = Cast<UTestReplicatedIrisPushModelObject>(SomeClients[NonOwnerClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
1186 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
1189 Вызывает UE_NET_ASSERT_EQ(ClientObject->GetInitialOrOwnerInt(), PrevValue)
```

<a id="sym-722957"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestConditionals.cpp, строка 1193 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestConditionalsFixture,PushBased_COND_InitialOnly)
```

AST · строки 1193–1242

```
1196 Объявляет — FReplicationSystemTestClient* ClientA = CreateClient();
1198 Объявляет — UTestReplicatedIrisPushModelObject* ServerObject = Server->CreateObject<UTestReplicatedIrisPushModelObject>();
1201 Вызывает ServerObject->SetInitialOnlyInt(13)
1204 Вызывает Server->UpdateAndSend({ ClientA })
1208 Объявляет — const UTestReplicatedIrisPushModelObject* ClientObject = Cast<UTestReplicatedIrisPushModelObject>(ClientA->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
1209 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
1212 Вызывает UE_NET_ASSERT_EQ(ClientObject->GetInitialOnlyInt(), ServerObject->GetInitialOnlyInt())
1216 Объявляет — const int32 PrevValue = ServerObject->GetInitialOnlyInt();
1217 Вызывает ServerObject->SetInitialOnlyInt(PrevValue + 13)
1220 Объявляет — FReplicationSystemTestClient* ClientB = CreateClient();
1223 Вызывает Server->UpdateAndSend({ ClientA, ClientB})
1227 Объявляет — const UTestReplicatedIrisPushModelObject* ClientObject = Cast<UTestReplicatedIrisPushModelObject>(ClientA->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
1228 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
1231 Вызывает UE_NET_ASSERT_EQ(ClientObject->GetInitialOnlyInt(), PrevValue)
1236 Объявляет — const UTestReplicatedIrisPushModelObject* ClientObject = Cast<UTestReplicatedIrisPushModelObject>(ClientB->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
1237 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
1240 Вызывает UE_NET_ASSERT_EQ(ClientObject->GetInitialOnlyInt(), ServerObject->GetInitialOnlyInt())
```

<a id="sym-722958"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestDynamicCondition.cpp, строка 19 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConditionFixture,DynamicConditionIsReplicatedByDefault)
```

AST · строки 19–41

```
22 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
25 Объявляет — UTestReplicatedIrisObjectWithDynamicCondition* ServerObject = Server->CreateObject<UTestReplicatedIrisObjectWithDynamicCondition>();
28 Обновляет ServerObject->DynamicConditionInt операцией ^= с 13
31 Вызывает Server->NetUpdate()
32 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
33 Вызывает Server->PostSendUpdate()
36 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
37 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
40 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, ServerObject->DynamicConditionInt)
```

<a id="sym-722959"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestDynamicCondition.cpp, строка 43 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConditionFixture,DynamicConditionSupports_COND_Never)
```

AST · строки 43–69

```
46 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
49 Объявляет — UTestReplicatedIrisObjectWithDynamicCondition* ServerObject = Server->CreateObject<UTestReplicatedIrisObjectWithDynamicCondition>();
52 Объявляет — const int32 OriginalValue = ServerObject->DynamicConditionInt;
53 Обновляет ServerObject->DynamicConditionInt операцией ^= с 13
56 Вызывает ServerObject->SetDynamicCondition(COND_Never)
59 Вызывает Server->NetUpdate()
60 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
61 Вызывает Server->PostSendUpdate()
64 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
65 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
68 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, OriginalValue)
```

<a id="sym-722960"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestDynamicCondition.cpp, строка 71 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConditionFixture,DynamicConditionSupports_COND_AutonomousOnly)
```

AST · строки 71–115

```
74 Объявляет — FReplicationSystemTestClient* SomeClients[] = { CreateClient(), CreateClient() };
75 Объявляет — constexpr SIZE_T ClientIndex = 0;
76 Объявляет — constexpr SIZE_T AutonomousClientIndex = 1;
78 Объявляет — UTestReplicatedIrisObjectWithDynamicCondition* ServerObject = Server->CreateObject<UTestReplicatedIrisObjectWithDynamicCondition>();
81 Объявляет — const int32 OriginalValue = ServerObject->DynamicConditionInt;
82 Обновляет ServerObject->DynamicConditionInt операцией ^= с 13
85 Вызывает ServerObject->SetDynamicCondition(COND_AutonomousOnly)
88 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, SomeClients[AutonomousClientIndex]->ConnectionIdOnServer, true)
91 Перебор — for (auto Client : SomeClients)
93   Вызывает Server->NetUpdate()
94   Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
95   Вызывает Server->PostSendUpdate()
100 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(SomeClients[ClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
101 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
104 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, OriginalValue)
109 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(SomeClients[AutonomousClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
110 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
113 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, ServerObject->DynamicConditionInt)
```

<a id="sym-722961"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestDynamicCondition.cpp, строка 117 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConditionFixture,DynamicConditionSupports_COND_SimulatedOnly)
```

AST · строки 117–161

```
120 Объявляет — FReplicationSystemTestClient* SomeClients[] = { CreateClient(), CreateClient() };
121 Объявляет — constexpr SIZE_T SimulatedClientIndex = 0;
122 Объявляет — constexpr SIZE_T AutonomousClientIndex = 1;
124 Объявляет — UTestReplicatedIrisObjectWithDynamicCondition* ServerObject = Server->CreateObject<UTestReplicatedIrisObjectWithDynamicCondition>();
127 Объявляет — const int32 OriginalValue = ServerObject->DynamicConditionInt;
128 Обновляет ServerObject->DynamicConditionInt операцией ^= с 13
131 Вызывает ServerObject->SetDynamicCondition(COND_SimulatedOnly)
134 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, SomeClients[AutonomousClientIndex]->ConnectionIdOnServer, true)
137 Перебор — for (auto Client : SomeClients)
139   Вызывает Server->NetUpdate()
140   Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
141   Вызывает Server->PostSendUpdate()
146 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(SomeClients[SimulatedClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
147 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
150 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, ServerObject->DynamicConditionInt)
155 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(SomeClients[AutonomousClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
156 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
159 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, OriginalValue)
```

<a id="sym-722962"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestDynamicCondition.cpp, строка 163 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConditionFixture,DynamicConditionSupports_COND_SkipOwner)
```

AST · строки 163–207

```
166 Объявляет — FReplicationSystemTestClient* SomeClients[] = { CreateClient(), CreateClient() };
167 Объявляет — constexpr SIZE_T NonOwnerClientIndex = 0;
168 Объявляет — constexpr SIZE_T OwnerClientIndex = 1;
170 Объявляет — UTestReplicatedIrisObjectWithDynamicCondition* ServerObject = Server->CreateObject<UTestReplicatedIrisObjectWithDynamicCondition>();
173 Объявляет — const int32 OriginalValue = ServerObject->DynamicConditionInt;
174 Обновляет ServerObject->DynamicConditionInt операцией ^= с 13
177 Вызывает ServerObject->SetDynamicCondition(COND_SkipOwner)
180 Вызывает Server->ReplicationSystem->SetOwningNetConnection(ServerObject->NetRefHandle, SomeClients[OwnerClientIndex]->ConnectionIdOnServer)
183 Перебор — for (auto Client : SomeClients)
185   Вызывает Server->NetUpdate()
186   Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
187   Вызывает Server->PostSendUpdate()
192 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(SomeClients[OwnerClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
193 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
196 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, OriginalValue)
201 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(SomeClients[NonOwnerClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
202 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
205 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, ServerObject->DynamicConditionInt)
```

<a id="sym-722963"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestDynamicCondition.cpp, строка 209 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConditionFixture,DynamicConditionSupports_COND_OwnerOnly)
```

AST · строки 209–253

```
212 Объявляет — FReplicationSystemTestClient* SomeClients[] = { CreateClient(), CreateClient() };
213 Объявляет — constexpr SIZE_T NonOwnerClientIndex = 0;
214 Объявляет — constexpr SIZE_T OwnerClientIndex = 1;
216 Объявляет — UTestReplicatedIrisObjectWithDynamicCondition* ServerObject = Server->CreateObject<UTestReplicatedIrisObjectWithDynamicCondition>();
219 Объявляет — const int32 OriginalValue = ServerObject->DynamicConditionInt;
220 Обновляет ServerObject->DynamicConditionInt операцией ^= с 13
223 Вызывает ServerObject->SetDynamicCondition(COND_OwnerOnly)
226 Вызывает Server->ReplicationSystem->SetOwningNetConnection(ServerObject->NetRefHandle, SomeClients[OwnerClientIndex]->ConnectionIdOnServer)
229 Перебор — for (auto Client : SomeClients)
231   Вызывает Server->NetUpdate()
232   Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
233   Вызывает Server->PostSendUpdate()
238 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(SomeClients[OwnerClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
239 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
242 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, ServerObject->DynamicConditionInt)
247 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(SomeClients[NonOwnerClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
248 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
251 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, OriginalValue)
```

<a id="sym-722964"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestDynamicCondition.cpp, строка 255 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConditionFixture,DynamicConditionSupports_COND_InitialOnly)
```

AST · строки 255–290

```
258 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
260 Объявляет — UTestReplicatedIrisObjectWithDynamicCondition* ServerObject = Server->CreateObject<UTestReplicatedIrisObjectWithDynamicCondition>();
263 Обновляет ServerObject->DynamicConditionInt операцией ^= с 13
266 Вызывает ServerObject->SetDynamicCondition(COND_InitialOnly)
269 Вызывает Server->NetUpdate()
270 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
271 Вызывает Server->PostSendUpdate()
273 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
274 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
277 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, ServerObject->DynamicConditionInt)
280 Объявляет — const int32 PrevValue = ServerObject->DynamicConditionInt;
281 Обновляет ServerObject->DynamicConditionInt операцией += с 13
284 Вызывает Server->NetUpdate()
285 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
286 Вызывает Server->PostSendUpdate()
289 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, PrevValue)
```

<a id="sym-722965"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestDynamicCondition.cpp, строка 292 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConditionFixture,DynamicConditionSupports_COND_InitialOrOwner)
```

AST · строки 292–365

```
295 Объявляет — FReplicationSystemTestClient* SomeClients[] = { CreateClient(), CreateClient() };
296 Объявляет — constexpr SIZE_T NonOwnerClientIndex = 0;
297 Объявляет — constexpr SIZE_T OwnerClientIndex = 1;
299 Объявляет — UTestReplicatedIrisObjectWithDynamicCondition* ServerObject = Server->CreateObject<UTestReplicatedIrisObjectWithDynamicCondition>();
302 Обновляет ServerObject->DynamicConditionInt операцией ^= с 13
305 Вызывает ServerObject->SetDynamicCondition(COND_InitialOrOwner)
308 Вызывает Server->ReplicationSystem->SetOwningNetConnection(ServerObject->NetRefHandle, SomeClients[OwnerClientIndex]->ConnectionIdOnServer)
311 Перебор — for (auto Client : SomeClients)
313   Вызывает Server->NetUpdate()
314   Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
315   Вызывает Server->PostSendUpdate()
320 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(SomeClients[OwnerClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
321 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
324 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, ServerObject->DynamicConditionInt)
329 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(SomeClients[NonOwnerClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
330 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
333 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, ServerObject->DynamicConditionInt)
337 Объявляет — const int32 PrevValue = ServerObject->DynamicConditionInt;
338 Обновляет ServerObject->DynamicConditionInt операцией += с 13
341 Перебор — for (auto Client : SomeClients)
343   Вызывает Server->NetUpdate()
344   Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
345   Вызывает Server->PostSendUpdate()
350 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(SomeClients[OwnerClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
351 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
354 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, ServerObject->DynamicConditionInt)
359 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(SomeClients[NonOwnerClientIndex]->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
360 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
363 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, PrevValue)
```

<a id="sym-722966"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestDynamicCondition.cpp, строка 367 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConditionFixture,DynamicConditionSupports_COND_Custom)
```

AST · строки 367–405

```
370 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
372 Объявляет — UTestReplicatedIrisObjectWithDynamicCondition* ServerObject = Server->CreateObject<UTestReplicatedIrisObjectWithDynamicCondition>();
375 Обновляет ServerObject->DynamicConditionInt операцией ^= с 13
378 Вызывает ServerObject->SetDynamicCondition(COND_Custom)
381 Вызывает Server->NetUpdate()
382 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
383 Вызывает Server->PostSendUpdate()
385 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
386 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
389 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, ServerObject->DynamicConditionInt)
392 Вызывает ServerObject->SetDynamicConditionCustomCondition(false)
395 Объявляет — const int32 PrevValue = ServerObject->DynamicConditionInt;
396 Обновляет ServerObject->DynamicConditionInt операцией += с 13
399 Вызывает Server->NetUpdate()
400 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
401 Вызывает Server->PostSendUpdate()
404 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, PrevValue)
```

<a id="sym-722967"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestDynamicCondition.cpp, строка 407 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConditionFixture,DynamicConditionSupports_COND_SimulatedOrPhysics)
```

AST · строки 407–465

```
410 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
412 Объявляет — UTestReplicatedIrisObjectWithDynamicCondition* ServerObject = Server->CreateObject<UTestReplicatedIrisObjectWithDynamicCondition>();
415 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, Client->ConnectionIdOnServer, true)
418 Вызывает Server->ReplicationSystem->SetReplicationCondition(ServerObject->NetRefHandle, EReplicationCondition::ReplicatePhysics, true)
421 Обновляет ServerObject->DynamicConditionInt операцией ^= с 13
424 Вызывает ServerObject->SetDynamicCondition(COND_SimulatedOrPhysics)
427 Вызывает Server->NetUpdate()
428 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
429 Вызывает Server->PostSendUpdate()
431 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
432 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
435 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, ServerObject->DynamicConditionInt)
438 Вызывает Server->ReplicationSystem->SetReplicationCondition(ServerObject->NetRefHandle, EReplicationCondition::ReplicatePhysics, false)
441 Объявляет — const int32 PrevValue = ServerObject->DynamicConditionInt;
442 Обновляет ServerObject->DynamicConditionInt операцией += с 13
445 Вызывает Server->NetUpdate()
446 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
447 Вызывает Server->PostSendUpdate()
450 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, PrevValue)
453 Вызывает Server->ReplicationSystem->SetReplicationConditionConnectionFilter(ServerObject->NetRefHandle, EReplicationCondition::RoleAutonomous, Client->ConnectionIdOnServer, false)
456 Обновляет ServerObject->DynamicConditionInt операцией += с 17
459 Вызывает Server->NetUpdate()
460 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
461 Вызывает Server->PostSendUpdate()
464 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, ServerObject->DynamicConditionInt)
```

<a id="sym-722968"></a>

## UE::Net::Private::UE_NET_TEST_FIXTURE

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Conditionals/TestDynamicCondition.cpp, строка 467 · function

```
UE::Net::Private::UE_NET_TEST_FIXTURE(FTestDynamicConditionFixture,DynamicConditionSupportsGoingFromNotReplicatedToReplicated)
```

AST · строки 467–504

```
470 Объявляет — FReplicationSystemTestClient* Client = CreateClient();
473 Объявляет — UTestReplicatedIrisObjectWithDynamicCondition* ServerObject = Server->CreateObject<UTestReplicatedIrisObjectWithDynamicCondition>();
476 Объявляет — const int32 OriginalValue = ServerObject->DynamicConditionInt;
477 Обновляет ServerObject->DynamicConditionInt операцией ^= с 13
480 Вызывает ServerObject->SetDynamicCondition(COND_Never)
483 Вызывает Server->NetUpdate()
484 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
485 Вызывает Server->PostSendUpdate()
488 Объявляет — const UTestReplicatedIrisObjectWithDynamicCondition* ClientObject = Cast<UTestReplicatedIrisObjectWithDynamicCondition>(Client->GetReplicationBridge()->GetReplicatedObject(ServerObject->NetRefHandle));
489 Вызывает UE_NET_ASSERT_NE(ClientObject, nullptr)
492 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, OriginalValue)
495 Вызывает ServerObject->SetDynamicCondition(COND_None)
498 Вызывает Server->NetUpdate()
499 Вызывает Server->SendAndDeliverTo(Client, DeliverPacket)
500 Вызывает Server->PostSendUpdate()
503 Вызывает UE_NET_ASSERT_EQ(ClientObject->DynamicConditionInt, ServerObject->DynamicConditionInt)
```

<a id="sym-722969"></a>

## UMockNetObjectFilter::UMockNetObjectFilter

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 10 · function

```
UMockNetObjectFilter::UMockNetObjectFilter()
```

AST · строки 10–14

```
11 Инициализирует — : CallStatus({}) , AddedCount(0U)
13 Пустое тело функции.
```

<a id="sym-722970"></a>

## UMockNetObjectFilter::OnInit

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 16 · function

```
void UMockNetObjectFilter::OnInit(const FNetObjectFilterInitParams & Params)
```

AST · строки 16–26

```
18 Вызывает AddFilterTraits(ENetFilterTraits::NeedsUpdate)
20 Операция — ++CallStatus.CallCounts.Init
22 Обновляет CallStatus.SuccessfulCallCounts.Init операцией += с Cast<UMockNetObjectFilterConfig>(Params.Config) != nullptr
24 Вызывает AddedObjectIndices.Init(Params.CurrentMaxInternalIndex)
25 Вызывает AddedConnectionIndices.Init(Params.MaxConnectionCount + 1)
```

<a id="sym-722971"></a>

## UMockNetObjectFilter::OnDeinit

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 28 · function

```
void UMockNetObjectFilter::OnDeinit()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-722972"></a>

## UMockNetObjectFilter::OnMaxInternalNetRefIndexIncreased

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 32 · function

```
void UMockNetObjectFilter::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

Передаёт управление AddedObjectIndices.SetNumBits с аргументами NewMaxInternalIndex. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает AddedObjectIndices.SetNumBits(NewMaxInternalIndex)
```

<a id="sym-722973"></a>

## UMockNetObjectFilter::AddConnection

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 37 · function

```
void UMockNetObjectFilter::AddConnection(uint32 ConnectionId)
```

AST · строки 37–44

```
39 Операция — ++CallStatus.CallCounts.AddConnection
41 Обновляет CallStatus.SuccessfulCallCounts.AddConnection операцией += с ConnectionId != 0U
43 Вызывает AddedConnectionIndices.SetBit(ConnectionId)
```

<a id="sym-722974"></a>

## UMockNetObjectFilter::RemoveConnection

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 46 · function

```
void UMockNetObjectFilter::RemoveConnection(uint32 ConnectionId)
```

AST · строки 46–52

```
48 Операция — ++CallStatus.CallCounts.RemoveConnection
50 Обновляет CallStatus.SuccessfulCallCounts.RemoveConnection операцией += с AddedConnectionIndices.GetBit(ConnectionId)
51 Вызывает AddedConnectionIndices.ClearBit(ConnectionId)
```

<a id="sym-722975"></a>

## UMockNetObjectFilter::AddObject

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 54 · function

```
bool UMockNetObjectFilter::AddObject(UE::Net::FInternalNetRefIndex ObjectIndex,FNetObjectFilterAddObjectParams & Params)
```

AST · строки 54–80

```
56 Операция — ++CallStatus.CallCounts.AddObject
57 Если (CallSetup.AddObject.bReturnValue)
59   Объявляет — bool bIsProperCall = true;
62   Обновляет bIsProperCall операцией &= с Params.OutInfo.Data[0] == 0
63   Обновляет bIsProperCall операцией &= с Params.OutInfo.Data[1] == 0
64   Обновляет bIsProperCall операцией &= с Params.OutInfo.Data[2] == 0
65   Обновляет bIsProperCall операцией &= с Params.OutInfo.Data[3] == 0
67   Обновляет CallStatus.SuccessfulCallCounts.AddObject операцией += с bIsProperCall
70   Записывает в Params.OutInfo.Data[0] значение uint16(ObjectIndex)
71   Записывает в Params.OutInfo.Data[1] значение uint16(ObjectIndex)
72   Записывает в Params.OutInfo.Data[2] значение uint16(ObjectIndex)
73   Записывает в Params.OutInfo.Data[3] значение uint16(ObjectIndex)
75   Вызывает AddedObjectIndices.SetBit(ObjectIndex)
76   Операция — ++AddedCount
79 Возвращает CallSetup.AddObject.bReturnValue
```

<a id="sym-722976"></a>

## UMockNetObjectFilter::RemoveObject

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 82 · function

```
void UMockNetObjectFilter::RemoveObject(UE::Net::FInternalNetRefIndex ObjectIndex,const FNetObjectFilteringInfo & Info)
```

AST · строки 82–102

```
84 Операция — ++CallStatus.CallCounts.RemoveObject
87 Если (AddedObjectIndices.GetBit(ObjectIndex))
89   Объявляет — bool bIsProperCall = true;
92   Обновляет bIsProperCall операцией &= с Info.Data[0] == uint16(ObjectIndex)
93   Обновляет bIsProperCall операцией &= с Info.Data[1] == uint16(ObjectIndex)
94   Обновляет bIsProperCall операцией &= с Info.Data[2] == uint16(ObjectIndex)
95   Обновляет bIsProperCall операцией &= с Info.Data[3] == uint16(ObjectIndex)
97   Обновляет CallStatus.SuccessfulCallCounts.RemoveObject операцией += с bIsProperCall
99   Вызывает AddedObjectIndices.ClearBit(ObjectIndex)
100   Операция — --AddedCount
```

<a id="sym-722977"></a>

## UMockNetObjectFilter::UpdateObjects

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 104 · function

```
void UMockNetObjectFilter::UpdateObjects(FNetObjectFilterUpdateParams & Params)
```

AST · строки 104–115

```
106 Операция — ++CallStatus.CallCounts.UpdateObjects
108 Объявляет — bool bIsProperCall = Params.ObjectCount <= AddedCount;
109 Перебор — for (UE::Net::FInternalNetRefIndex ObjectIndex : MakeArrayView(Params.ObjectIndices, Params.ObjectCount))
111   Записывает в bIsProperCall значение bIsProperCall && AddedObjectIndices.GetBit(ObjectIndex)
114 Обновляет CallStatus.SuccessfulCallCounts.UpdateObjects операцией += с bIsProperCall
```

<a id="sym-722978"></a>

## UMockNetObjectFilter::PreFilter

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 117 · function

```
void UMockNetObjectFilter::PreFilter(FNetObjectPreFilteringParams & Params)
```

AST · строки 117–123

```
119 Операция — ++CallStatus.CallCounts.PreFilter
121 Объявляет — constexpr bool bIsProperCall = true;
122 Обновляет CallStatus.SuccessfulCallCounts.PreFilter операцией += с bIsProperCall
```

<a id="sym-722979"></a>

## UMockNetObjectFilter::Filter

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 125 · function

```
void UMockNetObjectFilter::Filter(FNetObjectFilteringParams & Params)
```

AST · строки 125–143

```
127 Операция — ++CallStatus.CallCounts.Filter
129 Объявляет — UE::Net::FNetBitArrayView AddedObjectsView = MakeNetBitArrayView(AddedObjectIndices);
131 Объявляет — bool bIsProperCall = true;
132 Вызывает UE::Net::FNetBitArrayView::ForAllExclusiveBits(GetFilteredObjects(), AddedObjectsView, [](...) {}, [&bIsProperCall](...) {bIsProperCall = false; })
133 Обновляет CallStatus.SuccessfulCallCounts.Filter операцией += с bIsProperCall
135 Если (CallSetup.Filter.bFilterOutByDefault)
137   Вызывает Params.OutAllowedObjects.ClearAllBits()
139 Иначе
141   Вызывает Params.OutAllowedObjects.Copy(AddedObjectsView)
```

<a id="sym-722980"></a>

## UMockNetObjectFilter::Filter::__anon1a7f5b720102

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 132 · function

```
UMockNetObjectFilter::Filter::__anon1a7f5b720102(...)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-722980)

<a id="sym-722981"></a>

## UMockNetObjectFilter::Filter::__anon1a7f5b720202

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 132 · function

```
UMockNetObjectFilter::Filter::__anon1a7f5b720202(...)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-722981)

<a id="sym-722982"></a>

## UMockNetObjectFilter::PostFilter

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 145 · function

```
void UMockNetObjectFilter::PostFilter(FNetObjectPostFilteringParams & Params)
```

AST · строки 145–151

```
147 Операция — ++CallStatus.CallCounts.PostFilter
149 Объявляет — constexpr bool bIsProperCall = true;
150 Обновляет CallStatus.SuccessfulCallCounts.PostFilter операцией += с bIsProperCall
```

<a id="sym-722983"></a>

## UMockNetObjectFilterWithCondition::OnInit

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 157 · function

```
void UMockNetObjectFilterWithCondition::OnInit(const FNetObjectFilterInitParams & Params)
```

AST · строки 157–162

```
159 Вызывает Super::OnInit(Params)
161 Записывает в ReplicationSystem значение Params.ReplicationSystem.Get()
```

<a id="sym-722984"></a>

## UMockNetObjectFilterWithCondition::AddObject

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 164 · function

```
bool UMockNetObjectFilterWithCondition::AddObject(UE::Net::FInternalNetRefIndex ObjectIndex,FNetObjectFilterAddObjectParams & Params)
```

AST · строки 164–173

```
166 Объявляет — bool bResult = Super::AddObject(ObjectIndex, Params);
169 Объявляет — UObject* ReplicatedObject = ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager().GetReplicatedObjectInstance(ObjectIndex);
170 Объявляет — UTestFilteringObject* FilterObject = CastChecked<UTestFilteringObject>(ReplicatedObject);
172 Возвращает bResult
```

<a id="sym-722985"></a>

## UMockNetObjectFilterWithCondition::Filter

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 175 · function

```
void UMockNetObjectFilterWithCondition::Filter(FNetObjectFilteringParams & Params)
```

AST · строки 175–191

```
177 Операция — ++CallStatus.CallCounts.Filter
179 Объявляет — bool bIsProperCall = true;
181 Вызывает GetFilteredObjects().ForAllSetBits([&](UE::Net::FInternalNetRefIndex ObjectIndex) { UTestFilteringObject* FilterObject = CastChecked<UTestFilteringObject>(ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager().GetReplicatedObjectInstance(ObjectIndex)); const bool bIsFilteredOut = FilterObject->GetFilterOut(); Params.OutAllowedObjects.SetBitValue(ObjectIndex, !bIsFilteredOut); })
190 Обновляет CallStatus.SuccessfulCallCounts.Filter операцией += с bIsProperCall
```

<a id="sym-722986"></a>

## UMockNetObjectFilterWithCondition::Filter::__anon1a7f5b720302

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.cpp, строка 182 · function

```
UMockNetObjectFilterWithCondition::Filter::__anon1a7f5b720302(UE::Net::FInternalNetRefIndex ObjectIndex)
```

Лямбда AST · строки 182–188

```
181 Захват лямбды — [&]
183 Объявляет — UTestFilteringObject* FilterObject = CastChecked<UTestFilteringObject>(ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager().GetReplicatedObjectInstance(ObjectIndex));
185 Объявляет — const bool bIsFilteredOut = FilterObject->GetFilterOut();
187 Вызывает Params.OutAllowedObjects.SetBitValue(ObjectIndex, !bIsFilteredOut)
```

<a id="sym-722987"></a>

## UMockNetObjectFilter::SetFunctionCallSetup

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.h, строка 64 · function

```
void UMockNetObjectFilter::SetFunctionCallSetup(const FFunctionCallSetup & Setup)
```

Выполняет присваивание CallSetup из Setup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в CallSetup значение Setup
```

<a id="sym-722988"></a>

## UMockNetObjectFilter::GetFunctionCallStatus

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.h, строка 65 · function

```
const FFunctionCallStatus & UMockNetObjectFilter::GetFunctionCallStatus() const
```

Границы Ctags · строки 65–65

```
65 Возвращает CallStatus
```

<a id="sym-722989"></a>

## UMockNetObjectFilter::ResetFunctionCallStatus

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.h, строка 66 · function

```
void UMockNetObjectFilter::ResetFunctionCallStatus()
```

AST · строки 66–66

```
66 Записывает в CallStatus значение FFunctionCallStatus({})
```

<a id="sym-722990"></a>

## UMockNetObjectFilter::OnInit

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.h, строка 69 · prototype

```
void UMockNetObjectFilter::OnInit(const FNetObjectFilterInitParams &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722970)

<a id="sym-722991"></a>

## UMockNetObjectFilter::OnDeinit

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.h, строка 70 · prototype

```
void UMockNetObjectFilter::OnDeinit()
```

[Разбор связанной реализации](symbols-0723.md#sym-722971)

<a id="sym-722992"></a>

## UMockNetObjectFilter::OnMaxInternalNetRefIndexIncreased

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.h, строка 71 · prototype

```
void UMockNetObjectFilter::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-0723.md#sym-722972)

<a id="sym-722993"></a>

## UMockNetObjectFilter::AddConnection

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.h, строка 72 · prototype

```
void UMockNetObjectFilter::AddConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-0723.md#sym-722973)

<a id="sym-722994"></a>

## UMockNetObjectFilter::RemoveConnection

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.h, строка 73 · prototype

```
void UMockNetObjectFilter::RemoveConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-0723.md#sym-722974)

<a id="sym-722995"></a>

## UMockNetObjectFilter::AddObject

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.h, строка 74 · prototype

```
bool UMockNetObjectFilter::AddObject(UE::Net::FInternalNetRefIndex ObjectIndex,FNetObjectFilterAddObjectParams &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722975)

<a id="sym-722996"></a>

## UMockNetObjectFilter::RemoveObject

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.h, строка 75 · prototype

```
void UMockNetObjectFilter::RemoveObject(UE::Net::FInternalNetRefIndex ObjectIndex,const FNetObjectFilteringInfo &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722976)

<a id="sym-722997"></a>

## UMockNetObjectFilter::UpdateObjects

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.h, строка 76 · prototype

```
void UMockNetObjectFilter::UpdateObjects(FNetObjectFilterUpdateParams &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722977)

<a id="sym-722998"></a>

## UMockNetObjectFilter::PreFilter

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.h, строка 77 · prototype

```
void UMockNetObjectFilter::PreFilter(FNetObjectPreFilteringParams &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722978)

<a id="sym-722999"></a>

## UMockNetObjectFilter::Filter

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.h, строка 78 · prototype

```
void UMockNetObjectFilter::Filter(FNetObjectFilteringParams &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722979)

<a id="sym-723000"></a>

## UMockNetObjectFilter::PostFilter

Plugins/Runtime/ReplicationSystemTestPlugin/Source/Private/Tests/ReplicationSystem/Filtering/MockNetObjectFilter.h, строка 79 · prototype

```
void UMockNetObjectFilter::PostFilter(FNetObjectPostFilteringParams &)
```

[Разбор связанной реализации](symbols-0723.md#sym-722982)

