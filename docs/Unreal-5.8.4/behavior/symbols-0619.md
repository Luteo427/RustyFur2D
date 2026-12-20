# Записи 618001–619000

[По модулям](README.md) · [Предыдущий том](symbols-0618.md) · [Следующий том](symbols-0620.md)

<a id="sym-618001"></a>

## FGameplayTagCountContainer::RegisterGameplayTagEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1326 · prototype

```
UE_API FOnGameplayEffectTagCountChanged & FGameplayTagCountContainer::RegisterGameplayTagEvent(const FGameplayTag & Tag,EGameplayTagEventType::Type EventType=EGameplayTagEventType::NewOrRemoved)
```

[Разбор связанной реализации](symbols-0616.md#sym-615004)

Комментарий исходника

```
Return delegate that can be bound to for when the specific tag's count changes to or off of zero

@param Tag	Tag to get a delegate for

@return Delegate for when the specified tag's count changes to or off of zero
```

<a id="sym-618002"></a>

## FGameplayTagCountContainer::RegisterGenericGameplayEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1333 · function

```
FOnGameplayEffectTagCountChanged & FGameplayTagCountContainer::RegisterGenericGameplayEvent()
```

Границы Ctags · строки 1333–1336

```
1335 Возвращает OnAnyTagChangeDelegate
```

<a id="sym-618003"></a>

## FGameplayTagCountContainer::GetExplicitGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1339 · function

```
const FGameplayTagContainer & FGameplayTagCountContainer::GetExplicitGameplayTags() const
```

Границы Ctags · строки 1339–1342

```
1341 Возвращает ExplicitTags
```

<a id="sym-618004"></a>

## FGameplayTagCountContainer::Reset

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1349 · prototype

```
UE_API void FGameplayTagCountContainer::Reset(bool bResetCallbacks=true)
```

[Разбор связанной реализации](symbols-0616.md#sym-615005)

Комментарий исходника

```
Removes all of the tags. Does not notify any delegates.

@param bResetCallbacks	If true, also remove all of the registered tag count change delegates
```

<a id="sym-618005"></a>

## FGameplayTagCountContainer::NetDeltaSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1351 · prototype

```
bool FGameplayTagCountContainer::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParams)
```

[Разбор связанной реализации](symbols-0615.md#sym-614999)

<a id="sym-618006"></a>

## FGameplayTagCountContainer::SetOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1353 · prototype

```
UE_API void FGameplayTagCountContainer::SetOwner(UAbilitySystemComponent * ASC)
```

[Разбор связанной реализации](symbols-0616.md#sym-615002)

<a id="sym-618007"></a>

## FGameplayTagCountContainer::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1355 · function

```
bool FGameplayTagCountContainer::operator ==(const FGameplayTagCountContainer & Other) const
```

AST · строки 1355–1373

```
1357 Если (Items.Num() != Other.Items.Num())
1359   Возвращает false
1362 Объявляет — int32 Idx = INDEX_NONE;
1363 Перебор — for (const FGameplayTagCountItem& Item : Items)
1365   Записывает в Idx значение Other.Items.Find(Item)
1366   Если (Idx == INDEX_NONE || Item.Count != Other.Items[Idx].Count)
1368     Возвращает false
1372 Возвращает true
```

<a id="sym-618008"></a>

## FGameplayTagCountContainer::UpdateTagMap_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1406 · prototype

```
UE_API bool FGameplayTagCountContainer::UpdateTagMap_Internal(const FGameplayTag & Tag,int32 CountDelta,EGameplayTagReplicationState TagRepState=EGameplayTagReplicationState::None)
```

[Разбор связанной реализации](symbols-0616.md#sym-615011)

Комментарий исходника

```
Internal helper function to adjust the explicit tag list & corresponding maps/delegates/etc. as necessary
```

<a id="sym-618009"></a>

## FGameplayTagCountContainer::UpdateTagMapDeferredParentRemoval_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1409 · prototype

```
UE_API bool FGameplayTagCountContainer::UpdateTagMapDeferredParentRemoval_Internal(const FGameplayTag & Tag,int32 CountDelta,TArray<FDeferredTagChangeDelegate> & DeferredTagChangeDelegates,EGameplayTagReplicationState TagRepState=EGameplayTagReplicationState::None)
```

[Разбор связанной реализации](symbols-0616.md#sym-615012)

Комментарий исходника

```
Internal helper function to adjust the explicit tag list & corresponding maps/delegates/etc. as necessary. This does not call FillParentTags or any of the tag change delegates. These delegates are returned and must be executed by the caller.
```

<a id="sym-618010"></a>

## FGameplayTagCountContainer::UpdateExplicitTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1412 · prototype

```
UE_API bool FGameplayTagCountContainer::UpdateExplicitTags(const FGameplayTag & Tag,int32 CountDelta,bool bDeferParentTagsOnRemove,EGameplayTagReplicationState TagRepState=EGameplayTagReplicationState::None)
```

[Разбор связанной реализации](symbols-0616.md#sym-615006)

Комментарий исходника

```
Internal helper function to adjust the explicit tag list & corresponding map.
```

<a id="sym-618011"></a>

## FGameplayTagCountContainer::GatherTagChangeDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1415 · prototype

```
UE_API bool FGameplayTagCountContainer::GatherTagChangeDelegates(const FGameplayTag & Tag,int32 CountDelta,TArray<FDeferredTagChangeDelegate> & TagChangeDelegates,EGameplayTagReplicationState TagRepState)
```

[Разбор связанной реализации](symbols-0616.md#sym-615007)

Комментарий исходника

```
Internal helper function to collect the delegates that need to be called when Tag has its count changed by CountDelta.
```

<a id="sym-618012"></a>

## FGameplayTagBlueprintPropertyMapping::FGameplayTagBlueprintPropertyMapping

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1439 · function

```
FGameplayTagBlueprintPropertyMapping::FGameplayTagBlueprintPropertyMapping()
```

AST · строки 1439–1439

```
1439 Пустое тело функции.
```

<a id="sym-618013"></a>

## FGameplayTagBlueprintPropertyMapping::FGameplayTagBlueprintPropertyMapping

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1440 · function

```
FGameplayTagBlueprintPropertyMapping::FGameplayTagBlueprintPropertyMapping(const FGameplayTagBlueprintPropertyMapping & Other)
```

AST · строки 1440–1447

```
1443 Записывает в TagToMap значение Other.TagToMap
1444 Записывает в PropertyToEdit значение Other.PropertyToEdit
1445 Записывает в PropertyName значение Other.PropertyName
1446 Записывает в PropertyGuid значение Other.PropertyGuid
```

<a id="sym-618014"></a>

## FGameplayTagBlueprintPropertyMapping::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1450 · prototype

```
FGameplayTagBlueprintPropertyMapping & FGameplayTagBlueprintPropertyMapping::operator =(const FGameplayTagBlueprintPropertyMapping & Other)
```

Явное объявление · строки 1450–1450

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-618015"></a>

## FGameplayTagBlueprintPropertyMap::FGameplayTagBlueprintPropertyMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1486 · prototype

```
UE_API FGameplayTagBlueprintPropertyMap::FGameplayTagBlueprintPropertyMap()
```

[Разбор связанной реализации](symbols-0616.md#sym-615013)

<a id="sym-618016"></a>

## FGameplayTagBlueprintPropertyMap::FGameplayTagBlueprintPropertyMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1487 · prototype

```
UE_API FGameplayTagBlueprintPropertyMap::FGameplayTagBlueprintPropertyMap(const FGameplayTagBlueprintPropertyMap & Other)
```

[Разбор связанной реализации](symbols-0616.md#sym-615014)

<a id="sym-618017"></a>

## FGameplayTagBlueprintPropertyMap::~FGameplayTagBlueprintPropertyMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1488 · prototype

```
UE_API FGameplayTagBlueprintPropertyMap::~FGameplayTagBlueprintPropertyMap()
```

[Разбор связанной реализации](symbols-0616.md#sym-615015)

<a id="sym-618018"></a>

## FGameplayTagBlueprintPropertyMap::Initialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1491 · prototype

```
UE_API void FGameplayTagBlueprintPropertyMap::Initialize(UObject * Owner,class UAbilitySystemComponent * ASC)
```

[Разбор связанной реализации](symbols-0616.md#sym-615017)

Комментарий исходника

```
Call this to initialize and bind the properties with the ability system component.
```

<a id="sym-618019"></a>

## FGameplayTagBlueprintPropertyMap::ApplyCurrentTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1494 · prototype

```
UE_API void FGameplayTagBlueprintPropertyMap::ApplyCurrentTags()
```

[Разбор связанной реализации](symbols-0616.md#sym-615021)

Комментарий исходника

```
Call to manually apply the current tag state, can handle cases where callbacks were skipped
```

<a id="sym-618020"></a>

## FGameplayTagBlueprintPropertyMap::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1498 · prototype

```
UE_API EDataValidationResult FGameplayTagBlueprintPropertyMap::IsDataValid(const UObject * ContainingAsset,class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615016)

Комментарий исходника

```
This can optionally be called in the owner's IsDataValid() for data validation.
```

<a id="sym-618021"></a>

## FGameplayTagBlueprintPropertyMap::Unregister

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1503 · prototype

```
UE_API void FGameplayTagBlueprintPropertyMap::Unregister()
```

[Разбор связанной реализации](symbols-0616.md#sym-615018)

<a id="sym-618022"></a>

## FGameplayTagBlueprintPropertyMap::GameplayTagEventCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1505 · prototype

```
UE_API void FGameplayTagBlueprintPropertyMap::GameplayTagEventCallback(const FGameplayTag Tag,int32 NewCount,TWeakObjectPtr<UObject> RegisteredOwner)
```

[Разбор связанной реализации](symbols-0616.md#sym-615019)

<a id="sym-618023"></a>

## FGameplayTagBlueprintPropertyMap::IsPropertyTypeValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1507 · prototype

```
UE_API bool FGameplayTagBlueprintPropertyMap::IsPropertyTypeValid(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615022)

<a id="sym-618024"></a>

## FGameplayTagBlueprintPropertyMap::GetGameplayTagEventType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1509 · prototype

```
UE_API EGameplayTagEventType::Type FGameplayTagBlueprintPropertyMap::GetGameplayTagEventType(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615023)

<a id="sym-618025"></a>

## FGameplayTagRequirements::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1525 · prototype

```
FGameplayTagRequirements::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-618026"></a>

## FGameplayTagRequirements::RequirementsMet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1540 · prototype

```
UE_API bool FGameplayTagRequirements::RequirementsMet(const FGameplayTagContainer & Container) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615024)

Комментарий исходника

```
True if all required tags and no ignore tags found
```

<a id="sym-618027"></a>

## FGameplayTagRequirements::IsEmpty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1543 · prototype

```
UE_API bool FGameplayTagRequirements::IsEmpty() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615025)

Комментарий исходника

```
True if neither RequireTags or IgnoreTags has any tags
```

<a id="sym-618028"></a>

## FGameplayTagRequirements::ToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1546 · prototype

```
UE_API FString FGameplayTagRequirements::ToString() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615026)

Комментарий исходника

```
Return debug string
```

<a id="sym-618029"></a>

## FGameplayTagRequirements::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1548 · prototype

```
UE_API bool FGameplayTagRequirements::operator ==(const FGameplayTagRequirements & Other) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615027)

<a id="sym-618030"></a>

## FGameplayTagRequirements::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1549 · prototype

```
UE_API bool FGameplayTagRequirements::operator !=(const FGameplayTagRequirements & Other) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615028)

<a id="sym-618031"></a>

## FGameplayTagRequirements::ConvertTagFieldsToTagQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1552 · prototype

```
UE_API FGameplayTagQuery FGameplayTagRequirements::ConvertTagFieldsToTagQuery() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615029)

Комментарий исходника

```
Converts the RequireTags and IgnoreTags fields into an equivalent FGameplayTagQuery
```

<a id="sym-618032"></a>

## FTagContainerAggregator::FTagContainerAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1562 · function

```
GENERATED_USTRUCT_BODY () FTagContainerAggregator::FTagContainerAggregator()
```

AST · строки 1562–1562

```
1562 Инициализирует — : CacheIsValid(false)
1562 Пустое тело функции.
```

<a id="sym-618033"></a>

## FTagContainerAggregator::FTagContainerAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1564 · function

```
FTagContainerAggregator::FTagContainerAggregator(FTagContainerAggregator && Other)
```

AST · строки 1564–1570

```
1565 Инициализирует — : CapturedActorTags(MoveTemp(Other.CapturedActorTags)) , CapturedSpecTags(MoveTemp(Other.CapturedSpecTags)) , CachedAggregator(MoveTemp(Other.CachedAggregator)) , CacheIsValid(Other.CacheIsValid)
1569 Пустое тело функции.
```

<a id="sym-618034"></a>

## FTagContainerAggregator::FTagContainerAggregator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1572 · function

```
FTagContainerAggregator::FTagContainerAggregator(const FTagContainerAggregator & Other)
```

AST · строки 1572–1578

```
1573 Инициализирует — : CapturedActorTags(Other.CapturedActorTags) , CapturedSpecTags(Other.CapturedSpecTags) , CachedAggregator(Other.CachedAggregator) , CacheIsValid(Other.CacheIsValid)
1577 Пустое тело функции.
```

<a id="sym-618035"></a>

## FTagContainerAggregator::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1580 · function

```
FTagContainerAggregator & FTagContainerAggregator::operator =(FTagContainerAggregator && Other)
```

Границы Ctags · строки 1580–1587

```
1582 Записывает в CapturedActorTags значение MoveTemp(Other.CapturedActorTags)
1583 Записывает в CapturedSpecTags значение MoveTemp(Other.CapturedSpecTags)
1584 Записывает в CachedAggregator значение MoveTemp(Other.CachedAggregator)
1585 Записывает в CacheIsValid значение Other.CacheIsValid
1586 Возвращает *this
```

<a id="sym-618036"></a>

## FTagContainerAggregator::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1589 · function

```
FTagContainerAggregator & FTagContainerAggregator::operator =(const FTagContainerAggregator & Other)
```

Границы Ctags · строки 1589–1596

```
1591 Записывает в CapturedActorTags значение Other.CapturedActorTags
1592 Записывает в CapturedSpecTags значение Other.CapturedSpecTags
1593 Записывает в CachedAggregator значение Other.CachedAggregator
1594 Записывает в CacheIsValid значение Other.CacheIsValid
1595 Возвращает *this
```

<a id="sym-618037"></a>

## FTagContainerAggregator::GetActorTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1599 · prototype

```
UE_API FGameplayTagContainer & FTagContainerAggregator::GetActorTags()
```

[Разбор связанной реализации](symbols-0616.md#sym-615035)

Комментарий исходника

```
Returns tags from the source or target actor
```

<a id="sym-618038"></a>

## FTagContainerAggregator::GetActorTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1600 · prototype

```
UE_API const FGameplayTagContainer & FTagContainerAggregator::GetActorTags() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615036)

<a id="sym-618039"></a>

## FTagContainerAggregator::GetSpecTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1603 · prototype

```
UE_API FGameplayTagContainer & FTagContainerAggregator::GetSpecTags()
```

[Разбор связанной реализации](symbols-0616.md#sym-615037)

Комментарий исходника

```
Get tags that came from the effect spec
```

<a id="sym-618040"></a>

## FTagContainerAggregator::GetSpecTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1604 · prototype

```
UE_API const FGameplayTagContainer & FTagContainerAggregator::GetSpecTags() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615038)

<a id="sym-618041"></a>

## FTagContainerAggregator::GetAggregatedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1607 · prototype

```
UE_API const FGameplayTagContainer * FTagContainerAggregator::GetAggregatedTags() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615034)

Комментарий исходника

```
Returns combination of spec and actor tags
```

<a id="sym-618042"></a>

## FGameplayEffectSpecHandle::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1626 · prototype

```
FGameplayEffectSpecHandle::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-618043"></a>

## FGameplayEffectSpecHandle::FGameplayEffectSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1629 · prototype

```
UE_API FGameplayEffectSpecHandle::FGameplayEffectSpecHandle(FGameplayEffectSpec * DataPtr)
```

[Разбор связанной реализации](symbols-0616.md#sym-615040)

<a id="sym-618044"></a>

## FGameplayEffectSpecHandle::Clear

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1634 · function

```
void FGameplayEffectSpecHandle::Clear()
```

Передаёт управление Data.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1634–1637

```
1636 Вызывает Data.Reset()
```

<a id="sym-618045"></a>

## FGameplayEffectSpecHandle::IsValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1639 · function

```
bool FGameplayEffectSpecHandle::IsValid() const
```

Возвращает результат Data.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1639–1642

```
1641 Возвращает Data.IsValid()
```

<a id="sym-618046"></a>

## FGameplayEffectSpecHandle::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1644 · prototype

```
UE_API bool FGameplayEffectSpecHandle::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0616.md#sym-615041)

<a id="sym-618047"></a>

## FGameplayEffectSpecHandle::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1647 · function

```
bool FGameplayEffectSpecHandle::operator ==(FGameplayEffectSpecHandle const & Other) const
```

AST · строки 1647–1653

```
1650 Объявляет — bool bBothValid = IsValid() && Other.IsValid();
1651 Объявляет — bool bBothInvalid = !IsValid() && !Other.IsValid();
1652 Возвращает (bBothInvalid || (bBothValid && (Data.Get() == Other.Data.Get())))
```

<a id="sym-618048"></a>

## FGameplayEffectSpecHandle::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1656 · function

```
bool FGameplayEffectSpecHandle::operator !=(FGameplayEffectSpecHandle const & Other) const
```

AST · строки 1656–1659

```
1658 Возвращает !(FGameplayEffectSpecHandle::operator==(Other))
```

<a id="sym-618049"></a>

## FMinimalReplicationTagCountMap::FMinimalReplicationTagCountMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1680 · function

```
GENERATED_USTRUCT_BODY () FMinimalReplicationTagCountMap::FMinimalReplicationTagCountMap()
```

AST · строки 1680–1684

```
1681 Инициализирует — : Owner(nullptr)
1683 Записывает в MapID значение 0
```

<a id="sym-618050"></a>

## FMinimalReplicationTagCountMap::AddTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1686 · function

```
void FMinimalReplicationTagCountMap::AddTag(const FGameplayTag & Tag)
```

AST · строки 1686–1695

```
1688 Если (!Tag.IsValid())
1690   Завершает вызов без значения
1693 Операция — MapID++
1694 Операция — TagMap.FindOrAdd(Tag)++
```

<a id="sym-618051"></a>

## FMinimalReplicationTagCountMap::RemoveTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1697 · prototype

```
UE_API void FMinimalReplicationTagCountMap::RemoveTag(const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-0616.md#sym-615051)

<a id="sym-618052"></a>

## FMinimalReplicationTagCountMap::AddTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1699 · function

```
void FMinimalReplicationTagCountMap::AddTags(const FGameplayTagContainer & Container)
```

AST · строки 1699–1705

```
1701 Перебор — for (const FGameplayTag& Tag : Container)
1703   Вызывает AddTag(Tag)
```

<a id="sym-618053"></a>

## FMinimalReplicationTagCountMap::RemoveTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1707 · function

```
void FMinimalReplicationTagCountMap::RemoveTags(const FGameplayTagContainer & Container)
```

AST · строки 1707–1713

```
1709 Перебор — for (const FGameplayTag& Tag : Container)
1711   Вызывает RemoveTag(Tag)
```

<a id="sym-618054"></a>

## FMinimalReplicationTagCountMap::SetTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1715 · function

```
void FMinimalReplicationTagCountMap::SetTagCount(const FGameplayTag & Tag,int32 NewCount)
```

AST · строки 1715–1731

```
1717 Если (!Tag.IsValid())
1719   Завершает вызов без значения
1722 Операция — MapID++
1723 Объявляет — int32& Count = TagMap.FindOrAdd(Tag);
1724 Записывает в Count значение FMath::Max(0, NewCount)
1726 Если (Count == 0)
1729   Вызывает TagMap.Remove(Tag)
```

<a id="sym-618055"></a>

## FMinimalReplicationTagCountMap::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1733 · prototype

```
UE_API bool FMinimalReplicationTagCountMap::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0616.md#sym-615052)

<a id="sym-618056"></a>

## FMinimalReplicationTagCountMap::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1741 · function

```
bool FMinimalReplicationTagCountMap::operator ==(FMinimalReplicationTagCountMap const & Other) const
```

AST · строки 1741–1744

```
1743 Возвращает (MapID == Other.MapID)
```

<a id="sym-618057"></a>

## FMinimalReplicationTagCountMap::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1747 · function

```
bool FMinimalReplicationTagCountMap::operator !=(FMinimalReplicationTagCountMap const & Other) const
```

AST · строки 1747–1750

```
1749 Возвращает !(FMinimalReplicationTagCountMap::operator==(Other))
```

<a id="sym-618058"></a>

## FMinimalReplicationTagCountMap::SetRequireNonOwningNetConnection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1755 · function

```
void FMinimalReplicationTagCountMap::SetRequireNonOwningNetConnection(bool b)
```

Выполняет присваивание bRequireNonOwningNetConnection из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1755–1755

```
1755 Записывает в bRequireNonOwningNetConnection значение b
```

<a id="sym-618059"></a>

## FMinimalReplicationTagCountMap::SetOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1757 · prototype

```
UE_API void FMinimalReplicationTagCountMap::SetOwner(UAbilitySystemComponent * ASC)
```

[Разбор связанной реализации](symbols-0616.md#sym-615053)

<a id="sym-618060"></a>

## FMinimalReplicationTagCountMap::RemoveAllTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1760 · prototype

```
UE_API void FMinimalReplicationTagCountMap::RemoveAllTags()
```

[Разбор связанной реализации](symbols-0616.md#sym-615054)

Комментарий исходника

```
Removes all tags that this container is granting
```

<a id="sym-618061"></a>

## FMinimalReplicationTagCountMap::UpdateOwnerTagMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1769 · prototype

```
UE_API void FMinimalReplicationTagCountMap::UpdateOwnerTagMap()
```

[Разбор связанной реализации](symbols-0616.md#sym-615055)

<a id="sym-618062"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayEffectTypes.h, строка 1783 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnExternalGameplayModifierDependencyChange)
```

Явное объявление · строки 1783–1783

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExternalGameplayModifierDependencyChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-618063"></a>

## UGameplayModMagnitudeCalculation::CalculateBaseMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayModMagnitudeCalculation.h, строка 30 · prototype

```
UE_API float UGameplayModMagnitudeCalculation::CalculateBaseMagnitude(const FGameplayEffectSpec & Spec) const
```

Явное объявление · строки 30–30

```
30 Событие UGameplayModMagnitudeCalculation::CalculateBaseMagnitude допускает переопределение в Blueprint. Нативная точка реализации — CalculateBaseMagnitude_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0616.md#sym-615057)

<a id="sym-618064"></a>

## UGameplayModMagnitudeCalculation::GetExternalModifierDependencyMulticast

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayModMagnitudeCalculation.h, строка 42 · prototype

```
UE_API FOnExternalGameplayModifierDependencyChange * UGameplayModMagnitudeCalculation::GetExternalModifierDependencyMulticast(const FGameplayEffectSpec & Spec,UWorld * World) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615058)

Комментарий исходника

```
If the magnitude resultant from the custom calculation depends on game code-specific conditions that are not under the purview of the ability system,
this method should be overridden to provide a multicast delegate that will fire when the reliant conditions change, so that the magnitude can be recalculated
and updated.

@param Spec	Gameplay effect spec that is requesting the delegate
@param World	UWorld that is requesting the delegate

@return Multicast delegate that will fire when this calculation's external dependencies change, if any
```

<a id="sym-618065"></a>

## UGameplayModMagnitudeCalculation::ShouldAllowNonNetAuthorityDependencyRegistration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayModMagnitudeCalculation.h, строка 45 · prototype

```
UE_API bool UGameplayModMagnitudeCalculation::ShouldAllowNonNetAuthorityDependencyRegistration() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615059)

Комментарий исходника

```
Simple accessor to bAllowNonNetAuthorityDependencyRegistration with some validation: Read the comment on that variable for usage!!!
```

<a id="sym-618066"></a>

## UGameplayModMagnitudeCalculation::GetCapturedAttributeMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayModMagnitudeCalculation.h, строка 50 · prototype

```
UE_API bool UGameplayModMagnitudeCalculation::GetCapturedAttributeMagnitude(const FGameplayEffectAttributeCaptureDefinition & Def,const FGameplayEffectSpec & Spec,const FAggregatorEvaluateParameters & EvaluationParameters,OUT float & Magnitude) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615060)

Комментарий исходника

```
Convenience method to get attribute magnitude during a CalculateMagnitude call
```

<a id="sym-618067"></a>

## UGameplayModMagnitudeCalculation::K2_GetCapturedAttributeMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayModMagnitudeCalculation.h, строка 79 · prototype

```
UE_API float UGameplayModMagnitudeCalculation::K2_GetCapturedAttributeMagnitude(const FGameplayEffectSpec & EffectSpec,FGameplayAttribute Attribute,const FGameplayTagContainer & SourceTags,const FGameplayTagContainer & TargetTags) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615061)

Комментарий исходника

```
Gets the captured magnitude value for the given Attribute
For this to work correctly, the Attribute needs to be added to the Relevant Attributes to Capture array

@param EffectSpec The Gameplay Effect Spec to get the info from
@param Attribute The attribute to query

@return The magnitude value if found, zero otherwise
```

<a id="sym-618068"></a>

## UGameplayModMagnitudeCalculation::GetSetByCallerMagnitudeByTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayModMagnitudeCalculation.h, строка 90 · prototype

```
UE_API float UGameplayModMagnitudeCalculation::GetSetByCallerMagnitudeByTag(const FGameplayEffectSpec & EffectSpec,const FGameplayTag & Tag) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615062)

Комментарий исходника

```
Extracts the Set by Caller Magnitude from a Gameplay Effect Spec

@param EffectSpec The Gameplay Effect Spec to get the info from
@param Tag The effect tag to query

@return The magnitude value if found, zero otherwise
```

<a id="sym-618069"></a>

## UGameplayModMagnitudeCalculation::GetSetByCallerMagnitudeByName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayModMagnitudeCalculation.h, строка 101 · prototype

```
UE_API float UGameplayModMagnitudeCalculation::GetSetByCallerMagnitudeByName(const FGameplayEffectSpec & EffectSpec,const FName & MagnitudeName) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615063)

Комментарий исходника

```
Extracts the Set by Caller Magnitude from a Gameplay Effect Spec

@param EffectSpec The Gameplay Effect Spec to get the info from
@param MagnitudeName The effect name to query

@return The magnitude value if found, zero otherwise
```

<a id="sym-618070"></a>

## UGameplayModMagnitudeCalculation::GetSourceAggregatedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayModMagnitudeCalculation.h, строка 111 · prototype

```
UE_API FGameplayTagContainer UGameplayModMagnitudeCalculation::GetSourceAggregatedTags(const FGameplayEffectSpec & EffectSpec) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615064)

Комментарий исходника

```
Copies and returns the source aggregated tags from a Gameplay Effect Spec

@param EffectSpec The Gameplay Effect Spec to get the info from

@return Gameplay Tag Container with the copied tags. The container will be empty if no captured source tags exist.
```

<a id="sym-618071"></a>

## UGameplayModMagnitudeCalculation::GetSourceActorTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayModMagnitudeCalculation.h, строка 121 · prototype

```
UE_API const FGameplayTagContainer & UGameplayModMagnitudeCalculation::GetSourceActorTags(const FGameplayEffectSpec & EffectSpec) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615065)

Комментарий исходника

```
Returns the source actor tags from a Gameplay Effect Spec

@param EffectSpec The Gameplay Effect Spec to get the info from

@return Gameplay Tag Container with the copied tags. The container will be empty if no captured source tags exist.
```

<a id="sym-618072"></a>

## UGameplayModMagnitudeCalculation::GetSourceSpecTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayModMagnitudeCalculation.h, строка 131 · prototype

```
UE_API const FGameplayTagContainer & UGameplayModMagnitudeCalculation::GetSourceSpecTags(const FGameplayEffectSpec & EffectSpec) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615066)

Комментарий исходника

```
Returns the source spec tags from a Gameplay Effect Spec

@param EffectSpec The Gameplay Effect Spec to get the info from

@return Gameplay Tag Container with the copied tags. The container will be empty if no captured source tags exist.
```

<a id="sym-618073"></a>

## UGameplayModMagnitudeCalculation::GetTargetAggregatedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayModMagnitudeCalculation.h, строка 141 · prototype

```
UE_API FGameplayTagContainer UGameplayModMagnitudeCalculation::GetTargetAggregatedTags(const FGameplayEffectSpec & EffectSpec) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615067)

Комментарий исходника

```
Copies and returns the target aggregated tags from a Gameplay Effect Spec

@param EffectSpec The Gameplay Effect Spec to get the info from

@return Gameplay Tag Container with the copied tags. The container will be empty if no captured source tags exist.
```

<a id="sym-618074"></a>

## UGameplayModMagnitudeCalculation::GetTargetActorTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayModMagnitudeCalculation.h, строка 152 · prototype

```
UE_API const FGameplayTagContainer & UGameplayModMagnitudeCalculation::GetTargetActorTags(const FGameplayEffectSpec & EffectSpec) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615068)

Комментарий исходника

```
Returns the target actor tags from a Gameplay Effect Spec
Useful for Modifier Magnitude Calculations

@param EffectSpec The Gameplay Effect Spec to get the info from

@return Gameplay Tag Container with the copied tags. The container will be empty if no captured source tags exist.
```

<a id="sym-618075"></a>

## UGameplayModMagnitudeCalculation::GetTargetSpecTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayModMagnitudeCalculation.h, строка 163 · prototype

```
UE_API const FGameplayTagContainer & UGameplayModMagnitudeCalculation::GetTargetSpecTags(const FGameplayEffectSpec & EffectSpec) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615069)

Комментарий исходника

```
Returns the target spec tags from a Gameplay Effect Spec
Useful for Modifier Magnitude Calculations

@param EffectSpec The Gameplay Effect Spec to get the info from

@return Gameplay Tag Container with the copied tags. The container will be empty if no captured source tags exist.
```

<a id="sym-618076"></a>

## DECLARE_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 20 · prototype

```
DECLARE_DELEGATE(FPredictionKeyEvent)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FPredictionKeyEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-618077"></a>

## FPredictionKey::FPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 301 · prototype

```
FPredictionKey::FPredictionKey()
```

Явное объявление · строки 301–301

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-618078"></a>

## FPredictionKey::CreateNewPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 316 · prototype

```
UE_API FPredictionKey FPredictionKey::CreateNewPredictionKey(const UAbilitySystemComponent *)
```

[Разбор связанной реализации](symbols-0616.md#sym-615080)

Комментарий исходника

```
Construct a new prediction key with no dependencies
```

<a id="sym-618079"></a>

## FPredictionKey::CreateNewServerInitiatedKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 319 · prototype

```
UE_API FPredictionKey FPredictionKey::CreateNewServerInitiatedKey(const UAbilitySystemComponent *)
```

[Разбор связанной реализации](symbols-0616.md#sym-615081)

Комментарий исходника

```
Construct a new server initiation key, for abilities activated on the server
```

<a id="sym-618080"></a>

## FPredictionKey::GenerateDependentPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 322 · prototype

```
UE_API void FPredictionKey::GenerateDependentPredictionKey()
```

[Разбор связанной реализации](symbols-0616.md#sym-615079)

Комментарий исходника

```
Create a new dependent prediction key: keep our existing base or use the current key as the base.
```

<a id="sym-618081"></a>

## FPredictionKey::NewRejectedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 325 · prototype

```
UE_API FPredictionKeyEvent & FPredictionKey::NewRejectedDelegate()
```

[Разбор связанной реализации](symbols-0616.md#sym-615082)

Комментарий исходника

```
Creates new delegate called only when this key is rejected.
```

<a id="sym-618082"></a>

## FPredictionKey::NewCaughtUpDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 328 · prototype

```
UE_API FPredictionKeyEvent & FPredictionKey::NewCaughtUpDelegate()
```

[Разбор связанной реализации](symbols-0616.md#sym-615083)

Комментарий исходника

```
Creates new delegate called only when replicated state catches up to this key.
```

<a id="sym-618083"></a>

## FPredictionKey::NewRejectOrCaughtUpDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 331 · prototype

```
UE_API void FPredictionKey::NewRejectOrCaughtUpDelegate(FPredictionKeyEvent Event)
```

[Разбор связанной реализации](symbols-0616.md#sym-615084)

Комментарий исходника

```
Add a new delegate that is called if the key is rejected or caught up to.
```

<a id="sym-618084"></a>

## FPredictionKey::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 333 · prototype

```
UE_API bool FPredictionKey::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0616.md#sym-615077)

<a id="sym-618085"></a>

## FPredictionKey::IsValidKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 336 · function

```
bool FPredictionKey::IsValidKey() const
```

Результат определяет оператор > для левого операнда Current и правого операнда 0.

AST · строки 336–339

```
338 Возвращает Current > 0
```

<a id="sym-618086"></a>

## FPredictionKey::IsLocalClientKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 342 · function

```
bool FPredictionKey::IsLocalClientKey() const
```

AST · строки 342–345

```
344 Возвращает Current > 0 && !bIsServerInitiated
```

<a id="sym-618087"></a>

## FPredictionKey::IsServerInitiatedKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 348 · function

```
bool FPredictionKey::IsServerInitiatedKey() const
```

AST · строки 348–351

```
350 Возвращает bIsServerInitiated
```

<a id="sym-618088"></a>

## FPredictionKey::IsValidForMorePrediction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 354 · function

```
bool FPredictionKey::IsValidForMorePrediction() const
```

Возвращает результат IsLocalClientKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает IsLocalClientKey()
```

<a id="sym-618089"></a>

## FPredictionKey::WasReceived

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 360 · function

```
bool FPredictionKey::WasReceived() const
```

AST · строки 360–363

```
362 Возвращает PredictiveConnectionObjectKey != FObjectKey()
```

<a id="sym-618090"></a>

## FPredictionKey::WasLocallyGenerated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 365 · function

```
bool FPredictionKey::WasLocallyGenerated() const
```

AST · строки 365–368

```
367 Возвращает (Current > 0) && (PredictiveConnectionObjectKey == FObjectKey())
```

<a id="sym-618091"></a>

## FPredictionKey::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 370 · function

```
bool FPredictionKey::operator ==(const FPredictionKey & Other) const
```

AST · строки 370–374

```
373 Возвращает Current == Other.Current && bIsServerInitiated == Other.bIsServerInitiated
```

<a id="sym-618092"></a>

## FPredictionKey::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 376 · function

```
bool FPredictionKey::operator !=(const FPredictionKey & Other) const
```

AST · строки 376–379

```
378 Возвращает !(*this == Other)
```

<a id="sym-618093"></a>

## FPredictionKey::ToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 381 · function

```
FString FPredictionKey::ToString() const
```

AST · строки 381–384

```
383 Возвращает bIsServerInitiated ? FString::Printf(TEXT("[Srv: %d]"), Current) : FString::Printf(TEXT("[%d/%d]"), Current, Base)
```

<a id="sym-618094"></a>

## GetTypeHash

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 386 · function

```
uint32 GetTypeHash(const FPredictionKey & InKey)
```

AST · строки 386–390

```
389 Возвращает ((InKey.Current << 1) | (InKey.bIsServerInitiated & 1))
```

<a id="sym-618095"></a>

## FPredictionKey::GetPredictiveConnectionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 392 · function

```
uint64 FPredictionKey::GetPredictiveConnectionKey() const
```

AST · строки 392–399

```
394 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
395   Возвращает BitCast<uint64>(PredictiveConnectionObjectKey.GetRemoteId())
396   Ветка препроцессора — #else
397     Возвращает BitCast<uint64>(PredictiveConnectionObjectKey)
```

<a id="sym-618096"></a>

## FPredictionKey::GenerateNewPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 404 · prototype

```
UE_API void FPredictionKey::GenerateNewPredictionKey()
```

[Разбор связанной реализации](symbols-0616.md#sym-615078)

<a id="sym-618097"></a>

## FPredictionKey::FPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 406 · function

```
FPredictionKey::FPredictionKey(int32 Key)
```

AST · строки 406–410

```
407 Инициализирует — : Current(static_cast<KeyType>(Key))
409 Вызывает check(Key >= 0 && Key <= std::numeric_limits<KeyType>::max())
```

<a id="sym-618098"></a>

## FPredictionKeyDelegates::Get

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 453 · prototype

```
FPredictionKeyDelegates & FPredictionKeyDelegates::Get()
```

[Разбор связанной реализации](symbols-0616.md#sym-615085)

<a id="sym-618099"></a>

## FPredictionKeyDelegates::NewRejectedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 455 · prototype

```
FPredictionKeyEvent & FPredictionKeyDelegates::NewRejectedDelegate(FPredictionKey::KeyType Key)
```

[Разбор связанной реализации](symbols-0616.md#sym-615086)

<a id="sym-618100"></a>

## FPredictionKeyDelegates::NewCaughtUpDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 456 · prototype

```
FPredictionKeyEvent & FPredictionKeyDelegates::NewCaughtUpDelegate(FPredictionKey::KeyType Key)
```

[Разбор связанной реализации](symbols-0616.md#sym-615087)

<a id="sym-618101"></a>

## FPredictionKeyDelegates::NewRejectOrCaughtUpDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 457 · prototype

```
void FPredictionKeyDelegates::NewRejectOrCaughtUpDelegate(FPredictionKey::KeyType Key,FPredictionKeyEvent NewEvent)
```

[Разбор связанной реализации](symbols-0616.md#sym-615088)

<a id="sym-618102"></a>

## FPredictionKeyDelegates::BroadcastRejectedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 459 · prototype

```
void FPredictionKeyDelegates::BroadcastRejectedDelegate(FPredictionKey::KeyType Key)
```

[Разбор связанной реализации](symbols-0616.md#sym-615089)

<a id="sym-618103"></a>

## FPredictionKeyDelegates::BroadcastCaughtUpDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 460 · prototype

```
void FPredictionKeyDelegates::BroadcastCaughtUpDelegate(FPredictionKey::KeyType Key)
```

[Разбор связанной реализации](symbols-0616.md#sym-615090)

<a id="sym-618104"></a>

## FPredictionKeyDelegates::Reject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 462 · prototype

```
void FPredictionKeyDelegates::Reject(FPredictionKey::KeyType Key)
```

[Разбор связанной реализации](symbols-0616.md#sym-615091)

<a id="sym-618105"></a>

## FPredictionKeyDelegates::CatchUpTo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 463 · prototype

```
void FPredictionKeyDelegates::CatchUpTo(FPredictionKey::KeyType Key)
```

[Разбор связанной реализации](symbols-0616.md#sym-615092)

<a id="sym-618106"></a>

## FPredictionKeyDelegates::AddDependency

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 465 · prototype

```
void FPredictionKeyDelegates::AddDependency(FPredictionKey::KeyType ThisKey,FPredictionKey::KeyType DependsOn)
```

[Разбор связанной реализации](symbols-0616.md#sym-615093)

<a id="sym-618107"></a>

## FScopedPredictionWindow::FScopedPredictionWindow

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 485 · prototype

```
UE_API FScopedPredictionWindow::FScopedPredictionWindow(UAbilitySystemComponent * AbilitySystemComponent,FPredictionKey InPredictionKey,bool InSetReplicatedPredictionKey=true)
```

[Разбор связанной реализации](symbols-0616.md#sym-615094)

Комментарий исходника

```
To be called on server when a new prediction key is received from the client (In an RPC). 
InSetReplicatedPredictionKey should be set to false in cases where we want a scoped prediction key but have already repped the prediction key.
(For example, cached target data will restore the prediction key that the TD was sent with, but this key was already repped down as confirmed when received)
```

<a id="sym-618108"></a>

## FScopedPredictionWindow::FScopedPredictionWindow

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 488 · prototype

```
UE_API FScopedPredictionWindow::FScopedPredictionWindow(UAbilitySystemComponent * AbilitySystemComponent,bool CanGenerateNewKey=true)
```

[Разбор связанной реализации](symbols-0616.md#sym-615095)

Комментарий исходника

```
To be called in the callsite where the predictive code will take place. This generates a new PredictionKey and acts as a synchonization point between client and server for that key.
```

<a id="sym-618109"></a>

## FScopedPredictionWindow::~FScopedPredictionWindow

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 490 · prototype

```
UE_API FScopedPredictionWindow::~FScopedPredictionWindow()
```

[Разбор связанной реализации](symbols-0616.md#sym-615097)

<a id="sym-618110"></a>

## FScopedDiscardPredictions::FScopedDiscardPredictions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 530 · prototype

```
UE_API FScopedDiscardPredictions::FScopedDiscardPredictions(UAbilitySystemComponent * AbilitySystemComponent,EGasPredictionKeyResult HowToHandlePredictions=EGasPredictionKeyResult::SilentlyDrop)
```

[Разбор связанной реализации](symbols-0616.md#sym-615098)

Комментарий исходника

```
Pass in the AbilitySystemComponent to discard predictions on.  Optionally, if we want to do something other than just Drop the prediction events you can override that.
```

<a id="sym-618111"></a>

## FScopedDiscardPredictions::~FScopedDiscardPredictions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 533 · prototype

```
UE_API FScopedDiscardPredictions::~FScopedDiscardPredictions()
```

[Разбор связанной реализации](symbols-0616.md#sym-615099)

Комментарий исходника

```
When the scope ends, we will perform the final drop/ack/nack of the prediction chain
```

<a id="sym-618112"></a>

## FReplicatedPredictionKeyItem::FReplicatedPredictionKeyItem

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 575 · prototype

```
GENERATED_USTRUCT_BODY () FReplicatedPredictionKeyItem::FReplicatedPredictionKeyItem()
```

Комментарий исходника

```
As we know that FReplicatedPredictionKeyItem is well behaved and does not leak outside of FReplicatedPredictionKeyMap we allow ReplicationID and ReplicationKey to be copied around to avoid issues when instantiating from archetype or CDO
```

<a id="sym-618113"></a>

## FReplicatedPredictionKeyItem::FReplicatedPredictionKeyItem

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 576 · prototype

```
FReplicatedPredictionKeyItem::FReplicatedPredictionKeyItem(const FReplicatedPredictionKeyItem & Other)
```

[Разбор связанной реализации](symbols-0616.md#sym-615073)

<a id="sym-618114"></a>

## FReplicatedPredictionKeyItem::FReplicatedPredictionKeyItem

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 577 · prototype

```
FReplicatedPredictionKeyItem::FReplicatedPredictionKeyItem(FReplicatedPredictionKeyItem && Other)
```

[Разбор связанной реализации](symbols-0616.md#sym-615075)

<a id="sym-618115"></a>

## FReplicatedPredictionKeyItem::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 578 · prototype

```
FReplicatedPredictionKeyItem & FReplicatedPredictionKeyItem::operator =(FReplicatedPredictionKeyItem && other)
```

[Разбор связанной реализации](symbols-0616.md#sym-615076)

<a id="sym-618116"></a>

## FReplicatedPredictionKeyItem::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 579 · prototype

```
FReplicatedPredictionKeyItem & FReplicatedPredictionKeyItem::operator =(const FReplicatedPredictionKeyItem & other)
```

[Разбор связанной реализации](symbols-0616.md#sym-615074)

<a id="sym-618117"></a>

## FReplicatedPredictionKeyItem::PostReplicatedAdd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 584 · function

```
void FReplicatedPredictionKeyItem::PostReplicatedAdd(const struct FReplicatedPredictionKeyMap & InArray)
```

Передаёт управление OnRep с аргументами InArray. Сам вызов записан как отдельная инструкция.

AST · строки 584–584

```
584 Вызывает OnRep(InArray)
```

<a id="sym-618118"></a>

## FReplicatedPredictionKeyItem::PostReplicatedChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 585 · function

```
void FReplicatedPredictionKeyItem::PostReplicatedChange(const struct FReplicatedPredictionKeyMap & InArray)
```

Передаёт управление OnRep с аргументами InArray. Сам вызов записан как отдельная инструкция.

AST · строки 585–585

```
585 Вызывает OnRep(InArray)
```

<a id="sym-618119"></a>

## FReplicatedPredictionKeyItem::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 587 · function

```
FString FReplicatedPredictionKeyItem::GetDebugString()
```

Возвращает результат PredictionKey.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–587

```
587 Возвращает PredictionKey.ToString()
```

<a id="sym-618120"></a>

## FReplicatedPredictionKeyItem::OnRep

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 591 · prototype

```
void FReplicatedPredictionKeyItem::OnRep(const struct FReplicatedPredictionKeyMap & InArray)
```

[Разбор связанной реализации](symbols-0616.md#sym-615100)

<a id="sym-618121"></a>

## FReplicatedPredictionKeyMap::FReplicatedPredictionKeyMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 599 · prototype

```
GENERATED_USTRUCT_BODY () FReplicatedPredictionKeyMap::FReplicatedPredictionKeyMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-618122"></a>

## FReplicatedPredictionKeyMap::ReplicatePredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 604 · prototype

```
void FReplicatedPredictionKeyMap::ReplicatePredictionKey(FPredictionKey Key)
```

[Разбор связанной реализации](symbols-0616.md#sym-615103)

<a id="sym-618123"></a>

## FReplicatedPredictionKeyMap::NetDeltaSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 606 · prototype

```
bool FReplicatedPredictionKeyMap::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms)
```

[Разбор связанной реализации](symbols-0616.md#sym-615102)

<a id="sym-618124"></a>

## FReplicatedPredictionKeyMap::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayPrediction.h, строка 608 · prototype

```
FString FReplicatedPredictionKeyMap::GetDebugString() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615104)

<a id="sym-618125"></a>

## FGameplayTagReponsePair::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayTagResponseTable.h, строка 21 · prototype

```
FGameplayTagReponsePair::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-618126"></a>

## FGameplayTagResponseTableEntry::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayTagResponseTable.h, строка 43 · prototype

```
FGameplayTagResponseTableEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-618127"></a>

## UGameplayTagReponseTable::RegisterResponseForEvents

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayTagResponseTable.h, строка 72 · prototype

```
UE_API void UGameplayTagReponseTable::RegisterResponseForEvents(UAbilitySystemComponent * ASC)
```

[Разбор связанной реализации](symbols-0616.md#sym-615107)

Комментарий исходника

```
Registers for tag events for the given ability system component. Note this will happen to every spawned ASC, we may want to allow games
to limit what classe this is called on, or potentially build into the table class restrictions for each response entry.
```

<a id="sym-618128"></a>

## UGameplayTagReponseTable::PostLoad

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayTagResponseTable.h, строка 74 · prototype

```
UE_API void UGameplayTagReponseTable::PostLoad()
```

[Разбор связанной реализации](symbols-0616.md#sym-615106)

<a id="sym-618129"></a>

## UGameplayTagReponseTable::TagResponseEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayTagResponseTable.h, строка 79 · prototype

```
UE_API void UGameplayTagReponseTable::TagResponseEvent(const FGameplayTag Tag,int32 NewCount,UAbilitySystemComponent * ASC,int32 idx)
```

[Разбор связанной реализации](symbols-0616.md#sym-615108)

<a id="sym-618130"></a>

## UGameplayTagReponseTable::MakeQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayTagResponseTable.h, строка 84 · function

```
FGameplayEffectQuery & UGameplayTagReponseTable::MakeQuery(const FGameplayTag & Tag) const
```

Границы Ctags · строки 84–88

```
86 Вызывает Query.OwningTagQuery.ReplaceTagFast(Tag)
87 Возвращает Query
```

<a id="sym-618131"></a>

## UGameplayTagReponseTable::Remove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayTagResponseTable.h, строка 102 · prototype

```
UE_API void UGameplayTagReponseTable::Remove(UAbilitySystemComponent * ASC,TArray<FActiveGameplayEffectHandle> & Handles)
```

[Разбор связанной реализации](symbols-0616.md#sym-615110)

<a id="sym-618132"></a>

## UGameplayTagReponseTable::AddOrUpdate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayTagResponseTable.h, строка 104 · prototype

```
UE_API void UGameplayTagReponseTable::AddOrUpdate(UAbilitySystemComponent * ASC,const TArray<TSubclassOf<UGameplayEffect>> & ResponseGameplayEffects,int32 TotalCount,TArray<FActiveGameplayEffectHandle> & Handles)
```

[Разбор связанной реализации](symbols-0616.md#sym-615111)

<a id="sym-618133"></a>

## UGameplayTagReponseTable::GetCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayTagResponseTable.h, строка 106 · prototype

```
UE_API int32 UGameplayTagReponseTable::GetCount(const FGameplayTagReponsePair & Pair,UAbilitySystemComponent * ASC) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615109)

<a id="sym-618134"></a>

## FScalableFloat::FScalableFloat

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 18 · function

```
GENERATED_USTRUCT_BODY () FScalableFloat::FScalableFloat()
```

AST · строки 18–23

```
19 Инициализирует — : Value(0.f) , LocalCachedCurveID(INDEX_NONE) , CachedCurve(nullptr)
22 Пустое тело функции.
```

<a id="sym-618135"></a>

## FScalableFloat::FScalableFloat

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 25 · function

```
FScalableFloat::FScalableFloat(float InInitialValue)
```

AST · строки 25–30

```
26 Инициализирует — : Value(InInitialValue) , LocalCachedCurveID(INDEX_NONE) , CachedCurve(nullptr)
29 Пустое тело функции.
```

<a id="sym-618136"></a>

## FScalableFloat::~FScalableFloat

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 32 · prototype

```
FScalableFloat::~FScalableFloat()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-618137"></a>

## FScalableFloat::GetValueAtLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 54 · prototype

```
UE_API float FScalableFloat::GetValueAtLevel(float Level,const FString * ContextString=nullptr) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615114)

Комментарий исходника

```
Returns the scaled value at a given level
```

<a id="sym-618138"></a>

## FScalableFloat::GetValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 57 · prototype

```
UE_API float FScalableFloat::GetValue(const FString * ContextString=nullptr) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615115)

Комментарий исходника

```
Returns the scaled value at level 0
```

<a id="sym-618139"></a>

## FScalableFloat::AsBool

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 60 · prototype

```
UE_API bool FScalableFloat::AsBool(float Level=0,const FString * ContextString=nullptr) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615116)

Комментарий исходника

```
Used when using a scalable float as a bool
```

<a id="sym-618140"></a>

## FScalableFloat::AsInteger

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 63 · prototype

```
UE_API int32 FScalableFloat::AsInteger(float Level=0,const FString * ContextString=nullptr) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615117)

Комментарий исходника

```
Returns the value as an int32
```

<a id="sym-618141"></a>

## FScalableFloat::EvaluateCurveAtLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 66 · prototype

```
UE_API bool FScalableFloat::EvaluateCurveAtLevel(float & OutValue,const FRealCurve * & OutCurve,float Level,const FString & ContextString,bool bWarnIfInvalid=true) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615113)

Комментарий исходника

```
Gets the value and possible curve at a given level, returning false if it failed to find a good value
```

<a id="sym-618142"></a>

## FScalableFloat::IsStatic

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 69 · function

```
bool FScalableFloat::IsStatic() const
```

Возвращает результат Curve.RowName.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Curve.RowName.IsNone()
```

<a id="sym-618143"></a>

## FScalableFloat::SetValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 75 · prototype

```
UE_API void FScalableFloat::SetValue(float NewValue)
```

[Разбор связанной реализации](symbols-0616.md#sym-615118)

Комментарий исходника

```
Sets raw value
```

<a id="sym-618144"></a>

## FScalableFloat::SetScalingValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 78 · prototype

```
UE_API void FScalableFloat::SetScalingValue(float InCoeffecient,FName InRowName,UCurveTable * InTable)
```

[Разбор связанной реализации](symbols-0616.md#sym-615119)

Комментарий исходника

```
Overrides raw value and curve reference
```

<a id="sym-618145"></a>

## FScalableFloat::GetValueChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 81 · function

```
float FScalableFloat::GetValueChecked() const
```

AST · строки 81–85

```
83 Вызывает check(IsStatic())
84 Возвращает Value
```

<a id="sym-618146"></a>

## FScalableFloat::ToSimpleString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 88 · prototype

```
UE_API FString FScalableFloat::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615120)

Комментарий исходника

```
Outputs human readable string
```

<a id="sym-618147"></a>

## FScalableFloat::IsValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 91 · prototype

```
UE_API bool FScalableFloat::IsValid() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615121)

Комментарий исходника

```
Error checking: Returns false if this has an invalid curve reference but will not print warnings
```

<a id="sym-618148"></a>

## FScalableFloat::IsValidWithWarnings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 95 · prototype

```
UE_API bool FScalableFloat::IsValidWithWarnings(const FString & ContextString) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615122)

Комментарий исходника

```
Error checking: Checks if float is valid and prints detailed warnings if not valid
```

<a id="sym-618149"></a>

## FScalableFloat::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 99 · prototype

```
UE_API EDataValidationResult FScalableFloat::IsDataValid(class FDataValidationContext & Context,const FString & PathName) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615112)

Комментарий исходника

```
Error checking must be performed by the owning class, then call this to get specific errors
```

<a id="sym-618150"></a>

## FScalableFloat::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 103 · prototype

```
UE_API bool FScalableFloat::operator ==(const FScalableFloat & Other) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615125)

Комментарий исходника

```
Equality/Inequality operators
```

<a id="sym-618151"></a>

## FScalableFloat::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 104 · prototype

```
UE_API bool FScalableFloat::operator !=(const FScalableFloat & Other) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615126)

<a id="sym-618152"></a>

## FScalableFloat::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 107 · prototype

```
UE_API FScalableFloat & FScalableFloat::operator =(const FScalableFloat & Src)
```

[Разбор связанной реализации](symbols-0616.md#sym-615127)

Комментарий исходника

```
copy operator to prevent duplicate handles
```

<a id="sym-618153"></a>

## FScalableFloat::SerializeFromMismatchedTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 110 · prototype

```
UE_API bool FScalableFloat::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0616.md#sym-615123)

Комментарий исходника

```
Used to upgrade a float or int8/int16/int32 property into an FScalableFloat
```

<a id="sym-618154"></a>

## FScalableFloat::PostSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 111 · prototype

```
UE_API void FScalableFloat::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0616.md#sym-615124)

<a id="sym-618155"></a>

## FScalableFloat::ClearCachedCurve

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ScalableFloat.h, строка 118 · function

```
void FScalableFloat::ClearCachedCurve() const
```

AST · строки 118–122

```
120 Записывает в LocalCachedCurveID значение INDEX_NONE
121 Записывает в CachedCurve значение nullptr
```

<a id="sym-618156"></a>

## FMovieSceneGameplayCueKey::FMovieSceneGameplayCueKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 23 · function

```
FMovieSceneGameplayCueKey::FMovieSceneGameplayCueKey()
```

AST · строки 23–31

```
24 Инициализирует — : Location(ForceInitToZero) , Normal(ForceInitToZero) , NormalizedMagnitude(0.0f) , PhysicalMaterial(nullptr) , GameplayEffectLevel(1) , AbilityLevel(1) , bAttachToBinding(true)
31 Пустое тело функции.
```

<a id="sym-618157"></a>

## FMovieSceneGameplayCueChannel::GetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 88 · function

```
TMovieSceneChannelData<FMovieSceneGameplayCueKey> FMovieSceneGameplayCueChannel::GetData()
```

AST · строки 88–91

```
90 Возвращает TMovieSceneChannelData<FMovieSceneGameplayCueKey>(&KeyTimes, &KeyValues, this, &KeyHandles)
```

<a id="sym-618158"></a>

## FMovieSceneGameplayCueChannel::GetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 98 · function

```
TMovieSceneChannelData<const FMovieSceneGameplayCueKey> FMovieSceneGameplayCueChannel::GetData() const
```

AST · строки 98–101

```
100 Возвращает TMovieSceneChannelData<const FMovieSceneGameplayCueKey>(&KeyTimes, &KeyValues)
```

<a id="sym-618159"></a>

## FMovieSceneGameplayCueChannel::GetKeys

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 106 · prototype

```
void FMovieSceneGameplayCueChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-0616.md#sym-615139)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-618160"></a>

## FMovieSceneGameplayCueChannel::GetKeyTimes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 107 · prototype

```
void FMovieSceneGameplayCueChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-0616.md#sym-615140)

<a id="sym-618161"></a>

## FMovieSceneGameplayCueChannel::SetKeyTimes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 108 · prototype

```
void FMovieSceneGameplayCueChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-0616.md#sym-615141)

<a id="sym-618162"></a>

## FMovieSceneGameplayCueChannel::DuplicateKeys

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 109 · prototype

```
void FMovieSceneGameplayCueChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-0616.md#sym-615142)

<a id="sym-618163"></a>

## FMovieSceneGameplayCueChannel::DeleteKeys

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 110 · prototype

```
void FMovieSceneGameplayCueChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-0616.md#sym-615143)

<a id="sym-618164"></a>

## FMovieSceneGameplayCueChannel::DeleteKeysFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 111 · prototype

```
void FMovieSceneGameplayCueChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-0616.md#sym-615144)

<a id="sym-618165"></a>

## FMovieSceneGameplayCueChannel::RemapTimes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 112 · prototype

```
void FMovieSceneGameplayCueChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-0616.md#sym-615145)

<a id="sym-618166"></a>

## FMovieSceneGameplayCueChannel::ComputeEffectiveRange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 113 · prototype

```
TRange<FFrameNumber> FMovieSceneGameplayCueChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615146)

<a id="sym-618167"></a>

## FMovieSceneGameplayCueChannel::GetNumKeys

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 114 · prototype

```
int32 FMovieSceneGameplayCueChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615147)

<a id="sym-618168"></a>

## FMovieSceneGameplayCueChannel::Reset

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 115 · prototype

```
void FMovieSceneGameplayCueChannel::Reset()
```

[Разбор связанной реализации](symbols-0616.md#sym-615148)

<a id="sym-618169"></a>

## FMovieSceneGameplayCueChannel::Offset

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 116 · prototype

```
void FMovieSceneGameplayCueChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-0616.md#sym-615149)

<a id="sym-618170"></a>

## EvaluateChannel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 137 · function

```
bool EvaluateChannel(const FMovieSceneGameplayCueChannel * InChannel,FFrameTime InTime,FMovieSceneGameplayCueKey & OutValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 137–140

```
139 Возвращает false
```

<a id="sym-618171"></a>

## MovieSceneClipboard::GetKeyTypeName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 145 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 145–148

```
147 Возвращает "FMovieSceneGameplayCueKey"
```

<a id="sym-618172"></a>

## UMovieSceneGameplayCueTriggerSection::UMovieSceneGameplayCueTriggerSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 163 · prototype

```
UMovieSceneGameplayCueTriggerSection::UMovieSceneGameplayCueTriggerSection(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615150)

<a id="sym-618173"></a>

## UMovieSceneGameplayCueTriggerSection::CacheChannelProxy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 167 · prototype

```
EMovieSceneChannelProxyType UMovieSceneGameplayCueTriggerSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-0616.md#sym-615151)

<a id="sym-618174"></a>

## UMovieSceneGameplayCueTriggerSection::Trigger

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 168 · prototype

```
void UMovieSceneGameplayCueTriggerSection::Trigger(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615152)

<a id="sym-618175"></a>

## UMovieSceneGameplayCueTriggerSection::GetTriggerTimes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 169 · function

```
TArrayView<const FFrameNumber> UMovieSceneGameplayCueTriggerSection::GetTriggerTimes() const
```

AST · строки 169–169

```
169 Возвращает Channel.GetData().GetTimes()
```

<a id="sym-618176"></a>

## UMovieSceneGameplayCueSection::UMovieSceneGameplayCueSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 187 · prototype

```
UMovieSceneGameplayCueSection::UMovieSceneGameplayCueSection(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615153)

<a id="sym-618177"></a>

## UMovieSceneGameplayCueSection::Begin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 191 · prototype

```
void UMovieSceneGameplayCueSection::Begin(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615154)

<a id="sym-618178"></a>

## UMovieSceneGameplayCueSection::Update

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 192 · prototype

```
void UMovieSceneGameplayCueSection::Update(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615155)

<a id="sym-618179"></a>

## UMovieSceneGameplayCueSection::End

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueSections.h, строка 193 · prototype

```
void UMovieSceneGameplayCueSection::End(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615156)

<a id="sym-618180"></a>

## DECLARE_DYNAMIC_DELEGATE_FourParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueTrack.h, строка 14 · prototype

```
DECLARE_DYNAMIC_DELEGATE_FourParams(FMovieSceneGameplayCueEvent,AActor *,Target,FGameplayTag,GameplayTag,const FGameplayCueParameters &,Parameters,EGameplayCueEvent::Type,Event)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FMovieSceneGameplayCueEvent,AActor *,Target,FGameplayTag,GameplayTag,const FGameplayCueParameters &,Parameters,EGameplayCueEvent::Type,Event). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:79  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-618181"></a>

## UMovieSceneGameplayCueTrack::UMovieSceneGameplayCueTrack

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueTrack.h, строка 28 · function

```
UMovieSceneGameplayCueTrack::UMovieSceneGameplayCueTrack()
```

AST · строки 28–33

```
30 Ветка препроцессора — #if WITH_EDITORONLY_DATA
31   Записывает в TrackTint значение FColor(0, 96, 128, 150)
```

<a id="sym-618182"></a>

## UMovieSceneGameplayCueTrack::SetSequencerTrackHandler

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueTrack.h, строка 39 · prototype

```
void UMovieSceneGameplayCueTrack::SetSequencerTrackHandler(FMovieSceneGameplayCueEvent InGameplayCueTrackHandler)
```

[Разбор связанной реализации](symbols-0616.md#sym-615157)

Комментарий исходника

```
Override the default function for invoking Gameplay Cues from sequencer tracks
```

<a id="sym-618183"></a>

## UMovieSceneGameplayCueTrack::AddSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueTrack.h, строка 45 · prototype

```
void UMovieSceneGameplayCueTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0616.md#sym-615158)

<a id="sym-618184"></a>

## UMovieSceneGameplayCueTrack::SupportsType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueTrack.h, строка 46 · prototype

```
bool UMovieSceneGameplayCueTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615159)

<a id="sym-618185"></a>

## UMovieSceneGameplayCueTrack::CreateNewSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueTrack.h, строка 47 · prototype

```
UMovieSceneSection * UMovieSceneGameplayCueTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0616.md#sym-615160)

<a id="sym-618186"></a>

## UMovieSceneGameplayCueTrack::GetAllSections

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueTrack.h, строка 48 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneGameplayCueTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615161)

<a id="sym-618187"></a>

## UMovieSceneGameplayCueTrack::HasSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueTrack.h, строка 49 · prototype

```
bool UMovieSceneGameplayCueTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615162)

<a id="sym-618188"></a>

## UMovieSceneGameplayCueTrack::IsEmpty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueTrack.h, строка 50 · prototype

```
bool UMovieSceneGameplayCueTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615163)

<a id="sym-618189"></a>

## UMovieSceneGameplayCueTrack::RemoveAllAnimationData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueTrack.h, строка 51 · prototype

```
void UMovieSceneGameplayCueTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0616.md#sym-615164)

<a id="sym-618190"></a>

## UMovieSceneGameplayCueTrack::RemoveSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueTrack.h, строка 52 · prototype

```
void UMovieSceneGameplayCueTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0616.md#sym-615165)

<a id="sym-618191"></a>

## UMovieSceneGameplayCueTrack::RemoveSectionAt

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueTrack.h, строка 53 · prototype

```
void UMovieSceneGameplayCueTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0616.md#sym-615166)

<a id="sym-618192"></a>

## UMovieSceneGameplayCueTrack::SupportsMultipleRows

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueTrack.h, строка 54 · function

```
bool UMovieSceneGameplayCueTrack::SupportsMultipleRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-618193"></a>

## UMovieSceneGameplayCueTrack::GetDefaultDisplayName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Sequencer/MovieSceneGameplayCueTrack.h, строка 57 · prototype

```
FText UMovieSceneGameplayCueTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615167)

<a id="sym-618194"></a>

## InitGameplayAbilityTargetDataHandleNetSerializerTypeCache

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayAbilityTargetDataHandleNetSerializer.h, строка 15 · prototype

```
void InitGameplayAbilityTargetDataHandleNetSerializerTypeCache()
```

[Разбор связанной реализации](symbols-0616.md#sym-615238)

<a id="sym-618195"></a>

## InitGameplayEffectContextHandleNetSerializerTypeCache

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayEffectContextHandleNetSerializer.h, строка 14 · prototype

```
void InitGameplayEffectContextHandleNetSerializerTypeCache()
```

[Разбор связанной реализации](symbols-0616.md#sym-615286)

<a id="sym-618196"></a>

## UE::Net::GetGameplayEffectContextNetSerializerSafeQuantizedSize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayEffectContextNetSerializer.h, строка 18 · function

```
SIZE_T UE::Net::GetGameplayEffectContextNetSerializerSafeQuantizedSize()
```

AST · строки 18–18

```
18 Возвращает 528
```

<a id="sym-618197"></a>

## FNetGameplayTagCountContainerStateForNetSerialize::CopyFromTagCountContainer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 19 · function

```
void FNetGameplayTagCountContainerStateForNetSerialize::CopyFromTagCountContainer(const FGameplayTagCountContainer & Container)
```

AST · строки 19–31

```
21 Перебор — for (auto Item : Container.Items)
23   Если (Item.ReplicationState == EGameplayTagReplicationState::None)
25     Переходит к следующей итерации — continue;
28   Вызывает TagStates.Push(FGameplayTagCountItem(Item.Tag, Item.ReplicationState == EGameplayTagReplicationState::TagOnly ? 1 : Item.Count, Item .ReplicationState))
```

<a id="sym-618198"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 61 · prototype

```
void UE::Net::FGameplayTagCountContainerNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-0619.md#sym-618214)

<a id="sym-618199"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 62 · prototype

```
void UE::Net::FGameplayTagCountContainerNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-0619.md#sym-618215)

<a id="sym-618200"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::SerializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 64 · prototype

```
void UE::Net::FGameplayTagCountContainerNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-0619.md#sym-618216)

<a id="sym-618201"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::DeserializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 65 · prototype

```
void UE::Net::FGameplayTagCountContainerNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-0619.md#sym-618217)

<a id="sym-618202"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 67 · prototype

```
void UE::Net::FGameplayTagCountContainerNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0619.md#sym-618218)

<a id="sym-618203"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 68 · prototype

```
void UE::Net::FGameplayTagCountContainerNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0619.md#sym-618219)

<a id="sym-618204"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 70 · prototype

```
bool UE::Net::FGameplayTagCountContainerNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-0619.md#sym-618220)

<a id="sym-618205"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 71 · prototype

```
bool UE::Net::FGameplayTagCountContainerNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-0619.md#sym-618224)

<a id="sym-618206"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::CloneDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 73 · prototype

```
void UE::Net::FGameplayTagCountContainerNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0619.md#sym-618221)

<a id="sym-618207"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::FreeDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 74 · prototype

```
void UE::Net::FGameplayTagCountContainerNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0619.md#sym-618222)

<a id="sym-618208"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::CollectNetReferences

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 76 · prototype

```
void UE::Net::FGameplayTagCountContainerNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-0619.md#sym-618223)

<a id="sym-618209"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 81 · prototype

```
UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0619.md#sym-618226)

<a id="sym-618210"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 82 · prototype

```
UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0619.md#sym-618227)

<a id="sym-618211"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 85 · prototype

```
void UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0619.md#sym-618228)

<a id="sym-618212"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 86 · prototype

```
void UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0619.md#sym-618229)

<a id="sym-618213"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 94 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FGameplayTagCountContainerNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-618214"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 101 · function

```
void UE::Net::FGameplayTagCountContainerNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 101–106

```
103 Объявляет — FNetSerializeArgs TempArgs = Args;
104 Записывает в TempArgs.NetSerializerConfig значение &StructNetSerializerConfig
105 Вызывает StructNetSerializer->Serialize(Context, TempArgs)
```

<a id="sym-618215"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 108 · function

```
void UE::Net::FGameplayTagCountContainerNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 108–113

```
110 Объявляет — FNetDeserializeArgs TempArgs = Args;
111 Записывает в TempArgs.NetSerializerConfig значение &StructNetSerializerConfig
112 Вызывает StructNetSerializer->Deserialize(Context, TempArgs)
```

<a id="sym-618216"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::SerializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 115 · function

```
void UE::Net::FGameplayTagCountContainerNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 115–120

```
117 Объявляет — FNetSerializeDeltaArgs TempArgs = Args;
118 Записывает в TempArgs.NetSerializerConfig значение &StructNetSerializerConfig
119 Вызывает StructNetSerializer->SerializeDelta(Context, TempArgs)
```

<a id="sym-618217"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::DeserializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 122 · function

```
void UE::Net::FGameplayTagCountContainerNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 122–127

```
124 Объявляет — FNetDeserializeDeltaArgs TempArgs = Args;
125 Записывает в TempArgs.NetSerializerConfig значение &StructNetSerializerConfig
126 Вызывает StructNetSerializer->DeserializeDelta(Context, TempArgs)
```

<a id="sym-618218"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 129 · function

```
void UE::Net::FGameplayTagCountContainerNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 129–146

```
132 Если (!CVarReplicateTagCountContainerWithIris.GetValueOnAnyThread())
134   Завершает вызов без значения
137 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
139 Объявляет — FNetGameplayTagCountContainerStateForNetSerialize SourceCopy;
140 Вызывает SourceCopy.CopyFromTagCountContainer(Source)
142 Объявляет — FNetQuantizeArgs TempArgs = Args;
143 Записывает в TempArgs.Source значение NetSerializerValuePointer(&SourceCopy)
144 Записывает в TempArgs.NetSerializerConfig значение &StructNetSerializerConfig
145 Вызывает StructNetSerializer->Quantize(Context, TempArgs)
```

<a id="sym-618219"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 148 · function

```
void UE::Net::FGameplayTagCountContainerNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 148–169

```
151 Если (!CVarReplicateTagCountContainerWithIris.GetValueOnAnyThread())
153   Завершает вызов без значения
156 Объявляет — SourceType& TargetValue = *reinterpret_cast<SourceType*>(Args.Target);
158 Объявляет — FNetGameplayTagCountContainerStateForNetSerialize SourceCopy;
160 Объявляет — FNetDequantizeArgs TempArgs = Args;
161 Записывает в TempArgs.Target значение NetSerializerValuePointer(&SourceCopy)
162 Записывает в TempArgs.NetSerializerConfig значение &StructNetSerializerConfig
163 Вызывает StructNetSerializer->Dequantize(Context, TempArgs)
165 Цикл — for (int32 Idx = 0; Idx < SourceCopy.TagStates.Num(); Idx++)
167   Вызывает TargetValue.SetTagCount(SourceCopy.TagStates[Idx].Tag, SourceCopy.TagStates[Idx].Count)
```

<a id="sym-618220"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 171 · function

```
bool UE::Net::FGameplayTagCountContainerNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 171–191

```
173 Если (!CVarReplicateTagCountContainerWithIris.GetValueOnAnyThread())
175   Возвращает true
178 Если (Args.bStateIsQuantized)
180   Объявляет — FNetIsEqualArgs TempArgs = Args;
181   Записывает в TempArgs.NetSerializerConfig значение &StructNetSerializerConfig
182   Возвращает StructNetSerializer->IsEqual(Context, TempArgs)
184 Иначе
186   Объявляет — const SourceType& Source0 = *reinterpret_cast<const SourceType*>(Args.Source0);
187   Объявляет — const SourceType& Source1 = *reinterpret_cast<const SourceType*>(Args.Source1);
189   Возвращает Source0 == Source1
```

<a id="sym-618221"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::CloneDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 193 · function

```
void UE::Net::FGameplayTagCountContainerNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 193–198

```
195 Объявляет — FNetCloneDynamicStateArgs TempArgs = Args;
196 Записывает в TempArgs.NetSerializerConfig значение &StructNetSerializerConfig
197 Вызывает StructNetSerializer->CloneDynamicState(Context, TempArgs)
```

<a id="sym-618222"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::FreeDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 200 · function

```
void UE::Net::FGameplayTagCountContainerNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 200–205

```
202 Объявляет — FNetFreeDynamicStateArgs TempArgs = Args;
203 Записывает в TempArgs.NetSerializerConfig значение &StructNetSerializerConfig
204 Вызывает StructNetSerializer->FreeDynamicState(Context, TempArgs)
```

<a id="sym-618223"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::CollectNetReferences

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 207 · function

```
void UE::Net::FGameplayTagCountContainerNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 207–209

```
208 Пустое тело функции.
```

<a id="sym-618224"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 211 · function

```
bool UE::Net::FGameplayTagCountContainerNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 211–221

```
213 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
214 Объявляет — FNetGameplayTagCountContainerStateForNetSerialize SourceCopy;
215 Вызывает SourceCopy.CopyFromTagCountContainer(SourceValue)
217 Объявляет — FNetValidateArgs ValidateArgs = Args;
218 Записывает в ValidateArgs.NetSerializerConfig значение &StructNetSerializerConfig
219 Записывает в ValidateArgs.Source значение NetSerializerValuePointer(&SourceCopy)
220 Возвращает StructNetSerializer->Validate(Context, ValidateArgs)
```

<a id="sym-618225"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 224 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayTagCountContainer,FGameplayTagCountContainerNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-618226"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 226 · function

```
UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates()
```

Границы Ctags · строки 226–229

```
228 Пустое тело функции.
```

<a id="sym-618227"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 231 · function

```
UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayTagCountContainer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 231–234

```
233 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayTagCountContainer)
```

<a id="sym-618228"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 236 · function

```
void UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayTagCountContainer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 236–239

```
238 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayTagCountContainer)
```

<a id="sym-618229"></a>

## UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.cpp, строка 241 · function

```
void UE::Net::FGameplayTagCountContainerNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

Границы Ctags · строки 241–254

```
243 Объявляет — const UStruct* TagCountMapStruct = FNetGameplayTagCountContainerStateForNetSerialize::StaticStruct();
244 Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
245 Записывает в StructNetSerializerConfig.StateDescriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(TagCountMapStruct, Params)
247 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfig.StateDescriptor.GetReference();
250 Если ((sizeof(QuantizedType) < Descriptor->InternalSize) || (alignof(QuantizedType) < Descriptor->InternalAlignment))
252   Вызывает LowLevelFatalError(TEXT("FGameplayTagCountContainerNetSerializer::FQuantizedType has size %u and alignment %u but requires size %u and alignment %u."), uint32(sizeof(FQuantizedType)), uint32(alignof(FQuantizedType)), Descriptor->InternalSize, Descriptor->InternalAlignment)
```

<a id="sym-618230"></a>

## FNetGameplayTagCountContainerStateForNetSerialize::CopyFromTagCountContainer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.h, строка 30 · prototype

```
void FNetGameplayTagCountContainerStateForNetSerialize::CopyFromTagCountContainer(const FGameplayTagCountContainer & Container)
```

[Разбор связанной реализации](symbols-0619.md#sym-618197)

<a id="sym-618231"></a>

## FNetGameplayTagCountContainerStateForNetSerialize::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/GameplayTagCountContainerNetSerializer.h, строка 32 · function

```
bool FNetGameplayTagCountContainerStateForNetSerialize::operator ==(const FNetGameplayTagCountContainerStateForNetSerialize & Other) const
```

Результат определяет оператор == для левого операнда TagStates и правого операнда Other.TagStates.

AST · строки 32–35

```
34 Возвращает TagStates == Other.TagStates
```

<a id="sym-618232"></a>

## UE::Net::CreateAndRegisterMinimalGameplayCueReplicationProxyReplicationFragment

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.h, строка 13 · prototype

```
FReplicationFragment * UE::Net::CreateAndRegisterMinimalGameplayCueReplicationProxyReplicationFragment(UObject * Owner,const FReplicationStateDescriptor * Descriptor,FFragmentRegistrationContext & Context)
```

[Разбор связанной реализации](symbols-0616.md#sym-615377)

<a id="sym-618233"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::FMinimalGameplayCueReplicationProxyReplicationFragment

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.h, строка 24 · prototype

```
UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::FMinimalGameplayCueReplicationProxyReplicationFragment(EReplicationFragmentTraits InTraits,UObject * InOwner,const FReplicationStateDescriptor * InDescriptor)
```

[Разбор связанной реализации](symbols-0616.md#sym-615378)

<a id="sym-618234"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::Register

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.h, строка 26 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::Register(FFragmentRegistrationContext & Context)
```

[Разбор связанной реализации](symbols-0616.md#sym-615379)

<a id="sym-618235"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::ApplyReplicatedState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.h, строка 29 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::ApplyReplicatedState(FReplicationStateApplyContext & Context) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615380)

<a id="sym-618236"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::PollReplicatedState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.h, строка 30 · prototype

```
bool UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::PollReplicatedState(EReplicationFragmentPollFlags PollOption)
```

[Разбор связанной реализации](symbols-0616.md#sym-615381)

<a id="sym-618237"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::CallRepNotifies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.h, строка 31 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::CallRepNotifies(FReplicationStateApplyContext & Context)
```

[Разбор связанной реализации](symbols-0616.md#sym-615383)

<a id="sym-618238"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::CollectOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.h, строка 32 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::CollectOwner(FReplicationStateOwnerCollector * Owners) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615382)

<a id="sym-618239"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::MimicMinimalGameplayCueReplicationProxyReceiveLogic

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.h, строка 35 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::MimicMinimalGameplayCueReplicationProxyReceiveLogic(FReplicationStateApplyContext & Context) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615384)

<a id="sym-618240"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::CallRepNotify

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.h, строка 36 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::CallRepNotify(FReplicationStateApplyContext & Context)
```

[Разбор связанной реализации](symbols-0616.md#sym-615385)

<a id="sym-618241"></a>

## ITickableAttributeSetInterface::Tick

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/TickableAttributeSetInterface.h, строка 27 · prototype

```
void ITickableAttributeSetInterface::Tick(float DeltaTime)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-618242"></a>

## ITickableAttributeSetInterface::ShouldTick

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/TickableAttributeSetInterface.h, строка 34 · prototype

```
bool ITickableAttributeSetInterface::ShouldTick() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-618243"></a>

## UAssetDefinition_GameplayAbilitiesBlueprint::OpenAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AssetDefinition_GameplayAbilitiesBlueprint.cpp, строка 11 · function

```
EAssetCommandResult UAssetDefinition_GameplayAbilitiesBlueprint::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 11–46

```
13 Объявляет — const EToolkitMode::Type Mode = OpenArgs.ToolkitHost.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
15 Объявляет — const TArray<UObject*>& Objects = OpenArgs.LoadObjects<UObject>();
16 Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
18   Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(*ObjIt);
19   Если (Blueprint)
21     Объявляет — bool bLetOpen = true;
22     Если (!Blueprint->ParentClass)
24       Записывает в bLetOpen значение EAppReturnType::Yes == FMessageDialog::Open( EAppMsgType::YesNo, LOCTEXT("FailedToLoadAbilityBlueprintWithContinue", "Gameplay Ability Blueprint could not be loaded because it derives from an invalid class.  Check to make sure the parent class for this blueprint hasn't been removed! Do you want to continue (it can crash the editor)?") )
30     Если (bLetOpen)
32       Объявляет — const TSharedRef<FGameplayAbilitiesEditor> NewEditor(new FGameplayAbilitiesEditor());
34       Объявляет — TArray<UBlueprint*> Blueprints;
35       Вызывает Blueprints.Add(Blueprint)
37       Вызывает NewEditor->InitGameplayAbilitiesEditor(Mode, OpenArgs.ToolkitHost, Blueprints, ShouldUseDataOnlyEditor(Blueprint))
40   Иначе
42     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("FailedToLoadAbilityBlueprint", "Gameplay Ability Blueprint could not be loaded because it derives from an invalid class.  Check to make sure the parent class for this blueprint hasn't been removed!"))
45 Возвращает EAssetCommandResult::Handled
```

<a id="sym-618244"></a>

## UAssetDefinition_GameplayAbilitiesBlueprint::GetFactoryForBlueprintType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AssetDefinition_GameplayAbilitiesBlueprint.cpp, строка 48 · function

```
UFactory * UAssetDefinition_GameplayAbilitiesBlueprint::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

AST · строки 48–53

```
50 Объявляет — UGameplayAbilitiesBlueprintFactory* GameplayAbilitiesBlueprintFactory = NewObject<UGameplayAbilitiesBlueprintFactory>();
51 Записывает в GameplayAbilitiesBlueprintFactory->ParentClass значение TSubclassOf<UGameplayAbility>(*InBlueprint->GeneratedClass)
52 Возвращает GameplayAbilitiesBlueprintFactory
```

<a id="sym-618245"></a>

## UAssetDefinition_GameplayAbilitiesBlueprint::ShouldUseDataOnlyEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AssetDefinition_GameplayAbilitiesBlueprint.cpp, строка 55 · function

```
bool UAssetDefinition_GameplayAbilitiesBlueprint::ShouldUseDataOnlyEditor(const UBlueprint * Blueprint) const
```

AST · строки 55–62

```
57 Возвращает FBlueprintEditorUtils::IsDataOnlyBlueprint(Blueprint) && !FBlueprintEditorUtils::IsLevelScriptBlueprint(Blueprint) && !FBlueprintEditorUtils::IsInterfaceBlueprint(Blueprint) && !Blueprint->bForceFullEditor && !Blueprint->bIsNewlyCreated
```

<a id="sym-618246"></a>

## UAssetDefinition_GameplayAbilitiesBlueprint::GetAssetDisplayName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AssetDefinition_GameplayAbilitiesBlueprint.h, строка 14 · function

```
FText UAssetDefinition_GameplayAbilitiesBlueprint::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_GameplayAbilitiesBlueprint", "Gameplay Ability Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_GameplayAbilitiesBlueprint", "Gameplay Ability Blueprint")
```

<a id="sym-618247"></a>

## UAssetDefinition_GameplayAbilitiesBlueprint::GetAssetColor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AssetDefinition_GameplayAbilitiesBlueprint.h, строка 15 · function

```
FLinearColor UAssetDefinition_GameplayAbilitiesBlueprint::GetAssetColor() const
```

Возвращает результат FColor с аргументами 0, 96, 128. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(0, 96, 128)
```

<a id="sym-618248"></a>

## UAssetDefinition_GameplayAbilitiesBlueprint::GetAssetClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AssetDefinition_GameplayAbilitiesBlueprint.h, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_GameplayAbilitiesBlueprint::GetAssetClass() const
```

Возвращает результат UGameplayAbilityBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает UGameplayAbilityBlueprint::StaticClass()
```

<a id="sym-618249"></a>

## UAssetDefinition_GameplayAbilitiesBlueprint::GetAssetCategories

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AssetDefinition_GameplayAbilitiesBlueprint.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_GameplayAbilitiesBlueprint::GetAssetCategories() const
```

AST · строки 17–25

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Gameplay, NSLOCTEXT("AssetDefinition", "AssetDefinition_GameplayAbilitiesBlueprintSubMenu", "Other"), ECategoryMenuType::Section) };
24 Возвращает Categories
```

<a id="sym-618250"></a>

## UAssetDefinition_GameplayAbilitiesBlueprint::OpenAssets

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AssetDefinition_GameplayAbilitiesBlueprint.h, строка 26 · prototype

```
EAssetCommandResult UAssetDefinition_GameplayAbilitiesBlueprint::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618243)

<a id="sym-618251"></a>

## UAssetDefinition_GameplayAbilitiesBlueprint::GetFactoryForBlueprintType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AssetDefinition_GameplayAbilitiesBlueprint.h, строка 27 · prototype

```
UFactory * UAssetDefinition_GameplayAbilitiesBlueprint::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618244)

<a id="sym-618252"></a>

## UAssetDefinition_GameplayAbilitiesBlueprint::ShouldUseDataOnlyEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AssetDefinition_GameplayAbilitiesBlueprint.h, строка 32 · prototype

```
bool UAssetDefinition_GameplayAbilitiesBlueprint::ShouldUseDataOnlyEditor(const UBlueprint * Blueprint) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618245)

Комментарий исходника

```
Returns true if the blueprint is data only
```

<a id="sym-618253"></a>

## FAttributeBasedFloatDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeBasedFloatDetails.cpp, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> FAttributeBasedFloatDetails::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShareable(new FAttributeBasedFloatDetails())
```

<a id="sym-618254"></a>

## FAttributeBasedFloatDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeBasedFloatDetails.cpp, строка 18 · function

```
void FAttributeBasedFloatDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 18–25

```
20 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-618255"></a>

## FAttributeBasedFloatDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeBasedFloatDetails.cpp, строка 27 · function

```
void FAttributeBasedFloatDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 27–50

```
29 Объявляет — uint32 NumChildrenProps = 0;
30 Вызывает StructPropertyHandle->GetNumChildren(NumChildrenProps)
32 Записывает в AttributeCalculationTypePropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAttributeBasedFloat, AttributeCalculationType))
33 Объявляет — const TSharedPtr<IPropertyHandle> FinalChannelHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAttributeBasedFloat, FinalChannel));
35 Если (ensure(FinalChannelHandle.IsValid()) && ensure(FinalChannelHandle->IsValidHandle()) && ensure(AttributeCalculationTypePropertyHandle.IsValid()) && ensure(AttributeCalculationTypePropertyHandle->IsValidHandle()))
37   Цикл — for (uint32 ChildIdx = 0; ChildIdx < NumChildrenProps; ++ChildIdx)
39     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIdx);
40     Если (ChildHandle.IsValid() && ChildHandle->IsValidHandle())
42       Объявляет — IDetailPropertyRow& NewPropRow = StructBuilder.AddProperty(ChildHandle.ToSharedRef());
43       Если (ChildHandle->GetProperty() == FinalChannelHandle->GetProperty())
45         Вызывает NewPropRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FAttributeBasedFloatDetails::GetFinalChannelVisibility)))
```

<a id="sym-618256"></a>

## FAttributeBasedFloatDetails::GetFinalChannelVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeBasedFloatDetails.cpp, строка 52 · function

```
EVisibility FAttributeBasedFloatDetails::GetFinalChannelVisibility() const
```

AST · строки 52–66

```
54 Объявляет — bool bVisible = false;
56 Если (AttributeCalculationTypePropertyHandle.IsValid() && AttributeCalculationTypePropertyHandle->IsValidHandle())
58   Объявляет — uint8 EnumVal = 0;
59   Если (AttributeCalculationTypePropertyHandle->GetValue(EnumVal) == FPropertyAccess::Success)
61     Записывает в bVisible значение (EnumVal == static_cast<uint8>(EAttributeBasedFloatCalculationType::AttributeMagnitudeEvaluatedUpToChannel))
65 Возвращает bVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-618257"></a>

## FAttributeBasedFloatDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeBasedFloatDetails.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAttributeBasedFloatDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0619.md#sym-618253)

<a id="sym-618258"></a>

## FAttributeBasedFloatDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeBasedFloatDetails.h, строка 20 · prototype

```
void FAttributeBasedFloatDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0619.md#sym-618254)

Комментарий исходника

```
Overridden to provide the property name or hide, if necessary
```

<a id="sym-618259"></a>

## FAttributeBasedFloatDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeBasedFloatDetails.h, строка 23 · prototype

```
void FAttributeBasedFloatDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0619.md#sym-618255)

Комментарий исходника

```
Overridden to allow for possibly being hidden
```

<a id="sym-618260"></a>

## FAttributeBasedFloatDetails::GetFinalChannelVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeBasedFloatDetails.h, строка 28 · prototype

```
EVisibility FAttributeBasedFloatDetails::GetFinalChannelVisibility() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618256)

Комментарий исходника

```
Called via delegate to determine visibility of the final channel property
```

<a id="sym-618261"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(LogAttributeDetails)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-618262"></a>

## FAttributePropertyDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 29 · function

```
TSharedRef<IPropertyTypeCustomization> FAttributePropertyDetails::MakeInstance()
```

AST · строки 29–32

```
31 Возвращает MakeShareable(new FAttributePropertyDetails())
```

<a id="sym-618263"></a>

## FAttributePropertyDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 34 · function

```
void FAttributePropertyDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 34–82

```
36 Записывает в MyProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayAttribute,Attribute))
37 Записывает в OwnerProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayAttribute,AttributeOwner))
38 Записывает в NameProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayAttribute,AttributeName))
40 Вызывает PropertyOptions.Empty()
41 Вызывает PropertyOptions.Add(MakeShareable(new FString("None")))
43 Объявляет — const FString& FilterMetaStr = StructPropertyHandle->GetProperty()->GetMetaData(TEXT("FilterMetaTag"));
45 Объявляет — TArray<FProperty*> PropertiesToAdd;
46 Вызывает FGameplayAttribute::GetAllAttributeProperties(PropertiesToAdd, FilterMetaStr)
48 Перебор — for ( auto* Property : PropertiesToAdd )
50   Вызывает PropertyOptions.Add(MakeShareable(new FString(FString::Printf(TEXT("%s.%s"), *Property->GetOwnerVariant().GetName(), *Property->GetName()))))
53 Объявляет — FProperty* PropertyValue = nullptr;
54 Если (MyProperty.IsValid())
56   Объявляет — FProperty *ObjPtr = nullptr;
57   Вызывает MyProperty->GetValue(ObjPtr)
58   Записывает в PropertyValue значение ObjPtr
61 Операция — HeaderRow. NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(500) .MaxDesiredWidth(4096) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() //.FillWidth(1.0f) .HAlign(HAlign_Fill) .Padding(0.f, 0.f, 2.f, 0.f) [ SNew(SGameplayAttributeWidget) .OnAttributeChanged(this, &FAttributePropertyDetails::OnAttributeChanged) .DefaultProperty(PropertyValue) .FilterMetaData(FilterMetaStr) ] ]
```

<a id="sym-618264"></a>

## FAttributePropertyDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 84 · function

```
void FAttributePropertyDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 84–88

```
85 Пустое тело функции.
```

<a id="sym-618265"></a>

## FAttributePropertyDetails::GetPropertyType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 90 · function

```
TSharedPtr<FString> FAttributePropertyDetails::GetPropertyType() const
```

AST · строки 90–110

```
92 Если (MyProperty.IsValid())
94   Объявляет — FProperty *PropertyValue = nullptr;
95   Вызывает MyProperty->GetValue(PropertyValue)
96   Если (PropertyValue)
98     Объявляет — const FString FullString = PropertyValue->GetOwnerVariant().GetName() + TEXT(".") + PropertyValue->GetName();
99     Цикл — for (int32 i=0; i < PropertyOptions.Num(); ++i)
101       Если (PropertyOptions[i].IsValid() && PropertyOptions[i].Get()->Equals(FullString))
103         Возвращает PropertyOptions[i]
109 Возвращает PropertyOptions[0]
```

<a id="sym-618266"></a>

## FAttributePropertyDetails::OnChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 112 · function

```
void FAttributePropertyDetails::OnChangeProperty(TSharedPtr<FString> ItemSelected,ESelectInfo::Type SelectInfo)
```

AST · строки 112–137

```
114 Если (ItemSelected.IsValid() && MyProperty.IsValid())
116   Объявляет — FString FullString = *ItemSelected.Get();
117   Объявляет — FString ClassName;
118   Объявляет — FString PropertyName;
120   Вызывает FullString.Split( TEXT("."), &ClassName, &PropertyName)
122   Объявляет — UClass *FoundClass = UClass::TryFindTypeSlow<UClass>(ClassName);
123   Если (FoundClass)
125     Объявляет — FProperty *Property = FindFProperty<FProperty>(FoundClass, *PropertyName);
126     Если (Property)
128       Вызывает MyProperty->SetValue(Property)
130       Завершает вызов без значения
134   Объявляет — UObject* nullObj = nullptr;
135   Вызывает MyProperty->SetValue(nullObj)
```

<a id="sym-618267"></a>

## FAttributePropertyDetails::OnAttributeChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 139 · function

```
void FAttributePropertyDetails::OnAttributeChanged(FProperty * SelectedAttribute)
```

AST · строки 139–161

```
141 Если (MyProperty.IsValid())
143   Вызывает MyProperty->SetValue(SelectedAttribute)
146   Если (OwnerProperty.IsValid())
148     Вызывает OwnerProperty->SetValue(SelectedAttribute ? SelectedAttribute->GetOwnerStruct() : nullptr)
151   Если (NameProperty.IsValid())
153     Объявляет — FString AttributeName;
154     Если (SelectedAttribute)
156       Вызывает SelectedAttribute->GetName(AttributeName)
158     Вызывает NameProperty->SetValue(AttributeName)
```

<a id="sym-618268"></a>

## FAttributeDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 169 · function

```
TSharedRef<IDetailCustomization> FAttributeDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAttributeDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает MakeShareable(new FAttributeDetails)
```

<a id="sym-618269"></a>

## FAttributeDetails::CustomizeDetails

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 175 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FAttributeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 175–208

```
177 Записывает в MyProperty значение DetailLayout.GetProperty("PropertyReference", UAttributeSet::StaticClass())
179 Вызывает PropertyOptions.Empty()
180 Вызывает PropertyOptions.Add(MakeShareable(new FString("None")))
182 Цикл — for( TFieldIterator<FProperty> It(UAttributeSet::StaticClass(), EFieldIteratorFlags::ExcludeSuper) ; It ; ++It )
184   Объявляет — FProperty *Property = *It;
185   Вызывает PropertyOptions.Add(MakeShareable(new FString(Property->GetName())))
188 Объявляет — IDetailCategoryBuilder& Category = DetailLayout.EditCategory("Variable", LOCTEXT("VariableDetailsCategory", "Variable"));
189 Объявляет — const FSlateFontInfo DetailFontInfo = IDetailLayoutBuilder::GetDetailFont();
191 Операция — Category.AddCustomRow( LOCTEXT("ReplicationLabel", "Replication") ) //.Visibility(TAttribute<EVisibility>(this, &FBlueprintVarActionDetails::ReplicationVisibility)) .NameContent() [ SNew(STextBlock) .ToolTipText(LOCTEXT("PropertyType_Tooltip", "Which Property To Modify?")) .Text( LOCTEXT("PropertyModifierInfo", "Property") ) .Font( DetailFontInfo ) ] .ValueContent() [ SNew(STextComboBox) .OptionsSource( &PropertyOptions ) .InitiallySelectedItem(GetPropertyType()) .OnSelectionChanged( this, &FAttributeDetails::OnChangeProperty ) ]
```

<a id="sym-618270"></a>

## FAttributeDetails::GetPropertyType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 212 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<FString> FAttributeDetails::GetPropertyType() const
```

AST · строки 212–232

```
214 Если (!MyProperty.IsValid())
215   Возвращает PropertyOptions[0]
217 Объявляет — FProperty *PropertyValue = nullptr;
218 Вызывает MyProperty->GetValue(PropertyValue)
220 Если (PropertyValue != nullptr)
222   Цикл — for (int32 i=0; i < PropertyOptions.Num(); ++i)
224     Если (PropertyOptions[i].IsValid() && PropertyOptions[i].Get()->Equals(PropertyValue->GetName()))
226       Возвращает PropertyOptions[i]
231 Возвращает PropertyOptions[0]
```

<a id="sym-618271"></a>

## FAttributeDetails::OnChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 234 · function

```
void FAttributeDetails::OnChangeProperty(TSharedPtr<FString> ItemSelected,ESelectInfo::Type SelectInfo)
```

AST · строки 234–252

```
236 Если (!ItemSelected.IsValid())
238   Завершает вызов без значения
241 Объявляет — FString PropertyName = *ItemSelected.Get();
243 Цикл — for( TFieldIterator<FProperty> It(UAttributeSet::StaticClass(), EFieldIteratorFlags::ExcludeSuper) ; It ; ++It )
245   Объявляет — FProperty* Property = *It;
246   Если (PropertyName == Property->GetName())
248     Вызывает MyProperty->SetValue(Property)
249     Завершает вызов без значения
```

<a id="sym-618272"></a>

## FScalableFloatDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 260 · function

```
TSharedRef<IPropertyTypeCustomization> FScalableFloatDetails::MakeInstance()
```

AST · строки 260–263

```
262 Возвращает MakeShareable(new FScalableFloatDetails())
```

<a id="sym-618273"></a>

## FScalableFloatDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 266 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FScalableFloatDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 266–406

```
268 Записывает в bSourceRefreshQueued значение false
269 Записывает в PropertyUtilities значение StructCustomizationUtils.GetPropertyUtilities()
271 Записывает в ValueProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FScalableFloat,Value))
272 Записывает в CurveTableHandleProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FScalableFloat,Curve))
273 Записывает в RegistryTypeProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FScalableFloat, RegistryType))
275 Если (ValueProperty.IsValid() && CurveTableHandleProperty.IsValid() && RegistryTypeProperty.IsValid())
277   Записывает в RowNameProperty значение CurveTableHandleProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCurveTableRowHandle, RowName))
278   Записывает в CurveTableProperty значение CurveTableHandleProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCurveTableRowHandle, CurveTable))
280   Вызывает UpdatePreviewLevels()
282   Вызывает CurveTableProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FScalableFloatDetails::OnCurveSourceChanged))
283   Вызывает RegistryTypeProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FScalableFloatDetails::OnCurveSourceChanged))
284   Вызывает RowNameProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FScalableFloatDetails::OnRowNameChanged))
286   Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth( 600 ) .MaxDesiredWidth( 4096 ) [ SNew(SVerticalBox) .IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FScalableFloatDetails::IsEditable))) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.2f) .HAlign(HAlign_Fill) .Padding(1.f, 0.f, 2.f, 0.f) [ ValueProperty->CreatePropertyValueWidget() ] +SHorizontalBox::Slot() .FillWidth(0.40f) .HAlign(HAlign_Fill) .Padding(2.f, 0.f, 2.f, 0.f) [ CreateCurveTableWidget() ] +SHorizontalBox::Slot() .FillWidth(0.40f) .HAlign(HAlign_Fill) .Padding(2.f, 0.f, 0.f, 0.f) [ CreateRegistryTypeWidget() ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SHorizontalBox) .Visibility(this, &FScalableFloatDetails::GetAssetButtonVisiblity) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeUseSelectedButton(FSimpleDelegate::CreateSP(this, &FScalableFloatDetails::OnUseSelected)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeBrowseButton(FSimpleDelegate::CreateSP(this, &FScalableFloatDetails::OnBrowseTo)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeClearButton(FSimpleDelegate::CreateSP(this, &FScalableFloatDetails::OnClear)) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 3.f, 0.f, 0.f) [ SNew(SHorizontalBox) .Visibility(this, &FScalableFloatDetails::GetRowNameVisibility) +SHorizontalBox::Slot() .FillWidth(0.4f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ CreateRowNameWidget() ] +SHorizontalBox::Slot() .FillWidth(0.3f) .HAlign(HAlign_Fill) .Padding(2.f, 0.f, 2.f, 0.f) [ SNew(SVerticalBox) .Visibility(this, &FScalableFloatDetails::GetPreviewVisibility) +SVerticalBox::Slot() .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(this, &FScalableFloatDetails::GetRowValuePreviewLabel) ] +SVerticalBox::Slot() .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(this, &FScalableFloatDetails::GetRowValuePreviewText) ] ] +SHorizontalBox::Slot() .FillWidth(0.3f) .HAlign(HAlign_Fill) .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SSlider) .Visibility(this, &FScalableFloatDetails::GetPreviewVisibility) .ToolTipText(LOCTEXT("LevelPreviewToolTip", "Adjust the preview level.")) .Value(this, &FScalableFloatDetails::GetPreviewLevel) .OnValueChanged(this, &FScalableFloatDetails::SetPreviewLevel) ] ] ]
```

<a id="sym-618274"></a>

## FScalableFloatDetails::CreateCurveTableWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 408 · function

```
TSharedRef<SWidget> FScalableFloatDetails::CreateCurveTableWidget()
```

AST · строки 408–421

```
410 Возвращает SNew(SComboButton) .OnGetMenuContent(this, &FScalableFloatDetails::GetCurveTablePicker) .ContentPadding(FMargin(2.0f, 2.0f)) .Visibility(this, &FScalableFloatDetails::GetCurveTableVisiblity) .ButtonContent() [ SNew(STextBlock) .Text(this, &FScalableFloatDetails::GetCurveTableText) .ToolTipText(this, &FScalableFloatDetails::GetCurveTableTooltip) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ]
```

<a id="sym-618275"></a>

## FScalableFloatDetails::CreateRegistryTypeWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 423 · function

```
TSharedRef<SWidget> FScalableFloatDetails::CreateRegistryTypeWidget()
```

AST · строки 423–438

```
426 Объявляет — static FName RealCurveName = FName("RealCurve");
428 Возвращает SNew(SBox) .Padding(0.0f) .ToolTipText(this, &FScalableFloatDetails::GetRegistryTypeTooltip) .Visibility(this, &FScalableFloatDetails::GetRegistryTypeVisiblity) .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakePropertyComboBox(RegistryTypeProperty, FOnGetPropertyComboBoxStrings::CreateStatic(&FDataRegistryEditorModule::GenerateDataRegistryTypeComboBoxStrings, true, RealCurveName), FOnGetPropertyComboBoxValue::CreateSP(this, &FScalableFloatDetails::GetRegistryTypeValueString)) ]
```

<a id="sym-618276"></a>

## FScalableFloatDetails::CreateRowNameWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 440 · function

```
TSharedRef<SWidget> FScalableFloatDetails::CreateRowNameWidget()
```

AST · строки 440–456

```
442 Объявляет — FPropertyAccess::Result* OutResult = nullptr;
444 Возвращает SNew(SBox) .Padding(0.0f) .ToolTipText(this, &FScalableFloatDetails::GetRowNameComboBoxContentTooltip) .VAlign(VAlign_Center) [ FDataRegistryEditorModule::MakeDataRegistryItemNameSelector( FOnGetDataRegistryDisplayText::CreateSP(this, &FScalableFloatDetails::GetRowNameComboBoxContentText), FOnGetDataRegistryId::CreateSP(this, &FScalableFloatDetails::GetRegistryId, OutResult), FOnSetDataRegistryId::CreateSP(this, &FScalableFloatDetails::SetRegistryId), FOnGetCustomDataRegistryItemNames::CreateSP(this, &FScalableFloatDetails::GetCustomRowNames), true) ]
```

<a id="sym-618277"></a>

## FScalableFloatDetails::GetCurveTablePicker

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 460 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> FScalableFloatDetails::GetCurveTablePicker()
```

AST · строки 460–481

```
462 Объявляет — const bool bAllowClear = true;
463 Объявляет — TArray<const UClass*> AllowedClasses;
464 Вызывает AllowedClasses.Add(UCurveTable::StaticClass())
466 Объявляет — FAssetData CurrentAssetData;
467 Объявляет — UCurveTable* SelectedTable = GetCurveTable();
469 Если (SelectedTable)
471   Записывает в CurrentAssetData значение FAssetData(SelectedTable)
474 Возвращает PropertyCustomizationHelpers::MakeAssetPickerWithMenu(CurrentAssetData, bAllowClear, AllowedClasses, PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(AllowedClasses), FOnShouldFilterAsset(), FOnAssetSelected::CreateSP(this, &FScalableFloatDetails::OnSelectCurveTable), FSimpleDelegate::CreateSP(this, &FScalableFloatDetails::OnCloseMenu))
```

<a id="sym-618278"></a>

## FScalableFloatDetails::OnSelectCurveTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 483 · function

```
void FScalableFloatDetails::OnSelectCurveTable(const FAssetData & AssetData)
```

AST · строки 483–491

```
485 Объявляет — UObject* SelectedTable = AssetData.GetAsset();
487 Вызывает CurveTableProperty->SetValue(SelectedTable)
490 Вызывает RegistryTypeProperty->SetValueFromFormattedString(FString())
```

<a id="sym-618279"></a>

## FScalableFloatDetails::OnCloseMenu

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 493 · function

```
void FScalableFloatDetails::OnCloseMenu()
```

AST · строки 493–496

```
495 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-618280"></a>

## FScalableFloatDetails::GetCurveTableText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 498 · function

```
FText FScalableFloatDetails::GetCurveTableText() const
```

AST · строки 498–513

```
500 Объявляет — FPropertyAccess::Result FoundResult;
501 Объявляет — UCurveTable* SelectedTable = GetCurveTable(&FoundResult);
503 Если (SelectedTable)
505   Возвращает FText::AsCultureInvariant(SelectedTable->GetName())
507 Иначе
507   Если (FoundResult == FPropertyAccess::MultipleValues)
509     Возвращает LOCTEXT("MultipleValues", "Multiple Values")
512 Возвращает LOCTEXT("PickCurveTable", "Use CurveTable...")
```

<a id="sym-618281"></a>

## FScalableFloatDetails::GetCurveTableTooltip

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 515 · function

```
FText FScalableFloatDetails::GetCurveTableTooltip() const
```

AST · строки 515–525

```
517 Объявляет — UCurveTable* SelectedTable = GetCurveTable();
519 Если (SelectedTable)
521   Возвращает FText::AsCultureInvariant(SelectedTable->GetPathName())
524 Возвращает LOCTEXT("PickCurveTableTooltip", "Select a CurveTable asset containing Curve to multiply by Value")
```

<a id="sym-618282"></a>

## FScalableFloatDetails::GetCurveTableVisiblity

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 527 · function

```
EVisibility FScalableFloatDetails::GetCurveTableVisiblity() const
```

AST · строки 527–531

```
529 Объявляет — FDataRegistryType RegistryType = GetRegistryType();
530 Возвращает RegistryType.IsValid() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-618283"></a>

## FScalableFloatDetails::GetAssetButtonVisiblity

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 533 · function

```
EVisibility FScalableFloatDetails::GetAssetButtonVisiblity() const
```

AST · строки 533–537

```
535 Объявляет — UCurveTable* CurveTable = GetCurveTable();
536 Возвращает CurveTable ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-618284"></a>

## FScalableFloatDetails::OnBrowseTo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 539 · function

```
void FScalableFloatDetails::OnBrowseTo()
```

AST · строки 539–548

```
541 Объявляет — UCurveTable* CurveTable = GetCurveTable();
542 Если (CurveTable)
544   Объявляет — TArray<FAssetData> SyncAssets;
545   Вызывает SyncAssets.Add(FAssetData(CurveTable))
546   Вызывает GEditor->SyncBrowserToObjects(SyncAssets)
```

<a id="sym-618285"></a>

## FScalableFloatDetails::OnClear

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 550 · function

```
void FScalableFloatDetails::OnClear()
```

AST · строки 550–557

```
552 Вызывает OnSelectCurveTable(FAssetData())
553 Если (RowNameProperty.IsValid())
555   Вызывает RowNameProperty->ResetToDefault()
```

<a id="sym-618286"></a>

## FScalableFloatDetails::OnUseSelected

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 559 · function

```
void FScalableFloatDetails::OnUseSelected()
```

AST · строки 559–574

```
561 Объявляет — TArray<FAssetData> SelectedAssets;
562 Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
564 Перебор — for (const FAssetData& AssetData : SelectedAssets)
566   Объявляет — UCurveTable* FoundTable = Cast<UCurveTable>(AssetData.GetAsset());
568   Если (FoundTable)
570     Вызывает OnSelectCurveTable(AssetData)
571     Завершает вызов без значения
```

<a id="sym-618287"></a>

## FScalableFloatDetails::GetRegistryTypeValueString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 576 · function

```
FString FScalableFloatDetails::GetRegistryTypeValueString() const
```

AST · строки 576–591

```
578 Объявляет — FPropertyAccess::Result FoundResult;
579 Объявляет — FDataRegistryType RegistryType = GetRegistryType(&FoundResult);
581 Если (RegistryType.IsValid())
583   Возвращает RegistryType.ToString()
585 Иначе
585   Если (FoundResult == FPropertyAccess::MultipleValues)
587     Возвращает LOCTEXT("MultipleValues", "Multiple Values").ToString()
590 Возвращает LOCTEXT("PickRegistry", "Use Registry...").ToString()
```

<a id="sym-618288"></a>

## FScalableFloatDetails::GetRegistryTypeTooltip

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 593 · function

```
FText FScalableFloatDetails::GetRegistryTypeTooltip() const
```

Возвращает результат LOCTEXT с аргументами "PickRegistryTooltip", "Select a DataRegistry containing Curve to multiply by Value". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–596

```
595 Возвращает LOCTEXT("PickRegistryTooltip", "Select a DataRegistry containing Curve to multiply by Value")
```

<a id="sym-618289"></a>

## FScalableFloatDetails::GetRegistryTypeVisiblity

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 598 · function

```
EVisibility FScalableFloatDetails::GetRegistryTypeVisiblity() const
```

AST · строки 598–604

```
600 Объявляет — UCurveTable* CurveTable = GetCurveTable();
601 Объявляет — FDataRegistryType RegistryType = GetRegistryType();
602 Объявляет — bool bIsSystemEnabled = UDataRegistrySubsystem::Get()->IsConfigEnabled();
603 Возвращает RegistryType.IsValid() || (bIsSystemEnabled && !CurveTable) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-618290"></a>

## FScalableFloatDetails::OnCurveSourceChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 606 · function

```
void FScalableFloatDetails::OnCurveSourceChanged()
```

AST · строки 606–615

```
609 Объявляет — TSharedPtr<IPropertyUtilities> PinnedUtilities = PropertyUtilities.Pin();
610 Если (!bSourceRefreshQueued && PinnedUtilities.IsValid())
612   Вызывает PinnedUtilities->EnqueueDeferredAction(FSimpleDelegate::CreateSP(this, &FScalableFloatDetails::RefreshSourceData))
613   Записывает в bSourceRefreshQueued значение true
```

<a id="sym-618291"></a>

## FScalableFloatDetails::OnRowNameChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 617 · function

```
void FScalableFloatDetails::OnRowNameChanged()
```

Передаёт управление UpdatePreviewLevels без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 617–620

```
619 Вызывает UpdatePreviewLevels()
```

<a id="sym-618292"></a>

## FScalableFloatDetails::RefreshSourceData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 622 · function

```
void FScalableFloatDetails::RefreshSourceData()
```

AST · строки 622–657

```
627 Объявляет — UObject* CurveTable = GetCurveTable();
628 Объявляет — FDataRegistryType RegistryType = GetRegistryType();
630 Объявляет — float Value = -1.0f;
631 Объявляет — FPropertyAccess::Result ValueResult = ValueProperty->GetValue(Value);
634 Если (CurveTable || RegistryType.IsValid())
636   Если (Value == 0.f || ValueResult == FPropertyAccess::MultipleValues)
638     Вызывает ValueProperty->SetValue(1.f)
641 Иначе
643   Если (Value == 1.f || ValueResult == FPropertyAccess::MultipleValues)
645     Вызывает ValueProperty->SetValue(0.f)
649 Если (RegistryType.IsValid())
652   Объявляет — UCurveTable* NullTable = nullptr;
653   Вызывает CurveTableProperty->SetValue(NullTable)
656 Записывает в bSourceRefreshQueued значение false
```

<a id="sym-618293"></a>

## FScalableFloatDetails::GetCurveTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 659 · function

```
UCurveTable * FScalableFloatDetails::GetCurveTable(FPropertyAccess::Result * OutResult) const
```

AST · строки 659–678

```
661 Объявляет — FPropertyAccess::Result TempResult;
662 Если (OutResult == nullptr)
664   Записывает в OutResult значение &TempResult
667 Объявляет — UCurveTable* CurveTable = nullptr;
668 Если (CurveTableProperty.IsValid())
670   Записывает в *OutResult значение CurveTableProperty->GetValue((UObject*&)CurveTable)
672 Иначе
674   Записывает в *OutResult значение FPropertyAccess::Fail
677 Возвращает CurveTable
```

<a id="sym-618294"></a>

## FScalableFloatDetails::GetRegistryType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 680 · function

```
FDataRegistryType FScalableFloatDetails::GetRegistryType(FPropertyAccess::Result * OutResult) const
```

AST · строки 680–701

```
682 Объявляет — FPropertyAccess::Result TempResult;
683 Если (OutResult == nullptr)
685   Записывает в OutResult значение &TempResult
688 Объявляет — FString RegistryString;
691 Если (RegistryTypeProperty.IsValid())
693   Записывает в *OutResult значение RegistryTypeProperty->GetValueAsFormattedString(RegistryString)
695 Иначе
697   Записывает в *OutResult значение FPropertyAccess::Fail
700 Возвращает FDataRegistryType(*RegistryString)
```

<a id="sym-618295"></a>

## FScalableFloatDetails::GetRowNameVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 703 · function

```
EVisibility FScalableFloatDetails::GetRowNameVisibility() const
```

AST · строки 703–709

```
705 Объявляет — UCurveTable* CurveTable = GetCurveTable();
706 Объявляет — FDataRegistryType RegistryType = GetRegistryType();
708 Возвращает (CurveTable || RegistryType.IsValid()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-618296"></a>

## FScalableFloatDetails::GetPreviewVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 711 · function

```
EVisibility FScalableFloatDetails::GetPreviewVisibility() const
```

AST · строки 711–715

```
713 Объявляет — FName CurrentRow = GetRowName();
714 Возвращает (CurrentRow != NAME_None) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-618297"></a>

## FScalableFloatDetails::GetPreviewLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 717 · function

```
float FScalableFloatDetails::GetPreviewLevel() const
```

AST · строки 717–720

```
719 Возвращает (MaxPreviewLevel != MinPreviewLevel) ? (PreviewLevel-MinPreviewLevel) / (MaxPreviewLevel-MinPreviewLevel) : 0
```

<a id="sym-618298"></a>

## FScalableFloatDetails::SetPreviewLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 722 · function

```
void FScalableFloatDetails::SetPreviewLevel(float NewLevel)
```

AST · строки 722–725

```
724 Записывает в PreviewLevel значение FMath::FloorToInt(NewLevel * (MaxPreviewLevel - MinPreviewLevel) + MinPreviewLevel)
```

<a id="sym-618299"></a>

## FScalableFloatDetails::GetRowNameComboBoxContentText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 727 · function

```
FText FScalableFloatDetails::GetRowNameComboBoxContentText() const
```

AST · строки 727–744

```
729 Объявляет — FPropertyAccess::Result RowResult;
730 Объявляет — FName RowName = GetRowName(&RowResult);
732 Если (RowResult != FPropertyAccess::MultipleValues)
734   Если (RowName != NAME_None)
736     Возвращает FText::FromName(RowName)
738   Иначе
740     Возвращает LOCTEXT("SelectCurve", "Select Curve...")
743 Возвращает LOCTEXT("MultipleValues", "Multiple Values")
```

<a id="sym-618300"></a>

## FScalableFloatDetails::GetRowNameComboBoxContentTooltip

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 746 · function

```
FText FScalableFloatDetails::GetRowNameComboBoxContentTooltip() const
```

AST · строки 746–756

```
748 Объявляет — FName RowName = GetRowName();
750 Если (RowName != NAME_None)
752   Возвращает FText::FromName(RowName)
755 Возвращает LOCTEXT("SelectCurveTooltip", "Select a Curve, this will be scaled using input level and then multiplied by Value")
```

<a id="sym-618301"></a>

## FScalableFloatDetails::GetRowValuePreviewLabel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 758 · function

```
FText FScalableFloatDetails::GetRowValuePreviewLabel() const
```

AST · строки 758–774

```
760 Объявляет — FPropertyAccess::Result FoundResult;
761 Объявляет — const FRealCurve* FoundCurve = GetRealCurve(&FoundResult);
762 Если (FoundCurve)
764   Возвращает FText::Format(LOCTEXT("LevelPreviewLabel", "Preview At {0}"), FText::AsNumber(PreviewLevel))
766 Иначе
766   Если (FoundResult == FPropertyAccess::MultipleValues)
768     Возвращает LOCTEXT("MultipleValues", "Multiple Values")
770   Иначе
772     Возвращает LOCTEXT("ErrorFindingCurve", "ERROR: Invalid Curve!")
```

<a id="sym-618302"></a>

## FScalableFloatDetails::GetRowValuePreviewText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 776 · function

```
FText FScalableFloatDetails::GetRowValuePreviewText() const
```

AST · строки 776–792

```
778 Объявляет — const FRealCurve* FoundCurve = GetRealCurve();
779 Если (FoundCurve)
781   Объявляет — float Value;
782   Если (ValueProperty->GetValue(Value) == FPropertyAccess::Success)
784     Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(3) .SetMaximumFractionalDigits(3);
787     Возвращает FText::AsNumber(Value * FoundCurve->Eval(PreviewLevel), &FormatOptions)
791 Возвращает FText::GetEmpty()
```

<a id="sym-618303"></a>

## FScalableFloatDetails::GetRowName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 794 · function

```
FName FScalableFloatDetails::GetRowName(FPropertyAccess::Result * OutResult) const
```

AST · строки 794–813

```
796 Объявляет — FPropertyAccess::Result TempResult;
797 Если (OutResult == nullptr)
799   Записывает в OutResult значение &TempResult
802 Объявляет — FName ReturnName;
803 Если (RowNameProperty.IsValid())
805   Записывает в *OutResult значение RowNameProperty->GetValue(ReturnName)
807 Иначе
809   Записывает в *OutResult значение FPropertyAccess::Fail
812 Возвращает ReturnName
```

<a id="sym-618304"></a>

## FScalableFloatDetails::GetRegistryId

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 815 · function

```
FDataRegistryId FScalableFloatDetails::GetRegistryId(FPropertyAccess::Result * OutResult) const
```

AST · строки 815–847

```
817 Объявляет — FPropertyAccess::Result TempResult;
818 Если (OutResult == nullptr)
820   Записывает в OutResult значение &TempResult
824 Объявляет — FPropertyAccess::Result NameResult;
825 Объявляет — FName RowName = GetRowName(&NameResult);
827 Объявляет — UCurveTable* CurveTable = GetCurveTable(OutResult);
828 Если (CurveTable)
831   Записывает в *OutResult значение NameResult
834   Возвращает FDataRegistryId(FDataRegistryType::CustomContextType, RowName)
838 Объявляет — FDataRegistryType RegistryType = GetRegistryType(OutResult);
840 Если (*OutResult == FPropertyAccess::Success)
843   Записывает в *OutResult значение NameResult
846 Возвращает FDataRegistryId(RegistryType, RowName)
```

<a id="sym-618305"></a>

## FScalableFloatDetails::SetRegistryId

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 849 · function

```
void FScalableFloatDetails::SetRegistryId(FDataRegistryId NewId)
```

AST · строки 849–859

```
852 Вызывает RowNameProperty->SetValue(NewId.ItemName)
854 Объявляет — FDataRegistryType CurrentType = GetRegistryType();
855 Если (NewId.RegistryType != FDataRegistryType::CustomContextType && NewId.RegistryType != CurrentType)
857   Вызывает RegistryTypeProperty->SetValueFromFormattedString(NewId.RegistryType.ToString())
```

<a id="sym-618306"></a>

## FScalableFloatDetails::GetCustomRowNames

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 861 · function

```
void FScalableFloatDetails::GetCustomRowNames(TArray<FName> & OutRows) const
```

AST · строки 861–872

```
863 Объявляет — UCurveTable* CurveTable = GetCurveTable();
865 Если (CurveTable != nullptr)
867   Цикл — for (TMap<FName, FRealCurve*>::TConstIterator Iterator(CurveTable->GetRowMap()); Iterator; ++Iterator)
869     Вызывает OutRows.Add(Iterator.Key())
```

<a id="sym-618307"></a>

## FScalableFloatDetails::GetRealCurve

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 874 · function

```
const FRealCurve * FScalableFloatDetails::GetRealCurve(FPropertyAccess::Result * OutResult) const
```

AST · строки 874–916

```
876 Объявляет — FPropertyAccess::Result TempResult;
877 Если (OutResult == nullptr)
879   Записывает в OutResult значение &TempResult
883 Объявляет — UCurveTable* CurveTable = GetCurveTable(OutResult);
884 Если (*OutResult != FPropertyAccess::Success)
886   Возвращает nullptr
889 Объявляет — FName RowName = GetRowName(OutResult);
890 Если (*OutResult != FPropertyAccess::Success)
892   Возвращает nullptr
895 Если (CurveTable && !RowName.IsNone())
897   Возвращает CurveTable->FindCurveUnchecked(RowName)
900 Объявляет — FDataRegistryId RegistryId = GetRegistryId(OutResult);
901 Если (RegistryId.IsValid())
904   Объявляет — UDataRegistry* Registry = UDataRegistrySubsystem::Get()->GetRegistryForType(RegistryId.RegistryType);
905   Если (Registry)
907     Объявляет — const FRealCurve* OutCurve = nullptr;
908     Если (Registry->GetCachedCurveRaw(OutCurve, RegistryId))
910       Возвращает OutCurve
915 Возвращает nullptr
```

<a id="sym-618308"></a>

## FScalableFloatDetails::IsEditable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 918 · function

```
bool FScalableFloatDetails::IsEditable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 918–921

```
920 Возвращает true
```

<a id="sym-618309"></a>

## FScalableFloatDetails::UpdatePreviewLevels

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 923 · function

```
void FScalableFloatDetails::UpdatePreviewLevels()
```

AST · строки 923–936

```
925 Если (const FRealCurve* FoundCurve = GetRealCurve())
927   Вызывает FoundCurve->GetTimeRange(MinPreviewLevel, MaxPreviewLevel)
929 Иначе
931   Записывает в MinPreviewLevel значение DefaultMinPreviewLevel
932   Записывает в MaxPreviewLevel значение DefaultMaxPreviewLevel
935 Записывает в PreviewLevel значение FMath::Clamp(PreviewLevel, MinPreviewLevel, MaxPreviewLevel)
```

<a id="sym-618310"></a>

## FScalableFloatDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/AttributeDetails.cpp, строка 938 · function

```
void FScalableFloatDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 938–941

```
939 Пустое тело функции.
```

<a id="sym-618311"></a>

## SGameplayAbilityBlueprintCreateDialog::SLATE_BEGIN_ARGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 52 · function

```
SGameplayAbilityBlueprintCreateDialog::SLATE_BEGIN_ARGS(SGameplayAbilityBlueprintCreateDialog)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-618312"></a>

## SGameplayAbilityBlueprintCreateDialog::SLATE_END_ARGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 54 · function

```
SGameplayAbilityBlueprintCreateDialog::SLATE_END_ARGS()
```

Границы Ctags · строки 54–117

```
59 Записывает в bOkClicked значение false
60 Записывает в ParentClass значение UGameplayAbility::StaticClass()
62 Операция — ChildSlot [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SBox) .Visibility(EVisibility::Visible) .WidthOverride(500.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Content() [ SAssignNew(ParentClassContainer, SVerticalBox) ] ] // Ok/Cancel buttons + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(8) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SGameplayAbilityBlueprintCreateDialog::OkClicked) .Text(LOCTEXT("CreateGameplayAbilityBlueprintOk", "OK")) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SGameplayAbilityBlueprintCreateDialog::CancelClicked) .Text(LOCTEXT("CreateGameplayAbilityBlueprintCancel", "Cancel")) ] ] ] ] ]
116 Вызывает MakeParentClassPicker()
```

<a id="sym-618313"></a>

## SGameplayAbilityBlueprintCreateDialog::ConfigureProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 120 · function

```
bool SGameplayAbilityBlueprintCreateDialog::ConfigureProperties(TWeakObjectPtr<UGameplayAbilitiesBlueprintFactory> InGameplayAbilitiesBlueprintFactory)
```

AST · строки 120–138

```
122 Записывает в GameplayAbilitiesBlueprintFactory значение InGameplayAbilitiesBlueprintFactory
124 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("CreateGameplayAbilityBlueprintOptions", "Create Gameplay Ability Blueprint")) .ClientSize(FVector2D(400, 700)) .SupportsMinimize(false).SupportsMaximize(false) [ AsShared() ];
132 Записывает в PickerWindow значение Window
134 Вызывает GEditor->EditorAddModalWindow(Window)
135 Вызывает GameplayAbilitiesBlueprintFactory.Reset()
137 Возвращает bOkClicked
```

<a id="sym-618314"></a>

## SGameplayAbilityBlueprintCreateDialog::FGameplayAbilityBlueprintParentFilter::FGameplayAbilityBlueprintParentFilter

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 147 · function

```
SGameplayAbilityBlueprintCreateDialog::FGameplayAbilityBlueprintParentFilter::FGameplayAbilityBlueprintParentFilter()
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-618315"></a>

## SGameplayAbilityBlueprintCreateDialog::FGameplayAbilityBlueprintParentFilter::IsClassAllowed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 149 · function

```
bool SGameplayAbilityBlueprintCreateDialog::FGameplayAbilityBlueprintParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 149–153

```
152 Возвращает InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-618316"></a>

## SGameplayAbilityBlueprintCreateDialog::FGameplayAbilityBlueprintParentFilter::IsUnloadedClassAllowed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 155 · function

```
bool SGameplayAbilityBlueprintCreateDialog::FGameplayAbilityBlueprintParentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 155–159

```
158 Возвращает InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-618317"></a>

## SGameplayAbilityBlueprintCreateDialog::MakeParentClassPicker

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 163 · function

```
void SGameplayAbilityBlueprintCreateDialog::MakeParentClassPicker()
```

AST · строки 163–194

```
166 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
169 Объявляет — FClassViewerInitializationOptions Options;
170 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
173 Записывает в Options.bIsBlueprintBaseOnly значение true
175 Объявляет — TSharedPtr<FGameplayAbilityBlueprintParentFilter> Filter = MakeShareable(new FGameplayAbilityBlueprintParentFilter);
178 Вызывает Filter->AllowedChildrenOfClasses.Add(UGameplayAbility::StaticClass())
179 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
181 Вызывает ParentClassContainer->ClearChildren()
182 Операция — ParentClassContainer->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("ParentClass", "Parent Class:")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ]
190 Операция — ParentClassContainer->AddSlot() [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateSP(this, &SGameplayAbilityBlueprintCreateDialog::OnClassPicked)) ]
```

<a id="sym-618318"></a>

## SGameplayAbilityBlueprintCreateDialog::OnClassPicked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 197 · function

```
void SGameplayAbilityBlueprintCreateDialog::OnClassPicked(UClass * ChosenClass)
```

Выполняет присваивание ParentClass из ChosenClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 197–200

```
199 Записывает в ParentClass значение ChosenClass
```

<a id="sym-618319"></a>

## SGameplayAbilityBlueprintCreateDialog::OkClicked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 203 · function

```
FReply SGameplayAbilityBlueprintCreateDialog::OkClicked()
```

AST · строки 203–214

```
205 Если (GameplayAbilitiesBlueprintFactory.IsValid())
207   Записывает в GameplayAbilitiesBlueprintFactory->BlueprintType значение BPTYPE_Normal
208   Записывает в GameplayAbilitiesBlueprintFactory->ParentClass значение ParentClass.Get()
211 Вызывает CloseDialog(true)
213 Возвращает FReply::Handled()
```

<a id="sym-618320"></a>

## SGameplayAbilityBlueprintCreateDialog::CloseDialog

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 216 · function

```
void SGameplayAbilityBlueprintCreateDialog::CloseDialog(bool bWasPicked=false)
```

AST · строки 216–223

```
218 Записывает в bOkClicked значение bWasPicked
219 Если (PickerWindow.IsValid())
221   Вызывает PickerWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-618321"></a>

## SGameplayAbilityBlueprintCreateDialog::CancelClicked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 226 · function

```
FReply SGameplayAbilityBlueprintCreateDialog::CancelClicked()
```

AST · строки 226–230

```
228 Вызывает CloseDialog()
229 Возвращает FReply::Handled()
```

<a id="sym-618322"></a>

## SGameplayAbilityBlueprintCreateDialog::OnKeyDown

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 232 · function

```
FReply SGameplayAbilityBlueprintCreateDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 232–240

```
234 Если (InKeyEvent.GetKey() == EKeys::Escape)
236   Вызывает CloseDialog()
237   Возвращает FReply::Handled()
239 Возвращает SWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-618323"></a>

## UGameplayAbilitiesBlueprintFactory::UGameplayAbilitiesBlueprintFactory

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 265 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION UGameplayAbilitiesBlueprintFactory::UGameplayAbilitiesBlueprintFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 265–272

```
266 Инициализирует — : Super(ObjectInitializer)
268 Записывает в bCreateNew значение true
269 Записывает в bEditAfterNew значение true
270 Записывает в SupportedClass значение UGameplayAbilityBlueprint::StaticClass()
271 Записывает в ParentClass значение UGameplayAbility::StaticClass()
```

<a id="sym-618324"></a>

## UGameplayAbilitiesBlueprintFactory::ConfigureProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 274 · function

```
bool UGameplayAbilitiesBlueprintFactory::ConfigureProperties()
```

AST · строки 274–278

```
276 Объявляет — TSharedRef<SGameplayAbilityBlueprintCreateDialog> Dialog = SNew(SGameplayAbilityBlueprintCreateDialog);
277 Возвращает Dialog->ConfigureProperties(this)
```

<a id="sym-618325"></a>

## UGameplayAbilitiesBlueprintFactory::FactoryCreateNew

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 280 · function

```
UObject * UGameplayAbilitiesBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 280–333

```
283 Вызывает check(Class->IsChildOf(UGameplayAbilityBlueprint::StaticClass()))
286 Если (BlueprintType == BPTYPE_Interface)
288   Записывает в ParentClass значение UInterface::StaticClass()
291 Если ( ( ParentClass == NULL ) || !FKismetEditorUtilities::CanCreateBlueprintOfClass(ParentClass) || !ParentClass->IsChildOf(UGameplayAbility::StaticClass()) )
293   Объявляет — FFormatNamedArguments Args;
294   Вызывает Args.Add( TEXT("ClassName"), (ParentClass != NULL) ? FText::FromString( ParentClass->GetName() ) : LOCTEXT("Null", "(null)") )
295   Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( LOCTEXT("CannotCreateGameplayAbilityBlueprint", "Cannot create a Gameplay Ability Blueprint based on the class '{ClassName}'."), Args ) )
296   Возвращает NULL
298 Иначе
300   Объявляет — UGameplayAbilityBlueprint* NewBP = CastChecked<UGameplayAbilityBlueprint>(FKismetEditorUtilities::CreateBlueprint(ParentClass, InParent, Name, BlueprintType, UGameplayAbilityBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), CallingContext));
302   Если (NewBP)
304     Объявляет — UGameplayAbilityBlueprint* AbilityBP = UGameplayAbilityBlueprint::FindRootGameplayAbilityBlueprint(NewBP);
305     Если (AbilityBP == NULL)
307       Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
310       Объявляет — UEdGraph* NewGraph = FBlueprintEditorUtils::CreateNewGraph(NewBP, TEXT("Gameplay Ability Graph"), UGameplayAbilityGraph::StaticClass(), UGameplayAbilityGraphSchema::StaticClass());
311       Ветка препроцессора — #if WITH_EDITORONLY_DATA
312         Если (NewBP->UbergraphPages.Num())
314           Вызывает FBlueprintEditorUtils::RemoveGraphs(NewBP, NewBP->UbergraphPages)
317       Вызывает FBlueprintEditorUtils::AddUbergraphPage(NewBP, NewGraph)
318       Вызывает NewBP->LastEditedDocuments.Add(NewGraph)
319       Записывает в NewGraph->bAllowDeletion значение false
321       Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
322       Если (Settings && Settings->bSpawnDefaultBlueprintNodes)
324         Объявляет — int32 NodePositionY = 0;
325         Вызывает FKismetEditorUtilities::AddDefaultEventNode(NewBP, NewGraph, FName(TEXT("K2_ActivateAbility")), UGameplayAbility::StaticClass(), NodePositionY)
326         Вызывает FKismetEditorUtilities::AddDefaultEventNode(NewBP, NewGraph, FName(TEXT("K2_OnEndAbility")), UGameplayAbility::StaticClass(), NodePositionY)
331   Возвращает NewBP
```

<a id="sym-618326"></a>

## UGameplayAbilitiesBlueprintFactory::FactoryCreateNew

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesBlueprintFactory.cpp, строка 335 · function

```
UObject * UGameplayAbilitiesBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-618327"></a>

## FGameplayAbilitiesEditor::FGameplayAbilitiesEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditor.cpp, строка 22 · function

```
FGameplayAbilitiesEditor::FGameplayAbilitiesEditor()
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-618328"></a>

## FGameplayAbilitiesEditor::~FGameplayAbilitiesEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditor.cpp, строка 27 · function

```
FGameplayAbilitiesEditor::~FGameplayAbilitiesEditor()
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-618329"></a>

## FGameplayAbilitiesEditor::InitGameplayAbilitiesEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditor.cpp, строка 32 · function

```
void FGameplayAbilitiesEditor::InitGameplayAbilitiesEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UBlueprint * > & InBlueprints,bool bShouldOpenInDefaultsMode)
```

AST · строки 32–40

```
34 Вызывает InitBlueprintEditor(Mode, InitToolkitHost, InBlueprints, bShouldOpenInDefaultsMode)
36 Перебор — for (auto Blueprint : InBlueprints)
38   Вызывает EnsureGameplayAbilityBlueprintIsUpToDate(Blueprint)
```

<a id="sym-618330"></a>

## FGameplayAbilitiesEditor::EnsureGameplayAbilityBlueprintIsUpToDate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditor.cpp, строка 42 · function

```
void FGameplayAbilitiesEditor::EnsureGameplayAbilityBlueprintIsUpToDate(UBlueprint * Blueprint)
```

AST · строки 42–56

```
44 Ветка препроцессора — #if WITH_EDITORONLY_DATA
45   Перебор — for (UEdGraph* Graph : Blueprint->UbergraphPages)
48     Если (Graph->GetName() == "EventGraph" && Graph->Nodes.Num() == 0)
50       Вызывает check(!Graph->Schema->GetClass()->IsChildOf(UGameplayAbilityGraphSchema::StaticClass()))
51       Вызывает FBlueprintEditorUtils::RemoveGraph(Blueprint, Graph)
52       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-618331"></a>

## FGameplayAbilitiesEditor::GetToolkitFName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditor.cpp, строка 64 · function

```
FName FGameplayAbilitiesEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "GameplayAbilitiesEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FName("GameplayAbilitiesEditor")
```

<a id="sym-618332"></a>

## FGameplayAbilitiesEditor::GetBaseToolkitName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditor.cpp, строка 69 · function

```
FText FGameplayAbilitiesEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "GameplayAbilitiesEditorAppLabel", "Gameplay Abilities Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает LOCTEXT("GameplayAbilitiesEditorAppLabel", "Gameplay Abilities Editor")
```

<a id="sym-618333"></a>

## FGameplayAbilitiesEditor::GetToolkitName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditor.cpp, строка 74 · function

```
FText FGameplayAbilitiesEditor::GetToolkitName() const
```

AST · строки 74–86

```
76 Объявляет — const auto& EditingObjs = GetEditingObjects();
78 Вызывает check(EditingObjs.Num() > 0)
80 Объявляет — FFormatNamedArguments Args;
82 Объявляет — const UObject* EditingObject = EditingObjs[0];
84 Вызывает Args.Add(TEXT("ObjectName"), FText::FromString(EditingObject->GetName()))
85 Возвращает FText::Format(LOCTEXT("GameplayAbilitiesToolkitName", "{ObjectName}"), Args)
```

<a id="sym-618334"></a>

## FGameplayAbilitiesEditor::GetToolkitToolTipText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditor.cpp, строка 88 · function

```
FText FGameplayAbilitiesEditor::GetToolkitToolTipText() const
```

AST · строки 88–95

```
90 Объявляет — const UObject* EditingObject = GetEditingObject();
92 Вызывает check (EditingObject != NULL)
94 Возвращает FAssetEditorToolkit::GetToolTipTextForObject(EditingObject)
```

<a id="sym-618335"></a>

## FGameplayAbilitiesEditor::GetWorldCentricTabPrefix

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditor.cpp, строка 97 · function

```
FString FGameplayAbilitiesEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "GameplayAbilitiesEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает TEXT("GameplayAbilitiesEditor")
```

<a id="sym-618336"></a>

## FGameplayAbilitiesEditor::GetWorldCentricTabColorScale

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditor.cpp, строка 102 · function

```
FLinearColor FGameplayAbilitiesEditor::GetWorldCentricTabColorScale() const
```

AST · строки 102–105

```
104 Возвращает FLinearColor::White
```

<a id="sym-618337"></a>

## FGameplayAbilitiesEditor::GetBlueprintObj

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditor.cpp, строка 107 · function

```
UBlueprint * FGameplayAbilitiesEditor::GetBlueprintObj() const
```

AST · строки 107–118

```
109 Объявляет — const TArray<UObject*>& EditingObjs = GetEditingObjects();
110 Цикл — for (int32 i = 0; i < EditingObjs.Num(); ++i)
112   Если (EditingObjs[i]->IsA<UGameplayAbilityBlueprint>())
114     Возвращает (UBlueprint*)EditingObjs[i]
117 Возвращает nullptr
```

<a id="sym-618338"></a>

## FGameplayAbilitiesEditor::GetDocumentationLink

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditor.cpp, строка 120 · function

```
FString FGameplayAbilitiesEditor::GetDocumentationLink() const
```

Возвращает результат FBlueprintEditor::GetDocumentationLink без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает FBlueprintEditor::GetDocumentationLink()
```

<a id="sym-618339"></a>

## FGameplayAbilitiesEditorModule::StartupModule

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 63 · prototype

```
void FGameplayAbilitiesEditorModule::StartupModule()
```

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-618340"></a>

## FGameplayAbilitiesEditorModule::ShutdownModule

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 64 · prototype

```
void FGameplayAbilitiesEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0619.md#sym-618364)

<a id="sym-618341"></a>

## FGameplayAbilitiesEditorModule::SpawnGameplayCueEditorTab

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 67 · prototype

```
TSharedRef<SDockTab> FGameplayAbilitiesEditorModule::SpawnGameplayCueEditorTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0619.md#sym-618365)

<a id="sym-618342"></a>

## FGameplayAbilitiesEditorModule::SummonGameplayCueEditorUI

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 68 · prototype

```
TSharedPtr<SWidget> FGameplayAbilitiesEditorModule::SummonGameplayCueEditorUI()
```

[Разбор связанной реализации](symbols-0619.md#sym-618366)

<a id="sym-618343"></a>

## FGameplayAbilitiesEditorModule::GetGameplayCueNotifyClassesDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 70 · function

```
FGetGameplayCueNotifyClasses & FGameplayAbilitiesEditorModule::GetGameplayCueNotifyClassesDelegate()
```

Границы Ctags · строки 70–73

```
72 Возвращает GetGameplayCueNotifyClasses
```

<a id="sym-618344"></a>

## FGameplayAbilitiesEditorModule::GetGameplayCueNotifyPathDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 75 · function

```
FGetGameplayCuePath & FGameplayAbilitiesEditorModule::GetGameplayCueNotifyPathDelegate()
```

Границы Ctags · строки 75–78

```
77 Возвращает GetGameplayCueNotifyPath
```

<a id="sym-618345"></a>

## FGameplayAbilitiesEditorModule::GetGameplayCueInterfaceClassesDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 80 · function

```
FGetGameplayCueInterfaceClasses & FGameplayAbilitiesEditorModule::GetGameplayCueInterfaceClassesDelegate()
```

Границы Ctags · строки 80–84

```
82 Возвращает GetGameplayCueInterfaceClasses
```

<a id="sym-618346"></a>

## FGameplayAbilitiesEditorModule::GetGameplayCueEditorStringsDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 86 · function

```
FGetGameplayCueEditorStrings & FGameplayAbilitiesEditorModule::GetGameplayCueEditorStringsDelegate()
```

Границы Ctags · строки 86–89

```
88 Возвращает GetGameplayCueEditorStrings
```

<a id="sym-618347"></a>

## FGameplayAbilitiesEditorModule::GameplayTagTreeChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 92 · prototype

```
void FGameplayAbilitiesEditorModule::GameplayTagTreeChanged()
```

[Разбор связанной реализации](symbols-0619.md#sym-618363)

<a id="sym-618348"></a>

## FGameplayAbilitiesEditorModule::ApplyGameplayModEvaluationChannelAliasesToEnumMetadata

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 97 · prototype

```
void FGameplayAbilitiesEditorModule::ApplyGameplayModEvaluationChannelAliasesToEnumMetadata()
```

[Разбор связанной реализации](symbols-0619.md#sym-618368)

Комментарий исходника

```
Helper function to apply the gameplay mod evaluation channel aliases as display name data to the enum
```

<a id="sym-618349"></a>

## FGameplayAbilitiesEditorModule::HandleNotify_OpenAssetInEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 120 · prototype

```
void FGameplayAbilitiesEditorModule::HandleNotify_OpenAssetInEditor(FString AssetName,int AssetType)
```

[Разбор связанной реализации](symbols-0619.md#sym-618358)

<a id="sym-618350"></a>

## FGameplayAbilitiesEditorModule::HandleNotify_FindAssetInEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 121 · prototype

```
void FGameplayAbilitiesEditorModule::HandleNotify_FindAssetInEditor(FString AssetName,int AssetType)
```

[Разбор связанной реализации](symbols-0619.md#sym-618359)

<a id="sym-618351"></a>

## FGameplayAbilitiesEditorModule::RegisterDebuggingCallbacks

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 122 · prototype

```
void FGameplayAbilitiesEditorModule::RegisterDebuggingCallbacks()
```

[Разбор связанной реализации](symbols-0619.md#sym-618360)

<a id="sym-618352"></a>

## FGameplayAbilitiesEditorStyleSet::FGameplayAbilitiesEditorStyleSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 133 · function

```
FGameplayAbilitiesEditorStyleSet::FGameplayAbilitiesEditorStyleSet()
```

AST · строки 133–150

```
134 Инициализирует — : FSlateStyleSet("GameplayAbilitiesEditor")
136 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
139 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Runtime/GameplayAbilities/Content/Editor/Slate"))
140 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
143 Объявляет — static const FVector2D Icon16 = FVector2D(16.0, 16.0);
144 Объявляет — static const FVector2D Icon64 = FVector2D(64.0, 64.0);
146 Вызывает Set("GameplayCueEditor_Small", new IMAGE_BRUSH_SVG("Icons/GameplayCueEditor_16", Icon16))
147 Вызывает Set("GameplayCueEditor_Large", new IMAGE_BRUSH_SVG("Icons/GameplayCueEditor_64", Icon64))
149 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-618353"></a>

## FGameplayAbilitiesEditorStyleSet::~FGameplayAbilitiesEditorStyleSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 152 · function

```
FGameplayAbilitiesEditorStyleSet::~FGameplayAbilitiesEditorStyleSet()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-618354"></a>

## FGameplayAbilitiesEditorStyleSet::Get

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 157 · function

```
FGameplayAbilitiesEditorStyleSet & FGameplayAbilitiesEditorStyleSet::Get()
```

Границы Ctags · строки 157–161

```
159 Объявляет — static FGameplayAbilitiesEditorStyleSet Inst;
160 Возвращает Inst
```

<a id="sym-618355"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 164 · function

```
IMPLEMENT_MODULE(FGameplayAbilitiesEditorModule,GameplayAbilitiesEditor)
```

Границы Ctags · строки 164–231

```
169 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
170 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "GameplayAttribute", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FAttributePropertyDetails::MakeInstance ) )
171 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "ScalableFloat", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FScalableFloatDetails::MakeInstance ) )
172 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "GameplayEffectExecutionScopedModifierInfo", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FGameplayEffectExecutionScopedModifierInfoDetails::MakeInstance ) )
173 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "GameplayTagBlueprintPropertyMapping", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FGameplayTagBlueprintPropertyMappingDetails::MakeInstance ) )
174 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "GameplayEffectExecutionDefinition", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FGameplayEffectExecutionDefinitionDetails::MakeInstance ) )
175 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "GameplayEffectModifierMagnitude", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FGameplayEffectModifierMagnitudeDetails::MakeInstance ) )
176 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "GameplayCueTag", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FGameplayCueTagDetails::MakeInstance ) )
177 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "GameplayModEvaluationChannelSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FGameplayModEvaluationChannelSettingsDetails::MakeInstance ) )
178 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "AttributeBasedFloat", FOnGetPropertyTypeCustomizationInstance::CreateStatic( &FAttributeBasedFloatDetails::MakeInstance ) )
180 Вызывает PropertyModule.RegisterCustomClassLayout( "AttributeSet", FOnGetDetailCustomizationInstance::CreateStatic( &FAttributeDetails::MakeInstance ) )
181 Вызывает PropertyModule.RegisterCustomClassLayout( "GameplayEffect", FOnGetDetailCustomizationInstance::CreateStatic( &FGameplayEffectDetails::MakeInstance ) )
183 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
185   Вызывает SettingsModule->RegisterSettings("Project", "Project", "Gameplay Effect Parents", NSLOCTEXT("GameplayAbilitiesEditorModule", "GameplayEffectParentName", "Gameplay Effect Parents"), NSLOCTEXT("GameplayAbilitiesEditorModule", "GameplayEffectParentNameDesc", "Data Driven way of specifying common parent Gameplay Effect classes that are accessible through File menu"), GetMutableDefault<UGameplayEffectCreationMenu>() )
191   Вызывает GetDefault<UGameplayEffectCreationMenu>()->AddMenuExtensions()
195 Записывает в GameplayAbilitiesGraphPanelPinFactory значение MakeShareable(new FGameplayAbilitiesGraphPanelPinFactory())
196 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(GameplayAbilitiesGraphPanelPinFactory)
199 Объявляет — UGameplayTagsManager& GameplayTagsManager = UGameplayTagsManager::Get();
200 Записывает в GameplayTagTreeChangedDelegateHandle значение IGameplayTagsModule::OnGameplayTagTreeChanged.AddStatic(&FGameplayAbilitiesEditorModule::GameplayTagTreeChanged)
203 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( FName(TEXT("GameplayCueApp")), FOnSpawnTab::CreateRaw(this, &FGameplayAbilitiesEditorModule::SpawnGameplayCueEditorTab)) .SetDisplayName(NSLOCTEXT("GameplayAbilitiesEditorModule", "GameplayCueTabTitle", "GameplayCue Editor")) .SetTooltipText(NSLOCTEXT("GameplayAbilitiesEditorModule", "GameplayCueTooltipText", "Open GameplayCue Editor tab.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory()) .SetIcon(FSlateIcon(FGameplayAbilitiesEditorStyleSet::Get().GetStyleSetName(), "GameplayCueEditor_Small"))
209 Вызывает ApplyGameplayModEvaluationChannelAliasesToEnumMetadata()
211 Ветка препроцессора — #if WITH_RELOAD
213   Если (IsReloadActive() && FSlateApplication::IsInitialized())
215     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>( TEXT("LevelEditor") );
216     Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
217     Вызывает LevelEditorTabManager->TryInvokeTab(FName("GameplayCueApp"))
221 Вызывает IGameplayAbilitiesModule::Get().CallOrRegister_OnAbilitySystemGlobalsReady(FSimpleMulticastDelegate::FDelegate::CreateLambda([] { FGameplayAbilitiesEditorModule::RegisterDebuggingCallbacks(); }))
226 Вызывает FReimportManager::Instance()->OnPostReimport().AddLambda([](UObject* InObject, bool b){ UCurveTable::InvalidateAllCachedCurves(); })
228 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
229 Записывает в TrackEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(FGameplayCueTrackEditor::CreateTrackEditor))
230 Вызывает SequencerModule.RegisterChannelInterface<FMovieSceneGameplayCueChannel>()
```

<a id="sym-618356"></a>

## IMPLEMENT_MODULE::__anonfc7c6da80102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 221 · function

```
IMPLEMENT_MODULE::__anonfc7c6da80102
```

Лямбда AST · строки 221–223

```
221 Захват лямбды — []
222 Вызывает FGameplayAbilitiesEditorModule::RegisterDebuggingCallbacks()
```

<a id="sym-618357"></a>

## IMPLEMENT_MODULE::__anonfc7c6da80202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 226 · function

```
IMPLEMENT_MODULE::__anonfc7c6da80202(UObject* InObject, bool b)
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — []
226 Вызывает UCurveTable::InvalidateAllCachedCurves()
```

<a id="sym-618358"></a>

## FGameplayAbilitiesEditorModule::HandleNotify_OpenAssetInEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 233 · function

```
void FGameplayAbilitiesEditorModule::HandleNotify_OpenAssetInEditor(FString AssetName,int AssetType)
```

AST · строки 233–248

```
236 Если (AssetType == 0)
238   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
239   Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
240   Вызывает LevelEditorTabManager->TryInvokeTab(FName("GameplayCueApp"))
244 Если (GameplayCueEditor.IsValid())
246   Вызывает GameplayCueEditor.Pin()->HandleNotify_OpenAssetInEditor(AssetName, AssetType)
```

<a id="sym-618359"></a>

## FGameplayAbilitiesEditorModule::HandleNotify_FindAssetInEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 250 · function

```
void FGameplayAbilitiesEditorModule::HandleNotify_FindAssetInEditor(FString AssetName,int AssetType)
```

AST · строки 250–265

```
253 Если (AssetType == 0)
255   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
256   Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
257   Вызывает LevelEditorTabManager->TryInvokeTab(FName("GameplayCueApp"))
261 Если (GameplayCueEditor.IsValid())
263   Вызывает GameplayCueEditor.Pin()->HandleNotify_FindAssetInEditor(AssetName, AssetType)
```

<a id="sym-618360"></a>

## FGameplayAbilitiesEditorModule::RegisterDebuggingCallbacks

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 267 · function

```
void FGameplayAbilitiesEditorModule::RegisterDebuggingCallbacks()
```

AST · строки 267–277

```
270 Вызывает UAbilitySystemGlobals::Get().AbilityOpenAssetInEditorCallbacks.AddLambda([](FString AssetName, int AssetType) { ((FGameplayAbilitiesEditorModule *)&IGameplayAbilitiesEditorModule::Get())->HandleNotify_OpenAssetInEditor(AssetName, AssetType); })
274 Вызывает UAbilitySystemGlobals::Get().AbilityFindAssetInEditorCallbacks.AddLambda([](FString AssetName, int AssetType) { ((FGameplayAbilitiesEditorModule *)&IGameplayAbilitiesEditorModule::Get())->HandleNotify_FindAssetInEditor(AssetName, AssetType); })
```

<a id="sym-618361"></a>

## FGameplayAbilitiesEditorModule::RegisterDebuggingCallbacks::__anonfc7c6da80302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 270 · function

```
FGameplayAbilitiesEditorModule::RegisterDebuggingCallbacks::__anonfc7c6da80302(FString AssetName, int AssetType)
```

Лямбда AST · строки 270–272

```
270 Захват лямбды — []
271 Вызывает ((FGameplayAbilitiesEditorModule *)&IGameplayAbilitiesEditorModule::Get())->HandleNotify_OpenAssetInEditor(AssetName, AssetType)
```

<a id="sym-618362"></a>

## FGameplayAbilitiesEditorModule::RegisterDebuggingCallbacks::__anonfc7c6da80402

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 274 · function

```
FGameplayAbilitiesEditorModule::RegisterDebuggingCallbacks::__anonfc7c6da80402(FString AssetName, int AssetType)
```

Лямбда AST · строки 274–276

```
274 Захват лямбды — []
275 Вызывает ((FGameplayAbilitiesEditorModule *)&IGameplayAbilitiesEditorModule::Get())->HandleNotify_FindAssetInEditor(AssetName, AssetType)
```

<a id="sym-618363"></a>

## FGameplayAbilitiesEditorModule::GameplayTagTreeChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 279 · function

```
void FGameplayAbilitiesEditorModule::GameplayTagTreeChanged()
```

AST · строки 279–285

```
281 Если (FBlueprintActionDatabase* BAD = FBlueprintActionDatabase::TryGet())
283   Вызывает BAD->RefreshClassActions(UK2Node_GameplayCueEvent::StaticClass())
```

<a id="sym-618364"></a>

## FGameplayAbilitiesEditorModule::ShutdownModule

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 287 · function

```
void FGameplayAbilitiesEditorModule::ShutdownModule()
```

AST · строки 287–333

```
289 Если (FSlateApplication::IsInitialized())
291   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner( FName(TEXT("GameplayCueApp")) )
293   Если (GameplayCueEditorTab.IsValid())
295     Вызывает GameplayCueEditorTab.Pin()->RequestCloseTab()
300 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
302   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
303   Вызывает PropertyModule.UnregisterCustomClassLayout("GameplayEffect")
304   Вызывает PropertyModule.UnregisterCustomClassLayout("AttributeSet")
306   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("AttributeBasedFloat")
307   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("GameplayModEvaluationChannelSettings")
308   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("GameplayCueTag")
309   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("GameplayEffectModifierMagnitude")
310   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("GameplayEffectExecutionDefinition")
311   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("GameplayEffectExecutionScopedModifierInfo")
312   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("GameplayTagBlueprintPropertyMapping")
313   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("ScalableFloat")
314   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("GameplayAttribute")
318 Если (GameplayAbilitiesGraphPanelPinFactory.IsValid())
320   Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(GameplayAbilitiesGraphPanelPinFactory)
321   Вызывает GameplayAbilitiesGraphPanelPinFactory.Reset()
324 Если ( UObjectInitialized() && IGameplayTagsModule::IsAvailable() )
326   Вызывает IGameplayTagsModule::OnGameplayTagTreeChanged.Remove(GameplayTagTreeChangedDelegateHandle)
329 Если (ISequencerModule* SequencerModulePtr = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer"))
331   Вызывает SequencerModulePtr->UnRegisterTrackEditor(TrackEditorHandle)
```

<a id="sym-618365"></a>

## FGameplayAbilitiesEditorModule::SpawnGameplayCueEditorTab

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 336 · function

```
TSharedRef<SDockTab> FGameplayAbilitiesEditorModule::SpawnGameplayCueEditorTab(const FSpawnTabArgs & Args)
```

AST · строки 336–343

```
338 Возвращает SAssignNew(GameplayCueEditorTab, SDockTab) .TabRole(ETabRole::NomadTab) [ SummonGameplayCueEditorUI().ToSharedRef() ]
```

<a id="sym-618366"></a>

## FGameplayAbilitiesEditorModule::SummonGameplayCueEditorUI

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 346 · function

```
TSharedPtr<SWidget> FGameplayAbilitiesEditorModule::SummonGameplayCueEditorUI()
```

AST · строки 346–357

```
348 Объявляет — TSharedPtr<SWidget> ReturnWidget;
349 Если ( IsInGameThread() )
351   Объявляет — TSharedPtr<SGameplayCueEditor> SharedPtr = SNew(SGameplayCueEditor);
352   Записывает в ReturnWidget значение SharedPtr
353   Записывает в GameplayCueEditor значение SharedPtr
355 Возвращает ReturnWidget
```

<a id="sym-618367"></a>

## RecompileGameplayAbilitiesEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 359 · function

```
void RecompileGameplayAbilitiesEditor(const TArray<FString> & Args)
```

AST · строки 359–377

```
361 Вызывает GWarn->BeginSlowTask( NSLOCTEXT("GameplayAbilities", "BeginRecompileGameplayAbilitiesTask", "Recompiling GameplayAbilitiesEditor Module..."), true)
363 Объявляет — IHotReloadInterface* HotReload = IHotReloadInterface::GetPtr();
364 Если (HotReload != nullptr)
366   Объявляет — TArray< UPackage* > PackagesToRebind;
367   Объявляет — UPackage* Package = FindPackage( NULL, TEXT("/Script/GameplayAbilitiesEditor"));
368   Если ( Package != NULL )
370     Вызывает PackagesToRebind.Add( Package )
373   Вызывает HotReload->RebindPackages(PackagesToRebind, EHotReloadFlags::WaitForCompletion, *GLog)
376 Вызывает GWarn->EndSlowTask()
```

<a id="sym-618368"></a>

## FGameplayAbilitiesEditorModule::ApplyGameplayModEvaluationChannelAliasesToEnumMetadata

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesEditorModule.cpp, строка 385 · function

```
void FGameplayAbilitiesEditorModule::ApplyGameplayModEvaluationChannelAliasesToEnumMetadata()
```

AST · строки 385–429

```
387 Объявляет — UAbilitySystemGlobals* AbilitySystemGlobalsCDO = UAbilitySystemGlobals::StaticClass()->GetDefaultObject<UAbilitySystemGlobals>();
388 Объявляет — const UEnum* EvalChannelEnum = StaticEnum<EGameplayModEvaluationChannel>();
389 Если (ensure(EvalChannelEnum) && ensure(AbilitySystemGlobalsCDO))
391   Объявляет — const TCHAR* DisplayNameMeta = TEXT("DisplayName");
392   Объявляет — const TCHAR* HiddenMeta = TEXT("Hidden");
393   Объявляет — const TCHAR* UnusedMeta = TEXT("Unused");
395   Объявляет — const int32 NumEnumValues = EvalChannelEnum->NumEnums();
398   Цикл — for (int32 EnumValIdx = 0; EnumValIdx < NumEnumValues; ++EnumValIdx)
400     Вызывает EvalChannelEnum->SetMetaData(HiddenMeta, TEXT(""), EnumValIdx)
401     Вызывает EvalChannelEnum->SetMetaData(DisplayNameMeta, UnusedMeta, EnumValIdx)
405   Если (AbilitySystemGlobalsCDO->ShouldAllowGameplayModEvaluationChannels())
407     Объявляет — const int32 MaxChannelVal = static_cast<int32>(EGameplayModEvaluationChannel::Channel_MAX);
408     Цикл — for (int32 AliasIdx = 0; AliasIdx < MaxChannelVal; ++AliasIdx)
410       Объявляет — const FName& Alias = AbilitySystemGlobalsCDO->GetGameplayModEvaluationChannelAlias(AliasIdx);
411       Если (!Alias.IsNone())
413         Вызывает EvalChannelEnum->RemoveMetaData(HiddenMeta, AliasIdx)
414         Вызывает EvalChannelEnum->SetMetaData(DisplayNameMeta, *Alias.ToString(), AliasIdx)
418   Иначе
421     Объявляет — const UEnum* AttributeBasedFloatCalculationTypeEnum = StaticEnum<EAttributeBasedFloatCalculationType>();
422     Если (ensure(AttributeBasedFloatCalculationTypeEnum))
424       Объявляет — const int32 ChannelBasedCalcIdx = AttributeBasedFloatCalculationTypeEnum->GetIndexByValue(static_cast<int64>(EAttributeBasedFloatCalculationType::AttributeMagnitudeEvaluatedUpToChannel));
425       Вызывает AttributeBasedFloatCalculationTypeEnum->SetMetaData(HiddenMeta, TEXT(""), ChannelBasedCalcIdx)
```

<a id="sym-618369"></a>

## FGameplayAbilitiesGraphPanelPinFactory::CreatePin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilitiesGraphPanelPinFactory.h, строка 15 · function

```
TSharedPtr<class SGraphPin> FGameplayAbilitiesGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

AST · строки 15–22

```
17 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct && InPin->PinType.PinSubCategoryObject == FGameplayAttribute::StaticStruct())
19   Возвращает SNew(SGameplayAttributeGraphPin, InPin)
21 Возвращает NULL
```

<a id="sym-618370"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityAudit.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGameplayAbilityAudit,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-618371"></a>

## GameplayAbilityAudit::GatherAllGraphsIncludingMacros

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityAudit.cpp, строка 33 · function

```
TArray<UEdGraph * > GameplayAbilityAudit::GatherAllGraphsIncludingMacros(const UBlueprint & LoadedInstance)
```

AST · строки 33–56

```
35 Объявляет — TArray<UEdGraph*> AllGraphs;
36 Вызывает LoadedInstance.GetAllGraphs(AllGraphs)
39 Цикл — for (int Index = 0; Index < AllGraphs.Num(); ++Index)
41   Объявляет — UEdGraph* Graph = AllGraphs[Index];
43   Объявляет — TArray<UK2Node_MacroInstance*> Macros;
44   Вызывает Graph->GetNodesOfClass(Macros)
45   Перебор — for (const UK2Node_MacroInstance* Macro : Macros)
47     Объявляет — UEdGraph* MacroGraph = Macro->GetMacroGraph();
48     Если (MacroGraph)
50       Вызывает AllGraphs.AddUnique(MacroGraph)
55 Возвращает AllGraphs
```

<a id="sym-618372"></a>

## FGameplayAbilityAuditRow::FillDataFromGameplayAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityAudit.cpp, строка 60 · function

```
void FGameplayAbilityAuditRow::FillDataFromGameplayAbility(const UGameplayAbility & GameplayAbility)
```

AST с фрагментами · строки 60–126

```
62 Объявляет — const FName NAME_ShouldAbilityRespondToEvent = FName(TEXT("K2_ShouldAbilityRespondToEvent"));
63 Объявляет — const FName NAME_ActivateAbility = FName(TEXT("K2_ActivateAbility"));
64 Объявляет — const FName NAME_ActivateAbilityFromEvent = FName(TEXT("K2_ActivateAbilityFromEvent"));
65 Объявляет — const FName NAME_CanActivateAbility = FName(TEXT("K2_CanActivateAbility"));
67 Объявляет — FGameplayAbilityAuditRow& AuditRow = *this;
70 Объявляет — auto ImplementedInBlueprint = [](const UFunction* Func) -> bool { return Func && ensure(Func->GetOuter()) && Func->GetOuter()->IsA(UBlueprintGeneratedClass::StaticClass()); };
75 Записывает в AuditRow.bOverridesShouldAbilityRespondToEvent значение ImplementedInBlueprint(GameplayAbility.FindFunction(NAME_ShouldAbilityRespondToEvent))
76 Записывает в AuditRow.bOverridesCanActivate значение ImplementedInBlueprint(GameplayAbility.FindFunction(NAME_CanActivateAbility))
77 Если (ImplementedInBlueprint(GameplayAbility.FindFunction(NAME_ActivateAbility)))
79   Записывает в AuditRow.ActivationPath значение EGameplayAbilityActivationPath::Blueprint
81 Иначе
81   Если (ImplementedInBlueprint(GameplayAbility.FindFunction(NAME_ActivateAbilityFromEvent)))
83     Записывает в AuditRow.ActivationPath значение EGameplayAbilityActivationPath::FromEvent
86 Если (const UGameplayEffect* TheCostGE = GameplayAbility.GetCostGameplayEffect())
88   Записывает в AuditRow.CostGE значение TheCostGE->GetClass()->GetFName()
90 Если (const UGameplayEffect* TheCooldownGE = GameplayAbility.GetCooldownGameplayEffect())
92   Записывает в AuditRow.CooldownGE значение TheCooldownGE->GetClass()->GetFName()
96 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FProperty* AbilityTagsProperty = UGameplayAbility::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UGameplayAbility, AbilityTags));
98 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for (TPropertyValueIterator<FStructProperty> It(GameplayAbility.GetClass(), &GameplayAbility);
99 Операция — It
99 Фрагмент с неоднозначным синтаксисом — ++It)
101 Объявляет — const bool bIsTagContainer = It.Key()->SameType(AbilityTagsProperty);
102 Если (!bIsTagContainer)
104   Переходит к следующей итерации — continue;
107 Если (const FGameplayTagContainer* TagContainer = reinterpret_cast<const FGameplayTagContainer*>(It.Value()))
109   Перебор — for (const FGameplayTag& GameplayTag : *TagContainer)
111     Вызывает AuditRow.ReferencedTags.Emplace(GameplayTag.GetTagName())
117 Перебор — for (const FGameplayTag& GameplayTag : GameplayAbility.GetAssetTags())
119   Вызывает AuditRow.AssetTags.Emplace(GameplayTag.GetTagName())
122 Записывает в AuditRow.InstancingPolicy значение GameplayAbility.GetInstancingPolicy()
123 Записывает в AuditRow.NetExecutionPolicy значение GameplayAbility.GetNetExecutionPolicy()
124 Записывает в AuditRow.NetSecurityPolicy значение GameplayAbility.GetNetSecurityPolicy()
125 Записывает в AuditRow.ReplicationPolicy значение GameplayAbility.GetReplicationPolicy()
```

<a id="sym-618373"></a>

## FGameplayAbilityAuditRow::FillDataFromGameplayAbility::__anonc521ba2a0102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityAudit.cpp, строка 71 · function

```
bool FGameplayAbilityAuditRow::FillDataFromGameplayAbility::__anonc521ba2a0102(const UFunction* Func)
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — []
72 Возвращает Func && ensure(Func->GetOuter()) && Func->GetOuter()->IsA(UBlueprintGeneratedClass::StaticClass())
```

<a id="sym-618374"></a>

## FGameplayAbilityAuditRow::FillDataFromGameplayAbilityBlueprint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityAudit.cpp, строка 131 · function

```
void FGameplayAbilityAuditRow::FillDataFromGameplayAbilityBlueprint(const UBlueprint & GameplayAbilityBlueprint)
```

AST · строки 131–196

```
133 Объявляет — const FName NAME_CheckCost = FName(TEXT("K2_CheckAbilityCost"));
134 Объявляет — const FName NAME_CommitAbility = FName(TEXT("K2_CommitAbility"));
135 Объявляет — const FName NAME_EndAbility = FName(TEXT("K2_EndAbility"));
136 Объявляет — const FName NAME_EndAbilityLocally = FName(TEXT("K2_EndAbilityLocally"));
138 Объявляет — FGameplayAbilityAuditRow& AuditRow = *this;
141 Объявляет — TArray<UEdGraph*> AllGraphs = GameplayAbilityAudit::GatherAllGraphsIncludingMacros(GameplayAbilityBlueprint);
144 Объявляет — TArray<UK2Node_CallFunction*> CallFunctionNodes;
145 Объявляет — TArray<UK2Node_BaseAsyncTask*> AsyncNodes;
146 Объявляет — TArray<UK2Node_VariableSet*> SetVariableNodes;
147 Перебор — for (const UEdGraph* Graph : AllGraphs)
149   Вызывает Graph->GetNodesOfClass<UK2Node_CallFunction>(CallFunctionNodes)
150   Вызывает Graph->GetNodesOfClass<UK2Node_BaseAsyncTask>(AsyncNodes)
151   Вызывает Graph->GetNodesOfClass<UK2Node_VariableSet>(SetVariableNodes)
155 Объявляет — bool bHasCommitAbility = false;
156 Объявляет — bool bHasCheckCost = false;
157 Объявляет — TArray<FName> FunctionNames;
158 Перебор — for (const UK2Node_CallFunction* FunctionNode : CallFunctionNodes)
160   Если (FunctionNode->IsNodePure())
162     Переходит к следующей итерации — continue;
165   Объявляет — const FName FunctionName = FunctionNode->GetFunctionName();
166   Записывает в AuditRow.bChecksCostManually значение AuditRow.bChecksCostManually || (FunctionName == NAME_CheckCost)
167   Записывает в AuditRow.bCommitAbility значение AuditRow.bCommitAbility || (FunctionName == NAME_CommitAbility)
169   Если (FunctionName == NAME_EndAbilityLocally)
171     Обновляет AuditRow.EndAbility операцией |= с EGameplayAbilityEndInBlueprints::EndAbilityLocally
173   Иначе
173     Если (FunctionName == NAME_EndAbility)
175       Обновляет AuditRow.EndAbility операцией |= с EGameplayAbilityEndInBlueprints::EndAbility
177     Иначе
179       Вызывает AuditRow.Functions.AddUnique(FunctionName)
184 Перебор — for (const UK2Node_BaseAsyncTask* AsyncNode : AsyncNodes)
186   Объявляет — const FText NodeTitle = AsyncNode->GetNodeTitle(ENodeTitleType::ListView);
187   Вызывает AuditRow.AsyncTasks.AddUnique(NodeTitle.ToString())
191 Перебор — for (const UK2Node_VariableSet* SetVarNode : SetVariableNodes)
193   Объявляет — const FName VarName = SetVarNode->GetVarName();
194   Вызывает AuditRow.MutatedVariables.AddUnique(VarName)
```

<a id="sym-618375"></a>

## MenuExtension_GameplayAbilityBlueprintAudit::CreateAssetForDataTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityAudit.cpp, строка 202 · function

```
UDataTable * MenuExtension_GameplayAbilityBlueprintAudit::CreateAssetForDataTable()
```

AST · строки 202–217

```
204 Объявляет — const FString PackagePathSuggestion = FString(TEXT("/Game/GameplayAbilityAudit"));
206 Объявляет — FString PackageName, Name;
207 Вызывает IAssetTools::Get().CreateUniqueAssetName(PackagePathSuggestion, TEXT(""), PackageName, Name)
208 Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
210 Объявляет — UDataTable* NewTable = Cast<UDataTable>(IAssetTools::Get().CreateAsset(Name, PackagePath, UDataTable::StaticClass(), nullptr));
211 Если (!NewTable)
213   Вызывает UE_LOGF(LogGameplayAbilityAudit, Error, "Could not create %ls/%ls", *PackageName, *Name)
216 Возвращает NewTable
```

<a id="sym-618376"></a>

## MenuExtension_GameplayAbilityBlueprintAudit::ExecuteActionGameplayAbilityAudit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityAudit.cpp, строка 222 · function

```
void MenuExtension_GameplayAbilityBlueprintAudit::ExecuteActionGameplayAbilityAudit(UScriptStruct & RowStruct,const FToolMenuContext & InContext)
```

AST · строки 222–260

```
224 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
227 Объявляет — UDataTable* DataTable = CreateAssetForDataTable();
228 Записывает в DataTable->RowStruct значение &RowStruct
231 Объявляет — TUniquePtr<uint8[]> NewRawRowData{ new uint8[RowStruct.GetStructureSize()] };
232 Объявляет — FGameplayAbilityAuditRow* AuditRow = reinterpret_cast<FGameplayAbilityAuditRow*>(NewRawRowData.Get());
233 Вызывает check(AuditRow)
236 Перебор — for (UBlueprint* LoadedInstance : Context->LoadSelectedObjects<UBlueprint>())
238   Если (!LoadedInstance)
240     Вызывает UE_LOGF(LogGameplayAbilityAudit, Error, "LoadSelectedObject failed on a Selected UBlueprint Instance.  This should not be possible.")
241     Вызывает UE_DEBUG_BREAK()
242     Переходит к следующей итерации — continue;
246   Вызывает RowStruct.InitializeStruct(AuditRow)
249   Если (const UGameplayAbility* GameplayAbility = LoadedInstance->GeneratedClass ? Cast<UGameplayAbility>(LoadedInstance->GeneratedClass->GetDefaultObject()) : nullptr)
251     Вызывает AuditRow->FillDataFromGameplayAbilityBlueprint(*LoadedInstance)
252     Вызывает AuditRow->FillDataFromGameplayAbility(*GameplayAbility)
254     Вызывает DataTable->AddRow(LoadedInstance->GetFName(), *AuditRow)
259 Вызывает IContentBrowserSingleton::Get().SyncBrowserToAssets(TArray<UObject*>{ DataTable })
```

<a id="sym-618377"></a>

## MenuExtension_GameplayAbilityBlueprintAudit::GetValidRowMatchScore

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityAudit.cpp, строка 263 · function

```
int MenuExtension_GameplayAbilityBlueprintAudit::GetValidRowMatchScore(const UScriptStruct & Struct)
```

AST · строки 263–286

```
265 Объявляет — const UScriptStruct* AuditRowStruct = FGameplayAbilityAuditRow::StaticStruct();
266 Объявляет — int InheritanceDepth = -1;
269 Объявляет — const bool bBasedOnAuditRow = AuditRowStruct && Struct.IsChildOf(AuditRowStruct);
270 Объявляет — const bool bValidStruct = bBasedOnAuditRow && (Struct.GetOutermost() != GetTransientPackage());
271 Если (bValidStruct)
277   Объявляет — const UStruct* CurrentStruct = &Struct;
278   Цикл с условием — while (CurrentStruct)
280     Записывает в CurrentStruct значение CurrentStruct->GetSuperStruct()
281     Операция — ++InheritanceDepth
285 Возвращает InheritanceDepth
```

<a id="sym-618378"></a>

## MenuExtension_GameplayAbilityBlueprintAudit::FindBestAuditRowStruct

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityAudit.cpp, строка 289 · function

```
UScriptStruct & MenuExtension_GameplayAbilityBlueprintAudit::FindBestAuditRowStruct()
```

Границы Ctags · строки 289–313

```
291 Объявляет — UScriptStruct* BestAuditRowStruct = nullptr;
292 Объявляет — int BestScore = -1;
294 Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
296   Объявляет — UScriptStruct* Struct = *It;
297   Объявляет — const int Score = Struct ? GetValidRowMatchScore(*Struct) : -1;
298   Если (Score > BestScore)
300     Записывает в BestAuditRowStruct значение Struct
301     Записывает в BestScore значение Score
306 Если (!BestAuditRowStruct)
308   Записывает в BestAuditRowStruct значение FGameplayAbilityAuditRow::StaticStruct()
311 Вызывает UE_LOGF(LogGameplayAbilityAudit, Log, "Selected %ls as the best Gameplay Ability Audit Functionality", *GetNameSafe(BestAuditRowStruct))
312 Возвращает *BestAuditRowStruct
```

<a id="sym-618379"></a>

## MenuExtension_GameplayAbilityBlueprintAudit::__anonc521ba2a0202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityAudit.cpp, строка 317 · function

```
MenuExtension_GameplayAbilityBlueprintAudit::__anonc521ba2a0202()
```

Лямбда AST · строки 317–362

```
316 Захват лямбды — []
318 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { // Let's figure out the best struct to use for the audit functionality...
					UScriptStruct& BestAuditRowStruct = FindBestAuditRowStruct();
					FNewToolMenuSectionDelegate MenuCreator = FNewToolMenuSectionDelegate::CreateLambda([&BestAuditRowStruct](FToolMenuSection& InSection)
						{
							// Since we're registered to execute on any UBlueprint, we need to ensure we've selected a Gameplay Ability Blueprint
							UContentBrowserAssetContextMenuContext* ContentBrowserContext = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
							if (ContentBrowserContext)
							{
								bool bPassesClassFilter = false;
								for (const FAssetData& AssetData : ContentBrowserContext->GetSelectedAssetsOfType(UBlueprint::StaticClass()))
								{
									if (TSubclassOf<UBlueprint> AssetClass = AssetData.GetClass())
									{
										if (const UClass* BlueprintParentClass = UBlueprint::GetBlueprintParentClassFromAssetTags(AssetData))
										{
											bPassesClassFilter |= BlueprintParentClass->IsChildOf(UGameplayAbility::StaticClass());
										}
									}
								}

								// We aren't a BP that generates a class derived from UGameplayAbility if (!bPassesClassFilter) { return; } } const TAttribute<FText> Label = LOCTEXT("GameplayAbilityBlueprint_ExecuteActionGameplayAbilityAudit", "Audit Gameplay Abilities"); const TAttribute<FText> ToolTip = LOCTEXT("GameplayAbilityBlueprint_ExecuteActionGameplayAbilityAuditTooltip", "Export data for selected abilities into a DataTable"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Audit"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda([&BestAuditRowStruct](const FToolMenuContext& InContext) { ExecuteActionGameplayAbilityAudit(BestAuditRowStruct, InContext); }); InSection.AddMenuEntry(TEXT("GameplayAbilityBlueprint_ExecuteGameplayAbilityActionAudit"), Label, ToolTip, Icon, UIAction); }); FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); // Gameplay Ability Assets are Blueprint Assets (and aren't necessarily UGameplayAbilityBlueprints) UToolMenu* BPMenu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UBlueprint::StaticClass()); BPMenu->FindOrAddSection("GetAssetActions").AddDynamicEntry(NAME_None, MenuCreator); }))
```

<a id="sym-618380"></a>

## MenuExtension_GameplayAbilityBlueprintAudit::__anonc521ba2a0202::__anonc521ba2a0302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityAudit.cpp, строка 319 · function

```
MenuExtension_GameplayAbilityBlueprintAudit::__anonc521ba2a0202::__anonc521ba2a0302()
```

Лямбда AST · строки 319–361

```
318 Захват лямбды — []
321 Объявляет — UScriptStruct& BestAuditRowStruct = FindBestAuditRowStruct();
322 Объявляет — FNewToolMenuSectionDelegate MenuCreator = FNewToolMenuSectionDelegate::CreateLambda([&BestAuditRowStruct](FToolMenuSection& InSection) { // Since we're registered to execute on any UBlueprint, we need to ensure we've selected a Gameplay Ability Blueprint UContentBrowserAssetContextMenuContext* ContentBrowserContext = InSection.FindContext<UContentBrowserAssetContextMenuContext>(); if (ContentBrowserContext) { bool bPassesClassFilter = false; for (const FAssetData& AssetData : ContentBrowserContext->GetSelectedAssetsOfType(UBlueprint::StaticClass())) { if (TSubclassOf<UBlueprint> AssetClass = AssetData.GetClass()) { if (const UClass* BlueprintParentClass = UBlueprint::GetBlueprintParentClassFromAssetTags(AssetData)) { bPassesClassFilter |= BlueprintParentClass->IsChildOf(UGameplayAbility::StaticClass()); } } } // We aren't a BP that generates a class derived from UGameplayAbility if (!bPassesClassFilter) { return; } } const TAttribute<FText> Label = LOCTEXT("GameplayAbilityBlueprint_ExecuteActionGameplayAbilityAudit", "Audit Gameplay Abilities"); const TAttribute<FText> ToolTip = LOCTEXT("GameplayAbilityBlueprint_ExecuteActionGameplayAbilityAuditTooltip", "Export data for selected abilities into a DataTable"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Audit"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda([&BestAuditRowStruct](const FToolMenuContext& InContext) { ExecuteActionGameplayAbilityAudit(BestAuditRowStruct, InContext); }); InSection.AddMenuEntry(TEXT("GameplayAbilityBlueprint_ExecuteGameplayAbilityActionAudit"), Label, ToolTip, Icon, UIAction); });
356 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
359 Объявляет — UToolMenu* BPMenu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UBlueprint::StaticClass());
360 Вызывает BPMenu->FindOrAddSection("GetAssetActions").AddDynamicEntry(NAME_None, MenuCreator)
```

<a id="sym-618381"></a>

## MenuExtension_GameplayAbilityBlueprintAudit::__anonc521ba2a0202::__anonc521ba2a0302::__anonc521ba2a0402

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityAudit.cpp, строка 323 · function

```
MenuExtension_GameplayAbilityBlueprintAudit::__anonc521ba2a0202::__anonc521ba2a0302::__anonc521ba2a0402(FToolMenuSection& InSection)
```

Лямбда AST · строки 323–354

```
322 Захват лямбды — [&BestAuditRowStruct]
325 Объявляет — UContentBrowserAssetContextMenuContext* ContentBrowserContext = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
326 Если (ContentBrowserContext)
328   Объявляет — bool bPassesClassFilter = false;
329   Перебор — for (const FAssetData& AssetData : ContentBrowserContext->GetSelectedAssetsOfType(UBlueprint::StaticClass()))
331     Если (TSubclassOf<UBlueprint> AssetClass = AssetData.GetClass())
333       Если (const UClass* BlueprintParentClass = UBlueprint::GetBlueprintParentClassFromAssetTags(AssetData))
335         Обновляет bPassesClassFilter операцией |= с BlueprintParentClass->IsChildOf(UGameplayAbility::StaticClass())
341   Если (!bPassesClassFilter)
343     Завершает вызов без значения
347 Объявляет — const TAttribute<FText> Label = LOCTEXT("GameplayAbilityBlueprint_ExecuteActionGameplayAbilityAudit", "Audit Gameplay Abilities");
348 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("GameplayAbilityBlueprint_ExecuteActionGameplayAbilityAuditTooltip", "Export data for selected abilities into a DataTable");
349 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Audit");
351 Объявляет — FToolUIAction UIAction;
352 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([&BestAuditRowStruct](const FToolMenuContext& InContext) { ExecuteActionGameplayAbilityAudit(BestAuditRowStruct, InContext); })
353 Вызывает InSection.AddMenuEntry(TEXT("GameplayAbilityBlueprint_ExecuteGameplayAbilityActionAudit"), Label, ToolTip, Icon, UIAction)
```

<a id="sym-618382"></a>

## MenuExtension_GameplayAbilityBlueprintAudit::__anonc521ba2a0202::__anonc521ba2a0302::__anonc521ba2a0402::__anonc521ba2a0502

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityAudit.cpp, строка 352 · function

```
MenuExtension_GameplayAbilityBlueprintAudit::__anonc521ba2a0202::__anonc521ba2a0302::__anonc521ba2a0402::__anonc521ba2a0502(const FToolMenuContext& InContext)
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — [&BestAuditRowStruct]
352 Вызывает ExecuteActionGameplayAbilityAudit(BestAuditRowStruct, InContext)
```

<a id="sym-618383"></a>

## UGameplayAbilityGraph::UGameplayAbilityGraph

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityGraph.cpp, строка 12 · function

```
UGameplayAbilityGraph::UGameplayAbilityGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-618384"></a>

## UGameplayAbilityGraphSchema::UGameplayAbilityGraphSchema

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityGraphSchema.cpp, строка 10 · function

```
UGameplayAbilityGraphSchema::UGameplayAbilityGraphSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-618385"></a>

## UGameplayAbilityGraphSchema::SpawnVariableGetNode

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityGraphSchema.cpp, строка 15 · function

```
UK2Node_VariableGet * UGameplayAbilityGraphSchema::SpawnVariableGetNode(const FVector2D GraphPosition,class UEdGraph * ParentGraph,FName VariableName,UStruct * Source) const
```

Возвращает результат Super::SpawnVariableGetNode с аргументами GraphPosition, ParentGraph, VariableName, Source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает Super::SpawnVariableGetNode(GraphPosition, ParentGraph, VariableName, Source)
```

<a id="sym-618386"></a>

## UGameplayAbilityGraphSchema::SpawnVariableSetNode

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayAbilityGraphSchema.cpp, строка 20 · function

```
UK2Node_VariableSet * UGameplayAbilityGraphSchema::SpawnVariableSetNode(const FVector2D GraphPosition,class UEdGraph * ParentGraph,FName VariableName,UStruct * Source) const
```

Возвращает результат Super::SpawnVariableSetNode с аргументами GraphPosition, ParentGraph, VariableName, Source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает Super::SpawnVariableSetNode(GraphPosition, ParentGraph, VariableName, Source)
```

<a id="sym-618387"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogGameplayCueDetails)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-618388"></a>

## FGameplayCueTagDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.cpp, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> FGameplayCueTagDetails::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShareable(new FGameplayCueTagDetails())
```

<a id="sym-618389"></a>

## FGameplayCueTagDetails::GetTagText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.cpp, строка 26 · function

```
FText FGameplayCueTagDetails::GetTagText() const
```

AST · строки 26–36

```
28 Объявляет — FString Str;
29 Объявляет — FGameplayTag* TagPtr = GetTag();
30 Если (TagPtr && TagPtr->IsValid())
32   Записывает в Str значение TagPtr->GetTagName().ToString()
35 Возвращает FText::FromString(Str)
```

<a id="sym-618390"></a>

## FGameplayCueTagDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.cpp, строка 39 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FGameplayCueTagDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 39–60

```
41 Объявляет — uint32 NumChildren = 0;
42 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
44 Записывает в GameplayTagProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayCueTag,GameplayCueTag))
46 Объявляет — FSimpleDelegate OnTagChanged = FSimpleDelegate::CreateSP(this, &FGameplayCueTagDetails::OnPropertyValueChanged);
47 Вызывает GameplayTagProperty->SetOnPropertyValueChanged(OnTagChanged)
49 Объявляет — UGameplayCueManager* CueManager = UAbilitySystemGlobals::Get().GetGameplayCueManager();
50 Если (CueManager)
52   Вызывает CueManager->OnGameplayCueNotifyAddOrRemove.AddSP(this, &FGameplayCueTagDetails::OnPropertyValueChanged)
55 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-618391"></a>

## FGameplayCueTagDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.cpp, строка 62 · function

```
void FGameplayCueTagDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 62–108

```
64 Записывает в GameplayTagProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayCueTag,GameplayCueTag))
65 Если (GameplayTagProperty.IsValid())
67   Объявляет — IDetailPropertyRow& PropRow = StructBuilder.AddProperty(GameplayTagProperty.ToSharedRef());
70 Объявляет — bool ValidTag = UpdateNotifyList();
71 Объявляет — bool HasNotify = (NotifyList.Num() > 0);
73 Операция — StructBuilder.AddCustomRow( LOCTEXT("NotifyLinkStr", "Notify") ) .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget(LOCTEXT("NotifyStr", "Notify")) ] .ValueContent() .MaxDesiredWidth(512) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(2.f, 2.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f, 2.0f) .AutoWidth() [ SAssignNew(ListView, SListView < TSharedRef<FSoftObjectPath> >) .SelectionMode(ESelectionMode::None) .ListItemsSource(&NotifyList) .OnGenerateRow(this, &FGameplayCueTagDetails::GenerateListRow) .Visibility(this, &FGameplayCueTagDetails::GetListViewVisibility) ] ] +SVerticalBox::Slot() .AutoHeight( ) [ SNew(SButton) .Text(LOCTEXT("AddNew", "Add New")) .Visibility(this, &FGameplayCueTagDetails::GetAddNewNotifyVisibliy) .OnClicked(this, &FGameplayCueTagDetails::OnAddNewNotifyClicked) ] ]
```

<a id="sym-618392"></a>

## FGameplayCueTagDetails::GenerateListRow

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.cpp, строка 111 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> FGameplayCueTagDetails::GenerateListRow(TSharedRef<FSoftObjectPath> NotifyName,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 111–133

```
113 Объявляет — FString ShortName = NotifyName->ToString();
114 Объявляет — int32 idx;
115 Если (ShortName.FindLastChar(TEXT('.'), idx))
117   Вызывает ShortName.RightInline(ShortName.Len() - (idx+1), EAllowShrinking::No)
118   Вызывает ShortName.RemoveFromEnd(TEXT("_c"))
121 Возвращает SNew(STableRow< TSharedRef<FSoftObjectPath> >, OwnerTable) [ SNew(SBox) .HAlign(HAlign_Left) [ SNew(SHyperlink) .Style(FAppStyle::Get(), "Common.GotoBlueprintHyperlink") .Text(FText::FromString(ShortName)) .OnNavigate(this, &FGameplayCueTagDetails::NavigateToHandler, NotifyName) ] ]
```

<a id="sym-618393"></a>

## FGameplayCueTagDetails::NavigateToHandler

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.cpp, строка 135 · function

```
void FGameplayCueTagDetails::NavigateToHandler(TSharedRef<FSoftObjectPath> AssetRef)
```

AST · строки 135–138

```
137 Вызывает SGameplayCueEditor::OpenEditorForNotify(AssetRef->ToString())
```

<a id="sym-618394"></a>

## FGameplayCueTagDetails::OnAddNewNotifyClicked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.cpp, строка 140 · function

```
FReply FGameplayCueTagDetails::OnAddNewNotifyClicked()
```

AST · строки 140–149

```
142 Объявляет — FGameplayTag* TagPtr = GetTag();
143 Если (TagPtr && TagPtr->IsValid())
145   Вызывает SGameplayCueEditor::CreateNewGameplayCueNotifyDialogue(TagPtr->ToString(), nullptr)
146   Вызывает OnPropertyValueChanged()
148 Возвращает FReply::Handled()
```

<a id="sym-618395"></a>

## FGameplayCueTagDetails::OnPropertyValueChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.cpp, строка 151 · function

```
void FGameplayCueTagDetails::OnPropertyValueChanged()
```

AST · строки 151–158

```
153 Вызывает UpdateNotifyList()
154 Если (ListView.IsValid())
156   Вызывает ListView->RequestListRefresh()
```

<a id="sym-618396"></a>

## FGameplayCueTagDetails::UpdateNotifyList

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.cpp, строка 160 · function

```
bool FGameplayCueTagDetails::UpdateNotifyList()
```

AST · строки 160–189

```
162 Вызывает NotifyList.Empty()
164 Объявляет — FGameplayTag* Tag = GetTag();
165 Объявляет — bool ValidTag = Tag && Tag->IsValid();
166 Если (ValidTag)
168   Объявляет — uint8 EnumVal;
169   Вызывает GameplayTagProperty->GetValue(EnumVal)
170   Если (UGameplayCueManager* CueManager = UAbilitySystemGlobals::Get().GetGameplayCueManager())
172     Если (UGameplayCueSet* CueSet = CueManager->GetEditorCueSet())
174       Если (int32* idxPtr = CueSet->GameplayCueDataMap.Find(*Tag))
176         Объявляет — int32 idx = *idxPtr;
177         Если (CueSet->GameplayCueData.IsValidIndex(idx))
179           Объявляет — FGameplayCueNotifyData& Data = CueSet->GameplayCueData[*idxPtr];
180           Объявляет — TSharedRef<FSoftObjectPath> Item(MakeShareable(new FSoftObjectPath(Data.GameplayCueNotifyObj)));
181           Вызывает NotifyList.Add(Item)
188 Возвращает ValidTag
```

<a id="sym-618397"></a>

## FGameplayCueTagDetails::GetTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.cpp, строка 191 · function

```
FGameplayTag * FGameplayCueTagDetails::GetTag() const
```

AST · строки 191–204

```
193 Объявляет — FGameplayTag* Tag = nullptr;
194 Объявляет — TArray<void*> RawStructData;
195 Если (GameplayTagProperty.IsValid())
197   Вызывает GameplayTagProperty->AccessRawData(RawStructData)
198   Если (RawStructData.Num() > 0)
200     Записывает в Tag значение (FGameplayTag*)(RawStructData[0])
203 Возвращает Tag
```

<a id="sym-618398"></a>

## FGameplayCueTagDetails::GetAddNewNotifyVisibliy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.cpp, строка 206 · function

```
EVisibility FGameplayCueTagDetails::GetAddNewNotifyVisibliy() const
```

AST · строки 206–212

```
208 Объявляет — FGameplayTag* Tag = GetTag();
209 Объявляет — bool ValidTag = Tag && Tag->IsValid();
210 Объявляет — bool HasNotify = NotifyList.Num() > 0;
211 Возвращает (!HasNotify && ValidTag) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-618399"></a>

## FGameplayCueTagDetails::GetListViewVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.cpp, строка 214 · function

```
EVisibility FGameplayCueTagDetails::GetListViewVisibility() const
```

AST · строки 214–217

```
216 Возвращает NotifyList.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-618400"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGameplayCueDetails,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-618401"></a>

## FGameplayCueTagDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> FGameplayCueTagDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0619.md#sym-618388)

<a id="sym-618402"></a>

## FGameplayCueTagDetails::FGameplayCueTagDetails

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.h, строка 26 · function

```
FGameplayCueTagDetails::FGameplayCueTagDetails()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-618403"></a>

## FGameplayCueTagDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.h, строка 30 · prototype

```
void FGameplayCueTagDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Реализация для этой записи пока не установлена.

<a id="sym-618404"></a>

## FGameplayCueTagDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.h, строка 31 · prototype

```
void FGameplayCueTagDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0619.md#sym-618391)

<a id="sym-618405"></a>

## FGameplayCueTagDetails::GenerateListRow

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.h, строка 35 · prototype

```
TSharedRef<ITableRow> FGameplayCueTagDetails::GenerateListRow(TSharedRef<FSoftObjectPath> NotifyName,const TSharedRef<STableViewBase> & OwnerTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-618406"></a>

## FGameplayCueTagDetails::NavigateToHandler

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.h, строка 39 · prototype

```
void FGameplayCueTagDetails::NavigateToHandler(TSharedRef<FSoftObjectPath> AssetRef)
```

[Разбор связанной реализации](symbols-0619.md#sym-618393)

<a id="sym-618407"></a>

## FGameplayCueTagDetails::OnAddNewNotifyClicked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.h, строка 41 · prototype

```
FReply FGameplayCueTagDetails::OnAddNewNotifyClicked()
```

[Разбор связанной реализации](symbols-0619.md#sym-618394)

<a id="sym-618408"></a>

## FGameplayCueTagDetails::OnPropertyValueChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.h, строка 44 · prototype

```
void FGameplayCueTagDetails::OnPropertyValueChanged()
```

[Разбор связанной реализации](symbols-0619.md#sym-618395)

Комментарий исходника

```
Updates the selected tag
```

<a id="sym-618409"></a>

## FGameplayCueTagDetails::UpdateNotifyList

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.h, строка 45 · prototype

```
bool FGameplayCueTagDetails::UpdateNotifyList()
```

[Разбор связанной реализации](symbols-0619.md#sym-618396)

<a id="sym-618410"></a>

## FGameplayCueTagDetails::GetTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.h, строка 46 · prototype

```
FGameplayTag * FGameplayCueTagDetails::GetTag() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618397)

<a id="sym-618411"></a>

## FGameplayCueTagDetails::GetTagText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.h, строка 47 · prototype

```
FText FGameplayCueTagDetails::GetTagText() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618389)

<a id="sym-618412"></a>

## FGameplayCueTagDetails::GetListViewVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.h, строка 49 · prototype

```
EVisibility FGameplayCueTagDetails::GetListViewVisibility() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618399)

<a id="sym-618413"></a>

## FGameplayCueTagDetails::GetAddNewNotifyVisibliy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayCueTagDetails.h, строка 50 · prototype

```
EVisibility FGameplayCueTagDetails::GetAddNewNotifyVisibliy() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618398)

<a id="sym-618414"></a>

## UGameplayEffectCreationMenu::UGameplayEffectCreationMenu

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectCreationMenu.cpp, строка 22 · function

```
UGameplayEffectCreationMenu::UGameplayEffectCreationMenu()
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-618415"></a>

## FGEMenuItem::BuildMenus_r

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectCreationMenu.cpp, строка 35 · function

```
void FGEMenuItem::BuildMenus_r(TSharedPtr<FGEMenuItem> Item,FMenuBuilder & MenuBuilder,TArray<FString> SelectedPaths)
```

AST · строки 35–100

```
37 Перебор — for (auto It : Item->SubItems)
39   Объявляет — TSharedPtr<FGEMenuItem> SubItem = It.Value;
40   Объявляет — FString CatName = It.Key;
43   Если (SubItem->SubItems.Num() > 0)
45     Вызывает MenuBuilder.AddSubMenu( FText::FromString(CatName), FText::FromString(CatName), FNewMenuDelegate::CreateLambda([SubItem, SelectedPaths](FMenuBuilder& SubMenuBuilder) { BuildMenus_r(SubItem, SubMenuBuilder, SelectedPaths); }) )
56   Если (SubItem->CDO.Get() != nullptr)
58     Вызывает MenuBuilder.AddMenuEntry( FText::FromString(CatName), // note: the last category string is what we use for this. Using the "Default Asset Name" is not desirable here. (e.g., Damage|Ability|Instant but "Damage" is default asset name) FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([=]() { if (SelectedPaths.Num() > 0) { FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools"); FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); TArray<FAssetData> SelectedAssets; ContentBrowserModule.Get().GetSelectedAssets(SelectedAssets); // Create the GameplayCue Notify UBlueprintFactory* BlueprintFactory = NewObject<UBlueprintFactory>(); BlueprintFactory->ParentClass = SubItem->CDO; // Figure out default name. Projects can set UGameplayEffectCreationMenu::GetDefaultAssetNameFunc to customize this. FString PackageName = SelectedPaths[0]; FString AssetName; if (UGameplayEffectCreationMenu::GetDefaultAssetNameFunc) { AssetName = UGameplayEffectCreationMenu::GetDefaultAssetNameFunc(SubItem->DefaultAssetName, PackageName); } else { AssetName = FString::Printf(TEXT("GE_%s"), *SubItem->DefaultAssetName); } FString DefaultFullPath = PackageName / AssetName; AssetToolsModule.Get().CreateUniqueAssetName(DefaultFullPath, TEXT(""), /*out*/ PackageName, /*out*/ AssetName); ContentBrowserModule.Get().CreateNewAsset(*AssetName, SelectedPaths[0], UBlueprint::StaticClass(), BlueprintFactory); } })) )
```

<a id="sym-618416"></a>

## FGEMenuItem::BuildMenus_r::__anoneb123cbc0102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectCreationMenu.cpp, строка 49 · function

```
FGEMenuItem::BuildMenus_r::__anoneb123cbc0102(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [SubItem, SelectedPaths]
50 Вызывает BuildMenus_r(SubItem, SubMenuBuilder, SelectedPaths)
```

<a id="sym-618417"></a>

## FGEMenuItem::BuildMenus_r::__anoneb123cbc0202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectCreationMenu.cpp, строка 64 · function

```
FGEMenuItem::BuildMenus_r::__anoneb123cbc0202()
```

Лямбда AST · строки 64–96

```
63 Захват лямбды — [=]
65 Если (SelectedPaths.Num() > 0)
67   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
68   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
70   Объявляет — TArray<FAssetData> SelectedAssets;
71   Вызывает ContentBrowserModule.Get().GetSelectedAssets(SelectedAssets)
74   Объявляет — UBlueprintFactory* BlueprintFactory = NewObject<UBlueprintFactory>();
75   Записывает в BlueprintFactory->ParentClass значение SubItem->CDO
78   Объявляет — FString PackageName = SelectedPaths[0];
79   Объявляет — FString AssetName;
80   Если (UGameplayEffectCreationMenu::GetDefaultAssetNameFunc)
82     Записывает в AssetName значение UGameplayEffectCreationMenu::GetDefaultAssetNameFunc(SubItem->DefaultAssetName, PackageName)
84   Иначе
86     Записывает в AssetName значение FString::Printf(TEXT("GE_%s"), *SubItem->DefaultAssetName)
89   Объявляет — FString DefaultFullPath = PackageName / AssetName;
91   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(DefaultFullPath, TEXT(""), /*out*/ PackageName, /*out*/ AssetName)
93   Вызывает ContentBrowserModule.Get().CreateNewAsset(*AssetName, SelectedPaths[0], UBlueprint::StaticClass(), BlueprintFactory)
```

<a id="sym-618418"></a>

## TopMenuBuilderFunc

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectCreationMenu.cpp, строка 103 · function

```
void TopMenuBuilderFunc(FMenuBuilder & TopMenuBuilder,const TArray<FString> SelectedPaths,TArray<FGameplayEffectCreationData> Definitions)
```

AST · строки 103–146

```
105 Если (Definitions.Num() == 0)
107   Завершает вызов без значения
110 Вызывает TopMenuBuilder.AddSubMenu( NSLOCTEXT("GameplayAbilitiesEditorModule", "CreateGameplayEffect", "New Gameplay Effect"), NSLOCTEXT("GameplayAbilitiesEditorModule", "CreateGameplayEffect_Tooltip", "Create new Gameplay Effect from list of curated parents"), FNewMenuDelegate::CreateLambda([SelectedPaths, Definitions](FMenuBuilder& GETopMenuBuilder) { // Loop through our Definitions and build FGEItems TSharedPtr<FGEMenuItem> RootItem = MakeShareable(new FGEMenuItem); for (const FGameplayEffectCreationData& Def : Definitions) { if (Def.ParentGameplayEffect.Get() == nullptr) { continue; } TArray<FString> CategoryStrings; Def.MenuPath.ParseIntoArray(CategoryStrings, TEXT("|"), true); FGEMenuItem* CurrentItem = RootItem.Get(); for (int32 idx=0; idx < CategoryStrings.Num(); ++idx) { FString& Str = CategoryStrings[idx]; TSharedPtr<FGEMenuItem>& DestItem = CurrentItem->SubItems.FindOrAdd(Str); if (!DestItem.IsValid()) { DestItem = MakeShareable(new FGEMenuItem); } CurrentItem = DestItem.Get(); } CurrentItem->DefaultAssetName = Def.BaseName; CurrentItem->CDO = Def.ParentGameplayEffect.Get(); } // Build menu delegates based on our data FGEMenuItem::BuildMenus_r(RootItem, GETopMenuBuilder, SelectedPaths); }))
```

<a id="sym-618419"></a>

## TopMenuBuilderFunc::__anoneb123cbc0302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectCreationMenu.cpp, строка 114 · function

```
TopMenuBuilderFunc::__anoneb123cbc0302(FMenuBuilder& GETopMenuBuilder)
```

Лямбда AST · строки 114–145

```
113 Захват лямбды — [SelectedPaths, Definitions]
116 Объявляет — TSharedPtr<FGEMenuItem> RootItem = MakeShareable(new FGEMenuItem);
117 Перебор — for (const FGameplayEffectCreationData& Def : Definitions)
119   Если (Def.ParentGameplayEffect.Get() == nullptr)
121     Переходит к следующей итерации — continue;
124   Объявляет — TArray<FString> CategoryStrings;
125   Вызывает Def.MenuPath.ParseIntoArray(CategoryStrings, TEXT("|"), true)
127   Объявляет — FGEMenuItem* CurrentItem = RootItem.Get();
128   Цикл — for (int32 idx=0; idx < CategoryStrings.Num(); ++idx)
130     Объявляет — FString& Str = CategoryStrings[idx];
131     Объявляет — TSharedPtr<FGEMenuItem>& DestItem = CurrentItem->SubItems.FindOrAdd(Str);
132     Если (!DestItem.IsValid())
134       Записывает в DestItem значение MakeShareable(new FGEMenuItem)
136     Записывает в CurrentItem значение DestItem.Get()
139   Записывает в CurrentItem->DefaultAssetName значение Def.BaseName
140   Записывает в CurrentItem->CDO значение Def.ParentGameplayEffect.Get()
144 Вызывает FGEMenuItem::BuildMenus_r(RootItem, GETopMenuBuilder, SelectedPaths)
```

<a id="sym-618420"></a>

## UGameplayEffectCreationMenu::AddMenuExtensions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectCreationMenu.cpp, строка 148 · function

```
void UGameplayEffectCreationMenu::AddMenuExtensions() const
```

AST · строки 148–169

```
150 Объявляет — TSharedPtr<FUICommandList> CommandBindings = MakeShareable(new FUICommandList());
152 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>( TEXT("ContentBrowser") );
153 Объявляет — TWeakObjectPtr<const UGameplayEffectCreationMenu> WeakThis(this);
154 Вызывает ContentBrowserModule.GetAllAssetContextMenuExtenders().Add(FContentBrowserMenuExtender_SelectedPaths::CreateLambda([WeakThis](const TArray<FString>& SelectedPaths) { TSharedRef<FExtender> Extender = MakeShared<FExtender>(); if (WeakThis.IsValid()) { Extender->AddMenuExtension( "ContentBrowserNewAdvancedAsset", EExtensionHook::After, TSharedPtr<FUICommandList>(), FMenuExtensionDelegate::CreateStatic(&TopMenuBuilderFunc, SelectedPaths, WeakThis->Definitions) ); } return Extender; }))
```

<a id="sym-618421"></a>

## UGameplayEffectCreationMenu::AddMenuExtensions::__anoneb123cbc0402

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectCreationMenu.cpp, строка 155 · function

```
UGameplayEffectCreationMenu::AddMenuExtensions::__anoneb123cbc0402(const TArray<FString>& SelectedPaths)
```

Лямбда AST · строки 155–168

```
154 Захват лямбды — [WeakThis]
156 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
157 Если (WeakThis.IsValid())
159   Вызывает Extender->AddMenuExtension( "ContentBrowserNewAdvancedAsset", EExtensionHook::After, TSharedPtr<FUICommandList>(), FMenuExtensionDelegate::CreateStatic(&TopMenuBuilderFunc, SelectedPaths, WeakThis->Definitions) )
167 Возвращает Extender
```

<a id="sym-618422"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectDetails.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogGameplayEffectDetails)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-618423"></a>

## FGameplayEffectDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectDetails.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FGameplayEffectDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FGameplayEffectDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable(new FGameplayEffectDetails)
```

<a id="sym-618424"></a>

## FGameplayEffectDetails::CustomizeDetails

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectDetails.cpp, строка 20 · function

```
void FGameplayEffectDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 20–76

```
22 Записывает в MyDetailLayout значение &DetailLayout
24 Объявляет — TArray< TWeakObjectPtr<UObject> > Objects;
25 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
26 Если (Objects.Num() != 1)
29   Завершает вызов без значения
32 Объявляет — FSimpleDelegate UpdateDurationPolicyDelegate = FSimpleDelegate::CreateSP(this, &FGameplayEffectDetails::OnDurationPolicyChange);
34 Объявляет — TSharedPtr<IPropertyHandle> DurationPolicyProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UGameplayEffect, DurationPolicy), UGameplayEffect::StaticClass());
35 Вызывает DurationPolicyProperty->SetOnPropertyValueChanged(UpdateDurationPolicyDelegate)
37 Объявляет — TSharedPtr<IPropertyHandle> PeriodProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UGameplayEffect, Period), UGameplayEffect::StaticClass());
38 Объявляет — TSharedPtr<IPropertyHandle> PeriodValue = PeriodProperty ? PeriodProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FScalableFloat, Value)) : nullptr;
39 Если (PeriodValue)
41   Вызывает PeriodValue->SetOnPropertyValueChanged(UpdateDurationPolicyDelegate)
45 Объявляет — UGameplayEffect* Obj = Cast<UGameplayEffect>(Objects[0].Get());
46 Если (Obj)
48   Если (Obj->DurationPolicy != EGameplayEffectDurationType::HasDuration)
50     Объявляет — TSharedPtr<IPropertyHandle> DurationMagnitudeProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UGameplayEffect, DurationMagnitude), UGameplayEffect::StaticClass());
51     Вызывает DetailLayout.HideProperty(DurationMagnitudeProperty)
54   Если (Obj->DurationPolicy == EGameplayEffectDurationType::Instant || Obj->Period.Value <= 0.0f)
56     Объявляет — TSharedPtr<IPropertyHandle> PeriodInhibitionPolicyProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UGameplayEffect, PeriodicInhibitionPolicy), UGameplayEffect::StaticClass());
57     Объявляет — TSharedPtr<IPropertyHandle> ExecutePeriodicEffectOnApplicationProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UGameplayEffect, bExecutePeriodicEffectOnApplication), UGameplayEffect::StaticClass());
58     Вызывает DetailLayout.HideProperty(PeriodInhibitionPolicyProperty)
59     Вызывает DetailLayout.HideProperty(ExecutePeriodicEffectOnApplicationProperty)
65   Объявляет — TSharedPtr<IPropertyHandle> ModifierArrayProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UGameplayEffect, Modifiers), UGameplayEffect::StaticClass());
66   Если (ModifierArrayProperty.IsValid() && ModifierArrayProperty->IsValidHandle())
68     Объявляет — FString ForceHideMetadataValue;
69     Если (Obj->DurationPolicy == EGameplayEffectDurationType::Instant)
71       Записывает в ForceHideMetadataValue значение FGameplayModEvaluationChannelSettings::ForceHideMetadataEnabledValue
73     Вызывает ModifierArrayProperty->SetInstanceMetaData(FGameplayModEvaluationChannelSettings::ForceHideMetadataKey, ForceHideMetadataValue)
```

<a id="sym-618425"></a>

## FGameplayEffectDetails::OnDurationPolicyChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectDetails.cpp, строка 78 · function

```
void FGameplayEffectDetails::OnDurationPolicyChange()
```

Передаёт управление MyDetailLayout->ForceRefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает MyDetailLayout->ForceRefreshDetails()
```

<a id="sym-618426"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectDetails.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGameplayEffectDetails,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-618427"></a>

## FGameplayEffectDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectDetails.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FGameplayEffectDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0619.md#sym-618423)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-618428"></a>

## FGameplayEffectDetails::CustomizeDetails

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectDetails.h, строка 21 · prototype

```
void FGameplayEffectDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0619.md#sym-618424)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-618429"></a>

## FGameplayEffectDetails::OnDurationPolicyChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectDetails.h, строка 25 · prototype

```
void FGameplayEffectDetails::OnDurationPolicyChange()
```

[Разбор связанной реализации](symbols-0619.md#sym-618425)

<a id="sym-618430"></a>

## FGameplayEffectExecutionDefinitionDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionDefinitionDetails.cpp, строка 15 · function

```
TSharedRef<IPropertyTypeCustomization> FGameplayEffectExecutionDefinitionDetails::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShareable(new FGameplayEffectExecutionDefinitionDetails())
```

<a id="sym-618431"></a>

## FGameplayEffectExecutionDefinitionDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionDefinitionDetails.cpp, строка 20 · function

```
void FGameplayEffectExecutionDefinitionDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 20–27

```
22 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-618432"></a>

## FGameplayEffectExecutionDefinitionDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionDefinitionDetails.cpp, строка 29 · function

```
void FGameplayEffectExecutionDefinitionDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 29–67

```
31 Записывает в bShowCalculationModifiers значение false
32 Записывает в bShowPassedInTags значение false
35 Если (StructPropertyHandle->GetNumOuterObjects() == 1)
37   Записывает в CalculationClassPropHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayEffectExecutionDefinition, CalculationClass))
38   Объявляет — TSharedPtr<IPropertyHandle> ConditionalEffectsPropHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayEffectExecutionDefinition, ConditionalGameplayEffects));
39   Объявляет — TSharedPtr<IPropertyHandle> CalcModPropHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayEffectExecutionDefinition, CalculationModifiers));
40   Объявляет — TSharedPtr<IPropertyHandle> PassedInTagsHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayEffectExecutionDefinition, PassedInTags));
41   Записывает в CalculationModifiersArrayPropHandle значение CalcModPropHandle.IsValid() ? CalcModPropHandle->AsArray() : nullptr
43   Если (CalculationClassPropHandle.IsValid())
45     Вызывает CalculationClassPropHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FGameplayEffectExecutionDefinitionDetails::OnCalculationClassChanged))
46     Вызывает StructBuilder.AddProperty(CalculationClassPropHandle.ToSharedRef())
47     Вызывает StructCustomizationUtils.GetPropertyUtilities()->EnqueueDeferredAction(FSimpleDelegate::CreateSP(this, &FGameplayEffectExecutionDefinitionDetails::UpdateCalculationModifiers))
50   Если (CalculationModifiersArrayPropHandle.IsValid())
52     Объявляет — IDetailPropertyRow& PropRow = StructBuilder.AddProperty(CalcModPropHandle.ToSharedRef());
53     Вызывает PropRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FGameplayEffectExecutionDefinitionDetails::GetCalculationModifierVisibility)))
56   Если (ConditionalEffectsPropHandle.IsValid())
58     Вызывает StructBuilder.AddProperty(ConditionalEffectsPropHandle.ToSharedRef())
61   Если (PassedInTagsHandle.IsValid())
63     Объявляет — IDetailPropertyRow& PropRow = StructBuilder.AddProperty(PassedInTagsHandle.ToSharedRef());
64     Вызывает PropRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FGameplayEffectExecutionDefinitionDetails::GetPassedInTagsVisibility)))
```

<a id="sym-618433"></a>

## FGameplayEffectExecutionDefinitionDetails::OnCalculationClassChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionDefinitionDetails.cpp, строка 69 · function

```
void FGameplayEffectExecutionDefinitionDetails::OnCalculationClassChanged()
```

Передаёт управление UpdateCalculationModifiers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает UpdateCalculationModifiers()
```

<a id="sym-618434"></a>

## FGameplayEffectExecutionDefinitionDetails::UpdateCalculationModifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionDefinitionDetails.cpp, строка 74 · function

```
void FGameplayEffectExecutionDefinitionDetails::UpdateCalculationModifiers()
```

AST · строки 74–137

```
76 Объявляет — TArray<FGameplayEffectAttributeCaptureDefinition> ValidCaptureDefinitions;
77 Объявляет — FGameplayTagContainer ValidTransientAggregatorIdentifiers;
80 Если (CalculationClassPropHandle.IsValid())
82   Объявляет — UObject* ObjValue = nullptr;
83   Вызывает CalculationClassPropHandle->GetValue(ObjValue)
85   Объявляет — UClass* ClassObj = Cast<UClass>(ObjValue);
86   Если (ClassObj)
88     Объявляет — const UGameplayEffectExecutionCalculation* ExecutionCDO = ClassObj->GetDefaultObject<UGameplayEffectExecutionCalculation>();
89     Если (ExecutionCDO)
91       Вызывает ExecutionCDO->GetValidScopedModifierAttributeCaptureDefinitions(ValidCaptureDefinitions)
92       Записывает в ValidTransientAggregatorIdentifiers значение ExecutionCDO->GetValidTransientAggregatorIdentifiers()
95       Записывает в bShowPassedInTags значение ExecutionCDO->DoesRequirePassedInTags()
101 Записывает в bShowCalculationModifiers значение (ValidCaptureDefinitions.Num() > 0) || (ValidTransientAggregatorIdentifiers.Num() > 0)
104 Если (CalculationModifiersArrayPropHandle.IsValid())
106   Объявляет — uint32 NumChildren = 0;
107   Вызывает CalculationModifiersArrayPropHandle->GetNumElements(NumChildren)
110   Если (ValidCaptureDefinitions.Num() == 0 && ValidTransientAggregatorIdentifiers.Num() == 0 && NumChildren > 0)
112     Вызывает CalculationModifiersArrayPropHandle->EmptyArray()
115   Иначе
117     Цикл — for (int32 ChildIdx = NumChildren - 1; ChildIdx >= 0; --ChildIdx)
119       Объявляет — TSharedRef<IPropertyHandle> ChildPropHandle = CalculationModifiersArrayPropHandle->GetElement(ChildIdx);
121       Объявляет — TArray<const void*> RawScopedModInfoStructs;
122       Вызывает ChildPropHandle->AccessRawData(RawScopedModInfoStructs)
125       Вызывает ensure(RawScopedModInfoStructs.Num() == 1)
126       Объявляет — const FGameplayEffectExecutionScopedModifierInfo& CurModInfo = *reinterpret_cast<const FGameplayEffectExecutionScopedModifierInfo*>(RawScopedModInfoStructs[0]);
128       Объявляет — const bool bInvalidAttributeAggregator = (CurModInfo.AggregatorType == EGameplayEffectScopedModifierAggregatorType::CapturedAttributeBacked && !ValidCaptureDefinitions.Contains(CurModInfo.CapturedAttribute));
129       Объявляет — const bool bInvalidTransientAggregator = (CurModInfo.AggregatorType == EGameplayEffectScopedModifierAggregatorType::Transient && !ValidTransientAggregatorIdentifiers.HasTagExact(CurModInfo.TransientAggregatorIdentifier));
130       Если (bInvalidAttributeAggregator || bInvalidTransientAggregator)
132         Вызывает CalculationModifiersArrayPropHandle->DeleteItem(ChildIdx)
```

<a id="sym-618435"></a>

## FGameplayEffectExecutionDefinitionDetails::GetCalculationModifierVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionDefinitionDetails.cpp, строка 139 · function

```
EVisibility FGameplayEffectExecutionDefinitionDetails::GetCalculationModifierVisibility() const
```

AST · строки 139–142

```
141 Возвращает (bShowCalculationModifiers ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-618436"></a>

## FGameplayEffectExecutionDefinitionDetails::GetPassedInTagsVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionDefinitionDetails.cpp, строка 144 · function

```
EVisibility FGameplayEffectExecutionDefinitionDetails::GetPassedInTagsVisibility() const
```

AST · строки 144–147

```
146 Возвращает (bShowPassedInTags ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-618437"></a>

## FGameplayEffectExecutionDefinitionDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionDefinitionDetails.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> FGameplayEffectExecutionDefinitionDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0619.md#sym-618430)

<a id="sym-618438"></a>

## FGameplayEffectExecutionDefinitionDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionDefinitionDetails.h, строка 20 · prototype

```
void FGameplayEffectExecutionDefinitionDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0619.md#sym-618431)

Комментарий исходника

```
Overridden to provide the property name
```

<a id="sym-618439"></a>

## FGameplayEffectExecutionDefinitionDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionDefinitionDetails.h, строка 23 · prototype

```
void FGameplayEffectExecutionDefinitionDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0619.md#sym-618432)

Комментарий исходника

```
Overridden to allow for hiding/updating of the calculation modifiers array as the calculation class changes
```

<a id="sym-618440"></a>

## FGameplayEffectExecutionDefinitionDetails::OnCalculationClassChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionDefinitionDetails.h, строка 28 · prototype

```
void FGameplayEffectExecutionDefinitionDetails::OnCalculationClassChanged()
```

[Разбор связанной реализации](symbols-0619.md#sym-618433)

Комментарий исходника

```
Called via delegate when the user changes the calculation class
```

<a id="sym-618441"></a>

## FGameplayEffectExecutionDefinitionDetails::UpdateCalculationModifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionDefinitionDetails.h, строка 31 · prototype

```
void FGameplayEffectExecutionDefinitionDetails::UpdateCalculationModifiers()
```

[Разбор связанной реализации](symbols-0619.md#sym-618434)

Комментарий исходника

```
Helper function to determine whether to hide/show the modifiers, as well as prune invalid options
```

<a id="sym-618442"></a>

## FGameplayEffectExecutionDefinitionDetails::GetCalculationModifierVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionDefinitionDetails.h, строка 34 · prototype

```
EVisibility FGameplayEffectExecutionDefinitionDetails::GetCalculationModifierVisibility() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618435)

Комментарий исходника

```
Visibility delegate for calculation modifiers
```

<a id="sym-618443"></a>

## FGameplayEffectExecutionDefinitionDetails::GetPassedInTagsVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionDefinitionDetails.h, строка 37 · prototype

```
EVisibility FGameplayEffectExecutionDefinitionDetails::GetPassedInTagsVisibility() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618436)

Комментарий исходника

```
Visibility delegate for Passed In Tags field
```

<a id="sym-618444"></a>

## FAggregatorDetailsBackingData::FAggregatorDetailsBackingData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 22 · function

```
FAggregatorDetailsBackingData::FAggregatorDetailsBackingData()
```

AST · строки 22–27

```
23 Инициализирует — : AggregatorType(EGameplayEffectScopedModifierAggregatorType::CapturedAttributeBacked) , CaptureDefinition() , TransientAggregatorIdentifier()
26 Пустое тело функции.
```

<a id="sym-618445"></a>

## FAggregatorDetailsBackingData::FAggregatorDetailsBackingData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 29 · function

```
FAggregatorDetailsBackingData::FAggregatorDetailsBackingData(const FGameplayEffectAttributeCaptureDefinition & InCaptureDef)
```

AST · строки 29–34

```
30 Инициализирует — : AggregatorType(EGameplayEffectScopedModifierAggregatorType::CapturedAttributeBacked) , CaptureDefinition(InCaptureDef) , TransientAggregatorIdentifier()
33 Пустое тело функции.
```

<a id="sym-618446"></a>

## FAggregatorDetailsBackingData::FAggregatorDetailsBackingData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 36 · function

```
FAggregatorDetailsBackingData::FAggregatorDetailsBackingData(const FGameplayTag & InIdentifier)
```

AST · строки 36–41

```
37 Инициализирует — : AggregatorType(EGameplayEffectScopedModifierAggregatorType::Transient) , CaptureDefinition() , TransientAggregatorIdentifier(InIdentifier)
40 Пустое тело функции.
```

<a id="sym-618447"></a>

## FAggregatorDetailsBackingData::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 44 · function

```
bool FAggregatorDetailsBackingData::operator ==(const FAggregatorDetailsBackingData & Other) const
```

AST · строки 44–47

```
46 Возвращает (AggregatorType == Other.AggregatorType) && (CaptureDefinition == Other.CaptureDefinition) && (TransientAggregatorIdentifier == Other.TransientAggregatorIdentifier)
```

<a id="sym-618448"></a>

## FAggregatorDetailsBackingData::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 49 · function

```
bool FAggregatorDetailsBackingData::operator !=(const FAggregatorDetailsBackingData & Other) const
```

AST · строки 49–52

```
51 Возвращает (AggregatorType != Other.AggregatorType) || (CaptureDefinition != Other.CaptureDefinition) || (TransientAggregatorIdentifier != Other.TransientAggregatorIdentifier)
```

<a id="sym-618449"></a>

## FGameplayEffectExecutionScopedModifierInfoDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 64 · function

```
TSharedRef<IPropertyTypeCustomization> FGameplayEffectExecutionScopedModifierInfoDetails::MakeInstance()
```

AST · строки 64–67

```
66 Возвращает MakeShareable(new FGameplayEffectExecutionScopedModifierInfoDetails())
```

<a id="sym-618450"></a>

## FGameplayEffectExecutionScopedModifierInfoDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 69 · function

```
void FGameplayEffectExecutionScopedModifierInfoDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 69–76

```
71 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-618451"></a>

## SScopedModBackingDataWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 85 · function

```
SScopedModBackingDataWidget::SLATE_BEGIN_ARGS(SScopedModBackingDataWidget)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-618452"></a>

## SScopedModBackingDataWidget::SLATE_END_ARGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 86 · function

```
SScopedModBackingDataWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 86–185

```
91 Операция — this->ChildSlot [ SNew(SWidgetSwitcher) .WidgetIndex(this, &SScopedModBackingDataWidget::GetWidgetSwitcherIdx) +SWidgetSwitcher::Slot() [ SNew(SBorder) .HAlign(HAlign_Fill) [ SNew(SGridPanel) +SGridPanel::Slot(0, 0) .HAlign(HAlign_Right) .Padding(FMargin(2.f)) [ SNew(STextBlock) .Text(NSLOCTEXT("ScopedModifierDetails", "CapturedAttributeLabel", "Captured Attribute:")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] +SGridPanel::Slot(1, 0) .HAlign(HAlign_Left) .Padding(FMargin(2.f)) [ SNew(STextBlock) .Text(this, &SScopedModBackingDataWidget::GetCapturedAttributeText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SGridPanel::Slot(0, 1) .HAlign(HAlign_Right) .Padding(FMargin(2.f)) [ SNew(STextBlock) .Text(NSLOCTEXT("ScopedModifierDetails", "CapturedAttributeSourceLabel", "Captured Source:")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] +SGridPanel::Slot(1, 1) .HAlign(HAlign_Left) .Padding(FMargin(2.f)) [ SNew(STextBlock) .Text(this, &SScopedModBackingDataWidget::GetCapturedAttributeSourceText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SGridPanel::Slot(0, 2) .HAlign(HAlign_Right) .Padding(FMargin(2.f)) [ SNew(STextBlock) .Text(NSLOCTEXT("ScopedModifierDetails", "CapturedAttributeSnapshotLabel", "Captured Status:")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] +SGridPanel::Slot(1, 2) .HAlign(HAlign_Left) .Padding(FMargin(2.f)) [ SNew(STextBlock) .Text(this, &SScopedModBackingDataWidget::GetCapturedAttributeSnapshotText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] +SWidgetSwitcher::Slot() [ SNew(SBorder) .HAlign(HAlign_Fill) [ SNew(SGridPanel) +SGridPanel::Slot(0, 0) .HAlign(HAlign_Right) .Padding(FMargin(2.f)) [ SNew(STextBlock) .Text(NSLOCTEXT("ScopedModifierDetails", "TempVariableLabel", "Temporary Variable:")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] +SGridPanel::Slot(1, 0) .HAlign(HAlign_Left) .Padding(FMargin(2.f)) [ SNew(STextBlock) .Text(this, &SScopedModBackingDataWidget::GetTemporaryVariableText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SGridPanel::Slot(0, 1) .HAlign(HAlign_Center) .Padding(FMargin(2.f)) .ColumnSpan(2) [ SNew(STextBlock) .Text(NSLOCTEXT("ScopedModifierDetails", "TempVariableDesc", "Temporary value exposed by calculation.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] ]
```

<a id="sym-618453"></a>

## SScopedModBackingDataWidget::SetBackingData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 188 · function

```
void SScopedModBackingDataWidget::SetBackingData(const FAggregatorDetailsBackingData & InBackingData)
```

AST · строки 188–203

```
190 Объявляет — static const FText SnapshotText(NSLOCTEXT("ScopedModifierDetails", "CapturedAttributeSnapshotted", "Snapshotted"));
191 Объявляет — static const FText NotSnapshotText(NSLOCTEXT("ScopedModifierDetails", "CapturedAttributeNotSnapshotted", "Not Snapshotted"));
193 Если (InBackingData != BackingData)
195   Записывает в BackingData значение InBackingData
196   Записывает в CapturedAttributeText значение FText::FromString(BackingData.CaptureDefinition.AttributeToCapture.GetName())
197   Вызывает UEnum::GetDisplayValueAsText(TEXT("GameplayAbilities.EGameplayEffectAttributeCaptureSource"), BackingData.CaptureDefinition.AttributeSource, CapturedAttributeSourceText)
198   Записывает в CapturedAttributeSnapshotText значение BackingData.CaptureDefinition.bSnapshot ? SnapshotText : NotSnapshotText
199   Записывает в TemporaryVariableText значение FText::FromString(BackingData.TransientAggregatorIdentifier.ToString())
201   Записывает в WidgetSwitcherIdx значение (BackingData.AggregatorType == EGameplayEffectScopedModifierAggregatorType::CapturedAttributeBacked) ? 0 : 1
```

<a id="sym-618454"></a>

## SScopedModBackingDataWidget::GetWidgetSwitcherIdx

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 208 · function

```
int32 SScopedModBackingDataWidget::GetWidgetSwitcherIdx() const
```

AST · строки 208–211

```
210 Возвращает WidgetSwitcherIdx
```

<a id="sym-618455"></a>

## SScopedModBackingDataWidget::GetCapturedAttributeText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 214 · function

```
FText SScopedModBackingDataWidget::GetCapturedAttributeText() const
```

AST · строки 214–217

```
216 Возвращает CapturedAttributeText
```

<a id="sym-618456"></a>

## SScopedModBackingDataWidget::GetCapturedAttributeSourceText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 220 · function

```
FText SScopedModBackingDataWidget::GetCapturedAttributeSourceText() const
```

AST · строки 220–223

```
222 Возвращает CapturedAttributeSourceText
```

<a id="sym-618457"></a>

## SScopedModBackingDataWidget::GetCapturedAttributeSnapshotText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 226 · function

```
FText SScopedModBackingDataWidget::GetCapturedAttributeSnapshotText() const
```

AST · строки 226–229

```
228 Возвращает CapturedAttributeSnapshotText
```

<a id="sym-618458"></a>

## SScopedModBackingDataWidget::GetTemporaryVariableText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 232 · function

```
FText SScopedModBackingDataWidget::GetTemporaryVariableText() const
```

AST · строки 232–235

```
234 Возвращает TemporaryVariableText
```

<a id="sym-618459"></a>

## FGameplayEffectExecutionScopedModifierInfoDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 258 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FGameplayEffectExecutionScopedModifierInfoDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 258–362

```
260 Вызывает AvailableBackingData.Empty()
262 Записывает в ScopedModifierStructPropertyHandle значение StructPropertyHandle
264 Объявляет — TSharedPtr<IPropertyHandle> ParentArrayHandle = StructPropertyHandle->GetParentHandle();
265 Объявляет — const bool bIsExecutionDefAttribute = (ParentArrayHandle.IsValid() && ParentArrayHandle->GetProperty()->GetOwner<UObject>() == FGameplayEffectExecutionDefinition::StaticStruct());
267 Если (bIsExecutionDefAttribute)
269   Объявляет — TArray<const void*> StructPtrs;
270   Вызывает StructPropertyHandle->AccessRawData(StructPtrs)
273   Если (StructPtrs.Num() == 1)
275     Объявляет — TSharedPtr<IPropertyHandle> ExecutionDefinitionHandle = ParentArrayHandle->GetParentHandle();
276     Если (ExecutionDefinitionHandle.IsValid())
278       Объявляет — TArray<const void*> ExecutionDefStructs;
279       Вызывает ExecutionDefinitionHandle->AccessRawData(ExecutionDefStructs)
281       Если (ExecutionDefStructs.Num() == 1)
284         Объявляет — const FGameplayEffectExecutionDefinition& ExecutionDef = *reinterpret_cast<const FGameplayEffectExecutionDefinition*>(ExecutionDefStructs[0]);
285         Если (ExecutionDef.CalculationClass)
287           Объявляет — const UGameplayEffectExecutionCalculation* ExecCalcCDO = ExecutionDef.CalculationClass->GetDefaultObject<UGameplayEffectExecutionCalculation>();
288           Если (ensure(ExecCalcCDO))
290             Объявляет — TArray<FGameplayEffectAttributeCaptureDefinition> CaptureDefs;
291             Вызывает ExecCalcCDO->GetValidScopedModifierAttributeCaptureDefinitions(CaptureDefs)
293             Перебор — for (const FGameplayEffectAttributeCaptureDefinition& CurDef : CaptureDefs)
295               Вызывает AvailableBackingData.Add(MakeShareable(new FAggregatorDetailsBackingData(CurDef)))
298             Объявляет — FGameplayTagContainer ValidTransientAggregatorIdentifiers = ExecCalcCDO->GetValidTransientAggregatorIdentifiers();
299             Перебор — for (const FGameplayTag& CurIdentifier : ValidTransientAggregatorIdentifiers)
301               Вызывает AvailableBackingData.Add(MakeShareable(new FAggregatorDetailsBackingData(CurIdentifier)))
310   Если (AvailableBackingData.Num() > 0)
312     Объявляет — TSharedPtr< SComboBox< TSharedPtr<FAggregatorDetailsBackingData> > > BackingComboBox;
314     Операция — StructBuilder.AddCustomRow(NSLOCTEXT("ScopedModifierDetails", "BackingDataLabel", "Backing Data")) .NameContent() [ SNew(STextBlock) .Text(NSLOCTEXT("ScopedModifierDetails", "BackingDataLabel", "Backing Data")) .ToolTipText(NSLOCTEXT("ScopedModifierDetails", "BackingDataTooltip", "The backing data to use to populate the scoped modifier. Only options specified by the execution class are presented here.")) .Font(StructCustomizationUtils.GetRegularFont()) ] .ValueContent() .MinDesiredWidth(350.f) [ SAssignNew(BackingComboBox, SComboBox< TSharedPtr<FAggregatorDetailsBackingData> >) .OptionsSource(&AvailableBackingData) .OnSelectionChanged(this, &FGameplayEffectExecutionScopedModifierInfoDetails::OnBackingDataComboBoxSelectionChanged) .OnGenerateWidget(this, &FGameplayEffectExecutionScopedModifierInfoDetails::OnGenerateBackingDataComboWidget) .Content() [ SAssignNew(PrimaryBackingDataWidget, SScopedModBackingDataWidget) ] ]
336     Если (BackingComboBox.IsValid())
338       Вызывает BackingComboBox->SetSelectedItem(GetCurrentBackingData())
343 Объявляет — uint32 NumChildren;
344 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
348 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
350   Объявляет — const TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
351   Объявляет — const FName ChildPropName = ChildHandle->GetProperty()->GetFName();
353   Объявляет — const bool bAlwaysShowableProperty = ((ChildPropName != GET_MEMBER_NAME_CHECKED(FGameplayEffectExecutionScopedModifierInfo, CapturedAttribute)) && (ChildPropName != GET_MEMBER_NAME_CHECKED(FGameplayEffectExecutionScopedModifierInfo, TransientAggregatorIdentifier)) && (ChildPropName != GET_MEMBER_NAME_CHECKED(FGameplayEffectExecutionScopedModifierInfo, AggregatorType)));
357   Если (!bIsExecutionDefAttribute || bAlwaysShowableProperty)
359     Вызывает StructBuilder.AddProperty(ChildHandle)
```

<a id="sym-618460"></a>

## FGameplayEffectExecutionScopedModifierInfoDetails::OnBackingDataComboBoxSelectionChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 364 · function

```
void FGameplayEffectExecutionScopedModifierInfoDetails::OnBackingDataComboBoxSelectionChanged(TSharedPtr<FAggregatorDetailsBackingData> InSelectedItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 364–373

```
366 Вызывает SetCurrentBackingData(InSelectedItem)
369 Если (PrimaryBackingDataWidget.IsValid())
371   Вызывает PrimaryBackingDataWidget->SetBackingData(*InSelectedItem.Get())
```

<a id="sym-618461"></a>

## FGameplayEffectExecutionScopedModifierInfoDetails::OnGenerateBackingDataComboWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 375 · function

```
TSharedRef<SWidget> FGameplayEffectExecutionScopedModifierInfoDetails::OnGenerateBackingDataComboWidget(TSharedPtr<FAggregatorDetailsBackingData> InItem)
```

AST · строки 375–382

```
377 Объявляет — TSharedPtr<SScopedModBackingDataWidget> NewBackingDataWidget;
378 Вызывает SAssignNew(NewBackingDataWidget, SScopedModBackingDataWidget)
379 Вызывает NewBackingDataWidget->SetBackingData(*InItem.Get())
381 Возвращает NewBackingDataWidget.ToSharedRef()
```

<a id="sym-618462"></a>

## FGameplayEffectExecutionScopedModifierInfoDetails::GetCurrentBackingData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 384 · function

```
TSharedPtr<FAggregatorDetailsBackingData> FGameplayEffectExecutionScopedModifierInfoDetails::GetCurrentBackingData() const
```

AST · строки 384–417

```
386 Если (ScopedModifierStructPropertyHandle.IsValid() && ScopedModifierStructPropertyHandle->GetProperty())
388   Объявляет — TArray<const void*> RawStructPtrs;
389   Вызывает ScopedModifierStructPropertyHandle->AccessRawData(RawStructPtrs)
392   Объявляет — const FGameplayEffectExecutionScopedModifierInfo& ScopedModifierInfo = *reinterpret_cast<const FGameplayEffectExecutionScopedModifierInfo*>(RawStructPtrs[0]);
394   Перебор — for (TSharedPtr<FAggregatorDetailsBackingData> CurBackingData : AvailableBackingData)
396     Если (CurBackingData.IsValid() && (CurBackingData->AggregatorType == ScopedModifierInfo.AggregatorType))
398       Если (ScopedModifierInfo.AggregatorType == EGameplayEffectScopedModifierAggregatorType::CapturedAttributeBacked)
400         Если (ScopedModifierInfo.CapturedAttribute == CurBackingData->CaptureDefinition)
402           Возвращает CurBackingData
405       Иначе
407         Если (ScopedModifierInfo.TransientAggregatorIdentifier == CurBackingData->TransientAggregatorIdentifier)
409           Возвращает CurBackingData
416 Возвращает AvailableBackingData[0]
```

<a id="sym-618463"></a>

## FGameplayEffectExecutionScopedModifierInfoDetails::SetCurrentBackingData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.cpp, строка 419 · function

```
void FGameplayEffectExecutionScopedModifierInfoDetails::SetCurrentBackingData(TSharedPtr<FAggregatorDetailsBackingData> InBackingData)
```

AST · строки 419–449

```
421 Если (ScopedModifierStructPropertyHandle.IsValid() && ScopedModifierStructPropertyHandle->GetProperty() && InBackingData.IsValid())
423   Объявляет — TArray<void*> RawStructPtrs;
424   Вызывает ScopedModifierStructPropertyHandle->AccessRawData(RawStructPtrs)
426   Объявляет — FGameplayEffectExecutionScopedModifierInfo& ScopedModifierInfo = *reinterpret_cast<FGameplayEffectExecutionScopedModifierInfo*>(RawStructPtrs[0]);
428   Объявляет — const bool bSameData = (ScopedModifierInfo.AggregatorType == InBackingData->AggregatorType) && (ScopedModifierInfo.CapturedAttribute == InBackingData->CaptureDefinition) && (ScopedModifierInfo.TransientAggregatorIdentifier == InBackingData->TransientAggregatorIdentifier);
432   Если (!bSameData)
434     Вызывает ScopedModifierStructPropertyHandle->NotifyPreChange()
435     Записывает в ScopedModifierInfo.AggregatorType значение InBackingData->AggregatorType
436     Если (ScopedModifierInfo.AggregatorType == EGameplayEffectScopedModifierAggregatorType::CapturedAttributeBacked)
438       Записывает в ScopedModifierInfo.CapturedAttribute значение InBackingData->CaptureDefinition
439       Записывает в ScopedModifierInfo.TransientAggregatorIdentifier значение FGameplayTag::EmptyTag
441     Иначе
443       Записывает в ScopedModifierInfo.CapturedAttribute значение FGameplayEffectAttributeCaptureDefinition()
444       Записывает в ScopedModifierInfo.TransientAggregatorIdentifier значение InBackingData->TransientAggregatorIdentifier
446     Вызывает ScopedModifierStructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-618464"></a>

## FGameplayEffectExecutionScopedModifierInfoDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.h, строка 20 · prototype

```
TSharedRef<IPropertyTypeCustomization> FGameplayEffectExecutionScopedModifierInfoDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0619.md#sym-618449)

<a id="sym-618465"></a>

## FGameplayEffectExecutionScopedModifierInfoDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.h, строка 23 · prototype

```
void FGameplayEffectExecutionScopedModifierInfoDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0619.md#sym-618450)

Комментарий исходника

```
Overridden to provide the property name
```

<a id="sym-618466"></a>

## FGameplayEffectExecutionScopedModifierInfoDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.h, строка 26 · prototype

```
void FGameplayEffectExecutionScopedModifierInfoDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Комментарий исходника

```
Overridden to allow for a custom selection widget for scoped modifiers inside a custom execution
```

<a id="sym-618467"></a>

## FGameplayEffectExecutionScopedModifierInfoDetails::OnBackingDataComboBoxSelectionChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.h, строка 31 · prototype

```
void FGameplayEffectExecutionScopedModifierInfoDetails::OnBackingDataComboBoxSelectionChanged(TSharedPtr<FAggregatorDetailsBackingData> InSelectedItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0619.md#sym-618460)

Комментарий исходника

```
Delegate called when combo box selection is changed
```

<a id="sym-618468"></a>

## FGameplayEffectExecutionScopedModifierInfoDetails::OnGenerateBackingDataComboWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.h, строка 34 · prototype

```
TSharedRef<SWidget> FGameplayEffectExecutionScopedModifierInfoDetails::OnGenerateBackingDataComboWidget(TSharedPtr<FAggregatorDetailsBackingData> InItem)
```

[Разбор связанной реализации](symbols-0619.md#sym-618461)

Комментарий исходника

```
Called to generate the widgets for custom combo box entries
```

<a id="sym-618469"></a>

## FGameplayEffectExecutionScopedModifierInfoDetails::GetCurrentBackingData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.h, строка 37 · prototype

```
TSharedPtr<FAggregatorDetailsBackingData> FGameplayEffectExecutionScopedModifierInfoDetails::GetCurrentBackingData() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618462)

Комментарий исходника

```
Get the current aggregator backing data, if possible; Otherwise falls back to first available definition from execution class
```

<a id="sym-618470"></a>

## FGameplayEffectExecutionScopedModifierInfoDetails::SetCurrentBackingData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectExecutionScopedModifierInfoDetails.h, строка 40 · prototype

```
void FGameplayEffectExecutionScopedModifierInfoDetails::SetCurrentBackingData(TSharedPtr<FAggregatorDetailsBackingData> InBackingData)
```

[Разбор связанной реализации](symbols-0619.md#sym-618463)

Комментарий исходника

```
Set the current capture definition
```

<a id="sym-618471"></a>

## FGameplayEffectModifierMagnitudeDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectModifierMagnitudeDetails.cpp, строка 10 · function

```
TSharedRef<IPropertyTypeCustomization> FGameplayEffectModifierMagnitudeDetails::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShareable(new FGameplayEffectModifierMagnitudeDetails())
```

<a id="sym-618472"></a>

## FGameplayEffectModifierMagnitudeDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectModifierMagnitudeDetails.cpp, строка 15 · function

```
void FGameplayEffectModifierMagnitudeDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 15–22

```
17 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-618473"></a>

## FGameplayEffectModifierMagnitudeDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectModifierMagnitudeDetails.cpp, строка 24 · function

```
void FGameplayEffectModifierMagnitudeDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 24–70

```
27 Вызывает PropertyToCalcEnumMap.Empty()
28 Вызывает PropertyToCalcEnumMap.Add(FindFieldChecked<FProperty>(FGameplayEffectModifierMagnitude::StaticStruct(), GET_MEMBER_NAME_CHECKED(FGameplayEffectModifierMagnitude, ScalableFloatMagnitude)), EGameplayEffectMagnitudeCalculation::ScalableFloat)
29 Вызывает PropertyToCalcEnumMap.Add(FindFieldChecked<FProperty>(FGameplayEffectModifierMagnitude::StaticStruct(), GET_MEMBER_NAME_CHECKED(FGameplayEffectModifierMagnitude, AttributeBasedMagnitude)), EGameplayEffectMagnitudeCalculation::AttributeBased)
30 Вызывает PropertyToCalcEnumMap.Add(FindFieldChecked<FProperty>(FGameplayEffectModifierMagnitude::StaticStruct(), GET_MEMBER_NAME_CHECKED(FGameplayEffectModifierMagnitude, CustomMagnitude)), EGameplayEffectMagnitudeCalculation::CustomCalculationClass)
31 Вызывает PropertyToCalcEnumMap.Add(FindFieldChecked<FProperty>(FGameplayEffectModifierMagnitude::StaticStruct(), GET_MEMBER_NAME_CHECKED(FGameplayEffectModifierMagnitude, SetByCallerMagnitude)), EGameplayEffectMagnitudeCalculation::SetByCaller)
34 Записывает в MagnitudeCalculationTypePropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayEffectModifierMagnitude, MagnitudeCalculationType))
35 Если (MagnitudeCalculationTypePropertyHandle.IsValid())
37   Вызывает MagnitudeCalculationTypePropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FGameplayEffectModifierMagnitudeDetails::OnCalculationTypeChanged))
38   Вызывает StructBuilder.AddProperty(MagnitudeCalculationTypePropertyHandle.ToSharedRef())
40 Вызывает OnCalculationTypeChanged()
43 Объявляет — TSharedPtr<IPropertyHandle> ScalableFloatMagnitudePropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayEffectModifierMagnitude, ScalableFloatMagnitude));
44 Если (ScalableFloatMagnitudePropertyHandle.IsValid())
46   Объявляет — IDetailPropertyRow& PropRow = StructBuilder.AddProperty(ScalableFloatMagnitudePropertyHandle.ToSharedRef());
47   Вызывает PropRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FGameplayEffectModifierMagnitudeDetails::GetMagnitudeCalculationPropertyVisibility, ScalableFloatMagnitudePropertyHandle->GetProperty())))
50 Объявляет — TSharedPtr<IPropertyHandle> AttributeBasedMagnitudePropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayEffectModifierMagnitude, AttributeBasedMagnitude));
51 Если (AttributeBasedMagnitudePropertyHandle.IsValid())
53   Объявляет — IDetailPropertyRow& PropRow = StructBuilder.AddProperty(AttributeBasedMagnitudePropertyHandle.ToSharedRef());
54   Вызывает PropRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FGameplayEffectModifierMagnitudeDetails::GetMagnitudeCalculationPropertyVisibility, AttributeBasedMagnitudePropertyHandle->GetProperty())))
57 Объявляет — TSharedPtr<IPropertyHandle> CustomMagnitudePropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayEffectModifierMagnitude, CustomMagnitude));
58 Если (CustomMagnitudePropertyHandle.IsValid())
60   Объявляет — IDetailPropertyRow& PropRow = StructBuilder.AddProperty(CustomMagnitudePropertyHandle.ToSharedRef());
61   Вызывает PropRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FGameplayEffectModifierMagnitudeDetails::GetMagnitudeCalculationPropertyVisibility, CustomMagnitudePropertyHandle->GetProperty())))
64 Объявляет — TSharedPtr<IPropertyHandle> SetByCallerPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayEffectModifierMagnitude, SetByCallerMagnitude));
65 Если (SetByCallerPropertyHandle.IsValid())
67   Объявляет — IDetailPropertyRow& PropRow = StructBuilder.AddProperty(SetByCallerPropertyHandle.ToSharedRef());
68   Вызывает PropRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FGameplayEffectModifierMagnitudeDetails::GetMagnitudeCalculationPropertyVisibility, SetByCallerPropertyHandle->GetProperty())))
```

<a id="sym-618474"></a>

## FGameplayEffectModifierMagnitudeDetails::OnCalculationTypeChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectModifierMagnitudeDetails.cpp, строка 72 · function

```
void FGameplayEffectModifierMagnitudeDetails::OnCalculationTypeChanged()
```

AST · строки 72–77

```
74 Объявляет — uint8 EnumVal;
75 Вызывает MagnitudeCalculationTypePropertyHandle->GetValue(EnumVal)
76 Записывает в VisibleCalculationType значение static_cast<EGameplayEffectMagnitudeCalculation>(EnumVal)
```

<a id="sym-618475"></a>

## FGameplayEffectModifierMagnitudeDetails::GetMagnitudeCalculationPropertyVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectModifierMagnitudeDetails.cpp, строка 79 · function

```
EVisibility FGameplayEffectModifierMagnitudeDetails::GetMagnitudeCalculationPropertyVisibility(FProperty * InProperty) const
```

AST · строки 79–83

```
81 Объявляет — const EGameplayEffectMagnitudeCalculation* EnumVal = PropertyToCalcEnumMap.Find(InProperty);
82 Возвращает ((EnumVal && (*EnumVal == VisibleCalculationType)) ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-618476"></a>

## FGameplayEffectModifierMagnitudeDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectModifierMagnitudeDetails.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FGameplayEffectModifierMagnitudeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0619.md#sym-618471)

<a id="sym-618477"></a>

## FGameplayEffectModifierMagnitudeDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectModifierMagnitudeDetails.h, строка 21 · prototype

```
void FGameplayEffectModifierMagnitudeDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0619.md#sym-618472)

Комментарий исходника

```
Overridden to provide the property name
```

<a id="sym-618478"></a>

## FGameplayEffectModifierMagnitudeDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectModifierMagnitudeDetails.h, строка 24 · prototype

```
void FGameplayEffectModifierMagnitudeDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0619.md#sym-618473)

Комментарий исходника

```
Overridden to only show the magnitude that is currently being used based on calculation type
```

<a id="sym-618479"></a>

## FGameplayEffectModifierMagnitudeDetails::OnCalculationTypeChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectModifierMagnitudeDetails.h, строка 29 · prototype

```
void FGameplayEffectModifierMagnitudeDetails::OnCalculationTypeChanged()
```

[Разбор связанной реализации](symbols-0619.md#sym-618474)

Комментарий исходника

```
Called via delegate when the user changes the calculation type
```

<a id="sym-618480"></a>

## FGameplayEffectModifierMagnitudeDetails::GetMagnitudeCalculationPropertyVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayEffectModifierMagnitudeDetails.h, строка 32 · prototype

```
EVisibility FGameplayEffectModifierMagnitudeDetails::GetMagnitudeCalculationPropertyVisibility(FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618475)

Комментарий исходника

```
Visibility delegate for the various methods of calculating magnitude
```

<a id="sym-618481"></a>

## FGameplayModEvaluationChannelSettingsDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayModEvaluationChannelSettingsDetails.cpp, строка 11 · function

```
TSharedRef<IPropertyTypeCustomization> FGameplayModEvaluationChannelSettingsDetails::MakeInstance()
```

AST · строки 11–14

```
13 Возвращает MakeShareable(new FGameplayModEvaluationChannelSettingsDetails())
```

<a id="sym-618482"></a>

## FGameplayModEvaluationChannelSettingsDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayModEvaluationChannelSettingsDetails.cpp, строка 16 · function

```
void FGameplayModEvaluationChannelSettingsDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 16–49

```
19 Записывает в bShouldBeVisible значение UAbilitySystemGlobals::Get().ShouldAllowGameplayModEvaluationChannels()
22 Если (bShouldBeVisible)
24   Объявляет — TSharedPtr<IPropertyHandle> ParentHandle = StructPropertyHandle->GetParentHandle();
25   Цикл с условием — while (ParentHandle.IsValid() && ParentHandle->IsValidHandle())
27     Объявляет — const FString* Meta = ParentHandle->GetInstanceMetaData(FGameplayModEvaluationChannelSettings::ForceHideMetadataKey);
28     Если (Meta && !Meta->IsEmpty())
30       Записывает в bShouldBeVisible значение false
31       Выходит из ближайшего цикла или switch — break;
33     Записывает в ParentHandle значение ParentHandle->GetParentHandle()
37 Если (bShouldBeVisible)
39   Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
45 Иначе
47   Вызывает StructPropertyHandle->MarkHiddenByCustomization()
```

<a id="sym-618483"></a>

## FGameplayModEvaluationChannelSettingsDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayModEvaluationChannelSettingsDetails.cpp, строка 51 · function

```
void FGameplayModEvaluationChannelSettingsDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 51–61

```
53 Если (bShouldBeVisible && StructPropertyHandle->IsValidHandle())
55   Объявляет — TSharedPtr<IPropertyHandle> ChannelHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayModEvaluationChannelSettings, Channel));
56   Если (ChannelHandle.IsValid() && ChannelHandle->IsValidHandle())
58     Вызывает StructBuilder.AddProperty(ChannelHandle.ToSharedRef())
```

<a id="sym-618484"></a>

## FGameplayModEvaluationChannelSettingsDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayModEvaluationChannelSettingsDetails.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FGameplayModEvaluationChannelSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0619.md#sym-618481)

<a id="sym-618485"></a>

## FGameplayModEvaluationChannelSettingsDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayModEvaluationChannelSettingsDetails.h, строка 19 · prototype

```
void FGameplayModEvaluationChannelSettingsDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0619.md#sym-618482)

Комментарий исходника

```
Overridden to provide the property name or hide, if necessary
```

<a id="sym-618486"></a>

## FGameplayModEvaluationChannelSettingsDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayModEvaluationChannelSettingsDetails.h, строка 22 · prototype

```
void FGameplayModEvaluationChannelSettingsDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0619.md#sym-618483)

Комментарий исходника

```
Overridden to allow for possibly being hidden
```

<a id="sym-618487"></a>

## FGameplayTagBlueprintPropertyMappingDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.cpp, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> FGameplayTagBlueprintPropertyMappingDetails::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShareable(new FGameplayTagBlueprintPropertyMappingDetails())
```

<a id="sym-618488"></a>

## FGameplayTagBlueprintPropertyMappingDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.cpp, строка 18 · function

```
void FGameplayTagBlueprintPropertyMappingDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 18–100

```
20 Записывает в NamePropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayTagBlueprintPropertyMapping, PropertyName))
21 Записывает в GuidPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayTagBlueprintPropertyMapping, PropertyGuid))
23 Объявляет — FString SelectedPropertyName;
24 Вызывает NamePropertyHandle->GetValue(SelectedPropertyName)
26 Объявляет — TArray<void*> RawData;
27 Вызывает GuidPropertyHandle->AccessRawData(RawData)
29 Объявляет — FGuid SelectedPropertyGuid;
30 Если (RawData.Num() > 0)
32   Записывает в SelectedPropertyGuid значение *static_cast<FGuid*>(RawData[0])
35 Объявляет — FProperty* FoundProperty = nullptr;
37 Объявляет — TArray<UObject*> OuterObjects;
38 Вызывает NamePropertyHandle->GetOuterObjects(OuterObjects)
40 Перебор — for (UObject* ParentObject : OuterObjects)
42   Если (!ParentObject)
44     Переходит к следующей итерации — continue;
47   Цикл — for (TFieldIterator<FProperty> PropertyIt(ParentObject->GetClass()); PropertyIt; ++PropertyIt)
49     Объявляет — FProperty* Property = *PropertyIt;
50     Если (!Property)
52       Переходит к следующей итерации — continue;
56     Объявляет — const bool bIsValidType = Property->IsA(FBoolProperty::StaticClass()) || Property->IsA(FIntProperty::StaticClass()) || Property->IsA(FFloatProperty::StaticClass());
57     Если (!bIsValidType)
59       Переходит к следующей итерации — continue;
63     Если (!UBlueprint::GetBlueprintFromClass(Property->GetOwnerClass()))
65       Переходит к следующей итерации — continue;
69     Объявляет — FGuid PropertyToTestGuid = GetPropertyGuid(Property);
70     Если (!PropertyToTestGuid.IsValid())
72       Переходит к следующей итерации — continue;
76     Вызывает PropertyOptions.AddUnique(Property)
79     Если (SelectedPropertyGuid == PropertyToTestGuid)
81       Записывает в FoundProperty значение Property
87 Вызывает PropertyOptions.StableSort([](const TFieldPath<FProperty>& A, const TFieldPath<FProperty>& B) { return (A->GetName() < B->GetName()); })
89 Если ((FoundProperty == nullptr) || (FoundProperty != SelectedProperty) || (FoundProperty->GetName() != SelectedPropertyName))
92   Вызывает OnChangeProperty(FoundProperty, ESelectInfo::Direct)
95 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-618489"></a>

## FGameplayTagBlueprintPropertyMappingDetails::CustomizeHeader::__anon25f82bcd0102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.cpp, строка 87 · function

```
FGameplayTagBlueprintPropertyMappingDetails::CustomizeHeader::__anon25f82bcd0102(const TFieldPath<FProperty>& A, const TFieldPath<FProperty>& B)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Возвращает (A->GetName() < B->GetName())
```

<a id="sym-618490"></a>

## FGameplayTagBlueprintPropertyMappingDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.cpp, строка 102 · function

```
void FGameplayTagBlueprintPropertyMappingDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 102–140

```
104 Объявляет — TSharedPtr<IPropertyHandle> TagToMapHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayTagBlueprintPropertyMapping, TagToMap));
105 Объявляет — TSharedPtr<IPropertyHandle> PropertyToEditHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGameplayTagBlueprintPropertyMapping, PropertyToEdit));
108 Вызывает StructBuilder.AddProperty(TagToMapHandle.ToSharedRef())
111 Объявляет — IDetailPropertyRow& PropertyRow = StructBuilder.AddProperty(StructPropertyHandle);
112 Операция — PropertyRow.CustomWidget() .NameContent() [ PropertyToEditHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Left) .MinDesiredWidth(250.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SComboBox< TFieldPath<FProperty> >) .OptionsSource(&PropertyOptions) .OnGenerateWidget(this, &FGameplayTagBlueprintPropertyMappingDetails::GeneratePropertyWidget) .OnSelectionChanged(this, &FGameplayTagBlueprintPropertyMappingDetails::OnChangeProperty) .ContentPadding(FMargin(2.0f, 2.0f)) .ToolTipText(this, &FGameplayTagBlueprintPropertyMappingDetails::GetSelectedValueText) .InitiallySelectedItem(SelectedProperty) [ SNew(STextBlock) .Text(this, &FGameplayTagBlueprintPropertyMappingDetails::GetSelectedValueText) ] ] ]
```

<a id="sym-618491"></a>

## FGameplayTagBlueprintPropertyMappingDetails::OnChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.cpp, строка 142 · function

```
void FGameplayTagBlueprintPropertyMappingDetails::OnChangeProperty(TFieldPath<FProperty> ItemSelected,ESelectInfo::Type SelectInfo)
```

AST · строки 142–159

```
144 Если (NamePropertyHandle.IsValid() && GuidPropertyHandle.IsValid())
146   Записывает в SelectedProperty значение ItemSelected
148   Вызывает NamePropertyHandle->SetValue(GetPropertyName(ItemSelected))
150   Объявляет — TArray<void*> RawData;
151   Вызывает GuidPropertyHandle->AccessRawData(RawData)
153   Если (RawData.Num() > 0)
155     Объявляет — FGuid* RawGuid = static_cast<FGuid*>(RawData[0]);
156     Записывает в *RawGuid значение GetPropertyGuid(ItemSelected)
```

<a id="sym-618492"></a>

## FGameplayTagBlueprintPropertyMappingDetails::GetPropertyGuid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.cpp, строка 161 · function

```
FGuid FGameplayTagBlueprintPropertyMappingDetails::GetPropertyGuid(TFieldPath<FProperty> Property) const
```

AST · строки 161–171

```
163 Объявляет — FGuid Guid;
165 Если (Property != nullptr)
167   Вызывает UBlueprint::GetGuidFromClassByFieldName<FProperty>(Property->GetOwnerClass(), Property->GetFName(), Guid)
170 Возвращает Guid
```

<a id="sym-618493"></a>

## FGameplayTagBlueprintPropertyMappingDetails::GetPropertyName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.cpp, строка 173 · function

```
FString FGameplayTagBlueprintPropertyMappingDetails::GetPropertyName(TFieldPath<FProperty> Property) const
```

AST · строки 173–176

```
175 Возвращает (Property != nullptr ? Property->GetName() : TEXT("None"))
```

<a id="sym-618494"></a>

## FGameplayTagBlueprintPropertyMappingDetails::GeneratePropertyWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.cpp, строка 178 · function

```
TSharedRef<SWidget> FGameplayTagBlueprintPropertyMappingDetails::GeneratePropertyWidget(TFieldPath<FProperty> Property)
```

AST · строки 178–181

```
180 Возвращает SNew(STextBlock).Text(FText::FromString(GetPropertyName(Property.Get())))
```

<a id="sym-618495"></a>

## FGameplayTagBlueprintPropertyMappingDetails::GetSelectedValueText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.cpp, строка 183 · function

```
FText FGameplayTagBlueprintPropertyMappingDetails::GetSelectedValueText() const
```

AST · строки 183–186

```
185 Возвращает FText::FromString(GetPropertyName(SelectedProperty))
```

<a id="sym-618496"></a>

## FGameplayTagBlueprintPropertyMappingDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.h, строка 19 · prototype

```
TSharedRef<IPropertyTypeCustomization> FGameplayTagBlueprintPropertyMappingDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0619.md#sym-618487)

<a id="sym-618497"></a>

## FGameplayTagBlueprintPropertyMappingDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.h, строка 21 · prototype

```
void FGameplayTagBlueprintPropertyMappingDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0619.md#sym-618488)

<a id="sym-618498"></a>

## FGameplayTagBlueprintPropertyMappingDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.h, строка 22 · prototype

```
void FGameplayTagBlueprintPropertyMappingDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0619.md#sym-618490)

<a id="sym-618499"></a>

## FGameplayTagBlueprintPropertyMappingDetails::OnChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.h, строка 26 · prototype

```
void FGameplayTagBlueprintPropertyMappingDetails::OnChangeProperty(TFieldPath<FProperty> ItemSelected,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0619.md#sym-618491)

<a id="sym-618500"></a>

## FGameplayTagBlueprintPropertyMappingDetails::GetPropertyGuid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.h, строка 28 · prototype

```
FGuid FGameplayTagBlueprintPropertyMappingDetails::GetPropertyGuid(TFieldPath<FProperty> Property) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618492)

<a id="sym-618501"></a>

## FGameplayTagBlueprintPropertyMappingDetails::GetPropertyName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.h, строка 29 · prototype

```
FString FGameplayTagBlueprintPropertyMappingDetails::GetPropertyName(TFieldPath<FProperty> Property) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618493)

<a id="sym-618502"></a>

## FGameplayTagBlueprintPropertyMappingDetails::GeneratePropertyWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.h, строка 31 · prototype

```
TSharedRef<SWidget> FGameplayTagBlueprintPropertyMappingDetails::GeneratePropertyWidget(TFieldPath<FProperty> Property)
```

[Разбор связанной реализации](symbols-0619.md#sym-618494)

<a id="sym-618503"></a>

## FGameplayTagBlueprintPropertyMappingDetails::GetSelectedValueText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/GameplayTagBlueprintPropertyMappingDetails.h, строка 33 · prototype

```
FText FGameplayTagBlueprintPropertyMappingDetails::GetSelectedValueText() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618495)

<a id="sym-618504"></a>

## UK2Node_GameplayCueEvent::UK2Node_GameplayCueEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/K2Node_GameplayCueEvent.cpp, строка 20 · function

```
UK2Node_GameplayCueEvent::UK2Node_GameplayCueEvent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–24

```
21 Инициализирует — : Super(ObjectInitializer)
23 Вызывает EventReference.SetExternalMember(GAMEPLAYABILITIES_BlueprintCustomHandler, UGameplayCueInterface::StaticClass())
```

<a id="sym-618505"></a>

## UK2Node_GameplayCueEvent::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/K2Node_GameplayCueEvent.cpp, строка 26 · function

```
void UK2Node_GameplayCueEvent::Serialize(FArchive & Ar)
```

AST · строки 26–37

```
28 Вызывает Super::Serialize(Ar)
30 Если (Ar.IsLoading())
32   Если (Ar.UEVer() < VER_UE4_K2NODE_EVENT_MEMBER_REFERENCE && EventSignatureName_DEPRECATED.IsNone() && EventSignatureClass_DEPRECATED == nullptr)
34     Вызывает EventReference.SetExternalMember(GAMEPLAYABILITIES_BlueprintCustomHandler, UGameplayCueInterface::StaticClass())
```

<a id="sym-618506"></a>

## UK2Node_GameplayCueEvent::GetTooltipText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/K2Node_GameplayCueEvent.cpp, строка 39 · function

```
FText UK2Node_GameplayCueEvent::GetTooltipText() const
```

AST · строки 39–42

```
41 Возвращает FText::Format(LOCTEXT("GameplayCueEvent_Tooltip", "Handle GameplayCue Event {0}"), FText::FromName(CustomFunctionName))
```

<a id="sym-618507"></a>

## UK2Node_GameplayCueEvent::GetNodeTitle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/K2Node_GameplayCueEvent.cpp, строка 44 · function

```
FText UK2Node_GameplayCueEvent::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат FText::FromName с аргументами CustomFunctionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–48

```
46 Возвращает FText::FromName(CustomFunctionName)
```

<a id="sym-618508"></a>

## UK2Node_GameplayCueEvent::IsCompatibleWithGraph

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/K2Node_GameplayCueEvent.cpp, строка 50 · function

```
bool UK2Node_GameplayCueEvent::IsCompatibleWithGraph(UEdGraph const * TargetGraph) const
```

AST · строки 50–58

```
52 Объявляет — bool bIsCompatible = false;
53 Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(TargetGraph))
55   Записывает в bIsCompatible значение Blueprint->GeneratedClass && Blueprint->GeneratedClass->ImplementsInterface(UGameplayCueInterface::StaticClass())
57 Возвращает bIsCompatible && Super::IsCompatibleWithGraph(TargetGraph)
```

<a id="sym-618509"></a>

## UK2Node_GameplayCueEvent::GetMenuActions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/K2Node_GameplayCueEvent.cpp, строка 60 · function

```
void UK2Node_GameplayCueEvent::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 60–100

```
66 Объявляет — UClass* ActionKey = GetClass();
71 Если (!ActionRegistrar.IsOpenForRegistration(ActionKey))
73   Завершает вызов без значения
76 Объявляет — auto CustomizeCueNodeLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode, FName TagName) { UK2Node_GameplayCueEvent* EventNode = CastChecked<UK2Node_GameplayCueEvent>(NewNode); EventNode->CustomFunctionName = TagName; };
82 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
83 Объявляет — FGameplayTag RootTag = Manager.RequestGameplayTag(FName(TEXT("GameplayCue")), false);
84 Если (RootTag.IsValid())
86   Объявляет — FGameplayTagContainer CueTags = Manager.RequestGameplayTagChildren(RootTag);
88   Вызывает CueTags.AddTag(RootTag)
89   Цикл — for (auto TagIt = CueTags.CreateConstIterator(); TagIt; ++TagIt)
91     Объявляет — UBlueprintNodeSpawner::FCustomizeNodeDelegate PostSpawnDelegate = UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(CustomizeCueNodeLambda, TagIt->GetTagName());
93     Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintEventNodeSpawner::Create(GetClass(), TagIt->GetTagName());
94     Вызывает check(NodeSpawner != nullptr)
95     Записывает в NodeSpawner->CustomizeNodeDelegate значение PostSpawnDelegate
97     Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-618510"></a>

## UK2Node_GameplayCueEvent::GetMenuActions::__anon419428660102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/K2Node_GameplayCueEvent.cpp, строка 77 · function

```
UK2Node_GameplayCueEvent::GetMenuActions::__anon419428660102(UEdGraphNode* NewNode, bool bIsTemplateNode, FName TagName)
```

Лямбда AST · строки 77–80

```
76 Захват лямбды — []
78 Объявляет — UK2Node_GameplayCueEvent* EventNode = CastChecked<UK2Node_GameplayCueEvent>(NewNode);
79 Записывает в EventNode->CustomFunctionName значение TagName
```

<a id="sym-618511"></a>

## UK2Node_LatentAbilityCall::UK2Node_LatentAbilityCall

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/K2Node_LatentAbilityCall.cpp, строка 21 · function

```
UK2Node_LatentAbilityCall::UK2Node_LatentAbilityCall(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–28

```
22 Инициализирует — : Super(ObjectInitializer)
24 Если (HasAnyFlags(RF_ClassDefaultObject) == true)
26   Вызывает UK2Node_LatentGameplayTaskCall::RegisterSpecializedTaskNodeClass(GetClass())
```

<a id="sym-618512"></a>

## UK2Node_LatentAbilityCall::IsHandling

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/K2Node_LatentAbilityCall.cpp, строка 30 · function

```
bool UK2Node_LatentAbilityCall::IsHandling(TSubclassOf<UGameplayTask> TaskClass) const
```

AST · строки 30–33

```
32 Возвращает TaskClass && TaskClass->IsChildOf(UAbilityTask::StaticClass())
```

<a id="sym-618513"></a>

## UK2Node_LatentAbilityCall::IsCompatibleWithGraph

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/K2Node_LatentAbilityCall.cpp, строка 35 · function

```
bool UK2Node_LatentAbilityCall::IsCompatibleWithGraph(UEdGraph const * TargetGraph) const
```

AST · строки 35–55

```
37 Объявляет — bool bIsCompatible = false;
39 Объявляет — EGraphType GraphType = TargetGraph->GetSchema()->GetGraphType(TargetGraph);
40 Объявляет — bool const bAllowLatentFuncs = (GraphType == GT_Ubergraph || GraphType == GT_Macro);
42 Если (bAllowLatentFuncs)
44   Объявляет — UBlueprint* MyBlueprint = FBlueprintEditorUtils::FindBlueprintForGraph(TargetGraph);
45   Если (MyBlueprint && MyBlueprint->GeneratedClass)
47     Если (MyBlueprint->GeneratedClass->IsChildOf(UGameplayAbility::StaticClass()))
49       Записывает в bIsCompatible значение true
54 Возвращает bIsCompatible
```

<a id="sym-618514"></a>

## UK2Node_LatentAbilityCall::GetMenuActions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/K2Node_LatentAbilityCall.cpp, строка 57 · function

```
void UK2Node_LatentAbilityCall::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 57–88

```
59 Операция — struct GetMenuActions_Utils { static void SetNodeFunc(UEdGraphNode* NewNode, bool /*bIsTemplateNode*/, TWeakObjectPtr<UFunction> FunctionPtr) { UK2Node_LatentAbilityCall* AsyncTaskNode = CastChecked<UK2Node_LatentAbilityCall>(NewNode); if (FunctionPtr.IsValid()) { UFunction* Func = FunctionPtr.Get(); FObjectProperty* ReturnProp = CastFieldChecked<FObjectProperty>(Func->GetReturnProperty()); AsyncTaskNode->ProxyFactoryFunctionName = Func->GetFName(); AsyncTaskNode->ProxyFactoryClass = Func->GetOuterUClass(); AsyncTaskNode->ProxyClass = ReturnProp->PropertyClass; } } }
76 Объявляет — UClass* NodeClass = GetClass();
77 Вызывает ActionRegistrar.RegisterClassFactoryActions<UAbilityTask>( FBlueprintActionDatabaseRegistrar::FMakeFuncSpawnerDelegate::CreateLambda([NodeClass](const UFunction* FactoryFunc)->UBlueprintNodeSpawner* { UBlueprintNodeSpawner* NodeSpawner = UBlueprintFunctionNodeSpawner::Create(FactoryFunc); check(NodeSpawner != nullptr); NodeSpawner->NodeClass = NodeClass; TWeakObjectPtr<UFunction> FunctionPtr = MakeWeakObjectPtr(const_cast<UFunction*>(FactoryFunc)); NodeSpawner->CustomizeNodeDelegate = UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(GetMenuActions_Utils::SetNodeFunc, FunctionPtr); return NodeSpawner; }) )
```

<a id="sym-618515"></a>

## UK2Node_LatentAbilityCall::GetMenuActions::GetMenuActions_Utils::SetNodeFunc

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/K2Node_LatentAbilityCall.cpp, строка 61 · function

```
void UK2Node_LatentAbilityCall::GetMenuActions::GetMenuActions_Utils::SetNodeFunc(UEdGraphNode * NewNode,bool,TWeakObjectPtr<UFunction> FunctionPtr)
```

AST · строки 61–73

```
63 Объявляет — UK2Node_LatentAbilityCall* AsyncTaskNode = CastChecked<UK2Node_LatentAbilityCall>(NewNode);
64 Если (FunctionPtr.IsValid())
66   Объявляет — UFunction* Func = FunctionPtr.Get();
67   Объявляет — FObjectProperty* ReturnProp = CastFieldChecked<FObjectProperty>(Func->GetReturnProperty());
69   Записывает в AsyncTaskNode->ProxyFactoryFunctionName значение Func->GetFName()
70   Записывает в AsyncTaskNode->ProxyFactoryClass значение Func->GetOuterUClass()
71   Записывает в AsyncTaskNode->ProxyClass значение ReturnProp->PropertyClass
```

<a id="sym-618516"></a>

## UK2Node_LatentAbilityCall::GetMenuActions::__anon482360490102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/K2Node_LatentAbilityCall.cpp, строка 78 · function

```
UBlueprintNodeSpawner * UK2Node_LatentAbilityCall::GetMenuActions::__anon482360490102(const UFunction* FactoryFunc)
```

Лямбда AST · строки 78–87

```
77 Захват лямбды — [NodeClass]
79 Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintFunctionNodeSpawner::Create(FactoryFunc);
80 Вызывает check(NodeSpawner != nullptr)
81 Записывает в NodeSpawner->NodeClass значение NodeClass
83 Объявляет — TWeakObjectPtr<UFunction> FunctionPtr = MakeWeakObjectPtr(const_cast<UFunction*>(FactoryFunc));
84 Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(GetMenuActions_Utils::SetNodeFunc, FunctionPtr)
86 Возвращает NodeSpawner
```

<a id="sym-618517"></a>

## UK2Node_LatentAbilityCall::ValidateNodeDuringCompilation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/K2Node_LatentAbilityCall.cpp, строка 90 · function

```
void UK2Node_LatentAbilityCall::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

AST · строки 90–112

```
92 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
94 Объявляет — UFunction* DelegateSignatureFunction = NULL;
95 Цикл — for (TFieldIterator<FProperty> PropertyIt(ProxyClass); PropertyIt; ++PropertyIt)
97   Если (FMulticastDelegateProperty* Property = CastField<FMulticastDelegateProperty>(*PropertyIt))
99     Если (Property->GetBoolMetaData(FK2Node_LatentAbilityCallHelper_RequiresConnection))
101       Если (UEdGraphPin* DelegateExecPin = FindPin(Property->GetFName()))
103         Если (DelegateExecPin->LinkedTo.Num() < 1)
105           Объявляет — const FText MessageText = FText::Format(LOCTEXT("NoConnectionToRequiredExecPin", "@@ - Unhandled event.  You need something connected to the '{0}' pin"), FText::FromName(Property->GetFName()));
106           Вызывает MessageLog.Warning(*MessageText.ToString(), this)
```

<a id="sym-618518"></a>

## SGameplayAttributeGraphPin::Construct

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeGraphPin.cpp, строка 14 · function

```
void SGameplayAttributeGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 14–19

```
16 Вызывает SGraphPin::Construct( SGraphPin::FArguments(), InGraphPinObj )
17 Записывает в LastSelectedProperty значение nullptr
```

<a id="sym-618519"></a>

## SGameplayAttributeGraphPin::GetDefaultValueWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeGraphPin.cpp, строка 21 · function

```
TSharedRef<SWidget> SGameplayAttributeGraphPin::GetDefaultValueWidget()
```

AST · строки 21–44

```
23 Объявляет — FGameplayAttribute DefaultAttribute;
26 Объявляет — FString DefaultString = GraphPinObj->GetDefaultAsString();
27 Если (!DefaultString.IsEmpty())
29   Объявляет — UScriptStruct* PinLiteralStructType = FGameplayAttribute::StaticStruct();
30   Вызывает PinLiteralStructType->ImportText(*DefaultString, &DefaultAttribute, nullptr, EPropertyPortFlags::PPF_SerializedAsImportText, GError, PinLiteralStructType->GetName(), true)
34 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SGameplayAttributeWidget) .OnAttributeChanged(this, &SGameplayAttributeGraphPin::OnAttributeChanged) .DefaultProperty(DefaultAttribute.GetUProperty()) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .IsEnabled(this, &SGameplayAttributeGraphPin::GetDefaultValueIsEnabled) ]
```

<a id="sym-618520"></a>

## SGameplayAttributeGraphPin::OnAttributeChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeGraphPin.cpp, строка 46 · function

```
void SGameplayAttributeGraphPin::OnAttributeChanged(FProperty * SelectedAttribute)
```

AST · строки 46–62

```
48 Объявляет — FString FinalValue;
49 Объявляет — FGameplayAttribute NewAttributeStruct;
50 Вызывает NewAttributeStruct.SetUProperty(SelectedAttribute)
52 Вызывает FGameplayAttribute::StaticStruct()->ExportText(FinalValue, &NewAttributeStruct, &NewAttributeStruct, nullptr, EPropertyPortFlags::PPF_SerializedAsImportText, nullptr)
54 Если (FinalValue != GraphPinObj->GetDefaultAsString())
56   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangePinValue", "Change Pin Value"));
57   Вызывает GraphPinObj->Modify()
58   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, FinalValue)
61 Записывает в LastSelectedProperty значение SelectedAttribute
```

<a id="sym-618521"></a>

## SGameplayAttributeGraphPin::SLATE_BEGIN_ARGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeGraphPin.h, строка 13 · function

```
SGameplayAttributeGraphPin::SLATE_BEGIN_ARGS(SGameplayAttributeGraphPin)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-618522"></a>

## SGameplayAttributeGraphPin::SLATE_END_ARGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeGraphPin.h, строка 14 · prototype

```
SGameplayAttributeGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-618523"></a>

## SGameplayAttributeGraphPin::GetDefaultValueWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeGraphPin.h, строка 19 · prototype

```
TSharedRef<SWidget> SGameplayAttributeGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0619.md#sym-618519)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-618524"></a>

## SGameplayAttributeGraphPin::OnAttributeChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeGraphPin.h, строка 22 · prototype

```
void SGameplayAttributeGraphPin::OnAttributeChanged(FProperty * SelectedAttribute)
```

[Разбор связанной реализации](symbols-0619.md#sym-618520)

<a id="sym-618525"></a>

## SGameplayAttributeGraphPin::GetDefaultValueIsEnabled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeGraphPin.h, строка 27 · function

```
bool SGameplayAttributeGraphPin::GetDefaultValueIsEnabled() const
```

Возвращает результат применения оператора ! к GraphPinObj->bDefaultValueIsReadOnly.

AST · строки 27–30

```
29 Возвращает !GraphPinObj->bDefaultValueIsReadOnly
```

<a id="sym-618526"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 27 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAttributePicked,FProperty *)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAttributePicked,FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-618527"></a>

## FAttributeViewerNode::FAttributeViewerNode

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 33 · function

```
FAttributeViewerNode::FAttributeViewerNode(FProperty * InAttribute,FString InAttributeName)
```

AST · строки 33–37

```
35 Записывает в Attribute значение InAttribute
36 Записывает в AttributeName значение MakeShareable(new FString(InAttributeName))
```

<a id="sym-618528"></a>

## SAttributeItem::SLATE_BEGIN_ARGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 50 · function

```
SAttributeItem::SLATE_BEGIN_ARGS(SAttributeItem)
```

AST · строки 50–53

```
51 Инициализирует — : _HighlightText() , _TextColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
53 Пустое тело функции.
```

<a id="sym-618529"></a>

## SAttributeItem::SLATE_ARGUMENT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 56 · function

```
SAttributeItem::SLATE_ARGUMENT(FText,HighlightText)
```

Границы Ctags · строки 56–97

```
71 Записывает в AssociatedNode значение InArgs._AssociatedNode
73 Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f, 3.0f, 6.0f, 3.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(*AssociatedNode->AttributeName.Get())) .HighlightText(InArgs._HighlightText) .ColorAndOpacity(this, &SAttributeItem::GetTextColor) .IsEnabled(true) ] ]
90 Записывает в TextColor значение InArgs._TextColor
92 Вызывает STableRow< TSharedPtr<FAttributeViewerNode> >::ConstructInternal( STableRow::FArguments() .ShowSelection(true), InOwnerTableView )
```

<a id="sym-618530"></a>

## SAttributeItem::GetTextColor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 100 · function

```
FSlateColor SAttributeItem::GetTextColor() const
```

AST · строки 100–112

```
102 Объявляет — const TSharedPtr< ITypedTableView< TSharedPtr<FAttributeViewerNode> > > OwnerWidget = OwnerTablePtr.Pin();
103 Объявляет — const TSharedPtr<FAttributeViewerNode>* MyItem = OwnerWidget->Private_ItemFromWidget(this);
104 Объявляет — const bool bIsSelected = OwnerWidget->Private_IsItemSelected(*MyItem);
106 Если (bIsSelected)
108   Возвращает FSlateColor::UseForeground()
111 Возвращает TextColor
```

<a id="sym-618531"></a>

## SAttributeListWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 126 · function

```
SAttributeListWidget::SLATE_BEGIN_ARGS(SAttributeListWidget)
```

AST · строки 126–128

```
127 Пустое тело функции.
```

<a id="sym-618532"></a>

## SAttributeListWidget::SLATE_ARGUMENT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 130 · prototype

```
SAttributeListWidget::SLATE_ARGUMENT(FString,FilterMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-618533"></a>

## SAttributeListWidget::~SAttributeListWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 142 · prototype

```
SAttributeListWidget::~SAttributeListWidget()
```

[Разбор связанной реализации](symbols-0619.md#sym-618538)

<a id="sym-618534"></a>

## SAttributeListWidget::OnFilterTextChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 148 · prototype

```
void SAttributeListWidget::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0619.md#sym-618543)

Комментарий исходника

```
Called by Slate when the filter box changes text.
```

<a id="sym-618535"></a>

## SAttributeListWidget::OnGenerateRowForAttributeViewer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 151 · prototype

```
TSharedRef<ITableRow> SAttributeListWidget::OnGenerateRowForAttributeViewer(TSharedPtr<FAttributeViewerNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0619.md#sym-618541)

Комментарий исходника

```
Creates the row widget when called by Slate when an item appears on the list.
```

<a id="sym-618536"></a>

## SAttributeListWidget::OnAttributeSelectionChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 154 · prototype

```
void SAttributeListWidget::OnAttributeSelectionChanged(TSharedPtr<FAttributeViewerNode> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0619.md#sym-618544)

Комментарий исходника

```
Called by Slate when an item is selected from the tree/list.
```

<a id="sym-618537"></a>

## SAttributeListWidget::UpdatePropertyOptions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 157 · prototype

```
TSharedPtr<FAttributeViewerNode> SAttributeListWidget::UpdatePropertyOptions()
```

[Разбор связанной реализации](symbols-0619.md#sym-618542)

Комментарий исходника

```
Updates the list of items in the dropdown menu
```

<a id="sym-618538"></a>

## SAttributeListWidget::~SAttributeListWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 178 · function

```
SAttributeListWidget::~SAttributeListWidget()
```

AST · строки 178–184

```
180 Если (OnAttributePicked.IsBound())
182   Вызывает OnAttributePicked.Unbind()
```

<a id="sym-618539"></a>

## SAttributeListWidget::Construct

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 186 · function

```
void SAttributeListWidget::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 186–248

```
188 Операция — struct Local { static void AttributeToStringArray(const FProperty& Property, OUT TArray< FString >& StringArray) { UClass* Class = Property.GetOwnerClass(); if ((Class->IsChildOf(UAttributeSet::StaticClass()) && !Class->ClassGeneratedBy) || (Class->IsChildOf(UAbilitySystemComponent::StaticClass()) && !Class->ClassGeneratedBy)) { StringArray.Add(FString::Printf(TEXT("%s.%s"), *Class->GetName(), *Property.GetName())); } } }
201 Записывает в FilterMetaData значение InArgs._FilterMetaData
202 Записывает в OnAttributePicked значение InArgs._OnAttributePickedDelegate
205 Записывает в AttributeTextFilter значение MakeShareable(new FAttributeTextFilter(FAttributeTextFilter::FItemToStringArray::CreateStatic(&Local::AttributeToStringArray)))
207 Вызывает UpdatePropertyOptions()
209 Объявляет — TSharedPtr< SWidget > ClassViewerContent;
211 Операция — SAssignNew(ClassViewerContent, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SearchBoxPtr, SSearchBox) .HintText(NSLOCTEXT("Abilities", "SearchBoxHint", "Search Attributes")) .OnTextChanged(this, &SAttributeListWidget::OnFilterTextChanged) .DelayChangeNotificationsWhileTyping(true) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Visibility(EVisibility::Collapsed) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(AttributeList, SListView<TSharedPtr< FAttributeViewerNode > >) .Visibility(EVisibility::Visible) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&PropertyOptions) // Generates the actual widget for a tree item .OnGenerateRow(this, &SAttributeListWidget::OnGenerateRowForAttributeViewer) // Find out when the user selects something in the tree .OnSelectionChanged(this, &SAttributeListWidget::OnAttributeSelectionChanged) ]
244 Операция — ChildSlot [ ClassViewerContent.ToSharedRef() ]
```

<a id="sym-618540"></a>

## SAttributeListWidget::Construct::Local::AttributeToStringArray

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 190 · function

```
void SAttributeListWidget::Construct::Local::AttributeToStringArray(const FProperty & Property,OUT TArray<FString> & StringArray)
```

AST · строки 190–198

```
192 Объявляет — UClass* Class = Property.GetOwnerClass();
193 Если ((Class->IsChildOf(UAttributeSet::StaticClass()) && !Class->ClassGeneratedBy) || (Class->IsChildOf(UAbilitySystemComponent::StaticClass()) && !Class->ClassGeneratedBy))
196   Вызывает StringArray.Add(FString::Printf(TEXT("%s.%s"), *Class->GetName(), *Property.GetName()))
```

<a id="sym-618541"></a>

## SAttributeListWidget::OnGenerateRowForAttributeViewer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 250 · function

```
TSharedRef<ITableRow> SAttributeListWidget::OnGenerateRowForAttributeViewer(TSharedPtr<FAttributeViewerNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 250–258

```
252 Объявляет — TSharedRef< SAttributeItem > ReturnRow = SNew(SAttributeItem, OwnerTable) .HighlightText(SearchBoxPtr->GetText()) .TextColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.f)) .AssociatedNode(Item);
257 Возвращает ReturnRow
```

<a id="sym-618542"></a>

## SAttributeListWidget::UpdatePropertyOptions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 260 · function

```
TSharedPtr<FAttributeViewerNode> SAttributeListWidget::UpdatePropertyOptions()
```

AST · строки 260–338

```
262 Вызывает PropertyOptions.Empty()
263 Объявляет — TSharedPtr<FAttributeViewerNode> InitiallySelected = MakeShareable(new FAttributeViewerNode(nullptr, "None"));
265 Вызывает PropertyOptions.Add(InitiallySelected)
268 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
270   Объявляет — UClass *Class = *ClassIt;
271   Если (Class->IsChildOf(UAttributeSet::StaticClass()) && !Class->ClassGeneratedBy)
274     Если (Class->HasMetaData(TEXT("HideInDetailsView")))
276       Переходит к следующей итерации — continue;
279     Цикл — for (TFieldIterator<FProperty> PropertyIt(Class, EFieldIteratorFlags::ExcludeSuper); PropertyIt; ++PropertyIt)
281       Объявляет — FProperty *Property = *PropertyIt;
284       Если (!FGameplayAttribute::IsSupportedProperty(Property))
286         Переходит к следующей итерации — continue;
290       Если (AttributeTextFilter.IsValid() && !AttributeTextFilter->PassesFilter(*Property))
292         Переходит к следующей итерации — continue;
296       Если (!FilterMetaData.IsEmpty() && Property->HasMetaData(*FilterMetaData))
298         Переходит к следующей итерации — continue;
302       Если (Property->HasMetaData(TEXT("HideInDetailsView")))
304         Переходит к следующей итерации — continue;
307       Объявляет — TSharedPtr<FAttributeViewerNode> SelectableProperty = MakeShareable(new FAttributeViewerNode(Property, FString::Printf(TEXT("%s.%s"), *Class->GetName(), *Property->GetName())));
308       Вызывает PropertyOptions.Add(SelectableProperty)
313   Если (Class->IsChildOf(UAbilitySystemComponent::StaticClass()) && !Class->ClassGeneratedBy)
315     Цикл — for (TFieldIterator<FProperty> PropertyIt(Class, EFieldIteratorFlags::ExcludeSuper); PropertyIt; ++PropertyIt)
317       Объявляет — FProperty* Property = *PropertyIt;
320       Если (Property->HasMetaData(TEXT("SystemGameplayAttribute")) == false)
322         Переходит к следующей итерации — continue;
326       Если (AttributeTextFilter.IsValid() && !AttributeTextFilter->PassesFilter(*Property))
328         Переходит к следующей итерации — continue;
331       Объявляет — TSharedPtr<FAttributeViewerNode> SelectableProperty = MakeShareable(new FAttributeViewerNode(Property, FString::Printf(TEXT("%s.%s"), *Class->GetName(), *Property->GetName())));
332       Вызывает PropertyOptions.Add(SelectableProperty)
337 Возвращает InitiallySelected
```

<a id="sym-618543"></a>

## SAttributeListWidget::OnFilterTextChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 340 · function

```
void SAttributeListWidget::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 340–346

```
342 Вызывает AttributeTextFilter->SetRawFilterText(InFilterText)
343 Вызывает SearchBoxPtr->SetError(AttributeTextFilter->GetFilterErrorText())
345 Вызывает UpdatePropertyOptions()
```

<a id="sym-618544"></a>

## SAttributeListWidget::OnAttributeSelectionChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 348 · function

```
void SAttributeListWidget::OnAttributeSelectionChanged(TSharedPtr<FAttributeViewerNode> Item,ESelectInfo::Type SelectInfo)
```

Передаёт управление OnAttributePicked.ExecuteIfBound с аргументами Item->Attribute. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает OnAttributePicked.ExecuteIfBound(Item->Attribute)
```

<a id="sym-618545"></a>

## SGameplayAttributeWidget::Construct

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 353 · function

```
void SGameplayAttributeWidget::Construct(const FArguments & InArgs)
```

AST · строки 353–389

```
355 Записывает в FilterMetaData значение InArgs._FilterMetaData
356 Записывает в OnAttributeChanged значение InArgs._OnAttributeChanged
357 Записывает в SelectedProperty значение InArgs._DefaultProperty
359 Объявляет — TWeakPtr<SGameplayAttributeWidget> WeakSelf = StaticCastWeakPtr<SGameplayAttributeWidget>(AsWeak());
361 Операция — ChildSlot [ SNew(SBorder) .OnMouseButtonDown_Lambda([WeakSelf](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { const TSharedPtr<SGameplayAttributeWidget> Self = WeakSelf.Pin(); if (Self.IsValid() && MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton)) { Self->OnMenu(MouseEvent); return FReply::Handled(); } return FReply::Unhandled(); }) .Padding(0.0f) .BorderImage(FStyleDefaults::GetNoBrush()) [ // set up the combo button SAssignNew(ComboButton, SComboButton) .OnGetMenuContent(this, &SGameplayAttributeWidget::GenerateAttributePicker) .ContentPadding(FMargin(2.0f, 2.0f)) .ToolTipText(this, &SGameplayAttributeWidget::GetSelectedValueAsString) .ButtonContent() [ SNew(STextBlock) .Text(this, &SGameplayAttributeWidget::GetSelectedValueAsString) ] ] ]
```

<a id="sym-618546"></a>

## SGameplayAttributeWidget::Construct::__anon56e635f00102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 365 · function

```
SGameplayAttributeWidget::Construct::__anon56e635f00102(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 365–373

```
364 Захват лямбды — [WeakSelf]
366 Объявляет — const TSharedPtr<SGameplayAttributeWidget> Self = WeakSelf.Pin();
367 Если (Self.IsValid() && MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
369   Вызывает Self->OnMenu(MouseEvent)
370   Возвращает FReply::Handled()
372 Возвращает FReply::Unhandled()
```

<a id="sym-618547"></a>

## SGameplayAttributeWidget::OnCopyAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 391 · function

```
void SGameplayAttributeWidget::OnCopyAttribute(FProperty * AttributeProperty)
```

AST · строки 391–405

```
393 Объявляет — FGameplayAttribute Attribute(AttributeProperty);
395 Если (Attribute.IsValid())
397   Если (const TObjectPtr<UObject> OwnerObject = Attribute.GetAttributeSetClass()->GetDefaultObject(false))
399     Объявляет — FString ExportedString;
401     Вызывает FGameplayAttribute::StaticStruct()->ExportText(ExportedString, &Attribute, &Attribute, OwnerObject, 0, nullptr)
402     Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedString)
```

<a id="sym-618548"></a>

## AttributeTryImportTextFromClipboard

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 407 · function

```
FGameplayAttribute AttributeTryImportTextFromClipboard()
```

AST · строки 407–417

```
409 Объявляет — FString PastedText;
410 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
412 Объявляет — FOutputDeviceNull NullOut;
413 Объявляет — FGameplayAttribute Attribute;
414 Вызывает FGameplayAttribute::StaticStruct()->ImportText(*PastedText, &Attribute, /*OwnerObject*/nullptr, 0, &NullOut, FGameplayAttribute::StaticStruct()->GetName(), /*bAllowNativeOverride*/true)
416 Возвращает Attribute
```

<a id="sym-618549"></a>

## SGameplayAttributeWidget::CanPaste

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 419 · function

```
bool SGameplayAttributeWidget::CanPaste() const
```

AST · строки 419–424

```
421 Объявляет — const FGameplayAttribute Attribute = AttributeTryImportTextFromClipboard();
423 Возвращает Attribute.IsValid()
```

<a id="sym-618550"></a>

## SGameplayAttributeWidget::OnPasteAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 426 · function

```
void SGameplayAttributeWidget::OnPasteAttribute()
```

AST · строки 426–437

```
428 Объявляет — const FGameplayAttribute Attribute = AttributeTryImportTextFromClipboard();
430 Если (Attribute.IsValid())
432   Объявляет — FScopedTransaction Transaction(LOCTEXT("GameplayAttributeWidget_PasteAttribute", "Paste Gameplay Attribute"));
434   Записывает в SelectedProperty значение Attribute.GetUProperty()
435   Вызывает OnAttributeChanged.ExecuteIfBound(SelectedProperty)
```

<a id="sym-618551"></a>

## SGameplayAttributeWidget::OnMenu

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 439 · function

```
void SGameplayAttributeWidget::OnMenu(const FPointerEvent & MouseEvent)
```

AST · строки 439–498

```
441 Объявляет — FMenuBuilder MenuBuilder(/*bShouldCloseWindowAfterMenuSelection=*/ true, /*CommandList=*/ nullptr);
443 Объявляет — FGameplayAttribute SelectedAttribute(SelectedProperty);
445 Объявляет — auto IsValidAttribute = [](const FGameplayAttribute& Attribute) { return Attribute.IsValid(); };
450 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GameplayAttribute_SearchForReferences", "Search For References"), FText::Format(LOCTEXT("GameplayAttributeWidget_SearchForReferencesTooltip", "Find references to attribute {0}"), GetSelectedValueAsString()), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Search"), FUIAction(FExecuteAction::CreateLambda([&]() { const FText AttributeName = GetSelectedValueAsString(); if (FEditorDelegates::OnOpenReferenceViewer.IsBound() && !AttributeName.IsEmpty()) { TArray<FAssetIdentifier> AssetIdentifiers; AssetIdentifiers.Emplace(FGameplayAttribute::StaticStruct(), *AttributeName.ToString()); FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, FReferenceViewerParams()); } })) )
466 Вызывает MenuBuilder.AddSeparator()
468 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("PropertyView", "CopyProperty", "Copy"), FText::Format(LOCTEXT("GameplayAttributeWidget_CopyAttributeTooltip", "Copy attribute {0} to clipboard"), GetSelectedValueAsString()), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayAttributeWidget::OnCopyAttribute, SelectedProperty), FCanExecuteAction::CreateLambda(IsValidAttribute, SelectedAttribute)))
474 Объявляет — const FGameplayAttribute Attribute = AttributeTryImportTextFromClipboard();
475 Объявляет — FText FormattedPastedAttribute;
477 Если (Attribute.GetUProperty())
479   Объявляет — UClass* Class = Attribute.GetUProperty()->GetOwnerClass();
480   Объявляет — FString PropertyString = FString::Printf(TEXT("%s.%s"), *Class->GetName(), *Attribute.GetUProperty()->GetName());
481   Записывает в FormattedPastedAttribute значение FText::FromString(PropertyString)
483 Иначе
485   Записывает в FormattedPastedAttribute значение FText::FromString(TEXT("None"))
488 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("PropertyView", "PasteProperty", "Paste"), FText::Format(LOCTEXT("GameplayAttributeWidget_PasteAttributeTooltip", "Paste attribute ({0}) from clipboard."), FormattedPastedAttribute), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Paste"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayAttributeWidget::OnPasteAttribute), FCanExecuteAction::CreateSP(this, &SGameplayAttributeWidget::CanPaste)))
495 Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
496 Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
```

<a id="sym-618552"></a>

## SGameplayAttributeWidget::OnMenu::__anon56e635f00202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 446 · function

```
SGameplayAttributeWidget::OnMenu::__anon56e635f00202(const FGameplayAttribute& Attribute)
```

Лямбда AST · строки 446–448

```
445 Захват лямбды — []
447 Возвращает Attribute.IsValid()
```

<a id="sym-618553"></a>

## SGameplayAttributeWidget::OnMenu::__anon56e635f00302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 455 · function

```
SGameplayAttributeWidget::OnMenu::__anon56e635f00302()
```

Лямбда AST · строки 455–463

```
454 Захват лямбды — [&]
456 Объявляет — const FText AttributeName = GetSelectedValueAsString();
457 Если (FEditorDelegates::OnOpenReferenceViewer.IsBound() && !AttributeName.IsEmpty())
459   Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
460   Вызывает AssetIdentifiers.Emplace(FGameplayAttribute::StaticStruct(), *AttributeName.ToString())
461   Вызывает FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, FReferenceViewerParams())
```

<a id="sym-618554"></a>

## SGameplayAttributeWidget::OnAttributePicked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 500 · function

```
void SGameplayAttributeWidget::OnAttributePicked(FProperty * InProperty)
```

AST · строки 500–512

```
502 Если (OnAttributeChanged.IsBound())
504   Вызывает OnAttributeChanged.Execute(InProperty)
508 Записывает в SelectedProperty значение InProperty
511 Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-618555"></a>

## SGameplayAttributeWidget::GenerateAttributePicker

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 514 · function

```
TSharedRef<SWidget> SGameplayAttributeWidget::GenerateAttributePicker()
```

AST · строки 514–531

```
516 Объявляет — FOnAttributePicked OnPicked(FOnAttributePicked::CreateRaw(this, &SGameplayAttributeWidget::OnAttributePicked));
518 Возвращает SNew(SBox) .WidthOverride(280) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MaxHeight(500) [ SNew(SAttributeListWidget) .OnAttributePickedDelegate(OnPicked) .FilterMetaData(FilterMetaData) ] ]
```

<a id="sym-618556"></a>

## SGameplayAttributeWidget::GetSelectedValueAsString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.cpp, строка 533 · function

```
FText SGameplayAttributeWidget::GetSelectedValueAsString() const
```

AST · строки 533–543

```
535 Если (SelectedProperty)
537   Объявляет — UClass* Class = SelectedProperty->GetOwnerClass();
538   Объявляет — FString PropertyString = FString::Printf(TEXT("%s.%s"), *Class->GetName(), *SelectedProperty->GetName());
539   Возвращает FText::FromString(PropertyString)
542 Возвращает FText::FromString(TEXT("None"))
```

<a id="sym-618557"></a>

## SGameplayAttributeWidget::DECLARE_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.h, строка 16 · function

```
SGameplayAttributeWidget::DECLARE_DELEGATE_OneParam(FOnAttributeChanged,FProperty *)
```

Границы Ctags · строки 16–21

```
21 Пустое тело функции.
```

<a id="sym-618558"></a>

## SGameplayAttributeWidget::SLATE_ARGUMENT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.h, строка 22 · prototype

```
SGameplayAttributeWidget::SLATE_ARGUMENT(FString,FilterMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-618559"></a>

## SGameplayAttributeWidget::GenerateAttributePicker

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.h, строка 31 · prototype

```
TSharedRef<SWidget> SGameplayAttributeWidget::GenerateAttributePicker()
```

[Разбор связанной реализации](symbols-0619.md#sym-618555)

<a id="sym-618560"></a>

## SGameplayAttributeWidget::GetSelectedValueAsString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.h, строка 33 · prototype

```
FText SGameplayAttributeWidget::GetSelectedValueAsString() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618556)

<a id="sym-618561"></a>

## SGameplayAttributeWidget::OnMenu

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.h, строка 36 · prototype

```
void SGameplayAttributeWidget::OnMenu(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0619.md#sym-618551)

Комментарий исходника

```
Called when the widget is clicked using RMB
```

<a id="sym-618562"></a>

## SGameplayAttributeWidget::OnCopyAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.h, строка 38 · prototype

```
void SGameplayAttributeWidget::OnCopyAttribute(FProperty * AttributeProperty)
```

[Разбор связанной реализации](symbols-0619.md#sym-618547)

<a id="sym-618563"></a>

## SGameplayAttributeWidget::CanPaste

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.h, строка 39 · prototype

```
bool SGameplayAttributeWidget::CanPaste() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618549)

<a id="sym-618564"></a>

## SGameplayAttributeWidget::OnPasteAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.h, строка 40 · prototype

```
void SGameplayAttributeWidget::OnPasteAttribute()
```

[Разбор связанной реализации](symbols-0619.md#sym-618550)

<a id="sym-618565"></a>

## SGameplayAttributeWidget::OnAttributePicked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayAttributeWidget.h, строка 43 · prototype

```
void SGameplayAttributeWidget::OnAttributePicked(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0619.md#sym-618554)

Комментарий исходника

```
Handles updates when the selected attribute changes
```

<a id="sym-618566"></a>

## FGCTreeItem::FGCTreeItem

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 72 · function

```
FGCTreeItem::FGCTreeItem()
```

Выполняет присваивание TranslationUniqueID из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в TranslationUniqueID значение 0
```

<a id="sym-618567"></a>

## FGCTreeItem::~FGCTreeItem

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 76 · function

```
FGCTreeItem::~FGCTreeItem()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-618568"></a>

## FGCFilterTreeItem::~FGCFilterTreeItem

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 99 · function

```
FGCFilterTreeItem::~FGCFilterTreeItem()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-618569"></a>

## SGameplayCueEditorImpl::Construct

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 114 · prototype

```
void SGameplayCueEditorImpl::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0619.md#sym-618623)

<a id="sym-618570"></a>

## SGameplayCueEditorImpl::DetermineAddNewTagWidgetVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 117 · prototype

```
EVisibility SGameplayCueEditorImpl::DetermineAddNewTagWidgetVisibility() const
```

Комментарий исходника

```
Helper function to determine the visibility of the Add New Tag widget
```

<a id="sym-618571"></a>

## SGameplayCueEditorImpl::DetermineExpandableUIVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 120 · prototype

```
EVisibility SGameplayCueEditorImpl::DetermineExpandableUIVisibility() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618625)

Комментарий исходника

```
Helper functions to expand or collapse the add new tag widget
```

<a id="sym-618572"></a>

## SGameplayCueEditorImpl::GetAddTagSectionExpansionState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 121 · prototype

```
ECheckBoxState SGameplayCueEditorImpl::GetAddTagSectionExpansionState() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618626)

<a id="sym-618573"></a>

## SGameplayCueEditorImpl::OnAddTagSectionExpansionStateChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 122 · prototype

```
void SGameplayCueEditorImpl::OnAddTagSectionExpansionStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0619.md#sym-618627)

<a id="sym-618574"></a>

## SGameplayCueEditorImpl::OnNewGameplayCueTagCommited

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 187 · function

```
void SGameplayCueEditorImpl::OnNewGameplayCueTagCommited(const FString & TagName,const FString & TagComment,const FName & TagSource)
```

AST · строки 187–198

```
189 Объявляет — FScopedSlowTask SlowTask(0.f, LOCTEXT("AddingNewGameplaycue", "Adding new GameplayCue Tag"));
190 Вызывает SlowTask.MakeDialog()
192 Вызывает check(!TagName.IsEmpty())
194 Объявляет — TSharedPtr<FGameplayTagNode> TagNode = UGameplayTagsManager::Get().FindTagNode(FName(*TagName));
195 Объявляет — const FGameplayTag* NewTag = TagNode.IsValid() ? &TagNode->GetCompleteTag() : nullptr;
197 Вызывает UpdateGameplayCueListItems(NewTag)
```

<a id="sym-618575"></a>

## SGameplayCueEditorImpl::IsValidTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 200 · function

```
bool SGameplayCueEditorImpl::IsValidTag(const FString & TagName,FText * ErrorMsg) const
```

AST · строки 200–212

```
202 Если (!TagName.StartsWith(CueTagPrefix))
204   Если (ErrorMsg)
206     Записывает в *ErrorMsg значение FText::Format(LOCTEXT("BadPrefixError", "Gameplay cue tags must start with {0}"), FText::FromString(CueTagPrefix))
208   Возвращает false
211 Возвращает true
```

<a id="sym-618576"></a>

## SGameplayCueEditorImpl::OnSearchTagCommited

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 214 · function

```
void SGameplayCueEditorImpl::OnSearchTagCommited(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 214–224

```
216 Если (InCommitType == ETextCommit::OnEnter || InCommitType == ETextCommit::OnCleared || InCommitType == ETextCommit::OnUserMovedFocus)
218   Если (SearchText.EqualTo(InText) == false)
220     Записывает в SearchText значение InText
221     Вызывает UpdateGameplayCueListItems()
```

<a id="sym-618577"></a>

## SGameplayCueEditorImpl::DoSearch

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 226 · function

```
FReply SGameplayCueEditorImpl::DoSearch()
```

AST · строки 226–230

```
228 Вызывает UpdateGameplayCueListItems()
229 Возвращает FReply::Handled()
```

<a id="sym-618578"></a>

## SGameplayCueEditorImpl::OnFilterMenuOpenChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 233 · function

```
void SGameplayCueEditorImpl::OnFilterMenuOpenChanged(bool bOpen)
```

AST · строки 233–240

```
235 Если (bOpen == false && bFilterIDsDirty)
237   Вызывает UpdateGameplayCueListItems()
238   Записывает в bFilterIDsDirty значение false
```

<a id="sym-618579"></a>

## SGameplayCueEditorImpl::HandleShowAllCheckedStateChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 242 · function

```
void SGameplayCueEditorImpl::HandleShowAllCheckedStateChanged(ECheckBoxState NewValue)
```

AST · строки 242–246

```
244 Записывает в bShowAll значение (NewValue == ECheckBoxState::Unchecked)
245 Вызывает UpdateGameplayCueListItems()
```

<a id="sym-618580"></a>

## SGameplayCueEditorImpl::HandleShowAllOverridesCheckedStateChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 248 · function

```
void SGameplayCueEditorImpl::HandleShowAllOverridesCheckedStateChanged(ECheckBoxState NewValue)
```

AST · строки 248–252

```
250 Записывает в bShowAllOverrides значение (NewValue == ECheckBoxState::Checked)
251 Вызывает UpdateGameplayCueListItems()
```

<a id="sym-618581"></a>

## SGameplayCueEditorImpl::HandleShowOnLeafTagsCheckedStateChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 254 · function

```
void SGameplayCueEditorImpl::HandleShowOnLeafTagsCheckedStateChanged(ECheckBoxState NewValue)
```

AST · строки 254–258

```
256 Записывает в bShowOnlyLeafTags значение (NewValue == ECheckBoxState::Checked)
257 Вызывает UpdateGameplayCueListItems()
```

<a id="sym-618582"></a>

## SGameplayCueEditorImpl::HandleShowAllCheckBoxIsChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 260 · function

```
ECheckBoxState SGameplayCueEditorImpl::HandleShowAllCheckBoxIsChecked() const
```

Выбирает возвращаемое выражение по условию bShowAll. При истинном условии вычисляется ECheckBoxState::Unchecked, при ложном — ECheckBoxState::Checked.

AST · строки 260–263

```
262 Возвращает bShowAll ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-618583"></a>

## SGameplayCueEditorImpl::HandleShowAllOverridesCheckBoxIsChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 265 · function

```
ECheckBoxState SGameplayCueEditorImpl::HandleShowAllOverridesCheckBoxIsChecked() const
```

Выбирает возвращаемое выражение по условию bShowAllOverrides. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 265–268

```
267 Возвращает bShowAllOverrides ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-618584"></a>

## SGameplayCueEditorImpl::HandleShowOnlyLeafTagsCheckBoxIsChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 270 · function

```
ECheckBoxState SGameplayCueEditorImpl::HandleShowOnlyLeafTagsCheckBoxIsChecked() const
```

Выбирает возвращаемое выражение по условию bShowOnlyLeafTags. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 270–273

```
272 Возвращает bShowOnlyLeafTags ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-618585"></a>

## SGameplayCueEditorImpl::HandleNotify_OpenAssetInEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 275 · function

```
void SGameplayCueEditorImpl::HandleNotify_OpenAssetInEditor(FString AssetName,int AssetType)
```

AST · строки 275–299

```
277 Если (AssetType == 0)
279   Если ( SearchBoxPtr.IsValid() )
281     Вызывает SearchBoxPtr->SetText(FText::FromString(AssetName))
284   Записывает в SearchText значение FText::FromString(AssetName)
285   Вызывает UpdateGameplayCueListItems()
287   Если (GameplayCueListItems.Num() == 1)
289     Если (GameplayCueListItems[0]->GameplayCueNotifyObj.IsValid())
291       Вызывает SGameplayCueEditor::OpenEditorForNotify(GameplayCueListItems[0]->GameplayCueNotifyObj.ToString())
293     Иначе
293       Если (GameplayCueListItems[0]->FunctionPtr.IsValid())
295         Вызывает SGameplayCueEditor::OpenEditorForNotify(GameplayCueListItems[0]->FunctionPtr->GetOuter()->GetPathName())
```

<a id="sym-618586"></a>

## SGameplayCueEditorImpl::HandleNotify_FindAssetInEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 301 · function

```
void SGameplayCueEditorImpl::HandleNotify_FindAssetInEditor(FString AssetName,int AssetType)
```

AST · строки 301–313

```
303 Если (AssetType == 0)
305   Если ( SearchBoxPtr.IsValid() )
307     Вызывает SearchBoxPtr->SetText(FText::FromString(AssetName))
310   Записывает в SearchText значение FText::FromString(AssetName)
311   Вызывает UpdateGameplayCueListItems()
```

<a id="sym-618587"></a>

## SGameplayCueEditorImpl::GetFilterListContent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 318 · function

```
TSharedRef<SWidget> SGameplayCueEditorImpl::GetFilterListContent()
```

AST · строки 318–344

```
320 Если (FilterTreeView.IsValid() == false)
322   Вызывает SAssignNew(FilterTreeView, SFilterTreeView) .TreeItemsSource(&FilterListItems) .OnGenerateRow(this, &SGameplayCueEditorImpl::OnGenerateWidgetForFilterListView) .OnGetChildren( this, &SGameplayCueEditorImpl::OnGetFilterChildren ) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(CueTagColumnName) .DefaultLabel(NSLOCTEXT("GameplayCueEditor", "GameplayCueTagTrans", "Translator")) )
334 Вызывает UpdateFilterListItems()
335 Вызывает ExpandFilterItems()
336 Записывает в bFilterIDsDirty значение false
338 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ FilterTreeView.ToSharedRef() ]
```

<a id="sym-618588"></a>

## SGameplayCueEditorImpl::OnGenerateWidgetForGameplayCueListView

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 347 · prototype

```
TSharedRef<ITableRow> SGameplayCueEditorImpl::OnGenerateWidgetForGameplayCueListView(TSharedPtr<FGCTreeItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Комментарий исходника

```
Builds widget for rows in the GameplayCue Editor tab
```

<a id="sym-618589"></a>

## SGameplayCueEditorImpl::OnFilterStateChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 349 · function

```
void SGameplayCueEditorImpl::OnFilterStateChanged(ECheckBoxState NewValue,TSharedPtr<FGCFilterTreeItem> Item)
```

AST · строки 349–361

```
351 Если (NewValue == ECheckBoxState::Checked)
353   Вызывает FilterIds.AddUnique(Item->Data.UniqueID)
354   Записывает в bFilterIDsDirty значение true
356 Иначе
356   Если (NewValue == ECheckBoxState::Unchecked)
358     Вызывает FilterIds.Remove(Item->Data.UniqueID)
359     Записывает в bFilterIDsDirty значение true
```

<a id="sym-618590"></a>

## SGameplayCueEditorImpl::IsFilterChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 363 · function

```
ECheckBoxState SGameplayCueEditorImpl::IsFilterChecked(TSharedPtr<FGCFilterTreeItem> Item) const
```

AST · строки 363–366

```
365 Возвращает FilterIds.Contains(Item->Data.UniqueID) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-618591"></a>

## SGameplayCueEditorImpl::OnGenerateWidgetForFilterListView

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 368 · prototype

```
TSharedRef<ITableRow> SGameplayCueEditorImpl::OnGenerateWidgetForFilterListView(TSharedPtr<FGCFilterTreeItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0619.md#sym-618619)

<a id="sym-618592"></a>

## SGameplayCueEditorImpl::OnPropertyValueChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 370 · function

```
void SGameplayCueEditorImpl::OnPropertyValueChanged()
```

Передаёт управление UpdateGameplayCueListItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает UpdateGameplayCueListItems()
```

<a id="sym-618593"></a>

## SGameplayCueEditorImpl::OnGetChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 375 · function

```
void SGameplayCueEditorImpl::OnGetChildren(TSharedPtr<FGCTreeItem> Item,TArray<TSharedPtr<FGCTreeItem>> & Children)
```

AST · строки 375–381

```
377 Если (Item.IsValid())
379   Вызывает Children.Append(Item->Children)
```

<a id="sym-618594"></a>

## SGameplayCueEditorImpl::OnGetFilterChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 383 · function

```
void SGameplayCueEditorImpl::OnGetFilterChildren(TSharedPtr<FGCFilterTreeItem> Item,TArray<TSharedPtr<FGCFilterTreeItem>> & Children)
```

AST · строки 383–389

```
385 Если (Item.IsValid())
387   Вызывает Children.Append(Item->Children)
```

<a id="sym-618595"></a>

## SGameplayCueEditorImpl::AddChildTranslatedTags_r

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 391 · function

```
bool SGameplayCueEditorImpl::AddChildTranslatedTags_r(FName ThisGameplayCueTag,UGameplayCueManager * CueManager,TSharedPtr<FGCTreeItem> NewItem)
```

AST · строки 391–428

```
393 Объявляет — bool ChildPassedFilter = false;
394 Объявляет — TArray<FGameplayCueTranslationEditorInfo> ChildrenTranslatedTags;
395 Если (CueManager->TranslationManager.GetTranslatedTags(ThisGameplayCueTag, ChildrenTranslatedTags))
397   Перебор — for (FGameplayCueTranslationEditorInfo& ChildInfo : ChildrenTranslatedTags)
399     Объявляет — TSharedPtr< FGCTreeItem > NewHandlerItem(new FGCTreeItem());
400     Записывает в NewHandlerItem->GameplayCueTagName значение ChildInfo.GameplayTagName
401     Записывает в NewHandlerItem->GameplayCueTag значение ChildInfo.GameplayTag
402     Записывает в NewHandlerItem->ParentGameplayCueNotifyObj значение NewItem->GameplayCueNotifyObj.IsValid() ? NewItem->GameplayCueNotifyObj : NewItem->ParentGameplayCueNotifyObj
405     Объявляет — bool PassedFilter = (FilterIds.Num() == 0 || FilterIds.Contains(ChildInfo.EditorData.UniqueID));
406     Обновляет PassedFilter операцией |= с AddChildTranslatedTags_r(ChildInfo.GameplayTagName, CueManager, NewHandlerItem)
407     Обновляет ChildPassedFilter операцией |= с PassedFilter
409     Если (PassedFilter)
411       Вызывает FindGameplayCueNotifyObj(CueManager, NewHandlerItem)
412       Записывает в NewHandlerItem->Description значение ChildInfo.EditorData.EditorDescription.ToString()
413       Записывает в NewHandlerItem->TranslationUniqueID значение ChildInfo.EditorData.UniqueID
415       Вызывает NewItem->Children.Add(NewHandlerItem)
417       Если (ExpandedTags.Contains(NewHandlerItem->GameplayCueTagName))
419         Вызывает GameplayCueTreeView->SetItemExpansion(NewHandlerItem, true)
422       Вызывает CheckSelectGCItem(NewHandlerItem)
427 Возвращает ChildPassedFilter
```

<a id="sym-618596"></a>

## SGameplayCueEditorImpl::FindGameplayCueNotifyObj

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 430 · function

```
bool SGameplayCueEditorImpl::FindGameplayCueNotifyObj(UGameplayCueManager * CueManager,TSharedPtr<FGCTreeItem> & Item)
```

AST · строки 430–452

```
432 Если (CueManager && Item->GameplayCueTag.IsValid())
434   Объявляет — UGameplayCueSet* EditorSet = CueManager->GetEditorCueSet();
435   Если (EditorSet == nullptr)
437     Возвращает false
440   Если (int32* idxPtr = EditorSet->GameplayCueDataMap.Find(Item->GameplayCueTag))
442     Объявляет — int32 idx = *idxPtr;
443     Если (EditorSet->GameplayCueData.IsValidIndex(idx))
445       Объявляет — FGameplayCueNotifyData& Data = EditorSet->GameplayCueData[idx];
446       Записывает в Item->GameplayCueNotifyObj значение Data.GameplayCueNotifyObj
447       Возвращает true
451 Возвращает false
```

<a id="sym-618597"></a>

## SGameplayCueEditorImpl::CheckSelectGCItem

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 454 · function

```
void SGameplayCueEditorImpl::CheckSelectGCItem(TSharedPtr<FGCTreeItem> NewItem)
```

AST · строки 454–460

```
456 Если (SelectedTag != NAME_None && !SelectedItem.IsValid() && (SelectedTag == NewItem->GameplayCueTagName && NewItem->TranslationUniqueID == SelectedUniqueID))
458   Записывает в SelectedItem значение NewItem
```

<a id="sym-618598"></a>

## SGameplayCueEditorImpl::UpdateGameplayCueListItems

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 462 · function

```
void SGameplayCueEditorImpl::UpdateGameplayCueListItems()
```

Передаёт управление UpdateGameplayCueListItems с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 462–465

```
464 Вызывает UpdateGameplayCueListItems(nullptr)
```

<a id="sym-618599"></a>

## SGameplayCueEditorImpl::UpdateGameplayCueListItems

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 468 · function

```
void SGameplayCueEditorImpl::UpdateGameplayCueListItems(const FGameplayTag * SelectedTagPostUpdate)
```

AST · строки 468–626

```
470 Если (bSuppressCueViewUpdate)
472   Завершает вызов без значения
475 Ветка препроцессора — #if STATS
479 Объявляет — double FindGameplayCueNotifyObjTime = 0.f;
480 Объявляет — double AddTranslationTagsTime = 0.f;
481 Объявляет — double AddEventsTime = 0.f;
484 Объявляет — UGameplayCueManager* CueManager = UAbilitySystemGlobals::Get().GetGameplayCueManager();
485 Если (!CueManager)
487   Завершает вызов без значения
490 Вызывает GameplayCueListItems.Reset()
491 Вызывает SelectedItem.Reset()
493 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
494 Объявляет — FString FullSearchString = SearchText.ToString();
495 Объявляет — TArray<FString> SearchStrings;
496 Вызывает FullSearchString.ParseIntoArrayWS(SearchStrings)
499 Если (bShowAllOverrides)
502   Вызывает CueManager->TranslationManager.BuildTagTranslationTable_Forward()
504 Иначе
507   Вызывает CueManager->TranslationManager.BuildTagTranslationTable()
512 Объявляет — FGameplayTagContainer AllGameplayCueTags;
514 Объявляет — FString RequestGameplayTagChildrenPerfMessage = FString::Printf(TEXT(" RequestGameplayTagChildren"));
517 Если (bShowOnlyLeafTags)
519   Записывает в AllGameplayCueTags значение Manager.RequestGameplayTagChildrenInDictionary(UGameplayCueSet::BaseGameplayCueTag())
521 Иначе
523   Записывает в AllGameplayCueTags значение Manager.RequestGameplayTagChildren(UGameplayCueSet::BaseGameplayCueTag())
528 Перебор — for (const FGameplayTag& ThisGameplayCueTag : AllGameplayCueTags)
530   Если (SearchStrings.Num() > 0)
532     Объявляет — FString GameplayCueString = ThisGameplayCueTag.ToString();
533     Если (!SearchStrings.ContainsByPredicate([&](const FString& SStr) { return GameplayCueString.Contains(SStr); }))
535       Переходит к следующей итерации — continue;
539   Объявляет — TSharedPtr< FGCTreeItem > NewItem = TSharedPtr<FGCTreeItem>(new FGCTreeItem());
540   Записывает в NewItem->GameplayCueTag значение ThisGameplayCueTag
541   Записывает в NewItem->GameplayCueTagName значение ThisGameplayCueTag.GetTagName()
543   Объявляет — bool Handled = false;
544   Объявляет — bool FilteredOut = false;
548   Вызывает SCOPE_SECONDS_COUNTER(FindGameplayCueNotifyObjTime)
549   Записывает в Handled значение FindGameplayCueNotifyObj(CueManager, NewItem)
552   Вызывает CheckSelectGCItem(NewItem)
559   Вызывает SCOPE_SECONDS_COUNTER(AddTranslationTagsTime)
560   Вызывает AddChildTranslatedTags_r(ThisGameplayCueTag.GetTagName(), CueManager, NewItem)
563   Записывает в FilteredOut значение FilterIds.Num() > 0 && NewItem->Children.Num() == 0
570   Вызывает SCOPE_SECONDS_COUNTER(AddEventsTime)
572   Объявляет — TArray<UFunction*> Funcs;
573   Вызывает EventMap.MultiFind(ThisGameplayCueTag, Funcs)
575   Перебор — for (UFunction* Func : Funcs)
577     Объявляет — TSharedRef< FGCTreeItem > NewHandlerItem(new FGCTreeItem());
578     Записывает в NewHandlerItem->FunctionPtr значение Func
579     Записывает в NewHandlerItem->GameplayCueTag значение ThisGameplayCueTag
580     Записывает в NewHandlerItem->GameplayCueTagName значение ThisGameplayCueTag.GetTagName()
582     Если (ensure(NewItem.IsValid()))
584       Вызывает NewItem->Children.Add(NewHandlerItem)
585       Записывает в Handled значение true
593   Объявляет — bool bForcedShow = false;
594   Если (SelectedTagPostUpdate && SelectedTagPostUpdate->MatchesTagExact(NewItem->GameplayCueTag))
596     Записывает в SelectedItem значение NewItem
597     Записывает в bForcedShow значение true
600   Если ((!FilteredOut && (bShowAll || Handled)) || bForcedShow)
602     Вызывает GameplayCueListItems.Add(NewItem)
605   Если (ExpandedTags.Contains(NewItem->GameplayCueTagName))
607     Вызывает GameplayCueTreeView->SetItemExpansion(NewItem, true)
612 Объявляет — FString RequestTreeRefreshMessage = FString::Printf(TEXT("  RequestTreeRefresh"));
615 Если (GameplayCueTreeView.IsValid())
617   Вызывает GameplayCueTreeView->RequestTreeRefresh()
620 Если (SelectedItem.IsValid())
622   Вызывает GameplayCueTreeView->SetItemSelection(SelectedItem, true)
623   Вызывает GameplayCueTreeView->RequestScrollIntoView(SelectedItem)
```

<a id="sym-618600"></a>

## SGameplayCueEditorImpl::UpdateGameplayCueListItems::__anon55d4c91c0102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 533 · function

```
SGameplayCueEditorImpl::UpdateGameplayCueListItems::__anon55d4c91c0102(const FString& SStr)
```

Лямбда AST · строки 533–533

```
533 Захват лямбды — [&]
533 Возвращает GameplayCueString.Contains(SStr)
```

<a id="sym-618601"></a>

## SGameplayCueEditorImpl::UpdateFilterListItems

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 628 · function

```
void SGameplayCueEditorImpl::UpdateFilterListItems(bool UpdateView=true)
```

AST · строки 628–679

```
630 Объявляет — UGameplayCueManager* CueManager = UAbilitySystemGlobals::Get().GetGameplayCueManager();
631 Если (!CueManager)
633   Завершает вызов без значения
636 Вызывает CueManager->TranslationManager.RefreshNameSwaps()
638 Объявляет — const TArray<FNameSwapData>& AllNameSwapData = CueManager->TranslationManager.GetNameSwapData();
639 Вызывает FilterListItems.Reset()
644 Цикл — for (int32 pass=0; pass < 2; ++pass)
646   Перебор — for (const FNameSwapData& NameSwapGroup : AllNameSwapData)
648     Перебор — for (const FGameplayCueTranslationNameSwap& NameSwapData : NameSwapGroup.NameSwaps)
650       Объявляет — bool Added = false;
652       Объявляет — TSharedPtr< FGCFilterTreeItem > NewItem = TSharedPtr<FGCFilterTreeItem>(new FGCFilterTreeItem());
653       Записывает в NewItem->Data значение NameSwapData.EditorData
654       Записывает в NewItem->ToNames значение NameSwapData.ToNames
657       Перебор — for (TSharedPtr<FGCFilterTreeItem>& FilterItem : FilterListItems)
659         Если (FilterItem->ToNames.Num() == 1 && NameSwapData.FromName == FilterItem->ToNames[0])
661           Вызывает FilterItem->Children.Add(NewItem)
662           Записывает в Added значение true
667       Если (pass == 0 && NameSwapGroup.ClassCDO->ShouldShowInTopLevelFilterList())
669         Вызывает FilterListItems.Add(NewItem)
675 Если (UpdateView && FilterTreeView.IsValid())
677   Вызывает FilterTreeView->RequestTreeRefresh()
```

<a id="sym-618602"></a>

## SGameplayCueEditorImpl::ExpandFilterItems

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 681 · function

```
void SGameplayCueEditorImpl::ExpandFilterItems()
```

AST · строки 681–705

```
685 Операция — struct local { static bool ExpandFilterItems_r(TArray<TSharedPtr<FGCFilterTreeItem> >& Items, TArray<int32>& FilterIds, SFilterTreeView* FilterTreeView ) { bool ShouldBeExpanded = false; for (TSharedPtr<FGCFilterTreeItem>& FilterItem : Items) { ShouldBeExpanded |= FilterIds.Contains(FilterItem->Data.UniqueID); if (ExpandFilterItems_r(FilterItem->Children, FilterIds, FilterTreeView)) { FilterTreeView->SetItemExpansion(FilterItem, true); ShouldBeExpanded = true; } } return ShouldBeExpanded; } }
704 Вызывает local::ExpandFilterItems_r(FilterListItems, FilterIds, FilterTreeView.Get())
```

<a id="sym-618603"></a>

## SGameplayCueEditorImpl::ExpandFilterItems::local::ExpandFilterItems_r

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 687 · function

```
bool SGameplayCueEditorImpl::ExpandFilterItems::local::ExpandFilterItems_r(TArray<TSharedPtr<FGCFilterTreeItem>> & Items,TArray<int32> & FilterIds,SFilterTreeView * FilterTreeView)
```

AST · строки 687–700

```
689 Объявляет — bool ShouldBeExpanded = false;
690 Перебор — for (TSharedPtr<FGCFilterTreeItem>& FilterItem : Items)
692   Обновляет ShouldBeExpanded операцией |= с FilterIds.Contains(FilterItem->Data.UniqueID)
693   Если (ExpandFilterItems_r(FilterItem->Children, FilterIds, FilterTreeView))
695     Вызывает FilterTreeView->SetItemExpansion(FilterItem, true)
696     Записывает в ShouldBeExpanded значение true
699 Возвращает ShouldBeExpanded
```

<a id="sym-618604"></a>

## SGameplayCueEditorImpl::BuildEventMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 708 · function

```
FReply SGameplayCueEditorImpl::BuildEventMap()
```

AST с фрагментами · строки 708–775

```
710 Объявляет — FScopedSlowTask SlowTask(100.f, LOCTEXT("BuildEventMap", "Searching Blueprints for GameplayCue events"));
711 Вызывает SlowTask.MakeDialog()
712 Вызывает SlowTask.EnterProgressFrame(10.f)
714 Вызывает EventMap.Empty()
716 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
718 Объявляет — auto del = IGameplayAbilitiesEditorModule::Get().GetGameplayCueInterfaceClassesDelegate();
719 Если (del.IsBound())
721   Объявляет — TArray<UClass*> InterfaceClasses;
722   Вызывает del.ExecuteIfBound(InterfaceClasses)
723   Объявляет — float WorkPerClass = InterfaceClasses.Num() > 0 ? 90.f / static_cast<float>(InterfaceClasses.Num()) : 0.f;
725   Перебор — for (UClass* InterfaceClass : InterfaceClasses)
727     Вызывает SlowTask.EnterProgressFrame(WorkPerClass)
729     Объявляет — TArray<FAssetData> GameplayCueInterfaceActors;
731     Ветка препроцессора — #if STATS
732       Объявляет — FString PerfMessage = FString::Printf(TEXT("Searched asset registry %s "), *InterfaceClass->GetName());
733       Вызывает SCOPE_LOG_TIME_IN_SECONDS(*PerfMessage, nullptr)
736     Объявляет — UObjectLibrary* ObjLibrary = UObjectLibrary::CreateLibrary(InterfaceClass, true, true);
737     Вызывает ObjLibrary->LoadBlueprintAssetDataFromPath(TEXT("/Game/"))
738     Вызывает ObjLibrary->GetAssetDataList(GameplayCueInterfaceActors)
742     Ветка препроцессора — #if STATS
743       Объявляет — FString PerfMessage = FString::Printf(TEXT("Fully Loaded GameplayCueNotify actors %s "), *InterfaceClass->GetName());
744       Вызывает SCOPE_LOG_TIME_IN_SECONDS(*PerfMessage, nullptr)
747     Перебор — for (const FAssetData& AssetData : GameplayCueInterfaceActors)
749       Объявляет — UBlueprint* BP = Cast<UBlueprint>(AssetData.GetAsset());
750       Если (BP)
752         Цикл — for (TFieldIterator<UFunction> FuncIt(BP->GeneratedClass, EFieldIteratorFlags::ExcludeSuper); FuncIt; ++FuncIt)
754           Объявляет — FString FuncName = FuncIt->GetName();
755           Если (FuncName.Contains("GameplayCue"))
757             Вызывает FuncName.ReplaceInline(TEXT("_"), TEXT("."))
758             Объявляет — FGameplayTag FoundTag = Manager.RequestGameplayTag(FName(*FuncName), false);
759             Если (FoundTag.IsValid())
761               Вызывает EventMap.AddUnique(FoundTag, *FuncIt)
771   Вызывает UpdateGameplayCueListItems()
774 Возвращает FReply::Handled()
```

<a id="sym-618605"></a>

## SGameplayCueEditorImpl::OnExpansionChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 777 · function

```
void SGameplayCueEditorImpl::OnExpansionChanged(TSharedPtr<FGCTreeItem> InItem,bool bIsExpanded)
```

AST · строки 777–787

```
779 Если (bIsExpanded)
781   Вызывает ExpandedTags.Add(InItem->GameplayCueTagName)
783 Иначе
785   Вызывает ExpandedTags.Remove(InItem->GameplayCueTagName)
```

<a id="sym-618606"></a>

## SGameplayCueEditorImpl::OnSelectionChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 789 · function

```
void SGameplayCueEditorImpl::OnSelectionChanged(TSharedPtr<FGCTreeItem> InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 789–801

```
791 Если (InItem.IsValid())
793   Записывает в SelectedTag значение InItem->GameplayCueTagName
794   Записывает в SelectedUniqueID значение InItem->TranslationUniqueID
796 Иначе
798   Записывает в SelectedTag значение NAME_None
799   Записывает в SelectedUniqueID значение INDEX_NONE
```

<a id="sym-618607"></a>

## SGameplayCueEditorImpl::HandleOverrideTypeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 803 · function

```
void SGameplayCueEditorImpl::HandleOverrideTypeChange(bool NewValue)
```

AST · строки 803–807

```
805 Записывает в bShowAllOverrides значение NewValue
806 Вызывает UpdateGameplayCueListItems()
```

<a id="sym-618608"></a>

## SGameplayCueEditorImpl::OnGetShowOverrideTypeMenu

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 809 · function

```
TSharedRef<SWidget> SGameplayCueEditorImpl::OnGetShowOverrideTypeMenu()
```

AST · строки 809–820

```
811 Объявляет — FMenuBuilder MenuBuilder( true, NULL );
813 Объявляет — FUIAction YesAction( FExecuteAction::CreateSP( this, &SGameplayCueEditorImpl::HandleOverrideTypeChange, true ) );
814 Вызывает MenuBuilder.AddMenuEntry( GetOverrideTypeDropDownText_Explicit(true), LOCTEXT("GameplayCueEditor_ShowAllOverrides", "Show ALL POSSIBLE tags for overrides: including Tags that could exist but currently don't"), FSlateIcon(), YesAction )
816 Объявляет — FUIAction NoAction( FExecuteAction::CreateSP( this, &SGameplayCueEditorImpl::HandleOverrideTypeChange, false ) );
817 Вызывает MenuBuilder.AddMenuEntry( GetOverrideTypeDropDownText_Explicit(false), LOCTEXT("GameplayCueEditor_ShowValidOverrides", "ONLY show tags for overrides that exist/have been setup."), FSlateIcon(), NoAction )
819 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-618609"></a>

## SGameplayCueEditorImpl::GetOverrideTypeDropDownText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 822 · function

```
FText SGameplayCueEditorImpl::GetOverrideTypeDropDownText() const
```

Возвращает результат GetOverrideTypeDropDownText_Explicit с аргументами bShowAllOverrides. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 822–825

```
824 Возвращает GetOverrideTypeDropDownText_Explicit(bShowAllOverrides)
```

<a id="sym-618610"></a>

## SGameplayCueEditorImpl::GetOverrideTypeDropDownText_Explicit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 827 · function

```
FText SGameplayCueEditorImpl::GetOverrideTypeDropDownText_Explicit(bool ShowAll) const
```

AST · строки 827–835

```
829 Если (ShowAll)
831   Возвращает LOCTEXT("ShowAllOverrides_Tooltip_Yes", "Show all possible overrides")
834 Возвращает LOCTEXT("ShowAllOverrides_Tooltip_No", "Show only existing overrides")
```

<a id="sym-618611"></a>

## SGameplayCueEditorImpl::GetWaitingOnAssetRegistryVisiblity

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 837 · function

```
EVisibility SGameplayCueEditorImpl::GetWaitingOnAssetRegistryVisiblity() const
```

AST · строки 837–844

```
839 Если (UGameplayCueManager* CueManager = UAbilitySystemGlobals::Get().GetGameplayCueManager())
841   Возвращает CueManager->EditorObjectLibraryFullyInitialized ? EVisibility::Collapsed : EVisibility::Visible
843 Возвращает EVisibility::Visible
```

<a id="sym-618612"></a>

## RecompileGameplayCueEditor_OnClicked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 849 · function

```
FReply RecompileGameplayCueEditor_OnClicked()
```

AST · строки 849–853

```
851 Вызывает GEngine->DeferredCommands.Add( TEXT( "GameplayAbilitiesEditor.HotReload" ) )
852 Возвращает FReply::Handled()
```

<a id="sym-618613"></a>

## SGameplayCueEditorImpl::OnGenerateWidgetForGameplayCueListView

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 858 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> SGameplayCueEditorImpl::OnGenerateWidgetForGameplayCueListView(TSharedPtr<FGCTreeItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST с фрагментами · строки 858–1026

```
860 Операция — class SCueItemWidget : public SMultiColumnTableRow< TSharedPtr< FGCTreeItem > > { public: SLATE_BEGIN_ARGS(SCueItemWidget) {} SLATE_END_ARGS() void Construct(const FArguments& InArgs, const TSharedRef<SGameplayCueTreeView>& InOwnerTable, TSharedPtr<FGCTreeItem> InListItem, SGameplayCueEditorImpl* InGameplayCueEditor) { Item = InListItem; GameplayCueEditor = InGameplayCueEditor; SMultiColumnTableRow< TSharedPtr< FGCTreeItem > >::Construct( FSuperRowType::FArguments() , InOwnerTable); } private: virtual TSharedRef<SWidget> GenerateWidgetForColumn(const FName& ColumnName) override { if (ColumnName == CueTagColumnName) { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(Item->GameplayCueTag.IsValid() ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()) .Text(FText::FromString(Item->Description.IsEmpty() ? Item->GameplayCueTagName.ToString() : FString::Printf(TEXT("%s (%s)"), *Item->Description, *Item->GameplayCueTagName.ToString()))) ]; } else if (ColumnName == CueHandlerColumnName) { if (Item->GameplayCueNotifyObj.ToString().IsEmpty() == false) { FString ObjName = Item->GameplayCueNotifyObj.ToString(); int32 idx; if (ObjName.FindLastChar(TEXT('.'), idx)) { ObjName.RightChopInline(idx + 1, EAllowShrinking::No); if (ObjName.FindLastChar(TEXT('_'), idx)) { ObjName.LeftInline(idx); } } return SNew(SBox) .HAlign(HAlign_Left) [ SNew(SHyperlink) .Style(FAppStyle::Get(), "Common.GotoBlueprintHyperlink") .Text(FText::FromString(ObjName)) .OnNavigate(this, &SCueItemWidget::NavigateToHandler) ]; } else if (Item->FunctionPtr.IsValid()) { FString ObjName; UFunction* Func = Item->FunctionPtr.Get(); UClass* OuterClass = Cast<UClass>(Func->GetOuter()); if (OuterClass) { ObjName = OuterClass->GetName(); ObjName.RemoveFromEnd(TEXT("_c")); } return SNew(SBox) .HAlign(HAlign_Left) [ SNew(SHyperlink) .Text(FText::FromString(ObjName)) .OnNavigate(this, &SCueItemWidget::NavigateToHandler) ]; } else { return SNew(SBox) .HAlign(HAlign_Left) [ SNew(SHyperlink) .Style(FAppStyle::Get(), "Common.GotoNativeCodeHyperlink") .Text(LOCTEXT("AddNew", "Add New")) .OnNavigate(this, &SCueItemWidget::OnAddNewClicked) ]; } } else { return SNew(STextBlock).Text(LOCTEXT("UnknownColumn", "Unknown Column")); } } /** Create new GameplayCueNotify: brings up dialog to pick class, then creates it via the content browser. */ void OnAddNewClicked() { { // Add the tag if its not already. Note that the FGameplayTag may be valid as an implicit tag, and calling this // will create it as an explicit tag, which is what we want. If the tag already exists TGuardValue<bool> SupressUpdate(SGameplayCueEditorImpl::bSuppressCueViewUpdate, true); IGameplayTagsEditorModule::Get().AddNewGameplayTagToINI(Item->GameplayCueTagName.ToString()); } UClass* ParentClass = nullptr; // If this is an override, use the parent GC notify class as the base class if (Item->ParentGameplayCueNotifyObj.IsValid()) { UObject* Obj = Item->ParentGameplayCueNotifyObj.ResolveObject(); if (!Obj) { Obj = Item->ParentGameplayCueNotifyObj.TryLoad(); } ParentClass = Cast<UClass>(Obj); if (ParentClass == nullptr) { ABILITY_LOG(Warning, TEXT("Unable to resolve object for parent GC notify: %s"), *Item->ParentGameplayCueNotifyObj.ToString()); } } GameplayCueEditor->OnSelectionChanged(Item, ESelectInfo::Direct); SGameplayCueEditor::CreateNewGameplayCueNotifyDialogue(Item->GameplayCueTagName.ToString(), ParentClass); } void NavigateToHandler() { if (Item->GameplayCueNotifyObj.IsValid()) { SGameplayCueEditor::OpenEditorForNotify(Item->GameplayCueNotifyObj.ToString()); } else if (Item->FunctionPtr.IsValid()) { SGameplayCueEditor::OpenEditorForNotify(Item->FunctionPtr->GetOuter()->GetPathName()); } } TSharedPtr< FGCTreeItem > Item; SGameplayCueEditorImpl* GameplayCueEditor; }
1013 Если (InItem.IsValid())
1015   Возвращает SNew(SCueItemWidget, GameplayCueTreeView.ToSharedRef(), InItem, this)
1017 Иначе
1019   Возвращает SNew(STableRow< TSharedPtr<FGCTreeItem> >, OwnerTable) [ SNew(STextBlock) .Text(LOCTEXT("UnknownItemType", "Unknown Item Type")) ]
```

<a id="sym-618614"></a>

## SGameplayCueEditorImpl::OnGenerateWidgetForGameplayCueListView::SCueItemWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 863 · function

```
SGameplayCueEditorImpl::OnGenerateWidgetForGameplayCueListView::SCueItemWidget::SLATE_BEGIN_ARGS(SCueItemWidget)
```

AST · строки 863–863

```
863 Пустое тело функции.
```

<a id="sym-618615"></a>

## SGameplayCueEditorImpl::OnGenerateWidgetForGameplayCueListView::SCueItemWidget::SLATE_END_ARGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 864 · function

```
SGameplayCueEditorImpl::OnGenerateWidgetForGameplayCueListView::SCueItemWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 864–873

```
868 Записывает в Item значение InListItem
869 Записывает в GameplayCueEditor значение InGameplayCueEditor
870 Вызывает SMultiColumnTableRow< TSharedPtr< FGCTreeItem > >::Construct( FSuperRowType::FArguments() , InOwnerTable)
```

<a id="sym-618616"></a>

## SGameplayCueEditorImpl::OnGenerateWidgetForGameplayCueListView::SCueItemWidget::GenerateWidgetForColumn

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 876 · function

```
TSharedRef<SWidget> SGameplayCueEditorImpl::OnGenerateWidgetForGameplayCueListView::SCueItemWidget::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 876–959

```
878 Если (ColumnName == CueTagColumnName)
880   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(Item->GameplayCueTag.IsValid() ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()) .Text(FText::FromString(Item->Description.IsEmpty() ? Item->GameplayCueTagName.ToString() : FString::Printf(TEXT("%s (%s)"), *Item->Description, *Item->GameplayCueTagName.ToString()))) ]
896 Иначе
896   Если (ColumnName == CueHandlerColumnName)
898     Если (Item->GameplayCueNotifyObj.ToString().IsEmpty() == false)
900       Объявляет — FString ObjName = Item->GameplayCueNotifyObj.ToString();
902       Объявляет — int32 idx;
903       Если (ObjName.FindLastChar(TEXT('.'), idx))
905         Вызывает ObjName.RightChopInline(idx + 1, EAllowShrinking::No)
906         Если (ObjName.FindLastChar(TEXT('_'), idx))
908           Вызывает ObjName.LeftInline(idx)
912       Возвращает SNew(SBox) .HAlign(HAlign_Left) [ SNew(SHyperlink) .Style(FAppStyle::Get(), "Common.GotoBlueprintHyperlink") .Text(FText::FromString(ObjName)) .OnNavigate(this, &SCueItemWidget::NavigateToHandler) ]
922     Иначе
922       Если (Item->FunctionPtr.IsValid())
924         Объявляет — FString ObjName;
925         Объявляет — UFunction* Func = Item->FunctionPtr.Get();
926         Объявляет — UClass* OuterClass = Cast<UClass>(Func->GetOuter());
927         Если (OuterClass)
929           Записывает в ObjName значение OuterClass->GetName()
930           Вызывает ObjName.RemoveFromEnd(TEXT("_c"))
933         Возвращает SNew(SBox) .HAlign(HAlign_Left) [ SNew(SHyperlink) .Text(FText::FromString(ObjName)) .OnNavigate(this, &SCueItemWidget::NavigateToHandler) ]
942       Иначе
944         Возвращает SNew(SBox) .HAlign(HAlign_Left) [ SNew(SHyperlink) .Style(FAppStyle::Get(), "Common.GotoNativeCodeHyperlink") .Text(LOCTEXT("AddNew", "Add New")) .OnNavigate(this, &SCueItemWidget::OnAddNewClicked) ]
955   Иначе
957     Возвращает SNew(STextBlock).Text(LOCTEXT("UnknownColumn", "Unknown Column"))
```

<a id="sym-618617"></a>

## SGameplayCueEditorImpl::OnGenerateWidgetForGameplayCueListView::SCueItemWidget::OnAddNewClicked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 962 · function

```
void SGameplayCueEditorImpl::OnGenerateWidgetForGameplayCueListView::SCueItemWidget::OnAddNewClicked()
```

AST · строки 962–994

```
968 Объявляет — TGuardValue<bool> SupressUpdate(SGameplayCueEditorImpl::bSuppressCueViewUpdate, true);
970 Вызывает IGameplayTagsEditorModule::Get().AddNewGameplayTagToINI(Item->GameplayCueTagName.ToString())
973 Объявляет — UClass* ParentClass = nullptr;
976 Если (Item->ParentGameplayCueNotifyObj.IsValid())
978   Объявляет — UObject* Obj = Item->ParentGameplayCueNotifyObj.ResolveObject();
979   Если (!Obj)
981     Записывает в Obj значение Item->ParentGameplayCueNotifyObj.TryLoad()
984   Записывает в ParentClass значение Cast<UClass>(Obj)
985   Если (ParentClass == nullptr)
987     Вызывает ABILITY_LOG(Warning, TEXT("Unable to resolve object for parent GC notify: %s"), *Item->ParentGameplayCueNotifyObj.ToString())
991 Вызывает GameplayCueEditor->OnSelectionChanged(Item, ESelectInfo::Direct)
993 Вызывает SGameplayCueEditor::CreateNewGameplayCueNotifyDialogue(Item->GameplayCueTagName.ToString(), ParentClass)
```

<a id="sym-618618"></a>

## SGameplayCueEditorImpl::OnGenerateWidgetForGameplayCueListView::SCueItemWidget::NavigateToHandler

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 996 · function

```
void SGameplayCueEditorImpl::OnGenerateWidgetForGameplayCueListView::SCueItemWidget::NavigateToHandler()
```

AST · строки 996–1007

```
998 Если (Item->GameplayCueNotifyObj.IsValid())
1000   Вызывает SGameplayCueEditor::OpenEditorForNotify(Item->GameplayCueNotifyObj.ToString())
1003 Иначе
1003   Если (Item->FunctionPtr.IsValid())
1005     Вызывает SGameplayCueEditor::OpenEditorForNotify(Item->FunctionPtr->GetOuter()->GetPathName())
```

<a id="sym-618619"></a>

## SGameplayCueEditorImpl::OnGenerateWidgetForFilterListView

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 1028 · function

```
TSharedRef<ITableRow> SGameplayCueEditorImpl::OnGenerateWidgetForFilterListView(TSharedPtr<FGCFilterTreeItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST с фрагментами · строки 1028–1094

```
1030 Операция — class SFilterItemWidget : public SMultiColumnTableRow< TSharedPtr< FGCFilterTreeItem > > { public: SLATE_BEGIN_ARGS(SFilterItemWidget) {} SLATE_END_ARGS() void Construct(const FArguments& InArgs, const TSharedRef<SFilterTreeView>& InOwnerTable, SGameplayCueEditorImpl* InGameplayCueEditor, TSharedPtr<FGCFilterTreeItem> InListItem) { Item = InListItem; GameplayCueEditor = InGameplayCueEditor; SMultiColumnTableRow< TSharedPtr< FGCFilterTreeItem > >::Construct(FSuperRowType::FArguments(), InOwnerTable); } private: virtual TSharedRef<SWidget> GenerateWidgetForColumn(const FName& ColumnName) override { if (ColumnName == CueTagColumnName) { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged(GameplayCueEditor, &SGameplayCueEditorImpl::OnFilterStateChanged, Item) .IsChecked(GameplayCueEditor, &SGameplayCueEditorImpl::IsFilterChecked, Item) .IsEnabled(Item->Data.Enabled) .ToolTipText(FText::FromString(Item->Data.ToolTip)) [ SNew(STextBlock) .Text(FText::FromString(Item->Data.EditorDescription.ToString())) .ToolTipText(FText::FromString(Item->Data.ToolTip)) ] ]; } else { return SNew(STextBlock).Text(LOCTEXT("UnknownColumn", "Unknown Column")); } } TSharedPtr< FGCFilterTreeItem > Item; SGameplayCueEditorImpl* GameplayCueEditor; }
1081 Если (InItem.IsValid())
1083   Возвращает SNew(SFilterItemWidget, FilterTreeView.ToSharedRef(), this, InItem)
1085 Иначе
1087   Возвращает SNew(STableRow< TSharedPtr<FGCTreeItem> >, OwnerTable) [ SNew(STextBlock) .Text(LOCTEXT("UnknownFilterType", "Unknown Filter Type")) ]
```

<a id="sym-618620"></a>

## SGameplayCueEditorImpl::OnGenerateWidgetForFilterListView::SFilterItemWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 1033 · function

```
SGameplayCueEditorImpl::OnGenerateWidgetForFilterListView::SFilterItemWidget::SLATE_BEGIN_ARGS(SFilterItemWidget)
```

AST · строки 1033–1033

```
1033 Пустое тело функции.
```

<a id="sym-618621"></a>

## SGameplayCueEditorImpl::OnGenerateWidgetForFilterListView::SFilterItemWidget::SLATE_END_ARGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 1034 · function

```
SGameplayCueEditorImpl::OnGenerateWidgetForFilterListView::SFilterItemWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 1034–1041

```
1038 Записывает в Item значение InListItem
1039 Записывает в GameplayCueEditor значение InGameplayCueEditor
1040 Вызывает SMultiColumnTableRow< TSharedPtr< FGCFilterTreeItem > >::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-618622"></a>

## SGameplayCueEditorImpl::OnGenerateWidgetForFilterListView::SFilterItemWidget::GenerateWidgetForColumn

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 1044 · function

```
TSharedRef<SWidget> SGameplayCueEditorImpl::OnGenerateWidgetForFilterListView::SFilterItemWidget::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 1044–1075

```
1046 Если (ColumnName == CueTagColumnName)
1048   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged(GameplayCueEditor, &SGameplayCueEditorImpl::OnFilterStateChanged, Item) .IsChecked(GameplayCueEditor, &SGameplayCueEditorImpl::IsFilterChecked, Item) .IsEnabled(Item->Data.Enabled) .ToolTipText(FText::FromString(Item->Data.ToolTip)) [ SNew(STextBlock) .Text(FText::FromString(Item->Data.EditorDescription.ToString())) .ToolTipText(FText::FromString(Item->Data.ToolTip)) ] ]
1071 Иначе
1073   Возвращает SNew(STextBlock).Text(LOCTEXT("UnknownColumn", "Unknown Column"))
```

<a id="sym-618623"></a>

## SGameplayCueEditorImpl::Construct

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 1096 · function

```
void SGameplayCueEditorImpl::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 1096–1340

```
1098 Объявляет — UGameplayCueManager* CueManager = UAbilitySystemGlobals::Get().GetGameplayCueManager();
1099 Если (CueManager)
1101   Вызывает CueManager->OnGameplayCueNotifyAddOrRemove.AddSP(this, &SGameplayCueEditorImpl::OnPropertyValueChanged)
1102   Вызывает CueManager->OnEditorObjectLibraryUpdated.AddSP(this, &SGameplayCueEditorImpl::UpdateGameplayCueListItems)
1103   Вызывает CueManager->RequestPeriodicUpdateOfEditorObjectLibraryWhileWaitingOnAssetRegistry()
1106 Записывает в bShowAll значение true
1107 Записывает в bShowAllOverrides значение false
1108 Записывает в bShowOnlyLeafTags значение true
1109 Записывает в bFilterIDsDirty значение false
1111 Объявляет — bool CanAddFromINI = UGameplayTagsManager::Get().ShouldImportTagsFromINI();
1113 Операция — ChildSlot [ SNew(SVerticalBox) // -- Hot Reload ------------------------------------------------- #if GAMEPLAYCUEEDITOR_HOTRELOAD_BUTTON + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f, 2.0f) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("HotReload", "Hot Reload")) .OnClicked(FOnClicked::CreateStatic(&RecompileGameplayCueEditor_OnClicked)) ] ] #endif // ------------------------------------------------------------- + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f, 2.0f) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("SearchBPEvents", "Search BP Events")) .OnClicked(this, &SGameplayCueEditorImpl::BuildEventMap) ] + SHorizontalBox::Slot() .Padding(2.0f, 2.0f) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SGameplayCueEditorImpl::HandleShowAllCheckBoxIsChecked) .OnCheckStateChanged(this, &SGameplayCueEditorImpl::HandleShowAllCheckedStateChanged) [ SNew(STextBlock) .Text(LOCTEXT("HideUnhandled", "Hide Unhandled GameplayCues")) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SGameplayCueEditorImpl::GetAddTagSectionExpansionState) .OnCheckStateChanged(this, &SGameplayCueEditorImpl::OnAddTagSectionExpansionStateChanged) .CheckedImage(FAppStyle::GetBrush("TreeArrow_Expanded")) .CheckedHoveredImage(FAppStyle::GetBrush("TreeArrow_Expanded_Hovered")) .CheckedPressedImage(FAppStyle::GetBrush("TreeArrow_Expanded")) .UncheckedImage(FAppStyle::GetBrush("TreeArrow_Collapsed")) .UncheckedHoveredImage(FAppStyle::GetBrush("TreeArrow_Collapsed_Hovered")) .UncheckedPressedImage(FAppStyle::GetBrush("TreeArrow_Collapsed")) .Visibility(this, &SGameplayCueEditorImpl::DetermineExpandableUIVisibility) [ SNew(STextBlock) .Text(LOCTEXT("AddNewTag", "Add New Gameplay Cue Tag")) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(16.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(AddNewTagWidget, SAddNewGameplayTagWidget) .Visibility(this, &SGameplayCueEditorImpl::DetermineAddNewTagWidgetVisibility) .OnGameplayTagAdded(this, &SGameplayCueEditorImpl::OnNewGameplayCueTagCommited) .IsValidTag(this, &SGameplayCueEditorImpl::IsValidTag) .NewTagName(CueTagPrefix) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SAssignNew( SearchBoxPtr, SSearchBox ) .MinDesiredWidth(210.0f) .OnTextCommitted(this, &SGameplayCueEditorImpl::OnSearchTagCommited) ] + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Search", "Search")) .OnClicked(this, &SGameplayCueEditorImpl::DoSearch) ] ] // --------------------------------------------------------------- + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SComboButton) .OnGetMenuContent(this, &SGameplayCueEditorImpl::GetFilterListContent) .OnMenuOpenChanged( this, &SGameplayCueEditorImpl::OnFilterMenuOpenChanged ) .ContentPadding(FMargin(2.0f, 2.0f)) //.Visibility(this, &FScalableFloatDetails::GetRowNameVisibility) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("GameplayCueOverrides", "Override Filter" ))//&FScalableFloatDetails::GetRowNameComboBoxContentText) ] ] + SHorizontalBox::Slot() .Padding(2.0f, 2.0f) .AutoWidth() [ SNew( SComboButton ) .OnGetMenuContent( this, &SGameplayCueEditorImpl::OnGetShowOverrideTypeMenu ) .VAlign( VAlign_Center ) .ContentPadding(2) .ButtonContent() [ SNew( STextBlock ) .ToolTipText( LOCTEXT("ShowOverrideType", "Toggles how we display overrides. Either show the existing overrides, or show possible overrides") ) .Text( this, &SGameplayCueEditorImpl::GetOverrideTypeDropDownText ) ] /* SNew(SCheckBox) .IsChecked(this, &SGameplayCueEditorImpl::HandleShowAllOverridesCheckBoxIsChecked) .OnCheckStateChanged(this, &SGameplayCueEditorImpl::HandleShowAllOverridesCheckedStateChanged) [ SNew(STextBlock) .Text(LOCTEXT("ShowAllOverrides", "Show all possible overrides")) ] */ ] #if GAMEPLAYCUEEDITOR_SHOW_ONLY_LEAFTAGS_OPTION + SHorizontalBox::Slot() .Padding(2.0f, 2.0f) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SGameplayCueEditorImpl::HandleShowOnlyLeafTagsCheckBoxIsChecked) .OnCheckStateChanged(this, &SGameplayCueEditorImpl::HandleShowOnLeafTagsCheckedStateChanged) [ SNew(STextBlock) .Text(LOCTEXT("ShowLeafTagsOnly", "Show leaf tags only")) ] ] #endif ] // --------------------------------------------------------------- + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("WaitingOnAssetRegister", "Waiting on Asset Registry to finish loading (all tags are present but some GC Notifies may not yet be discovered)")) .Visibility(this, &SGameplayCueEditorImpl::GetWaitingOnAssetRegistryVisiblity) ] ] // --------------------------------------------------------------- + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(GameplayCueTreeView, SGameplayCueTreeView) .TreeItemsSource(&GameplayCueListItems) .OnGenerateRow(this, &SGameplayCueEditorImpl::OnGenerateWidgetForGameplayCueListView) .OnGetChildren(this, &SGameplayCueEditorImpl::OnGetChildren ) .OnExpansionChanged(this, &SGameplayCueEditorImpl::OnExpansionChanged) .OnSelectionChanged(this, &SGameplayCueEditorImpl::OnSelectionChanged) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(CueTagColumnName) .DefaultLabel(NSLOCTEXT("GameplayCueEditor", "GameplayCueTag", "Tag")) .FillWidth(0.50) + SHeaderRow::Column(CueHandlerColumnName) .DefaultLabel(NSLOCTEXT("GameplayCueEditor", "GameplayCueHandlers", "Handlers")) //.FillWidth(1000) ) ] ] ]
1338 Вызывает UpdateGameplayCueListItems()
1339 Вызывает UpdateFilterListItems()
```

<a id="sym-618624"></a>

## SGameplayCueEditorImpl::DetermineAddNewTagWidgetVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 1344 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION EVisibility SGameplayCueEditorImpl::DetermineAddNewTagWidgetVisibility() const
```

AST · строки 1344–1355

```
1346 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1348 Если (!Manager.ShouldImportTagsFromINI() || !bAddTagSectionExpanded)
1351   Возвращает EVisibility::Collapsed
1354 Возвращает EVisibility::Visible
```

<a id="sym-618625"></a>

## SGameplayCueEditorImpl::DetermineExpandableUIVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 1357 · function

```
EVisibility SGameplayCueEditorImpl::DetermineExpandableUIVisibility() const
```

AST · строки 1357–1368

```
1359 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1361 Если (!Manager.ShouldImportTagsFromINI())
1364   Возвращает EVisibility::Collapsed
1367 Возвращает EVisibility::Visible
```

<a id="sym-618626"></a>

## SGameplayCueEditorImpl::GetAddTagSectionExpansionState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 1370 · function

```
ECheckBoxState SGameplayCueEditorImpl::GetAddTagSectionExpansionState() const
```

Выбирает возвращаемое выражение по условию bAddTagSectionExpanded. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1370–1373

```
1372 Возвращает bAddTagSectionExpanded ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-618627"></a>

## SGameplayCueEditorImpl::OnAddTagSectionExpansionStateChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 1375 · function

```
void SGameplayCueEditorImpl::OnAddTagSectionExpansionStateChanged(ECheckBoxState NewState)
```

AST · строки 1375–1378

```
1377 Записывает в bAddTagSectionExpanded значение NewState == ECheckBoxState::Checked
```

<a id="sym-618628"></a>

## SGameplayCueEditor::New

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 1384 · function

```
TSharedRef<SGameplayCueEditor> SGameplayCueEditor::New()
```

AST · строки 1384–1387

```
1386 Возвращает MakeShareable(new SGameplayCueEditorImpl())
```

<a id="sym-618629"></a>

## SGameplayCueEditor::CreateNewGameplayCueNotifyDialogue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 1389 · function

```
void SGameplayCueEditor::CreateNewGameplayCueNotifyDialogue(FString GameplayCue,UClass * ParentClass)
```

AST · строки 1389–1436

```
1391 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
1392 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1395 Объявляет — UClass* ChosenClass = ParentClass;
1396 Если (ChosenClass == nullptr)
1399   Объявляет — TArray<UClass*> NotifyClasses;
1400   Объявляет — auto del = IGameplayAbilitiesEditorModule::Get().GetGameplayCueNotifyClassesDelegate();
1401   Вызывает del.ExecuteIfBound(NotifyClasses)
1402   Если (NotifyClasses.Num() == 0)
1404     Вызывает NotifyClasses.Add(UGameplayCueNotify_Static::StaticClass())
1405     Вызывает NotifyClasses.Add(AGameplayCueNotify_Actor::StaticClass())
1412   Объявляет — const FText TitleText = LOCTEXT("CreateBlueprintOptions", "New GameplayCue Handler");
1414   Объявляет — const bool bPressedOk = SGameplayCuePickerDialog::PickGameplayCue(TitleText, NotifyClasses, ChosenClass, GameplayCue);
1415   Если (!bPressedOk)
1417     Завершает вызов без значения
1421 Если (ensure(ChosenClass))
1423   Объявляет — FString NewDefaultPathName = SGameplayCueEditor::GetPathNameForGameplayCueTag(GameplayCue);
1426   Объявляет — FString AssetName;
1427   Объявляет — FString PackageName;
1428   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(NewDefaultPathName, TEXT(""), /*out*/ PackageName, /*out*/ AssetName)
1429   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
1432   Объявляет — UBlueprintFactory* BlueprintFactory = NewObject<UBlueprintFactory>();
1433   Записывает в BlueprintFactory->ParentClass значение ChosenClass
1434   Вызывает ContentBrowserModule.Get().CreateNewAsset(AssetName, PackagePath, UBlueprint::StaticClass(), BlueprintFactory)
```

<a id="sym-618630"></a>

## SGameplayCueEditor::OpenEditorForNotify

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 1438 · function

```
void SGameplayCueEditor::OpenEditorForNotify(FString NotifyFullPath)
```

AST · строки 1438–1461

```
1443 Объявляет — FSoftObjectPath AssetRef(NotifyFullPath);
1445 Объявляет — UObject* Obj = AssetRef.ResolveObject();
1446 Если (!Obj)
1448   Записывает в Obj значение AssetRef.TryLoad()
1451 Если (Obj)
1453   Объявляет — UPackage* pkg = Cast<UPackage>(Obj->GetOuter());
1454   Если (pkg)
1456     Объявляет — FString AssetName = FPaths::GetBaseFilename(AssetRef.ToString());
1457     Объявляет — UObject* AssetObject = FindObject<UObject>(pkg, *AssetName);
1458     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AssetObject)
```

<a id="sym-618631"></a>

## SGameplayCueEditor::GetPathNameForGameplayCueTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.cpp, строка 1463 · function

```
FString SGameplayCueEditor::GetPathNameForGameplayCueTag(FString GameplayCueTagName)
```

AST · строки 1463–1478

```
1465 Объявляет — FString NewDefaultPathName;
1466 Объявляет — auto PathDel = IGameplayAbilitiesEditorModule::Get().GetGameplayCueNotifyPathDelegate();
1467 Если (PathDel.IsBound())
1469   Записывает в NewDefaultPathName значение PathDel.Execute(GameplayCueTagName)
1471 Иначе
1473   Записывает в GameplayCueTagName значение GameplayCueTagName.Replace(TEXT("GameplayCue."), TEXT(""), ESearchCase::IgnoreCase)
1474   Записывает в NewDefaultPathName значение FString::Printf(TEXT("/Game/GameplayCueNotifies/GC_%s"), *GameplayCueTagName)
1476 Вызывает NewDefaultPathName.ReplaceInline(TEXT("."), TEXT("_"))
1477 Возвращает NewDefaultPathName
```

<a id="sym-618632"></a>

## SGameplayCueEditor::SLATE_USER_ARGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.h, строка 15 · function

```
SGameplayCueEditor::SLATE_USER_ARGS(SGameplayCueEditor)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-618633"></a>

## SGameplayCueEditor::SLATE_END_ARGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.h, строка 16 · prototype

```
SGameplayCueEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-618634"></a>

## SGameplayCueEditor::OnNewGameplayCueTagCommited

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.h, строка 19 · prototype

```
void SGameplayCueEditor::OnNewGameplayCueTagCommited(const FString & TagName,const FString & TagComment,const FName & TagSource)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-618635"></a>

## SGameplayCueEditor::OnSearchTagCommited

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.h, строка 21 · prototype

```
void SGameplayCueEditor::OnSearchTagCommited(const FText & InText,ETextCommit::Type InCommitType)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-618636"></a>

## SGameplayCueEditor::HandleNotify_OpenAssetInEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.h, строка 22 · prototype

```
void SGameplayCueEditor::HandleNotify_OpenAssetInEditor(FString AssetName,int AssetType)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-618637"></a>

## SGameplayCueEditor::HandleNotify_FindAssetInEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.h, строка 23 · prototype

```
void SGameplayCueEditor::HandleNotify_FindAssetInEditor(FString AssetName,int AssetType)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-618638"></a>

## SGameplayCueEditor::GetPathNameForGameplayCueTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.h, строка 25 · prototype

```
FString SGameplayCueEditor::GetPathNameForGameplayCueTag(FString Tag)
```

[Разбор связанной реализации](symbols-0619.md#sym-618631)

<a id="sym-618639"></a>

## SGameplayCueEditor::CreateNewGameplayCueNotifyDialogue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.h, строка 27 · prototype

```
void SGameplayCueEditor::CreateNewGameplayCueNotifyDialogue(FString GameplayCue,UClass * ParentClass)
```

[Разбор связанной реализации](symbols-0619.md#sym-618629)

<a id="sym-618640"></a>

## SGameplayCueEditor::OpenEditorForNotify

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor.h, строка 28 · prototype

```
void SGameplayCueEditor::OpenEditorForNotify(FString NotifyFullPath)
```

[Разбор связанной реализации](symbols-0619.md#sym-618630)

<a id="sym-618641"></a>

## SGameplayCuePickerDialog::Construct

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor_Picker.cpp, строка 6 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SGameplayCuePickerDialog::Construct(const FArguments & InArgs)
```

AST · строки 6–137

```
8 Записывает в WeakParentWindow значение InArgs._ParentWindow
9 Записывает в DefaultClasses значение InArgs._DefaultClasses
10 Записывает в GameplayCueTag значение InArgs._GameplayCueTag
12 Объявляет — FLinearColor AssetColor = FLinearColor::White;
14 Записывает в bPressedOk значение false
15 Записывает в ChosenClass значение NULL
17 Объявляет — FString PathStr = SGameplayCueEditor::GetPathNameForGameplayCueTag(GameplayCueTag);
18 Объявляет — FGameplayCueEditorStrings Strings;
19 Объявляет — auto del = IGameplayAbilitiesEditorModule::Get().GetGameplayCueEditorStringsDelegate();
20 Если (del.IsBound())
22   Записывает в Strings значение del.Execute()
25 Операция — ChildSlot [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SBox) .Visibility(EVisibility::Visible) .Padding(2.f) .WidthOverride(520.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(2.f, 2.f) .AutoHeight() [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage( FAppStyle::GetBrush("AssetThumbnail.AssetBackground") ) .BorderBackgroundColor(AssetColor.CopyWithNewOpacity(0.3f)) [ SNew(SExpandableArea) .AreaTitle(NSLOCTEXT("SGameplayCuePickerDialog", "CommonClassesAreaTitle", "GameplayCue Notifies")) .BodyContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(2.f, 2.f) .AutoHeight() [ SNew(STextBlock) .Text(FText::FromString(Strings.GameplayCueNotifyDescription1)) .AutoWrapText(true) ] +SVerticalBox::Slot() .AutoHeight( ) [ SNew(SListView < UClass* >) .SelectionMode(ESelectionMode::None) .ListItemsSource(&DefaultClasses) .OnGenerateRow(this, &SGameplayCuePickerDialog::GenerateListRow) ] +SVerticalBox::Slot() .Padding(2.f, 2.f) .AutoHeight() [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("This will create a new GameplayCue Notify here:")))) .AutoWrapText(true) ] +SVerticalBox::Slot() .Padding(2.f, 2.f) .AutoHeight() [ SNew(STextBlock) .Text(FText::FromString(PathStr)) .HighlightText(FText::FromString(PathStr)) .AutoWrapText(true) ] +SVerticalBox::Slot() .Padding(2.f, 2.f) .AutoHeight() [ SNew(STextBlock) .Text(FText::FromString(Strings.GameplayCueNotifyDescription2)) .AutoWrapText(true) ] ] ] ] +SVerticalBox::Slot() .Padding(2.f, 2.f) .AutoHeight() [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage( FAppStyle::GetBrush("AssetThumbnail.AssetBackground") ) .BorderBackgroundColor(AssetColor.CopyWithNewOpacity(0.3f)) [ SNew(SExpandableArea) .AreaTitle(NSLOCTEXT("SGameplayCuePickerDialogEvents", "CommonClassesAreaTitleEvents", "Custom BP Events")) .BodyContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(2.f, 2.f) .AutoHeight() [ SNew(STextBlock) .Text(FText::FromString(Strings.GameplayCueEventDescription1)) .AutoWrapText(true) ] +SVerticalBox::Slot() .Padding(2.f, 2.f) .AutoHeight() [ SNew(STextBlock) .Text(FText::FromString(Strings.GameplayCueEventDescription2)) .AutoWrapText(true) ] ] ] ] ] ] ]
```

<a id="sym-618642"></a>

## SGameplayCuePickerDialog::PickGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor_Picker.cpp, строка 140 · function

```
bool SGameplayCuePickerDialog::PickGameplayCue(const FText & TitleText,const TArray<UClass * > & DefaultClasses,UClass * & OutChosenClass,FString InGameplayCueName)
```

AST · строки 140–170

```
143 Объявляет — TSharedRef<SWindow> PickerWindow = SNew(SWindow) .Title(TitleText) .SizingRule( ESizingRule::Autosized ) .ClientSize( FVector2D( 0.f, 600.f )) .SupportsMaximize(false) .SupportsMinimize(false);
150 Объявляет — TSharedRef<SGameplayCuePickerDialog> ClassPickerDialog = SNew(SGameplayCuePickerDialog) .ParentWindow(PickerWindow) .DefaultClasses(DefaultClasses) .GameplayCueTag(InGameplayCueName);
155 Вызывает PickerWindow->SetContent(ClassPickerDialog)
157 Вызывает GEditor->EditorAddModalWindow(PickerWindow)
159 Если (ClassPickerDialog->bPressedOk)
161   Записывает в OutChosenClass значение ClassPickerDialog->ChosenClass
162   Возвращает true
164 Иначе
167   Записывает в OutChosenClass значение NULL
168   Возвращает false
```

<a id="sym-618643"></a>

## SGameplayCuePickerDialog::GenerateListRow

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor_Picker.cpp, строка 173 · function

```
TSharedRef<ITableRow> SGameplayCuePickerDialog::GenerateListRow(UClass * ItemClass,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 173–227

```
175 Объявляет — const FSlateBrush* ItemBrush = FSlateIconFinder::FindIconBrushForClass(ItemClass);
177 Возвращает SNew(STableRow< UClass* >, OwnerTable) [ SNew(SVerticalBox) +SVerticalBox::Slot() .MaxHeight(60.0f) .Padding(10.0f, 6.0f, 0.0f, 4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.65f) [ SNew(SButton) .OnClicked(this, &SGameplayCuePickerDialog::OnDefaultClassPicked, ItemClass) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .FillWidth(0.12f) [ SNew(SImage) .Image(ItemBrush) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) .FillWidth(0.8f) [ SNew(STextBlock) .Text(ItemClass->GetDisplayNameText()) ] ] ] +SHorizontalBox::Slot() .Padding(10.0f, 0.0f) [ SNew(STextBlock) .Text(ItemClass->GetToolTipText(true)) .AutoWrapText(true) ] +SHorizontalBox::Slot() .AutoWidth() [ FEditorClassUtils::GetDocumentationLinkWidget(ItemClass) ] ] ]
```

<a id="sym-618644"></a>

## SGameplayCuePickerDialog::OnDefaultClassPicked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor_Picker.cpp, строка 229 · function

```
FReply SGameplayCuePickerDialog::OnDefaultClassPicked(UClass * InChosenClass)
```

AST · строки 229–238

```
231 Записывает в ChosenClass значение InChosenClass
232 Записывает в bPressedOk значение true
233 Если (WeakParentWindow.IsValid())
235   Вызывает WeakParentWindow.Pin()->RequestDestroyWindow()
237 Возвращает FReply::Handled()
```

<a id="sym-618645"></a>

## SGameplayCuePickerDialog::OnClassPickerConfirmed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor_Picker.cpp, строка 240 · function

```
FReply SGameplayCuePickerDialog::OnClassPickerConfirmed()
```

AST · строки 240–256

```
242 Если (ChosenClass == NULL)
244   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("EditorFactories", "MustChooseClassWarning", "You must choose a class."))
246 Иначе
248   Записывает в bPressedOk значение true
250   Если (WeakParentWindow.IsValid())
252     Вызывает WeakParentWindow.Pin()->RequestDestroyWindow()
255 Возвращает FReply::Handled()
```

<a id="sym-618646"></a>

## SGameplayCuePickerDialog::SLATE_BEGIN_ARGS

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor_Picker.h, строка 35 · function

```
SGameplayCuePickerDialog::SLATE_BEGIN_ARGS(SGameplayCuePickerDialog)
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-618647"></a>

## SGameplayCuePickerDialog::SLATE_ARGUMENT

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor_Picker.h, строка 38 · prototype

```
SGameplayCuePickerDialog::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-618648"></a>

## SGameplayCuePickerDialog::PickGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor_Picker.h, строка 47 · prototype

```
bool SGameplayCuePickerDialog::PickGameplayCue(const FText & TitleText,const TArray<UClass * > & DefaultClasses,UClass * & OutChosenClass,FString InGameplayCueTag)
```

[Разбор связанной реализации](symbols-0619.md#sym-618642)

<a id="sym-618649"></a>

## SGameplayCuePickerDialog::OnClassPicked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor_Picker.h, строка 51 · function

```
void SGameplayCuePickerDialog::OnClassPicked(UClass * InChosenClass)
```

Выполняет присваивание ChosenClass из InChosenClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в ChosenClass значение InChosenClass
```

<a id="sym-618650"></a>

## SGameplayCuePickerDialog::GenerateListRow

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor_Picker.h, строка 57 · prototype

```
TSharedRef<ITableRow> SGameplayCuePickerDialog::GenerateListRow(UClass * InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0619.md#sym-618643)

Комментарий исходника

```
Creates the default class widgets
```

<a id="sym-618651"></a>

## SGameplayCuePickerDialog::OnClassPickerConfirmed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor_Picker.h, строка 60 · prototype

```
FReply SGameplayCuePickerDialog::OnClassPickerConfirmed()
```

[Разбор связанной реализации](symbols-0619.md#sym-618645)

Комментарий исходника

```
Handler for when "Ok" we selected in the class viewer
```

<a id="sym-618652"></a>

## SGameplayCuePickerDialog::OnDefaultClassPicked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor_Picker.h, строка 62 · prototype

```
FReply SGameplayCuePickerDialog::OnDefaultClassPicked(UClass * InChosenClass)
```

[Разбор связанной реализации](symbols-0619.md#sym-618644)

<a id="sym-618653"></a>

## SGameplayCuePickerDialog::OnDefaultAreaExpansionChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor_Picker.h, строка 65 · prototype

```
void SGameplayCuePickerDialog::OnDefaultAreaExpansionChanged(bool bExpanded)
```

Комментарий исходника

```
Handler for the custom button to hide/unhide the default class viewer
```

<a id="sym-618654"></a>

## SGameplayCuePickerDialog::OnCustomAreaExpansionChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/SGameplayCueEditor_Picker.h, строка 68 · prototype

```
void SGameplayCuePickerDialog::OnCustomAreaExpansionChanged(bool bExpanded)
```

Комментарий исходника

```
Handler for the custom button to hide/unhide the class viewer
```

<a id="sym-618655"></a>

## FGameplayCueTrackEditor::CreateTrackEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.cpp, строка 21 · function

```
TSharedRef<ISequencerTrackEditor> FGameplayCueTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 21–24

```
23 Возвращает MakeShared<FGameplayCueTrackEditor>(InSequencer)
```

<a id="sym-618656"></a>

## FGameplayCueTrackEditor::MakeSectionInterface

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.cpp, строка 27 · function

```
TSharedRef<ISequencerSection> FGameplayCueTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 27–30

```
29 Возвращает MakeShared<FSequencerSection>(SectionObject)
```

<a id="sym-618657"></a>

## FGameplayCueTrackEditor::FGameplayCueTrackEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.cpp, строка 33 · function

```
FGameplayCueTrackEditor::FGameplayCueTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 33–35

```
34 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
35 Пустое тело функции.
```

<a id="sym-618658"></a>

## FGameplayCueTrackEditor::BuildObjectBindingTrackMenu

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.cpp, строка 37 · function

```
void FGameplayCueTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 37–49

```
39 Объявляет — auto SubMenuHandler = [this, ObjectBindings](FMenuBuilder& SubMenuBuilder) { this->BuildAddTrackMenuImpl(SubMenuBuilder, ObjectBindings); };
44 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("GameplayCues_Label", "Gameplay Cues"), FText::Format(LOCTEXT("GameplayCues_Tooltip", "Options for triggering gameplay cues on the selected {0}|plural(one=object,other=objects)"), ObjectBindings.Num()), FNewMenuDelegate::CreateLambda(SubMenuHandler) )
```

<a id="sym-618659"></a>

## FGameplayCueTrackEditor::BuildObjectBindingTrackMenu::__anonc1aa5bb80102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.cpp, строка 40 · function

```
FGameplayCueTrackEditor::BuildObjectBindingTrackMenu::__anonc1aa5bb80102(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [this, ObjectBindings]
41 Вызывает this->BuildAddTrackMenuImpl(SubMenuBuilder, ObjectBindings)
```

<a id="sym-618660"></a>

## FGameplayCueTrackEditor::BuildAddTrackMenuImpl

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.cpp, строка 51 · function

```
void FGameplayCueTrackEditor::BuildAddTrackMenuImpl(FMenuBuilder & MenuBuilder,TArrayView<const FGuid> InObjectBindingIDs)
```

AST · строки 51–83

```
53 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
54 Объявляет — UMovieScene* FocusedMovieScene = SequencerPtr ? SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene() : nullptr;
55 Если (FocusedMovieScene == nullptr)
57   Завершает вызов без значения
60 Объявляет — const FFrameNumber StartTime = SequencerPtr->GetLocalTime().Time.FrameNumber;
61 Объявляет — const FFrameRate TickResolution = FocusedMovieScene->GetTickResolution();
62 Объявляет — const int32 DefaultDuration = (1.0 * TickResolution).FrameNumber.Value;
64 Объявляет — TArray<FGuid> ObjectBindingCopy(InObjectBindingIDs.GetData(), InObjectBindingIDs.Num());
66 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddNewRangeTrack", "Gameplay Cue (Range)"), LOCTEXT("AddNewRangeTrack_Tooltip", "Adds a new section that triggers a gameplay cue over a given range"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FGameplayCueTrackEditor::AddTracks, TRange<FFrameNumber>(StartTime, StartTime + DefaultDuration), UMovieSceneGameplayCueSection::StaticClass(), ObjectBindingCopy) ) )
75 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddNewTriggerTrack", "Gameplay Cue (Trigger)"), LOCTEXT("AddNewTriggerTrack_Tooltip", "Adds a new section that can trigger gameplay cues"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FGameplayCueTrackEditor::AddTracks, TRange<FFrameNumber>::All(), UMovieSceneGameplayCueTriggerSection::StaticClass(), ObjectBindingCopy) ) )
```

<a id="sym-618661"></a>

## FGameplayCueTrackEditor::BuildOutlinerEditWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.cpp, строка 85 · function

```
TSharedPtr<SWidget> FGameplayCueTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 85–124

```
87 Вызывает check(Track)
89 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
90 Если (!SequencerPtr.IsValid())
92   Возвращает SNullWidget::NullWidget
95 Объявляет — TWeakObjectPtr<UMovieSceneTrack> WeakTrack = Track;
96 Объявляет — const int32 RowIndex = Params.TrackInsertRowIndex;
98 Объявляет — auto SubMenuCallback = [this, WeakTrack, RowIndex] { FMenuBuilder MenuBuilder(true, nullptr); UMovieSceneTrack* TrackPtr = WeakTrack.Get(); if (TrackPtr) { MenuBuilder.AddMenuEntry( LOCTEXT("AddNewTriggerSection", "Trigger"), LOCTEXT("AddNewTriggerSectionTooltip", "Adds a new section that can trigger gameplay cues at specific times"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FGameplayCueTrackEditor::HandleAddSectionToTrack, TrackPtr, UMovieSceneGameplayCueTriggerSection::StaticClass(), RowIndex + 1)) ); MenuBuilder.AddMenuEntry( LOCTEXT("AddNewRangeSection", "Range"), LOCTEXT("AddNewRangeSectionTooltip", "Adds a new section that executes a gameplay cue over time"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FGameplayCueTrackEditor::HandleAddSectionToTrack, TrackPtr, UMovieSceneGameplayCueSection::StaticClass(), RowIndex + 1)) ); } return MenuBuilder.MakeWidget(); };
123 Возвращает UE::Sequencer::MakeAddButton(LOCTEXT("AddSection", "Section"), FOnGetContent::CreateLambda(SubMenuCallback), Params.ViewModel)
```

<a id="sym-618662"></a>

## FGameplayCueTrackEditor::BuildOutlinerEditWidget::__anonc1aa5bb80202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.cpp, строка 99 · function

```
FGameplayCueTrackEditor::BuildOutlinerEditWidget::__anonc1aa5bb80202
```

Лямбда AST · строки 99–121

```
98 Захват лямбды — [this, WeakTrack, RowIndex]
100 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
102 Объявляет — UMovieSceneTrack* TrackPtr = WeakTrack.Get();
103 Если (TrackPtr)
105   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddNewTriggerSection", "Trigger"), LOCTEXT("AddNewTriggerSectionTooltip", "Adds a new section that can trigger gameplay cues at specific times"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FGameplayCueTrackEditor::HandleAddSectionToTrack, TrackPtr, UMovieSceneGameplayCueTriggerSection::StaticClass(), RowIndex + 1)) )
112   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddNewRangeSection", "Range"), LOCTEXT("AddNewRangeSectionTooltip", "Adds a new section that executes a gameplay cue over time"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FGameplayCueTrackEditor::HandleAddSectionToTrack, TrackPtr, UMovieSceneGameplayCueSection::StaticClass(), RowIndex + 1)) )
120 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-618663"></a>

## FGameplayCueTrackEditor::BuildTrackContextMenu

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.cpp, строка 126 · function

```
void FGameplayCueTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 126–129

```
127 Пустое тело функции.
```

<a id="sym-618664"></a>

## FGameplayCueTrackEditor::SupportsType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.cpp, строка 131 · function

```
bool FGameplayCueTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 131–134

```
133 Возвращает Type == UMovieSceneGameplayCueTrack::StaticClass()
```

<a id="sym-618665"></a>

## FGameplayCueTrackEditor::SupportsSequence

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.cpp, строка 136 · function

```
bool FGameplayCueTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 136–146

```
138 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneGameplayCueTrack::StaticClass()) : ETrackSupport::Default;
140 Если (TrackSupported == ETrackSupport::NotSupported)
142   Возвращает false
145 Возвращает (InSequence && InSequence->IsA(ULevelSequence::StaticClass())) || TrackSupported == ETrackSupport::Supported
```

<a id="sym-618666"></a>

## FGameplayCueTrackEditor::GetIconBrush

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.cpp, строка 148 · function

```
const FSlateBrush * FGameplayCueTrackEditor::GetIconBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "Sequencer.Tracks.Event". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает FAppStyle::GetBrush("Sequencer.Tracks.Event")
```

<a id="sym-618667"></a>

## FGameplayCueTrackEditor::AddTracks

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.cpp, строка 153 · function

```
void FGameplayCueTrackEditor::AddTracks(TRange<FFrameNumber> SectionTickRange,UClass * SectionClass,TArray<FGuid> InObjectBindingIDs)
```

AST · строки 153–190

```
155 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
156 Объявляет — UMovieScene* FocusedMovieScene = SequencerPtr ? SequencerPtr->GetFocusedMovieSceneSequence()->GetMovieScene() : nullptr;
158 Если (FocusedMovieScene == nullptr)
160   Завершает вызов без значения
163 Если (FocusedMovieScene->IsReadOnly())
165   Завершает вызов без значения
168 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddGameplayCueTrack_Transaction", "Add Gameplay Cue Track"));
169 Вызывает FocusedMovieScene->Modify()
171 Если (InObjectBindingIDs.Num() == 0)
173   Объявляет — UMovieSceneGameplayCueTrack* NewMainTrack = FocusedMovieScene->AddTrack<UMovieSceneGameplayCueTrack>();
174   Вызывает AddSectionToTrack(NewMainTrack, SectionTickRange, SectionClass)
176   Вызывает SequencerPtr->OnAddTrack(NewMainTrack, FGuid())
178 Иначе
178   Перебор — for (const FGuid& ObjectBindingID : InObjectBindingIDs)
180     Если (ObjectBindingID.IsValid())
182       Объявляет — UMovieSceneGameplayCueTrack* NewObjectTrack = FocusedMovieScene->AddTrack<UMovieSceneGameplayCueTrack>(ObjectBindingID);
183       Вызывает AddSectionToTrack(NewObjectTrack, SectionTickRange, SectionClass)
185       Вызывает SequencerPtr->OnAddTrack(NewObjectTrack, ObjectBindingID)
189 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-618668"></a>

## FGameplayCueTrackEditor::HandleAddSectionToTrack

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.cpp, строка 192 · function

```
void FGameplayCueTrackEditor::HandleAddSectionToTrack(UMovieSceneTrack * Track,UClass * SectionClass,int32 RowIndex)
```

AST · строки 192–234

```
194 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
195 Если (!SequencerPtr)
197   Завершает вызов без значения
200 Объявляет — UMovieScene* MovieScene = Track->GetTypedOuter<UMovieScene>();
201 Если (MovieScene->IsReadOnly())
203   Завершает вызов без значения
206 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddGameplayCueSection_Transaction", "Add Gameplay Cue Section"));
207 Вызывает Track->Modify()
210 Объявляет — UMovieSceneSection* NewSection = NewObject<UMovieSceneSection>(Track, SectionClass, NAME_None, RF_Transactional);
212 Если (SectionClass == UMovieSceneGameplayCueSection::StaticClass())
214   Объявляет — const FFrameNumber StartTime = SequencerPtr->GetLocalTime().Time.FrameNumber;
215   Объявляет — const int32 DefaultDuration = (1.0 * MovieScene->GetTickResolution()).FrameNumber.Value;
217   Вызывает NewSection->InitialPlacementOnRow(Track->GetAllSections(), StartTime, DefaultDuration, RowIndex)
219 Иначе
221   Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
223     Если (Section && Section->GetRowIndex() >= RowIndex)
225       Вызывает Section->Modify()
226       Вызывает Section->SetRowIndex(Section->GetRowIndex() + 1)
229   Вызывает NewSection->SetRange(TRange<FFrameNumber>::All())
232 Вызывает Track->AddSection(*NewSection)
233 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-618669"></a>

## FGameplayCueTrackEditor::AddSectionToTrack

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.cpp, строка 236 · function

```
void FGameplayCueTrackEditor::AddSectionToTrack(UMovieSceneTrack * Track,const TRange<FFrameNumber> & SectionTickRange,UClass * SectionClass)
```

AST · строки 236–241

```
238 Объявляет — UMovieSceneSection* NewSection = NewObject<UMovieSceneSection>(Track, SectionClass, NAME_None, RF_Transactional);
239 Вызывает NewSection->SetRange(SectionTickRange)
240 Вызывает Track->AddSection(*NewSection)
```

<a id="sym-618670"></a>

## FGameplayCueTrackEditor::CreateTrackEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.h, строка 28 · prototype

```
TSharedRef<ISequencerTrackEditor> FGameplayCueTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0619.md#sym-618655)

Комментарий исходника

```
Factory function to create an instance of this class (called by a sequencer).

@param InSequencer The sequencer instance to be used by this tool.
@return The new instance of this class.
```

<a id="sym-618671"></a>

## FGameplayCueTrackEditor::FGameplayCueTrackEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.h, строка 32 · prototype

```
FGameplayCueTrackEditor::FGameplayCueTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0619.md#sym-618657)

<a id="sym-618672"></a>

## FGameplayCueTrackEditor::BuildObjectBindingTrackMenu

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.h, строка 38 · prototype

```
void FGameplayCueTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0619.md#sym-618658)

<a id="sym-618673"></a>

## FGameplayCueTrackEditor::SupportsType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.h, строка 39 · prototype

```
bool FGameplayCueTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618664)

<a id="sym-618674"></a>

## FGameplayCueTrackEditor::SupportsSequence

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.h, строка 40 · prototype

```
bool FGameplayCueTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618665)

<a id="sym-618675"></a>

## FGameplayCueTrackEditor::GetIconBrush

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.h, строка 41 · prototype

```
const FSlateBrush * FGameplayCueTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618666)

<a id="sym-618676"></a>

## FGameplayCueTrackEditor::BuildTrackContextMenu

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.h, строка 42 · prototype

```
void FGameplayCueTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0619.md#sym-618663)

<a id="sym-618677"></a>

## FGameplayCueTrackEditor::BuildOutlinerEditWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.h, строка 43 · prototype

```
TSharedPtr<SWidget> FGameplayCueTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0619.md#sym-618661)

<a id="sym-618678"></a>

## FGameplayCueTrackEditor::MakeSectionInterface

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.h, строка 44 · prototype

```
TSharedRef<ISequencerSection> FGameplayCueTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0619.md#sym-618656)

<a id="sym-618679"></a>

## FGameplayCueTrackEditor::BuildAddTrackMenuImpl

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.h, строка 48 · prototype

```
void FGameplayCueTrackEditor::BuildAddTrackMenuImpl(FMenuBuilder & MenuBuilder,TArrayView<const FGuid> InObjectBindingIDs)
```

[Разбор связанной реализации](symbols-0619.md#sym-618660)

<a id="sym-618680"></a>

## FGameplayCueTrackEditor::HandleAddSectionToTrack

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.h, строка 49 · prototype

```
void FGameplayCueTrackEditor::HandleAddSectionToTrack(UMovieSceneTrack * Track,UClass * SectionClass,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0619.md#sym-618668)

<a id="sym-618681"></a>

## FGameplayCueTrackEditor::AddTracks

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.h, строка 51 · prototype

```
void FGameplayCueTrackEditor::AddTracks(TRange<FFrameNumber> SectionTickRange,UClass * SectionClass,TArray<FGuid> InObjectBindingIDs)
```

[Разбор связанной реализации](symbols-0619.md#sym-618667)

<a id="sym-618682"></a>

## FGameplayCueTrackEditor::AddSectionToTrack

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Private/Sequencer/GameplayCueTrackEditor.h, строка 52 · prototype

```
void FGameplayCueTrackEditor::AddSectionToTrack(UMovieSceneTrack * Track,const TRange<FFrameNumber> & SectionTickRange,UClass * SectionClass)
```

[Разбор связанной реализации](symbols-0619.md#sym-618669)

<a id="sym-618683"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAttributeDetails,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-618684"></a>

## FAttributeDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 29 · prototype

```
TSharedRef<IDetailCustomization> FAttributeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0619.md#sym-618268)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-618685"></a>

## FAttributeDetails::CustomizeDetails

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 33 · prototype

```
void FAttributeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-618686"></a>

## FAttributeDetails::GetPropertyType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 35 · prototype

```
TSharedPtr<FString> FAttributeDetails::GetPropertyType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-618687"></a>

## FAttributeDetails::OnChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 41 · prototype

```
void FAttributeDetails::OnChangeProperty(TSharedPtr<FString> ItemSelected,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0619.md#sym-618271)

<a id="sym-618688"></a>

## FAttributePropertyDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 48 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAttributePropertyDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0619.md#sym-618262)

<a id="sym-618689"></a>

## FAttributePropertyDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 51 · prototype

```
void FAttributePropertyDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0619.md#sym-618263)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-618690"></a>

## FAttributePropertyDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 52 · prototype

```
void FAttributePropertyDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0619.md#sym-618264)

<a id="sym-618691"></a>

## FAttributePropertyDetails::GetPropertyType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 65 · prototype

```
TSharedPtr<FString> FAttributePropertyDetails::GetPropertyType() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618265)

<a id="sym-618692"></a>

## FAttributePropertyDetails::OnChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 67 · prototype

```
void FAttributePropertyDetails::OnChangeProperty(TSharedPtr<FString> ItemSelected,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0619.md#sym-618266)

<a id="sym-618693"></a>

## FAttributePropertyDetails::OnAttributeChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 68 · prototype

```
void FAttributePropertyDetails::OnAttributeChanged(FProperty * SelectedAttribute)
```

[Разбор связанной реализации](symbols-0619.md#sym-618267)

<a id="sym-618694"></a>

## FScalableFloatDetails::MakeInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 74 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FScalableFloatDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0619.md#sym-618272)

<a id="sym-618695"></a>

## FScalableFloatDetails::FScalableFloatDetails

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 78 · function

```
FScalableFloatDetails::FScalableFloatDetails()
```

AST · строки 78–83

```
79 Инициализирует — : PreviewLevel(0.f) , MinPreviewLevel(DefaultMinPreviewLevel) , MaxPreviewLevel(DefaultMaxPreviewLevel)
82 Пустое тело функции.
```

<a id="sym-618696"></a>

## FScalableFloatDetails::CustomizeHeader

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 87 · prototype

```
UE_API void FScalableFloatDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Реализация для этой записи пока не установлена.

<a id="sym-618697"></a>

## FScalableFloatDetails::CustomizeChildren

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 88 · prototype

```
UE_API void FScalableFloatDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0619.md#sym-618310)

<a id="sym-618698"></a>

## FScalableFloatDetails::IsEditable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 90 · prototype

```
UE_API bool FScalableFloatDetails::IsEditable() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618308)

<a id="sym-618699"></a>

## FScalableFloatDetails::UpdatePreviewLevels

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 91 · prototype

```
UE_API void FScalableFloatDetails::UpdatePreviewLevels()
```

[Разбор связанной реализации](symbols-0619.md#sym-618309)

<a id="sym-618700"></a>

## FScalableFloatDetails::CreateCurveTableWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 94 · prototype

```
UE_API TSharedRef<SWidget> FScalableFloatDetails::CreateCurveTableWidget()
```

[Разбор связанной реализации](symbols-0619.md#sym-618274)

Комментарий исходника

```
Curve Table selector
```

<a id="sym-618701"></a>

## FScalableFloatDetails::GetCurveTablePicker

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 95 · prototype

```
UE_API TSharedRef<SWidget> FScalableFloatDetails::GetCurveTablePicker()
```

Реализация для этой записи пока не установлена.

<a id="sym-618702"></a>

## FScalableFloatDetails::OnSelectCurveTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 96 · prototype

```
UE_API void FScalableFloatDetails::OnSelectCurveTable(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0619.md#sym-618278)

<a id="sym-618703"></a>

## FScalableFloatDetails::OnCloseMenu

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 97 · prototype

```
UE_API void FScalableFloatDetails::OnCloseMenu()
```

[Разбор связанной реализации](symbols-0619.md#sym-618279)

<a id="sym-618704"></a>

## FScalableFloatDetails::GetCurveTableText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 98 · prototype

```
UE_API FText FScalableFloatDetails::GetCurveTableText() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618280)

<a id="sym-618705"></a>

## FScalableFloatDetails::GetCurveTableTooltip

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 99 · prototype

```
UE_API FText FScalableFloatDetails::GetCurveTableTooltip() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618281)

<a id="sym-618706"></a>

## FScalableFloatDetails::GetCurveTableVisiblity

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 100 · prototype

```
UE_API EVisibility FScalableFloatDetails::GetCurveTableVisiblity() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618282)

<a id="sym-618707"></a>

## FScalableFloatDetails::GetAssetButtonVisiblity

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 101 · prototype

```
UE_API EVisibility FScalableFloatDetails::GetAssetButtonVisiblity() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618283)

<a id="sym-618708"></a>

## FScalableFloatDetails::OnBrowseTo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 102 · prototype

```
UE_API void FScalableFloatDetails::OnBrowseTo()
```

[Разбор связанной реализации](symbols-0619.md#sym-618284)

<a id="sym-618709"></a>

## FScalableFloatDetails::OnClear

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 103 · prototype

```
UE_API void FScalableFloatDetails::OnClear()
```

[Разбор связанной реализации](symbols-0619.md#sym-618285)

<a id="sym-618710"></a>

## FScalableFloatDetails::OnUseSelected

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 104 · prototype

```
UE_API void FScalableFloatDetails::OnUseSelected()
```

[Разбор связанной реализации](symbols-0619.md#sym-618286)

<a id="sym-618711"></a>

## FScalableFloatDetails::CreateRegistryTypeWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 107 · prototype

```
UE_API TSharedRef<SWidget> FScalableFloatDetails::CreateRegistryTypeWidget()
```

[Разбор связанной реализации](symbols-0619.md#sym-618275)

Комментарий исходника

```
Registry Type selector
```

<a id="sym-618712"></a>

## FScalableFloatDetails::GetRegistryTypeValueString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 108 · prototype

```
UE_API FString FScalableFloatDetails::GetRegistryTypeValueString() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618287)

<a id="sym-618713"></a>

## FScalableFloatDetails::GetRegistryTypeTooltip

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 109 · prototype

```
UE_API FText FScalableFloatDetails::GetRegistryTypeTooltip() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618288)

<a id="sym-618714"></a>

## FScalableFloatDetails::GetRegistryTypeVisiblity

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 110 · prototype

```
UE_API EVisibility FScalableFloatDetails::GetRegistryTypeVisiblity() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618289)

<a id="sym-618715"></a>

## FScalableFloatDetails::OnCurveSourceChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 113 · prototype

```
UE_API void FScalableFloatDetails::OnCurveSourceChanged()
```

[Разбор связанной реализации](symbols-0619.md#sym-618290)

Комментарий исходника

```
Curve source accessors
```

<a id="sym-618716"></a>

## FScalableFloatDetails::RefreshSourceData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 114 · prototype

```
UE_API void FScalableFloatDetails::RefreshSourceData()
```

[Разбор связанной реализации](symbols-0619.md#sym-618292)

<a id="sym-618717"></a>

## FScalableFloatDetails::GetCurveTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 115 · prototype

```
UE_API class UCurveTable * FScalableFloatDetails::GetCurveTable(FPropertyAccess::Result * OutResult=nullptr) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618293)

<a id="sym-618718"></a>

## FScalableFloatDetails::GetRegistryType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 116 · prototype

```
UE_API FDataRegistryType FScalableFloatDetails::GetRegistryType(FPropertyAccess::Result * OutResult=nullptr) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618294)

<a id="sym-618719"></a>

## FScalableFloatDetails::CreateRowNameWidget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 119 · prototype

```
UE_API TSharedRef<SWidget> FScalableFloatDetails::CreateRowNameWidget()
```

[Разбор связанной реализации](symbols-0619.md#sym-618276)

Комментарий исходника

```
Row/item name widget
```

<a id="sym-618720"></a>

## FScalableFloatDetails::GetRowNameVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 120 · prototype

```
UE_API EVisibility FScalableFloatDetails::GetRowNameVisibility() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618295)

<a id="sym-618721"></a>

## FScalableFloatDetails::GetRowNameComboBoxContentText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 121 · prototype

```
UE_API FText FScalableFloatDetails::GetRowNameComboBoxContentText() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618299)

<a id="sym-618722"></a>

## FScalableFloatDetails::GetRowNameComboBoxContentTooltip

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 122 · prototype

```
UE_API FText FScalableFloatDetails::GetRowNameComboBoxContentTooltip() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618300)

<a id="sym-618723"></a>

## FScalableFloatDetails::OnRowNameChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 123 · prototype

```
UE_API void FScalableFloatDetails::OnRowNameChanged()
```

[Разбор связанной реализации](symbols-0619.md#sym-618291)

<a id="sym-618724"></a>

## FScalableFloatDetails::GetPreviewVisibility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 126 · prototype

```
UE_API EVisibility FScalableFloatDetails::GetPreviewVisibility() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618296)

Комментарий исходника

```
Preview widgets
```

<a id="sym-618725"></a>

## FScalableFloatDetails::GetPreviewLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 127 · prototype

```
UE_API float FScalableFloatDetails::GetPreviewLevel() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618297)

<a id="sym-618726"></a>

## FScalableFloatDetails::SetPreviewLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 128 · prototype

```
UE_API void FScalableFloatDetails::SetPreviewLevel(float NewLevel)
```

[Разбор связанной реализации](symbols-0619.md#sym-618298)

<a id="sym-618727"></a>

## FScalableFloatDetails::GetRowValuePreviewLabel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 129 · prototype

```
UE_API FText FScalableFloatDetails::GetRowValuePreviewLabel() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618301)

<a id="sym-618728"></a>

## FScalableFloatDetails::GetRowValuePreviewText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 130 · prototype

```
UE_API FText FScalableFloatDetails::GetRowValuePreviewText() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618302)

<a id="sym-618729"></a>

## FScalableFloatDetails::GetRowName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 133 · prototype

```
UE_API FName FScalableFloatDetails::GetRowName(FPropertyAccess::Result * OutResult=nullptr) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618303)

Комментарий исходника

```
Row accessors and callbacks
```

<a id="sym-618730"></a>

## FScalableFloatDetails::GetRealCurve

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 134 · prototype

```
UE_API const FRealCurve * FScalableFloatDetails::GetRealCurve(FPropertyAccess::Result * OutResult=nullptr) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618307)

<a id="sym-618731"></a>

## FScalableFloatDetails::GetRegistryId

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 135 · prototype

```
UE_API FDataRegistryId FScalableFloatDetails::GetRegistryId(FPropertyAccess::Result * OutResult=nullptr) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618304)

<a id="sym-618732"></a>

## FScalableFloatDetails::SetRegistryId

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 136 · prototype

```
UE_API void FScalableFloatDetails::SetRegistryId(FDataRegistryId NewId)
```

[Разбор связанной реализации](symbols-0619.md#sym-618305)

<a id="sym-618733"></a>

## FScalableFloatDetails::GetCustomRowNames

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/AttributeDetails.h, строка 137 · prototype

```
UE_API void FScalableFloatDetails::GetCustomRowNames(TArray<FName> & OutRows) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618306)

<a id="sym-618734"></a>

## UGameplayAbilitiesBlueprintFactory::ConfigureProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesBlueprintFactory.h, строка 26 · prototype

```
bool UGameplayAbilitiesBlueprintFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0619.md#sym-618324)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-618735"></a>

## UGameplayAbilitiesBlueprintFactory::FactoryCreateNew

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesBlueprintFactory.h, строка 27 · prototype

```
UObject * UGameplayAbilitiesBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0619.md#sym-618325)

<a id="sym-618736"></a>

## UGameplayAbilitiesBlueprintFactory::FactoryCreateNew

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesBlueprintFactory.h, строка 28 · prototype

```
UObject * UGameplayAbilitiesBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0619.md#sym-618326)

<a id="sym-618737"></a>

## FGameplayAbilitiesEditor::InitGameplayAbilitiesEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditor.h, строка 26 · prototype

```
void FGameplayAbilitiesEditor::InitGameplayAbilitiesEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UBlueprint * > & InBlueprints,bool bShouldOpenInDefaultsMode)
```

[Разбор связанной реализации](symbols-0619.md#sym-618329)

<a id="sym-618738"></a>

## FGameplayAbilitiesEditor::EnsureGameplayAbilityBlueprintIsUpToDate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditor.h, строка 34 · prototype

```
void FGameplayAbilitiesEditor::EnsureGameplayAbilityBlueprintIsUpToDate(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0619.md#sym-618330)

Комментарий исходника

```
Updates existing gameplay ability blueprints to make sure that they are up to date

@param	Blueprint	The blueprint to be updated
```

<a id="sym-618739"></a>

## FGameplayAbilitiesEditor::FGameplayAbilitiesEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditor.h, строка 37 · prototype

```
FGameplayAbilitiesEditor::FGameplayAbilitiesEditor()
```

[Разбор связанной реализации](symbols-0619.md#sym-618327)

<a id="sym-618740"></a>

## FGameplayAbilitiesEditor::~FGameplayAbilitiesEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditor.h, строка 39 · prototype

```
FGameplayAbilitiesEditor::~FGameplayAbilitiesEditor()
```

[Разбор связанной реализации](symbols-0619.md#sym-618328)

<a id="sym-618741"></a>

## FGameplayAbilitiesEditor::GetToolkitFName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditor.h, строка 45 · prototype

```
FName FGameplayAbilitiesEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618331)

Комментарий исходника

```
IToolkit interface
FRED_TODO: don't merge this back
virtual FName GetToolkitContextFName() const override;
```

<a id="sym-618742"></a>

## FGameplayAbilitiesEditor::GetBaseToolkitName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditor.h, строка 46 · prototype

```
FText FGameplayAbilitiesEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618332)

<a id="sym-618743"></a>

## FGameplayAbilitiesEditor::GetToolkitName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditor.h, строка 47 · prototype

```
FText FGameplayAbilitiesEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618333)

<a id="sym-618744"></a>

## FGameplayAbilitiesEditor::GetToolkitToolTipText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditor.h, строка 48 · prototype

```
FText FGameplayAbilitiesEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618334)

<a id="sym-618745"></a>

## FGameplayAbilitiesEditor::GetWorldCentricTabPrefix

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditor.h, строка 49 · prototype

```
FString FGameplayAbilitiesEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618335)

<a id="sym-618746"></a>

## FGameplayAbilitiesEditor::GetWorldCentricTabColorScale

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditor.h, строка 50 · prototype

```
FLinearColor FGameplayAbilitiesEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618336)

<a id="sym-618747"></a>

## FGameplayAbilitiesEditor::GetDocumentationLink

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditor.h, строка 54 · prototype

```
FString FGameplayAbilitiesEditor::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618338)

Комментарий исходника

```
@return the documentation location for this editor
```

<a id="sym-618748"></a>

## FGameplayAbilitiesEditor::GetBlueprintObj

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditor.h, строка 57 · prototype

```
UBlueprint * FGameplayAbilitiesEditor::GetBlueprintObj() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618337)

Комментарий исходника

```
Returns a pointer to the Blueprint object we are currently editing, as long as we are editing exactly one
```

<a id="sym-618749"></a>

## FGameplayCueEditorStrings::FGameplayCueEditorStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditorModule.h, строка 19 · function

```
FGameplayCueEditorStrings::FGameplayCueEditorStrings()
```

AST · строки 19–26

```
21 Записывает в GameplayCueNotifyDescription1 значение FString(TEXT("GameplayCue Notifies are stand alone handlers, similiar to AnimNotifies. Most GameplyCues can be implemented through these notifies. Notifies excel at handling standardized effects. The classes below provide the most common functionality needed."))
22 Записывает в GameplayCueNotifyDescription2 значение FString(TEXT(""))
24 Записывает в GameplayCueEventDescription1 значение FString(TEXT("GameplayCues can also be implemented via custom events on character blueprints."))
25 Записывает в GameplayCueEventDescription2 значение FString(TEXT("To add a custom BP event, open the blueprint and look for custom events starting with GameplayCue.*"))
```

<a id="sym-618750"></a>

## FGameplayCueEditorStrings::FGameplayCueEditorStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditorModule.h, строка 28 · function

```
FGameplayCueEditorStrings::FGameplayCueEditorStrings(FString Notify1,FString Notify2,FString Event1,FString Event2)
```

AST · строки 28–34

```
30 Записывает в GameplayCueNotifyDescription1 значение Notify1
31 Записывает в GameplayCueNotifyDescription2 значение Notify2
32 Записывает в GameplayCueEventDescription1 значение Event1
33 Записывает в GameplayCueEventDescription2 значение Event2
```

<a id="sym-618751"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditorModule.h, строка 37 · prototype

```
DECLARE_DELEGATE_OneParam(FGetGameplayCueNotifyClasses,TArray<UClass * > &)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FGetGameplayCueNotifyClasses,TArray<UClass * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-618752"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditorModule.h, строка 38 · prototype

```
DECLARE_DELEGATE_OneParam(FGetGameplayCueInterfaceClasses,TArray<UClass * > &)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FGetGameplayCueInterfaceClasses,TArray<UClass * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-618753"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditorModule.h, строка 39 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FString,FGetGameplayCuePath,FString)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FGetGameplayCuePath,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-618754"></a>

## IGameplayAbilitiesEditorModule::Get

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditorModule.h, строка 57 · function

```
IGameplayAbilitiesEditorModule & IGameplayAbilitiesEditorModule::Get()
```

Границы Ctags · строки 57–60

```
59 Возвращает FModuleManager::LoadModuleChecked< IGameplayAbilitiesEditorModule >("GameplayAbilitiesEditor")
```

<a id="sym-618755"></a>

## IGameplayAbilitiesEditorModule::IsAvailable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditorModule.h, строка 67 · function

```
bool IGameplayAbilitiesEditorModule::IsAvailable()
```

AST · строки 67–70

```
69 Возвращает FModuleManager::Get().IsModuleLoaded( "GameplayAbilitiesEditor" )
```

<a id="sym-618756"></a>

## IGameplayAbilitiesEditorModule::GetGameplayCueNotifyClassesDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditorModule.h, строка 73 · prototype

```
FGetGameplayCueNotifyClasses & IGameplayAbilitiesEditorModule::GetGameplayCueNotifyClassesDelegate()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-618757"></a>

## IGameplayAbilitiesEditorModule::GetGameplayCueInterfaceClassesDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditorModule.h, строка 75 · prototype

```
FGetGameplayCueInterfaceClasses & IGameplayAbilitiesEditorModule::GetGameplayCueInterfaceClassesDelegate()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-618758"></a>

## IGameplayAbilitiesEditorModule::GetGameplayCueNotifyPathDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditorModule.h, строка 78 · prototype

```
FGetGameplayCuePath & IGameplayAbilitiesEditorModule::GetGameplayCueNotifyPathDelegate()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-618759"></a>

## IGameplayAbilitiesEditorModule::GetGameplayCueEditorStringsDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilitiesEditorModule.h, строка 81 · prototype

```
FGetGameplayCueEditorStrings & IGameplayAbilitiesEditorModule::GetGameplayCueEditorStringsDelegate()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-618760"></a>

## FGameplayAbilityAuditRow::FillDataFromGameplayAbilityBlueprint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilityAudit.h, строка 51 · prototype

```
UE_API void FGameplayAbilityAuditRow::FillDataFromGameplayAbilityBlueprint(const UBlueprint & GameplayAbilityBlueprint)
```

[Разбор связанной реализации](symbols-0619.md#sym-618374)

Комментарий исходника

```
Fill this structure with data from a UBlueprint (GameplayAbility asset).  Return true if successful.
```

<a id="sym-618761"></a>

## FGameplayAbilityAuditRow::FillDataFromGameplayAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilityAudit.h, строка 54 · prototype

```
UE_API void FGameplayAbilityAuditRow::FillDataFromGameplayAbility(const UGameplayAbility & GameplayAbility)
```

[Разбор связанной реализации](symbols-0619.md#sym-618372)

Комментарий исходника

```
Fill this structure with data from a UGameplayAbility (likely compiled from a UBlueprint).  Return true if successful.
```

<a id="sym-618762"></a>

## GameplayAbilityAudit::GatherAllGraphsIncludingMacros

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilityAudit.h, строка 130 · prototype

```
TArray<UEdGraph * > GameplayAbilityAudit::GatherAllGraphsIncludingMacros(const UBlueprint & LoadedInstance)
```

[Разбор связанной реализации](symbols-0619.md#sym-618371)

<a id="sym-618763"></a>

## UGameplayAbilityGraphSchema::SpawnVariableGetNode

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilityGraphSchema.h, строка 24 · prototype

```
class:UK2Node_VariableGet * UGameplayAbilityGraphSchema::SpawnVariableGetNode(const FVector2D GraphPosition,class UEdGraph * ParentGraph,FName VariableName,UStruct * Source) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618385)

Комментарий исходника

```
Creates a new variable getter node and adds it to ParentGraph

@param	GraphPosition		The location of the new node inside the graph
@param	ParentGraph			The graph to spawn the new node in
@param	VariableName		The name of the variable
@param	Source				The source of the variable
@return	A pointer to the newly spawned node
```

<a id="sym-618764"></a>

## UGameplayAbilityGraphSchema::SpawnVariableSetNode

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilityGraphSchema.h, строка 35 · prototype

```
class:UK2Node_VariableSet * UGameplayAbilityGraphSchema::SpawnVariableSetNode(const FVector2D GraphPosition,class UEdGraph * ParentGraph,FName VariableName,UStruct * Source) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618386)

Комментарий исходника

```
Creates a new variable setter node and adds it to ParentGraph

@param	GraphPosition		The location of the new node inside the graph
@param	ParentGraph			The graph to spawn the new node in
@param	VariableName		The name of the variable
@param	Source				The source of the variable
@return	A pointer to the newly spawned node
```

<a id="sym-618765"></a>

## UGameplayAbilityGraphSchema::ShouldAlwaysPurgeOnModification

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayAbilityGraphSchema.h, строка 37 · function

```
bool UGameplayAbilityGraphSchema::ShouldAlwaysPurgeOnModification() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-618766"></a>

## UGameplayEffectCreationMenu::UGameplayEffectCreationMenu

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayEffectCreationMenu.h, строка 37 · prototype

```
UE_API UGameplayEffectCreationMenu::UGameplayEffectCreationMenu()
```

[Разбор связанной реализации](symbols-0619.md#sym-618414)

<a id="sym-618767"></a>

## UGameplayEffectCreationMenu::AddMenuExtensions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/GameplayEffectCreationMenu.h, строка 44 · prototype

```
UE_API void UGameplayEffectCreationMenu::AddMenuExtensions() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618420)

<a id="sym-618768"></a>

## UK2Node_GameplayCueEvent::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/K2Node_GameplayCueEvent.h, строка 19 · prototype

```
void UK2Node_GameplayCueEvent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0619.md#sym-618505)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-618769"></a>

## UK2Node_GameplayCueEvent::GetTooltipText

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/K2Node_GameplayCueEvent.h, строка 23 · prototype

```
FText UK2Node_GameplayCueEvent::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618506)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-618770"></a>

## UK2Node_GameplayCueEvent::GetNodeTitle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/K2Node_GameplayCueEvent.h, строка 24 · prototype

```
FText UK2Node_GameplayCueEvent::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618507)

<a id="sym-618771"></a>

## UK2Node_GameplayCueEvent::IsCompatibleWithGraph

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/K2Node_GameplayCueEvent.h, строка 25 · prototype

```
bool UK2Node_GameplayCueEvent::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

Реализация для этой записи пока не установлена.

<a id="sym-618772"></a>

## UK2Node_GameplayCueEvent::GetMenuActions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/K2Node_GameplayCueEvent.h, строка 29 · prototype

```
void UK2Node_GameplayCueEvent::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618509)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-618773"></a>

## UK2Node_LatentAbilityCall::UK2Node_LatentAbilityCall

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/K2Node_LatentAbilityCall.h, строка 21 · prototype

```
UK2Node_LatentAbilityCall::UK2Node_LatentAbilityCall(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0619.md#sym-618511)

<a id="sym-618774"></a>

## UK2Node_LatentAbilityCall::GetMenuActions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/K2Node_LatentAbilityCall.h, строка 24 · prototype

```
void UK2Node_LatentAbilityCall::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618514)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-618775"></a>

## UK2Node_LatentAbilityCall::IsCompatibleWithGraph

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/K2Node_LatentAbilityCall.h, строка 25 · prototype

```
bool UK2Node_LatentAbilityCall::IsCompatibleWithGraph(UEdGraph const * TargetGraph) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618513)

<a id="sym-618776"></a>

## UK2Node_LatentAbilityCall::ValidateNodeDuringCompilation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/K2Node_LatentAbilityCall.h, строка 26 · prototype

```
void UK2Node_LatentAbilityCall::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618517)

<a id="sym-618777"></a>

## UK2Node_LatentAbilityCall::IsHandling

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/Public/K2Node_LatentAbilityCall.h, строка 30 · prototype

```
bool UK2Node_LatentAbilityCall::IsHandling(TSubclassOf<UGameplayTask> TaskClass) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618512)

<a id="sym-618778"></a>

## UAITask_UseGameplayBehaviorSmartObject::UseSmartObjectWithGameplayBehavior

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/AITask_UseGameplayBehaviorSmartObject.cpp, строка 24 · function

```
UAITask_UseGameplayBehaviorSmartObject * UAITask_UseGameplayBehaviorSmartObject::UseSmartObjectWithGameplayBehavior(AAIController * Controller,const FSmartObjectClaimHandle ClaimHandle,const bool bLockAILogic,ESmartObjectClaimPriority ClaimPriority)
```

AST · строки 24–40

```
26 Если (Controller == nullptr)
28   Вызывает UE_LOGF(LogSmartObject, Error, "AI Controller required to use smart object.")
29   Возвращает nullptr
32 Объявляет — const AActor* Pawn = Controller->GetPawn();
33 Если (Pawn == nullptr)
35   Вызывает UE_LOGF(LogSmartObject, Error, "Pawn required on controller: %ls.", *Controller->GetName())
36   Возвращает nullptr
39 Возвращает UseClaimedSmartObject(*Controller, ClaimHandle, bLockAILogic)
```

<a id="sym-618779"></a>

## UAITask_UseGameplayBehaviorSmartObject::MoveToAndUseSmartObjectWithGameplayBehavior

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/AITask_UseGameplayBehaviorSmartObject.cpp, строка 42 · function

```
UAITask_UseGameplayBehaviorSmartObject * UAITask_UseGameplayBehaviorSmartObject::MoveToAndUseSmartObjectWithGameplayBehavior(AAIController * Controller,const FSmartObjectClaimHandle ClaimHandle,const bool bLockAILogic,ESmartObjectClaimPriority ClaimPriority)
```

AST · строки 42–51

```
44 Объявляет — UAITask_UseGameplayBehaviorSmartObject* NewTask = UseSmartObjectWithGameplayBehavior(Controller, ClaimHandle, bLockAILogic, ClaimPriority);
45 Если (NewTask != nullptr)
47   Вызывает NewTask->SetShouldReachSlotLocation(true)
50 Возвращает NewTask
```

<a id="sym-618780"></a>

## UAITask_UseGameplayBehaviorSmartObject::UseGameplayBehaviorSmartObject

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/AITask_UseGameplayBehaviorSmartObject.cpp, строка 52 · function

```
UAITask_UseGameplayBehaviorSmartObject * UAITask_UseGameplayBehaviorSmartObject::UseGameplayBehaviorSmartObject(AAIController * Controller,AActor * SmartObjectActor,USmartObjectComponent * SmartObjectComponent,const bool bLockAILogic)
```

AST · строки 52–62

```
54 Если (SmartObjectComponent == nullptr && SmartObjectActor != nullptr)
56   Записывает в SmartObjectComponent значение Cast<USmartObjectComponent>(SmartObjectActor->GetComponentByClass(USmartObjectComponent::StaticClass()))
59 Возвращает (SmartObjectComponent && Controller) ? UseSmartObjectComponent(*Controller, *SmartObjectComponent, bLockAILogic, ESmartObjectClaimPriority::Normal) : nullptr
```

<a id="sym-618781"></a>

## UAITask_UseGameplayBehaviorSmartObject::UseSmartObjectComponent

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/AITask_UseGameplayBehaviorSmartObject.cpp, строка 64 · function

```
UAITask_UseGameplayBehaviorSmartObject * UAITask_UseGameplayBehaviorSmartObject::UseSmartObjectComponent(AAIController & Controller,const USmartObjectComponent & SmartObjectComponent,const bool bLockAILogic,ESmartObjectClaimPriority ClaimPriority)
```

AST · строки 64–103

```
66 Объявляет — AActor* Pawn = Controller.GetPawn();
67 Если (Pawn == nullptr)
69   Вызывает UE_LOGF(LogSmartObject, Error, "Pawn required on controller: %ls.", *Controller.GetName())
70   Возвращает nullptr
73 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = USmartObjectSubsystem::GetCurrent(Pawn->GetWorld());
74 Если (SmartObjectSubsystem == nullptr)
76   Вызывает UE_LOGF(LogSmartObject, Error, "No SmartObjectSubsystem in world: %ls.", *GetNameSafe(Pawn->GetWorld()))
77   Возвращает nullptr
80 Объявляет — FSmartObjectRequestFilter Filter;
81 Записывает в Filter.ClaimPriority значение ClaimPriority
82 Записывает в Filter.BehaviorDefinitionClasses значение { UGameplayBehaviorSmartObjectBehaviorDefinition::StaticClass() }
83 Объявляет — const IGameplayTagAssetInterface* TagsSource = Cast<const IGameplayTagAssetInterface>(Pawn);
84 Если (TagsSource != nullptr)
86   Вызывает TagsSource->GetOwnedGameplayTags(Filter.UserTags)
89 Объявляет — TArray<FSmartObjectSlotHandle> SlotHandles;
90 Объявляет — const FSmartObjectActorUserData ActorUserData(Pawn);
91 Объявляет — const FConstStructView ActorUserDataView(FConstStructView::Make(ActorUserData));
93 Вызывает SmartObjectSubsystem->FindSlots(SmartObjectComponent.GetRegisteredHandle(), Filter, SlotHandles, ActorUserDataView)
95 Если (SlotHandles.IsEmpty())
97   Возвращает nullptr
100 Объявляет — const FSmartObjectClaimHandle ClaimHandle = SmartObjectSubsystem->MarkSlotAsClaimed(SlotHandles.Top(), ClaimPriority, ActorUserDataView);
102 Возвращает ClaimHandle.IsValid() ? UseClaimedSmartObject(Controller, ClaimHandle, bLockAILogic) : nullptr
```

<a id="sym-618782"></a>

## UAITask_UseGameplayBehaviorSmartObject::UseClaimedSmartObject

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/AITask_UseGameplayBehaviorSmartObject.cpp, строка 105 · function

```
UAITask_UseGameplayBehaviorSmartObject * UAITask_UseGameplayBehaviorSmartObject::UseClaimedSmartObject(AAIController & Controller,const FSmartObjectClaimHandle ClaimHandle,const bool bLockAILogic)
```

AST · строки 105–121

```
107 Объявляет — UAITask_UseGameplayBehaviorSmartObject* MyTask = NewAITask<UAITask_UseGameplayBehaviorSmartObject>(Controller, EAITaskPriority::High);
108 Если (MyTask == nullptr)
110   Возвращает nullptr
113 Вызывает MyTask->SetClaimHandle(ClaimHandle)
115 Если (bLockAILogic)
117   Вызывает MyTask->RequestAILogicLocking()
120 Возвращает MyTask
```

<a id="sym-618783"></a>

## UAITask_UseGameplayBehaviorSmartObject::UAITask_UseGameplayBehaviorSmartObject

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/AITask_UseGameplayBehaviorSmartObject.cpp, строка 126 · function

```
UAITask_UseGameplayBehaviorSmartObject::UAITask_UseGameplayBehaviorSmartObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 126–134

```
127 Инициализирует — : Super(ObjectInitializer)
130 Записывает в bBehaviorFinished значение false
```

<a id="sym-618784"></a>

## UAITask_UseGameplayBehaviorSmartObject::TickTask

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/AITask_UseGameplayBehaviorSmartObject.cpp, строка 136 · function

```
void UAITask_UseGameplayBehaviorSmartObject::TickTask(const float DeltaTime)
```

AST · строки 136–146

```
138 Вызывает Super::TickTask(DeltaTime)
140 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
141   Если (MoveToTask != nullptr)
143     Вызывает DrawDebugDirectionalArrow(OwnerController->GetWorld(), OwnerController->GetPawn()->GetActorLocation(), MoveToTask->GetMoveRequestRef().GetGoalLocation(), 10000.f, FColor::Yellow)
```

<a id="sym-618785"></a>

## UAITask_UseGameplayBehaviorSmartObject::Activate

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/AITask_UseGameplayBehaviorSmartObject.cpp, строка 148 · function

```
void UAITask_UseGameplayBehaviorSmartObject::Activate()
```

AST с фрагментами · строки 148–209

```
150 Вызывает Super::Activate()
152 Объявляет — bool bSuccess = false;
153 Операция — ON_SCOPE_EXIT { if (!bSuccess) { EndTask(); } }
161 Если (!ensureMsgf(ClaimedHandle.IsValid(), TEXT("SmartObject handle must be valid at this point.")))
163   Завершает вызов без значения
166 Если (OwnerController->GetPawn() == nullptr)
168   Вызывает UE_VLOG(OwnerController, LogSmartObject, Error, TEXT("Pawn required to use GameplayBehavior with claim handle: %s."), *LexToString(ClaimedHandle))
169   Завершает вызов без значения
172 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = USmartObjectSubsystem::GetCurrent(OwnerController->GetWorld());
173 Если (!ensureMsgf(SmartObjectSubsystem != nullptr, TEXT("SmartObjectSubsystem must be accessible at this point.")))
175   Завершает вызов без значения
179 Если (!SmartObjectSubsystem->IsClaimedSmartObjectValid(ClaimedHandle))
181   Вызывает UE_VLOG(OwnerController, LogSmartObject, Log, TEXT("Claim handle: %s refers to an object that is no longer available."), *LexToString(ClaimedHandle))
182   Завершает вызов без значения
186 Вызывает SmartObjectSubsystem->RegisterSlotInvalidationCallback(ClaimedHandle, FOnSlotInvalidated::CreateUObject(this, &UAITask_UseGameplayBehaviorSmartObject::OnSlotInvalidated))
188 Если (bShouldUseMoveTo)
190   Объявляет — const TOptional<FVector> GoalLocation = SmartObjectSubsystem->GetSlotLocation(ClaimedHandle);
191   Если (!ensureMsgf(GoalLocation.IsSet(), TEXT("Unable to extract a valid slot location.")))
193     Завершает вызов без значения
196   Объявляет — FAIMoveRequest MoveReq(GoalLocation.GetValue());
197   Вызывает MoveReq.SetUsePathfinding(true)
198   Вызывает MoveReq.SetAllowPartialPath(false)
200   Записывает в MoveToTask значение NewAITask<UAITask_MoveTo>(*OwnerController, *this, EAITaskPriority::High, TEXT("SmartObject"))
201   Вызывает MoveToTask->SetUp(OwnerController, MoveReq)
202   Вызывает MoveToTask->ReadyForActivation()
203   Записывает в bSuccess значение true
205 Иначе
207   Записывает в bSuccess значение StartInteraction()
```

<a id="sym-618786"></a>

## UAITask_UseGameplayBehaviorSmartObject::StartInteraction

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/AITask_UseGameplayBehaviorSmartObject.cpp, строка 211 · function

```
bool UAITask_UseGameplayBehaviorSmartObject::StartInteraction()
```

AST · строки 211–240

```
213 Вызывает check(OwnerController)
214 Объявляет — UWorld* World = OwnerController->GetWorld();
215 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = USmartObjectSubsystem::GetCurrent(World);
216 Если (!ensure(SmartObjectSubsystem))
218   Возвращает false
221 Объявляет — const UGameplayBehaviorSmartObjectBehaviorDefinition* SmartObjectGameplayBehaviorDefinition = SmartObjectSubsystem->MarkSlotAsOccupied<UGameplayBehaviorSmartObjectBehaviorDefinition>(ClaimedHandle);
222 Объявляет — const UGameplayBehaviorConfig* GameplayBehaviorConfig = SmartObjectGameplayBehaviorDefinition != nullptr ? SmartObjectGameplayBehaviorDefinition->GameplayBehaviorConfig.Get() : nullptr;
223 Записывает в GameplayBehavior значение GameplayBehaviorConfig != nullptr ? GameplayBehaviorConfig->GetBehavior(*World) : nullptr
224 Если (GameplayBehavior == nullptr)
226   Возвращает false
229 Объявляет — const USmartObjectComponent* SmartObjectComponent = SmartObjectSubsystem->GetSmartObjectComponent(ClaimedHandle);
230 Объявляет — AActor& InteractorActor = *OwnerController->GetPawn();
231 Объявляет — AActor* InteracteeActor = SmartObjectComponent ? SmartObjectComponent->GetOwner() : nullptr;
232 Объявляет — const bool bBehaviorActive = UGameplayBehaviorSubsystem::TriggerBehavior(*GameplayBehavior, InteractorActor, GameplayBehaviorConfig, InteracteeActor);
234 Если (bBehaviorActive)
236   Записывает в OnBehaviorFinishedNotifyHandle значение GameplayBehavior->GetOnBehaviorFinishedDelegate().AddUObject(this, &UAITask_UseGameplayBehaviorSmartObject::OnSmartObjectBehaviorFinished)
239 Возвращает bBehaviorActive
```

<a id="sym-618787"></a>

## UAITask_UseGameplayBehaviorSmartObject::OnGameplayTaskDeactivated

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/AITask_UseGameplayBehaviorSmartObject.cpp, строка 242 · function

```
void UAITask_UseGameplayBehaviorSmartObject::OnGameplayTaskDeactivated(UGameplayTask & Task)
```

AST · строки 242–265

```
244 Если (MoveToTask == &Task)
246   Если (MoveToTask->IsFinished())
248     Если (MoveToTask->WasMoveSuccessful())
250       Записывает в MoveToTask значение nullptr
251       Если (StartInteraction() == false)
253         Вызывает EndTask()
256     Иначе
258       Вызывает OnMoveToFailed.Broadcast()
259       Вызывает EndTask()
264 Вызывает Super::OnGameplayTaskDeactivated(Task)
```

<a id="sym-618788"></a>

## UAITask_UseGameplayBehaviorSmartObject::OnDestroy

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/AITask_UseGameplayBehaviorSmartObject.cpp, строка 267 · function

```
void UAITask_UseGameplayBehaviorSmartObject::OnDestroy(const bool bInOwnerFinished)
```

AST · строки 267–296

```
269 Если (ClaimedHandle.IsValid())
271   Если (ensureMsgf(IsValid(OwnerController), TEXT("OwnerController is expected to always be valid")))
273     Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = USmartObjectSubsystem::GetCurrent(OwnerController->GetWorld());
274     Если (IsValid(SmartObjectSubsystem))
276       Вызывает SmartObjectSubsystem->MarkSlotAsFree(ClaimedHandle)
277       Вызывает SmartObjectSubsystem->UnregisterSlotInvalidationCallback(ClaimedHandle)
280   Вызывает ClaimedHandle.Invalidate()
283 Если (TaskState != EGameplayTaskState::Finished)
285   Если (GameplayBehavior != nullptr && bBehaviorFinished)
287     Вызывает OnSucceeded.Broadcast()
289   Иначе
291     Вызывает OnFailed.Broadcast()
295 Вызывает Super::OnDestroy(bInOwnerFinished)
```

<a id="sym-618789"></a>

## UAITask_UseGameplayBehaviorSmartObject::OnSlotInvalidated

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/AITask_UseGameplayBehaviorSmartObject.cpp, строка 298 · function

```
void UAITask_UseGameplayBehaviorSmartObject::OnSlotInvalidated(const FSmartObjectClaimHandle & ClaimHandle,ESmartObjectSlotState State)
```

Передаёт управление Abort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает Abort()
```

<a id="sym-618790"></a>

## UAITask_UseGameplayBehaviorSmartObject::Abort

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/AITask_UseGameplayBehaviorSmartObject.cpp, строка 303 · function

```
void UAITask_UseGameplayBehaviorSmartObject::Abort()
```

AST · строки 303–329

```
305 Если (MoveToTask)
309   Объявляет — UAITask_MoveTo* Task = MoveToTask;
310   Записывает в MoveToTask значение nullptr
311   Вызывает Task->ExternalCancel()
313 Иначе
313   Если (!bBehaviorFinished)
315     Если (GameplayBehavior != nullptr)
317       Вызывает check(OwnerController)
318       Вызывает GameplayBehavior->GetOnBehaviorFinishedDelegate().Remove(OnBehaviorFinishedNotifyHandle)
321       Если (APawn* OwnerPawn = OwnerController->GetPawn())
323         Вызывает GameplayBehavior->AbortBehavior(*OwnerPawn)
328 Вызывает EndTask()
```

<a id="sym-618791"></a>

## UAITask_UseGameplayBehaviorSmartObject::OnSmartObjectBehaviorFinished

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/AITask_UseGameplayBehaviorSmartObject.cpp, строка 331 · function

```
void UAITask_UseGameplayBehaviorSmartObject::OnSmartObjectBehaviorFinished(UGameplayBehavior & Behavior,AActor & Avatar,const bool bInterrupted)
```

AST · строки 331–343

```
333 Вызывает ensureMsgf(IsValid(OwnerController), TEXT("OwnerController is expected to always be valid"))
337 Если (OwnerController && OwnerController->GetPawn() == &Avatar)
339   Вызывает Behavior.GetOnBehaviorFinishedDelegate().Remove(OnBehaviorFinishedNotifyHandle)
340   Записывает в bBehaviorFinished значение true
341   Вызывает EndTask()
```

<a id="sym-618792"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::UBTTask_FindAndUseGameplayBehaviorSmartObject

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.cpp, строка 16 · function

```
UBTTask_FindAndUseGameplayBehaviorSmartObject::UBTTask_FindAndUseGameplayBehaviorSmartObject()
```

AST · строки 16–22

```
18 Записывает в Radius значение 500.f
19 Записывает в EQSQueryFinishedDelegate значение FQueryFinishedSignature::CreateUObject(this, &UBTTask_FindAndUseGameplayBehaviorSmartObject::OnQueryFinished)
20 Записывает в EQSRequest.RunMode значение EEnvQueryRunMode::AllMatching
21 Записывает в bNotifyTaskFinished значение true
```

<a id="sym-618793"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::InitializeMemory

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.cpp, строка 24 · function

```
void UBTTask_FindAndUseGameplayBehaviorSmartObject::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 24–27

```
26 Вызывает InitializeNodeMemory<FBTUseSOTaskMemory>(NodeMemory, InitType)
```

<a id="sym-618794"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::CleanupMemory

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.cpp, строка 29 · function

```
void UBTTask_FindAndUseGameplayBehaviorSmartObject::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 29–32

```
31 Вызывает CleanupNodeMemory<FBTUseSOTaskMemory>(NodeMemory, CleanupType)
```

<a id="sym-618795"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::ExecuteTask

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.cpp, строка 34 · function

```
EBTNodeResult::Type UBTTask_FindAndUseGameplayBehaviorSmartObject::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 34–109

```
36 Объявляет — EBTNodeResult::Type NodeResult = EBTNodeResult::Failed;
38 Объявляет — UWorld* World = GetWorld();
39 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = USmartObjectSubsystem::GetCurrent(World);
40 Объявляет — AAIController* MyController = OwnerComp.GetAIOwner();
41 Если (SmartObjectSubsystem == nullptr || MyController == nullptr || MyController->GetPawn() == nullptr)
44   Возвращает EBTNodeResult::Failed
47 Объявляет — FBTUseSOTaskMemory* MyMemory = reinterpret_cast<FBTUseSOTaskMemory*>(NodeMemory);
48 Вызывает MyMemory->TaskInstance.Reset()
49 Записывает в MyMemory->EQSRequestID значение INDEX_NONE
51 Объявляет — AActor& Avatar = *MyController->GetPawn();
53 Если (EQSRequest.IsValid() && (EQSRequest.EQSQueryBlackboardKey.IsSet() || EQSRequest.QueryTemplate))
55   Объявляет — const UBlackboardComponent* BlackboardComponent = OwnerComp.GetBlackboardComponent();
56   Записывает в MyMemory->EQSRequestID значение EQSRequest.Execute(Avatar, BlackboardComponent, EQSQueryFinishedDelegate)
58   Если (MyMemory->EQSRequestID != INDEX_NONE)
60     Записывает в NodeResult значение EBTNodeResult::InProgress
63 Иначе
65   Объявляет — const FVector UserLocation = Avatar.GetActorLocation();
68   Объявляет — FSmartObjectRequestFilter Filter;
69   Записывает в Filter.ActivityRequirements значение ActivityRequirements
70   Записывает в Filter.BehaviorDefinitionClasses значение { UGameplayBehaviorSmartObjectBehaviorDefinition::StaticClass() }
71   Объявляет — const IGameplayTagAssetInterface* TagsSource = Cast<const IGameplayTagAssetInterface>(&Avatar);
72   Если (TagsSource != nullptr)
74     Вызывает TagsSource->GetOwnedGameplayTags(Filter.UserTags)
78   Объявляет — FSmartObjectRequest Request(FBox(UserLocation, UserLocation).ExpandBy(FVector(Radius), FVector(Radius)), Filter);
79   Объявляет — TArray<FSmartObjectRequestResult> Results;
80   Объявляет — const FSmartObjectActorUserData ActorUserData(&Avatar);
81   Объявляет — const FConstStructView ActorUserDataView(FConstStructView::Make(ActorUserData));
83   Если (SmartObjectSubsystem->FindSmartObjects(Request, Results, ActorUserDataView))
85     Перебор — for (const FSmartObjectRequestResult& Result : Results)
87       Объявляет — FSmartObjectClaimHandle ClaimHandle = SmartObjectSubsystem->MarkSlotAsClaimed(Result.SlotHandle, ClaimPriority, ActorUserDataView);
88       Если (ClaimHandle.IsValid())
90         Вызывает UseClaimedSmartObject(OwnerComp, ClaimHandle, *MyMemory)
92         Записывает в NodeResult значение EBTNodeResult::InProgress
93         Вызывает UE_VLOG_UELOG(MyController, LogSmartObject, Log, TEXT("%s claimed smart object: %s"), *GetNodeName(), *LexToString(ClaimHandle))
94         Выходит из ближайшего цикла или switch — break;
98     Вызывает UE_CVLOG_UELOG(NodeResult == EBTNodeResult::Failed, MyController, LogSmartObject, Warning, TEXT("%s failed to claim smart object"), *GetNodeName())
100   Иначе
102     Вызывает UE_VLOG_UELOG(MyController, LogSmartObject , Verbose, TEXT("%s failed to find smart objects for request: %s") , *GetNodeName(), *Avatar.GetName())
108 Возвращает NodeResult
```

<a id="sym-618796"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::AbortTask

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.cpp, строка 111 · function

```
EBTNodeResult::Type UBTTask_FindAndUseGameplayBehaviorSmartObject::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 111–139

```
113 Вызывает check(NodeMemory)
115 Объявляет — FBTUseSOTaskMemory* MyMemory = reinterpret_cast<FBTUseSOTaskMemory*>(NodeMemory);
116 Если (UAITask_UseGameplayBehaviorSmartObject* UseSOTask = MyMemory->TaskInstance.Get())
118   Вызывает UseSOTask->ExternalCancel()
119   Вызывает MyMemory->TaskInstance.Reset()
122 Если (MyMemory->EQSRequestID != INDEX_NONE)
126   Объявляет — const int32 EQSRequestID = MyMemory->EQSRequestID;
127   Записывает в MyMemory->EQSRequestID значение INDEX_NONE
129   Если (UWorld* World = OwnerComp.GetWorld())
131     Если (UEnvQueryManager* EnvQueryManager = UEnvQueryManager::GetCurrent(World))
133       Вызывает EnvQueryManager->AbortQuery(EQSRequestID)
138 Возвращает EBTNodeResult::Aborted
```

<a id="sym-618797"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::OnTaskFinished

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.cpp, строка 141 · function

```
void UBTTask_FindAndUseGameplayBehaviorSmartObject::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

AST · строки 141–149

```
143 Объявляет — FBTUseSOTaskMemory* MyMemory = reinterpret_cast<FBTUseSOTaskMemory*>(NodeMemory);
144 Если (UAITask_UseGameplayBehaviorSmartObject* UseSOTask = MyMemory->TaskInstance.Get())
146   Вызывает check(UseSOTask->IsFinished())
148 Вызывает check(MyMemory->EQSRequestID == INDEX_NONE)
```

<a id="sym-618798"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::GetStaticDescription

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.cpp, строка 151 · function

```
FString UBTTask_FindAndUseGameplayBehaviorSmartObject::GetStaticDescription() const
```

AST · строки 151–163

```
153 Объявляет — FString Result;
154 Если (ActivityRequirements.IsEmpty() == false)
156   Обновляет Result операцией += с FString::Printf(TEXT("Object requirements: %s") , *ActivityRequirements.GetDescription())
160 Возвращает Result.Len() > 0 ? Result : Super::GetStaticDescription()
```

<a id="sym-618799"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::InitializeFromAsset

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.cpp, строка 165 · function

```
void UBTTask_FindAndUseGameplayBehaviorSmartObject::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 165–169

```
167 Вызывает Super::InitializeFromAsset(Asset)
168 Вызывает EQSRequest.InitForOwnerAndBlackboard(*this, GetBlackboardAsset())
```

<a id="sym-618800"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::OnQueryFinished

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.cpp, строка 171 · function

```
void UBTTask_FindAndUseGameplayBehaviorSmartObject::OnQueryFinished(TSharedPtr<FEnvQueryResult> Result)
```

AST с фрагментами · строки 171–254

```
173 Если (!Result)
175   Завершает вызов без значения
178 Объявляет — AActor* MyOwner = Cast<AActor>(Result->Owner.Get());
179 Если (APawn* PawnOwner = Cast<APawn>(MyOwner))
181   Записывает в MyOwner значение PawnOwner->GetController()
184 Объявляет — UBehaviorTreeComponent* BTComponent = MyOwner ? MyOwner->FindComponentByClass<UBehaviorTreeComponent>() : NULL;
185 Если (!BTComponent)
187   Вызывает UE_LOGF(LogBehaviorTree, Warning, "%ls [%ls]: Unable to find behavior tree to notify about finished query!" , ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(MyOwner))
189   Завершает вызов без значения
192 Объявляет — const FEnvQueryResult& QueryResult = *Result.Get();
194 Объявляет — uint8* RawMemory = BTComponent->GetNodeMemory(this, BTComponent->FindInstanceContainingNode(this));
195 Вызывает check(RawMemory)
196 Объявляет — FBTUseSOTaskMemory* MyMemory = reinterpret_cast<FBTUseSOTaskMemory*>(RawMemory);
197 Если (MyMemory->EQSRequestID != QueryResult.QueryID)
199   Вызывает UE_VLOG_UELOG(BTComponent, LogBehaviorTree, Log, TEXT("%s [%s] ignoring EQS result due to QueryID mismatch.") , ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(MyOwner))
202   Вызывает check(MyMemory->EQSRequestID != INDEX_NONE)
206 Иначе
206   Если (QueryResult.IsAborted())
208     Вызывает UE_VLOG_UELOG(BTComponent, LogBehaviorTree, Log, TEXT("%s [%s] observed EQS query finished as Aborted. Aborting the BT node as well.") , ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(MyOwner))
211     Вызывает FinishLatentTask(*BTComponent, EBTNodeResult::Aborted)
212     Завершает вызов без значения
218 Записывает в MyMemory->EQSRequestID значение INDEX_NONE
220 Объявляет — bool bSmartObjectClaimed = false;
222 Если (QueryResult.IsSuccessful() && (QueryResult.Items.Num() >= 1))
224   Если (QueryResult.ItemType->IsChildOf(UEnvQueryItemType_SmartObject::StaticClass()) == false)
226     Вызывает UE_VLOG_UELOG(BTComponent, LogSmartObject, Error, TEXT("%s used EQS query that did not generate EnvQueryItemType_SmartObject items"), *GetNodeName())
228   Иначе
228     Если (USmartObjectSubsystem* SmartObjectSubsystem = USmartObjectSubsystem::GetCurrent(MyOwner->GetWorld()))
230       Объявляет — const FSmartObjectActorUserData ActorUserData(Cast<AActor>(Result->Owner.Get()));
231       Объявляет — const FConstStructView ActorUserDataView(FConstStructView::Make(ActorUserData));
234       Цикл — for (int i = 0; i < QueryResult.Items.Num(); ++i)
236         Объявляет — const FSmartObjectSlotEQSItem& Item = UEnvQueryItemType_SmartObject::GetValue(QueryResult.GetItemRawMemory(i));
237         Объявляет — const FSmartObjectClaimHandle ClaimHandle = SmartObjectSubsystem->MarkSlotAsClaimed(Item.SlotHandle, ClaimPriority, ActorUserDataView);
238         Если (ClaimHandle.IsValid())
240           Вызывает UseClaimedSmartObject(*BTComponent, ClaimHandle, *MyMemory)
241           Записывает в bSmartObjectClaimed значение true
243           Вызывает UE_VLOG_UELOG(BTComponent, LogSmartObject, Log, TEXT("%s claimed EQS-found smart object: %s"), *GetNodeName(), *LexToString(ClaimHandle))
244           Выходит из ближайшего цикла или switch — break;
250 Если (bSmartObjectClaimed == false)
252   Вызывает FinishLatentTask(*BTComponent, EBTNodeResult::Failed)
```

<a id="sym-618801"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::UseClaimedSmartObject

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.cpp, строка 256 · function

```
void UBTTask_FindAndUseGameplayBehaviorSmartObject::UseClaimedSmartObject(UBehaviorTreeComponent & OwnerComp,FSmartObjectClaimHandle ClaimHandle,FBTUseSOTaskMemory & MyMemory)
```

AST · строки 256–265

```
258 Вызывает checkSlow(ClaimHandle.IsValid())
259 Объявляет — UAITask_UseGameplayBehaviorSmartObject* UseSOTask = NewBTAITask<UAITask_UseGameplayBehaviorSmartObject>(OwnerComp);
260 Вызывает UseSOTask->SetClaimHandle(ClaimHandle)
261 Вызывает UseSOTask->SetShouldReachSlotLocation(true)
262 Вызывает UseSOTask->ReadyForActivation()
264 Записывает в MyMemory.TaskInstance значение UseSOTask
```

<a id="sym-618802"></a>

## UGameplayBehaviorSmartObjectBehaviorDefinition::GetPreloadDependencies

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/GameplayBehaviorSmartObjectBehaviorDefinition.cpp, строка 9 · function

```
void UGameplayBehaviorSmartObjectBehaviorDefinition::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 9–17

```
11 Вызывает Super::GetPreloadDependencies(OutDeps)
13 Если (GameplayBehaviorConfig)
15   Вызывает OutDeps.Add(GameplayBehaviorConfig)
```

<a id="sym-618803"></a>

## UGameplayBehaviorSmartObjectsBlueprintFunctionLibrary::UseGameplayBehaviorSmartObject

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/GameplayBehaviorSmartObjectsBlueprintFunctionLibrary.cpp, строка 10 · function

```
bool UGameplayBehaviorSmartObjectsBlueprintFunctionLibrary::UseGameplayBehaviorSmartObject(AActor * Avatar,AActor * SmartObject)
```

AST с фрагментами · строки 10–31

```
12 Если (Avatar == nullptr || SmartObject == nullptr)
14   Возвращает false
17 Объявляет — AAIController* AIController = UAIBlueprintHelperLibrary::GetAIController(Avatar);
18 Если (AIController != nullptr)
20   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UAITask_UseGameplayBehaviorSmartObject* Task = UAITask_UseGameplayBehaviorSmartObject::UseGameplayBehaviorSmartObject(AIController, SmartObject, nullptr);
22   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Task != nullptr)
25   Вызывает Task->ReadyForActivation()
27   Возвращает Task != nullptr
30 Возвращает false
```

<a id="sym-618804"></a>

## IGameplayBehaviorSmartObjectsModule::Get

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/GameplayBehaviorSmartObjectsModule.cpp, строка 10 · function

```
IGameplayBehaviorSmartObjectsModule & IGameplayBehaviorSmartObjectsModule::Get()
```

Границы Ctags · строки 10–13

```
12 Возвращает FModuleManager::LoadModuleChecked<IGameplayBehaviorSmartObjectsModule>("GameplayBehaviorSmartObjectsModule")
```

<a id="sym-618805"></a>

## IGameplayBehaviorSmartObjectsModule::IsAvailable

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Private/GameplayBehaviorSmartObjectsModule.cpp, строка 15 · function

```
bool IGameplayBehaviorSmartObjectsModule::IsAvailable()
```

AST · строки 15–18

```
17 Возвращает FModuleManager::Get().IsModuleLoaded("GameplayBehaviorSmartObjectsModule")
```

<a id="sym-618806"></a>

## UAITask_UseGameplayBehaviorSmartObject::UAITask_UseGameplayBehaviorSmartObject

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 23 · prototype

```
UE_API UAITask_UseGameplayBehaviorSmartObject::UAITask_UseGameplayBehaviorSmartObject(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0619.md#sym-618783)

<a id="sym-618807"></a>

## UAITask_UseGameplayBehaviorSmartObject::UseSmartObjectWithGameplayBehavior

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 34 · prototype

```
UE_API UAITask_UseGameplayBehaviorSmartObject * UAITask_UseGameplayBehaviorSmartObject::UseSmartObjectWithGameplayBehavior(AAIController * Controller,FSmartObjectClaimHandle ClaimHandle,bool bLockAILogic=true,ESmartObjectClaimPriority ClaimPriority=ESmartObjectClaimPriority::Normal)
```

[Разбор связанной реализации](symbols-0619.md#sym-618778)

Комментарий исходника

```
Helper function to create an AITask that interacts with the SmartObject slot using the GameplayBehavior definition
This version starts the interaction on spot so the actor needs to be at the desired position. 
@param Controller The controller for which the attached pawn will take part to the GameplayBehavior.
@param ClaimHandle The handle to an already claimed slot.
@param bLockAILogic Indicates if the task adds UAIResource_Logic to the set of Claimed resources 
@return The AITask executing the GameplayBehavior.
```

<a id="sym-618808"></a>

## UAITask_UseGameplayBehaviorSmartObject::MoveToAndUseSmartObjectWithGameplayBehavior

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 44 · prototype

```
UE_API UAITask_UseGameplayBehaviorSmartObject * UAITask_UseGameplayBehaviorSmartObject::MoveToAndUseSmartObjectWithGameplayBehavior(AAIController * Controller,FSmartObjectClaimHandle ClaimHandle,bool bLockAILogic=true,ESmartObjectClaimPriority ClaimPriority=ESmartObjectClaimPriority::Normal)
```

[Разбор связанной реализации](symbols-0619.md#sym-618779)

Комментарий исходника

```
Helper function to create an AITask that reaches and interacts with the SmartObject slot using the GameplayBehavior definition.
@param Controller The controller that will move to the slot location and for which the attached pawn will take part to the GameplayBehavior.
@param ClaimHandle The handle to an already claimed slot.
@param bLockAILogic Indicates if the task adds UAIResource_Logic to the set of Claimed resources 
@return The AITask performing the move to slot location and then executing the GameplayBehavior.
```

<a id="sym-618809"></a>

## UAITask_UseGameplayBehaviorSmartObject::UseGameplayBehaviorSmartObject

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 48 · prototype

```
UE_API UAITask_UseGameplayBehaviorSmartObject * UAITask_UseGameplayBehaviorSmartObject::UseGameplayBehaviorSmartObject(AAIController * Controller,AActor * SmartObjectActor,USmartObjectComponent * SmartObjectComponent,bool bLockAILogic=true)
```

[Разбор связанной реализации](symbols-0619.md#sym-618780)

<a id="sym-618810"></a>

## UAITask_UseGameplayBehaviorSmartObject::SetShouldReachSlotLocation

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 50 · function

```
void UAITask_UseGameplayBehaviorSmartObject::SetShouldReachSlotLocation(const bool bUseMoveTo)
```

Выполняет присваивание bShouldUseMoveTo из bUseMoveTo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в bShouldUseMoveTo значение bUseMoveTo
```

<a id="sym-618811"></a>

## UAITask_UseGameplayBehaviorSmartObject::SetClaimHandle

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 51 · function

```
void UAITask_UseGameplayBehaviorSmartObject::SetClaimHandle(const FSmartObjectClaimHandle & Handle)
```

Выполняет присваивание ClaimedHandle из Handle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в ClaimedHandle значение Handle
```

<a id="sym-618812"></a>

## UAITask_UseGameplayBehaviorSmartObject::Activate

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 54 · prototype

```
UE_API void UAITask_UseGameplayBehaviorSmartObject::Activate()
```

[Разбор связанной реализации](symbols-0619.md#sym-618785)

<a id="sym-618813"></a>

## UAITask_UseGameplayBehaviorSmartObject::TickTask

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 55 · prototype

```
UE_API void UAITask_UseGameplayBehaviorSmartObject::TickTask(float DeltaTime)
```

[Разбор связанной реализации](symbols-0619.md#sym-618784)

<a id="sym-618814"></a>

## UAITask_UseGameplayBehaviorSmartObject::OnGameplayTaskDeactivated

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 56 · prototype

```
UE_API void UAITask_UseGameplayBehaviorSmartObject::OnGameplayTaskDeactivated(UGameplayTask & Task)
```

[Разбор связанной реализации](symbols-0619.md#sym-618787)

<a id="sym-618815"></a>

## UAITask_UseGameplayBehaviorSmartObject::OnDestroy

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 57 · prototype

```
UE_API void UAITask_UseGameplayBehaviorSmartObject::OnDestroy(bool bInOwnerFinished)
```

[Разбор связанной реализации](symbols-0619.md#sym-618788)

<a id="sym-618816"></a>

## UAITask_UseGameplayBehaviorSmartObject::StartInteraction

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 59 · prototype

```
UE_API bool UAITask_UseGameplayBehaviorSmartObject::StartInteraction()
```

[Разбор связанной реализации](symbols-0619.md#sym-618786)

<a id="sym-618817"></a>

## UAITask_UseGameplayBehaviorSmartObject::Abort

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 61 · prototype

```
UE_API void UAITask_UseGameplayBehaviorSmartObject::Abort()
```

[Разбор связанной реализации](symbols-0619.md#sym-618790)

<a id="sym-618818"></a>

## UAITask_UseGameplayBehaviorSmartObject::OnSmartObjectBehaviorFinished

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 63 · prototype

```
UE_API void UAITask_UseGameplayBehaviorSmartObject::OnSmartObjectBehaviorFinished(UGameplayBehavior & Behavior,AActor & Avatar,const bool bInterrupted)
```

[Разбор связанной реализации](symbols-0619.md#sym-618791)

<a id="sym-618819"></a>

## UAITask_UseGameplayBehaviorSmartObject::OnSlotInvalidated

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 65 · prototype

```
UE_API void UAITask_UseGameplayBehaviorSmartObject::OnSlotInvalidated(const FSmartObjectClaimHandle & ClaimHandle,const ESmartObjectSlotState State)
```

[Разбор связанной реализации](symbols-0619.md#sym-618789)

<a id="sym-618820"></a>

## UAITask_UseGameplayBehaviorSmartObject::UseSmartObjectComponent

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 67 · prototype

```
UE_API UAITask_UseGameplayBehaviorSmartObject * UAITask_UseGameplayBehaviorSmartObject::UseSmartObjectComponent(AAIController & Controller,const USmartObjectComponent & SmartObjectComponent,bool bLockAILogic,ESmartObjectClaimPriority ClaimPriority=ESmartObjectClaimPriority::Normal)
```

[Разбор связанной реализации](symbols-0619.md#sym-618781)

<a id="sym-618821"></a>

## UAITask_UseGameplayBehaviorSmartObject::UseClaimedSmartObject

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/AITask_UseGameplayBehaviorSmartObject.h, строка 68 · prototype

```
UE_API UAITask_UseGameplayBehaviorSmartObject * UAITask_UseGameplayBehaviorSmartObject::UseClaimedSmartObject(AAIController & Controller,FSmartObjectClaimHandle ClaimHandle,bool bLockAILogic)
```

[Разбор связанной реализации](symbols-0619.md#sym-618782)

<a id="sym-618822"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::UBTTask_FindAndUseGameplayBehaviorSmartObject

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.h, строка 30 · prototype

```
UE_API UBTTask_FindAndUseGameplayBehaviorSmartObject::UBTTask_FindAndUseGameplayBehaviorSmartObject()
```

[Разбор связанной реализации](symbols-0619.md#sym-618792)

<a id="sym-618823"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::ExecuteTask

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.h, строка 33 · prototype

```
UE_API EBTNodeResult::Type UBTTask_FindAndUseGameplayBehaviorSmartObject::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0619.md#sym-618795)

<a id="sym-618824"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::AbortTask

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.h, строка 34 · prototype

```
UE_API EBTNodeResult::Type UBTTask_FindAndUseGameplayBehaviorSmartObject::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0619.md#sym-618796)

<a id="sym-618825"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::OnTaskFinished

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.h, строка 35 · prototype

```
UE_API void UBTTask_FindAndUseGameplayBehaviorSmartObject::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

[Разбор связанной реализации](symbols-0619.md#sym-618797)

<a id="sym-618826"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::GetInstanceMemorySize

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.h, строка 36 · function

```
uint16 UBTTask_FindAndUseGameplayBehaviorSmartObject::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTUseSOTaskMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает sizeof(FBTUseSOTaskMemory)
```

<a id="sym-618827"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::InitializeMemory

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.h, строка 37 · prototype

```
UE_API void UBTTask_FindAndUseGameplayBehaviorSmartObject::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618793)

<a id="sym-618828"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::CleanupMemory

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.h, строка 38 · prototype

```
UE_API void UBTTask_FindAndUseGameplayBehaviorSmartObject::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618794)

<a id="sym-618829"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::GetStaticDescription

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.h, строка 40 · prototype

```
UE_API FString UBTTask_FindAndUseGameplayBehaviorSmartObject::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-0619.md#sym-618798)

<a id="sym-618830"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::InitializeFromAsset

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.h, строка 42 · prototype

```
UE_API void UBTTask_FindAndUseGameplayBehaviorSmartObject::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-0619.md#sym-618799)

<a id="sym-618831"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::OnQueryFinished

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.h, строка 44 · prototype

```
UE_API void UBTTask_FindAndUseGameplayBehaviorSmartObject::OnQueryFinished(TSharedPtr<FEnvQueryResult> Result)
```

[Разбор связанной реализации](symbols-0619.md#sym-618800)

<a id="sym-618832"></a>

## UBTTask_FindAndUseGameplayBehaviorSmartObject::UseClaimedSmartObject

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/AI/BTTask_FindAndUseGameplayBehaviorSmartObject.h, строка 46 · prototype

```
UE_API void UBTTask_FindAndUseGameplayBehaviorSmartObject::UseClaimedSmartObject(UBehaviorTreeComponent & OwnerComp,FSmartObjectClaimHandle ClaimHandle,FBTUseSOTaskMemory & MyMemory)
```

[Разбор связанной реализации](symbols-0619.md#sym-618801)

<a id="sym-618833"></a>

## UGameplayBehaviorSmartObjectBehaviorDefinition::GetPreloadDependencies

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/GameplayBehaviorSmartObjectBehaviorDefinition.h, строка 27 · prototype

```
UE_API void UGameplayBehaviorSmartObjectBehaviorDefinition::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-0619.md#sym-618802)

Комментарий исходника

```
~ UObject
```

<a id="sym-618834"></a>

## UGameplayBehaviorSmartObjectsBlueprintFunctionLibrary::UseGameplayBehaviorSmartObject

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/GameplayBehaviorSmartObjectsBlueprintFunctionLibrary.h, строка 19 · prototype

```
UE_API bool UGameplayBehaviorSmartObjectsBlueprintFunctionLibrary::UseGameplayBehaviorSmartObject(AActor * Avatar,AActor * SmartObject)
```

[Разбор связанной реализации](symbols-0619.md#sym-618803)

<a id="sym-618835"></a>

## IGameplayBehaviorSmartObjectsModule::Get

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/GameplayBehaviorSmartObjectsModule.h, строка 21 · prototype

```
IGameplayBehaviorSmartObjectsModule & IGameplayBehaviorSmartObjectsModule::Get()
```

[Разбор связанной реализации](symbols-0619.md#sym-618804)

Комментарий исходника

```
Singleton-like access to this module's interface.  This is just for convenience!
Beware of calling this during the shutdown phase, though.  Your module might have been unloaded already.

@return Returns singleton instance, loading the module on demand if needed
```

<a id="sym-618836"></a>

## IGameplayBehaviorSmartObjectsModule::IsAvailable

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/Public/GameplayBehaviorSmartObjectsModule.h, строка 28 · prototype

```
bool IGameplayBehaviorSmartObjectsModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0619.md#sym-618805)

Комментарий исходника

```
Checks to see if this module is loaded and ready.  It is only valid to call Get() if IsAvailable() returns true.

@return True if the module is loaded and ready to use
```

<a id="sym-618837"></a>

## UAITask_UseGameplayInteraction::UseSmartObjectWithGameplayInteraction

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.cpp, строка 17 · function

```
UAITask_UseGameplayInteraction * UAITask_UseGameplayInteraction::UseSmartObjectWithGameplayInteraction(AAIController * Controller,const FSmartObjectClaimHandle ClaimHandle,const bool bLockAILogic)
```

AST · строки 17–45

```
19 Если (Controller == nullptr)
21   Вызывает UE_LOGF(LogSmartObject, Error, "AI Controller required to use smart object.")
22   Возвращает nullptr
25 Если (!ClaimHandle.IsValid())
27   Вызывает UE_VLOG_UELOG(Controller, LogSmartObject, Error, TEXT("Valid claimed handle required to use smart object."))
28   Возвращает nullptr
31 Объявляет — UAITask_UseGameplayInteraction* MyTask = NewAITask<UAITask_UseGameplayInteraction>(*Controller, EAITaskPriority::High);
32 Если (MyTask == nullptr)
34   Возвращает nullptr
37 Вызывает MyTask->SetClaimHandle(ClaimHandle)
39 Если (bLockAILogic)
41   Вызывает MyTask->RequestAILogicLocking()
44 Возвращает MyTask
```

<a id="sym-618838"></a>

## UAITask_UseGameplayInteraction::MoveToAndUseSmartObjectWithGameplayInteraction

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.cpp, строка 47 · function

```
UAITask_UseGameplayInteraction * UAITask_UseGameplayInteraction::MoveToAndUseSmartObjectWithGameplayInteraction(AAIController * Controller,const FSmartObjectClaimHandle ClaimHandle,const bool bLockAILogic)
```

AST · строки 47–56

```
49 Объявляет — UAITask_UseGameplayInteraction* NewTask = UseSmartObjectWithGameplayInteraction(Controller, ClaimHandle, bLockAILogic);
50 Если (NewTask != nullptr)
52   Вызывает NewTask->SetShouldReachSlotLocation(true)
55 Возвращает NewTask
```

<a id="sym-618839"></a>

## UAITask_UseGameplayInteraction::UAITask_UseGameplayInteraction

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.cpp, строка 61 · function

```
UAITask_UseGameplayInteraction::UAITask_UseGameplayInteraction(const FObjectInitializer & ObjectInitializer)
```

AST · строки 61–65

```
62 Инициализирует — : Super(ObjectInitializer)
64 Записывает в bTickingTask значение true
```

<a id="sym-618840"></a>

## UAITask_UseGameplayInteraction::TickTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.cpp, строка 67 · function

```
void UAITask_UseGameplayInteraction::TickTask(const float DeltaTime)
```

AST · строки 67–80

```
69 Вызывает Super::TickTask(DeltaTime)
71 Если (MoveToTask == nullptr)
73   Объявляет — const bool bKeepTicking = GameplayInteractionContext.Tick(DeltaTime);
74   Если (bKeepTicking == false)
76     Записывает в bInteractionCompleted значение true
77     Вызывает EndTask()
```

<a id="sym-618841"></a>

## UAITask_UseGameplayInteraction::Activate

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.cpp, строка 82 · function

```
void UAITask_UseGameplayInteraction::Activate()
```

AST с фрагментами · строки 82–137

```
84 Вызывает Super::Activate()
86 Объявляет — bool bSuccess = false;
87 Операция — ON_SCOPE_EXIT { if (!bSuccess) { EndTask(); } }
95 Если (!ensureMsgf(ClaimedHandle.IsValid(), TEXT("SmartObject handle must be valid at this point.")))
97   Завершает вызов без значения
100 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = USmartObjectSubsystem::GetCurrent(OwnerController->GetWorld());
101 Если (!ensureMsgf(SmartObjectSubsystem != nullptr, TEXT("SmartObjectSubsystem must be accessible at this point.")))
103   Завершает вызов без значения
107 Если (!SmartObjectSubsystem->IsClaimedSmartObjectValid(ClaimedHandle))
109   Вызывает UE_VLOG(OwnerController, LogSmartObject, Log, TEXT("Claim handle: %s refers to an object that is no longer available."), *LexToString(ClaimedHandle))
110   Завершает вызов без значения
114 Вызывает SmartObjectSubsystem->RegisterSlotInvalidationCallback(ClaimedHandle, FOnSlotInvalidated::CreateUObject(this, &UAITask_UseGameplayInteraction::OnSlotInvalidated))
116 Если (bShouldUseMoveTo)
118   Объявляет — const TOptional<FVector> GoalLocation = SmartObjectSubsystem->GetSlotLocation(ClaimedHandle);
119   Если (!ensureMsgf(GoalLocation.IsSet(), TEXT("Unable to extract a valid slot location.")))
121     Завершает вызов без значения
124   Объявляет — FAIMoveRequest MoveReq(GoalLocation.GetValue());
125   Вызывает MoveReq.SetUsePathfinding(true)
126   Вызывает MoveReq.SetAllowPartialPath(false)
128   Записывает в MoveToTask значение NewAITask<UAITask_MoveTo>(*OwnerController, *this, EAITaskPriority::High, TEXT("SmartObject"))
129   Вызывает MoveToTask->SetUp(OwnerController, MoveReq)
130   Вызывает MoveToTask->ReadyForActivation()
131   Записывает в bSuccess значение true
133 Иначе
135   Записывает в bSuccess значение StartInteraction()
```

<a id="sym-618842"></a>

## UAITask_UseGameplayInteraction::StartInteraction

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.cpp, строка 139 · function

```
bool UAITask_UseGameplayInteraction::StartInteraction()
```

AST · строки 139–164

```
141 Вызывает check(OwnerController)
142 Объявляет — const UWorld* World = OwnerController->GetWorld();
143 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = USmartObjectSubsystem::GetCurrent(World);
144 Если (!ensure(SmartObjectSubsystem))
146   Возвращает false
149 Объявляет — const UGameplayInteractionSmartObjectBehaviorDefinition* SmartObjectGameplayBehaviorDefinition = SmartObjectSubsystem->MarkSlotAsOccupied<UGameplayInteractionSmartObjectBehaviorDefinition>(ClaimedHandle);
150 Если (SmartObjectGameplayBehaviorDefinition == nullptr)
152   Вызывает UE_VLOG_UELOG(OwnerController, LogGameplayInteractions, Error, TEXT("SmartObject was claimed for a different type of behavior definition. Expecting: %s."), *UGameplayInteractionSmartObjectBehaviorDefinition::StaticClass()->GetName())
155   Возвращает false
158 Объявляет — const USmartObjectComponent* SmartObjectComponent = SmartObjectSubsystem->GetSmartObjectComponent(ClaimedHandle);
159 Вызывает GameplayInteractionContext.SetContextActor(OwnerController->GetPawn() ? Cast<AActor>(OwnerController->GetPawn()) : OwnerController)
160 Вызывает GameplayInteractionContext.SetSmartObjectActor(SmartObjectComponent ? SmartObjectComponent->GetOwner() : nullptr)
161 Вызывает GameplayInteractionContext.SetClaimedHandle(ClaimedHandle)
163 Возвращает GameplayInteractionContext.Activate(*SmartObjectGameplayBehaviorDefinition)
```

<a id="sym-618843"></a>

## UAITask_UseGameplayInteraction::OnGameplayTaskDeactivated

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.cpp, строка 166 · function

```
void UAITask_UseGameplayInteraction::OnGameplayTaskDeactivated(UGameplayTask & Task)
```

AST · строки 166–189

```
168 Если (MoveToTask == &Task)
170   Если (MoveToTask->IsFinished())
172     Если (MoveToTask->WasMoveSuccessful())
174       Записывает в MoveToTask значение nullptr
175       Если (StartInteraction() == false)
177         Вызывает EndTask()
180     Иначе
182       Вызывает OnMoveToFailed.Broadcast()
183       Вызывает EndTask()
188 Вызывает Super::OnGameplayTaskDeactivated(Task)
```

<a id="sym-618844"></a>

## UAITask_UseGameplayInteraction::OnDestroy

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.cpp, строка 191 · function

```
void UAITask_UseGameplayInteraction::OnDestroy(const bool bInOwnerFinished)
```

AST · строки 191–221

```
193 Вызывает GameplayInteractionContext.Deactivate()
195 Если (ClaimedHandle.IsValid())
197   Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = USmartObjectSubsystem::GetCurrent(OwnerController->GetWorld());
198   Вызывает check(SmartObjectSubsystem)
199   Вызывает SmartObjectSubsystem->MarkSlotAsFree(ClaimedHandle)
200   Вызывает SmartObjectSubsystem->UnregisterSlotInvalidationCallback(ClaimedHandle)
201   Вызывает ClaimedHandle.Invalidate()
204 Если (TaskState != EGameplayTaskState::Finished)
206   Если (AbortContext.Reason == EGameplayInteractionAbortReason::Unset && GameplayInteractionContext.GetLastRunStatus() == EStateTreeRunStatus::Succeeded && bInteractionCompleted)
210     Вызывает OnSucceeded.Broadcast()
212   Иначе
214     Вызывает OnFailed.Broadcast()
218 Вызывает OnFinished.Broadcast()
220 Вызывает Super::OnDestroy(bInOwnerFinished)
```

<a id="sym-618845"></a>

## UAITask_UseGameplayInteraction::OnSlotInvalidated

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.cpp, строка 223 · function

```
void UAITask_UseGameplayInteraction::OnSlotInvalidated(const FSmartObjectClaimHandle & ClaimHandle,ESmartObjectSlotState State)
```

Передаёт управление Abort с аргументами EGameplayInteractionAbortReason::InternalAbort. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает Abort(EGameplayInteractionAbortReason::InternalAbort)
```

<a id="sym-618846"></a>

## UAITask_UseGameplayInteraction::Abort

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.cpp, строка 228 · function

```
void UAITask_UseGameplayInteraction::Abort(const EGameplayInteractionAbortReason Reason)
```

AST · строки 228–246

```
230 Записывает в AbortContext.Reason значение Reason
232 Если (MoveToTask != nullptr)
236   Объявляет — UAITask_MoveTo* Task = MoveToTask;
237   Записывает в MoveToTask значение nullptr
238   Вызывает Task->ExternalCancel()
240 Иначе
240   Если (!bInteractionCompleted)
242     Вызывает GameplayInteractionContext.SetAbortContext(AbortContext)
245 Вызывает EndTask()
```

<a id="sym-618847"></a>

## UAITask_UseGameplayInteraction::RequestAbort

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.cpp, строка 248 · function

```
void UAITask_UseGameplayInteraction::RequestAbort()
```

Передаёт управление Abort с аргументами EGameplayInteractionAbortReason::ExternalAbort. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает Abort(EGameplayInteractionAbortReason::ExternalAbort)
```

<a id="sym-618848"></a>

## UAITask_UseGameplayInteraction::UAITask_UseGameplayInteraction

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.h, строка 22 · prototype

```
UE_API UAITask_UseGameplayInteraction::UAITask_UseGameplayInteraction(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0619.md#sym-618839)

<a id="sym-618849"></a>

## UAITask_UseGameplayInteraction::UseSmartObjectWithGameplayInteraction

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.h, строка 33 · prototype

```
UE_API UAITask_UseGameplayInteraction * UAITask_UseGameplayInteraction::UseSmartObjectWithGameplayInteraction(AAIController * Controller,FSmartObjectClaimHandle ClaimHandle,bool bLockAILogic=true)
```

[Разбор связанной реализации](symbols-0619.md#sym-618837)

Комментарий исходника

```
Helper function to create an AITask that interacts with the SmartObject slot using the GameplayInteraction definition.
This version will start the interaction on spot so the actor needs to be at the desired position. 
@param Controller The controller that (or its attached pawn if available) will take part to the interaction.
@param ClaimHandle The handle to an already claimed slot.
@param bLockAILogic Indicates if the task adds UAIResource_Logic to the set of Claimed resources 
@return The AITask executing the GameplayInteraction.
```

<a id="sym-618850"></a>

## UAITask_UseGameplayInteraction::MoveToAndUseSmartObjectWithGameplayInteraction

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.h, строка 43 · prototype

```
UE_API UAITask_UseGameplayInteraction * UAITask_UseGameplayInteraction::MoveToAndUseSmartObjectWithGameplayInteraction(AAIController * Controller,FSmartObjectClaimHandle ClaimHandle,bool bLockAILogic=true)
```

[Разбор связанной реализации](symbols-0619.md#sym-618838)

Комментарий исходника

```
Helper function to create an AITask that reaches and interacts with the SmartObject slot using the GameplayInteraction definition
@param Controller The controller that will move to the slot location and that will (or its attached pawn if available) take part to the interaction.
@param ClaimHandle The handle to an already claimed slot.
@param bLockAILogic Indicates if the task adds UAIResource_Logic to the set of Claimed resources 
@return The AITask executing the move and the interaction.
```

<a id="sym-618851"></a>

## UAITask_UseGameplayInteraction::RequestAbort

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.h, строка 46 · prototype

```
UE_API void UAITask_UseGameplayInteraction::RequestAbort()
```

[Разбор связанной реализации](symbols-0619.md#sym-618847)

<a id="sym-618852"></a>

## UAITask_UseGameplayInteraction::SetShouldReachSlotLocation

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.h, строка 48 · function

```
void UAITask_UseGameplayInteraction::SetShouldReachSlotLocation(const bool bUseMoveTo)
```

Выполняет присваивание bShouldUseMoveTo из bUseMoveTo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в bShouldUseMoveTo значение bUseMoveTo
```

<a id="sym-618853"></a>

## UAITask_UseGameplayInteraction::SetClaimHandle

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.h, строка 49 · function

```
void UAITask_UseGameplayInteraction::SetClaimHandle(const FSmartObjectClaimHandle & Handle)
```

Выполняет присваивание ClaimedHandle из Handle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в ClaimedHandle значение Handle
```

<a id="sym-618854"></a>

## UAITask_UseGameplayInteraction::Activate

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.h, строка 52 · prototype

```
UE_API void UAITask_UseGameplayInteraction::Activate()
```

[Разбор связанной реализации](symbols-0619.md#sym-618841)

<a id="sym-618855"></a>

## UAITask_UseGameplayInteraction::TickTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.h, строка 53 · prototype

```
UE_API void UAITask_UseGameplayInteraction::TickTask(float DeltaTime)
```

[Разбор связанной реализации](symbols-0619.md#sym-618840)

<a id="sym-618856"></a>

## UAITask_UseGameplayInteraction::OnGameplayTaskDeactivated

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.h, строка 54 · prototype

```
UE_API void UAITask_UseGameplayInteraction::OnGameplayTaskDeactivated(UGameplayTask & Task)
```

[Разбор связанной реализации](symbols-0619.md#sym-618843)

<a id="sym-618857"></a>

## UAITask_UseGameplayInteraction::OnDestroy

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.h, строка 55 · prototype

```
UE_API void UAITask_UseGameplayInteraction::OnDestroy(bool bInOwnerFinished)
```

[Разбор связанной реализации](symbols-0619.md#sym-618844)

<a id="sym-618858"></a>

## UAITask_UseGameplayInteraction::StartInteraction

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.h, строка 57 · prototype

```
UE_API bool UAITask_UseGameplayInteraction::StartInteraction()
```

[Разбор связанной реализации](symbols-0619.md#sym-618842)

<a id="sym-618859"></a>

## UAITask_UseGameplayInteraction::OnSlotInvalidated

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.h, строка 58 · prototype

```
UE_API void UAITask_UseGameplayInteraction::OnSlotInvalidated(const FSmartObjectClaimHandle & ClaimHandle,const ESmartObjectSlotState State)
```

[Разбор связанной реализации](symbols-0619.md#sym-618845)

<a id="sym-618860"></a>

## UAITask_UseGameplayInteraction::Abort

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/AI/AITask_UseGameplayInteraction.h, строка 59 · prototype

```
UE_API void UAITask_UseGameplayInteraction::Abort(EGameplayInteractionAbortReason Reason)
```

[Разбор связанной реализации](symbols-0619.md#sym-618846)

<a id="sym-618861"></a>

## FGameplayInteractionContext::Activate

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionContext.cpp, строка 13 · function

```
bool FGameplayInteractionContext::Activate(const UGameplayInteractionSmartObjectBehaviorDefinition & InDefinition)
```

AST · строки 13–99

```
15 Объявляет — const FStateTreeReference& StateTreeReference = InDefinition.StateTreeReference;
16 Объявляет — const UStateTree* StateTree = StateTreeReference.GetStateTree();
18 Если (Definition)
20   Если (const UStateTree* PrevTree = Definition->GetStateTree())
22     Объявляет — FStateTreeReadOnlyExecutionContext PrevStateTreeContext(ContextActor, PrevTree, StateTreeInstanceData);
23     Если (PrevStateTreeContext.GetStateTreeRunStatus() == EStateTreeRunStatus::Running && PrevTree != StateTree)
25       Вызывает UE_LOGF(LogGameplayInteractions, Error, "Trying to activate interaction with different root State Tree while the previous tree is still running!")
26       Возвращает false
31 Записывает в Definition значение &InDefinition
33 Если (!IsValid())
35   Вызывает UE_LOGF(LogGameplayInteractions, Error, "Failed to activate interaction. Context is not properly setup.")
36   Возвращает false
39 Если (StateTree == nullptr)
41   Вызывает UE_VLOG_UELOG(ContextActor, LogGameplayInteractions, Error, TEXT("Failed to activate interaction for %s. Definition %s doesn't point to a valid StateTree asset."), *GetNameSafe(ContextActor), *Definition.GetFullName())
45   Возвращает false
48 Если (CurrentlyRunningExecContext)
50   Вызывает UE_LOGF(LogGameplayInteractions, Error, "Reentrant call to %s is not allowed!", __FUNCTION__)
51   Возвращает false
54 Объявляет — FStateTreeExecutionContext StateTreeContext(*ContextActor, *StateTree, StateTreeInstanceData);
55 Объявляет — TGuardValue<FStateTreeExecutionContext*> ReentrantExecContextGuard(CurrentlyRunningExecContext, &StateTreeContext);
57 Если (!StateTreeContext.IsValid())
59   Вызывает UE_VLOG_UELOG(ContextActor, LogGameplayInteractions, Error, TEXT("Failed to activate interaction for %s. Unable to initialize StateTree execution context for StateTree asset: %s."), *GetNameSafe(ContextActor), *StateTree->GetFullName())
63   Возвращает false
66 Если (!ValidateSchema(StateTreeContext))
68   Возвращает false
71 Если (!SetContextRequirements(StateTreeContext))
73   Вызывает UE_VLOG_UELOG(ContextActor, LogGameplayInteractions, Error, TEXT("Failed to activate interaction for %s. Unable to provide all external data views for StateTree asset: %s."), *GetNameSafe(ContextActor), *StateTree->GetFullName())
77   Возвращает false
81 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = USmartObjectSubsystem::GetCurrent(ContextActor->GetWorld());
82 Вызывает check(SmartObjectSubsystem)
83 Вызывает SmartObjectSubsystem->MutateSlotData(ClaimedHandle.SlotHandle, [this, SmartObjectSubsystem](const FSmartObjectSlotView& SlotView) { if (FGameplayInteractionSlotUserData* UserData = SlotView.GetMutableStateDataPtr<FGameplayInteractionSlotUserData>()) { UserData->UserActor = ContextActor; } else { SmartObjectSubsystem->AddSlotData(ClaimedHandle, FConstStructView::Make(FGameplayInteractionSlotUserData(ContextActor))); } })
96 Вызывает StateTreeContext.Start(StateTreeReference.GetGlobalParameters())
98 Возвращает true
```

<a id="sym-618862"></a>

## FGameplayInteractionContext::Activate::__anon89f078030102

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionContext.cpp, строка 84 · function

```
FGameplayInteractionContext::Activate::__anon89f078030102(const FSmartObjectSlotView& SlotView)
```

Лямбда AST · строки 84–93

```
83 Захват лямбды — [this, SmartObjectSubsystem]
85 Если (FGameplayInteractionSlotUserData* UserData = SlotView.GetMutableStateDataPtr<FGameplayInteractionSlotUserData>())
87   Записывает в UserData->UserActor значение ContextActor
89 Иначе
91   Вызывает SmartObjectSubsystem->AddSlotData(ClaimedHandle, FConstStructView::Make(FGameplayInteractionSlotUserData(ContextActor)))
```

<a id="sym-618863"></a>

## FGameplayInteractionContext::Tick

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionContext.cpp, строка 101 · function

```
bool FGameplayInteractionContext::Tick(const float DeltaTime)
```

AST · строки 101–133

```
103 Если (Definition == nullptr || !IsValid())
105   Возвращает false
108 Объявляет — const FStateTreeReference& StateTreeReference = Definition->StateTreeReference;
109 Объявляет — const UStateTree* StateTree = StateTreeReference.GetStateTree();
110 Если (StateTree == nullptr)
112   Возвращает false
115 Если (CurrentlyRunningExecContext)
117   Вызывает UE_LOGF(LogGameplayInteractions, Error, "Reentrant call to %s is not allowed!", __FUNCTION__)
118   Возвращает false
121 Объявляет — FStateTreeExecutionContext StateTreeContext(*ContextActor, *StateTree, StateTreeInstanceData);
122 Объявляет — TGuardValue<FStateTreeExecutionContext*> ReentrantExecContextGuard(CurrentlyRunningExecContext, &StateTreeContext);
124 Объявляет — EStateTreeRunStatus RunStatus = EStateTreeRunStatus::Unset;
125 Если (SetContextRequirements(StateTreeContext))
127   Записывает в RunStatus значение StateTreeContext.Tick(DeltaTime)
130 Записывает в LastRunStatus значение RunStatus
132 Возвращает RunStatus == EStateTreeRunStatus::Running
```

<a id="sym-618864"></a>

## FGameplayInteractionContext::Deactivate

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionContext.cpp, строка 135 · function

```
void FGameplayInteractionContext::Deactivate()
```

AST · строки 135–183

```
137 Объявляет — auto StopTree = [this](FStateTreeExecutionContext& Context) { Context.Stop(); };
142 Если (Definition == nullptr || ContextActor == nullptr)
144   Завершает вызов без значения
147 Объявляет — const FStateTreeReference& StateTreeReference = Definition->StateTreeReference;
148 Объявляет — const UStateTree* StateTree = StateTreeReference.GetStateTree();
149 Если (StateTree == nullptr)
151   Вызывает UE_VLOG_UELOG(ContextActor, LogGameplayInteractions, Error, TEXT("Failed to deactivate interaction for %s. Definition %s doesn't point to a valid StateTree asset."), *GetNameSafe(ContextActor), *Definition.GetFullName())
156   Завершает вызов без значения
159 Если (CurrentlyRunningExecContext)
162   Вызывает StopTree(*CurrentlyRunningExecContext)
164 Иначе
166   Объявляет — FStateTreeExecutionContext StateTreeContext(ContextActor, StateTree, StateTreeInstanceData);
167   Если (SetContextRequirements(StateTreeContext))
169     Вызывает StopTree(StateTreeContext)
174 Объявляет — const USmartObjectSubsystem* SmartObjectSubsystem = USmartObjectSubsystem::GetCurrent(ContextActor->GetWorld());
175 Вызывает check(SmartObjectSubsystem)
176 Вызывает SmartObjectSubsystem->MutateSlotData(ClaimedHandle.SlotHandle, [](const FSmartObjectSlotView& SlotView) { if (FGameplayInteractionSlotUserData* UserData = SlotView.GetMutableStateDataPtr<FGameplayInteractionSlotUserData>()) { UserData->UserActor = nullptr; } })
```

<a id="sym-618865"></a>

## FGameplayInteractionContext::Deactivate::__anon89f078030202

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionContext.cpp, строка 138 · function

```
FGameplayInteractionContext::Deactivate::__anon89f078030202(FStateTreeExecutionContext& Context)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [this]
139 Вызывает Context.Stop()
```

<a id="sym-618866"></a>

## FGameplayInteractionContext::Deactivate::__anon89f078030302

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionContext.cpp, строка 177 · function

```
FGameplayInteractionContext::Deactivate::__anon89f078030302(const FSmartObjectSlotView& SlotView)
```

Лямбда AST · строки 177–182

```
176 Захват лямбды — []
178 Если (FGameplayInteractionSlotUserData* UserData = SlotView.GetMutableStateDataPtr<FGameplayInteractionSlotUserData>())
180   Записывает в UserData->UserActor значение nullptr
```

<a id="sym-618867"></a>

## FGameplayInteractionContext::SendEvent

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionContext.cpp, строка 185 · function

```
void FGameplayInteractionContext::SendEvent(const FGameplayTag Tag,const FConstStructView Payload,const FName Origin)
```

AST · строки 185–200

```
187 Если (Definition == nullptr || !IsValid())
189   Завершает вызов без значения
192 Объявляет — const FStateTreeReference& StateTreeReference = Definition->StateTreeReference;
193 Объявляет — const UStateTree* StateTree = StateTreeReference.GetStateTree();
194 Если (!StateTree)
196   Завершает вызов без значения
198 Объявляет — FStateTreeMinimalExecutionContext StateTreeContext(ContextActor, StateTree, StateTreeInstanceData);
199 Вызывает StateTreeContext.SendEvent(Tag, Payload, Origin)
```

<a id="sym-618868"></a>

## FGameplayInteractionContext::ValidateSchema

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionContext.cpp, строка 202 · function

```
bool FGameplayInteractionContext::ValidateSchema(const FStateTreeExecutionContext & StateTreeContext) const
```

AST · строки 202–240

```
205 Объявляет — const UGameplayInteractionStateTreeSchema* Schema = Cast<UGameplayInteractionStateTreeSchema>(StateTreeContext.GetStateTree()->GetSchema());
206 Если (Schema == nullptr)
208   Вызывает UE_VLOG_UELOG(ContextActor, LogGameplayInteractions, Error, TEXT("Failed to activate interaction for %s. Expecting %s schema for StateTree asset: %s."), *GetNameSafe(ContextActor), *GetNameSafe(UGameplayInteractionStateTreeSchema::StaticClass()), *GetFullNameSafe(StateTreeContext.GetStateTree()))
214   Возвращает false
216 Если (!ContextActor || !ContextActor->IsA(Schema->GetContextActorClass()))
218   Вызывает UE_VLOG_UELOG(ContextActor, LogGameplayInteractions, Error, TEXT("Failed to activate interaction for %s. Expecting Actor to be of type %s (found %s) for StateTree asset: %s."), *GetNameSafe(ContextActor), *GetNameSafe(Schema->GetContextActorClass()), *GetNameSafe(ContextActor ? ContextActor->GetClass() : nullptr), *GetFullNameSafe(StateTreeContext.GetStateTree()))
225   Возвращает false
227 Если (!SmartObjectActor || !SmartObjectActor->IsA(Schema->GetSmartObjectActorClass()))
229   Вызывает UE_VLOG_UELOG(ContextActor, LogGameplayInteractions, Error, TEXT("Failed to activate interaction for %s. SmartObject Actor to be of type %s (found %s) for StateTree asset: %s."), *GetNameSafe(ContextActor), *GetNameSafe(Schema->GetSmartObjectActorClass()), *GetNameSafe(SmartObjectActor ? SmartObjectActor->GetClass() : nullptr), *GetFullNameSafe(StateTreeContext.GetStateTree()))
236   Возвращает false
239 Возвращает true
```

<a id="sym-618869"></a>

## FGameplayInteractionContext::SetContextRequirements

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionContext.cpp, строка 242 · function

```
bool FGameplayInteractionContext::SetContextRequirements(FStateTreeExecutionContext & StateTreeContext)
```

AST · строки 242–290

```
244 Если (!StateTreeContext.IsValid())
246   Возвращает false
249 Если (!::IsValid(Definition))
251   Возвращает false
254 Вызывает StateTreeContext.SetContextDataByName(UE::GameplayInteraction::Names::ContextActor, FStateTreeDataView(ContextActor))
255 Вызывает StateTreeContext.SetContextDataByName(UE::GameplayInteraction::Names::SmartObjectActor, FStateTreeDataView(SmartObjectActor))
256 Вызывает StateTreeContext.SetContextDataByName(UE::GameplayInteraction::Names::SmartObjectClaimedHandle, FStateTreeDataView(FStructView::Make(ClaimedHandle)))
257 Вызывает StateTreeContext.SetContextDataByName(UE::GameplayInteraction::Names::SlotEntranceHandle, FStateTreeDataView(FStructView::Make(SlotEntranceHandle)))
258 Вызывает StateTreeContext.SetContextDataByName(UE::GameplayInteraction::Names::AbortContext, FStateTreeDataView(FStructView::Make(AbortContext)))
260 Вызывает checkf(ContextActor != nullptr, TEXT("Should never reach this point with an invalid ContextActor since it is required to get a valid StateTreeContext."))
261 Объявляет — const UWorld* World = ContextActor->GetWorld();
263 Вызывает StateTreeContext.SetCollectExternalDataCallback(FOnCollectStateTreeExternalData::CreateLambda( [World, ContextActor = ContextActor] (const FStateTreeExecutionContext& Context, const UStateTree* StateTree, TArrayView<const FStateTreeExternalDataDesc> ExternalDescs, TArrayView<FStateTreeDataView> OutDataViews) { check(ExternalDescs.Num() == OutDataViews.Num()); for (int32 Index = 0; Index < ExternalDescs.Num(); Index++) { const FStateTreeExternalDataDesc& Desc = ExternalDescs[Index]; if (Desc.Struct != nullptr) { if (World != nullptr && Desc.Struct->IsChildOf(UWorldSubsystem::StaticClass())) { UWorldSubsystem* Subsystem = World->GetSubsystemBase(Cast<UClass>(const_cast<UStruct*>(ToRawPtr(Desc.Struct)))); OutDataViews[Index] = FStateTreeDataView(Subsystem); } else if (Desc.Struct->IsChildOf(AActor::StaticClass())) { OutDataViews[Index] = FStateTreeDataView(ContextActor); } } } return true; }) )
289 Возвращает StateTreeContext.AreContextDataViewsValid()
```

<a id="sym-618870"></a>

## FGameplayInteractionContext::SetContextRequirements::__anon89f078030402

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionContext.cpp, строка 266 · function

```
FGameplayInteractionContext::SetContextRequirements::__anon89f078030402(const FStateTreeExecutionContext& Context, const UStateTree* StateTree, TArrayView<const FStateTreeExternalDataDesc> ExternalDescs, TArrayView<FStateTreeDataView> OutDataViews)
```

Лямбда AST · строки 266–286

```
264 Захват лямбды — [World, ContextActor = ContextActor]
267 Вызывает check(ExternalDescs.Num() == OutDataViews.Num())
268 Цикл — for (int32 Index = 0; Index < ExternalDescs.Num(); Index++)
270   Объявляет — const FStateTreeExternalDataDesc& Desc = ExternalDescs[Index];
271   Если (Desc.Struct != nullptr)
273     Если (World != nullptr && Desc.Struct->IsChildOf(UWorldSubsystem::StaticClass()))
275       Объявляет — UWorldSubsystem* Subsystem = World->GetSubsystemBase(Cast<UClass>(const_cast<UStruct*>(ToRawPtr(Desc.Struct))));
276       Записывает в OutDataViews[Index] значение FStateTreeDataView(Subsystem)
278     Иначе
278       Если (Desc.Struct->IsChildOf(AActor::StaticClass()))
280         Записывает в OutDataViews[Index] значение FStateTreeDataView(ContextActor)
285 Возвращает true
```

<a id="sym-618871"></a>

## UGameplayInteractionSmartObjectBehaviorDefinition::GetPreloadDependencies

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionSmartObjectBehaviorDefinition.cpp, строка 9 · function

```
void UGameplayInteractionSmartObjectBehaviorDefinition::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 9–17

```
11 Вызывает Super::GetPreloadDependencies(OutDeps)
13 Если (UStateTree* StateTree = StateTreeReference.GetMutableStateTree())
15   Вызывает OutDeps.Add(StateTree)
```

<a id="sym-618872"></a>

## UGameplayInteractionStateTreeSchema::UGameplayInteractionStateTreeSchema

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionStateTreeSchema.cpp, строка 15 · function

```
UGameplayInteractionStateTreeSchema::UGameplayInteractionStateTreeSchema()
```

AST · строки 15–26

```
16 Инициализирует — : ContextActorClass(AActor::StaticClass()) , SmartObjectActorClass(AActor::StaticClass()) , ContextDataDescs({ { UE::GameplayInteraction::Names::ContextActor, AActor::StaticClass(), FGuid(0xDFB93B9E, 0xEDBE4906, 0x851C66B2, 0x7585FA21) }, { UE::GameplayInteraction::Names::SmartObjectActor, AActor::StaticClass(), FGuid(0x870E433F, 0x99314B95, 0x982B78B0, 0x1B63BBD1) }, { UE::GameplayInteraction::Names::SmartObjectClaimedHandle, FSmartObjectClaimHandle::StaticStruct(), FGuid(0x13BAB427, 0x26DB4A4A, 0xBD5F937E, 0xDB39F841) }, { UE::GameplayInteraction::Names::SlotEntranceHandle, FSmartObjectSlotEntranceHandle::StaticStruct(), FGuid(0x283CBA09, 0x95CD42CF, 0xA11F510E, 0x17CB3530) }, { UE::GameplayInteraction::Names::AbortContext, FGameplayInteractionAbortContext::StaticStruct(), FGuid(0xEED35411, 0x85E844A0, 0x95BE6DB5, 0xB63F51BC) }, })
25 Пустое тело функции.
```

<a id="sym-618873"></a>

## UGameplayInteractionStateTreeSchema::IsStructAllowed

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionStateTreeSchema.cpp, строка 28 · function

```
bool UGameplayInteractionStateTreeSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

AST · строки 28–38

```
30 Возвращает InScriptStruct->IsChildOf(FStateTreeConditionCommonBase::StaticStruct()) || InScriptStruct->IsChildOf(FGameplayInteractionStateTreeCondition::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreeEvaluatorCommonBase::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreeTaskCommonBase::StaticStruct()) || InScriptStruct->IsChildOf(FGameplayInteractionStateTreeTask::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreeAITaskBase::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreeAIConditionBase::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreeConsiderationCommonBase::StaticStruct())
```

<a id="sym-618874"></a>

## UGameplayInteractionStateTreeSchema::IsClassAllowed

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionStateTreeSchema.cpp, строка 40 · function

```
bool UGameplayInteractionStateTreeSchema::IsClassAllowed(const UClass * InClass) const
```

Возвращает результат IsChildOfBlueprintBase с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает IsChildOfBlueprintBase(InClass)
```

<a id="sym-618875"></a>

## UGameplayInteractionStateTreeSchema::IsExternalItemAllowed

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionStateTreeSchema.cpp, строка 45 · function

```
bool UGameplayInteractionStateTreeSchema::IsExternalItemAllowed(const UStruct & InStruct) const
```

AST · строки 45–50

```
47 Возвращает InStruct.IsChildOf(AActor::StaticClass()) || InStruct.IsChildOf(UActorComponent::StaticClass()) || InStruct.IsChildOf(UWorldSubsystem::StaticClass())
```

<a id="sym-618876"></a>

## UGameplayInteractionStateTreeSchema::PostLoad

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionStateTreeSchema.cpp, строка 52 · function

```
void UGameplayInteractionStateTreeSchema::PostLoad()
```

AST · строки 52–57

```
54 Вызывает Super::PostLoad()
55 Записывает в ContextDataDescs[0].Struct значение ContextActorClass.Get()
56 Записывает в ContextDataDescs[1].Struct значение SmartObjectActorClass.Get()
```

<a id="sym-618877"></a>

## UGameplayInteractionStateTreeSchema::PostEditChangeChainProperty

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionStateTreeSchema.cpp, строка 60 · function

```
void UGameplayInteractionStateTreeSchema::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 60–79

```
62 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
64 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
66 Если (Property)
68   Если (Property->GetOwnerClass() == UGameplayInteractionStateTreeSchema::StaticClass() && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UGameplayInteractionStateTreeSchema, ContextActorClass))
71     Записывает в ContextDataDescs[0].Struct значение ContextActorClass.Get()
73   Если (Property->GetOwnerClass() == UGameplayInteractionStateTreeSchema::StaticClass() && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UGameplayInteractionStateTreeSchema, SmartObjectActorClass))
76     Записывает в ContextDataDescs[1].Struct значение SmartObjectActorClass.Get()
```

<a id="sym-618878"></a>

## IGameplayInteractionsModule::Get

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionsModule.cpp, строка 10 · function

```
IGameplayInteractionsModule & IGameplayInteractionsModule::Get()
```

Границы Ctags · строки 10–13

```
12 Возвращает FModuleManager::LoadModuleChecked<IGameplayInteractionsModule>("GameplayInteractionsModule")
```

<a id="sym-618879"></a>

## IGameplayInteractionsModule::IsAvailable

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionsModule.cpp, строка 15 · function

```
bool IGameplayInteractionsModule::IsAvailable()
```

AST · строки 15–18

```
17 Возвращает FModuleManager::Get().IsModuleLoaded("GameplayInteractionsModule")
```

<a id="sym-618880"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionsTypes.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogGameplayInteractions)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-618881"></a>

## UE::GameplayInteraction::Debug::VLogPath

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionsTypes.cpp, строка 23 · function

```
void UE::GameplayInteraction::Debug::VLogPath(const UObject * LogOwner,const FNavigationPath & Path)
```

AST · строки 23–44

```
25 Ветка препроцессора — #if ENABLE_VISUAL_LOG
26   Если (LogOwner == nullptr)
28     Завершает вызов без значения
32   Объявляет — const TArray<FNavPathPoint>& PathPoints = Path.GetPathPoints();
33   Цикл — for (int32 PointIndex = 0; PointIndex < PathPoints.Num(); PointIndex++)
35     Объявляет — const FNavPathPoint& PathPoint = PathPoints[PointIndex];
37     Если ((PointIndex + 1) < PathPoints.Num())
39       Объявляет — const FNavPathPoint& NextPathPoint = PathPoints[PointIndex + 1];
40       Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogGameplayInteractions, Log, PathPoint.Location, NextPathPoint.Location, FColor(64,64,64), 2, TEXT_EMPTY)
```

<a id="sym-618882"></a>

## UE::GameplayInteraction::Debug::VLogCorridor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/GameplayInteractionsTypes.cpp, строка 46 · function

```
void UE::GameplayInteraction::Debug::VLogCorridor(const UObject * LogOwner,const FNavCorridor & Corridor)
```

AST · строки 46–72

```
48 Ветка препроцессора — #if ENABLE_VISUAL_LOG
49   Если (LogOwner == nullptr)
51     Завершает вызов без значения
54   Объявляет — const FVector Offset(0,0,10);
56   Цикл — for (int32 PortalIndex = 0; PortalIndex < Corridor.Portals.Num(); PortalIndex++)
58     Объявляет — const FNavCorridorPortal& Portal = Corridor.Portals[PortalIndex];
60     Вызывает UE_VLOG_SEGMENT(LogOwner, LogGameplayInteractions, Log, Offset + Portal.Left, Offset + Portal.Right, Portal.bIsPathCorner ? FColor::Red : FColor::Orange, TEXT_EMPTY)
62     Если ((PortalIndex + 1) < Corridor.Portals.Num())
64       Объявляет — const FNavCorridorPortal& NextPortal = Corridor.Portals[PortalIndex+1];
66       Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogGameplayInteractions, Log, Offset + Portal.Left, Offset + NextPortal.Left, FColor::Orange, 2, TEXT_EMPTY)
67       Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogGameplayInteractions, Log, Offset + Portal.Right, Offset + NextPortal.Right, FColor::Orange, 2, TEXT_EMPTY)
68       Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogGameplayInteractions, Log, Offset + Portal.Location, Offset + NextPortal.Location, FColor(255,128,128), 2, TEXT_EMPTY)
```

<a id="sym-618883"></a>

## UE::GameplayInteraction::GetSlotTags

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.cpp, строка 20 · function

```
const FGameplayTagContainer * UE::GameplayInteraction::GetSlotTags(const USmartObjectSubsystem & SmartObjectSubsystem,const FSmartObjectSlotHandle Slot,const EGameplayInteractionMatchSlotTagSource Source)
```

AST · строки 20–38

```
22 Объявляет — const FGameplayTagContainer* TagContainer = nullptr;
24 Вызывает SmartObjectSubsystem.ReadSlotData(Slot, [Source, &TagContainer](FConstSmartObjectSlotView SlotView) { if (Source == EGameplayInteractionMatchSlotTagSource::RuntimeTags) { TagContainer = &SlotView.GetTags(); } else if (Source == EGameplayInteractionMatchSlotTagSource::ActivityTags) { const FSmartObjectSlotDefinition& SlotDefinition = SlotView.GetDefinition(); TagContainer = &SlotDefinition.ActivityTags; } })
37 Возвращает TagContainer
```

<a id="sym-618884"></a>

## UE::GameplayInteraction::GetSlotTags::__anon590307580102

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.cpp, строка 25 · function

```
UE::GameplayInteraction::GetSlotTags::__anon590307580102(FConstSmartObjectSlotView SlotView)
```

Лямбда AST · строки 25–35

```
24 Захват лямбды — [Source, &TagContainer]
26 Если (Source == EGameplayInteractionMatchSlotTagSource::RuntimeTags)
28   Записывает в TagContainer значение &SlotView.GetTags()
30 Иначе
30   Если (Source == EGameplayInteractionMatchSlotTagSource::ActivityTags)
32     Объявляет — const FSmartObjectSlotDefinition& SlotDefinition = SlotView.GetDefinition();
33     Записывает в TagContainer значение &SlotDefinition.ActivityTags
```

<a id="sym-618885"></a>

## FGameplayInteractionSlotTagsMatchCondition::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.cpp, строка 48 · function

```
bool FGameplayInteractionSlotTagsMatchCondition::Link(FStateTreeLinker & Linker)
```

AST · строки 48–52

```
50 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
51 Возвращает true
```

<a id="sym-618886"></a>

## FGameplayInteractionSlotTagsMatchCondition::TestCondition

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.cpp, строка 54 · function

```
bool FGameplayInteractionSlotTagsMatchCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

AST · строки 54–79

```
56 Объявляет — const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
57 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
59 Объявляет — const FGameplayTagContainer* Container = UE::GameplayInteraction::GetSlotTags(SmartObjectSubsystem, InstanceData.Slot, Source);
60 Если (Container == nullptr)
62   Возвращает false
65 Объявляет — bool bResult = false;
66 Выбор ветви — switch (MatchType)
68   Ветка EGameplayContainerMatchType::Any
69     Записывает в bResult значение bExactMatch ? Container->HasAnyExact(InstanceData.TagsToMatch) : Container->HasAny(InstanceData.TagsToMatch)
70     Выходит из ближайшего цикла или switch — break;
71   Ветка EGameplayContainerMatchType::All
72     Записывает в bResult значение bExactMatch ? Container->HasAllExact(InstanceData.TagsToMatch) : Container->HasAll(InstanceData.TagsToMatch)
73     Выходит из ближайшего цикла или switch — break;
74   Ветка default
75     Вызывает ensureMsgf(false, TEXT("Unhandled match type %s."), *UEnum::GetValueAsString(MatchType))
78 Возвращает bResult ^ bInvert
```

<a id="sym-618887"></a>

## FGameplayInteractionSlotTagsMatchCondition::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.cpp, строка 82 · function

```
FText FGameplayInteractionSlotTagsMatchCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 82–114

```
84 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
85 Вызывает check(InstanceData)
88 Объявляет — FText SlotValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, Slot)), Formatting);
89 Если (SlotValue.IsEmpty())
91   Записывает в SlotValue значение LOCTEXT("None", "None")
94 Объявляет — FText ContainerValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, TagsToMatch)), Formatting);
95 Если (ContainerValue.IsEmpty())
97   Записывает в ContainerValue значение UE::StateTree::DescHelpers::GetGameplayTagContainerAsText(InstanceData->TagsToMatch)
100 Объявляет — const FText InvertText = UE::StateTree::DescHelpers::GetInvertText(bInvert, Formatting);
101 Объявляет — const FText ExactMatchText = UE::StateTree::DescHelpers::GetExactMatchText(bExactMatch, Formatting);
102 Объявляет — const FText MatchTypeText = UEnum::GetDisplayValueAsText(MatchType);
104 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("SlotTagsMatchRich", "{EmptyOrNot}<s>Slot</> {Slot} <s>matches {AnyOrAll}</> {EmptyOrExactly}{TagContainer}") : LOCTEXT("SlotTagsMatch", "{EmptyOrNot}Slot {Slot} matches {AnyOrAll} {EmptyOrExactly}{TagContainer}");
108 Возвращает FText::FormatNamed(Format, TEXT("EmptyOrNot"), InvertText, TEXT("Slot"), SlotValue, TEXT("AnyOrAll"), MatchTypeText, TEXT("EmptyOrExactly"), ExactMatchText, TEXT("TagContainer"), ContainerValue)
```

<a id="sym-618888"></a>

## FGameplayInteractionQuerySlotTagCondition::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.cpp, строка 121 · function

```
bool FGameplayInteractionQuerySlotTagCondition::Link(FStateTreeLinker & Linker)
```

AST · строки 121–125

```
123 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
124 Возвращает true
```

<a id="sym-618889"></a>

## FGameplayInteractionQuerySlotTagCondition::TestCondition

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.cpp, строка 127 · function

```
bool FGameplayInteractionQuerySlotTagCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

AST · строки 127–139

```
129 Объявляет — const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
130 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
132 Объявляет — const FGameplayTagContainer* Container = UE::GameplayInteraction::GetSlotTags(SmartObjectSubsystem, InstanceData.Slot, Source);
133 Если (Container == nullptr)
135   Возвращает false
138 Возвращает TagQuery.Matches(*Container) ^ bInvert
```

<a id="sym-618890"></a>

## FGameplayInteractionQuerySlotTagCondition::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.cpp, строка 142 · function

```
FText FGameplayInteractionQuerySlotTagCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 142–167

```
144 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
145 Вызывает check(InstanceData)
148 Объявляет — FText SlotValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, Slot)), Formatting);
149 Если (SlotValue.IsEmpty())
151   Записывает в SlotValue значение LOCTEXT("None", "None")
154 Объявляет — const FText QueryValue = UE::StateTree::DescHelpers::GetGameplayTagQueryAsText(TagQuery);
156 Объявляет — const FText InvertText = UE::StateTree::DescHelpers::GetInvertText(bInvert, Formatting);
159 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("QuerySlotTagRich", "{EmptyOrNot}<s>Slot</> {Slot} <s>matches</> {Query}") : LOCTEXT("QuerySlotTag", "{EmptyOrNot}Slot {Slot} matches {Query}");
163 Возвращает FText::FormatNamed(Format, TEXT("EmptyOrNot"), InvertText, TEXT("Slot"), SlotValue, TEXT("Query"), QueryValue)
```

<a id="sym-618891"></a>

## FGameplayInteractionIsSlotHandleValidCondition::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.cpp, строка 174 · function

```
bool FGameplayInteractionIsSlotHandleValidCondition::Link(FStateTreeLinker & Linker)
```

AST · строки 174–178

```
176 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
177 Возвращает true
```

<a id="sym-618892"></a>

## FGameplayInteractionIsSlotHandleValidCondition::TestCondition

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.cpp, строка 180 · function

```
bool FGameplayInteractionIsSlotHandleValidCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

AST · строки 180–186

```
182 Объявляет — const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
183 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
185 Возвращает (InstanceData.Slot.IsValid() && SmartObjectSubsystem.IsSmartObjectSlotValid(InstanceData.Slot)) ^ bInvert
```

<a id="sym-618893"></a>

## FGameplayInteractionIsSlotHandleValidCondition::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.cpp, строка 189 · function

```
FText FGameplayInteractionIsSlotHandleValidCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 189–210

```
191 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
192 Вызывает check(InstanceData)
195 Объявляет — FText SlotValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, Slot)), Formatting);
196 Если (SlotValue.IsEmpty())
198   Записывает в SlotValue значение LOCTEXT("None", "None")
201 Объявляет — const FText InvertText = UE::StateTree::DescHelpers::GetInvertText(bInvert, Formatting);
203 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("IsSlotHandleValidRich", "{EmptyOrNot}<s>Slot</> {Slot} <s>is valid</>") : LOCTEXT("IsSlotHandleValid", "{EmptyOrNot}Slot {Slot} is valid");
207 Возвращает FText::FormatNamed(Format, TEXT("EmptyOrNot"), InvertText, TEXT("Slot"), SlotValue)
```

<a id="sym-618894"></a>

## FGameplayInteractionSlotTagsMatchCondition::FGameplayInteractionSlotTagsMatchCondition

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 42 · prototype

```
FGameplayInteractionSlotTagsMatchCondition::FGameplayInteractionSlotTagsMatchCondition()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-618895"></a>

## FGameplayInteractionSlotTagsMatchCondition::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 44 · prototype

```
bool FGameplayInteractionSlotTagsMatchCondition::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0619.md#sym-618885)

<a id="sym-618896"></a>

## FGameplayInteractionSlotTagsMatchCondition::GetInstanceDataType

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 45 · function

```
const UStruct * FGameplayInteractionSlotTagsMatchCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-618897"></a>

## FGameplayInteractionSlotTagsMatchCondition::TestCondition

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 46 · prototype

```
bool FGameplayInteractionSlotTagsMatchCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618886)

<a id="sym-618898"></a>

## FGameplayInteractionSlotTagsMatchCondition::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 48 · prototype

```
FText FGameplayInteractionSlotTagsMatchCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618887)

<a id="sym-618899"></a>

## FGameplayInteractionSlotTagsMatchCondition::GetIconName

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 49 · function

```
FName FGameplayInteractionSlotTagsMatchCondition::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Tag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FName("StateTreeEditorStyle|Node.Tag")
```

<a id="sym-618900"></a>

## FGameplayInteractionSlotTagsMatchCondition::GetIconColor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 53 · function

```
FColor FGameplayInteractionSlotTagsMatchCondition::GetIconColor() const
```

AST · строки 53–56

```
55 Возвращает UE::StateTree::Colors::DarkGrey
```

<a id="sym-618901"></a>

## FGameplayInteractionQuerySlotTagCondition::FGameplayInteractionQuerySlotTagCondition

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 95 · prototype

```
FGameplayInteractionQuerySlotTagCondition::FGameplayInteractionQuerySlotTagCondition()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-618902"></a>

## FGameplayInteractionQuerySlotTagCondition::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 97 · prototype

```
bool FGameplayInteractionQuerySlotTagCondition::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0619.md#sym-618888)

<a id="sym-618903"></a>

## FGameplayInteractionQuerySlotTagCondition::GetInstanceDataType

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 98 · function

```
const UStruct * FGameplayInteractionQuerySlotTagCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-618904"></a>

## FGameplayInteractionQuerySlotTagCondition::TestCondition

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 99 · prototype

```
bool FGameplayInteractionQuerySlotTagCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618889)

<a id="sym-618905"></a>

## FGameplayInteractionQuerySlotTagCondition::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 101 · prototype

```
FText FGameplayInteractionQuerySlotTagCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618890)

<a id="sym-618906"></a>

## FGameplayInteractionQuerySlotTagCondition::GetIconName

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 102 · function

```
FName FGameplayInteractionQuerySlotTagCondition::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Tag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FName("StateTreeEditorStyle|Node.Tag")
```

<a id="sym-618907"></a>

## FGameplayInteractionQuerySlotTagCondition::GetIconColor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 106 · function

```
FColor FGameplayInteractionQuerySlotTagCondition::GetIconColor() const
```

AST · строки 106–109

```
108 Возвращает UE::StateTree::Colors::DarkGrey
```

<a id="sym-618908"></a>

## FGameplayInteractionIsSlotHandleValidCondition::FGameplayInteractionIsSlotHandleValidCondition

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 144 · prototype

```
FGameplayInteractionIsSlotHandleValidCondition::FGameplayInteractionIsSlotHandleValidCondition()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-618909"></a>

## FGameplayInteractionIsSlotHandleValidCondition::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 146 · prototype

```
bool FGameplayInteractionIsSlotHandleValidCondition::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0619.md#sym-618891)

<a id="sym-618910"></a>

## FGameplayInteractionIsSlotHandleValidCondition::GetInstanceDataType

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 147 · function

```
const UStruct * FGameplayInteractionIsSlotHandleValidCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-618911"></a>

## FGameplayInteractionIsSlotHandleValidCondition::TestCondition

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 148 · prototype

```
bool FGameplayInteractionIsSlotHandleValidCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618892)

<a id="sym-618912"></a>

## FGameplayInteractionIsSlotHandleValidCondition::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionConditions.h, строка 150 · prototype

```
FText FGameplayInteractionIsSlotHandleValidCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618893)

<a id="sym-618913"></a>

## FGameplayInteractionFindSlotTask::FGameplayInteractionFindSlotTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionFindSlotTask.cpp, строка 14 · function

```
FGameplayInteractionFindSlotTask::FGameplayInteractionFindSlotTask()
```

AST · строки 14–21

```
17 Записывает в bShouldCallTick значение false
19 Записывает в bShouldCopyBoundPropertiesOnTick значение false
20 Записывает в bShouldCopyBoundPropertiesOnExitState значение false
```

<a id="sym-618914"></a>

## FGameplayInteractionFindSlotTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionFindSlotTask.cpp, строка 23 · function

```
bool FGameplayInteractionFindSlotTask::Link(FStateTreeLinker & Linker)
```

AST · строки 23–27

```
25 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
26 Возвращает true
```

<a id="sym-618915"></a>

## FGameplayInteractionFindSlotTask::UpdateResult

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionFindSlotTask.cpp, строка 29 · function

```
bool FGameplayInteractionFindSlotTask::UpdateResult(const FStateTreeExecutionContext & Context) const
```

AST · строки 29–100

```
31 Объявляет — const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
32 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
34 Если (!InstanceData.ReferenceSlot.IsValid())
36   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionFindSlotTask] Expected valid ReferenceSlot handle."))
37   Возвращает false
40 Записывает в InstanceData.ResultSlot значение FSmartObjectSlotHandle()
42 Если (ReferenceType == EGameplayInteractionSlotReferenceType::ByLinkTag)
45   Записывает в InstanceData.ResultSlot значение FSmartObjectSlotHandle()
47   Вызывает SmartObjectSubsystem.ReadSlotData(InstanceData.ReferenceSlot, [this, &SmartObjectSubsystem, &InstanceData](const FConstSmartObjectSlotView& SlotView) { const FSmartObjectSlotDefinition& SlotDefinition = SlotView.GetDefinition(); for (const FSmartObjectDefinitionDataProxy& DataProxy : SlotDefinition.DefinitionData) { if (const FSmartObjectSlotLinkAnnotation* Link = DataProxy.Data.GetPtr<FSmartObjectSlotLinkAnnotation>()) { if (Link->Tag.MatchesTag(FindByTag)) { TArray<FSmartObjectSlotHandle> Slots; SmartObjectSubsystem.GetAllSlots(SlotView.GetOwnerRuntimeObject(), Slots); const int32 SlotIndex = Link->LinkedSlot.GetIndex(); if (Slots.IsValidIndex(SlotIndex)) { InstanceData.ResultSlot = Slots[SlotIndex]; break; } } } } })
71 Иначе
71   Если (ReferenceType == EGameplayInteractionSlotReferenceType::ByActivityTag)
74     Записывает в InstanceData.ResultSlot значение FSmartObjectSlotHandle()
76     Вызывает SmartObjectSubsystem.ReadSlotData(InstanceData.ReferenceSlot, [this, &SmartObjectSubsystem, &InstanceData](const FConstSmartObjectSlotView& SlotView) { const USmartObjectDefinition& Definition = SlotView.GetSmartObjectDefinition(); int32 SlotIndex = 0; for (const FSmartObjectSlotDefinition& SlotDefinition : Definition.GetSlots()) { if (SlotDefinition.ActivityTags.HasTag(FindByTag)) { TArray<FSmartObjectSlotHandle> Slots; SmartObjectSubsystem.GetAllSlots(SlotView.GetOwnerRuntimeObject(), Slots); if (Slots.IsValidIndex(SlotIndex)) { InstanceData.ResultSlot = Slots[SlotIndex]; break; } } SlotIndex++; } })
99 Возвращает InstanceData.ResultSlot.IsValid()
```

<a id="sym-618916"></a>

## FGameplayInteractionFindSlotTask::UpdateResult::__anon2ecb81740102

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionFindSlotTask.cpp, строка 48 · function

```
FGameplayInteractionFindSlotTask::UpdateResult::__anon2ecb81740102(const FConstSmartObjectSlotView& SlotView)
```

Лямбда AST · строки 48–69

```
47 Захват лямбды — [this, &SmartObjectSubsystem, &InstanceData]
49 Объявляет — const FSmartObjectSlotDefinition& SlotDefinition = SlotView.GetDefinition();
51 Перебор — for (const FSmartObjectDefinitionDataProxy& DataProxy : SlotDefinition.DefinitionData)
53   Если (const FSmartObjectSlotLinkAnnotation* Link = DataProxy.Data.GetPtr<FSmartObjectSlotLinkAnnotation>())
55     Если (Link->Tag.MatchesTag(FindByTag))
57       Объявляет — TArray<FSmartObjectSlotHandle> Slots;
58       Вызывает SmartObjectSubsystem.GetAllSlots(SlotView.GetOwnerRuntimeObject(), Slots)
60       Объявляет — const int32 SlotIndex = Link->LinkedSlot.GetIndex();
61       Если (Slots.IsValidIndex(SlotIndex))
63         Записывает в InstanceData.ResultSlot значение Slots[SlotIndex]
64         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-618917"></a>

## FGameplayInteractionFindSlotTask::UpdateResult::__anon2ecb81740202

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionFindSlotTask.cpp, строка 77 · function

```
FGameplayInteractionFindSlotTask::UpdateResult::__anon2ecb81740202(const FConstSmartObjectSlotView& SlotView)
```

Лямбда AST · строки 77–96

```
76 Захват лямбды — [this, &SmartObjectSubsystem, &InstanceData]
78 Объявляет — const USmartObjectDefinition& Definition = SlotView.GetSmartObjectDefinition();
80 Объявляет — int32 SlotIndex = 0;
81 Перебор — for (const FSmartObjectSlotDefinition& SlotDefinition : Definition.GetSlots())
83   Если (SlotDefinition.ActivityTags.HasTag(FindByTag))
85     Объявляет — TArray<FSmartObjectSlotHandle> Slots;
86     Вызывает SmartObjectSubsystem.GetAllSlots(SlotView.GetOwnerRuntimeObject(), Slots)
88     Если (Slots.IsValidIndex(SlotIndex))
90       Записывает в InstanceData.ResultSlot значение Slots[SlotIndex]
91       Выходит из ближайшего цикла или switch — break;
94   Операция — SlotIndex++
```

<a id="sym-618918"></a>

## FGameplayInteractionFindSlotTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionFindSlotTask.cpp, строка 102 · function

```
EStateTreeRunStatus FGameplayInteractionFindSlotTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 102–110

```
104 Если (!UpdateResult(Context))
106   Возвращает EStateTreeRunStatus::Failed
109 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-618919"></a>

## FGameplayInteractionFindSlotTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionFindSlotTask.cpp, строка 113 · function

```
FText FGameplayInteractionFindSlotTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 113–133

```
115 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
116 Вызывает check(InstanceData)
119 Объявляет — FText SlotValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, ReferenceSlot)), Formatting);
120 Если (SlotValue.IsEmpty())
122   Записывает в SlotValue значение LOCTEXT("None", "None")
125 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("FindSlotRich", "<b>Find Slot</> <s>{ByActivityTagOrByLinkTag}</> {Tag} <s>from slot</> {Slot}") : LOCTEXT("FindSlot", "Find Slot {ByActivityTagOrByLinkTag} {Tag} from slot {Slot}");
129 Возвращает FText::FormatNamed(Format, TEXT("ByActivityTagOrByLinkTag"), UEnum::GetDisplayValueAsText(ReferenceType), TEXT("Tag"), FText::FromString(FindByTag.ToString()), TEXT("Slot"), SlotValue)
```

<a id="sym-618920"></a>

## FGameplayInteractionFindSlotTask::FGameplayInteractionFindSlotTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionFindSlotTask.h, строка 45 · prototype

```
FGameplayInteractionFindSlotTask::FGameplayInteractionFindSlotTask()
```

[Разбор связанной реализации](symbols-0619.md#sym-618913)

<a id="sym-618921"></a>

## FGameplayInteractionFindSlotTask::GetInstanceDataType

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionFindSlotTask.h, строка 50 · function

```
const UStruct * FGameplayInteractionFindSlotTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-618922"></a>

## FGameplayInteractionFindSlotTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionFindSlotTask.h, строка 52 · prototype

```
bool FGameplayInteractionFindSlotTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0619.md#sym-618914)

<a id="sym-618923"></a>

## FGameplayInteractionFindSlotTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionFindSlotTask.h, строка 53 · prototype

```
EStateTreeRunStatus FGameplayInteractionFindSlotTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618918)

<a id="sym-618924"></a>

## FGameplayInteractionFindSlotTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionFindSlotTask.h, строка 55 · prototype

```
FText FGameplayInteractionFindSlotTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618919)

<a id="sym-618925"></a>

## FGameplayInteractionFindSlotTask::GetIconName

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionFindSlotTask.h, строка 56 · function

```
FName FGameplayInteractionFindSlotTask::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Find". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает FName("StateTreeEditorStyle|Node.Find")
```

<a id="sym-618926"></a>

## FGameplayInteractionFindSlotTask::GetIconColor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionFindSlotTask.h, строка 60 · function

```
FColor FGameplayInteractionFindSlotTask::GetIconColor() const
```

AST · строки 60–63

```
62 Возвращает UE::StateTree::Colors::Blue
```

<a id="sym-618927"></a>

## FGameplayInteractionFindSlotTask::UpdateResult

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionFindSlotTask.h, строка 66 · prototype

```
bool FGameplayInteractionFindSlotTask::UpdateResult(const FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618915)

<a id="sym-618928"></a>

## FGameplayInteractionGetSlotActorTask::FGameplayInteractionGetSlotActorTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionGetSlotActorTask.cpp, строка 13 · function

```
FGameplayInteractionGetSlotActorTask::FGameplayInteractionGetSlotActorTask()
```

AST · строки 13–20

```
16 Записывает в bShouldCallTick значение false
18 Записывает в bShouldCopyBoundPropertiesOnTick значение false
19 Записывает в bShouldCopyBoundPropertiesOnExitState значение false
```

<a id="sym-618929"></a>

## FGameplayInteractionGetSlotActorTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionGetSlotActorTask.cpp, строка 22 · function

```
bool FGameplayInteractionGetSlotActorTask::Link(FStateTreeLinker & Linker)
```

AST · строки 22–26

```
24 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
25 Возвращает true
```

<a id="sym-618930"></a>

## FGameplayInteractionGetSlotActorTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionGetSlotActorTask.cpp, строка 28 · function

```
EStateTreeRunStatus FGameplayInteractionGetSlotActorTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 28–55

```
30 Объявляет — const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
31 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
33 Если (!InstanceData.TargetSlot.IsValid())
35   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionGetSlotActorTask] Expected valid TargetSlot handle."))
36   Возвращает EStateTreeRunStatus::Failed
39 Записывает в InstanceData.ResultActor значение nullptr
41 Вызывает SmartObjectSubsystem.ReadSlotData(InstanceData.TargetSlot, [&InstanceData](const FConstSmartObjectSlotView& SlotView) { if (const FGameplayInteractionSlotUserData* UserData = SlotView.GetStateDataPtr<FGameplayInteractionSlotUserData>()) { InstanceData.ResultActor = UserData->UserActor.Get(); } })
49 Если (bFailIfNotFound && !IsValid(InstanceData.ResultActor))
51   Возвращает EStateTreeRunStatus::Failed
54 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-618931"></a>

## FGameplayInteractionGetSlotActorTask::EnterState::__anon74ec7eec0102

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionGetSlotActorTask.cpp, строка 42 · function

```
FGameplayInteractionGetSlotActorTask::EnterState::__anon74ec7eec0102(const FConstSmartObjectSlotView& SlotView)
```

Лямбда AST · строки 42–47

```
41 Захват лямбды — [&InstanceData]
43 Если (const FGameplayInteractionSlotUserData* UserData = SlotView.GetStateDataPtr<FGameplayInteractionSlotUserData>())
45   Записывает в InstanceData.ResultActor значение UserData->UserActor.Get()
```

<a id="sym-618932"></a>

## FGameplayInteractionGetSlotActorTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionGetSlotActorTask.cpp, строка 58 · function

```
FText FGameplayInteractionGetSlotActorTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 58–76

```
60 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
61 Вызывает check(InstanceData)
64 Объявляет — FText SlotValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, TargetSlot)), Formatting);
65 Если (SlotValue.IsEmpty())
67   Записывает в SlotValue значение LOCTEXT("None", "None")
70 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("GetSlotActorRich", "<b>Get Actor</> <s>from slot</> {Slot}") : LOCTEXT("GetSlotActor", "Get Actor from slot {Slot}");
74 Возвращает FText::FormatNamed(Format, TEXT("Slot"), SlotValue)
```

<a id="sym-618933"></a>

## FGameplayInteractionGetSlotActorTask::FGameplayInteractionGetSlotActorTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionGetSlotActorTask.h, строка 32 · prototype

```
FGameplayInteractionGetSlotActorTask::FGameplayInteractionGetSlotActorTask()
```

[Разбор связанной реализации](symbols-0619.md#sym-618928)

<a id="sym-618934"></a>

## FGameplayInteractionGetSlotActorTask::GetInstanceDataType

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionGetSlotActorTask.h, строка 37 · function

```
const UStruct * FGameplayInteractionGetSlotActorTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-618935"></a>

## FGameplayInteractionGetSlotActorTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionGetSlotActorTask.h, строка 39 · prototype

```
bool FGameplayInteractionGetSlotActorTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0619.md#sym-618929)

<a id="sym-618936"></a>

## FGameplayInteractionGetSlotActorTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionGetSlotActorTask.h, строка 40 · prototype

```
EStateTreeRunStatus FGameplayInteractionGetSlotActorTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618930)

<a id="sym-618937"></a>

## FGameplayInteractionGetSlotActorTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionGetSlotActorTask.h, строка 42 · prototype

```
FText FGameplayInteractionGetSlotActorTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618932)

<a id="sym-618938"></a>

## FGameplayInteractionListenSlotEventsTask::FGameplayInteractionListenSlotEventsTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionListenSlotEventsTask.cpp, строка 14 · function

```
FGameplayInteractionListenSlotEventsTask::FGameplayInteractionListenSlotEventsTask()
```

AST · строки 14–21

```
17 Записывает в bShouldCallTick значение false
19 Записывает в bShouldCopyBoundPropertiesOnTick значение false
20 Записывает в bShouldCopyBoundPropertiesOnExitState значение false
```

<a id="sym-618939"></a>

## FGameplayInteractionListenSlotEventsTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionListenSlotEventsTask.cpp, строка 23 · function

```
bool FGameplayInteractionListenSlotEventsTask::Link(FStateTreeLinker & Linker)
```

AST · строки 23–27

```
25 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
26 Возвращает true
```

<a id="sym-618940"></a>

## FGameplayInteractionListenSlotEventsTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionListenSlotEventsTask.cpp, строка 29 · function

```
EStateTreeRunStatus FGameplayInteractionListenSlotEventsTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 29–61

```
31 Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
32 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
34 Если (!InstanceData.TargetSlot.IsValid())
36   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionListenSlotEventsTask] Expected valid TargetSlot handle."))
37   Возвращает EStateTreeRunStatus::Failed
40 Вызывает InstanceData.OnEventHandle.Reset()
42 Объявляет — FOnSmartObjectEvent* OnEventDelegate = SmartObjectSubsystem.GetSlotEventDelegate(InstanceData.TargetSlot);
43 Если (OnEventDelegate == nullptr)
45   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionListenSlotEventsTask] Expected to find event delegate for the slot."))
46   Возвращает EStateTreeRunStatus::Failed
51 Записывает в InstanceData.OnEventHandle значение OnEventDelegate->AddLambda([TargetSlot = InstanceData.TargetSlot, WeakExecutionContext = Context.MakeWeakExecutionContext()](const FSmartObjectEventData& Data) { if (Data.SlotHandle == TargetSlot && Data.Reason == ESmartObjectChangeReason::OnEvent) { UE_VLOG_UELOG(WeakExecutionContext.GetOwner().Get(), LogStateTree, VeryVerbose, TEXT("Listen Slot Events: received %s"), *Data.Tag.ToString()); WeakExecutionContext.SendEvent(Data.Tag, Data.EventPayload); } })
60 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-618941"></a>

## FGameplayInteractionListenSlotEventsTask::EnterState::__anon26afcd170102

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionListenSlotEventsTask.cpp, строка 52 · function

```
FGameplayInteractionListenSlotEventsTask::EnterState::__anon26afcd170102(const FSmartObjectEventData& Data)
```

Лямбда AST · строки 52–58

```
51 Захват лямбды — [TargetSlot = InstanceData.TargetSlot, WeakExecutionContext = Context.MakeWeakExecutionContext()]
53 Если (Data.SlotHandle == TargetSlot && Data.Reason == ESmartObjectChangeReason::OnEvent)
55   Вызывает UE_VLOG_UELOG(WeakExecutionContext.GetOwner().Get(), LogStateTree, VeryVerbose, TEXT("Listen Slot Events: received %s"), *Data.Tag.ToString())
56   Вызывает WeakExecutionContext.SendEvent(Data.Tag, Data.EventPayload)
```

<a id="sym-618942"></a>

## FGameplayInteractionListenSlotEventsTask::ExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionListenSlotEventsTask.cpp, строка 63 · function

```
void FGameplayInteractionListenSlotEventsTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 63–78

```
65 Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
66 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
68 Если (InstanceData.OnEventHandle.IsValid())
71   Если (FOnSmartObjectEvent* OnEventDelegate = SmartObjectSubsystem.GetSlotEventDelegate(InstanceData.TargetSlot))
73     Вызывает OnEventDelegate->Remove(InstanceData.OnEventHandle)
77 Вызывает InstanceData.OnEventHandle.Reset()
```

<a id="sym-618943"></a>

## FGameplayInteractionListenSlotEventsTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionListenSlotEventsTask.cpp, строка 81 · function

```
FText FGameplayInteractionListenSlotEventsTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 81–99

```
83 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
84 Вызывает check(InstanceData)
87 Объявляет — FText SlotValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, TargetSlot)), Formatting);
88 Если (SlotValue.IsEmpty())
90   Записывает в SlotValue значение LOCTEXT("None", "None")
93 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("ListenSlotEventsRich", "<b>Listen Events</> <s>on slot</> {Slot}") : LOCTEXT("ListenSlotEvents", "Listen Events on slot {Slot}");
97 Возвращает FText::FormatNamed(Format, TEXT("Slot"), SlotValue)
```

<a id="sym-618944"></a>

## FGameplayInteractionListenSlotEventsTask::FGameplayInteractionListenSlotEventsTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionListenSlotEventsTask.h, строка 30 · prototype

```
FGameplayInteractionListenSlotEventsTask::FGameplayInteractionListenSlotEventsTask()
```

[Разбор связанной реализации](symbols-0619.md#sym-618938)

<a id="sym-618945"></a>

## FGameplayInteractionListenSlotEventsTask::GetInstanceDataType

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionListenSlotEventsTask.h, строка 35 · function

```
const UStruct * FGameplayInteractionListenSlotEventsTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-618946"></a>

## FGameplayInteractionListenSlotEventsTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionListenSlotEventsTask.h, строка 37 · prototype

```
bool FGameplayInteractionListenSlotEventsTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0619.md#sym-618939)

<a id="sym-618947"></a>

## FGameplayInteractionListenSlotEventsTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionListenSlotEventsTask.h, строка 38 · prototype

```
EStateTreeRunStatus FGameplayInteractionListenSlotEventsTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618940)

<a id="sym-618948"></a>

## FGameplayInteractionListenSlotEventsTask::ExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionListenSlotEventsTask.h, строка 39 · prototype

```
void FGameplayInteractionListenSlotEventsTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618942)

<a id="sym-618949"></a>

## FGameplayInteractionListenSlotEventsTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionListenSlotEventsTask.h, строка 41 · prototype

```
FText FGameplayInteractionListenSlotEventsTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618943)

<a id="sym-618950"></a>

## FGameplayInteractionListenSlotEventsTask::GetIconName

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionListenSlotEventsTask.h, строка 42 · function

```
FName FGameplayInteractionListenSlotEventsTask::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Event". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FName("StateTreeEditorStyle|Node.Event")
```

<a id="sym-618951"></a>

## FGameplayInteractionListenSlotEventsTask::GetIconColor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionListenSlotEventsTask.h, строка 46 · function

```
FColor FGameplayInteractionListenSlotEventsTask::GetIconColor() const
```

AST · строки 46–49

```
48 Возвращает UE::StateTree::Colors::Blue
```

<a id="sym-618952"></a>

## FGameplayInteractionModifySlotTagTask::FGameplayInteractionModifySlotTagTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionModifySlotTagTask.cpp, строка 13 · function

```
FGameplayInteractionModifySlotTagTask::FGameplayInteractionModifySlotTagTask()
```

AST · строки 13–18

```
16 Записывает в bShouldCallTick значение false
17 Записывает в bShouldCopyBoundPropertiesOnTick значение false
```

<a id="sym-618953"></a>

## FGameplayInteractionModifySlotTagTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionModifySlotTagTask.cpp, строка 20 · function

```
bool FGameplayInteractionModifySlotTagTask::Link(FStateTreeLinker & Linker)
```

AST · строки 20–28

```
22 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
25 Записывает в bShouldCopyBoundPropertiesOnExitState значение (Modify == EGameplayInteractionTaskModify::OnExitState)
27 Возвращает true
```

<a id="sym-618954"></a>

## FGameplayInteractionModifySlotTagTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionModifySlotTagTask.cpp, строка 30 · function

```
EStateTreeRunStatus FGameplayInteractionModifySlotTagTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 30–57

```
32 Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
33 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
35 Если (!InstanceData.TargetSlot.IsValid())
37   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionModifySlotTagTask] Expected valid TargetSlot handle."))
38   Возвращает EStateTreeRunStatus::Failed
41 Если (Modify == EGameplayInteractionTaskModify::OnEnterState || Modify == EGameplayInteractionTaskModify::OnEnterStateUndoOnExitState)
43   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionModifySlotTagTask] %s %s Tag %s to slot (%s)."), *UEnum::GetDisplayValueAsText(Modify).ToString(), *UEnum::GetDisplayValueAsText(Operation).ToString(), *Tag.ToString(), *LexToString(InstanceData.TargetSlot))
46   Если (Operation == EGameplayInteractionModifyGameplayTagOperation::Add)
48     Вызывает SmartObjectSubsystem.AddTagToSlot(InstanceData.TargetSlot, Tag)
50   Иначе
50     Если (Operation == EGameplayInteractionModifyGameplayTagOperation::Remove)
52       Записывает в InstanceData.bTagRemoved значение SmartObjectSubsystem.RemoveTagFromSlot(InstanceData.TargetSlot, Tag)
56 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-618955"></a>

## FGameplayInteractionModifySlotTagTask::ExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionModifySlotTagTask.cpp, строка 59 · function

```
void FGameplayInteractionModifySlotTagTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 59–107

```
61 Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
62 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
64 Если (!InstanceData.TargetSlot.IsValid())
66   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionModifySlotTagTask] Expected valid TargetSlot handle."))
67   Завершает вызов без значения
70 Если (Modify == EGameplayInteractionTaskModify::OnEnterStateUndoOnExitState)
72   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionModifySlotTagTask] Undo %s %s Tag %s to slot (%s)."), *UEnum::GetDisplayValueAsText(Modify).ToString(), *UEnum::GetDisplayValueAsText(Operation).ToString(), *Tag.ToString(), *LexToString(InstanceData.TargetSlot))
76   Если (Operation == EGameplayInteractionModifyGameplayTagOperation::Add)
78     Вызывает SmartObjectSubsystem.RemoveTagFromSlot(InstanceData.TargetSlot, Tag)
80   Иначе
80     Если (Operation == EGameplayInteractionModifyGameplayTagOperation::Remove && InstanceData.bTagRemoved)
82       Вызывает SmartObjectSubsystem.AddTagToSlot(InstanceData.TargetSlot, Tag)
85 Иначе
87   Объявляет — const bool bLastStateFailed = Transition.CurrentRunStatus == EStateTreeRunStatus::Failed || (bHandleExternalStopAsFailure && Transition.CurrentRunStatus == EStateTreeRunStatus::Stopped);
90   Если (Modify == EGameplayInteractionTaskModify::OnExitState || (bLastStateFailed && Modify == EGameplayInteractionTaskModify::OnExitStateFailed) || (!bLastStateFailed && Modify == EGameplayInteractionTaskModify::OnExitStateSucceeded))
94     Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionModifySlotTagTask] %s %s Tag %s to slot (%s)."), *UEnum::GetDisplayValueAsText(Modify).ToString(), *UEnum::GetDisplayValueAsText(Operation).ToString(), *Tag.ToString(), *LexToString(InstanceData.TargetSlot))
97     Если (Operation == EGameplayInteractionModifyGameplayTagOperation::Add)
99       Вызывает SmartObjectSubsystem.AddTagToSlot(InstanceData.TargetSlot, Tag)
101     Иначе
101       Если (Operation == EGameplayInteractionModifyGameplayTagOperation::Remove)
103         Вызывает SmartObjectSubsystem.RemoveTagFromSlot(InstanceData.TargetSlot, Tag)
```

<a id="sym-618956"></a>

## FGameplayInteractionModifySlotTagTask::Compile

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionModifySlotTagTask.cpp, строка 110 · function

```
EDataValidationResult FGameplayInteractionModifySlotTagTask::Compile(UE::StateTree::ICompileNodeContext & Context)
```

AST · строки 110–121

```
112 Объявляет — EDataValidationResult Result = EDataValidationResult::Valid;
114 Если (!Tag.IsValid())
116   Вызывает Context.AddValidationError(LOCTEXT("MissingTag", "Tag property is empty, expecting valid tag."))
117   Записывает в Result значение EDataValidationResult::Invalid
120 Возвращает Result
```

<a id="sym-618957"></a>

## FGameplayInteractionModifySlotTagTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionModifySlotTagTask.cpp, строка 123 · function

```
FText FGameplayInteractionModifySlotTagTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 123–143

```
125 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
126 Вызывает check(InstanceData)
129 Объявляет — FText SlotValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, TargetSlot)), Formatting);
130 Если (SlotValue.IsEmpty())
132   Записывает в SlotValue значение LOCTEXT("None", "None")
135 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("ModifySlotTagRich", "<b>{AddOrRemove} Tag</> {Tag} <s>to slot</> {Slot}") : LOCTEXT("ModifySlotTag", "{AddOrRemove} Tag {Tag} to slot {Slot}");
139 Возвращает FText::FormatNamed(Format, TEXT("AddOrRemove"), UEnum::GetDisplayValueAsText(Operation), TEXT("Tag"), FText::FromString(Tag.ToString()), TEXT("Slot"), SlotValue)
```

<a id="sym-618958"></a>

## FGameplayInteractionModifySlotTagTask::FGameplayInteractionModifySlotTagTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionModifySlotTagTask.h, строка 36 · prototype

```
FGameplayInteractionModifySlotTagTask::FGameplayInteractionModifySlotTagTask()
```

[Разбор связанной реализации](symbols-0619.md#sym-618952)

<a id="sym-618959"></a>

## FGameplayInteractionModifySlotTagTask::GetInstanceDataType

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionModifySlotTagTask.h, строка 41 · function

```
const UStruct * FGameplayInteractionModifySlotTagTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-618960"></a>

## FGameplayInteractionModifySlotTagTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionModifySlotTagTask.h, строка 43 · prototype

```
bool FGameplayInteractionModifySlotTagTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0619.md#sym-618953)

<a id="sym-618961"></a>

## FGameplayInteractionModifySlotTagTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionModifySlotTagTask.h, строка 44 · prototype

```
EStateTreeRunStatus FGameplayInteractionModifySlotTagTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618954)

<a id="sym-618962"></a>

## FGameplayInteractionModifySlotTagTask::ExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionModifySlotTagTask.h, строка 45 · prototype

```
void FGameplayInteractionModifySlotTagTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618955)

<a id="sym-618963"></a>

## FGameplayInteractionModifySlotTagTask::Compile

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionModifySlotTagTask.h, строка 47 · prototype

```
EDataValidationResult FGameplayInteractionModifySlotTagTask::Compile(UE::StateTree::ICompileNodeContext & Context)
```

[Разбор связанной реализации](symbols-0619.md#sym-618956)

<a id="sym-618964"></a>

## FGameplayInteractionModifySlotTagTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionModifySlotTagTask.h, строка 48 · prototype

```
FText FGameplayInteractionModifySlotTagTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618957)

<a id="sym-618965"></a>

## FGameplayInteractionModifySlotTagTask::GetIconName

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionModifySlotTagTask.h, строка 49 · function

```
FName FGameplayInteractionModifySlotTagTask::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Tag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FName("StateTreeEditorStyle|Node.Tag")
```

<a id="sym-618966"></a>

## FGameplayInteractionModifySlotTagTask::GetIconColor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionModifySlotTagTask.h, строка 53 · function

```
FColor FGameplayInteractionModifySlotTagTask::GetIconColor() const
```

AST · строки 53–56

```
55 Возвращает UE::StateTree::Colors::Blue
```

<a id="sym-618967"></a>

## FGameplayInteractionSendSlotEventTask::FGameplayInteractionSendSlotEventTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSendSlotEventTask.cpp, строка 13 · function

```
FGameplayInteractionSendSlotEventTask::FGameplayInteractionSendSlotEventTask()
```

AST · строки 13–18

```
16 Записывает в bShouldCallTick значение false
17 Записывает в bShouldCopyBoundPropertiesOnTick значение false
```

<a id="sym-618968"></a>

## FGameplayInteractionSendSlotEventTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSendSlotEventTask.cpp, строка 20 · function

```
bool FGameplayInteractionSendSlotEventTask::Link(FStateTreeLinker & Linker)
```

AST · строки 20–29

```
22 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
24 Записывает в bShouldStateChangeOnReselect значение bShouldTriggerOnReselect
26 Записывает в bShouldCopyBoundPropertiesOnExitState значение (Trigger == EGameplayInteractionTaskTrigger::OnExitState)
28 Возвращает true
```

<a id="sym-618969"></a>

## FGameplayInteractionSendSlotEventTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSendSlotEventTask.cpp, строка 31 · function

```
EStateTreeRunStatus FGameplayInteractionSendSlotEventTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 31–50

```
33 Если (Trigger == EGameplayInteractionTaskTrigger::OnEnterState)
35   Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
36   Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
38   Если (InstanceData.TargetSlot.IsValid())
41     Вызывает SmartObjectSubsystem.SendSlotEvent(InstanceData.TargetSlot, EventTag, Payload)
43   Иначе
45     Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionSendSlotEventTask] Expected valid TargetSlot handle."))
49 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-618970"></a>

## FGameplayInteractionSendSlotEventTask::ExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSendSlotEventTask.cpp, строка 52 · function

```
void FGameplayInteractionSendSlotEventTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 52–74

```
54 Объявляет — const bool bLastStateFailed = Transition.CurrentRunStatus == EStateTreeRunStatus::Failed || (bHandleExternalStopAsFailure && Transition.CurrentRunStatus == EStateTreeRunStatus::Stopped);
57 Если (Trigger == EGameplayInteractionTaskTrigger::OnExitState || (bLastStateFailed && Trigger == EGameplayInteractionTaskTrigger::OnExitStateFailed) || (!bLastStateFailed && Trigger == EGameplayInteractionTaskTrigger::OnExitStateSucceeded))
61   Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
62   Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
64   Если (InstanceData.TargetSlot.IsValid())
67     Вызывает SmartObjectSubsystem.SendSlotEvent(InstanceData.TargetSlot, EventTag, Payload)
69   Иначе
71     Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionSendSlotEventTask] Expected valid TargetSlot handle."))
```

<a id="sym-618971"></a>

## FGameplayInteractionSendSlotEventTask::Compile

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSendSlotEventTask.cpp, строка 77 · function

```
EDataValidationResult FGameplayInteractionSendSlotEventTask::Compile(UE::StateTree::ICompileNodeContext & Context)
```

AST · строки 77–88

```
79 Объявляет — EDataValidationResult Result = EDataValidationResult::Valid;
81 Если (!EventTag.IsValid() && !Payload.IsValid())
83   Вызывает Context.AddValidationError(LOCTEXT("MissingEventData", "EventTag and Payload properties are empty, expecting valid tag."))
84   Записывает в Result значение EDataValidationResult::Invalid
87 Возвращает Result
```

<a id="sym-618972"></a>

## FGameplayInteractionSendSlotEventTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSendSlotEventTask.cpp, строка 90 · function

```
FText FGameplayInteractionSendSlotEventTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 90–109

```
92 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
93 Вызывает check(InstanceData)
96 Объявляет — FText SlotValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, TargetSlot)), Formatting);
97 Если (SlotValue.IsEmpty())
99   Записывает в SlotValue значение LOCTEXT("None", "None")
102 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("SendSlotEventRich", "<b>Send Event</> {Tag} <s>to slot</> {Slot}") : LOCTEXT("SendSlotEvent", "Send Event {Tag} to slot {Slot}");
106 Возвращает FText::FormatNamed(Format, TEXT("Tag"), FText::FromString(EventTag.ToString()), TEXT("Slot"), SlotValue)
```

<a id="sym-618973"></a>

## FGameplayInteractionSendSlotEventTask::FGameplayInteractionSendSlotEventTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSendSlotEventTask.h, строка 30 · prototype

```
FGameplayInteractionSendSlotEventTask::FGameplayInteractionSendSlotEventTask()
```

[Разбор связанной реализации](symbols-0619.md#sym-618967)

<a id="sym-618974"></a>

## FGameplayInteractionSendSlotEventTask::GetInstanceDataType

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSendSlotEventTask.h, строка 35 · function

```
const UStruct * FGameplayInteractionSendSlotEventTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-618975"></a>

## FGameplayInteractionSendSlotEventTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSendSlotEventTask.h, строка 37 · prototype

```
bool FGameplayInteractionSendSlotEventTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0619.md#sym-618968)

<a id="sym-618976"></a>

## FGameplayInteractionSendSlotEventTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSendSlotEventTask.h, строка 38 · prototype

```
EStateTreeRunStatus FGameplayInteractionSendSlotEventTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618969)

<a id="sym-618977"></a>

## FGameplayInteractionSendSlotEventTask::ExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSendSlotEventTask.h, строка 39 · prototype

```
void FGameplayInteractionSendSlotEventTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618970)

<a id="sym-618978"></a>

## FGameplayInteractionSendSlotEventTask::Compile

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSendSlotEventTask.h, строка 41 · prototype

```
EDataValidationResult FGameplayInteractionSendSlotEventTask::Compile(UE::StateTree::ICompileNodeContext & Context)
```

[Разбор связанной реализации](symbols-0619.md#sym-618971)

<a id="sym-618979"></a>

## FGameplayInteractionSendSlotEventTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSendSlotEventTask.h, строка 42 · prototype

```
FText FGameplayInteractionSendSlotEventTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618972)

<a id="sym-618980"></a>

## FGameplayInteractionSendSlotEventTask::GetIconName

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSendSlotEventTask.h, строка 43 · function

```
FName FGameplayInteractionSendSlotEventTask::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Event". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FName("StateTreeEditorStyle|Node.Event")
```

<a id="sym-618981"></a>

## FGameplayInteractionSendSlotEventTask::GetIconColor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSendSlotEventTask.h, строка 47 · function

```
FColor FGameplayInteractionSendSlotEventTask::GetIconColor() const
```

AST · строки 47–50

```
49 Возвращает UE::StateTree::Colors::Blue
```

<a id="sym-618982"></a>

## FGameplayInteractionSetSlotEnabledTask::FGameplayInteractionSetSlotEnabledTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSetSlotEnabledTask.cpp, строка 13 · function

```
FGameplayInteractionSetSlotEnabledTask::FGameplayInteractionSetSlotEnabledTask()
```

AST · строки 13–18

```
16 Записывает в bShouldCallTick значение false
17 Записывает в bShouldCopyBoundPropertiesOnTick значение false
```

<a id="sym-618983"></a>

## FGameplayInteractionSetSlotEnabledTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSetSlotEnabledTask.cpp, строка 20 · function

```
bool FGameplayInteractionSetSlotEnabledTask::Link(FStateTreeLinker & Linker)
```

AST · строки 20–28

```
22 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
25 Записывает в bShouldCopyBoundPropertiesOnExitState значение (Modify == EGameplayInteractionTaskModify::OnExitState)
27 Возвращает true
```

<a id="sym-618984"></a>

## FGameplayInteractionSetSlotEnabledTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSetSlotEnabledTask.cpp, строка 30 · function

```
EStateTreeRunStatus FGameplayInteractionSetSlotEnabledTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 30–50

```
32 Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
33 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
35 Если (!InstanceData.TargetSlot.IsValid())
37   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionSetSlotEnabledTask] Expected valid TargetSlot handle."))
38   Возвращает EStateTreeRunStatus::Failed
41 Если (Modify == EGameplayInteractionTaskModify::OnEnterState || Modify == EGameplayInteractionTaskModify::OnEnterStateUndoOnExitState)
43   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionSetSlotEnabledTask] %s slot (%s)."), bEnableSlot ? TEXT("Enable") : TEXT("Disable"), *LexToString(InstanceData.TargetSlot))
46   Записывает в InstanceData.bInitialState значение SmartObjectSubsystem.SetSlotEnabled(InstanceData.TargetSlot, bEnableSlot)
49 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-618985"></a>

## FGameplayInteractionSetSlotEnabledTask::ExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSetSlotEnabledTask.cpp, строка 52 · function

```
void FGameplayInteractionSetSlotEnabledTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 52–85

```
54 Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
55 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
57 Если (!InstanceData.TargetSlot.IsValid())
59   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionSetSlotEnabledTask] Expected valid TargetSlot handle."))
60   Завершает вызов без значения
63 Если (Modify == EGameplayInteractionTaskModify::OnEnterStateUndoOnExitState)
65   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionSetSlotEnabledTask] Undo %s slot (%s)."), bEnableSlot ? TEXT("Enable") : TEXT("Disable"), *LexToString(InstanceData.TargetSlot))
68   Вызывает SmartObjectSubsystem.SetSlotEnabled(InstanceData.TargetSlot, InstanceData.bInitialState)
70 Иначе
72   Объявляет — const bool bLastStateFailed = Transition.CurrentRunStatus == EStateTreeRunStatus::Failed || (bHandleExternalStopAsFailure && Transition.CurrentRunStatus == EStateTreeRunStatus::Stopped);
75   Если (Modify == EGameplayInteractionTaskModify::OnExitState || (bLastStateFailed && Modify == EGameplayInteractionTaskModify::OnExitStateFailed) || (!bLastStateFailed && Modify == EGameplayInteractionTaskModify::OnExitStateSucceeded))
79     Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionSetSlotEnabledTask] %s slot (%s)."), bEnableSlot ? TEXT("Enable") : TEXT("Disable"), *LexToString(InstanceData.TargetSlot))
82     Вызывает SmartObjectSubsystem.SetSlotEnabled(InstanceData.TargetSlot, bEnableSlot)
```

<a id="sym-618986"></a>

## FGameplayInteractionSetSlotEnabledTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSetSlotEnabledTask.cpp, строка 88 · function

```
FText FGameplayInteractionSetSlotEnabledTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 88–109

```
90 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
91 Вызывает check(InstanceData)
94 Объявляет — FText SlotValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, TargetSlot)), Formatting);
95 Если (SlotValue.IsEmpty())
97   Записывает в SlotValue значение LOCTEXT("None", "None")
100 Объявляет — const FText StateValue = bEnableSlot ? LOCTEXT("Enable", "Enable") : LOCTEXT("Disable", "Disable");
102 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("SetSlotEnabledRich", "<b>{EnableOrDisable} Slot</> {Slot}") : LOCTEXT("SetSlotEnabled", "{EnableOrDisable} Slot {Slot}");
106 Возвращает FText::FormatNamed(Format, TEXT("EnableOrDisable"), StateValue, TEXT("Slot"), SlotValue)
```

<a id="sym-618987"></a>

## FGameplayInteractionSetSlotEnabledTask::FGameplayInteractionSetSlotEnabledTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSetSlotEnabledTask.h, строка 34 · prototype

```
FGameplayInteractionSetSlotEnabledTask::FGameplayInteractionSetSlotEnabledTask()
```

[Разбор связанной реализации](symbols-0619.md#sym-618982)

<a id="sym-618988"></a>

## FGameplayInteractionSetSlotEnabledTask::GetInstanceDataType

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSetSlotEnabledTask.h, строка 39 · function

```
const UStruct * FGameplayInteractionSetSlotEnabledTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-618989"></a>

## FGameplayInteractionSetSlotEnabledTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSetSlotEnabledTask.h, строка 41 · prototype

```
bool FGameplayInteractionSetSlotEnabledTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0619.md#sym-618983)

<a id="sym-618990"></a>

## FGameplayInteractionSetSlotEnabledTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSetSlotEnabledTask.h, строка 42 · prototype

```
EStateTreeRunStatus FGameplayInteractionSetSlotEnabledTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618984)

<a id="sym-618991"></a>

## FGameplayInteractionSetSlotEnabledTask::ExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSetSlotEnabledTask.h, строка 43 · prototype

```
void FGameplayInteractionSetSlotEnabledTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618985)

<a id="sym-618992"></a>

## FGameplayInteractionSetSlotEnabledTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSetSlotEnabledTask.h, строка 45 · prototype

```
FText FGameplayInteractionSetSlotEnabledTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618986)

<a id="sym-618993"></a>

## FGameplayInteractionSetSlotEnabledTask::GetIconName

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSetSlotEnabledTask.h, строка 46 · function

```
FName FGameplayInteractionSetSlotEnabledTask::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.EnableDisable". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FName("StateTreeEditorStyle|Node.EnableDisable")
```

<a id="sym-618994"></a>

## FGameplayInteractionSetSlotEnabledTask::GetIconColor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSetSlotEnabledTask.h, строка 50 · function

```
FColor FGameplayInteractionSetSlotEnabledTask::GetIconColor() const
```

AST · строки 50–53

```
52 Возвращает UE::StateTree::Colors::Blue
```

<a id="sym-618995"></a>

## FGameplayInteractionSyncSlotTagStateTask::FGameplayInteractionSyncSlotTagStateTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.cpp, строка 14 · function

```
FGameplayInteractionSyncSlotTagStateTask::FGameplayInteractionSyncSlotTagStateTask()
```

AST · строки 14–21

```
17 Записывает в bShouldCallTick значение false
19 Записывает в bShouldCopyBoundPropertiesOnTick значение false
20 Записывает в bShouldCopyBoundPropertiesOnExitState значение false
```

<a id="sym-618996"></a>

## FGameplayInteractionSyncSlotTagStateTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.cpp, строка 23 · function

```
bool FGameplayInteractionSyncSlotTagStateTask::Link(FStateTreeLinker & Linker)
```

AST · строки 23–27

```
25 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
26 Возвращает true
```

<a id="sym-618997"></a>

## FGameplayInteractionSyncSlotTagStateTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.cpp, строка 29 · function

```
EStateTreeRunStatus FGameplayInteractionSyncSlotTagStateTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 29–99

```
31 Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
32 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
34 Вызывает InstanceData.OnEventHandle.Reset()
36 Если (!InstanceData.TargetSlot.IsValid())
38   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionSyncSlotTagStateTask] Expected valid TargetSlot handle."))
39   Возвращает EStateTreeRunStatus::Failed
42 Объявляет — FOnSmartObjectEvent* OnEventDelegate = SmartObjectSubsystem.GetSlotEventDelegate(InstanceData.TargetSlot);
43 Если (OnEventDelegate == nullptr)
45   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionSyncSlotTagStateTask] Expected to find event delegate for the slot."))
46   Возвращает EStateTreeRunStatus::Failed
51 Объявляет — bool bHasTagToMonitor = false;
52 Объявляет — const bool bValidSlotView = SmartObjectSubsystem.ReadSlotData(InstanceData.TargetSlot , [this, &InstanceData, &bHasTagToMonitor](const FConstSmartObjectSlotView& SlotView) { InstanceData.bBreakSignalled = false; bHasTagToMonitor = SlotView.GetTags().HasTag(TagToMonitor); });
59 Если (!bValidSlotView)
61   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionSyncSlotTagStateTask] Expected valid slot view."))
62   Возвращает EStateTreeRunStatus::Failed
65 Если (!bHasTagToMonitor)
67   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionSyncSlotTagStateTask] Sync state (initial): [%s] -> Event %s"), *TagToMonitor.ToString(), *BreakEventTag.ToString())
70   Вызывает Context.SendEvent(BreakEventTag)
71   Вызывает SmartObjectSubsystem.SendSlotEvent(InstanceData.TargetSlot, BreakEventTag)
72   Записывает в InstanceData.bBreakSignalled значение true
75 Если (!InstanceData.bBreakSignalled)
77   Записывает в InstanceData.OnEventHandle значение OnEventDelegate->AddLambda([TargetSlot = InstanceData.TargetSlot, this, InstanceDataRef = Context.GetInstanceDataStructRef(*this), SmartObjectSubsystem = &SmartObjectSubsystem, WeakExecutionContext = Context.MakeWeakExecutionContext()](const FSmartObjectEventData& Data) mutable { if (TargetSlot == Data.SlotHandle && Data.Reason == ESmartObjectChangeReason::OnTagRemoved) { check(InstanceDataRef.IsValid()); if (FInstanceDataType* InstanceData = InstanceDataRef.GetPtr()) { if (!InstanceData->bBreakSignalled && Data.Tag.MatchesTag(TagToMonitor)) { UE_VLOG_UELOG(WeakExecutionContext.GetOwner().Get(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionSyncSlotTagStateTask] Sync state: [%s] -> Event %s"), *TagToMonitor.ToString(), *BreakEventTag.ToString()); SmartObjectSubsystem->SendSlotEvent(InstanceData->TargetSlot, BreakEventTag); WeakExecutionContext.SendEvent(BreakEventTag); InstanceData->bBreakSignalled = true; } } } })
98 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-618998"></a>

## FGameplayInteractionSyncSlotTagStateTask::EnterState::__anonee56eaed0102

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.cpp, строка 54 · function

```
FGameplayInteractionSyncSlotTagStateTask::EnterState::__anonee56eaed0102(const FConstSmartObjectSlotView& SlotView)
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — [this, &InstanceData, &bHasTagToMonitor]
55 Записывает в InstanceData.bBreakSignalled значение false
56 Записывает в bHasTagToMonitor значение SlotView.GetTags().HasTag(TagToMonitor)
```

<a id="sym-618999"></a>

## FGameplayInteractionSyncSlotTagStateTask::EnterState::__anonee56eaed0202

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.cpp, строка 78 · function

```
FGameplayInteractionSyncSlotTagStateTask::EnterState::__anonee56eaed0202(const FSmartObjectEventData& Data)
```

Лямбда AST · строки 78–95

```
77 Захват лямбды — [TargetSlot = InstanceData.TargetSlot, this, InstanceDataRef = Context.GetInstanceDataStructRef(*this), SmartObjectSubsystem = &SmartObjectSubsystem, WeakExecutionContext = Context.MakeWeakExecutionContext()]
79 Если (TargetSlot == Data.SlotHandle && Data.Reason == ESmartObjectChangeReason::OnTagRemoved)
82   Вызывает check(InstanceDataRef.IsValid())
83   Если (FInstanceDataType* InstanceData = InstanceDataRef.GetPtr())
85     Если (!InstanceData->bBreakSignalled && Data.Tag.MatchesTag(TagToMonitor))
87       Вызывает UE_VLOG_UELOG(WeakExecutionContext.GetOwner().Get(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionSyncSlotTagStateTask] Sync state: [%s] -> Event %s"), *TagToMonitor.ToString(), *BreakEventTag.ToString())
89       Вызывает SmartObjectSubsystem->SendSlotEvent(InstanceData->TargetSlot, BreakEventTag)
90       Вызывает WeakExecutionContext.SendEvent(BreakEventTag)
91       Записывает в InstanceData->bBreakSignalled значение true
```

<a id="sym-619000"></a>

## FGameplayInteractionSyncSlotTagStateTask::ExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.cpp, строка 101 · function

```
void FGameplayInteractionSyncSlotTagStateTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 101–121

```
103 Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
104 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
106 Если (InstanceData.OnEventHandle.IsValid())
108   Если (FOnSmartObjectEvent* OnEventDelegate = SmartObjectSubsystem.GetSlotEventDelegate(InstanceData.TargetSlot))
110     Вызывает OnEventDelegate->Remove(InstanceData.OnEventHandle)
113 Вызывает InstanceData.OnEventHandle.Reset()
115 Если (!InstanceData.bBreakSignalled)
117   Вызывает Context.SendEvent(BreakEventTag)
118   Вызывает SmartObjectSubsystem.SendSlotEvent(InstanceData.TargetSlot, BreakEventTag)
119   Записывает в InstanceData.bBreakSignalled значение true
```

