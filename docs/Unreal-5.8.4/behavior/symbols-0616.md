# Записи 615001–616000

[По модулям](README.md) · [Предыдущий том](symbols-0615.md) · [Следующий том](symbols-0617.md)

<a id="sym-615001"></a>

## FGameplayTagCountContainer::NetDeltaSerialize::__anon413f8c200202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 721 · function

```
FGameplayTagCountContainer::NetDeltaSerialize::__anon413f8c200202(const FGameplayTagCountItem& ExistingItem)
```

Лямбда AST · строки 721–723

```
720 Захват лямбды — [&UpdatedItem]
722 Возвращает ExistingItem.Tag == UpdatedItem.Tag
```

<a id="sym-615002"></a>

## FGameplayTagCountContainer::SetOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 739 · function

```
void FGameplayTagCountContainer::SetOwner(UAbilitySystemComponent * ASC)
```

Выполняет присваивание Owner из ASC. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 739–742

```
741 Записывает в Owner значение ASC
```

<a id="sym-615003"></a>

## FGameplayTagCountContainer::Notify_StackCountChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 744 · function

```
void FGameplayTagCountContainer::Notify_StackCountChange(const FGameplayTag & Tag)
```

AST · строки 744–760

```
749 Объявляет — FGameplayTagContainer TagAndParentsContainer = Tag.GetGameplayTagParents();
750 Цикл — for (auto CompleteTagIt = TagAndParentsContainer.CreateConstIterator(); CompleteTagIt; ++CompleteTagIt)
752   Объявляет — const FGameplayTag& CurTag = *CompleteTagIt;
753   Объявляет — FDelegateInfo* DelegateInfo = GameplayTagEventMap.Find(CurTag);
754   Если (DelegateInfo)
756     Объявляет — int32 TagCount = GameplayTagCountMap.FindOrAdd(CurTag);
757     Вызывает DelegateInfo->OnAnyChange.Broadcast(CurTag, TagCount)
```

<a id="sym-615004"></a>

## FGameplayTagCountContainer::RegisterGameplayTagEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 762 · function

```
FOnGameplayEffectTagCountChanged & FGameplayTagCountContainer::RegisterGameplayTagEvent(const FGameplayTag & Tag,EGameplayTagEventType::Type EventType)
```

Границы Ctags · строки 762–772

```
764 Объявляет — FDelegateInfo& Info = GameplayTagEventMap.FindOrAdd(Tag);
766 Если (EventType == EGameplayTagEventType::NewOrRemoved)
768   Возвращает Info.OnNewOrRemove
771 Возвращает Info.OnAnyChange
```

<a id="sym-615005"></a>

## FGameplayTagCountContainer::Reset

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 774 · function

```
void FGameplayTagCountContainer::Reset(bool bResetCallbacks)
```

AST · строки 774–783

```
776 Вызывает GameplayTagCountMap.Reset()
778 Если (bResetCallbacks)
780   Вызывает GameplayTagEventMap.Reset()
781   Вызывает OnAnyTagChangeDelegate.Clear()
```

<a id="sym-615006"></a>

## FGameplayTagCountContainer::UpdateExplicitTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 785 · function

```
bool FGameplayTagCountContainer::UpdateExplicitTags(const FGameplayTag & Tag,const int32 CountDelta,const bool bDeferParentTagsOnRemove,EGameplayTagReplicationState TagRepState)
```

AST · строки 785–845

```
787 Объявляет — int32 TagCountIndex = Items.Find(Tag);
789 Если (TagCountIndex != INDEX_NONE)
791   Объявляет — FGameplayTagCountItem& TagCountItem = Items[TagCountIndex];
792   Объявляет — const bool RepTypeMatch = TagCountItem.ReplicationState == TagRepState;
793   Если (!RepTypeMatch && CountDelta > 0)
796     Если (Owner && Owner->GetOwnerRole() != ROLE_Authority && TagCountItem.ReplicationState == EGameplayTagReplicationState::None)
798       Вызывает ABILITY_LOG(Warning, TEXT("Attempting to predict %s tag addition, but potentially non-replicated tag already exists"), *Tag.ToString())
801     Иначе
801       Если (Owner && Owner->GetOwnerRole() == ROLE_Authority && TagCountItem.ReplicationState > EGameplayTagReplicationState::None)
803         Вызывает ABILITY_LOG(Warning, TEXT("Trying to change existing tag \"%s\" replication state from \"%s\" to \"%s\""), *Tag.ToString(), *UEnum::GetDisplayValueAsText(TagCountItem.ReplicationState).ToString(), *UEnum::GetDisplayValueAsText(TagRepState).ToString())
807     Записывает в TagCountItem.ReplicationState значение TagRepState > TagCountItem.ReplicationState ? TagRepState : TagCountItem.ReplicationState
808     Записывает в TagRepState значение TagCountItem.ReplicationState
810   Если (!UE::Net::ShouldUseIrisReplication() || (UE::Net::ShouldUseIrisReplication() && CVarReplicateTagCountContainerWithIris.GetValueOnAnyThread()))
813     Если (Owner && Owner->GetOwnerRole() != ROLE_Authority && CountDelta > 0 && TagCountItem.ReplicationState == EGameplayTagReplicationState::TagOnly)
815       Записывает в TagCountItem.Count значение 1
817     Иначе
819       Обновляет TagCountItem.Count операцией += с CountDelta
822   Иначе
824     Обновляет TagCountItem.Count операцией += с CountDelta
827   Если (TagCountItem.Count <= 0)
829     Вызывает Items.RemoveAtSwap(TagCountIndex)
830     Вызывает ExplicitTags.RemoveTag(Tag, bDeferParentTagsOnRemove)
833 Иначе
833   Если (CountDelta > 0)
835     Вызывает Items.Add(FGameplayTagCountItem(Tag, CountDelta, TagRepState))
836     Вызывает ExplicitTags.AddTag(Tag)
838   Иначе
840     Вызывает ABILITY_LOG(Verbose, TEXT("Attempted to remove tag: %s from tag count container, but it is not explicitly in the container!"), *Tag.ToString())
841     Возвращает false
844 Возвращает true
```

<a id="sym-615007"></a>

## FGameplayTagCountContainer::GatherTagChangeDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 847 · function

```
bool FGameplayTagCountContainer::GatherTagChangeDelegates(const FGameplayTag & Tag,const int32 CountDelta,TArray<FDeferredTagChangeDelegate> & TagChangeDelegates,EGameplayTagReplicationState TagRepState)
```

AST · строки 847–902

```
850 Объявляет — FGameplayTagContainer TagAndParentsContainer = Tag.GetGameplayTagParents();
851 Объявляет — bool CreatedSignificantChange = false;
852 Цикл — for (auto CompleteTagIt = TagAndParentsContainer.CreateConstIterator(); CompleteTagIt; ++CompleteTagIt)
854   Объявляет — const FGameplayTag& CurTag = *CompleteTagIt;
857   Объявляет — int32& TagCountRef = GameplayTagCountMap.FindOrAdd(CurTag);
859   Объявляет — const int32 OldCount = TagCountRef;
861   Объявляет — const bool UsingCountContainerRep = !UE::Net::ShouldUseIrisReplication() || (UE::Net::ShouldUseIrisReplication() && CVarReplicateTagCountContainerWithIris.GetValueOnAnyThread());
862   Объявляет — const bool ClampTagOnlyCount = UsingCountContainerRep && Owner && Owner->GetOwnerRole() != ROLE_Authority && CountDelta > 0 && TagRepState == EGameplayTagReplicationState::TagOnly;
865   Объявляет — int32 NewTagCount = FMath::Max(OldCount + CountDelta, 0);
867   Записывает в TagCountRef значение ClampTagOnlyCount ? FMath::Min(NewTagCount, 1) : NewTagCount
870   Объявляет — const bool SignificantChange = (OldCount == 0 || NewTagCount == 0);
871   Обновляет CreatedSignificantChange операцией |= с SignificantChange
872   Если (SignificantChange)
874     Вызывает TagChangeDelegates.AddDefaulted()
875     Вызывает TagChangeDelegates.Last().BindLambda([Delegate = OnAnyTagChangeDelegate, CurTag, TagCountRef]() { Delegate.Broadcast(CurTag, TagCountRef); })
881   Объявляет — FDelegateInfo* DelegateInfo = GameplayTagEventMap.Find(CurTag);
882   Если (DelegateInfo)
884     Вызывает TagChangeDelegates.AddDefaulted()
885     Вызывает TagChangeDelegates.Last().BindLambda([Delegate = DelegateInfo->OnAnyChange, CurTag, TagCountRef]() { Delegate.Broadcast(CurTag, TagCountRef); })
890     Если (SignificantChange)
892       Вызывает TagChangeDelegates.AddDefaulted()
893       Вызывает TagChangeDelegates.Last().BindLambda([Delegate = DelegateInfo->OnNewOrRemove, CurTag, TagCountRef]() { Delegate.Broadcast(CurTag, TagCountRef); })
901 Возвращает CreatedSignificantChange
```

<a id="sym-615008"></a>

## FGameplayTagCountContainer::GatherTagChangeDelegates::__anon413f8c200302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 876 · function

```
FGameplayTagCountContainer::GatherTagChangeDelegates::__anon413f8c200302()
```

Лямбда AST · строки 876–878

```
875 Захват лямбды — [Delegate = OnAnyTagChangeDelegate, CurTag, TagCountRef]
877 Вызывает Delegate.Broadcast(CurTag, TagCountRef)
```

<a id="sym-615009"></a>

## FGameplayTagCountContainer::GatherTagChangeDelegates::__anon413f8c200402

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 886 · function

```
FGameplayTagCountContainer::GatherTagChangeDelegates::__anon413f8c200402()
```

Лямбда AST · строки 886–888

```
885 Захват лямбды — [Delegate = DelegateInfo->OnAnyChange, CurTag, TagCountRef]
887 Вызывает Delegate.Broadcast(CurTag, TagCountRef)
```

<a id="sym-615010"></a>

## FGameplayTagCountContainer::GatherTagChangeDelegates::__anon413f8c200502

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 894 · function

```
FGameplayTagCountContainer::GatherTagChangeDelegates::__anon413f8c200502()
```

Лямбда AST · строки 894–896

```
893 Захват лямбды — [Delegate = DelegateInfo->OnNewOrRemove, CurTag, TagCountRef]
895 Вызывает Delegate.Broadcast(CurTag, TagCountRef)
```

<a id="sym-615011"></a>

## FGameplayTagCountContainer::UpdateTagMap_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 904 · function

```
bool FGameplayTagCountContainer::UpdateTagMap_Internal(const FGameplayTag & Tag,int32 CountDelta,EGameplayTagReplicationState TagRepState)
```

AST · строки 904–929

```
906 Если (!ensureMsgf(Tag.IsValid(), TEXT("FGameplayTagCountContainer attempted to update tag map with an invalid Tag (None)!")))
908   Возвращает false
911 Если (!ensureMsgf(CountDelta != 0, TEXT("FGameplayTagCountContainer Modifying tag count by 0 for tag %s"), *Tag.ToString()))
913   Возвращает false
916 Если (!UpdateExplicitTags(Tag, CountDelta, false, TagRepState))
918   Возвращает false
921 Объявляет — TArray<FDeferredTagChangeDelegate> DeferredTagChangeDelegates;
922 Объявляет — bool bSignificantChange = GatherTagChangeDelegates(Tag, CountDelta, DeferredTagChangeDelegates, TagRepState);
923 Перебор — for (FDeferredTagChangeDelegate& Delegate : DeferredTagChangeDelegates)
925   Вызывает Delegate.Execute()
928 Возвращает bSignificantChange
```

<a id="sym-615012"></a>

## FGameplayTagCountContainer::UpdateTagMapDeferredParentRemoval_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 931 · function

```
bool FGameplayTagCountContainer::UpdateTagMapDeferredParentRemoval_Internal(const FGameplayTag & Tag,int32 CountDelta,TArray<FDeferredTagChangeDelegate> & DeferredTagChangeDelegates,EGameplayTagReplicationState TagRepState)
```

AST · строки 931–939

```
933 Если (!UpdateExplicitTags(Tag, CountDelta, true, TagRepState))
935   Возвращает false
938 Возвращает GatherTagChangeDelegates(Tag, CountDelta, DeferredTagChangeDelegates, TagRepState)
```

<a id="sym-615013"></a>

## FGameplayTagBlueprintPropertyMap::FGameplayTagBlueprintPropertyMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 941 · function

```
FGameplayTagBlueprintPropertyMap::FGameplayTagBlueprintPropertyMap()
```

AST · строки 941–943

```
942 Пустое тело функции.
```

<a id="sym-615014"></a>

## FGameplayTagBlueprintPropertyMap::FGameplayTagBlueprintPropertyMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 945 · function

```
FGameplayTagBlueprintPropertyMap::FGameplayTagBlueprintPropertyMap(const FGameplayTagBlueprintPropertyMap & Other)
```

AST · строки 945–949

```
947 Вызывает ensureMsgf(Other.CachedOwner.IsExplicitlyNull(), TEXT("FGameplayTagBlueprintPropertyMap cannot be used inside an array or other container that is copied after register!"))
948 Записывает в PropertyMappings значение Other.PropertyMappings
```

<a id="sym-615015"></a>

## FGameplayTagBlueprintPropertyMap::~FGameplayTagBlueprintPropertyMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 951 · function

```
FGameplayTagBlueprintPropertyMap::~FGameplayTagBlueprintPropertyMap()
```

Передаёт управление Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 951–954

```
953 Вызывает Unregister()
```

<a id="sym-615016"></a>

## FGameplayTagBlueprintPropertyMap::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 957 · function

```
EDataValidationResult FGameplayTagBlueprintPropertyMap::IsDataValid(const UObject * Owner,FDataValidationContext & Context) const
```

AST · строки 957–993

```
959 Объявляет — UClass* OwnerClass = ((Owner != nullptr) ? Owner->GetClass() : nullptr);
960 Если (!OwnerClass)
962   Вызывает ABILITY_LOG(Error, TEXT("FGameplayTagBlueprintPropertyMap: IsDataValid() called with an invalid Owner."))
963   Возвращает EDataValidationResult::Invalid
966 Перебор — for (const FGameplayTagBlueprintPropertyMapping& Mapping : PropertyMappings)
968   Если (!Mapping.TagToMap.IsValid())
970     Вызывает Context.AddError(FText::Format(LOCTEXT("GameplayTagBlueprintPropertyMap_BadTag", "The gameplay tag [{0}] for property [{1}] is empty or invalid."), FText::AsCultureInvariant(Mapping.TagToMap.ToString()), FText::FromName(Mapping.PropertyName)))
975   Если (FProperty* Property = OwnerClass->FindPropertyByName(Mapping.PropertyName))
977     Если (!IsPropertyTypeValid(Property))
979       Вызывает Context.AddError(FText::Format(LOCTEXT("GameplayTagBlueprintPropertyMap_BadType", "The property [{0}] for gameplay tag [{1}] is not a supported type.  Supported types are: integer, float, and boolean."), FText::FromName(Mapping.PropertyName), FText::AsCultureInvariant(Mapping.TagToMap.ToString())))
984   Иначе
986     Вызывает Context.AddError(FText::Format(LOCTEXT("GameplayTagBlueprintPropertyMap_MissingProperty", "The property [{0}] for gameplay tag [{1}] could not be found."), FText::FromName(Mapping.PropertyName), FText::AsCultureInvariant(Mapping.TagToMap.ToString())))
992 Возвращает ((Context.GetNumErrors() > 0) ? EDataValidationResult::Invalid : EDataValidationResult::Valid)
```

<a id="sym-615017"></a>

## FGameplayTagBlueprintPropertyMap::Initialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 996 · function

```
void FGameplayTagBlueprintPropertyMap::Initialize(UObject * Owner,UAbilitySystemComponent * ASC)
```

AST · строки 996–1049

```
998 Объявляет — UClass* OwnerClass = (Owner ? Owner->GetClass() : nullptr);
999 Если (!OwnerClass)
1001   Вызывает ABILITY_LOG(Error, TEXT("FGameplayTagBlueprintPropertyMap: Initialize() called with an invalid Owner."))
1002   Завершает вызов без значения
1005 Если (!ASC)
1007   Вызывает ABILITY_LOG(Error, TEXT("FGameplayTagBlueprintPropertyMap: Initialize() called with an invalid AbilitySystemComponent."))
1008   Завершает вызов без значения
1011 Если ((CachedOwner == Owner) && (CachedASC == ASC))
1014   Завершает вызов без значения
1017 Если (CachedOwner.IsValid())
1019   Вызывает Unregister()
1022 Записывает в CachedOwner значение Owner
1023 Записывает в CachedASC значение ASC
1025 Объявляет — FOnGameplayEffectTagCountChanged::FDelegate Delegate = FOnGameplayEffectTagCountChanged::FDelegate::CreateRaw(this, &FGameplayTagBlueprintPropertyMap::GameplayTagEventCallback, CachedOwner);
1028 Цикл — for (int32 MappingIndex = (PropertyMappings.Num() - 1); MappingIndex >= 0; --MappingIndex)
1030   Объявляет — FGameplayTagBlueprintPropertyMapping& Mapping = PropertyMappings[MappingIndex];
1032   Если (Mapping.TagToMap.IsValid())
1034     Объявляет — FProperty* Property = OwnerClass->FindPropertyByName(Mapping.PropertyName);
1035     Если (Property && IsPropertyTypeValid(Property))
1037       Записывает в Mapping.PropertyToEdit значение Property
1038       Записывает в Mapping.DelegateHandle значение ASC->RegisterAndCallGameplayTagEvent(Mapping.TagToMap, Delegate, GetGameplayTagEventType(Property))
1039       Переходит к следующей итерации — continue;
1044   Вызывает ABILITY_LOG(Error, TEXT("FGameplayTagBlueprintPropertyMap: Removing invalid GameplayTagBlueprintPropertyMapping [Index: %d, Tag:%s, Property:%s] for [%s]."), MappingIndex, *Mapping.TagToMap.ToString(), *Mapping.PropertyName.ToString(), *GetNameSafe(Owner))
1047   Вызывает PropertyMappings.RemoveAtSwap(MappingIndex, EAllowShrinking::No)
```

<a id="sym-615018"></a>

## FGameplayTagBlueprintPropertyMap::Unregister

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1051 · function

```
void FGameplayTagBlueprintPropertyMap::Unregister()
```

AST · строки 1051–1069

```
1053 Если (UAbilitySystemComponent* ASC = CachedASC.Get())
1055   Перебор — for (FGameplayTagBlueprintPropertyMapping& Mapping : PropertyMappings)
1057     Если (Mapping.PropertyToEdit.Get() && Mapping.TagToMap.IsValid())
1059       Вызывает ASC->UnregisterGameplayTagEvent(Mapping.DelegateHandle, Mapping.TagToMap, GetGameplayTagEventType(Mapping.PropertyToEdit.Get()))
1062     Записывает в Mapping.PropertyToEdit значение nullptr
1063     Вызывает Mapping.DelegateHandle.Reset()
1067 Записывает в CachedOwner значение nullptr
1068 Записывает в CachedASC значение nullptr
```

<a id="sym-615019"></a>

## FGameplayTagBlueprintPropertyMap::GameplayTagEventCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1071 · function

```
void FGameplayTagBlueprintPropertyMap::GameplayTagEventCallback(const FGameplayTag Tag,int32 NewCount,TWeakObjectPtr<UObject> RegisteredOwner)
```

AST · строки 1071–1113

```
1073 Если (!RegisteredOwner.IsValid() || !CachedOwner.IsValid())
1075   Вызывает ABILITY_LOG(Warning, TEXT("FGameplayTagBlueprintPropertyMap::GameplayTagEventCallback called with corrupted RegisteredOwner or corrupted CachedOwner!"))
1076   Завершает вызов без значения
1080 Если (!ensure(RegisteredOwner.HasSameIndexAndSerialNumber(CachedOwner)))
1082   Вызывает ABILITY_LOG(Error, TEXT("FGameplayTagBlueprintPropertyMap::GameplayTagEventCallback called with corrupted Owner!"))
1083   Завершает вызов без значения
1086 Объявляет — UObject* Owner = CachedOwner.Get();
1087 Если (!Owner)
1089   Вызывает ABILITY_LOG(Warning, TEXT("FGameplayTagBlueprintPropertyMap::GameplayTagEventCallback has an invalid Owner."))
1090   Завершает вызов без значения
1093 Объявляет — FGameplayTagBlueprintPropertyMapping* Mapping = PropertyMappings.FindByPredicate([Tag](const FGameplayTagBlueprintPropertyMapping& Test) { return (Tag == Test.TagToMap); });
1098 Если (Mapping && Mapping->PropertyToEdit.Get())
1100   Если (const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(Mapping->PropertyToEdit.Get()))
1102     Вызывает BoolProperty->SetPropertyValue_InContainer(Owner, NewCount > 0)
1104   Иначе
1104     Если (const FIntProperty* IntProperty = CastField<const FIntProperty>(Mapping->PropertyToEdit.Get()))
1106       Вызывает IntProperty->SetPropertyValue_InContainer(Owner, NewCount)
1108     Иначе
1108       Если (const FFloatProperty* FloatProperty = CastField<const FFloatProperty>(Mapping->PropertyToEdit.Get()))
1110         Вызывает FloatProperty->SetPropertyValue_InContainer(Owner, (float)NewCount)
```

<a id="sym-615020"></a>

## FGameplayTagBlueprintPropertyMap::GameplayTagEventCallback::__anon413f8c200602

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1094 · function

```
FGameplayTagBlueprintPropertyMap::GameplayTagEventCallback::__anon413f8c200602(const FGameplayTagBlueprintPropertyMapping& Test)
```

Лямбда AST · строки 1094–1096

```
1093 Захват лямбды — [Tag]
1095 Возвращает (Tag == Test.TagToMap)
```

<a id="sym-615021"></a>

## FGameplayTagBlueprintPropertyMap::ApplyCurrentTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1115 · function

```
void FGameplayTagBlueprintPropertyMap::ApplyCurrentTags()
```

AST · строки 1115–1151

```
1117 Объявляет — UObject* Owner = CachedOwner.Get();
1118 Если (!Owner)
1120   Вызывает ABILITY_LOG(Warning, TEXT("FGameplayTagBlueprintPropertyMap::ApplyCurrentTags called with an invalid Owner."))
1121   Завершает вызов без значения
1124 Объявляет — UAbilitySystemComponent* ASC = CachedASC.Get();
1125 Если (!ASC)
1127   Вызывает ABILITY_LOG(Warning, TEXT("FGameplayTagBlueprintPropertyMap::ApplyCurrentTags called with an invalid AbilitySystemComponent."))
1128   Завершает вызов без значения
1131 Перебор — for (FGameplayTagBlueprintPropertyMapping& Mapping : PropertyMappings)
1133   Если (Mapping.PropertyToEdit.Get() && Mapping.TagToMap.IsValid())
1135     Объявляет — int32 NewCount = ASC->GetTagCount(Mapping.TagToMap);
1137     Если (const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(Mapping.PropertyToEdit.Get()))
1139       Вызывает BoolProperty->SetPropertyValue_InContainer(Owner, NewCount > 0)
1141     Иначе
1141       Если (const FIntProperty* IntProperty = CastField<const FIntProperty>(Mapping.PropertyToEdit.Get()))
1143         Вызывает IntProperty->SetPropertyValue_InContainer(Owner, NewCount)
1145       Иначе
1145         Если (const FFloatProperty* FloatProperty = CastField<const FFloatProperty>(Mapping.PropertyToEdit.Get()))
1147           Вызывает FloatProperty->SetPropertyValue_InContainer(Owner, (float)NewCount)
```

<a id="sym-615022"></a>

## FGameplayTagBlueprintPropertyMap::IsPropertyTypeValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1153 · function

```
bool FGameplayTagBlueprintPropertyMap::IsPropertyTypeValid(const FProperty * Property) const
```

AST · строки 1153–1157

```
1155 Вызывает check(Property)
1156 Возвращает (Property->IsA<FBoolProperty>() || Property->IsA<FIntProperty>() || Property->IsA<FFloatProperty>())
```

<a id="sym-615023"></a>

## FGameplayTagBlueprintPropertyMap::GetGameplayTagEventType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1159 · function

```
EGameplayTagEventType::Type FGameplayTagBlueprintPropertyMap::GetGameplayTagEventType(const FProperty * Property) const
```

AST · строки 1159–1163

```
1161 Вызывает check(Property)
1162 Возвращает (Property->IsA(FBoolProperty::StaticClass()) ? EGameplayTagEventType::NewOrRemoved : EGameplayTagEventType::AnyCountChange)
```

<a id="sym-615024"></a>

## FGameplayTagRequirements::RequirementsMet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1165 · function

```
bool FGameplayTagRequirements::RequirementsMet(const FGameplayTagContainer & Container) const
```

AST · строки 1165–1172

```
1167 Объявляет — const bool bHasRequired = Container.HasAll(RequireTags);
1168 Объявляет — const bool bHasIgnored = Container.HasAny(IgnoreTags);
1169 Объявляет — const bool bMatchQuery = TagQuery.IsEmpty() || TagQuery.Matches(Container);
1171 Возвращает bHasRequired && !bHasIgnored && bMatchQuery
```

<a id="sym-615025"></a>

## FGameplayTagRequirements::IsEmpty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1174 · function

```
bool FGameplayTagRequirements::IsEmpty() const
```

AST · строки 1174–1177

```
1176 Возвращает (RequireTags.Num() == 0 && IgnoreTags.Num() == 0 && TagQuery.IsEmpty())
```

<a id="sym-615026"></a>

## FGameplayTagRequirements::ToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1179 · function

```
FString FGameplayTagRequirements::ToString() const
```

AST · строки 1179–1197

```
1181 Объявляет — FString Str;
1183 Если (RequireTags.Num() > 0)
1185   Обновляет Str операцией += с FString::Printf(TEXT("require: %s "), *RequireTags.ToStringSimple())
1187 Если (IgnoreTags.Num() >0)
1189   Обновляет Str операцией += с FString::Printf(TEXT("ignore: %s "), *IgnoreTags.ToStringSimple())
1191 Если (!TagQuery.IsEmpty())
1193   Обновляет Str операцией += с TagQuery.GetDescription()
1196 Возвращает Str
```

<a id="sym-615027"></a>

## FGameplayTagRequirements::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1199 · function

```
bool FGameplayTagRequirements::operator ==(const FGameplayTagRequirements & Other) const
```

AST · строки 1199–1202

```
1201 Возвращает RequireTags == Other.RequireTags && IgnoreTags == Other.IgnoreTags && TagQuery == Other.TagQuery
```

<a id="sym-615028"></a>

## FGameplayTagRequirements::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1204 · function

```
bool FGameplayTagRequirements::operator !=(const FGameplayTagRequirements & Other) const
```

AST · строки 1204–1207

```
1206 Возвращает !(*this == Other)
```

<a id="sym-615029"></a>

## FGameplayTagRequirements::ConvertTagFieldsToTagQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1209 · function

```
FGameplayTagQuery FGameplayTagRequirements::ConvertTagFieldsToTagQuery() const
```

AST · строки 1209–1239

```
1211 Объявляет — const bool bHasRequireTags = !RequireTags.IsEmpty();
1212 Объявляет — const bool bHasIgnoreTags = !IgnoreTags.IsEmpty();
1214 Если (!bHasIgnoreTags && !bHasRequireTags)
1216   Возвращает FGameplayTagQuery{}
1220 Объявляет — FGameplayTagQueryExpression RequiredTagsQueryExpression = FGameplayTagQueryExpression().AllTagsMatch().AddTags(RequireTags);
1221 Объявляет — FGameplayTagQueryExpression IgnoreTagsQueryExpression = FGameplayTagQueryExpression().NoTagsMatch().AddTags(IgnoreTags);
1223 Объявляет — FGameplayTagQueryExpression RootQueryExpression;
1224 Если (bHasRequireTags && bHasIgnoreTags)
1226   Записывает в RootQueryExpression значение FGameplayTagQueryExpression().AllExprMatch().AddExpr(RequiredTagsQueryExpression).AddExpr(IgnoreTagsQueryExpression)
1228 Иначе
1228   Если (bHasRequireTags)
1230     Записывает в RootQueryExpression значение RequiredTagsQueryExpression
1232   Иначе
1234     Записывает в RootQueryExpression значение IgnoreTagsQueryExpression
1238 Возвращает FGameplayTagQuery::BuildQuery(RootQueryExpression)
```

<a id="sym-615030"></a>

## FActiveGameplayEffectsContainer::PrintAllGameplayEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1241 · function

```
void FActiveGameplayEffectsContainer::PrintAllGameplayEffects() const
```

AST · строки 1241–1247

```
1243 Перебор — for (const FActiveGameplayEffect& Effect : this)
1245   Вызывает Effect.PrintAll()
```

<a id="sym-615031"></a>

## FActiveGameplayEffect::PrintAll

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1249 · function

```
void FActiveGameplayEffect::PrintAll() const
```

AST · строки 1249–1254

```
1251 Вызывает ABILITY_LOG(Log, TEXT("Handle: %s"), *Handle.ToString())
1252 Вызывает ABILITY_LOG(Log, TEXT("StartWorldTime: %.2f"), StartWorldTime)
1253 Вызывает Spec.PrintAll()
```

<a id="sym-615032"></a>

## FGameplayEffectSpec::PrintAll

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1256 · function

```
void FGameplayEffectSpec::PrintAll() const
```

AST · строки 1256–1262

```
1258 Вызывает ABILITY_LOG(Log, TEXT("Def: %s"), *Def->GetName())
1259 Вызывает ABILITY_LOG(Log, TEXT("Duration: %.2f"), GetDuration())
1260 Вызывает ABILITY_LOG(Log, TEXT("Period: %.2f"), GetPeriod())
1261 Вызывает ABILITY_LOG(Log, TEXT("Modifiers:"))
```

<a id="sym-615033"></a>

## FGameplayEffectSpec::ToSimpleString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1264 · function

```
FString FGameplayEffectSpec::ToSimpleString() const
```

Возвращает результат GetNameSafe с аргументами Def. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1264–1267

```
1266 Возвращает GetNameSafe(Def)
```

<a id="sym-615034"></a>

## FTagContainerAggregator::GetAggregatedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1269 · function

```
const FGameplayTagContainer * FTagContainerAggregator::GetAggregatedTags() const
```

AST · строки 1269–1280

```
1271 Если (CacheIsValid == false)
1273   Записывает в CacheIsValid значение true
1274   Вызывает CachedAggregator.Reset(CapturedActorTags.Num() + CapturedSpecTags.Num())
1275   Вызывает CachedAggregator.AppendTags(CapturedActorTags)
1276   Вызывает CachedAggregator.AppendTags(CapturedSpecTags)
1279 Возвращает &CachedAggregator
```

<a id="sym-615035"></a>

## FTagContainerAggregator::GetActorTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1282 · function

```
FGameplayTagContainer & FTagContainerAggregator::GetActorTags()
```

Границы Ctags · строки 1282–1286

```
1284 Записывает в CacheIsValid значение false
1285 Возвращает CapturedActorTags
```

<a id="sym-615036"></a>

## FTagContainerAggregator::GetActorTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1288 · function

```
const FGameplayTagContainer & FTagContainerAggregator::GetActorTags() const
```

Границы Ctags · строки 1288–1291

```
1290 Возвращает CapturedActorTags
```

<a id="sym-615037"></a>

## FTagContainerAggregator::GetSpecTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1293 · function

```
FGameplayTagContainer & FTagContainerAggregator::GetSpecTags()
```

Границы Ctags · строки 1293–1297

```
1295 Записывает в CacheIsValid значение false
1296 Возвращает CapturedSpecTags
```

<a id="sym-615038"></a>

## FTagContainerAggregator::GetSpecTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1299 · function

```
const FGameplayTagContainer & FTagContainerAggregator::GetSpecTags() const
```

Границы Ctags · строки 1299–1303

```
1301 Записывает в CacheIsValid значение false
1302 Возвращает CapturedSpecTags
```

<a id="sym-615039"></a>

## FGameplayEffectSpecHandle::FGameplayEffectSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1306 · function

```
FGameplayEffectSpecHandle::FGameplayEffectSpecHandle()
```

AST · строки 1306–1309

```
1307 Пустое тело функции.
```

<a id="sym-615040"></a>

## FGameplayEffectSpecHandle::FGameplayEffectSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1311 · function

```
FGameplayEffectSpecHandle::FGameplayEffectSpecHandle(FGameplayEffectSpec * DataPtr)
```

AST · строки 1311–1315

```
1312 Инициализирует — : Data(DataPtr)
1313 Пустое тело функции.
```

<a id="sym-615041"></a>

## FGameplayEffectSpecHandle::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1317 · function

```
bool FGameplayEffectSpecHandle::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 1317–1321

```
1319 Вызывает ABILITY_LOG(Fatal, TEXT("FGameplayEffectSpecHandle should not be NetSerialized"))
1320 Возвращает false
```

<a id="sym-615042"></a>

## FGameplayCueParameters::FGameplayCueParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1323 · function

```
FGameplayCueParameters::FGameplayCueParameters(const FGameplayEffectSpecForRPC & Spec)
```

AST · строки 1323–1332

```
1324 Инициализирует — : NormalizedMagnitude(0.0f) , RawMagnitude(0.0f) , Location(ForceInitToZero) , Normal(ForceInitToZero) , GameplayEffectLevel(1) , AbilityLevel(1)
1331 Вызывает UAbilitySystemGlobals::Get().InitGameplayCueParameters(*this, Spec)
```

<a id="sym-615043"></a>

## FGameplayCueParameters::FGameplayCueParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1334 · function

```
FGameplayCueParameters::FGameplayCueParameters(const struct FGameplayEffectContextHandle & InEffectContext)
```

AST · строки 1334–1343

```
1335 Инициализирует — : NormalizedMagnitude(0.0f) , RawMagnitude(0.0f) , Location(ForceInitToZero) , Normal(ForceInitToZero) , GameplayEffectLevel(1) , AbilityLevel(1)
1342 Вызывает UAbilitySystemGlobals::Get().InitGameplayCueParameters(*this, InEffectContext)
```

<a id="sym-615044"></a>

## FGameplayCueParameters::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1345 · function

```
bool FGameplayCueParameters::operator ==(const FGameplayCueParameters & Other) const
```

AST · строки 1345–1364

```
1347 Возвращает ((NormalizedMagnitude == Other.NormalizedMagnitude) && (RawMagnitude == Other.RawMagnitude) && (Location == Other.Location) && (Normal == Other.Normal) && (GameplayEffectLevel == Other.GameplayEffectLevel) && (AbilityLevel == Other.AbilityLevel) && (EffectContext == Other.EffectContext) && (MatchedTagName == Other.MatchedTagName) && (OriginalTag == Other.OriginalTag) && (AggregatedSourceTags == Other.AggregatedSourceTags) && (AggregatedTargetTags == Other.AggregatedTargetTags) && (Instigator == Other.Instigator) && (EffectCauser == Other.EffectCauser) && (SourceObject == Other.SourceObject) && (PhysicalMaterial == Other.PhysicalMaterial) && (TargetAttachComponent == Other.TargetAttachComponent) && (bReplicateLocationWhenUsingMinimalRepProxy == Other.bReplicateLocationWhenUsingMinimalRepProxy))
```

<a id="sym-615045"></a>

## FGameplayCueParameters::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1366 · function

```
bool FGameplayCueParameters::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 1366–1511

```
1368 Объявляет — static const uint8 NUM_LEVEL_BITS = 5;
1369 Объявляет — static const uint8 MAX_LEVEL = (1 << NUM_LEVEL_BITS) - 1;
1371 Операция — enum RepFlag { REP_NormalizedMagnitude = 0, REP_RawMagnitude, REP_EffectContext, REP_Location, REP_Normal, REP_Instigator, REP_EffectCauser, REP_SourceObject, REP_TargetAttachComponent, REP_PhysMaterial, REP_GELevel, REP_AbilityLevel, REP_MAX }
1389 Объявляет — uint16 RepBits = 0;
1390 Если (Ar.IsSaving())
1392   Если (NormalizedMagnitude != 0.f)
1394     Обновляет RepBits операцией |= с (1 << REP_NormalizedMagnitude)
1396   Если (RawMagnitude != 0.f)
1398     Обновляет RepBits операцией |= с (1 << REP_RawMagnitude)
1400   Если (EffectContext.IsValid())
1402     Обновляет RepBits операцией |= с (1 << REP_EffectContext)
1404   Если (Location.IsNearlyZero() == false)
1406     Обновляет RepBits операцией |= с (1 << REP_Location)
1408   Если (Normal.IsNearlyZero() == false)
1410     Обновляет RepBits операцией |= с (1 << REP_Normal)
1412   Если (Instigator.IsValid())
1414     Обновляет RepBits операцией |= с (1 << REP_Instigator)
1416   Если (EffectCauser.IsValid())
1418     Обновляет RepBits операцией |= с (1 << REP_EffectCauser)
1420   Если (SourceObject.IsValid())
1422     Обновляет RepBits операцией |= с (1 << REP_SourceObject)
1424   Если (TargetAttachComponent.IsValid())
1426     Обновляет RepBits операцией |= с (1 << REP_TargetAttachComponent)
1428   Если (PhysicalMaterial.IsValid())
1430     Обновляет RepBits операцией |= с (1 << REP_PhysMaterial)
1432   Если (GameplayEffectLevel != 1)
1434     Обновляет RepBits операцией |= с (1 << REP_GELevel)
1436   Если (AbilityLevel != 1)
1438     Обновляет RepBits операцией |= с (1 << REP_AbilityLevel)
1442 Вызывает Ar.SerializeBits(&RepBits, REP_MAX)
1445 Вызывает AggregatedSourceTags.NetSerialize(Ar, Map, bOutSuccess)
1446 Вызывает AggregatedTargetTags.NetSerialize(Ar, Map, bOutSuccess)
1448 Если (RepBits & (1 << REP_NormalizedMagnitude))
1450   Операция — Ar << NormalizedMagnitude
1452 Если (RepBits & (1 << REP_RawMagnitude))
1454   Операция — Ar << RawMagnitude
1456 Если (RepBits & (1 << REP_EffectContext))
1458   Вызывает EffectContext.NetSerialize(Ar, Map, bOutSuccess)
1460 Если (RepBits & (1 << REP_Location))
1462   Вызывает Location.NetSerialize(Ar, Map, bOutSuccess)
1464 Если (RepBits & (1 << REP_Normal))
1466   Вызывает Normal.NetSerialize(Ar, Map, bOutSuccess)
1468 Если (RepBits & (1 << REP_Instigator))
1470   Операция — Ar << Instigator
1472 Если (RepBits & (1 << REP_EffectCauser))
1474   Операция — Ar << EffectCauser
1476 Если (RepBits & (1 << REP_SourceObject))
1478   Операция — Ar << SourceObject
1480 Если (RepBits & (1 << REP_TargetAttachComponent))
1482   Операция — Ar << TargetAttachComponent
1484 Если (RepBits & (1 << REP_PhysMaterial))
1486   Операция — Ar << PhysicalMaterial
1488 Если (RepBits & (1 << REP_GELevel))
1490   Вызывает ensureMsgf(GameplayEffectLevel <= MAX_LEVEL, TEXT("FGameplayCueParameters::NetSerialize trying to serialize GC parameters with a GameplayEffectLevel of %d"), GameplayEffectLevel)
1491   Если (Ar.IsLoading())
1493     Записывает в GameplayEffectLevel значение 0
1496   Вызывает Ar.SerializeBits(&GameplayEffectLevel, NUM_LEVEL_BITS)
1498 Если (RepBits & (1 << REP_AbilityLevel))
1500   Вызывает ensureMsgf(AbilityLevel <= MAX_LEVEL, TEXT("FGameplayCueParameters::NetSerialize trying to serialize GC parameters with an AbilityLevel of %d"), AbilityLevel)
1501   Если (Ar.IsLoading())
1503     Записывает в AbilityLevel значение 0
1506   Вызывает Ar.SerializeBits(&AbilityLevel, NUM_LEVEL_BITS)
1509 Записывает в bOutSuccess значение true
1510 Возвращает true
```

<a id="sym-615046"></a>

## FGameplayCueParameters::IsInstigatorLocallyControlled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1513 · function

```
bool FGameplayCueParameters::IsInstigatorLocallyControlled(AActor * FallbackActor) const
```

AST · строки 1513–1539

```
1515 Если (EffectContext.IsValid())
1517   Возвращает EffectContext.IsLocallyControlled()
1520 Объявляет — APawn* Pawn = Cast<APawn>(Instigator.Get());
1521 Если (!Pawn)
1523   Записывает в Pawn значение Cast<APawn>(EffectCauser.Get())
1524   Если (!Pawn && FallbackActor != nullptr)
1527     Записывает в Pawn значение Cast<APawn>(FallbackActor)
1528     Если (!Pawn)
1530       Записывает в Pawn значение FallbackActor->GetInstigator<APawn>()
1534 Если (Pawn)
1536   Возвращает Pawn->IsLocallyControlled()
1538 Возвращает false
```

<a id="sym-615047"></a>

## FGameplayCueParameters::IsInstigatorLocallyControlledPlayer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1541 · function

```
bool FGameplayCueParameters::IsInstigatorLocallyControlledPlayer(AActor * FallbackActor) const
```

AST · строки 1541–1574

```
1544 Если (EffectContext.IsValid())
1546   Возвращает EffectContext.IsLocallyControlledPlayer()
1551 Объявляет — APawn* Pawn = Cast<APawn>(Instigator.Get());
1552 Если (!Pawn)
1555   Записывает в Pawn значение Cast<APawn>(EffectCauser.Get())
1556   Если (!Pawn && FallbackActor != nullptr)
1559     Записывает в Pawn значение Cast<APawn>(FallbackActor)
1560     Если (!Pawn)
1562       Записывает в Pawn значение FallbackActor->GetInstigator<APawn>()
1567 Если (Pawn && Pawn->GetController())
1569   Возвращает Pawn->GetController()->IsLocalPlayerController()
1573 Возвращает false
```

<a id="sym-615048"></a>

## FGameplayCueParameters::GetInstigator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1576 · function

```
AActor * FGameplayCueParameters::GetInstigator() const
```

AST · строки 1576–1585

```
1578 Если (Instigator.IsValid())
1580   Возвращает Instigator.Get()
1584 Возвращает EffectContext.GetInstigator()
```

<a id="sym-615049"></a>

## FGameplayCueParameters::GetEffectCauser

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1587 · function

```
AActor * FGameplayCueParameters::GetEffectCauser() const
```

AST · строки 1587–1596

```
1589 Если (EffectCauser.IsValid())
1591   Возвращает EffectCauser.Get()
1595 Возвращает EffectContext.GetEffectCauser()
```

<a id="sym-615050"></a>

## FGameplayCueParameters::GetSourceObject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1598 · function

```
const UObject * FGameplayCueParameters::GetSourceObject() const
```

AST · строки 1598–1607

```
1600 Если (SourceObject.IsValid())
1602   Возвращает SourceObject.Get()
1606 Возвращает EffectContext.GetSourceObject()
```

<a id="sym-615051"></a>

## FMinimalReplicationTagCountMap::RemoveTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1609 · function

```
void FMinimalReplicationTagCountMap::RemoveTag(const FGameplayTag & Tag)
```

AST · строки 1609–1626

```
1611 Операция — MapID++
1612 Если (int32* CountPtr = TagMap.Find(Tag))
1614   Объявляет — int32& Count = *CountPtr;
1615   Операция — Count--
1616   Если (Count <= 0)
1619     Вызывает TagMap.Remove(Tag)
1622 Иначе
1624   Вызывает ABILITY_LOG(Error, TEXT("FMinimalReplicationTagCountMap::RemoveTag called on Tag %s that wasn't in the tag map."), *Tag.ToString())
```

<a id="sym-615052"></a>

## FMinimalReplicationTagCountMap::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1629 · function

```
bool FMinimalReplicationTagCountMap::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 1629–1714

```
1631 Объявляет — const UGameplayAbilitiesDeveloperSettings* DeveloperSettings = GetDefault<UGameplayAbilitiesDeveloperSettings>();
1632 Объявляет — const int32 CountBits = DeveloperSettings->MinimalReplicationTagCountBits;
1633 Объявляет — const int32 MaxCount = ((1 << CountBits)-1);
1635 Если (Ar.IsSaving())
1638   Объявляет — int32 Count = TagMap.Num();
1639   Если (Count > MaxCount)
1641     Ветка препроцессора — #if UE_BUILD_SHIPPING
1642       Вызывает ABILITY_LOG(Error, TEXT("FMinimalReplicationTagCountMap has too many tags (%d) when the limit is %d. This will cause tags to not replicate. See FMinimalReplicationTagCountMap::NetSerialize"), TagMap.Num(), MaxCount)
1643       Ветка препроцессора — #else
1644         Объявляет — TArray<FGameplayTag> TagKeys;
1645         Вызывает TagMap.GetKeys(TagKeys)
1647         Объявляет — const int32 SpaceToReservePerEntry = 40;
1648         Объявляет — FString TagsString;
1650         Вызывает TagsString.Reserve(Count * SpaceToReservePerEntry)
1652         Записывает в TagsString значение TEXT("")
1653         Вызывает TagKeys[0].GetTagName().AppendString(TagsString)
1654         Цикл — for (int32 TagIndex = 1; TagIndex < Count; ++TagIndex)
1657           Вызывает TagsString.Append(TEXT(", "))
1658           Вызывает TagKeys[TagIndex].GetTagName().AppendString(TagsString)
1661         Вызывает ABILITY_LOG(Error, TEXT("FMinimalReplicationTagCountMap has too many tags (%d) when the limit is %d. This will cause tags to not replicate. See FMinimalReplicationTagCountMap::NetSerialize\nTagMap tags: %s"), TagMap.Num(), MaxCount, *TagsString)
1665     Записывает в Count значение MaxCount
1668   Вызывает Ar.SerializeBits(&Count, CountBits)
1669   Перебор — for(auto& It : TagMap)
1671     Объявляет — FGameplayTag& Tag = It.Key;
1672     Вызывает Tag.NetSerialize(Ar, Map, bOutSuccess)
1673     Если (--Count <= 0)
1675       Выходит из ближайшего цикла или switch — break;
1679 Иначе
1683   Операция — MapID++
1685   Объявляет — int32 Count = TagMap.Num();
1686   Вызывает Ar.SerializeBits(&Count, CountBits)
1689   Перебор — for(auto& It : TagMap)
1691     Записывает в It.Value значение 0
1695   Цикл с условием — while(Count-- > 0)
1697     Объявляет — FGameplayTag Tag;
1698     Вызывает Tag.NetSerialize(Ar, Map, bOutSuccess)
1699     Записывает в TagMap.FindOrAdd(Tag) значение 1
1702   Объявляет — UPackageMapClient* PackageMap = CastChecked<UPackageMapClient>(Map);
1703   Записывает в LastConnection значение PackageMap ? PackageMap->GetConnection() : nullptr
1705   Если (Owner)
1707     Вызывает UpdateOwnerTagMap()
1712 Записывает в bOutSuccess значение true
1713 Возвращает true
```

<a id="sym-615053"></a>

## FMinimalReplicationTagCountMap::SetOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1716 · function

```
void FMinimalReplicationTagCountMap::SetOwner(UAbilitySystemComponent * ASC)
```

AST · строки 1716–1724

```
1718 Записывает в Owner значение ASC
1719 Если (Owner && TagMap.Num() > 0)
1722   Вызывает UpdateOwnerTagMap()
```

<a id="sym-615054"></a>

## FMinimalReplicationTagCountMap::RemoveAllTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1726 · function

```
void FMinimalReplicationTagCountMap::RemoveAllTags()
```

AST · строки 1726–1737

```
1728 Если (Owner)
1730   Цикл — for(auto It = TagMap.CreateIterator(); It; ++It)
1732     Вызывает Owner->SetTagMapCount(It->Key, 0)
1735   Вызывает TagMap.Reset()
```

<a id="sym-615055"></a>

## FMinimalReplicationTagCountMap::UpdateOwnerTagMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayEffectTypes.cpp, строка 1739 · function

```
void FMinimalReplicationTagCountMap::UpdateOwnerTagMap()
```

AST · строки 1739–1788

```
1741 Объявляет — bool bUpdateOwnerTagMap = true;
1742 Если (bRequireNonOwningNetConnection)
1744   Если (Owner)
1746     Если (AActor* OwningActor = Owner->GetOwner())
1749       Если (UNetConnection* OwnerNetConnection = OwningActor->GetNetConnection())
1751         Если (OwnerNetConnection == LastConnection.Get())
1753           Записывает в bUpdateOwnerTagMap значение false
1760 Если (!bUpdateOwnerTagMap)
1762   Завершает вызов без значения
1765 Если (Owner)
1768   Объявляет — TMap<FGameplayTag,int32> TagMapCopy = TagMap;
1769   Цикл — for (auto It = TagMapCopy.CreateConstIterator(); It; ++It)
1771     Объявляет — const FGameplayTag Tag = It->Key;
1772     Объявляет — const int32 NewValue = It->Value;
1774     Вызывает Owner->SetTagMapCount(Tag, NewValue)
1775     Вызывает UE_CLOGF((NewValue != It->Value), LogAbilitySystem, Warning, "Callback for SetTagMapCount(%ls, %d) caused its own TagCount to change to %d (likely an unwanted recursion in your registered TagChanged Listeners)", *Tag.ToString(), NewValue, It->Value)
1778   Цикл — for (auto It = TagMap.CreateIterator(); It; ++It)
1782     Если (It->Value == 0)
1784       Вызывает It.RemoveCurrent()
```

<a id="sym-615056"></a>

## UGameplayModMagnitudeCalculation::UGameplayModMagnitudeCalculation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayModMagnitudeCalculation.cpp, строка 8 · function

```
UGameplayModMagnitudeCalculation::UGameplayModMagnitudeCalculation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer) , bAllowNonNetAuthorityDependencyRegistration(false)
11 Пустое тело функции.
```

<a id="sym-615057"></a>

## UGameplayModMagnitudeCalculation::CalculateBaseMagnitude_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayModMagnitudeCalculation.cpp, строка 14 · function

```
float UGameplayModMagnitudeCalculation::CalculateBaseMagnitude_Implementation(const FGameplayEffectSpec & Spec) const
```

AST · строки 14–17

```
16 Возвращает 0.f
```

<a id="sym-615058"></a>

## UGameplayModMagnitudeCalculation::GetExternalModifierDependencyMulticast

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayModMagnitudeCalculation.cpp, строка 19 · function

```
FOnExternalGameplayModifierDependencyChange * UGameplayModMagnitudeCalculation::GetExternalModifierDependencyMulticast(const FGameplayEffectSpec & Spec,UWorld * World) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 19–22

```
21 Возвращает nullptr
```

<a id="sym-615059"></a>

## UGameplayModMagnitudeCalculation::ShouldAllowNonNetAuthorityDependencyRegistration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayModMagnitudeCalculation.cpp, строка 24 · function

```
bool UGameplayModMagnitudeCalculation::ShouldAllowNonNetAuthorityDependencyRegistration() const
```

AST · строки 24–28

```
26 Вызывает ensureMsgf(!bAllowNonNetAuthorityDependencyRegistration || RelevantAttributesToCapture.Num() == 0, TEXT("Cannot have a client-side based custom mod calculation that relies on attribute capture!"))
27 Возвращает bAllowNonNetAuthorityDependencyRegistration
```

<a id="sym-615060"></a>

## UGameplayModMagnitudeCalculation::GetCapturedAttributeMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayModMagnitudeCalculation.cpp, строка 30 · function

```
bool UGameplayModMagnitudeCalculation::GetCapturedAttributeMagnitude(const FGameplayEffectAttributeCaptureDefinition & Def,const FGameplayEffectSpec & Spec,const FAggregatorEvaluateParameters & EvaluationParameters,OUT float & Magnitude) const
```

AST · строки 30–45

```
32 Объявляет — const FGameplayEffectAttributeCaptureSpec* CaptureSpec = Spec.CapturedRelevantAttributes.FindCaptureSpecByDefinition(Def, true);
33 Если (CaptureSpec == nullptr)
35   Вызывает ABILITY_LOG(Error, TEXT("GetCapturedAttributeMagnitude unable to get capture spec."))
36   Возвращает false
38 Если (CaptureSpec->AttemptCalculateAttributeMagnitude(EvaluationParameters, Magnitude) == false)
40   Вызывает ABILITY_LOG(Error, TEXT("GetCapturedAttributeMagnitude unable to calculate attribute magnitude."))
41   Возвращает false
44 Возвращает true
```

<a id="sym-615061"></a>

## UGameplayModMagnitudeCalculation::K2_GetCapturedAttributeMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayModMagnitudeCalculation.cpp, строка 47 · function

```
float UGameplayModMagnitudeCalculation::K2_GetCapturedAttributeMagnitude(const FGameplayEffectSpec & EffectSpec,FGameplayAttribute Attribute,const FGameplayTagContainer & SourceTags,const FGameplayTagContainer & TargetTags) const
```

AST · строки 47–72

```
49 Объявляет — float Magnitude = 0.0f;
52 Перебор — for (const FGameplayEffectAttributeCaptureDefinition& CurrentCapture : RelevantAttributesToCapture)
54   Если (CurrentCapture.AttributeToCapture == Attribute)
58     Объявляет — FAggregatorEvaluateParameters EvaluationParameters;
60     Записывает в EvaluationParameters.SourceTags значение &SourceTags
61     Записывает в EvaluationParameters.TargetTags значение &TargetTags
64     Вызывает GetCapturedAttributeMagnitude(CurrentCapture, EffectSpec, EvaluationParameters, Magnitude)
67     Выходит из ближайшего цикла или switch — break;
71 Возвращает Magnitude
```

<a id="sym-615062"></a>

## UGameplayModMagnitudeCalculation::GetSetByCallerMagnitudeByTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayModMagnitudeCalculation.cpp, строка 74 · function

```
float UGameplayModMagnitudeCalculation::GetSetByCallerMagnitudeByTag(const FGameplayEffectSpec & EffectSpec,const FGameplayTag & Tag) const
```

Возвращает результат EffectSpec.GetSetByCallerMagnitude с аргументами Tag, true, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает EffectSpec.GetSetByCallerMagnitude(Tag, true, 0.0f)
```

<a id="sym-615063"></a>

## UGameplayModMagnitudeCalculation::GetSetByCallerMagnitudeByName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayModMagnitudeCalculation.cpp, строка 79 · function

```
float UGameplayModMagnitudeCalculation::GetSetByCallerMagnitudeByName(const FGameplayEffectSpec & EffectSpec,const FName & MagnitudeName) const
```

Возвращает результат EffectSpec.GetSetByCallerMagnitude с аргументами MagnitudeName, true, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает EffectSpec.GetSetByCallerMagnitude(MagnitudeName, true, 0.0f)
```

<a id="sym-615064"></a>

## UGameplayModMagnitudeCalculation::GetSourceAggregatedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayModMagnitudeCalculation.cpp, строка 84 · function

```
FGameplayTagContainer UGameplayModMagnitudeCalculation::GetSourceAggregatedTags(const FGameplayEffectSpec & EffectSpec) const
```

AST · строки 84–94

```
86 Объявляет — const FGameplayTagContainer* Tags = EffectSpec.CapturedSourceTags.GetAggregatedTags();
88 Если (Tags)
90   Возвращает *Tags
93 Возвращает FGameplayTagContainer()
```

<a id="sym-615065"></a>

## UGameplayModMagnitudeCalculation::GetSourceActorTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayModMagnitudeCalculation.cpp, строка 96 · function

```
const FGameplayTagContainer & UGameplayModMagnitudeCalculation::GetSourceActorTags(const FGameplayEffectSpec & EffectSpec) const
```

Возвращает результат EffectSpec.CapturedSourceTags.GetActorTags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–99

```
98 Возвращает EffectSpec.CapturedSourceTags.GetActorTags()
```

<a id="sym-615066"></a>

## UGameplayModMagnitudeCalculation::GetSourceSpecTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayModMagnitudeCalculation.cpp, строка 101 · function

```
const FGameplayTagContainer & UGameplayModMagnitudeCalculation::GetSourceSpecTags(const FGameplayEffectSpec & EffectSpec) const
```

Возвращает результат EffectSpec.CapturedSourceTags.GetSpecTags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–104

```
103 Возвращает EffectSpec.CapturedSourceTags.GetSpecTags()
```

<a id="sym-615067"></a>

## UGameplayModMagnitudeCalculation::GetTargetAggregatedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayModMagnitudeCalculation.cpp, строка 106 · function

```
FGameplayTagContainer UGameplayModMagnitudeCalculation::GetTargetAggregatedTags(const FGameplayEffectSpec & EffectSpec) const
```

AST · строки 106–116

```
108 Объявляет — const FGameplayTagContainer* Tags = EffectSpec.CapturedTargetTags.GetAggregatedTags();
110 Если (Tags)
112   Возвращает *Tags
115 Возвращает FGameplayTagContainer()
```

<a id="sym-615068"></a>

## UGameplayModMagnitudeCalculation::GetTargetActorTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayModMagnitudeCalculation.cpp, строка 118 · function

```
const FGameplayTagContainer & UGameplayModMagnitudeCalculation::GetTargetActorTags(const FGameplayEffectSpec & EffectSpec) const
```

Возвращает результат EffectSpec.CapturedTargetTags.GetActorTags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 118–121

```
120 Возвращает EffectSpec.CapturedTargetTags.GetActorTags()
```

<a id="sym-615069"></a>

## UGameplayModMagnitudeCalculation::GetTargetSpecTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayModMagnitudeCalculation.cpp, строка 123 · function

```
const FGameplayTagContainer & UGameplayModMagnitudeCalculation::GetTargetSpecTags(const FGameplayEffectSpec & EffectSpec) const
```

Возвращает результат EffectSpec.CapturedTargetTags.GetSpecTags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 123–126

```
125 Возвращает EffectSpec.CapturedTargetTags.GetSpecTags()
```

<a id="sym-615070"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPredictionKey,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-615071"></a>

## UE::AbilitySystem::Private::FindPredictionKeysInPropertyLink

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 47 · function

```
TArray<FPredictionKey> UE::AbilitySystem::Private::FindPredictionKeysInPropertyLink(const FProperty * InPropertyLink,uint8_t * StartDataOffset)
```

AST · строки 47–72

```
49 Объявляет — TArray<FPredictionKey> PredictionKeys;
52 Цикл — for (const FProperty* Property = InPropertyLink; Property; Property = Property->PropertyLinkNext)
54   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
56     Если (FPredictionKey::StaticStruct() == StructProperty->Struct)
59       Объявляет — FPredictionKey& PassedInArg = PredictionKeys.AddDefaulted_GetRef();
60       Вызывает Property->CopyCompleteValue(&PassedInArg, StartDataOffset + Property->GetOffset_ForUFunction())
62     Иначе
62       Если (StructProperty->Struct)
65         Объявляет — TArray<FPredictionKey> InnerKeys = FindPredictionKeysInPropertyLink(StructProperty->Struct->PropertyLink, StartDataOffset + StructProperty->GetOffset_ForUFunction());
66         Вызывает PredictionKeys.Append( MoveTempIfPossible(InnerKeys) )
71 Возвращает PredictionKeys
```

<a id="sym-615072"></a>

## FReplicatedPredictionKeyItem::FReplicatedPredictionKeyItem

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 75 · function

```
FReplicatedPredictionKeyItem::FReplicatedPredictionKeyItem()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-615073"></a>

## FReplicatedPredictionKeyItem::FReplicatedPredictionKeyItem

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 79 · function

```
FReplicatedPredictionKeyItem::FReplicatedPredictionKeyItem(const FReplicatedPredictionKeyItem & Other)
```

AST · строки 79–82

```
81 Записывает в *this значение Other
```

<a id="sym-615074"></a>

## FReplicatedPredictionKeyItem::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 84 · function

```
FReplicatedPredictionKeyItem & FReplicatedPredictionKeyItem::operator =(const FReplicatedPredictionKeyItem & Other)
```

Границы Ctags · строки 84–94

```
86 Если (&Other != this)
88   Записывает в ReplicationID значение Other.ReplicationID
89   Записывает в ReplicationKey значение Other.ReplicationKey
90   Записывает в MostRecentArrayReplicationKey значение Other.MostRecentArrayReplicationKey
91   Записывает в PredictionKey значение Other.PredictionKey
93 Возвращает *this
```

<a id="sym-615075"></a>

## FReplicatedPredictionKeyItem::FReplicatedPredictionKeyItem

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 96 · function

```
FReplicatedPredictionKeyItem::FReplicatedPredictionKeyItem(FReplicatedPredictionKeyItem && Other)
```

AST · строки 96–102

```
97 Инициализирует — : PredictionKey(MoveTemp(Other.PredictionKey))
99 Записывает в ReplicationID значение Other.ReplicationID
100 Записывает в ReplicationKey значение Other.ReplicationKey
101 Записывает в MostRecentArrayReplicationKey значение Other.MostRecentArrayReplicationKey
```

<a id="sym-615076"></a>

## FReplicatedPredictionKeyItem::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 104 · function

```
FReplicatedPredictionKeyItem & FReplicatedPredictionKeyItem::operator =(FReplicatedPredictionKeyItem && Other)
```

Границы Ctags · строки 104–112

```
106 Записывает в ReplicationID значение Other.ReplicationID
107 Записывает в ReplicationKey значение Other.ReplicationKey
108 Записывает в MostRecentArrayReplicationKey значение Other.MostRecentArrayReplicationKey
109 Записывает в PredictionKey значение MoveTemp(Other.PredictionKey)
111 Возвращает *this
```

<a id="sym-615077"></a>

## FPredictionKey::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 115 · function

```
bool FPredictionKey::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 115–187

```
117 Вызывает Ar.UsingCustomVersion(FEngineNetworkCustomVersion::Guid)
118 Объявляет — const bool bReplicateDeprecatedBaseForDemoPurposes = (Ar.EngineNetVer() < FEngineNetworkCustomVersion::PredictionKeyBaseNotReplicated);
121 Объявляет — uint8 ValidKeyForConnection = 0;
122 Если (Ar.IsSaving())
129   Записывает в ValidKeyForConnection значение (Current > 0) && (bIsServerInitiated || (PredictiveConnectionObjectKey == FObjectKey()) || (PredictiveConnectionObjectKey == FObjectKey(Map)))
131   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
133     Если (GIsServer && !ValidKeyForConnection)
135       Если (UPackageMapClient* PackageMapClient = Cast<UPackageMapClient>(Map))
137         Объявляет — UNetConnection* NetConnection = PackageMapClient->GetConnection();
138         Объявляет — const bool bIsServerSendingToProxy = NetConnection && NetConnection->IsProxyConnection();
139         Объявляет — const bool bIsProxySendingToServer = NetConnection && (NetConnection->GetDriver()->GetProxyType() == UE::Net::EProxyType::Backend);
140         Если (bIsServerSendingToProxy || bIsProxySendingToServer)
142           Записывает в ValidKeyForConnection значение true
148 Вызывает Ar.SerializeBits(&ValidKeyForConnection, 1)
151 Объявляет — uint8 HasBaseKey = 0;
152 Если (bReplicateDeprecatedBaseForDemoPurposes && ValidKeyForConnection)
154   Если (Ar.IsSaving())
156     Записывает в HasBaseKey значение Base > 0
158   Вызывает Ar.SerializeBits(&HasBaseKey, 1)
162 Объявляет — uint8 ServerInitiatedByte = bIsServerInitiated;
163 Вызывает Ar.SerializeBits(&ServerInitiatedByte, 1)
164 Записывает в bIsServerInitiated значение ServerInitiatedByte & 1
167 Если (ValidKeyForConnection)
169   Операция — Ar << Current
170   Если (HasBaseKey)
172     Вызывает ensureMsgf(bReplicateDeprecatedBaseForDemoPurposes, TEXT("We should only ever be replicating a Base Key if we're loading an old demo, see bReplicateDeprecatedBaseForDemoPurposes"))
173     Операция — Ar << Base
176 Если (Ar.IsLoading())
179   Если (!bIsServerInitiated)
181     Записывает в PredictiveConnectionObjectKey значение FObjectKey(Map)
185 Записывает в bOutSuccess значение true
186 Возвращает true
```

<a id="sym-615078"></a>

## FPredictionKey::GenerateNewPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 189 · function

```
void FPredictionKey::GenerateNewPredictionKey()
```

AST · строки 189–197

```
191 Объявляет — static KeyType GKey = 1;
192 Записывает в Current значение GKey++
193 Если (GKey <= 0)
195   Записывает в GKey значение 1
```

<a id="sym-615079"></a>

## FPredictionKey::GenerateDependentPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 199 · function

```
void FPredictionKey::GenerateDependentPredictionKey()
```

AST · строки 199–221

```
201 Если (bIsServerInitiated)
204   Завершает вызов без значения
207 Объявляет — KeyType Previous = Current;
208 Если (Base == 0)
210   Записывает в Base значение Current
213 Вызывает GenerateNewPredictionKey()
215 Вызывает ensureAlwaysMsgf((Base == 0) || (Current - Base < 20), TEXT("Deep PredictionKey Chain Detected.  It's likely there's circular logic that could stack overflow."))
217 Если (Previous > 0)
219   Вызывает FPredictionKeyDelegates::AddDependency(Current, Previous)
```

<a id="sym-615080"></a>

## FPredictionKey::CreateNewPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 223 · function

```
FPredictionKey FPredictionKey::CreateNewPredictionKey(const UAbilitySystemComponent * OwningComponent)
```

AST · строки 223–233

```
225 Объявляет — FPredictionKey NewKey;
228 Если (OwningComponent->GetOwnerRole() != ROLE_Authority)
230   Вызывает NewKey.GenerateNewPredictionKey()
232 Возвращает NewKey
```

<a id="sym-615081"></a>

## FPredictionKey::CreateNewServerInitiatedKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 235 · function

```
FPredictionKey FPredictionKey::CreateNewServerInitiatedKey(const UAbilitySystemComponent * OwningComponent)
```

AST · строки 235–252

```
237 Объявляет — FPredictionKey NewKey;
240 Если (OwningComponent->GetOwnerRole() == ROLE_Authority)
243   Объявляет — static KeyType GServerKey = 1;
244   Записывает в NewKey.bIsServerInitiated значение true
245   Записывает в NewKey.Current значение GServerKey++
246   Если (GServerKey <= 0)
248     Записывает в GServerKey значение 1
251 Возвращает NewKey
```

<a id="sym-615082"></a>

## FPredictionKey::NewRejectedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 255 · function

```
FPredictionKeyEvent & FPredictionKey::NewRejectedDelegate()
```

Возвращает результат FPredictionKeyDelegates::NewRejectedDelegate с аргументами Current. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 255–258

```
257 Возвращает FPredictionKeyDelegates::NewRejectedDelegate(Current)
```

<a id="sym-615083"></a>

## FPredictionKey::NewCaughtUpDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 260 · function

```
FPredictionKeyEvent & FPredictionKey::NewCaughtUpDelegate()
```

Возвращает результат FPredictionKeyDelegates::NewCaughtUpDelegate с аргументами Current. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 260–263

```
262 Возвращает FPredictionKeyDelegates::NewCaughtUpDelegate(Current)
```

<a id="sym-615084"></a>

## FPredictionKey::NewRejectOrCaughtUpDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 265 · function

```
void FPredictionKey::NewRejectOrCaughtUpDelegate(FPredictionKeyEvent Event)
```

Передаёт управление FPredictionKeyDelegates::NewRejectOrCaughtUpDelegate с аргументами Current, Event. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает FPredictionKeyDelegates::NewRejectOrCaughtUpDelegate(Current, Event)
```

<a id="sym-615085"></a>

## FPredictionKeyDelegates::Get

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 272 · function

```
FPredictionKeyDelegates & FPredictionKeyDelegates::Get()
```

Границы Ctags · строки 272–276

```
274 Объявляет — static FPredictionKeyDelegates StaticMap;
275 Возвращает StaticMap
```

<a id="sym-615086"></a>

## FPredictionKeyDelegates::NewRejectedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 278 · function

```
FPredictionKeyEvent & FPredictionKeyDelegates::NewRejectedDelegate(FPredictionKey::KeyType Key)
```

Границы Ctags · строки 278–283

```
280 Объявляет — TArray<FPredictionKeyEvent>& DelegateList = Get().DelegateMap.FindOrAdd(Key).RejectedDelegates;
281 Вызывает DelegateList.Add(FPredictionKeyEvent())
282 Возвращает DelegateList.Top()
```

<a id="sym-615087"></a>

## FPredictionKeyDelegates::NewCaughtUpDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 285 · function

```
FPredictionKeyEvent & FPredictionKeyDelegates::NewCaughtUpDelegate(FPredictionKey::KeyType Key)
```

Границы Ctags · строки 285–290

```
287 Объявляет — TArray<FPredictionKeyEvent>& DelegateList = Get().DelegateMap.FindOrAdd(Key).CaughtUpDelegates;
288 Вызывает DelegateList.Add(FPredictionKeyEvent())
289 Возвращает DelegateList.Top()
```

<a id="sym-615088"></a>

## FPredictionKeyDelegates::NewRejectOrCaughtUpDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 292 · function

```
void FPredictionKeyDelegates::NewRejectOrCaughtUpDelegate(FPredictionKey::KeyType Key,FPredictionKeyEvent NewEvent)
```

AST · строки 292–297

```
294 Объявляет — FDelegates& Delegates = Get().DelegateMap.FindOrAdd(Key);
295 Вызывает Delegates.CaughtUpDelegates.Add(NewEvent)
296 Вызывает Delegates.RejectedDelegates.Add(NewEvent)
```

<a id="sym-615089"></a>

## FPredictionKeyDelegates::BroadcastRejectedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 299 · function

```
void FPredictionKeyDelegates::BroadcastRejectedDelegate(FPredictionKey::KeyType Key)
```

AST · строки 299–309

```
302 Объявляет — static TArray<FPredictionKeyEvent> DelegateList;
303 Вызывает DelegateList.Reset()
304 Записывает в DelegateList значение Get().DelegateMap.FindOrAdd(Key).RejectedDelegates
305 Перебор — for (auto& Delegate : DelegateList)
307   Вызывает Delegate.ExecuteIfBound()
```

<a id="sym-615090"></a>

## FPredictionKeyDelegates::BroadcastCaughtUpDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 311 · function

```
void FPredictionKeyDelegates::BroadcastCaughtUpDelegate(FPredictionKey::KeyType Key)
```

AST · строки 311–321

```
314 Объявляет — static TArray<FPredictionKeyEvent> DelegateList;
315 Вызывает DelegateList.Reset()
316 Записывает в DelegateList значение Get().DelegateMap.FindOrAdd(Key).CaughtUpDelegates
317 Перебор — for (auto& Delegate : DelegateList)
319   Вызывает Delegate.ExecuteIfBound()
```

<a id="sym-615091"></a>

## FPredictionKeyDelegates::Reject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 323 · function

```
void FPredictionKeyDelegates::Reject(FPredictionKey::KeyType Key)
```

AST · строки 323–338

```
325 Объявляет — FDelegates* DelPtr = Get().DelegateMap.Find(Key);
326 Если (DelPtr)
330   Объявляет — TArray<FPredictionKeyEvent> RejectedDelegates = MoveTemp(DelPtr->RejectedDelegates);
331   Вызывает Get().DelegateMap.Remove(Key)
333   Перебор — for (auto& Delegate : RejectedDelegates)
335     Вызывает Delegate.ExecuteIfBound()
```

<a id="sym-615092"></a>

## FPredictionKeyDelegates::CatchUpTo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 340 · function

```
void FPredictionKeyDelegates::CatchUpTo(FPredictionKey::KeyType Key)
```

AST · строки 340–355

```
342 Объявляет — FDelegates* DelPtr = Get().DelegateMap.Find(Key);
343 Если (DelPtr)
347   Объявляет — TArray<FPredictionKeyEvent> CaughtUpDelegates = MoveTemp(DelPtr->CaughtUpDelegates);
348   Вызывает Get().DelegateMap.Remove(Key)
350   Перебор — for (auto& Delegate : CaughtUpDelegates)
352     Вызывает Delegate.ExecuteIfBound()
```

<a id="sym-615093"></a>

## FPredictionKeyDelegates::AddDependency

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 357 · function

```
void FPredictionKeyDelegates::AddDependency(FPredictionKey::KeyType ThisKey,FPredictionKey::KeyType DependsOn)
```

AST · строки 357–379

```
360 Вызывает NewRejectedDelegate(DependsOn).BindStatic(&FPredictionKeyDelegates::Reject, ThisKey)
365 Если ((UE::AbilitySystem::Private::CVarDependentChainBehaviorValue & 1) != 0)
367   Вызывает NewCaughtUpDelegate(ThisKey).BindStatic(&FPredictionKeyDelegates::CatchUpTo, DependsOn)
374 Если ((UE::AbilitySystem::Private::CVarDependentChainBehaviorValue & 2) == 0)
376   Вызывает NewCaughtUpDelegate(DependsOn).BindStatic(&FPredictionKeyDelegates::CatchUpTo, ThisKey)
```

<a id="sym-615094"></a>

## FScopedPredictionWindow::FScopedPredictionWindow

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 387 · function

```
FScopedPredictionWindow::FScopedPredictionWindow(UAbilitySystemComponent * AbilitySystemComponent,FPredictionKey InPredictionKey,bool InSetReplicatedPredictionKey)
```

AST · строки 387–406

```
389 Если (AbilitySystemComponent == nullptr)
391   Завершает вызов без значения
397 Если (AbilitySystemComponent->IsNetSimulating() == false)
399   Записывает в Owner значение AbilitySystemComponent
400   Вызывает check(Owner.IsValid())
401   Записывает в RestoreKey значение AbilitySystemComponent->ScopedPredictionKey
402   Записывает в AbilitySystemComponent->ScopedPredictionKey значение InPredictionKey
403   Записывает в ClearScopedPredictionKey значение true
404   Записывает в SetReplicatedPredictionKey значение InSetReplicatedPredictionKey
```

<a id="sym-615095"></a>

## FScopedPredictionWindow::FScopedPredictionWindow

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 408 · function

```
FScopedPredictionWindow::FScopedPredictionWindow(UAbilitySystemComponent * InAbilitySystemComponent,bool bCanGenerateNewKey)
```

AST · строки 408–482

```
413 Записывает в ClearScopedPredictionKey значение false
414 Записывает в SetReplicatedPredictionKey значение false
418 Если ((!InAbilitySystemComponent) || (InAbilitySystemComponent->IsBeingDestroyed()) || (!IsValidChecked(InAbilitySystemComponent) || InAbilitySystemComponent->IsUnreachable()))
420   Вызывает ABILITY_LOG(Verbose, TEXT("FScopedPredictionWindow() aborting due to Owner (ASC) being null, destroyed or pending kill / unreachable"))
421   Завершает вызов без значения
424 Записывает в Owner значение InAbilitySystemComponent
425 Если (!ensure(Owner.IsValid()) || InAbilitySystemComponent->IsNetSimulating() == false)
427   Завершает вызов без значения
431 Если (bCanGenerateNewKey)
433   Вызывает check(InAbilitySystemComponent != NULL)
434   Записывает в ClearScopedPredictionKey значение true
435   Записывает в RestoreKey значение InAbilitySystemComponent->ScopedPredictionKey
436   Вызывает InAbilitySystemComponent->ScopedPredictionKey.GenerateDependentPredictionKey()
439 Ветка препроцессора — #if !UE_BUILD_SHIPPING
441   Если (bCanGenerateNewKey && !RestoreKey.IsValidKey())
445     Объявляет — const UWorld* NetWorldPtr = Owner->GetWorld();
446     Объявляет — UNetDriver* NetDriver = NetWorldPtr ? NetWorldPtr->GetNetDriver() : nullptr;
447     Если (NetDriver && NetDriver->GetNetMode() == NM_Client)
449       Записывает в DebugSavedNetDriver значение NetDriver
450       Записывает в DebugSavedOnSendRPC значение NetDriver->SendRPCDel
451       Записывает в DebugBaseKeyOfChain значение InAbilitySystemComponent->ScopedPredictionKey.Current
453       Вызывает NetDriver->SendRPCDel.BindWeakLambda(InAbilitySystemComponent, [this, SendRPCDel = DebugSavedOnSendRPC](AActor* Actor, UFunction* Function, void* Parameters, FOutParmRec* OutParms, FFrame* Stack, UObject* SubObject, bool& bBlockSendRPC) { // Chain the previous RPC callback (e.g. packet loss simulation) SendRPCDel.ExecuteIfBound(Actor, Function, Parameters, OutParms, Stack, SubObject, bBlockSendRPC); // If we've already reset this, it's an indication this PredictionKey Chain has already been sent. if (!DebugBaseKeyOfChain.IsSet()) { return; } const FPredictionKey::KeyType BaseKey = DebugBaseKeyOfChain.GetValue(); // See if we are communicating a key based on this scope, if so, reset our debug value so as not to warn that it was never sent on Scope destruct. TArray<FPredictionKey> PassedInKeys = UE::AbilitySystem::Private::FindPredictionKeysInPropertyLink(Function->PropertyLink, static_cast<uint8_t*>(Parameters)); for (const FPredictionKey& PassedInKey : PassedInKeys) { if (PassedInKey.Current == BaseKey || PassedInKey.Base == BaseKey) { UE_LOGF(LogPredictionKey, Verbose, "Sent key %ls with %ls to confirm BaseKey %d", *PassedInKey.ToString(), *Function->GetName(), BaseKey); DebugBaseKeyOfChain.Reset(); break; } } })
```

<a id="sym-615096"></a>

## FScopedPredictionWindow::FScopedPredictionWindow::__anon4d4725af0102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 455 · function

```
FScopedPredictionWindow::FScopedPredictionWindow::__anon4d4725af0102(AActor* Actor, UFunction* Function, void* Parameters, FOutParmRec* OutParms, FFrame* Stack, UObject* SubObject, bool& bBlockSendRPC)
```

Лямбда AST · строки 455–478

```
454 Захват лямбды — [this, SendRPCDel = DebugSavedOnSendRPC]
457 Вызывает SendRPCDel.ExecuteIfBound(Actor, Function, Parameters, OutParms, Stack, SubObject, bBlockSendRPC)
460 Если (!DebugBaseKeyOfChain.IsSet())
462   Завершает вызов без значения
465 Объявляет — const FPredictionKey::KeyType BaseKey = DebugBaseKeyOfChain.GetValue();
468 Объявляет — TArray<FPredictionKey> PassedInKeys = UE::AbilitySystem::Private::FindPredictionKeysInPropertyLink(Function->PropertyLink, static_cast<uint8_t*>(Parameters));
469 Перебор — for (const FPredictionKey& PassedInKey : PassedInKeys)
471   Если (PassedInKey.Current == BaseKey || PassedInKey.Base == BaseKey)
473     Вызывает UE_LOGF(LogPredictionKey, Verbose, "Sent key %ls with %ls to confirm BaseKey %d", *PassedInKey.ToString(), *Function->GetName(), BaseKey)
474     Вызывает DebugBaseKeyOfChain.Reset()
475     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-615097"></a>

## FScopedPredictionWindow::~FScopedPredictionWindow

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 484 · function

```
FScopedPredictionWindow::~FScopedPredictionWindow()
```

AST · строки 484–541

```
486 Ветка препроцессора — #if !UE_BUILD_SHIPPING
488   Если (UNetDriver* NetDriver = DebugSavedNetDriver.Get())
490     Если (DebugBaseKeyOfChain.IsSet())
492       Объявляет — const FPredictionKey::KeyType BaseKey = DebugBaseKeyOfChain.GetValue();
493       Если (const FPredictionKeyDelegates::FDelegates* BoundDelegates = FPredictionKeyDelegates::Get().DelegateMap.Find(BaseKey))
495         Объявляет — const bool bIsBound = BoundDelegates->RejectedDelegates.Num() > 0 || BoundDelegates->CaughtUpDelegates.Num() > 0;
498         Вызывает UE_CLOGF(bIsBound, LogPredictionKey, Warning, "No key based off PredictionKey %d was communicated to the server during ScopedPredictionWindow. The PredictionKey has bound callbacks that can never be called (leak).", BaseKey)
501         Вызывает UE_CLOGF(!bIsBound, LogPredictionKey, Warning, "No key based off PredictionKey %d was communicated to the server during ScopedPredictionWindow. The PredictionKey is not bound, but has leaked an entry in FPredictionKeyDelegates.", BaseKey)
505     Записывает в NetDriver->SendRPCDel значение DebugSavedOnSendRPC
506     Вызывает DebugSavedOnSendRPC.Unbind()
507     Вызывает DebugSavedNetDriver.Reset()
508     Вызывает DebugBaseKeyOfChain.Reset()
512 Если (UAbilitySystemComponent* OwnerPtr = Owner.Get())
514   Если (SetReplicatedPredictionKey)
520     Если (OwnerPtr->ScopedPredictionKey.IsValidKey())
522       Объявляет — const bool bServerInitiatedKey = OwnerPtr->ScopedPredictionKey.IsServerInitiatedKey();
523       Объявляет — const bool bAllowAckServerInitiatedKey = UE::AbilitySystem::Private::CVarReplicateServerKeysAsAcknowledgedValue > 0;
524       Если (!bServerInitiatedKey || bAllowAckServerInitiatedKey)
526         Вызывает UE_CLOGF(bServerInitiatedKey, LogAbilitySystem, Warning, "Replicating Server Initiated PredictionKey %ls (this may stomp a client key leaving it unack'd). See CVarReplicateServerKeysAsAcknowledged", *OwnerPtr->ScopedPredictionKey.ToString())
527         Вызывает UE_VLOG_UELOG(OwnerPtr->GetOwnerActor(), LogPredictionKey, Verbose, TEXT("Server: ReplicatePredictionKey %s"), *OwnerPtr->ScopedPredictionKey.ToString())
528         Вызывает OwnerPtr->ReplicatedPredictionKeyMap.ReplicatePredictionKey(OwnerPtr->ScopedPredictionKey)
530       Иначе
532         Вызывает UE_LOGF(LogAbilitySystem, Verbose, "Server: NOT replicating PredictionKey %ls due to being server initiated. See CVarReplicateServerKeysAsAcknowledged.", *OwnerPtr->ScopedPredictionKey.ToString())
536   Если (ClearScopedPredictionKey)
538     Записывает в OwnerPtr->ScopedPredictionKey значение RestoreKey
```

<a id="sym-615098"></a>

## FScopedDiscardPredictions::FScopedDiscardPredictions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 545 · function

```
FScopedDiscardPredictions::FScopedDiscardPredictions(UAbilitySystemComponent * AbilitySystemComponent,EGasPredictionKeyResult HowToHandlePredictions)
```

AST · строки 545–565

```
546 Инициализирует — : PredictionKeyChainResult(HowToHandlePredictions)
548 Если (AbilitySystemComponent && !AbilitySystemComponent->IsOwnerActorAuthoritative())
550   Записывает в Owner значение AbilitySystemComponent
551   Записывает в KeyToRestoreOnOwner значение AbilitySystemComponent->ScopedPredictionKey
553   Если (HowToHandlePredictions == EGasPredictionKeyResult::SilentlyDrop)
555     Записывает в AbilitySystemComponent->ScopedPredictionKey значение FPredictionKey{}
557   Иначе
560     Вызывает UE_CLOGF(!GIsAutomationTesting && (UE::AbilitySystem::Private::CVarDependentChainBehaviorValue != 3), LogPredictionKey, Warning, "%s using EGasPredictionKeyResult = %d (which is != EGasPredicitonKeyResult::SilentlyDrop) with CVarDependentChainBehavior not set to proper value.", __func__, static_cast<int>(HowToHandlePredictions))
561     Вызывает AbilitySystemComponent->ScopedPredictionKey.GenerateDependentPredictionKey()
562     Записывает в BaseKeyToAck значение AbilitySystemComponent->ScopedPredictionKey
```

<a id="sym-615099"></a>

## FScopedDiscardPredictions::~FScopedDiscardPredictions

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 567 · function

```
FScopedDiscardPredictions::~FScopedDiscardPredictions()
```

AST · строки 567–590

```
569 Если (UAbilitySystemComponent* ASC = Owner.Get())
571   Записывает в ASC->ScopedPredictionKey значение KeyToRestoreOnOwner
572   Если (BaseKeyToAck.IsValidKey())
574     Если (PredictionKeyChainResult == EGasPredictionKeyResult::Accept)
576       Вызывает UE_LOGF(LogPredictionKey, Verbose, "%s Accepting chain ending with %ls", __func__, *BaseKeyToAck.ToString())
577       Вызывает FPredictionKeyDelegates::CatchUpTo(BaseKeyToAck.Current)
579     Иначе
579       Если (PredictionKeyChainResult == EGasPredictionKeyResult::Reject)
581         Вызывает UE_LOGF(LogPredictionKey, Verbose, "%s Rejecting chain starting with %ls", __func__, *BaseKeyToAck.ToString())
582         Вызывает FPredictionKeyDelegates::Reject(BaseKeyToAck.Current)
584       Иначе
586         Вызывает UE_LOGF(LogPredictionKey, Error, "%s had a valid BaseKeyToAck (%ls) but we were configured to Drop the Key (it should have been invalid)", __func__, *BaseKeyToAck.ToString())
```

<a id="sym-615100"></a>

## FReplicatedPredictionKeyItem::OnRep

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 594 · function

```
void FReplicatedPredictionKeyItem::OnRep(const FReplicatedPredictionKeyMap & InArray)
```

AST · строки 594–684

```
596 Объявляет — using namespace UE::AbilitySystem::Private;
599 Вызывает ABILITY_LOG(Verbose, TEXT("FReplicatedPredictionKeyItem::OnRep %s"), *PredictionKey.ToString())
600 Если (!UE_LOG_ACTIVE(LogAbilitySystem, Verbose))
602   Вызывает UE_LOGF(LogPredictionKey, Verbose, "FReplicatedPredictionKeyItem::OnRep %ls", *PredictionKey.ToString())
607 Если (PredictionKey.bIsServerInitiated)
609   Вызывает UE_LOGF(LogPredictionKey, Warning, "FReplicatedPredictionKeyItem::OnRep received Server Initiated Key %ls (which likely stomped a local key due to keymap hash collisions). This shouldn't happen if CVarReplicateServerKeysAsAcknowledged is 0.", *PredictionKey.ToString())
610   Завершает вызов без значения
614 Вызывает FPredictionKeyDelegates::CatchUpTo(PredictionKey.Current)
621 Объявляет — const int MaxKeyLagValue = FMath::Max(CVarMaxStaleKeysBeforeAckValue, FReplicatedPredictionKeyMap::KeyRingBufferSize);
624 Объявляет — constexpr int32 MaxKeyValue = std::numeric_limits<FPredictionKey::KeyType>::max();
625 Объявляет — int32 RangeMin = (PredictionKey.Current - MaxKeyLagValue) > 0 ? (PredictionKey.Current - MaxKeyLagValue) : MaxKeyValue + (PredictionKey.Current - MaxKeyLagValue);
626 Объявляет — int32 RangeMax = (PredictionKey.Current + MaxKeyLagValue) % MaxKeyValue;
629 Объявляет — const bool bRangeIsSafeZone = (RangeMax > RangeMin);
630 Если (!bRangeIsSafeZone)
633   Вызывает Swap(RangeMin, RangeMax)
637 Объявляет — TArray<FPredictionKey::KeyType> StalePredictionKeys;
638 Цикл — for (auto MapIt = FPredictionKeyDelegates::Get().DelegateMap.CreateIterator(); MapIt; ++MapIt)
640   Объявляет — const FPredictionKey::KeyType ExistingKey = MapIt.Key();
643   Объявляет — const bool bWithinRange = (ExistingKey >= RangeMin) && (ExistingKey <= RangeMax);
644   Если (bWithinRange ^ bRangeIsSafeZone)
646     Вызывает StalePredictionKeys.Add(ExistingKey)
651 Если (StalePredictionKeys.Num() > 0)
654   Вызывает StalePredictionKeys.Sort()
655   Перебор — for (FPredictionKey::KeyType Key : StalePredictionKeys)
657     Объявляет — const int32 KeyIndex = Key % InArray.KeyRingBufferSize;
658     Если (!ensure(InArray.PredictionKeys.IsValidIndex(KeyIndex)))
660       Переходит к следующей итерации — continue;
664     Объявляет — const FPredictionKey& ExistingKeyInSlot = InArray.PredictionKeys[KeyIndex].PredictionKey;
665     Вызывает UE_LOGF(LogPredictionKey, Warning, "UnAck'd PredictionKey %d in DelegateMap while OnRep %ls. This indicates keychains are created w/o being sent to & ack'd by the server. Last ack'd key in that slot was %ls.", Key, *PredictionKey.ToString(), *ExistingKeyInSlot.ToString())
667     Если (CVarStaleKeyBehaviorValue == 0)
670       Вызывает FPredictionKeyDelegates::CatchUpTo(Key)
672     Иначе
672       Если (CVarStaleKeyBehaviorValue == 1)
675         Вызывает FPredictionKeyDelegates::Reject(Key)
677       Иначе
680         Вызывает FPredictionKeyDelegates::Get().DelegateMap.Remove(Key)
```

<a id="sym-615101"></a>

## FReplicatedPredictionKeyMap::FReplicatedPredictionKeyMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 688 · function

```
FReplicatedPredictionKeyMap::FReplicatedPredictionKeyMap()
```

AST · строки 688–695

```
690 Вызывает PredictionKeys.SetNum(KeyRingBufferSize)
691 Перебор — for (FReplicatedPredictionKeyItem& Item : PredictionKeys)
693   Вызывает MarkItemDirty(Item)
```

<a id="sym-615102"></a>

## FReplicatedPredictionKeyMap::NetDeltaSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 697 · function

```
bool FReplicatedPredictionKeyMap::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms)
```

AST · строки 697–700

```
699 Возвращает FastArrayDeltaSerialize<FReplicatedPredictionKeyItem>(PredictionKeys, DeltaParms, *this)
```

<a id="sym-615103"></a>

## FReplicatedPredictionKeyMap::ReplicatePredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 702 · function

```
void FReplicatedPredictionKeyMap::ReplicatePredictionKey(FPredictionKey Key)
```

AST · строки 702–707

```
704 Объявляет — int32 Index = (Key.Current % KeyRingBufferSize);
705 Записывает в PredictionKeys[Index].PredictionKey значение Key
706 Вызывает MarkItemDirty(PredictionKeys[Index])
```

<a id="sym-615104"></a>

## FReplicatedPredictionKeyMap::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayPrediction.cpp, строка 709 · function

```
FString FReplicatedPredictionKeyMap::GetDebugString() const
```

AST · строки 709–721

```
711 Объявляет — FPredictionKey HighKey;
712 Перебор — for (const FReplicatedPredictionKeyItem& Item : PredictionKeys)
714   Если (Item.PredictionKey.Current > HighKey.Current)
716     Записывает в HighKey значение Item.PredictionKey
720 Возвращает HighKey.ToString()
```

<a id="sym-615105"></a>

## UGameplayTagReponseTable::UGameplayTagReponseTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayTagResponseTable.cpp, строка 16 · function

```
UGameplayTagReponseTable::UGameplayTagReponseTable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–27

```
17 Инициализирует — : Super(ObjectInitializer)
21 Записывает в Query.OwningTagQuery значение FGameplayTagQuery::BuildQuery( FGameplayTagQueryExpression() .AllTagsMatch() .AddTag(FGameplayTag()) )
26 Записывает в LastASCPurgeTime значение 0
```

<a id="sym-615106"></a>

## UGameplayTagReponseTable::PostLoad

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayTagResponseTable.cpp, строка 29 · function

```
void UGameplayTagReponseTable::PostLoad()
```

AST · строки 29–47

```
31 Вызывает Super::PostLoad()
34 Перебор — for (FGameplayTagResponseTableEntry& Entry : Entries)
36   Если (*Entry.Positive.ResponseGameplayEffect)
38     Вызывает Entry.Positive.ResponseGameplayEffects.Add(Entry.Positive.ResponseGameplayEffect)
39     Записывает в Entry.Positive.ResponseGameplayEffect значение nullptr
41   Если (*Entry.Negative.ResponseGameplayEffect)
43     Вызывает Entry.Negative.ResponseGameplayEffects.Add(Entry.Negative.ResponseGameplayEffect)
44     Записывает в Entry.Negative.ResponseGameplayEffect значение nullptr
```

<a id="sym-615107"></a>

## UGameplayTagReponseTable::RegisterResponseForEvents

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayTagResponseTable.cpp, строка 49 · function

```
void UGameplayTagReponseTable::RegisterResponseForEvents(UAbilitySystemComponent * ASC)
```

AST · строки 49–96

```
51 Если (RegisteredASCs.Contains(ASC))
53   Завершает вызов без значения
56 Объявляет — TArray<FGameplayTagResponseAppliedInfo> AppliedInfoList;
57 Вызывает AppliedInfoList.SetNum(Entries.Num())
59 Вызывает RegisteredASCs.Add(ASC, AppliedInfoList )
61 Цикл — for (int32 idx=0; idx < Entries.Num(); ++idx)
63   Объявляет — const FGameplayTagResponseTableEntry& Entry = Entries[idx];
64   Если (Entry.Positive.Tag.IsValid())
66     Вызывает ASC->RegisterGameplayTagEvent( Entry.Positive.Tag, EGameplayTagEventType::AnyCountChange ).AddUObject(this, &UGameplayTagReponseTable::TagResponseEvent, ASC, idx)
68   Если (Entry.Negative.Tag.IsValid())
70     Вызывает ASC->RegisterGameplayTagEvent( Entry.Negative.Tag, EGameplayTagEventType::AnyCountChange ).AddUObject(this, &UGameplayTagReponseTable::TagResponseEvent, ASC, idx)
75 Если (FPlatformTime::Seconds() - LastASCPurgeTime >= 300.0f)
77   Вызывает SCOPE_TIME_GUARD_MS(TEXT("GameplayTagReponseTableCleanup"), 1)
79   Объявляет — bool Removed = false;
80   Цикл — for (auto It = RegisteredASCs.CreateIterator(); It; ++It)
82     Если (It.Key().IsValid() == false)
84       Записывает в Removed значение true
85       Вызывает It.RemoveCurrent()
89   Если (Removed)
91     Вызывает RegisteredASCs.Compact()
94   Записывает в LastASCPurgeTime значение FPlatformTime::Seconds()
```

<a id="sym-615108"></a>

## UGameplayTagReponseTable::TagResponseEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayTagResponseTable.cpp, строка 98 · function

```
void UGameplayTagReponseTable::TagResponseEvent(const FGameplayTag Tag,int32 NewCount,UAbilitySystemComponent * ASC,int32 idx)
```

AST · строки 98–135

```
100 Если (!ensure(Entries.IsValidIndex(idx)))
102   Завершает вызов без значения
105 Объявляет — const FGameplayTagResponseTableEntry& Entry = Entries[idx];
106 Объявляет — int32 TotalCount = 0;
109 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ABILITY_TRT_CALC_COUNT)
111 Объявляет — int32 Positive = GetCount(Entry.Positive, ASC);
112 Объявляет — int32 Negative = GetCount(Entry.Negative, ASC);
114 Записывает в TotalCount значение Positive - Negative
117 Объявляет — TArray<FGameplayTagResponseAppliedInfo>& InfoList = RegisteredASCs.FindChecked(ASC);
118 Объявляет — FGameplayTagResponseAppliedInfo& Info = InfoList[idx];
120 Если (TotalCount < 0)
122   Вызывает Remove(ASC, Info.PositiveHandles)
123   Вызывает AddOrUpdate(ASC, Entry.Negative.ResponseGameplayEffects, TotalCount, Info.NegativeHandles)
125 Иначе
125   Если (TotalCount > 0)
127     Вызывает Remove(ASC, Info.NegativeHandles)
128     Вызывает AddOrUpdate(ASC, Entry.Positive.ResponseGameplayEffects, TotalCount, Info.PositiveHandles)
130   Иначе
132     Вызывает Remove(ASC, Info.PositiveHandles)
133     Вызывает Remove(ASC, Info.NegativeHandles)
```

<a id="sym-615109"></a>

## UGameplayTagReponseTable::GetCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayTagResponseTable.cpp, строка 137 · function

```
int32 UGameplayTagReponseTable::GetCount(const FGameplayTagReponsePair & Pair,UAbilitySystemComponent * ASC) const
```

AST · строки 137–150

```
139 Объявляет — int32 Count=0;
140 Если (Pair.Tag.IsValid())
142   Записывает в Count значение ASC->GetAggregatedStackCount(MakeQuery(Pair.Tag))
143   Если (Pair.SoftCountCap > 0)
145     Записывает в Count значение FMath::Min<int32>(Pair.SoftCountCap, Count)
149 Возвращает Count
```

<a id="sym-615110"></a>

## UGameplayTagReponseTable::Remove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayTagResponseTable.cpp, строка 152 · function

```
void UGameplayTagReponseTable::Remove(UAbilitySystemComponent * ASC,TArray<FActiveGameplayEffectHandle> & Handles)
```

AST · строки 152–163

```
154 Перебор — for (FActiveGameplayEffectHandle& Handle : Handles)
156   Если (Handle.IsValid())
158     Вызывает ASC->RemoveActiveGameplayEffect(Handle)
159     Вызывает Handle.Invalidate()
162 Вызывает Handles.Reset()
```

<a id="sym-615111"></a>

## UGameplayTagReponseTable::AddOrUpdate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/GameplayTagResponseTable.cpp, строка 165 · function

```
void UGameplayTagReponseTable::AddOrUpdate(UAbilitySystemComponent * ASC,const TArray<TSubclassOf<UGameplayEffect>> & ResponseGameplayEffects,int32 TotalCount,TArray<FActiveGameplayEffectHandle> & Handles)
```

AST · строки 165–189

```
167 Если (ResponseGameplayEffects.Num() > 0)
169   Если (Handles.Num() > 0)
172     Перебор — for (FActiveGameplayEffectHandle& Handle : Handles)
174       Вызывает ASC->SetActiveGameplayEffectLevel(Handle, TotalCount)
177   Иначе
179     Перебор — for (const TSubclassOf<UGameplayEffect>& ResponseGameplayEffect : ResponseGameplayEffects)
181       Объявляет — FActiveGameplayEffectHandle NewHandle = ASC->ApplyGameplayEffectToSelf(Cast<UGameplayEffect>(ResponseGameplayEffect->GetDefaultObject(false)), TotalCount, ASC->MakeEffectContext());
182       Если (NewHandle.IsValid())
184         Вызывает Handles.Add(NewHandle)
```

<a id="sym-615112"></a>

## FScalableFloat::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 22 · function

```
EDataValidationResult FScalableFloat::IsDataValid(FDataValidationContext & Context,const FString & PathName) const
```

AST · строки 22–88

```
24 Если (Curve.CurveTable)
26   Если (Curve.RowName.IsNone())
28     Вызывает Context.AddError(FText::Format(LOCTEXT("RowNameIsNone", "{0}: CurveTable Row is None"), FText::FromString(PathName)))
29     Возвращает EDataValidationResult::Invalid
32   Если (!Curve.CurveTable->FindCurve(Curve.RowName, PathName, false))
34     Вызывает Context.AddError(FText::Format(LOCTEXT("RowNameDoesNotExist", "{0}: RowName {1} does not exist in CurveTable {2}"), FText::FromString(PathName), FText::FromString(Curve.RowName.ToString()), FText::FromString(Curve.CurveTable.GetName())))
36     Возвращает EDataValidationResult::Invalid
39 Иначе
39   Если (RegistryType.IsValid())
41     Если (Curve.RowName.IsNone())
43       Вызывает Context.AddError(FText::Format(LOCTEXT("RegistryRowNameIsNone", "{0}: Registry CurveTable Row is None"), FText::FromString(PathName)))
44       Возвращает EDataValidationResult::Invalid
47     Объявляет — const UDataRegistrySubsystem* SubSystem = UDataRegistrySubsystem::Get();
48     Если (!SubSystem->IsConfigEnabled(false) || !SubSystem->AreRegistriesInitialized())
51       Если (Context.GetValidationUsecase() != EDataValidationUsecase::None)
53         Вызывает Context.AddWarning(FText::Format(LOCTEXT("DataRegistriesNotLoaded", "{0}: DataRegistries were not loaded in time for validation"), FText::FromString(PathName)))
58       Возвращает EDataValidationResult::NotValidated
63     Объявляет — float OutValue = 0.0f;
64     Объявляет — const FRealCurve* OutCurve = nullptr;
65     Объявляет — const FDataRegistryId DataRegistryId(RegistryType, Curve.RowName);
66     Объявляет — const FDataRegistryCacheGetResult GetCurveResult = SubSystem->EvaluateCachedCurve(OutValue, OutCurve, DataRegistryId, OutValue);
67     Если (!GetCurveResult)
69       Объявляет — FText WarningText = FText::Format(LOCTEXT("DataRegistryCurveDoesNotExist", "{0}: Specified DataRegistry Curve '{1}' does not exist (or was not loaded - you may need to load it to fix this message)"), FText::FromString(PathName), DataRegistryId.ToText());
72       Выбор ветви — switch (Context.GetValidationUsecase())
75         Ветка EDataValidationUsecase::Manual
76           Вызывает Context.AddWarning(WarningText)
77           Возвращает EDataValidationResult::NotValidated
80         Ветка default
81           Вызывает Context.AddMessage(EMessageSeverity::Info, WarningText)
82           Возвращает EDataValidationResult::NotValidated
87 Возвращает EDataValidationResult::Valid
```

<a id="sym-615113"></a>

## FScalableFloat::EvaluateCurveAtLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 91 · function

```
bool FScalableFloat::EvaluateCurveAtLevel(float & OutValue,const FRealCurve * & OutCurve,float Level,const FString & ContextString,bool bWarnIfInvalid) const
```

AST · строки 91–182

```
93 Если (!Curve.RowName.IsNone())
97   Объявляет — const int32 GlobalCachedCurveID = UCurveTable::GetGlobalCachedCurveID();
98   Если (LocalCachedCurveID != GlobalCachedCurveID)
100     Вызывает ClearCachedCurve()
103   Записывает в OutCurve значение CachedCurve
104   Если (OutCurve == nullptr)
107     Если (Curve.CurveTable)
109       Записывает в CachedCurve значение OutCurve = Curve.GetCurve(ContextString, bWarnIfInvalid)
110       Записывает в LocalCachedCurveID значение GlobalCachedCurveID
113     Иначе
113       Если (RegistryType.IsValid() && !IsEngineExitRequested())
115         Объявляет — UDataRegistrySubsystem* SubSystem = UDataRegistrySubsystem::Get();
116         Если (ensure(SubSystem))
119           Объявляет — float OutTempValue = 0.0f;
120           Объявляет — FDataRegistryCacheGetResult GetResult = SubSystem->EvaluateCachedCurve(OutTempValue, OutCurve, FDataRegistryId(RegistryType, Curve.RowName), Level);
122           Если (GetResult)
124             Если (GetResult.IsPersistent() && GetResult.GetVersionSource() == EDataRegistryCacheVersionSource::CurveTable)
127               Записывает в CachedCurve значение OutCurve
128               Записывает в LocalCachedCurveID значение GetResult.GetCacheVersion()
131             Записывает в OutValue значение Value * OutTempValue
132             Возвращает true
139   Если (OutCurve != nullptr)
141     Записывает в OutValue значение Value * OutCurve->Eval(Level)
142     Возвращает true
144   Иначе
147     Если (bWarnIfInvalid && !Curve.CurveTable)
150       Если (RegistryType.IsValid())
153         Вызывает ABILITY_LOG(Verbose, TEXT("FScalableFloat could not find curve for DataRegistryId %s:%s (%s)."), *RegistryType.ToString(), *Curve.RowName.ToString(), *ContextString)
155       Иначе
157         Вызывает ABILITY_LOG(Warning, TEXT("FScalableFloat has no CurveTable or DataRegistry for row %s (%s)."), *Curve.RowName.ToString(), *ContextString)
161     Записывает в OutValue значение Value
162     Возвращает false
165 Иначе
165   Если (bWarnIfInvalid)
168     Если (RegistryType.IsValid())
170       Вызывает ABILITY_LOG(Warning, TEXT("FScalableFloat has no row for DataRegistry %s (%s)."), *RegistryType.ToString(), *ContextString)
172     Иначе
172       Если (Curve.CurveTable)
174         Вызывает ABILITY_LOG(Warning, TEXT("FScalableFloat has no row for CurveTable %s (%s)."), *Curve.CurveTable->GetPathName(), *ContextString)
179 Записывает в OutCurve значение nullptr
180 Записывает в OutValue значение Value
181 Возвращает true
```

<a id="sym-615114"></a>

## FScalableFloat::GetValueAtLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 184 · function

```
float FScalableFloat::GetValueAtLevel(float Level,const FString * ContextString) const
```

AST · строки 184–194

```
186 Объявляет — float OutFloat;
187 Объявляет — const FRealCurve* FoundCurve;
188 Объявляет — static const FString DefaultContextString = TEXT("FScalableFloat::GetValueAtLevel");
191 Вызывает EvaluateCurveAtLevel(OutFloat, FoundCurve, Level, ContextString != nullptr ? *ContextString : DefaultContextString, ContextString != nullptr)
193 Возвращает OutFloat
```

<a id="sym-615115"></a>

## FScalableFloat::GetValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 196 · function

```
float FScalableFloat::GetValue(const FString * ContextString) const
```

Возвращает результат GetValueAtLevel с аргументами 0, ContextString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает GetValueAtLevel(0, ContextString)
```

<a id="sym-615116"></a>

## FScalableFloat::AsBool

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 201 · function

```
bool FScalableFloat::AsBool(float Level,const FString * ContextString) const
```

AST · строки 201–204

```
203 Возвращает GetValueAtLevel(Level, ContextString) > 0.0f
```

<a id="sym-615117"></a>

## FScalableFloat::AsInteger

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 206 · function

```
int32 FScalableFloat::AsInteger(float Level,const FString * ContextString) const
```

AST · строки 206–209

```
208 Возвращает (int32)GetValueAtLevel(Level, ContextString)
```

<a id="sym-615118"></a>

## FScalableFloat::SetValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 211 · function

```
void FScalableFloat::SetValue(float NewValue)
```

AST · строки 211–217

```
213 Записывает в Value значение NewValue
214 Записывает в Curve.CurveTable значение nullptr
215 Записывает в Curve.RowName значение NAME_None
216 Вызывает ClearCachedCurve()
```

<a id="sym-615119"></a>

## FScalableFloat::SetScalingValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 219 · function

```
void FScalableFloat::SetScalingValue(float InCoeffecient,FName InRowName,UCurveTable * InTable)
```

AST · строки 219–225

```
221 Записывает в Value значение InCoeffecient
222 Записывает в Curve.RowName значение InRowName
223 Записывает в Curve.CurveTable значение InTable
224 Вызывает ClearCachedCurve()
```

<a id="sym-615120"></a>

## FScalableFloat::ToSimpleString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 227 · function

```
FString FScalableFloat::ToSimpleString() const
```

AST · строки 227–238

```
229 Если (Curve.RowName != NAME_None)
231   Если (Curve.CurveTable)
233     Возвращает FString::Printf(TEXT("%.2f - %s@%s"), Value, *Curve.RowName.ToString(), *Curve.CurveTable->GetName())
235   Возвращает FString::Printf(TEXT("%.2f - %s:%s"), Value, *RegistryType.ToString(), *Curve.RowName.ToString())
237 Возвращает FString::Printf(TEXT("%.2f"), Value)
```

<a id="sym-615121"></a>

## FScalableFloat::IsValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 240 · function

```
bool FScalableFloat::IsValid() const
```

AST · строки 240–247

```
242 Объявляет — float OutFloat;
243 Объявляет — const FRealCurve* FoundCurve;
244 Объявляет — static const FString DefaultContextString = TEXT("FScalableFloat::IsValid");
246 Возвращает EvaluateCurveAtLevel(OutFloat, FoundCurve, 0.f, DefaultContextString, false)
```

<a id="sym-615122"></a>

## FScalableFloat::IsValidWithWarnings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 249 · function

```
bool FScalableFloat::IsValidWithWarnings(const FString & ContextString) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 249–252

```
251 Возвращает true
```

<a id="sym-615123"></a>

## FScalableFloat::SerializeFromMismatchedTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 254 · function

```
bool FScalableFloat::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 254–294

```
256 Если (Tag.Type == NAME_FloatProperty)
258   Объявляет — float OldValue;
259   Операция — Slot << OldValue
260   Записывает в *this значение FScalableFloat(OldValue)
262   Возвращает true
264 Иначе
264   Если (Tag.Type == NAME_IntProperty)
266     Объявляет — int32 OldValue;
267     Операция — Slot << OldValue
268     Записывает в *this значение FScalableFloat((float)OldValue)
270     Возвращает true
272   Иначе
272     Если (Tag.Type == NAME_Int8Property)
274       Объявляет — int8 OldValue;
275       Операция — Slot << OldValue
276       Записывает в *this значение FScalableFloat((float)OldValue)
278       Возвращает true
280     Иначе
280       Если (Tag.Type == NAME_Int16Property)
282         Объявляет — int16 OldValue;
283         Операция — Slot << OldValue
284         Записывает в *this значение FScalableFloat((float)OldValue)
286         Возвращает true
288       Иначе
288         Если (Tag.Type == NAME_BoolProperty)
290           Записывает в *this значение FScalableFloat(Tag.BoolVal ? 1.f : 0.f)
291           Возвращает true
293 Возвращает false
```

<a id="sym-615124"></a>

## FScalableFloat::PostSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 296 · function

```
void FScalableFloat::PostSerialize(const FArchive & Ar)
```

AST · строки 296–302

```
298 Если (Ar.IsLoading())
300   Вызывает ClearCachedCurve()
```

<a id="sym-615125"></a>

## FScalableFloat::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 304 · function

```
bool FScalableFloat::operator ==(const FScalableFloat & Other) const
```

AST · строки 304–307

```
306 Возвращает ((Other.Curve == Curve) && (Other.RegistryType == RegistryType) && (Other.Value == Value))
```

<a id="sym-615126"></a>

## FScalableFloat::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 309 · function

```
bool FScalableFloat::operator !=(const FScalableFloat & Other) const
```

AST · строки 309–312

```
311 Возвращает ((Other.Curve != Curve) || (Other.RegistryType != RegistryType) || (Other.Value != Value))
```

<a id="sym-615127"></a>

## FScalableFloat::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 314 · function

```
FScalableFloat & FScalableFloat::operator =(const FScalableFloat & Src)
```

Границы Ctags · строки 314–324

```
316 Записывает в Value значение Src.Value
317 Записывает в Curve значение Src.Curve
318 Записывает в RegistryType значение Src.RegistryType
321 Вызывает ClearCachedCurve()
323 Возвращает *this
```

<a id="sym-615128"></a>

## CheckForBadScalableFloats_r

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 344 · prototype

```
bool CheckForBadScalableFloats_r(void * Data,UStruct * Struct,UClass * Class)
```

[Разбор связанной реализации](symbols-0616.md#sym-615130)

<a id="sym-615129"></a>

## CheckForBadScalableFloats_Prop_r

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 346 · function

```
bool CheckForBadScalableFloats_Prop_r(void * Data,FProperty * Prop,UClass * Class)
```

AST · строки 346–412

```
348 Объявляет — void* InnerData = Prop->ContainerPtrToValuePtr<void>(Data);
350 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Prop);
351 Если (StructProperty)
353   Если (StructProperty->Struct == FScalableFloat::StaticStruct())
355     Объявляет — FScalableFloat* ThisScalableFloat = static_cast<FScalableFloat*>(InnerData);
356     Если (ThisScalableFloat)
358       Если (ThisScalableFloat->IsValid() == false)
360         Если (ThisScalableFloat->Curve.RowName == NAME_None)
363           Записывает в ThisScalableFloat->Curve.CurveTable значение nullptr
364           Записывает в ThisScalableFloat->RegistryType значение NAME_None
365           Вызывает GCurrentBadScalableFloat.Asset->MarkPackageDirty()
367         Иначе
367           Если (ThisScalableFloat->Curve.CurveTable == nullptr && !ThisScalableFloat->RegistryType.IsValid())
370             Записывает в ThisScalableFloat->Curve.RowName значение NAME_None
371             Вызывает GCurrentBadScalableFloat.Asset->MarkPackageDirty()
373           Иначе
375             Записывает в GCurrentBadScalableFloat.Property значение Prop
376             Записывает в GCurrentBadScalableFloat.String значение ThisScalableFloat->ToSimpleString()
378             Вызывает GCurrentBadScalableFloatList.Add(GCurrentBadScalableFloat)
381       Иначе
383         Если (ThisScalableFloat->Curve.RowName != NAME_None && ThisScalableFloat->Value != 1.f)
385           Записывает в GCurrentBadScalableFloat.Property значение Prop
386           Записывает в GCurrentBadScalableFloat.String значение ThisScalableFloat->ToSimpleString()
388           Вызывает GCurrentNaughtyScalableFloatList.Add(GCurrentBadScalableFloat)
393   Иначе
395     Вызывает CheckForBadScalableFloats_r(InnerData, StructProperty->Struct, Class)
399 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Prop);
400 Если (ArrayProperty)
402   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, InnerData);
403   Объявляет — int32 n = ArrayHelper.Num();
404   Цикл — for (int32 i=0; i < n; ++i)
406     Объявляет — void* ArrayData = ArrayHelper.GetRawPtr(i);
407     Вызывает CheckForBadScalableFloats_Prop_r(ArrayData, ArrayProperty->Inner, Class)
411 Возвращает false
```

<a id="sym-615130"></a>

## CheckForBadScalableFloats_r

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 414 · function

```
bool CheckForBadScalableFloats_r(void * Data,UStruct * Struct,UClass * Class)
```

AST · строки 414–424

```
416 Цикл — for (TFieldIterator<FProperty> FieldIt(Struct, EFieldIteratorFlags::IncludeSuper); FieldIt; ++FieldIt)
418   Объявляет — FProperty* Prop = *FieldIt;
419   Вызывает CheckForBadScalableFloats_Prop_r(Data, Prop, Class)
423 Возвращает false
```

<a id="sym-615131"></a>

## FindClassesWithScalableFloat_r

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 428 · prototype

```
bool FindClassesWithScalableFloat_r(const TArray<FString> & Args,UStruct * Struct,UClass * Class)
```

[Разбор связанной реализации](symbols-0616.md#sym-615133)

<a id="sym-615132"></a>

## FindClassesWithScalableFloat_Prop_r

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 430 · function

```
bool FindClassesWithScalableFloat_Prop_r(const TArray<FString> & Args,FProperty * Prop,UClass * Class)
```

AST · строки 430–453

```
432 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Prop);
433 Если (StructProperty)
435   Если (StructProperty->Struct == FScalableFloat::StaticStruct())
437     Возвращает true
440   Иначе
442     Возвращает FindClassesWithScalableFloat_r(Args, StructProperty->Struct, Class)
446 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Prop);
447 Если (ArrayProperty)
449   Возвращает FindClassesWithScalableFloat_Prop_r(Args, ArrayProperty->Inner, Class)
452 Возвращает false
```

<a id="sym-615133"></a>

## FindClassesWithScalableFloat_r

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 455 · function

```
bool FindClassesWithScalableFloat_r(const TArray<FString> & Args,UStruct * Struct,UClass * Class)
```

AST · строки 455–467

```
457 Цикл — for (TFieldIterator<FProperty> FieldIt(Struct, EFieldIteratorFlags::ExcludeSuper); FieldIt; ++FieldIt)
459   Объявляет — FProperty* Prop = *FieldIt;
460   Если (FindClassesWithScalableFloat_Prop_r(Args, Prop, Class))
462     Возвращает true
466 Возвращает false
```

<a id="sym-615134"></a>

## FindInvalidScalableFloats

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/ScalableFloat.cpp, строка 469 · function

```
void FindInvalidScalableFloats(const TArray<FString> & Args,bool ShowCoeffecients)
```

AST с фрагментами · строки 469–548

```
471 Вызывает GCurrentBadScalableFloatList.Empty()
473 Объявляет — TArray<UClass*> ClassesWithScalableFloats;
474 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
476   Объявляет — UClass* ThisClass = *ClassIt;
477   Если (FindClassesWithScalableFloat_r(Args, ThisClass, ThisClass))
479     Вызывает ClassesWithScalableFloats.Add(ThisClass)
480     Вызывает ABILITY_LOG(Warning, TEXT("Class has scalable float: %s"), *ThisClass->GetName())
484 Перебор — for (UClass* ThisClass : ClassesWithScalableFloats)
486   Объявляет — UObjectLibrary* ObjLibrary = nullptr;
487   Объявляет — TArray<FAssetData> AssetDataList;
488   Объявляет — TArray<FString> Paths;
489   Вызывает Paths.Add(TEXT("/Game/"))
492   Объявляет — FString PerfMessage = FString::Printf(TEXT("Loading %s via ObjectLibrary"), *ThisClass->GetName() );
493   Обновляет SCOPE_LOG_TIME_IN_SECONDS(*PerfMessage, nullptr) операцией ObjLibrary = с UObjectLibrary::CreateLibrary(ThisClass, true, true)
496   Вызывает ObjLibrary->LoadBlueprintAssetDataFromPaths(Paths, true)
497   Вызывает ObjLibrary->LoadAssetsFromAssetData()
498   Вызывает ObjLibrary->GetAssetDataList(AssetDataList)
500   Вызывает ABILITY_LOG( Warning, TEXT("Found: %d %s assets."), AssetDataList.Num(), *ThisClass->GetName())
504   Перебор — for (FAssetData Data: AssetDataList)
506     Объявляет — UPackage* ThisPackage = Data.GetPackage();
507     Объявляет — UBlueprint* ThisBlueprint = CastChecked<UBlueprint>(Data.GetAsset());
508     Объявляет — UClass* AssetClass = ThisBlueprint->GeneratedClass;
509     Объявляет — UObject* ThisCDO = AssetClass->GetDefaultObject();
511     Объявляет — FString PathName = ThisCDO->GetName();
512     Вызывает PathName.RemoveFromStart(TEXT("Default__"))
514     Записывает в GCurrentBadScalableFloat.Asset значение ThisCDO
518     Вызывает CheckForBadScalableFloats_r(ThisCDO, AssetClass, AssetClass)
523 Вызывает ABILITY_LOG( Error, TEXT(""))
524 Вызывает ABILITY_LOG( Error, TEXT(""))
526 Если (ShowCoeffecients == false)
529   Перебор — for ( FBadScalableFloat& BadFoo : GCurrentBadScalableFloatList)
531     Вызывает ABILITY_LOG( Error, TEXT(", %s, %s, %s,"), *BadFoo.Asset->GetFullName(), *BadFoo.Property->GetFullName(), *BadFoo.String )
535   Вызывает ABILITY_LOG( Error, TEXT(""))
536   Вызывает ABILITY_LOG( Error, TEXT("%d Errors total"), GCurrentBadScalableFloatList.Num() )
538 Иначе
540   Вызывает ABILITY_LOG( Error, TEXT("Non 1 coefficients: "))
542   Перебор — for ( FBadScalableFloat& BadFoo : GCurrentNaughtyScalableFloatList)
544     Вызывает ABILITY_LOG( Error, TEXT(", %s, %s, %s"), *BadFoo.Asset->GetFullName(), *BadFoo.Property->GetFullName(), *BadFoo.String )
```

<a id="sym-615135"></a>

## UE::MovieScene::ActorFromResolvedObject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 20 · function

```
AActor * UE::MovieScene::ActorFromResolvedObject(UObject * BoundObject)
```

AST · строки 20–34

```
22 Объявляет — AActor* Actor = Cast<AActor>(BoundObject);
23 Если (Actor)
25   Возвращает Actor
28 Если (UActorComponent* ActorComponent = Cast<UActorComponent>(BoundObject))
30   Возвращает ActorComponent->GetOwner()
33 Возвращает nullptr
```

<a id="sym-615136"></a>

## UE::MovieScene::ExecuteGameplayCueEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 37 · function

```
void UE::MovieScene::ExecuteGameplayCueEvent(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params,const FMovieSceneGameplayCueKey & GameplayCueKey,EGameplayCueEvent::Type Event)
```

AST · строки 37–174

```
39 Объявляет — auto OverrideHandler = [](AActor* InActor, FGameplayTag InTag, const FGameplayCueParameters& InParams, EGameplayCueEvent::Type InEvent) { UMovieSceneGameplayCueTrack::OnHandleCueEvent.Execute(InActor, InTag, InParams, InEvent); };
43 Объявляет — auto DefaultHandler = [](AActor* InActor, FGameplayTag InTag, const FGameplayCueParameters& InParams, EGameplayCueEvent::Type InEvent) { UAbilitySystemGlobals::Get().GetGameplayCueManager()->HandleGameplayCue(InActor, InTag, InEvent, InParams); };
48 Объявляет — void (*Handler)(AActor*, FGameplayTag, const FGameplayCueParameters&, EGameplayCueEvent::Type) = nullptr;
49 Если (UMovieSceneGameplayCueTrack::OnHandleCueEvent.IsBound())
51   Записывает в Handler значение OverrideHandler
53 Иначе
55   Записывает в Handler значение DefaultHandler
58 Объявляет — FGameplayCueParameters CueParameters;
59 Записывает в CueParameters.NormalizedMagnitude значение GameplayCueKey.NormalizedMagnitude
60 Записывает в CueParameters.RawMagnitude значение GameplayCueKey.NormalizedMagnitude
61 Записывает в CueParameters.MatchedTagName значение GameplayCueKey.Cue.GameplayCueTag
62 Записывает в CueParameters.OriginalTag значение GameplayCueKey.Cue.GameplayCueTag
63 Записывает в CueParameters.Location значение GameplayCueKey.Location
64 Записывает в CueParameters.Normal значение GameplayCueKey.Normal
65 Записывает в CueParameters.PhysicalMaterial значение GameplayCueKey.PhysicalMaterial
66 Записывает в CueParameters.GameplayEffectLevel значение GameplayCueKey.GameplayEffectLevel
67 Записывает в CueParameters.AbilityLevel значение GameplayCueKey.AbilityLevel
69 Если (GameplayCueKey.Instigator.IsValid())
71   Перебор — for (TWeakObjectPtr<> WeakObject : GameplayCueKey.Instigator.ResolveBoundObjects(Params.SequenceID, SharedPlaybackState))
73     Если (AActor* Actor = ActorFromResolvedObject(WeakObject.Get()))
75       Записывает в CueParameters.Instigator значение Actor
76       Выходит из ближайшего цикла или switch — break;
81 Если (GameplayCueKey.EffectCauser.IsValid())
83   Перебор — for (TWeakObjectPtr<> WeakObject : GameplayCueKey.EffectCauser.ResolveBoundObjects(Params.SequenceID, SharedPlaybackState))
85     Если (AActor* Actor = ActorFromResolvedObject(WeakObject.Get()))
87       Записывает в CueParameters.EffectCauser значение Actor
88       Выходит из ближайшего цикла или switch — break;
94 Если (Params.ObjectBindingID.IsValid())
96   Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = SharedPlaybackState->FindBoundObjects(Params.ObjectBindingID, Params.SequenceID);
97   Перебор — for (TWeakObjectPtr<> WeakObject : BoundObjects)
99     Объявляет — UObject* Object = WeakObject.Get();
100     Если (!Object)
102       Переходит к следующей итерации — continue;
105     Если (!GameplayCueKey.bAttachToBinding)
107       Записывает в CueParameters.TargetAttachComponent значение nullptr
110     Объявляет — AActor* Actor = Cast<AActor>(Object);
111     Если (!Actor)
113       Если (UActorComponent* ActorComponent = Cast<UActorComponent>(Object))
115         Записывает в Actor значение ActorComponent->GetOwner()
117         Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(Object);
118         Если (SceneComponent && GameplayCueKey.bAttachToBinding)
120           Записывает в CueParameters.TargetAttachComponent значение SceneComponent
124     Иначе
124       Если (GameplayCueKey.bAttachToBinding)
126         Записывает в CueParameters.TargetAttachComponent значение Actor->GetRootComponent()
129     Если (!Actor)
131       Переходит к следующей итерации — continue;
134     Если (GameplayCueKey.bAttachToBinding)
136       Если (CueParameters.TargetAttachComponent.Get() != nullptr)
138         Объявляет — FTransform Transform = FTransform::Identity;
140         Если (GameplayCueKey.AttachSocketName != NAME_None)
142           Записывает в Transform значение CueParameters.TargetAttachComponent->GetSocketTransform(GameplayCueKey.AttachSocketName, RTS_World)
144         Иначе
146           Записывает в Transform значение CueParameters.TargetAttachComponent->GetComponentTransform()
149         Записывает в CueParameters.Location значение Transform.TransformPositionNoScale(GameplayCueKey.Location)
150         Записывает в CueParameters.Normal значение Transform.TransformVectorNoScale(GameplayCueKey.Normal)
152       Иначе
154         Записывает в CueParameters.Location значение GameplayCueKey.Location
155         Записывает в CueParameters.Normal значение GameplayCueKey.Normal
159     Вызывает Handler(Actor, GameplayCueKey.Cue.GameplayCueTag, CueParameters, Event)
160     Если (Event == EGameplayCueEvent::OnActive)
162       Вызывает Handler(Actor, GameplayCueKey.Cue.GameplayCueTag, CueParameters, EGameplayCueEvent::WhileActive)
166 Иначе
168   Вызывает Handler(nullptr, GameplayCueKey.Cue.GameplayCueTag, CueParameters, Event)
169   Если (Event == EGameplayCueEvent::OnActive)
171     Вызывает Handler(nullptr, GameplayCueKey.Cue.GameplayCueTag, CueParameters, EGameplayCueEvent::WhileActive)
```

<a id="sym-615137"></a>

## UE::MovieScene::ExecuteGameplayCueEvent::__anon02d1f8eb0102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 40 · function

```
UE::MovieScene::ExecuteGameplayCueEvent::__anon02d1f8eb0102(AActor* InActor, FGameplayTag InTag, const FGameplayCueParameters& InParams, EGameplayCueEvent::Type InEvent)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — []
41 Вызывает UMovieSceneGameplayCueTrack::OnHandleCueEvent.Execute(InActor, InTag, InParams, InEvent)
```

<a id="sym-615138"></a>

## UE::MovieScene::ExecuteGameplayCueEvent::__anon02d1f8eb0202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 44 · function

```
UE::MovieScene::ExecuteGameplayCueEvent::__anon02d1f8eb0202(AActor* InActor, FGameplayTag InTag, const FGameplayCueParameters& InParams, EGameplayCueEvent::Type InEvent)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — []
45 Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->HandleGameplayCue(InActor, InTag, InEvent, InParams)
```

<a id="sym-615139"></a>

## FMovieSceneGameplayCueChannel::GetKeys

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 179 · function

```
void FMovieSceneGameplayCueChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 179–182

```
181 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-615140"></a>

## FMovieSceneGameplayCueChannel::GetKeyTimes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 184 · function

```
void FMovieSceneGameplayCueChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 184–187

```
186 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-615141"></a>

## FMovieSceneGameplayCueChannel::SetKeyTimes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 189 · function

```
void FMovieSceneGameplayCueChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 189–192

```
191 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
```

<a id="sym-615142"></a>

## FMovieSceneGameplayCueChannel::DuplicateKeys

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 194 · function

```
void FMovieSceneGameplayCueChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 194–197

```
196 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-615143"></a>

## FMovieSceneGameplayCueChannel::DeleteKeys

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 199 · function

```
void FMovieSceneGameplayCueChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 199–202

```
201 Вызывает GetData().DeleteKeys(InHandles)
```

<a id="sym-615144"></a>

## FMovieSceneGameplayCueChannel::DeleteKeysFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 204 · function

```
void FMovieSceneGameplayCueChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 204–207

```
206 Вызывает GetData().DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-615145"></a>

## FMovieSceneGameplayCueChannel::RemapTimes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 209 · function

```
void FMovieSceneGameplayCueChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 209–212

```
211 Вызывает GetData().RemapTimes(Retimer)
```

<a id="sym-615146"></a>

## FMovieSceneGameplayCueChannel::ComputeEffectiveRange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 214 · function

```
TRange<FFrameNumber> FMovieSceneGameplayCueChannel::ComputeEffectiveRange() const
```

AST · строки 214–217

```
216 Возвращает GetData().GetTotalRange()
```

<a id="sym-615147"></a>

## FMovieSceneGameplayCueChannel::GetNumKeys

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 219 · function

```
int32 FMovieSceneGameplayCueChannel::GetNumKeys() const
```

Возвращает результат KeyTimes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает KeyTimes.Num()
```

<a id="sym-615148"></a>

## FMovieSceneGameplayCueChannel::Reset

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 224 · function

```
void FMovieSceneGameplayCueChannel::Reset()
```

AST · строки 224–229

```
226 Вызывает KeyTimes.Reset()
227 Вызывает KeyValues.Reset()
228 Вызывает KeyHandles.Reset()
```

<a id="sym-615149"></a>

## FMovieSceneGameplayCueChannel::Offset

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 231 · function

```
void FMovieSceneGameplayCueChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 231–234

```
233 Вызывает GetData().Offset(DeltaPosition)
```

<a id="sym-615150"></a>

## UMovieSceneGameplayCueTriggerSection::UMovieSceneGameplayCueTriggerSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 238 · function

```
UMovieSceneGameplayCueTriggerSection::UMovieSceneGameplayCueTriggerSection(const FObjectInitializer & ObjInit)
```

AST · строки 238–244

```
239 Инициализирует — : Super(ObjInit)
241 Вызывает SetRange(TRange<FFrameNumber>::All())
243 Записывает в bRequiresTriggerHooks значение true
```

<a id="sym-615151"></a>

## UMovieSceneGameplayCueTriggerSection::CacheChannelProxy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 246 · function

```
EMovieSceneChannelProxyType UMovieSceneGameplayCueTriggerSection::CacheChannelProxy()
```

AST · строки 246–258

```
248 Ветка препроцессора — #if WITH_EDITOR
250   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(Channel, FMovieSceneChannelMetaData())
252   Ветка препроцессора — #else
254     Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(Channel)
257 Возвращает EMovieSceneChannelProxyType::Static
```

<a id="sym-615152"></a>

## UMovieSceneGameplayCueTriggerSection::Trigger

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 260 · function

```
void UMovieSceneGameplayCueTriggerSection::Trigger(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 260–272

```
262 Объявляет — TMovieSceneChannelData<const FMovieSceneGameplayCueKey> ChannelData = Channel.GetData();
263 Если (!ensureMsgf(ChannelData.GetValues().IsValidIndex(Params.TriggerIndex), TEXT("Invalid trigger index specified: %d (Num triggers in channel = %d)"), Params.TriggerIndex, ChannelData.GetValues().Num()))
265   Завершает вызов без значения
268 Если (Params.Context.GetStatus() == EMovieScenePlayerStatus::Playing && Params.Context.GetDirection() == EPlayDirection::Forwards && !Params.Context.IsSilent())
270   Вызывает UE::MovieScene::ExecuteGameplayCueEvent(SharedPlaybackState, Params, ChannelData.GetValues()[Params.TriggerIndex], EGameplayCueEvent::Executed)
```

<a id="sym-615153"></a>

## UMovieSceneGameplayCueSection::UMovieSceneGameplayCueSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 275 · function

```
UMovieSceneGameplayCueSection::UMovieSceneGameplayCueSection(const FObjectInitializer & ObjInit)
```

AST · строки 275–279

```
276 Инициализирует — : Super(ObjInit)
278 Записывает в bRequiresRangedHook значение true
```

<a id="sym-615154"></a>

## UMovieSceneGameplayCueSection::Begin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 281 · function

```
void UMovieSceneGameplayCueSection::Begin(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 281–287

```
283 Если (Params.Context.GetStatus() == EMovieScenePlayerStatus::Playing && Params.Context.GetDirection() == EPlayDirection::Forwards && !Params.Context.IsSilent())
285   Вызывает UE::MovieScene::ExecuteGameplayCueEvent(SharedPlaybackState, Params, Cue, EGameplayCueEvent::OnActive)
```

<a id="sym-615155"></a>

## UMovieSceneGameplayCueSection::Update

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 289 · function

```
void UMovieSceneGameplayCueSection::Update(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 289–295

```
291 Если (Params.Context.GetStatus() == EMovieScenePlayerStatus::Playing && Params.Context.GetDirection() == EPlayDirection::Forwards && !Params.Context.IsSilent())
293   Вызывает UE::MovieScene::ExecuteGameplayCueEvent(SharedPlaybackState, Params, Cue, EGameplayCueEvent::WhileActive)
```

<a id="sym-615156"></a>

## UMovieSceneGameplayCueSection::End

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueSections.cpp, строка 297 · function

```
void UMovieSceneGameplayCueSection::End(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST · строки 297–303

```
299 Если (Params.Context.GetStatus() == EMovieScenePlayerStatus::Playing && Params.Context.GetDirection() == EPlayDirection::Forwards && !Params.Context.IsSilent())
301   Вызывает UE::MovieScene::ExecuteGameplayCueEvent(SharedPlaybackState, Params, Cue, EGameplayCueEvent::Removed)
```

<a id="sym-615157"></a>

## UMovieSceneGameplayCueTrack::SetSequencerTrackHandler

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueTrack.cpp, строка 11 · function

```
void UMovieSceneGameplayCueTrack::SetSequencerTrackHandler(FMovieSceneGameplayCueEvent InGameplayCueTrackHandler)
```

Выполняет присваивание OnHandleCueEvent из InGameplayCueTrackHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в OnHandleCueEvent значение InGameplayCueTrackHandler
```

<a id="sym-615158"></a>

## UMovieSceneGameplayCueTrack::AddSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueTrack.cpp, строка 16 · function

```
void UMovieSceneGameplayCueTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает Sections.Add(&Section)
```

<a id="sym-615159"></a>

## UMovieSceneGameplayCueTrack::SupportsType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueTrack.cpp, строка 21 · function

```
bool UMovieSceneGameplayCueTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 21–24

```
23 Возвращает SectionClass == UMovieSceneGameplayCueSection::StaticClass()
```

<a id="sym-615160"></a>

## UMovieSceneGameplayCueTrack::CreateNewSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueTrack.cpp, строка 26 · function

```
UMovieSceneSection * UMovieSceneGameplayCueTrack::CreateNewSection()
```

AST · строки 26–29

```
28 Возвращает NewObject<UMovieSceneGameplayCueSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-615161"></a>

## UMovieSceneGameplayCueTrack::GetAllSections

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueTrack.cpp, строка 31 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneGameplayCueTrack::GetAllSections() const
```

Границы Ctags · строки 31–34

```
33 Возвращает Sections
```

<a id="sym-615162"></a>

## UMovieSceneGameplayCueTrack::HasSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueTrack.cpp, строка 36 · function

```
bool UMovieSceneGameplayCueTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает Sections.Contains(&Section)
```

<a id="sym-615163"></a>

## UMovieSceneGameplayCueTrack::IsEmpty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueTrack.cpp, строка 41 · function

```
bool UMovieSceneGameplayCueTrack::IsEmpty() const
```

AST · строки 41–44

```
43 Возвращает Sections.Num() == 0
```

<a id="sym-615164"></a>

## UMovieSceneGameplayCueTrack::RemoveAllAnimationData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueTrack.cpp, строка 46 · function

```
void UMovieSceneGameplayCueTrack::RemoveAllAnimationData()
```

AST · строки 46–49

```
47 Пустое тело функции.
```

<a id="sym-615165"></a>

## UMovieSceneGameplayCueTrack::RemoveSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueTrack.cpp, строка 51 · function

```
void UMovieSceneGameplayCueTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Sections.Remove(&Section)
```

<a id="sym-615166"></a>

## UMovieSceneGameplayCueTrack::RemoveSectionAt

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueTrack.cpp, строка 56 · function

```
void UMovieSceneGameplayCueTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex, 1. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Sections.RemoveAt(SectionIndex, 1)
```

<a id="sym-615167"></a>

## UMovieSceneGameplayCueTrack::GetDefaultDisplayName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Sequencer/MovieSceneGameplayCueTrack.cpp, строка 64 · function

```
FText UMovieSceneGameplayCueTrack::GetDefaultDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "GameplayAbilities", "DefaultSequencerTrackName", "Gameplay Cues". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает NSLOCTEXT("GameplayAbilities", "DefaultSequencerTrackName", "Gameplay Cues")
```

<a id="sym-615168"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 61 · prototype

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615183)

<a id="sym-615169"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 62 · prototype

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615184)

<a id="sym-615170"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::SerializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 64 · prototype

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615185)

<a id="sym-615171"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::DeserializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 65 · prototype

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615186)

<a id="sym-615172"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 67 · prototype

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615187)

<a id="sym-615173"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 68 · prototype

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615188)

<a id="sym-615174"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 70 · prototype

```
bool UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615189)

<a id="sym-615175"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 71 · prototype

```
bool UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615190)

<a id="sym-615176"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::CloneDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 73 · prototype

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615192)

<a id="sym-615177"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FreeDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 74 · prototype

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615193)

<a id="sym-615178"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::CollectNetReferences

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 76 · prototype

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615191)

<a id="sym-615179"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 82 · prototype

```
UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0616.md#sym-615195)

<a id="sym-615180"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 85 · prototype

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0616.md#sym-615196)

<a id="sym-615181"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 86 · prototype

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0616.md#sym-615197)

<a id="sym-615182"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 94 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FGameplayAbilityRepAnimMontageNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-615183"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 101 · function

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 101–149

```
103 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
105 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
107 Объявляет — const uint8 ReplicationFlags = Value.ReplicationFlags;
110 Вызывает Writer->WriteBits(ReplicationFlags, 2U)
113 Объявляет — FNetSerializeArgs NetSerializeArgs = {};
114 Записывает в NetSerializeArgs.NetSerializerConfig значение &StructNetSerializerConfigForBase
115 Записывает в NetSerializeArgs.Source значение NetSerializerValuePointer(&Value.GameplayAbilityRepAnimMontage)
116 Вызывает StructNetSerializer->Serialize(Context, NetSerializeArgs)
119 Если (ReplicationFlags & EReplicationFlags::ReplicatePosition)
121   Вызывает UE_NET_TRACE_SCOPE(Position, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
122   Объявляет — const FNetSerializer& FloatSerializer = UE_NET_GET_SERIALIZER(FFloatNetSerializer);
124   Объявляет — FNetSerializeArgs FloatNetSerializeArgs = {};
125   Записывает в FloatNetSerializeArgs.Version значение FloatSerializer.Version
126   Записывает в FloatNetSerializeArgs.Source значение NetSerializerValuePointer(&Value.Position)
127   Записывает в FloatNetSerializeArgs.NetSerializerConfig значение NetSerializerConfigParam(FloatSerializer.DefaultConfig)
128   Вызывает FloatSerializer.Serialize(Context, FloatNetSerializeArgs)
130 Иначе
132   Вызывает UE_NET_TRACE_SCOPE(SectionIdToPlay, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
133   Если (ReplicationFlags & EReplicationFlags::IsAnimMontage)
135     Вызывает Writer->WriteBits(Value.SectionIdToPlay, 7U)
139 Если ((ReplicationFlags & EReplicationFlags::IsAnimMontage) == 0U)
141   Объявляет — const FNetSerializer& FloatSerializer = UE_NET_GET_SERIALIZER(FFloatNetSerializer);
143   Объявляет — FNetSerializeArgs FloatNetSerializeArgs = {};
144   Записывает в FloatNetSerializeArgs.Version значение FloatSerializer.Version
145   Записывает в FloatNetSerializeArgs.Source значение NetSerializerValuePointer(&Value.BlendOutTime)
146   Записывает в FloatNetSerializeArgs.NetSerializerConfig значение NetSerializerConfigParam(FloatSerializer.DefaultConfig)
147   Вызывает FloatSerializer.Serialize(Context, FloatNetSerializeArgs)
```

<a id="sym-615184"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 151 · function

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 151–205

```
153 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
155 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
157 Объявляет — const uint8 ReplicationFlags = Reader->ReadBits(2U);
158 Записывает в Target.ReplicationFlags значение ReplicationFlags
161 Объявляет — FNetDeserializeArgs NetDeserializeArgs = {};
162 Записывает в NetDeserializeArgs.NetSerializerConfig значение &StructNetSerializerConfigForBase
163 Записывает в NetDeserializeArgs.Target значение NetSerializerValuePointer(&Target.GameplayAbilityRepAnimMontage)
164 Вызывает StructNetSerializer->Deserialize(Context, NetDeserializeArgs)
167 Если (ReplicationFlags & EReplicationFlags::ReplicatePosition)
169   Вызывает UE_NET_TRACE_SCOPE(Position, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
171   Объявляет — const FNetSerializer& FloatSerializer = UE_NET_GET_SERIALIZER(FFloatNetSerializer);
173   Объявляет — FNetDeserializeArgs FloatNetDeserializeArgs = {};
174   Записывает в FloatNetDeserializeArgs.Version значение FloatSerializer.Version
175   Записывает в FloatNetDeserializeArgs.Target значение NetSerializerValuePointer(&Target.Position)
176   Записывает в FloatNetDeserializeArgs.NetSerializerConfig значение NetSerializerConfigParam(FloatSerializer.DefaultConfig)
177   Вызывает FloatSerializer.Deserialize(Context, FloatNetDeserializeArgs)
178   Записывает в Target.SectionIdToPlay значение 0
180 Иначе
182   Вызывает UE_NET_TRACE_SCOPE(SectionIdToPlay, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
184   Записывает в Target.Position значение 0.f
185   Если (ReplicationFlags & EReplicationFlags::IsAnimMontage)
187     Записывает в Target.SectionIdToPlay значение Reader->ReadBits(7U)
189   Иначе
191     Записывает в Target.SectionIdToPlay значение 0U
195 Если ((ReplicationFlags & EReplicationFlags::IsAnimMontage) == 0U)
197   Объявляет — const FNetSerializer& FloatSerializer = UE_NET_GET_SERIALIZER(FFloatNetSerializer);
199   Объявляет — FNetDeserializeArgs FloatNetDeserializeArgs = {};
200   Записывает в FloatNetDeserializeArgs.Version значение FloatSerializer.Version
201   Записывает в FloatNetDeserializeArgs.Target значение NetSerializerValuePointer(&Target.BlendOutTime)
202   Записывает в FloatNetDeserializeArgs.NetSerializerConfig значение NetSerializerConfigParam(FloatSerializer.DefaultConfig)
203   Вызывает FloatSerializer.Deserialize(Context, FloatNetDeserializeArgs)
```

<a id="sym-615185"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::SerializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 207 · function

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 207–266

```
209 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
210 Объявляет — const QuantizedType& PrevValue = *reinterpret_cast<QuantizedType*>(Args.Prev);
212 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
215 Объявляет — const uint32 ReplicationFlags = Value.ReplicationFlags;
218 Вызывает Writer->WriteBits(ReplicationFlags, 2U)
221 Объявляет — FNetSerializeDeltaArgs NetSerializeDeltaArgs = {};
222 Записывает в NetSerializeDeltaArgs.Version значение 0
223 Записывает в NetSerializeDeltaArgs.NetSerializerConfig значение &StructNetSerializerConfigForBase
224 Записывает в NetSerializeDeltaArgs.Source значение NetSerializerValuePointer(&Value.GameplayAbilityRepAnimMontage)
225 Записывает в NetSerializeDeltaArgs.Prev значение NetSerializerValuePointer(&PrevValue.GameplayAbilityRepAnimMontage)
227 Вызывает StructNetSerializer->SerializeDelta(Context, NetSerializeDeltaArgs)
230 Если (ReplicationFlags & EReplicationFlags::ReplicatePosition)
232   Вызывает UE_NET_TRACE_SCOPE(Position, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
234   Объявляет — const FNetSerializer& FloatSerializer = UE_NET_GET_SERIALIZER(FFloatNetSerializer);
236   Объявляет — FNetSerializeDeltaArgs FloatNetSerializeDeltaArgs = {};
237   Записывает в FloatNetSerializeDeltaArgs.Version значение FloatSerializer.Version
238   Записывает в FloatNetSerializeDeltaArgs.Source значение NetSerializerValuePointer(&Value.Position)
239   Записывает в FloatNetSerializeDeltaArgs.Prev значение NetSerializerValuePointer(&PrevValue.Position)
240   Записывает в FloatNetSerializeDeltaArgs.NetSerializerConfig значение NetSerializerConfigParam(FloatSerializer.DefaultConfig)
241   Вызывает FloatSerializer.SerializeDelta(Context, FloatNetSerializeDeltaArgs)
243 Иначе
245   Вызывает UE_NET_TRACE_SCOPE(SectionIdToPlay, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
246   Если (ReplicationFlags & EReplicationFlags::IsAnimMontage)
248     Если (Writer->WriteBool(Value.SectionIdToPlay != PrevValue.SectionIdToPlay))
250       Вызывает Writer->WriteBits(Value.SectionIdToPlay, 7U)
255 Если ((ReplicationFlags & EReplicationFlags::IsAnimMontage) == 0U)
257   Объявляет — const FNetSerializer& FloatSerializer = UE_NET_GET_SERIALIZER(FFloatNetSerializer);
259   Объявляет — FNetSerializeDeltaArgs FloatNetSerializeDeltaArgs = {};
260   Записывает в FloatNetSerializeDeltaArgs.Version значение FloatSerializer.Version
261   Записывает в FloatNetSerializeDeltaArgs.Source значение NetSerializerValuePointer(&Value.BlendOutTime)
262   Записывает в FloatNetSerializeDeltaArgs.Prev значение NetSerializerValuePointer(&PrevValue.BlendOutTime)
263   Записывает в FloatNetSerializeDeltaArgs.NetSerializerConfig значение NetSerializerConfigParam(FloatSerializer.DefaultConfig)
264   Вызывает FloatSerializer.SerializeDelta(Context, FloatNetSerializeDeltaArgs)
```

<a id="sym-615186"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::DeserializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 268 · function

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 268–333

```
270 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
271 Объявляет — QuantizedType& Prev = *reinterpret_cast<QuantizedType*>(Args.Prev);
273 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
275 Объявляет — const uint32 ReplicationFlags = Reader->ReadBits(2U);
276 Записывает в Target.ReplicationFlags значение ReplicationFlags
278 Объявляет — FNetDeserializeDeltaArgs NetDeserializeDeltaArgs = {};
279 Записывает в NetDeserializeDeltaArgs.Version значение 0
280 Записывает в NetDeserializeDeltaArgs.NetSerializerConfig значение &StructNetSerializerConfigForBase
281 Записывает в NetDeserializeDeltaArgs.Target значение NetSerializerValuePointer(&Target.GameplayAbilityRepAnimMontage)
282 Записывает в NetDeserializeDeltaArgs.Prev значение NetSerializerValuePointer(&Prev.GameplayAbilityRepAnimMontage)
283 Вызывает StructNetSerializer->DeserializeDelta(Context, NetDeserializeDeltaArgs)
286 Если (ReplicationFlags & EReplicationFlags::ReplicatePosition)
288   Вызывает UE_NET_TRACE_SCOPE(Position, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
290   Объявляет — const FNetSerializer& FloatSerializer = UE_NET_GET_SERIALIZER(FFloatNetSerializer);
292   Объявляет — FNetDeserializeDeltaArgs FloatNetDeserializeDeltaArgs = {};
293   Записывает в FloatNetDeserializeDeltaArgs.Version значение FloatSerializer.Version
294   Записывает в FloatNetDeserializeDeltaArgs.Target значение NetSerializerValuePointer(&Target.Position)
295   Записывает в FloatNetDeserializeDeltaArgs.Prev значение NetSerializerValuePointer(&Prev.Position)
296   Записывает в FloatNetDeserializeDeltaArgs.NetSerializerConfig значение NetSerializerConfigParam(FloatSerializer.DefaultConfig)
297   Вызывает FloatSerializer.DeserializeDelta(Context, FloatNetDeserializeDeltaArgs)
298   Записывает в Target.SectionIdToPlay значение 0
300 Иначе
302   Вызывает UE_NET_TRACE_SCOPE(SectionIdToPlay, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
303   Записывает в Target.Position значение 0.f
305   Если (ReplicationFlags & EReplicationFlags::IsAnimMontage)
307     Если (Reader->ReadBool())
309       Записывает в Target.SectionIdToPlay значение Reader->ReadBits(7U)
311     Иначе
313       Записывает в Target.SectionIdToPlay значение Prev.SectionIdToPlay
316   Иначе
318     Записывает в Target.SectionIdToPlay значение 0
322 Если ((ReplicationFlags & EReplicationFlags::IsAnimMontage) == 0U)
324   Объявляет — const FNetSerializer& FloatSerializer = UE_NET_GET_SERIALIZER(FFloatNetSerializer);
326   Объявляет — FNetDeserializeDeltaArgs FloatNetDeserializeDeltaArgs = {};
327   Записывает в FloatNetDeserializeDeltaArgs.Version значение FloatSerializer.Version
328   Записывает в FloatNetDeserializeDeltaArgs.Target значение NetSerializerValuePointer(&Target.BlendOutTime)
329   Записывает в FloatNetDeserializeDeltaArgs.Prev значение NetSerializerValuePointer(&Prev.BlendOutTime)
330   Записывает в FloatNetDeserializeDeltaArgs.NetSerializerConfig значение NetSerializerConfigParam(FloatSerializer.DefaultConfig)
331   Вызывает FloatSerializer.DeserializeDelta(Context, FloatNetDeserializeDeltaArgs)
```

<a id="sym-615187"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 335 · function

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 335–383

```
337 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
338 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
340 Объявляет — uint32 ReplicationFlags = 0;
342 Обновляет ReplicationFlags операцией |= с SourceValue.bRepPosition == 1 ? EReplicationFlags::ReplicatePosition : 0U
343 Обновляет ReplicationFlags операцией |= с (SourceValue.Animation && SourceValue.Animation->IsA<UAnimMontage>()) ? EReplicationFlags::IsAnimMontage : 0U
345 Записывает в TargetValue.ReplicationFlags значение ReplicationFlags
348 Объявляет — FNetQuantizeArgs QuantizeArgs = {};
349 Записывает в QuantizeArgs.NetSerializerConfig значение &StructNetSerializerConfigForBase
350 Записывает в QuantizeArgs.Source значение Args.Source
351 Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(&TargetValue.GameplayAbilityRepAnimMontage)
352 Вызывает StructNetSerializer->Quantize(Context, QuantizeArgs)
354 Если (SourceValue.bRepPosition)
356   Записывает в TargetValue.Position значение SourceValue.Position
357   Записывает в TargetValue.SectionIdToPlay значение 0
359 Иначе
361   Записывает в TargetValue.Position значение 0.f
362   Если (ReplicationFlags & IsAnimMontage)
365     Записывает в TargetValue.SectionIdToPlay значение SourceValue.SectionIdToPlay
367   Иначе
370     Записывает в TargetValue.SectionIdToPlay значение 0
374 Если ((ReplicationFlags & IsAnimMontage) == 0U)
376   Записывает в TargetValue.BlendOutTime значение SourceValue.BlendOutTime
378 Иначе
381   Записывает в TargetValue.BlendOutTime значение 0.f
```

<a id="sym-615188"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 385 · function

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 385–427

```
387 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
388 Объявляет — SourceType& TargetValue = *reinterpret_cast<SourceType*>(Args.Target);
390 Объявляет — const uint32 ReplicationFlags = SourceValue.ReplicationFlags;
393 Объявляет — FNetDequantizeArgs DequantizeArgs = {};
394 Записывает в DequantizeArgs.NetSerializerConfig значение &StructNetSerializerConfigForBase
395 Записывает в DequantizeArgs.Source значение NetSerializerValuePointer(&SourceValue.GameplayAbilityRepAnimMontage)
396 Записывает в DequantizeArgs.Target значение Args.Target
397 Вызывает StructNetSerializer->Dequantize(Context, DequantizeArgs)
399 Если (ReplicationFlags & EReplicationFlags::ReplicatePosition)
401   Записывает в TargetValue.Position значение SourceValue.Position
402   Записывает в TargetValue.SectionIdToPlay значение 0
403   Записывает в TargetValue.SkipPositionCorrection значение 0
405 Иначе
407   Записывает в TargetValue.Position значение 0.f
408   Если (ReplicationFlags & IsAnimMontage)
410     Записывает в TargetValue.SectionIdToPlay значение SourceValue.SectionIdToPlay
412   Иначе
414     Записывает в TargetValue.SectionIdToPlay значение 0
416   Записывает в TargetValue.SkipPositionCorrection значение 1
419 Если (ReplicationFlags & IsAnimMontage)
421   Записывает в TargetValue.BlendOutTime значение 0.f
423 Иначе
425   Записывает в TargetValue.BlendOutTime значение SourceValue.BlendOutTime
```

<a id="sym-615189"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 429 · function

```
bool UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 429–490

```
431 Если (Args.bStateIsQuantized)
433   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
434   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
436   Если (Value0.ReplicationFlags != Value1.ReplicationFlags)
438     Возвращает false
442   Объявляет — FNetIsEqualArgs IsEqualArgs = Args;
443   Записывает в IsEqualArgs.NetSerializerConfig значение &StructNetSerializerConfigForBase
444   Записывает в IsEqualArgs.Source0 значение NetSerializerValuePointer(&Value0.GameplayAbilityRepAnimMontage)
445   Записывает в IsEqualArgs.Source1 значение NetSerializerValuePointer(&Value1.GameplayAbilityRepAnimMontage)
447   Если (!StructNetSerializer->IsEqual(Context, IsEqualArgs))
449     Возвращает false
452   Если (Value0.Position != Value1.Position || Value0.SectionIdToPlay != Value1.SectionIdToPlay || Value0.BlendOutTime != Value1.BlendOutTime)
454     Возвращает false
457 Иначе
459   Объявляет — const SourceType& SourceValue0 = *reinterpret_cast<const SourceType*>(Args.Source0);
460   Объявляет — const SourceType& SourceValue1 = *reinterpret_cast<const SourceType*>(Args.Source1);
463   Объявляет — FNetIsEqualArgs IsEqualArgs = Args;
464   Записывает в IsEqualArgs.NetSerializerConfig значение &StructNetSerializerConfigForBase
465   Записывает в IsEqualArgs.Source0 значение Args.Source0
466   Записывает в IsEqualArgs.Source1 значение Args.Source1
468   Если (!StructNetSerializer->IsEqual(Context, IsEqualArgs))
470     Возвращает false
474   Если (SourceValue0.bRepPosition && SourceValue0.Position != SourceValue1.Position)
476     Возвращает false
478   Иначе
478     Если (SourceValue0.SectionIdToPlay != SourceValue1.SectionIdToPlay)
480       Возвращает false
483   Если (SourceValue0.BlendOutTime != SourceValue1.BlendOutTime)
485     Возвращает false
489 Возвращает true
```

<a id="sym-615190"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 492 · function

```
bool UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 492–503

```
494 Объявляет — FNetValidateArgs ValidateArgs = {};
495 Записывает в ValidateArgs.NetSerializerConfig значение &StructNetSerializerConfigForBase
496 Записывает в ValidateArgs.Source значение NetSerializerValuePointer(Args.Source)
497 Если (!StructNetSerializer->Validate(Context, ValidateArgs))
499   Возвращает false
502 Возвращает true
```

<a id="sym-615191"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::CollectNetReferences

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 505 · function

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 505–513

```
507 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
509 Объявляет — FNetCollectReferencesArgs CollectReferencesArgs = Args;
510 Записывает в CollectReferencesArgs.NetSerializerConfig значение &StructNetSerializerConfigForBase
511 Записывает в CollectReferencesArgs.Source значение NetSerializerValuePointer(&Value.GameplayAbilityRepAnimMontage)
512 Вызывает StructNetSerializer->CollectNetReferences(Context, CollectReferencesArgs)
```

<a id="sym-615192"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::CloneDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 515 · function

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 515–525

```
517 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
518 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
520 Объявляет — FNetCloneDynamicStateArgs CloneDynamicStateArgs = {};
521 Записывает в CloneDynamicStateArgs.NetSerializerConfig значение &StructNetSerializerConfigForBase
522 Записывает в CloneDynamicStateArgs.Source значение NetSerializerValuePointer(&SourceValue.GameplayAbilityRepAnimMontage)
523 Записывает в CloneDynamicStateArgs.Target значение NetSerializerValuePointer(&TargetValue.GameplayAbilityRepAnimMontage)
524 Вызывает StructNetSerializer->CloneDynamicState(Context, CloneDynamicStateArgs)
```

<a id="sym-615193"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FreeDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 527 · function

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 527–535

```
529 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
531 Объявляет — FNetFreeDynamicStateArgs FreeDynamicStateArgs = {};
532 Записывает в FreeDynamicStateArgs.NetSerializerConfig значение &StructNetSerializerConfigForBase
533 Записывает в FreeDynamicStateArgs.Source значение NetSerializerValuePointer(&SourceValue.GameplayAbilityRepAnimMontage)
534 Вызывает StructNetSerializer->FreeDynamicState(Context, FreeDynamicStateArgs)
```

<a id="sym-615194"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 538 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayAbilityRepAnimMontage,FGameplayAbilityRepAnimMontageNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-615195"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 540 · function

```
UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayAbilityRepAnimMontage. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 540–543

```
542 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayAbilityRepAnimMontage)
```

<a id="sym-615196"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 545 · function

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayAbilityRepAnimMontage. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 545–548

```
547 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayAbilityRepAnimMontage)
```

<a id="sym-615197"></a>

## UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityRepAnimMontageNetSerializer.cpp, строка 550 · function

```
void UE::Net::FGameplayAbilityRepAnimMontageNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

Границы Ctags · строки 550–581

```
564 Объявляет — const UStruct* BaseStruct = FGameplayAbilityRepAnimMontage::StaticStruct();
565 Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
566 Записывает в Params.SkipCheckForCustomNetSerializerForStruct значение 1U
567 Записывает в StructNetSerializerConfigForBase.StateDescriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(BaseStruct, Params)
569 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfigForBase.StateDescriptor.GetReference();
570 Вызывает check(Descriptor != nullptr)
573 Вызывает ValidateForwardingNetSerializerTraits(&UE_NET_GET_SERIALIZER(FGameplayAbilityRepAnimMontageNetSerializer), Descriptor->Traits)
576 Объявляет — constexpr SIZE_T OffsetOfGameplayAbilityRepAnimMontage = offsetof(FQuantizedType, GameplayAbilityRepAnimMontage);
577 Если ((sizeof(FQuantizedType::GameplayAbilityRepAnimMontage) < Descriptor->InternalSize) || (((OffsetOfGameplayAbilityRepAnimMontage/Descriptor->InternalAlignment)*Descriptor->InternalAlignment) != OffsetOfGameplayAbilityRepAnimMontage))
579   Вызывает LowLevelFatalError(TEXT("FQuantizedType::GameplayAbilityRepAnimMontage has size %u but requires size %u and alignment %u."), uint32(sizeof(FQuantizedType::GameplayAbilityRepAnimMontage)), uint32(Descriptor->InternalSize), uint32(Descriptor->InternalAlignment))
```

<a id="sym-615198"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::GetArray

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 19 · prototype

```
TArrayView<TSharedPtr<FGameplayAbilityTargetData>> UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::GetArray(FGameplayAbilityTargetDataHandle & ArrayContainer)
```

[Разбор связанной реализации](symbols-0616.md#sym-615230)

<a id="sym-615199"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::SetArrayNum

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 20 · prototype

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::SetArrayNum(FGameplayAbilityTargetDataHandle & ArrayContainer,SIZE_T Num)
```

[Разбор связанной реализации](symbols-0616.md#sym-615231)

<a id="sym-615200"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 44 · prototype

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615218)

<a id="sym-615201"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 45 · prototype

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615219)

<a id="sym-615202"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::SerializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 47 · prototype

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615220)

<a id="sym-615203"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::DeserializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 48 · prototype

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615221)

<a id="sym-615204"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 50 · prototype

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615222)

<a id="sym-615205"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 51 · prototype

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615223)

<a id="sym-615206"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 53 · prototype

```
bool UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615224)

<a id="sym-615207"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 54 · prototype

```
bool UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615225)

<a id="sym-615208"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::CloneDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 56 · prototype

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615226)

<a id="sym-615209"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FreeDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 57 · prototype

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615227)

<a id="sym-615210"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::CollectNetReferences

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 59 · prototype

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615228)

<a id="sym-615211"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::InitTypeCache

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 61 · prototype

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::InitTypeCache()
```

[Разбор связанной реализации](symbols-0616.md#sym-615229)

<a id="sym-615212"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 67 · prototype

```
UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0616.md#sym-615233)

<a id="sym-615213"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 68 · prototype

```
UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0616.md#sym-615234)

<a id="sym-615214"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 71 · prototype

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0616.md#sym-615235)

<a id="sym-615215"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 72 · prototype

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0616.md#sym-615236)

<a id="sym-615216"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 73 · prototype

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated()
```

[Разбор связанной реализации](symbols-0616.md#sym-615237)

<a id="sym-615217"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 80 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FGameplayAbilityTargetDataHandleNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-615218"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 86 · function

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 86–97

```
88 Объявляет — FNetBitStreamWriter& Writer = *Context.GetBitStreamWriter();
89 Объявляет — const FQuantizedType& SourceValue = *reinterpret_cast<const FQuantizedType*>(Args.Source);
91 Вызывает Writer.WriteBits(SourceValue.UniqueId, 8U)
94 Объявляет — FNetSerializeArgs InternalArgs = Args;
95 Записывает в InternalArgs.Source значение NetSerializerValuePointer(&SourceValue.InternalQuantizedType)
96 Вызывает InternalSerializerType::Serialize(Context, InternalArgs)
```

<a id="sym-615219"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 99 · function

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 99–110

```
101 Объявляет — FNetBitStreamReader& Reader = *Context.GetBitStreamReader();
102 Объявляет — FQuantizedType& TargetValue = *reinterpret_cast<FQuantizedType*>(Args.Target);
104 Записывает в TargetValue.UniqueId значение Reader.ReadBits(8U)
107 Объявляет — FNetDeserializeArgs InternalArgs = Args;
108 Записывает в InternalArgs.Target значение NetSerializerValuePointer(&TargetValue.InternalQuantizedType)
109 Вызывает InternalSerializerType::Deserialize(Context, InternalArgs)
```

<a id="sym-615220"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::SerializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 112 · function

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

Передаёт управление Serialize с аргументами Context, Args. Сам вызов записан как отдельная инструкция.

AST · строки 112–116

```
115 Вызывает Serialize(Context, Args)
```

<a id="sym-615221"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::DeserializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 118 · function

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

Передаёт управление Deserialize с аргументами Context, Args. Сам вызов записан как отдельная инструкция.

AST · строки 118–122

```
121 Вызывает Deserialize(Context, Args)
```

<a id="sym-615222"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 124 · function

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 124–135

```
126 Объявляет — const FGameplayAbilityTargetDataHandleNetSerializer::SourceType& SourceValue = *reinterpret_cast<const FGameplayAbilityTargetDataHandleNetSerializer::SourceType*>(Args.Source);
127 Объявляет — FQuantizedType& TargetValue = *reinterpret_cast<FQuantizedType*>(Args.Target);
129 Записывает в TargetValue.UniqueId значение SourceValue.UniqueId
132 Объявляет — FNetQuantizeArgs InternalArgs = Args;
133 Записывает в InternalArgs.Target значение NetSerializerValuePointer(&TargetValue.InternalQuantizedType)
134 Вызывает InternalSerializerType::Quantize(Context, InternalArgs)
```

<a id="sym-615223"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 137 · function

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 137–148

```
139 Объявляет — FGameplayAbilityTargetDataHandleNetSerializer::SourceType& TargetValue = *reinterpret_cast<FGameplayAbilityTargetDataHandleNetSerializer::SourceType*>(Args.Target);
140 Объявляет — const FQuantizedType& SourceValue = *reinterpret_cast<const FQuantizedType*>(Args.Source);
142 Записывает в TargetValue.UniqueId значение SourceValue.UniqueId
145 Объявляет — FNetDequantizeArgs InternalArgs = Args;
146 Записывает в InternalArgs.Source значение NetSerializerValuePointer(&SourceValue.InternalQuantizedType)
147 Вызывает InternalSerializerType::Dequantize(Context, InternalArgs)
```

<a id="sym-615224"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 150 · function

```
bool UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 150–175

```
152 Если (Args.bStateIsQuantized)
154   Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
155   Объявляет — const FQuantizedType& ValueA = *reinterpret_cast<const FQuantizedType*>(Args.Source0);
156   Объявляет — const FQuantizedType& ValueB = *reinterpret_cast<const FQuantizedType*>(Args.Source1);
158   Если (ValueA.UniqueId != ValueB.UniqueId)
160     Возвращает false
164   Объявляет — FNetIsEqualArgs InternalArgs = Args;
165   Записывает в InternalArgs.Source0 значение NetSerializerValuePointer(&ValueA.InternalQuantizedType)
166   Записывает в InternalArgs.Source1 значение NetSerializerValuePointer(&ValueB.InternalQuantizedType)
167   Возвращает InternalSerializerType::IsEqual(Context, InternalArgs)
169 Иначе
171   Объявляет — const SourceType& ValueA = *reinterpret_cast<const SourceType*>(Args.Source0);
172   Объявляет — const SourceType& ValueB = *reinterpret_cast<const SourceType*>(Args.Source1);
173   Возвращает ValueA == ValueB
```

<a id="sym-615225"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 177 · function

```
bool UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

Возвращает результат InternalSerializerType::Validate с аргументами Context, Args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает InternalSerializerType::Validate(Context, Args)
```

<a id="sym-615226"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::CloneDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 182 · function

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 182–192

```
184 Объявляет — const FQuantizedType& SourceValue = *reinterpret_cast<const FQuantizedType*>(Args.Source);
185 Объявляет — FQuantizedType& TargetValue = *reinterpret_cast<FQuantizedType*>(Args.Target);
188 Объявляет — FNetCloneDynamicStateArgs InternalArgs = Args;
189 Записывает в InternalArgs.Source значение NetSerializerValuePointer(&SourceValue.InternalQuantizedType)
190 Записывает в InternalArgs.Target значение NetSerializerValuePointer(&TargetValue.InternalQuantizedType)
191 Вызывает InternalSerializerType::CloneDynamicState(Context, InternalArgs)
```

<a id="sym-615227"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FreeDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 194 · function

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 194–202

```
196 Объявляет — FQuantizedType& SourceValue = *reinterpret_cast<FQuantizedType*>(Args.Source);
199 Объявляет — FNetFreeDynamicStateArgs InternalArgs = Args;
200 Записывает в InternalArgs.Source значение NetSerializerValuePointer(&SourceValue.InternalQuantizedType)
201 Вызывает InternalSerializerType::FreeDynamicState(Context, InternalArgs)
```

<a id="sym-615228"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::CollectNetReferences

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 204 · function

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 204–212

```
206 Объявляет — FQuantizedType& SourceValue = *reinterpret_cast<FQuantizedType*>(Args.Source);
209 Объявляет — FNetCollectReferencesArgs InternalArgs = Args;
210 Записывает в InternalArgs.Source значение NetSerializerValuePointer(&SourceValue.InternalQuantizedType)
211 Вызывает InternalSerializerType::CollectNetReferences(Context, InternalArgs)
```

<a id="sym-615229"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::InitTypeCache

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 214 · function

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::InitTypeCache()
```

AST · строки 214–222

```
218 Если (bIsPostFreezeCalled)
220   Вызывает InternalSerializerType::InitTypeCache<FGameplayAbilityTargetDataHandleNetSerializer>()
```

<a id="sym-615230"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::GetArray

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 224 · function

```
TArrayView<TSharedPtr<FGameplayAbilityTargetData>> UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::GetArray(FGameplayAbilityTargetDataHandle & ArrayContainer)
```

Возвращает результат MakeArrayView с аргументами ArrayContainer.Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает MakeArrayView(ArrayContainer.Data)
```

<a id="sym-615231"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::SetArrayNum

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 229 · function

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::SetArrayNum(FGameplayAbilityTargetDataHandle & ArrayContainer,SIZE_T Num)
```

AST · строки 229–232

```
231 Вызывает ArrayContainer.Data.SetNum(static_cast<SSIZE_T>(Num))
```

<a id="sym-615232"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 235 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayAbilityTargetDataHandle,FGameplayAbilityTargetDataHandleNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-615233"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 237 · function

```
UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates()
```

Границы Ctags · строки 237–240

```
239 Пустое тело функции.
```

<a id="sym-615234"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 242 · function

```
UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayAbilityTargetDataHandle. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 242–245

```
244 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayAbilityTargetDataHandle)
```

<a id="sym-615235"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 247 · function

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayAbilityTargetDataHandle. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 247–250

```
249 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayAbilityTargetDataHandle)
```

<a id="sym-615236"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 252 · function

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

Выполняет присваивание bIsPostFreezeCalled из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 252–255

```
254 Записывает в bIsPostFreezeCalled значение true
```

<a id="sym-615237"></a>

## UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 257 · function

```
void UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated()
```

Передаёт управление InitGameplayAbilityTargetDataHandleNetSerializerTypeCache без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 257–260

```
259 Вызывает InitGameplayAbilityTargetDataHandleNetSerializerTypeCache()
```

<a id="sym-615238"></a>

## InitGameplayAbilityTargetDataHandleNetSerializerTypeCache

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetDataHandleNetSerializer.cpp, строка 265 · function

```
void InitGameplayAbilityTargetDataHandleNetSerializerTypeCache()
```

Передаёт управление UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::InitTypeCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает UE::Net::FGameplayAbilityTargetDataHandleNetSerializer::InitTypeCache()
```

<a id="sym-615239"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 47 · prototype

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615256)

<a id="sym-615240"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 48 · prototype

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615257)

<a id="sym-615241"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::SerializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 50 · prototype

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615258)

<a id="sym-615242"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::DeserializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 51 · prototype

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615259)

<a id="sym-615243"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 53 · prototype

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615260)

<a id="sym-615244"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 54 · prototype

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615261)

<a id="sym-615245"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 56 · prototype

```
bool UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615262)

<a id="sym-615246"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 57 · prototype

```
bool UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615263)

<a id="sym-615247"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::CloneDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 59 · prototype

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615265)

<a id="sym-615248"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FreeDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 60 · prototype

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615266)

<a id="sym-615249"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::CollectNetReferences

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 62 · prototype

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615264)

<a id="sym-615250"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::CopyReplicatedFields

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 65 · prototype

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::CopyReplicatedFields(SourceType & Target,const SourceType & Source,EGameplayAbilityTargetingLocationType::Type Type)
```

[Разбор связанной реализации](symbols-0616.md#sym-615267)

<a id="sym-615251"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 70 · prototype

```
UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0616.md#sym-615268)

<a id="sym-615252"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 73 · prototype

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0616.md#sym-615269)

<a id="sym-615253"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 74 · prototype

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0616.md#sym-615270)

<a id="sym-615254"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FNetSerializerRegistryDelegates::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 77 · prototype

```
UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FNetSerializerRegistryDelegates::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayAbilityTargetingLocationInfo,FGameplayAbilityTargetingLocationInfoNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-615255"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 89 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FGameplayAbilityTargetingLocationInfoNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-615256"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 93 · function

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 93–132

```
95 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
97 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
99 Объявляет — const uint32 LocationType = Value.LocationType;
101 Вызывает UE_NET_TRACE_SCOPE(LocationType, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
102 Вызывает Writer->WriteBits(LocationType, LocationTypeBitCount)
106 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfig.StateDescriptor.GetReference();
107 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
108 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
109 Объявляет — const FReplicationStateMemberDebugDescriptor* MemberDebugDescriptors = Descriptor->MemberDebugDescriptors;
111 Объявляет — uint32 MemberMaskStorage = LocationTypeChangemasks[LocationType];
112 Объявляет — const FNetBitArrayView MemberMask(&MemberMaskStorage, sizeof(MemberMaskStorage)*8U, FNetBitArrayView::NoResetNoValidate);
113 Объявляет — const uint32 RelevantMemberCount = GetBitsNeeded(MemberMaskStorage);
114 Цикл — for (uint32 MemberIt = 0, MemberEndIt = RelevantMemberCount; MemberIt != MemberEndIt; ++MemberIt)
116   Если (!MemberMask.GetBit(MemberIt))
118     Переходит к следующей итерации — continue;
121   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(MemberDebugDescriptors[MemberIt].DebugName, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
123   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
124   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIt];
126   Объявляет — FNetSerializeArgs SerializeArgs;
127   Записывает в SerializeArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
128   Записывает в SerializeArgs.Source значение reinterpret_cast<NetSerializerValuePointer>(&Value.TargetingLocationInfo) + MemberDescriptor.InternalMemberOffset
129   Вызывает MemberSerializerDescriptor.Serializer->Serialize(Context, SerializeArgs)
```

<a id="sym-615257"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 134 · function

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 134–198

```
136 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
138 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
141 Объявляет — QuantizedType TempValue = {};
143 Объявляет — uint8 LocationType;
145 Вызывает UE_NET_TRACE_SCOPE(LocationType, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
146 Записывает в LocationType значение Reader->ReadBits(LocationTypeBitCount)
147 Если (LocationType > EGameplayAbilityTargetingLocationType::SocketTransform)
149   Вызывает Context.SetError(GNetError_InvalidValue)
150   Завершает вызов без значения
153 Записывает в TempValue.LocationType значение static_cast<uint8>(LocationType)
157 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfig.StateDescriptor.GetReference();
158 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
159 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
160 Объявляет — const FReplicationStateMemberDebugDescriptor* MemberDebugDescriptors = Descriptor->MemberDebugDescriptors;
162 Объявляет — uint32 MemberMaskStorage = LocationTypeChangemasks[LocationType];
163 Объявляет — const FNetBitArrayView MemberMask(&MemberMaskStorage, sizeof(MemberMaskStorage)*8U, FNetBitArrayView::NoResetNoValidate);
164 Объявляет — const uint32 RelevantMemberCount = GetBitsNeeded(MemberMaskStorage);
165 Цикл — for (uint32 MemberIt = 0, MemberEndIt = RelevantMemberCount; MemberIt != MemberEndIt; ++MemberIt)
167   Если (!MemberMask.GetBit(MemberIt))
169     Переходит к следующей итерации — continue;
172   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(MemberDebugDescriptors[MemberIt].DebugName, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
174   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
175   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIt];
177   Объявляет — FNetDeserializeArgs DeserializeArgs;
178   Записывает в DeserializeArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
179   Записывает в DeserializeArgs.Target значение reinterpret_cast<NetSerializerValuePointer>(&TempValue.TargetingLocationInfo) + MemberDescriptor.InternalMemberOffset
180   Вызывает MemberSerializerDescriptor.Serializer->Deserialize(Context, DeserializeArgs)
182   Если (Context.HasErrorOrOverflow())
184     Завершает вызов без значения
191 Объявляет — FNetFreeDynamicStateArgs FreeArgs;
192 Записывает в FreeArgs.NetSerializerConfig значение &StructNetSerializerConfig
193 Записывает в FreeArgs.Source значение NetSerializerValuePointer(&Target)
194 Вызывает StructNetSerializer->FreeDynamicState(Context, FreeArgs)
197 Записывает в Target значение TempValue
```

<a id="sym-615258"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::SerializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 200 · function

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 200–203

```
202 Вызывает NetSerializeDeltaDefault<Serialize>(Context, Args)
```

<a id="sym-615259"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::DeserializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 205 · function

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 205–208

```
207 Вызывает NetDeserializeDeltaDefault<Deserialize>(Context, Args)
```

<a id="sym-615260"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 210 · function

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 210–235

```
212 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
213 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
215 Если (SourceValue.LocationType > EGameplayAbilityTargetingLocationType::SocketTransform)
217   Вызывает Context.SetError(GNetError_InvalidValue)
218   Завершает вызов без значения
222 Объявляет — SourceType TempValue;
223 Вызывает CopyReplicatedFields(TempValue, SourceValue, SourceValue.LocationType)
225 Записывает в TargetValue.LocationType значение SourceValue.LocationType
229 Объявляет — FNetQuantizeArgs QuantizeArgs = Args;
230 Записывает в QuantizeArgs.NetSerializerConfig значение &StructNetSerializerConfig
231 Записывает в QuantizeArgs.Source значение NetSerializerValuePointer(&TempValue)
232 Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(&TargetValue.TargetingLocationInfo)
233 Вызывает StructNetSerializer->Quantize(Context, QuantizeArgs)
```

<a id="sym-615261"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 237 · function

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 237–253

```
241 Объявляет — FNetDequantizeArgs DequantizeArgs = Args;
242 Записывает в DequantizeArgs.NetSerializerConfig значение &StructNetSerializerConfig
243 Вызывает StructNetSerializer->Dequantize(Context, DequantizeArgs)
248 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
249 Объявляет — SourceType& TargetValue = *reinterpret_cast<SourceType*>(Args.Target);
251 Записывает в TargetValue.LocationType значение TEnumAsByte<EGameplayAbilityTargetingLocationType::Type>(SourceValue.LocationType)
```

<a id="sym-615262"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 255 · function

```
bool UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 255–311

```
257 Если (Args.bStateIsQuantized)
259   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
260   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
262   Если (Value0.LocationType != Value1.LocationType)
264     Возвращает false
268   Объявляет — FNetIsEqualArgs IsEqualArgs = Args;
269   Записывает в IsEqualArgs.NetSerializerConfig значение &StructNetSerializerConfig
270   Если (!StructNetSerializer->IsEqual(Context, IsEqualArgs))
272     Возвращает false
276 Иначе
278   Объявляет — const SourceType& Value0 = *reinterpret_cast<const SourceType*>(Args.Source0);
279   Объявляет — const SourceType& Value1 = *reinterpret_cast<const SourceType*>(Args.Source1);
281   Если (Value0.LocationType != Value1.LocationType)
283     Возвращает false
286   Выбор ветви — switch (Value0.LocationType)
288     Ветка EGameplayAbilityTargetingLocationType::LiteralTransform
290       Возвращает Value0.LiteralTransform.Equals(Value1.LiteralTransform, 0 /* zero tolerance */)
293     Ветка EGameplayAbilityTargetingLocationType::ActorTransform
295       Возвращает Value0.SourceActor == Value1.SourceActor
298     Ветка EGameplayAbilityTargetingLocationType::SocketTransform
300       Возвращает Value0.SourceSocketName == Value1.SourceSocketName && Value0.SourceComponent == Value1.SourceComponent
303     Ветка default
305       Выходит из ближайшего цикла или switch — break;
310 Возвращает true
```

<a id="sym-615263"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 313 · function

```
bool UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 313–336

```
315 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
317 Если (Source.LocationType > EGameplayAbilityTargetingLocationType::SocketTransform)
319   Возвращает false
323 Объявляет — SourceType TempValue;
324 Вызывает CopyReplicatedFields(TempValue, Source, Source.LocationType)
326 Объявляет — FNetValidateArgs ValidateArgs = Args;
327 Записывает в ValidateArgs.NetSerializerConfig значение &StructNetSerializerConfig
328 Записывает в ValidateArgs.Source значение NetSerializerValuePointer(&TempValue)
329 Если (!StructNetSerializer->Validate(Context, ValidateArgs))
331   Возвращает false
335 Возвращает true
```

<a id="sym-615264"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::CollectNetReferences

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 338 · function

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 338–348

```
340 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
342 Если (Value.LocationType != EGameplayAbilityTargetingLocationType::LiteralTransform)
344   Объявляет — FNetCollectReferencesArgs CollectReferencesArgs = Args;
345   Записывает в CollectReferencesArgs.NetSerializerConfig значение &StructNetSerializerConfig
346   Вызывает StructNetSerializer->CollectNetReferences(Context, CollectReferencesArgs)
```

<a id="sym-615265"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::CloneDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 350 · function

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 350–355

```
352 Объявляет — FNetCloneDynamicStateArgs CloneArgs = Args;
353 Записывает в CloneArgs.NetSerializerConfig значение &StructNetSerializerConfig
354 Вызывает StructNetSerializer->CloneDynamicState(Context, CloneArgs)
```

<a id="sym-615266"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FreeDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 357 · function

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 357–362

```
359 Объявляет — FNetFreeDynamicStateArgs FreeArgs = Args;
360 Записывает в FreeArgs.NetSerializerConfig значение &StructNetSerializerConfig
361 Вызывает StructNetSerializer->FreeDynamicState(Context, FreeArgs)
```

<a id="sym-615267"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::CopyReplicatedFields

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 364 · function

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::CopyReplicatedFields(SourceType & Target,const SourceType & Source,EGameplayAbilityTargetingLocationType::Type Type)
```

AST · строки 364–387

```
366 Выбор ветви — switch (Type)
368   Ветка EGameplayAbilityTargetingLocationType::LiteralTransform
370     Записывает в Target.LiteralTransform значение Source.LiteralTransform
371     Выходит из ближайшего цикла или switch — break;
374   Ветка EGameplayAbilityTargetingLocationType::ActorTransform
376     Записывает в Target.SourceActor значение Source.SourceActor
377     Выходит из ближайшего цикла или switch — break;
380   Ветка EGameplayAbilityTargetingLocationType::SocketTransform
382     Записывает в Target.SourceComponent значение Source.SourceComponent
383     Записывает в Target.SourceSocketName значение Source.SourceSocketName
384     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-615268"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 389 · function

```
UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayAbilityTargetingLocationInfo. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 389–392

```
391 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayAbilityTargetingLocationInfo)
```

<a id="sym-615269"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 394 · function

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayAbilityTargetingLocationInfo. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 394–397

```
396 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayAbilityTargetingLocationInfo)
```

<a id="sym-615270"></a>

## UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayAbilityTargetingLocationInfoNetSerializer.cpp, строка 399 · function

```
void UE::Net::FGameplayAbilityTargetingLocationInfoNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

Границы Ctags · строки 399–474

```
401 Объявляет — const UEnum* TargetingLocationTypeEnum = StaticEnum<EGameplayAbilityTargetingLocationType::Type>();
402 Вызывает ensureAlwaysMsgf(TargetingLocationTypeEnum != nullptr && TargetingLocationTypeEnum->GetMaxEnumValue() == UE_ARRAY_COUNT(LocationTypeChangemasks), TEXT("%hs"), "EGameplayAbilityTargetingLocationType::Type has added location types that are not supported by FGameplayAbilityTargetingLocationInfoNetSerializer.")
404 Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
405 Записывает в Params.SkipCheckForCustomNetSerializerForStruct значение true
406 Объявляет — const UStruct* Struct = FGameplayAbilityTargetingLocationInfo::StaticStruct();
407 Записывает в StructNetSerializerConfig.StateDescriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(Struct, Params)
409 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfig.StateDescriptor.GetReference();
410 Вызывает ValidateForwardingNetSerializerTraits(&UE_NET_GET_SERIALIZER(FGameplayAbilityTargetingLocationInfoNetSerializer), Descriptor->Traits)
413 Операция — static_assert(offsetof(FQuantizedData, TargetingLocationInfo) == 0, "");
414 Если ((sizeof(FQuantizedData::TargetingLocationInfo) < Descriptor->InternalSize) || alignof(FQuantizedData) < Descriptor->InternalAlignment)
416   Вызывает LowLevelFatalError(TEXT("FQuantizedData::TargetingLocationInfo has size %u and alignment %u but requires size %u and alignment %u."), uint32(sizeof(FQuantizedData::TargetingLocationInfo)), uint32(alignof(FQuantizedData)), uint32(Descriptor->InternalSize), uint32(Descriptor->InternalAlignment))
421 Объявляет — const ANSICHAR* const PropertyNames[] = { "SourceActor", "SourceComponent", "SourceSocketName", "LiteralTransform", };
426 Объявляет — uint32 PropertyToMemberIndex[UE_ARRAY_COUNT(PropertyNames)] = {};
427 Объявляет — uint32 FoundPropertyMask = 0;
430 Объявляет — const FProperty* const* MemberProperties = Descriptor->MemberProperties;
431 Цикл — for (SIZE_T PropertyIndex = 0; PropertyIndex != UE_ARRAY_COUNT(PropertyNames); ++PropertyIndex)
433   Перебор — for (const FProperty* const& MemberProperty : MakeArrayView(MemberProperties, Descriptor->MemberCount))
435     Объявляет — const SIZE_T MemberIndex = &MemberProperty - MemberProperties;
436     Если (MemberProperty->GetFName() == PropertyNames[PropertyIndex])
438       Если (ensureAlwaysMsgf(MemberIndex < 32U, TEXT("Property %hs has a member index %zu > 31U. FGameplayAbilityTargetingLocationInfoNetSerializer needs to be adjusted."), PropertyNames[PropertyIndex], MemberIndex))
440         Обновляет FoundPropertyMask операцией |= с 1U << PropertyIndex
441         Записывает в PropertyToMemberIndex[PropertyIndex] значение MemberIndex
443       Выходит из ближайшего цикла или switch — break;
449 Вызывает ensureAlwaysMsgf(FoundPropertyMask == ((1U << UE_ARRAY_COUNT(PropertyToMemberIndex)) - 1U), TEXT("%hs"), "Couldn't find expected replicated members in FGameplayAbilityTargetingLocationInfo. It will not be replicated properly.")
454 Объявляет — uint32 Changemask = 0;
455 Обновляет Changemask операцией |= с 1U << PropertyToMemberIndex[3]
456 Записывает в LocationTypeChangemasks[EGameplayAbilityTargetingLocationType::LiteralTransform] значение Changemask
461 Объявляет — uint32 Changemask = 0;
462 Обновляет Changemask операцией |= с 1U << PropertyToMemberIndex[0]
463 Записывает в LocationTypeChangemasks[EGameplayAbilityTargetingLocationType::ActorTransform] значение Changemask
468 Объявляет — uint32 Changemask = 0;
469 Обновляет Changemask операцией |= с 1U << PropertyToMemberIndex[1]
470 Обновляет Changemask операцией |= с 1U << PropertyToMemberIndex[2]
471 Записывает в LocationTypeChangemasks[EGameplayAbilityTargetingLocationType::SocketTransform] значение Changemask
```

<a id="sym-615271"></a>

## UE::Net::FGameplayEffectContextHandleAccessorForNetSerializer::GetItem

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 18 · function

```
TSharedPtr<FGameplayEffectContext> & UE::Net::FGameplayEffectContextHandleAccessorForNetSerializer::GetItem(FGameplayEffectContextHandle & Source)
```

Границы Ctags · строки 18–21

```
20 Возвращает Source.Data
```

<a id="sym-615272"></a>

## UE::Net::FGameplayEffectContextHandleNetSerializer::InitTypeCache

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 32 · prototype

```
void UE::Net::FGameplayEffectContextHandleNetSerializer::InitTypeCache()
```

[Разбор связанной реализации](symbols-0616.md#sym-615279)

<a id="sym-615273"></a>

## UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 38 · prototype

```
UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0616.md#sym-615281)

<a id="sym-615274"></a>

## UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 39 · prototype

```
UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0616.md#sym-615282)

<a id="sym-615275"></a>

## UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 42 · prototype

```
void UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0616.md#sym-615283)

<a id="sym-615276"></a>

## UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 43 · prototype

```
void UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0616.md#sym-615284)

<a id="sym-615277"></a>

## UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 44 · prototype

```
void UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated()
```

[Разбор связанной реализации](symbols-0616.md#sym-615285)

<a id="sym-615278"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 51 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FGameplayEffectContextHandleNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-615279"></a>

## UE::Net::FGameplayEffectContextHandleNetSerializer::InitTypeCache

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 57 · function

```
void UE::Net::FGameplayEffectContextHandleNetSerializer::InitTypeCache()
```

AST · строки 57–65

```
61 Если (bIsPostFreezeCalled)
63   Вызывает InternalNetSerializerType::InitTypeCache<FGameplayEffectContextHandleNetSerializer>()
```

<a id="sym-615280"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 68 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayEffectContextHandle,FGameplayEffectContextHandleNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-615281"></a>

## UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 70 · function

```
UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates()
```

Границы Ctags · строки 70–73

```
72 Пустое тело функции.
```

<a id="sym-615282"></a>

## UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 75 · function

```
UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayEffectContextHandle. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 75–78

```
77 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayEffectContextHandle)
```

<a id="sym-615283"></a>

## UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 80 · function

```
void UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayEffectContextHandle. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 80–83

```
82 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayEffectContextHandle)
```

<a id="sym-615284"></a>

## UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 85 · function

```
void UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

Выполняет присваивание bIsPostFreezeCalled из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 85–88

```
87 Записывает в bIsPostFreezeCalled значение true
```

<a id="sym-615285"></a>

## UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 90 · function

```
void UE::Net::FGameplayEffectContextHandleNetSerializer::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated()
```

Передаёт управление InitGameplayEffectContextHandleNetSerializerTypeCache без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 90–93

```
92 Вызывает InitGameplayEffectContextHandleNetSerializerTypeCache()
```

<a id="sym-615286"></a>

## InitGameplayEffectContextHandleNetSerializerTypeCache

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextHandleNetSerializer.cpp, строка 97 · function

```
void InitGameplayEffectContextHandleNetSerializerTypeCache()
```

Передаёт управление UE::Net::FGameplayEffectContextHandleNetSerializer::InitTypeCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает UE::Net::FGameplayEffectContextHandleNetSerializer::InitTypeCache()
```

<a id="sym-615287"></a>

## UE::Net::FGameplayEffectContextNetSerializer::GetGameplayEffectContextNetSerializerSafeQuantizedSize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 59 · prototype

```
static_assert (>=sizeof (FQuantizedType),"GetGameplayEffectContextNetSerializerSafeQuantizedSize() returns too small a size.") UE::Net::FGameplayEffectContextNetSerializer::GetGameplayEffectContextNetSerializerSafeQuantizedSize()
```

Комментарий исходника

```
This is a bit backwards but we don't want to expose the quantized type in public headers.
```

<a id="sym-615288"></a>

## UE::Net::FGameplayEffectContextNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 67 · prototype

```
void UE::Net::FGameplayEffectContextNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615303)

<a id="sym-615289"></a>

## UE::Net::FGameplayEffectContextNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 68 · prototype

```
void UE::Net::FGameplayEffectContextNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615304)

<a id="sym-615290"></a>

## UE::Net::FGameplayEffectContextNetSerializer::SerializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 70 · prototype

```
void UE::Net::FGameplayEffectContextNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615305)

<a id="sym-615291"></a>

## UE::Net::FGameplayEffectContextNetSerializer::DeserializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 71 · prototype

```
void UE::Net::FGameplayEffectContextNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615306)

<a id="sym-615292"></a>

## UE::Net::FGameplayEffectContextNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 73 · prototype

```
void UE::Net::FGameplayEffectContextNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615307)

<a id="sym-615293"></a>

## UE::Net::FGameplayEffectContextNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 74 · prototype

```
void UE::Net::FGameplayEffectContextNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615308)

<a id="sym-615294"></a>

## UE::Net::FGameplayEffectContextNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 76 · prototype

```
bool UE::Net::FGameplayEffectContextNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615309)

<a id="sym-615295"></a>

## UE::Net::FGameplayEffectContextNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 77 · prototype

```
bool UE::Net::FGameplayEffectContextNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615310)

<a id="sym-615296"></a>

## UE::Net::FGameplayEffectContextNetSerializer::CloneDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 79 · prototype

```
void UE::Net::FGameplayEffectContextNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615312)

<a id="sym-615297"></a>

## UE::Net::FGameplayEffectContextNetSerializer::FreeDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 80 · prototype

```
void UE::Net::FGameplayEffectContextNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615313)

<a id="sym-615298"></a>

## UE::Net::FGameplayEffectContextNetSerializer::CollectNetReferences

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 82 · prototype

```
void UE::Net::FGameplayEffectContextNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615311)

<a id="sym-615299"></a>

## UE::Net::FGameplayEffectContextNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 88 · prototype

```
UE::Net::FGameplayEffectContextNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0616.md#sym-615315)

<a id="sym-615300"></a>

## UE::Net::FGameplayEffectContextNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 91 · prototype

```
void UE::Net::FGameplayEffectContextNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0616.md#sym-615316)

<a id="sym-615301"></a>

## UE::Net::FGameplayEffectContextNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 92 · prototype

```
void UE::Net::FGameplayEffectContextNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0616.md#sym-615317)

<a id="sym-615302"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 103 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FGameplayEffectContextNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-615303"></a>

## UE::Net::FGameplayEffectContextNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 114 · function

```
void UE::Net::FGameplayEffectContextNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 114–169

```
120 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
122 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
124 Объявляет — const uint32 ReplicationFlags = Value.ReplicationFlags;
125 Вызывает Writer->WriteBits(ReplicationFlags, 5U)
130 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfigForGE.StateDescriptor.GetReference();
131 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
132 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
133 Объявляет — const FReplicationStateMemberDebugDescriptor* MemberDebugDescriptors = Descriptor->MemberDebugDescriptors;
135 Объявляет — uint32 MemberMaskStorage = ~0U;
136 Объявляет — FNetBitArrayView MemberMask(&MemberMaskStorage, FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_ReplicatedPropertyCount, FNetBitArrayView::NoResetNoValidate);
137 Вызывает MemberMask.SetBitValue(FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_Instigator, (ReplicationFlags & EReplicationFlags::ReplicateInstigator) != 0)
138 Вызывает MemberMask.SetBitValue(FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_EffectCauser, (ReplicationFlags & EReplicationFlags::ReplicateEffectCauser) != 0)
139 Вызывает MemberMask.SetBitValue(FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_SourceObject, (ReplicationFlags & EReplicationFlags::ReplicateSourceObject) != 0)
140 Вызывает MemberMask.SetBitValue(FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_WorldOrigin, (ReplicationFlags & EReplicationFlags::ReplicateWorldOrigin) != 0)
141 Цикл — for (uint32 PropertyIt = 0, PropertyEndIt = FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_ReplicatedPropertyCount; PropertyIt != PropertyEndIt; ++PropertyIt)
143   Если (!MemberMask.GetBit(PropertyIt))
145     Переходит к следующей итерации — continue;
148   Объявляет — const uint32 MemberIndex = FGameplayEffectContextAccessorForNetSerializer::PropertyToMemberIndex[PropertyIt];
149   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIndex];
150   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIndex];
152   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(MemberDebugDescriptors[MemberIndex].DebugName, *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
153   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(MemberSerializerDescriptor.Serializer->Name, *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
155   Объявляет — FNetSerializeArgs MemberSerializeArgs;
156   Записывает в MemberSerializeArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
157   Записывает в MemberSerializeArgs.Source значение reinterpret_cast<NetSerializerValuePointer>(&Value.EffectContext) + MemberDescriptor.InternalMemberOffset
158   Вызывает MemberSerializerDescriptor.Serializer->Serialize(Context, MemberSerializeArgs)
162 Если (ReplicationFlags & EReplicationFlags::ReplicateHitResult)
164   Объявляет — FNetSerializeArgs HitResultNetSerializeArgs = {};
165   Записывает в HitResultNetSerializeArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
166   Записывает в HitResultNetSerializeArgs.Source значение NetSerializerValuePointer(&Value.HitResult)
167   Вызывает StructNetSerializer->Serialize(Context, HitResultNetSerializeArgs)
```

<a id="sym-615304"></a>

## UE::Net::FGameplayEffectContextNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 171 · function

```
void UE::Net::FGameplayEffectContextNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 171–222

```
173 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
175 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
177 Объявляет — const uint32 ReplicationFlags = Reader->ReadBits(5U);
178 Записывает в Target.ReplicationFlags значение ReplicationFlags
183 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfigForGE.StateDescriptor.GetReference();
184 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
185 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
186 Объявляет — const FReplicationStateMemberDebugDescriptor* MemberDebugDescriptors = Descriptor->MemberDebugDescriptors;
188 Объявляет — uint32 MemberMaskStorage = ~0U;
189 Объявляет — FNetBitArrayView MemberMask(&MemberMaskStorage, FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_ReplicatedPropertyCount, FNetBitArrayView::NoResetNoValidate);
190 Вызывает MemberMask.SetBitValue(FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_Instigator, (ReplicationFlags & EReplicationFlags::ReplicateInstigator) != 0)
191 Вызывает MemberMask.SetBitValue(FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_EffectCauser, (ReplicationFlags & EReplicationFlags::ReplicateEffectCauser) != 0)
192 Вызывает MemberMask.SetBitValue(FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_SourceObject, (ReplicationFlags & EReplicationFlags::ReplicateSourceObject) != 0)
193 Вызывает MemberMask.SetBitValue(FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_WorldOrigin, (ReplicationFlags & EReplicationFlags::ReplicateWorldOrigin) != 0)
194 Цикл — for (uint32 PropertyIt = 0, PropertyEndIt = FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_ReplicatedPropertyCount; PropertyIt != PropertyEndIt; ++PropertyIt)
196   Если (!MemberMask.GetBit(PropertyIt))
198     Переходит к следующей итерации — continue;
201   Объявляет — const uint32 MemberIndex = FGameplayEffectContextAccessorForNetSerializer::PropertyToMemberIndex[PropertyIt];
202   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIndex];
203   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIndex];
205   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(MemberDebugDescriptors[MemberIndex].DebugName, *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
206   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(MemberSerializerDescriptor.Serializer->Name, *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
208   Объявляет — FNetDeserializeArgs MemberDeserializeArgs;
209   Записывает в MemberDeserializeArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
210   Записывает в MemberDeserializeArgs.Target значение reinterpret_cast<NetSerializerValuePointer>(&Target.EffectContext) + MemberDescriptor.InternalMemberOffset
211   Вызывает MemberSerializerDescriptor.Serializer->Deserialize(Context, MemberDeserializeArgs)
215 Если (ReplicationFlags & EReplicationFlags::ReplicateHitResult)
217   Объявляет — FNetDeserializeArgs HitResultNetDeserializeArgs = {};
218   Записывает в HitResultNetDeserializeArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
219   Записывает в HitResultNetDeserializeArgs.Target значение NetSerializerValuePointer(&Target.HitResult)
220   Вызывает StructNetSerializer->Deserialize(Context, HitResultNetDeserializeArgs)
```

<a id="sym-615305"></a>

## UE::Net::FGameplayEffectContextNetSerializer::SerializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 224 · function

```
void UE::Net::FGameplayEffectContextNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 224–227

```
226 Вызывает NetSerializeDeltaDefault<Serialize>(Context, Args)
```

<a id="sym-615306"></a>

## UE::Net::FGameplayEffectContextNetSerializer::DeserializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 229 · function

```
void UE::Net::FGameplayEffectContextNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 229–232

```
231 Вызывает NetDeserializeDeltaDefault<Deserialize>(Context, Args)
```

<a id="sym-615307"></a>

## UE::Net::FGameplayEffectContextNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 234 · function

```
void UE::Net::FGameplayEffectContextNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 234–274

```
236 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
237 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
239 Объявляет — uint32 ReplicationFlags = 0;
241 Объявляет — SourceType TempGE;
242 Вызывает TempGE.CopyReplicatedFieldsFrom(SourceValue)
244 Объявляет — const FHitResult* HitResult = SourceValue.GetHitResult();
246 Обновляет ReplicationFlags операцией |= с (TempGE.ShouldReplicateInstigator() ? EReplicationFlags::ReplicateInstigator : 0)
247 Обновляет ReplicationFlags операцией |= с (TempGE.ShouldReplicateEffectCauser() ? EReplicationFlags::ReplicateEffectCauser : 0)
248 Обновляет ReplicationFlags операцией |= с (TempGE.ShouldReplicateWorldOrigin() ? EReplicationFlags::ReplicateWorldOrigin : 0)
249 Обновляет ReplicationFlags операцией |= с (TempGE.ShouldReplicateSourceObject() ? EReplicationFlags::ReplicateSourceObject : 0)
250 Обновляет ReplicationFlags операцией |= с (HitResult != nullptr ? EReplicationFlags::ReplicateHitResult : 0)
252 Записывает в TargetValue.ReplicationFlags значение ReplicationFlags
256 Объявляет — FNetQuantizeArgs GEQuantizeArgs = {};
257 Записывает в GEQuantizeArgs.NetSerializerConfig значение &StructNetSerializerConfigForGE
258 Записывает в GEQuantizeArgs.Source значение NetSerializerValuePointer(&TempGE)
259 Записывает в GEQuantizeArgs.Target значение NetSerializerValuePointer(&TargetValue.EffectContext)
260 Вызывает StructNetSerializer->Quantize(Context, GEQuantizeArgs)
266 Если (ReplicationFlags & EReplicationFlags::ReplicateHitResult)
268   Объявляет — FNetQuantizeArgs HitResultQuantizeArgs = {};
269   Записывает в HitResultQuantizeArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
270   Записывает в HitResultQuantizeArgs.Source значение NetSerializerValuePointer(HitResult)
271   Записывает в HitResultQuantizeArgs.Target значение NetSerializerValuePointer(&TargetValue.HitResult)
272   Вызывает StructNetSerializer->Quantize(Context, HitResultQuantizeArgs)
```

<a id="sym-615308"></a>

## UE::Net::FGameplayEffectContextNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 276 · function

```
void UE::Net::FGameplayEffectContextNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 276–311

```
278 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
279 Объявляет — SourceType& TargetValue = *reinterpret_cast<SourceType*>(Args.Target);
281 Объявляет — const uint32 ReplicationFlags = SourceValue.ReplicationFlags;
283 Объявляет — FGameplayEffectContextAccessorForNetSerializer TempGE;
285 Объявляет — FNetDequantizeArgs GEDequantizeArgs = {};
286 Записывает в GEDequantizeArgs.NetSerializerConfig значение &StructNetSerializerConfigForGE
287 Записывает в GEDequantizeArgs.Source значение NetSerializerValuePointer(&SourceValue.EffectContext)
288 Записывает в GEDequantizeArgs.Target значение NetSerializerValuePointer(&TempGE)
289 Вызывает StructNetSerializer->Dequantize(Context, GEDequantizeArgs)
290 Вызывает TempGE.SetShouldReplicateInstigator((ReplicationFlags & EReplicationFlags::ReplicateInstigator) != 0)
291 Вызывает TempGE.SetShouldReplicateEffectCauser((ReplicationFlags & EReplicationFlags::ReplicateEffectCauser) != 0)
292 Вызывает TempGE.SetShouldReplicateWorldOrigin((ReplicationFlags & EReplicationFlags::ReplicateWorldOrigin) != 0)
293 Вызывает TempGE.SetShouldReplicateSourceObject((ReplicationFlags & EReplicationFlags::ReplicateSourceObject) != 0)
299 Если (ReplicationFlags & EReplicationFlags::ReplicateHitResult)
301   Объявляет — FHitResult* HitResult = new FHitResult();
302   Объявляет — FNetDequantizeArgs HitResultQuantizeArgs = {};
303   Записывает в HitResultQuantizeArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
304   Записывает в HitResultQuantizeArgs.Source значение NetSerializerValuePointer(&SourceValue.HitResult)
305   Записывает в HitResultQuantizeArgs.Target значение NetSerializerValuePointer(HitResult)
306   Вызывает StructNetSerializer->Dequantize(Context, HitResultQuantizeArgs)
307   Вызывает TempGE.SetHitResult(MakeShareable(HitResult))
310 Вызывает TempGE.AssignReplicatedFieldsTo(TargetValue)
```

<a id="sym-615309"></a>

## UE::Net::FGameplayEffectContextNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 313 · function

```
bool UE::Net::FGameplayEffectContextNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 313–406

```
315 Если (Args.bStateIsQuantized)
317   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
318   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
320   Если (Value0.ReplicationFlags != Value1.ReplicationFlags)
322     Возвращает false
326   Объявляет — FNetIsEqualArgs GEIsEqualArgs = Args;
327   Записывает в GEIsEqualArgs.NetSerializerConfig значение &StructNetSerializerConfigForGE
328   Записывает в GEIsEqualArgs.Source0 значение NetSerializerValuePointer(&Value0.EffectContext)
329   Записывает в GEIsEqualArgs.Source1 значение NetSerializerValuePointer(&Value1.EffectContext)
331   Если (!StructNetSerializer->IsEqual(Context, GEIsEqualArgs))
333     Возвращает false
337   Если (Value0.ReplicationFlags & EReplicationFlags::ReplicateHitResult)
339     Объявляет — FNetIsEqualArgs HitResultIsEqualArgs = Args;
340     Записывает в HitResultIsEqualArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
341     Записывает в HitResultIsEqualArgs.Source0 значение NetSerializerValuePointer(&Value0.HitResult)
342     Записывает в HitResultIsEqualArgs.Source1 значение NetSerializerValuePointer(&Value1.HitResult)
344     Если (!StructNetSerializer->IsEqual(Context, HitResultIsEqualArgs))
346       Возвращает false
350 Иначе
352   Объявляет — const SourceType& SourceValue0 = *reinterpret_cast<const SourceType*>(Args.Source0);
353   Объявляет — const SourceType& SourceValue1 = *reinterpret_cast<const SourceType*>(Args.Source1);
355   Если (SourceValue0.ShouldReplicateSourceObject() != SourceValue1.ShouldReplicateSourceObject())
357     Возвращает false
360   Если (SourceValue0.ShouldReplicateWorldOrigin() != SourceValue1.ShouldReplicateWorldOrigin())
362     Возвращает false
365   Объявляет — const FHitResult* HitResult0 = SourceValue0.GetHitResult();
366   Объявляет — const FHitResult* HitResult1 = SourceValue1.GetHitResult();
367   Если ((HitResult0 != nullptr) && (HitResult1 != nullptr))
369     Объявляет — FNetIsEqualArgs HitEffectIsEqualArgs = Args;
370     Записывает в HitEffectIsEqualArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
371     Записывает в HitEffectIsEqualArgs.Source0 значение NetSerializerValuePointer(HitResult0)
372     Записывает в HitEffectIsEqualArgs.Source1 значение NetSerializerValuePointer(HitResult1)
374     Если (!StructNetSerializer->IsEqual(Context, HitEffectIsEqualArgs))
376       Возвращает false
379   Иначе
379     Если (HitResult0 != HitResult1)
382       Возвращает false
387   Объявляет — SourceType TempGE0;
388   Объявляет — SourceType TempGE1;
390   Вызывает TempGE0.CopyReplicatedFieldsFrom(SourceValue0)
391   Вызывает TempGE1.CopyReplicatedFieldsFrom(SourceValue1)
393   Объявляет — FNetIsEqualArgs GEIsEqualArgs = Args;
394   Записывает в GEIsEqualArgs.NetSerializerConfig значение &StructNetSerializerConfigForGE
395   Записывает в GEIsEqualArgs.Source0 значение NetSerializerValuePointer(&TempGE0)
396   Записывает в GEIsEqualArgs.Source1 значение NetSerializerValuePointer(&TempGE1)
398   Если (!StructNetSerializer->IsEqual(Context, GEIsEqualArgs))
400     Возвращает false
405 Возвращает true
```

<a id="sym-615310"></a>

## UE::Net::FGameplayEffectContextNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 408 · function

```
bool UE::Net::FGameplayEffectContextNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 408–438

```
410 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
414 Объявляет — SourceType TempGE;
415 Вызывает TempGE.CopyReplicatedFieldsFrom(SourceValue)
417 Объявляет — FNetValidateArgs GEValidateArgs = {};
418 Записывает в GEValidateArgs.NetSerializerConfig значение &StructNetSerializerConfigForGE
419 Записывает в GEValidateArgs.Source значение NetSerializerValuePointer(&TempGE)
420 Если (!StructNetSerializer->Validate(Context, GEValidateArgs))
422   Возвращает false
426 Если (const FHitResult* HitResult = SourceValue.GetHitResult())
428   Объявляет — FNetValidateArgs HitEffectValidateArgs = {};
429   Записывает в HitEffectValidateArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
430   Записывает в HitEffectValidateArgs.Source значение NetSerializerValuePointer(HitResult)
431   Если (!StructNetSerializer->Validate(Context, HitEffectValidateArgs))
433     Возвращает false
437 Возвращает true
```

<a id="sym-615311"></a>

## UE::Net::FGameplayEffectContextNetSerializer::CollectNetReferences

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 440 · function

```
void UE::Net::FGameplayEffectContextNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 440–458

```
442 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
445 Объявляет — FNetCollectReferencesArgs GECollectReferencesArgs = Args;
446 Записывает в GECollectReferencesArgs.NetSerializerConfig значение &StructNetSerializerConfigForGE
447 Записывает в GECollectReferencesArgs.Source значение NetSerializerValuePointer(&Value.EffectContext)
448 Вызывает StructNetSerializer->CollectNetReferences(Context, GECollectReferencesArgs)
451 Если (Value.ReplicationFlags & EReplicationFlags::ReplicateHitResult)
453   Объявляет — FNetCollectReferencesArgs HitEffectCollectReferencesArgs = Args;
454   Записывает в HitEffectCollectReferencesArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
455   Записывает в HitEffectCollectReferencesArgs.Source значение NetSerializerValuePointer(&Value.HitResult)
456   Вызывает StructNetSerializer->CollectNetReferences(Context, HitEffectCollectReferencesArgs)
```

<a id="sym-615312"></a>

## UE::Net::FGameplayEffectContextNetSerializer::CloneDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 460 · function

```
void UE::Net::FGameplayEffectContextNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 460–482

```
462 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
463 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
465 Если (EnumHasAnyFlags(GEStateTraits, UE::Net::EReplicationStateTraits::HasDynamicState))
467   Объявляет — FNetCloneDynamicStateArgs GECloneDynamicStateArgs = {};
468   Записывает в GECloneDynamicStateArgs.NetSerializerConfig значение &StructNetSerializerConfigForGE
469   Записывает в GECloneDynamicStateArgs.Source значение NetSerializerValuePointer(&SourceValue.EffectContext)
470   Записывает в GECloneDynamicStateArgs.Target значение NetSerializerValuePointer(&TargetValue.EffectContext)
471   Вызывает StructNetSerializer->CloneDynamicState(Context, GECloneDynamicStateArgs)
474 Если (EnumHasAnyFlags(HitResultStateTraits, UE::Net::EReplicationStateTraits::HasDynamicState) && (SourceValue.ReplicationFlags & EReplicationFlags::ReplicateHitResult))
476   Объявляет — FNetCloneDynamicStateArgs HitEffectCloneDynamicStateArgs = {};
477   Записывает в HitEffectCloneDynamicStateArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
478   Записывает в HitEffectCloneDynamicStateArgs.Source значение NetSerializerValuePointer(&SourceValue.HitResult)
479   Записывает в HitEffectCloneDynamicStateArgs.Target значение NetSerializerValuePointer(&TargetValue.HitResult)
480   Вызывает StructNetSerializer->CloneDynamicState(Context, HitEffectCloneDynamicStateArgs)
```

<a id="sym-615313"></a>

## UE::Net::FGameplayEffectContextNetSerializer::FreeDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 484 · function

```
void UE::Net::FGameplayEffectContextNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 484–503

```
486 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
488 Если (EnumHasAnyFlags(GEStateTraits, UE::Net::EReplicationStateTraits::HasDynamicState))
490   Объявляет — FNetFreeDynamicStateArgs GEFreeDynamicStateArgs = {};
491   Записывает в GEFreeDynamicStateArgs.NetSerializerConfig значение &StructNetSerializerConfigForGE
492   Записывает в GEFreeDynamicStateArgs.Source значение NetSerializerValuePointer(&SourceValue.EffectContext)
493   Вызывает StructNetSerializer->FreeDynamicState(Context, GEFreeDynamicStateArgs)
496 Если (EnumHasAnyFlags(HitResultStateTraits, UE::Net::EReplicationStateTraits::HasDynamicState) && (SourceValue.ReplicationFlags & EReplicationFlags::ReplicateHitResult))
498   Объявляет — FNetFreeDynamicStateArgs HitEffectFreeDynamicStateArgs = {};
499   Записывает в HitEffectFreeDynamicStateArgs.NetSerializerConfig значение &StructNetSerializerConfigForHitResult
500   Записывает в HitEffectFreeDynamicStateArgs.Source значение NetSerializerValuePointer(&SourceValue.HitResult)
501   Вызывает StructNetSerializer->FreeDynamicState(Context, HitEffectFreeDynamicStateArgs)
```

<a id="sym-615314"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 506 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayEffectContext,FGameplayEffectContextNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-615315"></a>

## UE::Net::FGameplayEffectContextNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 508 · function

```
UE::Net::FGameplayEffectContextNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayEffectContext. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 508–511

```
510 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayEffectContext)
```

<a id="sym-615316"></a>

## UE::Net::FGameplayEffectContextNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 513 · function

```
void UE::Net::FGameplayEffectContextNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayEffectContext. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 513–516

```
515 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayEffectContext)
```

<a id="sym-615317"></a>

## UE::Net::FGameplayEffectContextNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 518 · function

```
void UE::Net::FGameplayEffectContextNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

Границы Ctags с фрагментами · строки 518–601

```
522 Объявляет — const UStruct* GEStruct = FGameplayEffectContextAccessorForNetSerializer::StaticStruct();
523 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
524   Если (GEStruct->GetStructureSize() != 176 || GEStruct->GetMinAlignment() != 8)
526     Если (GEStruct->GetStructureSize() != 128 || GEStruct->GetMinAlignment() != 8)
529       Вызывает LowLevelFatalError(TEXT("%s Size: %d Alignment: %d"), TEXT("FGameplayEffectContext layout has changed. Need to update FGameplayEffectContextNetSerializer."), GEStruct->GetStructureSize(), GEStruct->GetMinAlignment())
533   Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
534   Записывает в Params.SkipCheckForCustomNetSerializerForStruct значение true
536   Записывает в StructNetSerializerConfigForGE.StateDescriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(GEStruct, Params)
537   Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfigForGE.StateDescriptor.GetReference();
538   Вызывает check(Descriptor != nullptr)
539   Записывает в GEStateTraits значение Descriptor->Traits
542   Объявляет — FName PropertyNames[FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_ReplicatedPropertyCount];
543   Записывает в PropertyNames[FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_Instigator] значение FName("Instigator")
544   Записывает в PropertyNames[FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_EffectCauser] значение FName("EffectCauser")
545   Записывает в PropertyNames[FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_AbilityCDO] значение FName("AbilityCDO")
546   Записывает в PropertyNames[FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_AbilityLevel] значение FName("AbilityLevel")
547   Записывает в PropertyNames[FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_SourceObject] значение FName("SourceObject")
548   Записывает в PropertyNames[FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_Actors] значение FName("Actors")
549   Записывает в PropertyNames[FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_WorldOrigin] значение FName("WorldOrigin")
551   Объявляет — uint32 FoundPropertyMask = 0;
554   Объявляет — const FProperty*const*MemberProperties = Descriptor->MemberProperties;
555   Цикл — for (uint32 PropertyIndex = 0; PropertyIndex != FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_ReplicatedPropertyCount; ++PropertyIndex)
557     Перебор — for (const FProperty*const& MemberProperty : MakeArrayView(MemberProperties, Descriptor->MemberCount))
559       Объявляет — const SIZE_T MemberIndex = &MemberProperty - MemberProperties;
560       Если (MemberProperty->GetFName() == PropertyNames[PropertyIndex])
562         Обновляет FoundPropertyMask операцией |= с 1U << PropertyIndex
564         Записывает в FGameplayEffectContextAccessorForNetSerializer::PropertyToMemberIndex[PropertyIndex] значение MemberIndex
565         Выходит из ближайшего цикла или switch — break;
570   Если (FoundPropertyMask != (1U << FGameplayEffectContextAccessorForNetSerializer::EPropertyName::PropertyName_ReplicatedPropertyCount) - 1U)
572     Вызывает LowLevelFatalError(TEXT("%s"), TEXT("Couldn't find expected replicated members in FGameplayEffectContext."))
576   Объявляет — constexpr SIZE_T OffsetOfEffectContext = offsetof(FQuantizedType, EffectContext);
577   Если ((sizeof(FQuantizedType::EffectContext) < Descriptor->InternalSize) || (((OffsetOfEffectContext/Descriptor->InternalAlignment)*Descriptor->InternalAlignment) != OffsetOfEffectContext))
579     Вызывает LowLevelFatalError(TEXT("FQuantizedType::EffectContext has size %u but requires size %u and alignment %u."), uint32(sizeof(FQuantizedType::EffectContext)), uint32(Descriptor->InternalSize), uint32(Descriptor->InternalAlignment))
585 Объявляет — const UStruct* HitResultStruct = FHitResult::StaticStruct();
586 Записывает в StructNetSerializerConfigForHitResult.StateDescriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(HitResultStruct)
587 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfigForHitResult.StateDescriptor.GetReference();
588 Вызывает check(Descriptor != nullptr)
589 Записывает в HitResultStateTraits значение Descriptor->Traits
592 Объявляет — constexpr SIZE_T OffsetOfHitResult = offsetof(FQuantizedType, HitResult);
593 Если ((sizeof(FQuantizedType::HitResult) < Descriptor->InternalSize) || (((OffsetOfHitResult/Descriptor->InternalAlignment)*Descriptor->InternalAlignment) != OffsetOfHitResult))
595   Вызывает LowLevelFatalError(TEXT("FQuantizedType::HitResult has size %u but requires size %u and alignment %u."), uint32(sizeof(FQuantizedType::HitResult)), uint32(Descriptor->InternalSize), uint32(Descriptor->InternalAlignment))
600 Вызывает ValidateForwardingNetSerializerTraits(&UE_NET_GET_SERIALIZER(FGameplayEffectContextNetSerializer), GEStateTraits | HitResultStateTraits)
```

<a id="sym-615318"></a>

## FGameplayEffectContextAccessorForNetSerializer::CopyReplicatedFieldsFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 606 · function

```
void FGameplayEffectContextAccessorForNetSerializer::CopyReplicatedFieldsFrom(const FGameplayEffectContextAccessorForNetSerializer & GE)
```

AST · строки 606–634

```
608 Записывает в this->AbilityCDO значение GE.AbilityCDO
609 Записывает в this->AbilityLevel значение GE.AbilityLevel
610 Записывает в this->Actors значение GE.Actors
611 Если (GE.bReplicateEffectCauser)
613   Записывает в this->EffectCauser значение GE.EffectCauser
616 Если (GE.bReplicateInstigator)
618   Записывает в this->Instigator значение GE.Instigator
621 Записывает в this->bHasWorldOrigin значение GE.bHasWorldOrigin
622 Если (GE.bHasWorldOrigin)
624   Записывает в this->WorldOrigin значение GE.WorldOrigin
626 Записывает в this->bReplicateSourceObject значение GE.bReplicateSourceObject
627 Записывает в this->bReplicateInstigator значение GE.bReplicateInstigator
628 Записывает в this->bReplicateEffectCauser значение GE.bReplicateEffectCauser
630 Если (GE.bReplicateSourceObject)
632   Записывает в this->SourceObject значение GE.SourceObject
```

<a id="sym-615319"></a>

## FGameplayEffectContextAccessorForNetSerializer::AssignReplicatedFieldsTo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 636 · function

```
void FGameplayEffectContextAccessorForNetSerializer::AssignReplicatedFieldsTo(FGameplayEffectContextAccessorForNetSerializer & GE) const
```

AST · строки 636–659

```
638 Записывает в GE.AbilityCDO значение this->AbilityCDO
639 Записывает в GE.AbilityLevel значение this->AbilityLevel
640 Записывает в GE.Actors значение this->Actors
641 Записывает в GE.EffectCauser значение this->EffectCauser
642 Записывает в GE.Instigator значение this->Instigator
643 Записывает в GE.bHasWorldOrigin значение this->bHasWorldOrigin
644 Если (this->bHasWorldOrigin)
646   Записывает в GE.WorldOrigin значение this->WorldOrigin
648 Записывает в GE.bReplicateSourceObject значение this->bReplicateSourceObject
649 Если (this->bReplicateSourceObject)
651   Записывает в GE.SourceObject значение this->SourceObject
653 Если (this->HitResult.IsValid())
655   Записывает в GE.HitResult значение this->HitResult
658 Вызывает GE.AddInstigator(GE.Instigator.Get(), GE.EffectCauser.Get())
```

<a id="sym-615320"></a>

## FGameplayEffectContextAccessorForNetSerializer::GetHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 661 · function

```
const FHitResult * FGameplayEffectContextAccessorForNetSerializer::GetHitResult() const
```

Возвращает результат HitResult.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–664

```
663 Возвращает HitResult.Get()
```

<a id="sym-615321"></a>

## FGameplayEffectContextAccessorForNetSerializer::SetHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/GameplayEffectContextNetSerializer.cpp, строка 666 · function

```
void FGameplayEffectContextAccessorForNetSerializer::SetHitResult(TSharedRef<FHitResult> InHitResult)
```

Выполняет присваивание HitResult из InHitResult. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 666–669

```
668 Записывает в HitResult значение InHitResult
```

<a id="sym-615322"></a>

## FGameplayEffectContextAccessorForNetSerializer::CopyReplicatedFieldsFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalGameplayEffectContextNetSerializer.h, строка 14 · prototype

```
void FGameplayEffectContextAccessorForNetSerializer::CopyReplicatedFieldsFrom(const FGameplayEffectContextAccessorForNetSerializer & GE)
```

[Разбор связанной реализации](symbols-0616.md#sym-615318)

<a id="sym-615323"></a>

## FGameplayEffectContextAccessorForNetSerializer::AssignReplicatedFieldsTo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalGameplayEffectContextNetSerializer.h, строка 15 · prototype

```
void FGameplayEffectContextAccessorForNetSerializer::AssignReplicatedFieldsTo(FGameplayEffectContextAccessorForNetSerializer & GE) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615319)

<a id="sym-615324"></a>

## FGameplayEffectContextAccessorForNetSerializer::SetShouldReplicateInstigator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalGameplayEffectContextNetSerializer.h, строка 17 · function

```
void FGameplayEffectContextAccessorForNetSerializer::SetShouldReplicateInstigator(bool bShouldReplicateInstigator)
```

Выполняет присваивание bReplicateInstigator из bShouldReplicateInstigator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–17

```
17 Записывает в bReplicateInstigator значение bShouldReplicateInstigator
```

<a id="sym-615325"></a>

## FGameplayEffectContextAccessorForNetSerializer::ShouldReplicateInstigator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalGameplayEffectContextNetSerializer.h, строка 18 · function

```
bool FGameplayEffectContextAccessorForNetSerializer::ShouldReplicateInstigator() const
```

AST · строки 18–18

```
18 Возвращает bReplicateInstigator
```

<a id="sym-615326"></a>

## FGameplayEffectContextAccessorForNetSerializer::SetShouldReplicateEffectCauser

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalGameplayEffectContextNetSerializer.h, строка 20 · function

```
void FGameplayEffectContextAccessorForNetSerializer::SetShouldReplicateEffectCauser(bool bShouldReplicateEffectCauser)
```

Выполняет присваивание bReplicateEffectCauser из bShouldReplicateEffectCauser. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–20

```
20 Записывает в bReplicateEffectCauser значение bShouldReplicateEffectCauser
```

<a id="sym-615327"></a>

## FGameplayEffectContextAccessorForNetSerializer::ShouldReplicateEffectCauser

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalGameplayEffectContextNetSerializer.h, строка 21 · function

```
bool FGameplayEffectContextAccessorForNetSerializer::ShouldReplicateEffectCauser() const
```

AST · строки 21–21

```
21 Возвращает bReplicateEffectCauser
```

<a id="sym-615328"></a>

## FGameplayEffectContextAccessorForNetSerializer::SetShouldReplicateWorldOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalGameplayEffectContextNetSerializer.h, строка 23 · function

```
void FGameplayEffectContextAccessorForNetSerializer::SetShouldReplicateWorldOrigin(bool bShouldReplicateWorldOrigin)
```

Выполняет присваивание bHasWorldOrigin из bShouldReplicateWorldOrigin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в bHasWorldOrigin значение bShouldReplicateWorldOrigin
```

<a id="sym-615329"></a>

## FGameplayEffectContextAccessorForNetSerializer::ShouldReplicateWorldOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalGameplayEffectContextNetSerializer.h, строка 24 · function

```
bool FGameplayEffectContextAccessorForNetSerializer::ShouldReplicateWorldOrigin() const
```

AST · строки 24–24

```
24 Возвращает bHasWorldOrigin
```

<a id="sym-615330"></a>

## FGameplayEffectContextAccessorForNetSerializer::SetShouldReplicateSourceObject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalGameplayEffectContextNetSerializer.h, строка 26 · function

```
void FGameplayEffectContextAccessorForNetSerializer::SetShouldReplicateSourceObject(bool bShouldReplicateSourceObject)
```

Выполняет присваивание bReplicateSourceObject из bShouldReplicateSourceObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в bReplicateSourceObject значение bShouldReplicateSourceObject
```

<a id="sym-615331"></a>

## FGameplayEffectContextAccessorForNetSerializer::ShouldReplicateSourceObject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalGameplayEffectContextNetSerializer.h, строка 27 · function

```
bool FGameplayEffectContextAccessorForNetSerializer::ShouldReplicateSourceObject() const
```

AST · строки 27–27

```
27 Возвращает bReplicateSourceObject
```

<a id="sym-615332"></a>

## FGameplayEffectContextAccessorForNetSerializer::GetHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalGameplayEffectContextNetSerializer.h, строка 29 · prototype

```
const FHitResult * FGameplayEffectContextAccessorForNetSerializer::GetHitResult() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615320)

<a id="sym-615333"></a>

## FGameplayEffectContextAccessorForNetSerializer::SetHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalGameplayEffectContextNetSerializer.h, строка 30 · prototype

```
void FGameplayEffectContextAccessorForNetSerializer::SetHitResult(TSharedRef<FHitResult> HitResult)
```

[Разбор связанной реализации](symbols-0616.md#sym-615321)

<a id="sym-615334"></a>

## FMinimalGameplayCueReplicationProxyForNetSerializer::CopyReplicatedFieldsFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalMinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 10 · function

```
void FMinimalGameplayCueReplicationProxyForNetSerializer::CopyReplicatedFieldsFrom(const FMinimalGameplayCueReplicationProxy & ReplicationProxy)
```

AST · строки 10–14

```
12 Записывает в Tags значение ReplicationProxy.ReplicatedTags
13 Записывает в Locations значение ReplicationProxy.ReplicatedLocations
```

<a id="sym-615335"></a>

## FMinimalGameplayCueReplicationProxyForNetSerializer::AssignReplicatedFieldsTo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalMinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 16 · function

```
void FMinimalGameplayCueReplicationProxyForNetSerializer::AssignReplicatedFieldsTo(FMinimalGameplayCueReplicationProxy & ReplicationProxy) const
```

AST · строки 16–20

```
18 Записывает в ReplicationProxy.ReplicatedTags значение Tags
19 Записывает в ReplicationProxy.ReplicatedLocations значение Locations
```

<a id="sym-615336"></a>

## FMinimalGameplayCueReplicationProxyForNetSerializer::CopyReplicatedFieldsFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalMinimalGameplayCueReplicationProxyNetSerializer.h, строка 20 · prototype

```
void FMinimalGameplayCueReplicationProxyForNetSerializer::CopyReplicatedFieldsFrom(const FMinimalGameplayCueReplicationProxy & ReplicationProxy)
```

[Разбор связанной реализации](symbols-0616.md#sym-615334)

<a id="sym-615337"></a>

## FMinimalGameplayCueReplicationProxyForNetSerializer::AssignReplicatedFieldsTo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalMinimalGameplayCueReplicationProxyNetSerializer.h, строка 21 · prototype

```
void FMinimalGameplayCueReplicationProxyForNetSerializer::AssignReplicatedFieldsTo(FMinimalGameplayCueReplicationProxy & ReplicationProxy) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615335)

<a id="sym-615338"></a>

## FMinimalReplicationTagCountMapForNetSerializer::CopyReplicatedFieldsFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalMinimalReplicationTagCountMapNetSerializer.cpp, строка 10 · function

```
void FMinimalReplicationTagCountMapForNetSerializer::CopyReplicatedFieldsFrom(const FMinimalReplicationTagCountMap & TagCountMap)
```

Передаёт управление TagCountMap.TagMap.GetKeys с аргументами Tags. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает TagCountMap.TagMap.GetKeys(Tags)
```

<a id="sym-615339"></a>

## FMinimalReplicationTagCountMapForNetSerializer::AssignReplicatedFieldsTo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalMinimalReplicationTagCountMapNetSerializer.cpp, строка 15 · function

```
void FMinimalReplicationTagCountMapForNetSerializer::AssignReplicatedFieldsTo(FMinimalReplicationTagCountMap & TagCountMap) const
```

AST · строки 15–22

```
17 Объявляет — TMap<FGameplayTag, int32>& TagMap = TagCountMap.TagMap;
18 Перебор — for (const FGameplayTag& Tag : Tags)
20   Записывает в TagMap.FindOrAdd(Tag) значение 1
```

<a id="sym-615340"></a>

## FMinimalReplicationTagCountMapForNetSerializer::ClampTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalMinimalReplicationTagCountMapNetSerializer.cpp, строка 24 · function

```
void FMinimalReplicationTagCountMapForNetSerializer::ClampTagCount(SIZE_T MaxTagCount)
```

AST · строки 24–31

```
26 Если (static_cast<uint32>(Tags.Num()) > MaxTagCount)
29   Вызывает Tags.SetNum(static_cast<int32>(static_cast<SSIZE_T>(MaxTagCount)), EAllowShrinking::No)
```

<a id="sym-615341"></a>

## FMinimalReplicationTagCountMapForNetSerializer::CopyReplicatedFieldsFrom

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalMinimalReplicationTagCountMapNetSerializer.h, строка 18 · prototype

```
void FMinimalReplicationTagCountMapForNetSerializer::CopyReplicatedFieldsFrom(const FMinimalReplicationTagCountMap & TagCountMap)
```

[Разбор связанной реализации](symbols-0616.md#sym-615338)

<a id="sym-615342"></a>

## FMinimalReplicationTagCountMapForNetSerializer::AssignReplicatedFieldsTo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalMinimalReplicationTagCountMapNetSerializer.h, строка 19 · prototype

```
void FMinimalReplicationTagCountMapForNetSerializer::AssignReplicatedFieldsTo(FMinimalReplicationTagCountMap & TagCountMap) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615339)

<a id="sym-615343"></a>

## FMinimalReplicationTagCountMapForNetSerializer::GetTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalMinimalReplicationTagCountMapNetSerializer.h, строка 21 · prototype

```
SIZE_T FMinimalReplicationTagCountMapForNetSerializer::GetTagCount() const
```

[Разбор связанной реализации](symbols-0616.md#sym-615345)

<a id="sym-615344"></a>

## FMinimalReplicationTagCountMapForNetSerializer::ClampTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalMinimalReplicationTagCountMapNetSerializer.h, строка 22 · prototype

```
void FMinimalReplicationTagCountMapForNetSerializer::ClampTagCount(SIZE_T MaxTagCount)
```

[Разбор связанной реализации](symbols-0616.md#sym-615340)

<a id="sym-615345"></a>

## FMinimalReplicationTagCountMapForNetSerializer::GetTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/InternalMinimalReplicationTagCountMapNetSerializer.h, строка 29 · function

```
SIZE_T FMinimalReplicationTagCountMapForNetSerializer::GetTagCount() const
```

AST · строки 29–32

```
31 Возвращает static_cast<uint32>(Tags.Num())
```

<a id="sym-615346"></a>

## UE::Net::CreateAndRegisterMinimalGameplayCueReplicationProxyReplicationFragment

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 22 · prototype

```
FReplicationFragment * UE::Net::CreateAndRegisterMinimalGameplayCueReplicationProxyReplicationFragment(UObject * Owner,const FReplicationStateDescriptor * Descriptor,FFragmentRegistrationContext & Context)
```

[Разбор связанной реализации](symbols-0616.md#sym-615377)

<a id="sym-615347"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 46 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615362)

<a id="sym-615348"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 47 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615363)

<a id="sym-615349"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::SerializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 49 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615364)

<a id="sym-615350"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::DeserializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 50 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615365)

<a id="sym-615351"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 52 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615366)

<a id="sym-615352"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 53 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615367)

<a id="sym-615353"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 55 · prototype

```
bool UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615368)

<a id="sym-615354"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 56 · prototype

```
bool UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615369)

<a id="sym-615355"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::CloneDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 58 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615371)

<a id="sym-615356"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FreeDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 59 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615372)

<a id="sym-615357"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::CollectNetReferences

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 61 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615370)

<a id="sym-615358"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 67 · prototype

```
UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0616.md#sym-615374)

<a id="sym-615359"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 70 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0616.md#sym-615375)

<a id="sym-615360"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 71 · prototype

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0616.md#sym-615376)

<a id="sym-615361"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 79 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FMinimalGameplayCueReplicationProxyNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-615362"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 83 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 83–88

```
85 Объявляет — FNetSerializeArgs NetSerializeArgs = Args;
86 Записывает в NetSerializeArgs.NetSerializerConfig значение &StructNetSerializerConfig
87 Вызывает StructNetSerializer->Serialize(Context, NetSerializeArgs)
```

<a id="sym-615363"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 90 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 90–95

```
92 Объявляет — FNetDeserializeArgs NetDeserializeArgs = Args;
93 Записывает в NetDeserializeArgs.NetSerializerConfig значение &StructNetSerializerConfig
94 Вызывает StructNetSerializer->Deserialize(Context, NetDeserializeArgs)
```

<a id="sym-615364"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::SerializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 97 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 97–102

```
99 Объявляет — FNetSerializeDeltaArgs NetSerializeDeltaArgs = Args;
100 Записывает в NetSerializeDeltaArgs.NetSerializerConfig значение &StructNetSerializerConfig
101 Вызывает StructNetSerializer->SerializeDelta(Context, NetSerializeDeltaArgs)
```

<a id="sym-615365"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::DeserializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 104 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 104–109

```
106 Объявляет — FNetDeserializeDeltaArgs NetDeserializeDeltaArgs = Args;
107 Записывает в NetDeserializeDeltaArgs.NetSerializerConfig значение &StructNetSerializerConfig
108 Вызывает StructNetSerializer->DeserializeDelta(Context, NetDeserializeDeltaArgs)
```

<a id="sym-615366"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 111 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 111–122

```
113 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
115 Объявляет — FMinimalGameplayCueReplicationProxyForNetSerializer TempValue;
116 Вызывает TempValue.CopyReplicatedFieldsFrom(SourceValue)
118 Объявляет — FNetQuantizeArgs QuantizeArgs = Args;
119 Записывает в QuantizeArgs.NetSerializerConfig значение &StructNetSerializerConfig
120 Записывает в QuantizeArgs.Source значение NetSerializerValuePointer(&TempValue)
121 Вызывает StructNetSerializer->Quantize(Context, QuantizeArgs)
```

<a id="sym-615367"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 124 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 124–137

```
126 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
127 Объявляет — SourceType& TargetValue = *reinterpret_cast<SourceType*>(Args.Target);
129 Объявляет — FMinimalGameplayCueReplicationProxyForNetSerializer TempValue;
131 Объявляет — FNetDequantizeArgs DequantizeArgs = Args;
132 Записывает в DequantizeArgs.NetSerializerConfig значение &StructNetSerializerConfig
133 Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(&TempValue)
134 Вызывает StructNetSerializer->Dequantize(Context, DequantizeArgs)
136 Вызывает TempValue.AssignReplicatedFieldsTo(TargetValue)
```

<a id="sym-615368"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 139 · function

```
bool UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 139–172

```
141 Если (Args.bStateIsQuantized)
143   Объявляет — FNetIsEqualArgs IsEqualArgs = Args;
144   Записывает в IsEqualArgs.NetSerializerConfig значение &StructNetSerializerConfig
145   Если (!StructNetSerializer->IsEqual(Context, IsEqualArgs))
147     Возвращает false
150 Иначе
152   Объявляет — const SourceType& Source0 = *reinterpret_cast<const SourceType*>(Args.Source0);
153   Объявляет — const SourceType& Source1 = *reinterpret_cast<const SourceType*>(Args.Source1);
155   Объявляет — FMinimalGameplayCueReplicationProxyForNetSerializer TempValue0;
156   Объявляет — FMinimalGameplayCueReplicationProxyForNetSerializer TempValue1;
158   Вызывает TempValue0.CopyReplicatedFieldsFrom(Source0)
159   Вызывает TempValue1.CopyReplicatedFieldsFrom(Source1)
161   Объявляет — FNetIsEqualArgs IsEqualArgs = Args;
162   Записывает в IsEqualArgs.Source0 значение NetSerializerValuePointer(&TempValue0)
163   Записывает в IsEqualArgs.Source1 значение NetSerializerValuePointer(&TempValue1)
164   Записывает в IsEqualArgs.NetSerializerConfig значение &StructNetSerializerConfig
165   Если (!StructNetSerializer->IsEqual(Context, IsEqualArgs))
167     Возвращает false
171 Возвращает true
```

<a id="sym-615369"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 174 · function

```
bool UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 174–185

```
176 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
178 Объявляет — FMinimalGameplayCueReplicationProxyForNetSerializer TempValue;
179 Вызывает TempValue.CopyReplicatedFieldsFrom(SourceValue)
181 Объявляет — FNetValidateArgs ValidateArgs = Args;
182 Записывает в ValidateArgs.NetSerializerConfig значение &StructNetSerializerConfig
183 Записывает в ValidateArgs.Source значение NetSerializerValuePointer(&TempValue)
184 Возвращает StructNetSerializer->Validate(Context, ValidateArgs)
```

<a id="sym-615370"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::CollectNetReferences

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 187 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 187–192

```
189 Объявляет — FNetCollectReferencesArgs CollectReferencesArgs = Args;
190 Записывает в CollectReferencesArgs.NetSerializerConfig значение &StructNetSerializerConfig
191 Вызывает StructNetSerializer->CollectNetReferences(Context, CollectReferencesArgs)
```

<a id="sym-615371"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::CloneDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 194 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 194–199

```
196 Объявляет — FNetCloneDynamicStateArgs CloneDynamicStateArgs = Args;
197 Записывает в CloneDynamicStateArgs.NetSerializerConfig значение &StructNetSerializerConfig
198 Вызывает StructNetSerializer->CloneDynamicState(Context, CloneDynamicStateArgs)
```

<a id="sym-615372"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FreeDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 201 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 201–206

```
203 Объявляет — FNetFreeDynamicStateArgs FreeDynamicStateArgs = Args;
204 Записывает в FreeDynamicStateArgs.NetSerializerConfig значение &StructNetSerializerConfig
205 Вызывает StructNetSerializer->FreeDynamicState(Context, FreeDynamicStateArgs)
```

<a id="sym-615373"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_WITH_CUSTOM_FRAGMENT_INFO

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 209 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_WITH_CUSTOM_FRAGMENT_INFO(PropertyNetSerializerRegistry_NAME_MinimalGameplayCueReplicationProxyNetSerializer,FMinimalGameplayCueReplicationProxyNetSerializer,CreateAndRegisterMinimalGameplayCueReplicationProxyReplicationFragment)
```

[Одноимённые определения макроса](macros.md#macro-1960)

<a id="sym-615374"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 211 · function

```
UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_MinimalGameplayCueReplicationProxyNetSerializer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 211–214

```
213 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_MinimalGameplayCueReplicationProxyNetSerializer)
```

<a id="sym-615375"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 216 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_MinimalGameplayCueReplicationProxyNetSerializer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 216–219

```
218 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_MinimalGameplayCueReplicationProxyNetSerializer)
```

<a id="sym-615376"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyNetSerializer.cpp, строка 221 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

Границы Ctags · строки 221–247

```
223 Объявляет — constexpr SIZE_T ExpectedSizeOfFMinimalGameplayCueReplicationProxy = 992;
224 Объявляет — constexpr SIZE_T ExpectedAlignOfFMinimalGameplayCueReplicationProxy = 16;
226 Объявляет — constexpr SIZE_T ActualSizeOfFMinimalGameplayCueReplicationProxy = sizeof(FMinimalGameplayCueReplicationProxy);
227 Объявляет — constexpr SIZE_T ActualAlignOfFMinimalGameplayCueReplicationProxy = alignof(FMinimalGameplayCueReplicationProxy);
233 Объявляет — const UStruct* ReplicationProxyStruct = FMinimalGameplayCueReplicationProxyForNetSerializer::StaticStruct();
234 Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
235 Записывает в StructNetSerializerConfig.StateDescriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(ReplicationProxyStruct, Params)
237 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfig.StateDescriptor.GetReference();
240 Если ((sizeof(QuantizedType) < Descriptor->InternalSize) || (alignof(QuantizedType) < Descriptor->InternalAlignment))
242   Вызывает LowLevelFatalError(TEXT("FMinimalGameplayCueReplicationProxyNetSerializer::FQuantizedType has size %u and alignment %u but requires size %u and alignment %u."), uint32(sizeof(FQuantizedType)), uint32(alignof(FQuantizedType)), Descriptor->InternalSize, Descriptor->InternalAlignment)
245 Вызывает ensureMsgf(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasDynamicState), TEXT("FMinimalGameplayCueReplicationProxyNetSerializer seems to no longer have dynamic state."))
246 Вызывает ensureMsgf(!EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasObjectReference), TEXT("FMinimalGameplayCueReplicationProxyNetSerializer seems to have object references."))
```

<a id="sym-615377"></a>

## UE::Net::CreateAndRegisterMinimalGameplayCueReplicationProxyReplicationFragment

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.cpp, строка 23 · function

```
FReplicationFragment * UE::Net::CreateAndRegisterMinimalGameplayCueReplicationProxyReplicationFragment(UObject * Owner,const FReplicationStateDescriptor * Descriptor,FFragmentRegistrationContext & Context)
```

AST · строки 23–32

```
25 Если (FMinimalGameplayCueReplicationProxyReplicationFragment* Fragment = new FMinimalGameplayCueReplicationProxyReplicationFragment(Context.GetFragmentTraits() | EReplicationFragmentTraits::DeleteWithInstanceProtocol, Owner, Descriptor))
27   Вызывает Fragment->Register(Context)
28   Возвращает Fragment
31 Возвращает nullptr
```

<a id="sym-615378"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::FMinimalGameplayCueReplicationProxyReplicationFragment

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.cpp, строка 34 · function

```
UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::FMinimalGameplayCueReplicationProxyReplicationFragment(EReplicationFragmentTraits InTraits,UObject * InOwner,const FReplicationStateDescriptor * InDescriptor)
```

AST · строки 34–73

```
35 Инициализирует — : FReplicationFragment(InTraits) , ReplicationStateDescriptor(InDescriptor) , Owner(InOwner)
40 Обновляет Traits операцией |= с EReplicationFragmentTraits::HasPersistentTargetStateBuffer
42 Если (EnumHasAnyFlags(InTraits, EReplicationFragmentTraits::CanReplicate))
44   Обновляет Traits операцией |= с EReplicationFragmentTraits::NeedsPoll
47   Вызывает check(EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::UseSerializerIsEqual))
49   Записывает в SrcReplicationState значение MakeUnique<FPropertyReplicationState>(InDescriptor)
52 Ветка препроцессора — #if WITH_PUSH_MODEL
53   Если (EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::HasPushBasedDirtiness))
55     Обновляет Traits операцией |= с EReplicationFragmentTraits::HasPushBasedDirtiness
56     Если (EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::HasFullPushBasedDirtiness))
58       Обновляет Traits операцией |= с EReplicationFragmentTraits::HasFullPushBasedDirtiness
63 Если (EnumHasAnyFlags(InTraits, EReplicationFragmentTraits::CanReceive))
65   Если (EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::HasRepNotifies))
67     Вызывает ensureMsgf(!EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::KeepPreviousState), TEXT("FMinimalGameplayCueReplicationProxyReplicationFragment doesn't support OnRep calls with previous value."))
71   Обновляет Traits операцией |= с EReplicationFragmentTraits::HasRepNotifies | EReplicationFragmentTraits::NeedsLegacyCallbacks
```

<a id="sym-615379"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::Register

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.cpp, строка 75 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::Register(FFragmentRegistrationContext & Context)
```

AST · строки 75–79

```
77 Объявляет — FPropertyReplicationState* ReplicationState = SrcReplicationState.Get();
78 Вызывает Context.RegisterReplicationFragment(this, ReplicationStateDescriptor.GetReference(), (ReplicationState ? ReplicationState->GetStateBuffer() : nullptr))
```

<a id="sym-615380"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::ApplyReplicatedState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.cpp, строка 81 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::ApplyReplicatedState(FReplicationStateApplyContext & ApplyContext) const
```

AST · строки 81–99

```
83 Объявляет — uint8* ExternalStatePointer = reinterpret_cast<uint8*>(Owner) + ReplicationStateDescriptor->MemberProperties[0]->GetOffset_ForGC();
86 Объявляет — FMinimalGameplayCueReplicationProxy* ExternalSourceState = reinterpret_cast<FMinimalGameplayCueReplicationProxy*>(ExternalStatePointer);
87 Записывает в ExternalSourceState->LocalTags значение MoveTemp(ExternalSourceState->ReplicatedTags)
88 Вызывает ExternalSourceState->LocalBitMask.Init(true /* initial value */, ExternalSourceState->LocalTags.Num())
91 Объявляет — FNetDequantizeArgs DequantizeArgs = {};
92 Записывает в DequantizeArgs.Source значение NetSerializerValuePointer(ApplyContext.StateBufferData.RawStateBuffer)
93 Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(ExternalSourceState)
94 Записывает в DequantizeArgs.NetSerializerConfig значение ReplicationStateDescriptor->MemberSerializerDescriptors[0].SerializerConfig
95 Объявляет — const FNetSerializer* Serializer = ReplicationStateDescriptor->MemberSerializerDescriptors[0].Serializer;
96 Вызывает Serializer->Dequantize(*ApplyContext.NetSerializationContext, DequantizeArgs)
98 Вызывает MimicMinimalGameplayCueReplicationProxyReceiveLogic(ApplyContext)
```

<a id="sym-615381"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::PollReplicatedState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.cpp, строка 101 · function

```
bool UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::PollReplicatedState(EReplicationFragmentPollFlags PollOption)
```

AST · строки 101–123

```
104 Объявляет — const bool bPoll = EnumHasAnyFlags(PollOption, EReplicationFragmentPollFlags::PollAllState) || (EnumHasAnyFlags(PollOption, EReplicationFragmentPollFlags::PollDirtyState) && (!EnumHasAnyFlags(EReplicationFragmentTraits::HasPushBasedDirtiness, Traits) || SrcReplicationState->IsDirtyForPolling()));
107 Если (bPoll)
109   Объявляет — const uint8* ExternalStateBuffer = reinterpret_cast<uint8*>(Owner) + ReplicationStateDescriptor->MemberProperties[0]->GetOffset_ForGC();
110   Объявляет — const FMinimalGameplayCueReplicationProxy* ExternalSourceState = reinterpret_cast<const FMinimalGameplayCueReplicationProxy*>(ExternalStateBuffer);
112   Объявляет — void* CachedStateBuffer = SrcReplicationState->GetStateBuffer();
113   Объявляет — FMinimalGameplayCueReplicationProxy* CachedState = reinterpret_cast<FMinimalGameplayCueReplicationProxy*>(static_cast<uint8*>(CachedStateBuffer) + ReplicationStateDescriptor->MemberDescriptors[0].ExternalMemberOffset);
115   Если (ExternalSourceState->LastSourceArrayReplicationKey != CachedState->LastSourceArrayReplicationKey)
117     Записывает в CachedState->LastSourceArrayReplicationKey значение ExternalSourceState->LastSourceArrayReplicationKey
118     Возвращает SrcReplicationState->PollPropertyReplicationState(Owner)
122 Возвращает SrcReplicationState->IsDirty(0)
```

<a id="sym-615382"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::CollectOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.cpp, строка 125 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::CollectOwner(FReplicationStateOwnerCollector * Owners) const
```

Передаёт управление Owners->AddOwner с аргументами Owner. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает Owners->AddOwner(Owner)
```

<a id="sym-615383"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::CallRepNotifies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.cpp, строка 130 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::CallRepNotifies(FReplicationStateApplyContext & Context)
```

Передаёт управление CallRepNotify с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает CallRepNotify(Context)
```

<a id="sym-615384"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::MimicMinimalGameplayCueReplicationProxyReceiveLogic

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.cpp, строка 135 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::MimicMinimalGameplayCueReplicationProxyReceiveLogic(FReplicationStateApplyContext & Context) const
```

AST · строки 135–224

```
137 Объявляет — uint8* ExternalStatePointer = reinterpret_cast<uint8*>(Owner) + ReplicationStateDescriptor->MemberProperties[0]->GetOffset_ForGC();
138 Объявляет — FMinimalGameplayCueReplicationProxy* ExternalSourceState = reinterpret_cast<FMinimalGameplayCueReplicationProxy*>(ExternalStatePointer);
141 Объявляет — UAbilitySystemComponent* StateOwner = ExternalSourceState->Owner;
142 Объявляет — bool UpdateOwnerTagMap = StateOwner != nullptr;
143 Если (ExternalSourceState->bRequireNonOwningNetConnection && StateOwner)
145   Если (AActor* OwningActor = StateOwner->GetOwner())
147     Если (const UNetConnection* OwnerNetConnection = OwningActor->GetNetConnection())
149       Если (OwnerNetConnection->GetConnectionHandle().GetParentConnectionId() == Context.NetSerializationContext->GetLocalConnectionId())
151         Записывает в UpdateOwnerTagMap значение false
157 Если (!UpdateOwnerTagMap)
159   Завершает вызов без значения
162 Объявляет — FGameplayCueParameters Parameters;
163 Вызывает ExternalSourceState->InitGameplayCueParametersFunc(Parameters, ExternalSourceState->Owner)
164 Объявляет — const FVector OriginalLocationParameter = Parameters.Location;
166 Объявляет — const int32 TagCount = ExternalSourceState->ReplicatedTags.Num();
167 Цикл — for (int32 TagIt = 0; TagIt < TagCount; ++TagIt)
169   Объявляет — FGameplayTag& ReplicatedTag = ExternalSourceState->ReplicatedTags[TagIt];
170   Объявляет — FVector_NetQuantize& ReplicatedLocation = ExternalSourceState->ReplicatedLocations[TagIt];
172   Объявляет — const bool bHasReplicatedLocation = !ReplicatedLocation.IsZero();
173   Если (bHasReplicatedLocation)
175     Записывает в Parameters.Location значение ReplicatedLocation
177   Иначе
179     Записывает в Parameters.Location значение OriginalLocationParameter
182   Объявляет — const int32 LocalIdx = ExternalSourceState->LocalTags.IndexOfByKey(ReplicatedTag);
183   Если (LocalIdx != INDEX_NONE)
186     Записывает в ExternalSourceState->LocalBitMask[LocalIdx] значение false
188   Иначе
191     Записывает в ExternalSourceState->bCachedModifiedOwnerTags значение true
194     Вызывает StateOwner->SetTagMapCount(ReplicatedTag, 1)
195     Вызывает StateOwner->InvokeGameplayCueEvent(ReplicatedTag, EGameplayCueEvent::WhileActive, Parameters)
198     Операция — ExternalSourceState->LastSourceArrayReplicationKey++
203 Записывает в Parameters.Location значение OriginalLocationParameter
205 Записывает в ExternalSourceState->bCachedModifiedOwnerTags значение true
206 Цикл — for (auto It = ExternalSourceState->LocalTags.CreateConstIterator(); It; ++It)
208   Если (!ExternalSourceState->LocalBitMask[It.GetIndex()])
210     Переходит к следующей итерации — continue;
213   Объявляет — FGameplayTag RemovedTag = *It;
214   Вызывает StateOwner->SetTagMapCount(RemovedTag, 0)
216   Вызывает StateOwner->InvokeGameplayCueEvent(RemovedTag, EGameplayCueEvent::Removed, Parameters)
218   Если (bShouldMarkStructDirtyAfterRemoval)
221     Операция — ExternalSourceState->LastSourceArrayReplicationKey++
```

<a id="sym-615385"></a>

## UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::CallRepNotify

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalGameplayCueReplicationProxyReplicationFragment.cpp, строка 226 · function

```
void UE::Net::FMinimalGameplayCueReplicationProxyReplicationFragment::CallRepNotify(FReplicationStateApplyContext & ApplyContext)
```

AST · строки 226–243

```
228 Если (const UFunction* RepNotifyFunction = ReplicationStateDescriptor->MemberPropertyDescriptors[0].RepNotifyFunction)
230   Если (ApplyContext.bIsInit)
232     Объявляет — const uint8* ReceivedState = ApplyContext.StateBufferData.RawStateBuffer;
233     Объявляет — const uint8* DefaultState = ReplicationStateDescriptor->DefaultStateBuffer;
235     Если (FReplicationStateOperations::IsEqualQuantizedState(*ApplyContext.NetSerializationContext, ReceivedState, DefaultState, ReplicationStateDescriptor))
237       Завершает вызов без значения
241   Вызывает Owner->ProcessEvent(const_cast<UFunction*>(RepNotifyFunction), nullptr)
```

<a id="sym-615386"></a>

## UE::Net::CreateAndRegisterMinimalReplicationTagCountMapReplicationFragment

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.cpp, строка 17 · function

```
FReplicationFragment * UE::Net::CreateAndRegisterMinimalReplicationTagCountMapReplicationFragment(UObject * Owner,const FReplicationStateDescriptor * Descriptor,FFragmentRegistrationContext & Context)
```

AST · строки 17–26

```
19 Если (FMinimalReplicationTagCountMapReplicationFragment* Fragment = new FMinimalReplicationTagCountMapReplicationFragment(Context.GetFragmentTraits() | EReplicationFragmentTraits::DeleteWithInstanceProtocol, Owner, Descriptor))
21   Вызывает Fragment->Register(Context)
22   Возвращает Fragment
25 Возвращает nullptr
```

<a id="sym-615387"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::FMinimalReplicationTagCountMapReplicationFragment

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.cpp, строка 28 · function

```
UE::Net::FMinimalReplicationTagCountMapReplicationFragment::FMinimalReplicationTagCountMapReplicationFragment(EReplicationFragmentTraits InTraits,UObject * InOwner,const FReplicationStateDescriptor * InDescriptor)
```

AST · строки 28–67

```
29 Инициализирует — : FReplicationFragment(InTraits) , ReplicationStateDescriptor(InDescriptor) , Owner(InOwner)
34 Обновляет Traits операцией |= с EReplicationFragmentTraits::HasPersistentTargetStateBuffer
36 Если (EnumHasAnyFlags(InTraits, EReplicationFragmentTraits::CanReplicate))
38   Обновляет Traits операцией |= с EReplicationFragmentTraits::NeedsPoll
41   Вызывает check(EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::UseSerializerIsEqual))
43   Записывает в SrcReplicationState значение MakeUnique<FPropertyReplicationState>(InDescriptor)
46 Ветка препроцессора — #if WITH_PUSH_MODEL
47   Если (EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::HasPushBasedDirtiness))
49     Обновляет Traits операцией |= с EReplicationFragmentTraits::HasPushBasedDirtiness
50     Если (EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::HasFullPushBasedDirtiness))
52       Обновляет Traits операцией |= с EReplicationFragmentTraits::HasFullPushBasedDirtiness
57 Если (EnumHasAnyFlags(InTraits, EReplicationFragmentTraits::CanReceive))
59   Если (EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::HasRepNotifies))
61     Вызывает ensureMsgf(!EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::KeepPreviousState), TEXT("FMinimalReplicationTagCountMapReplicationFragment doesn't support OnRep calls with previous value."))
65   Обновляет Traits операцией |= с EReplicationFragmentTraits::HasRepNotifies | EReplicationFragmentTraits::NeedsLegacyCallbacks
```

<a id="sym-615388"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::Register

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.cpp, строка 69 · function

```
void UE::Net::FMinimalReplicationTagCountMapReplicationFragment::Register(FFragmentRegistrationContext & Context)
```

AST · строки 69–73

```
71 Объявляет — FPropertyReplicationState* ReplicationState = SrcReplicationState.Get();
72 Вызывает Context.RegisterReplicationFragment(this, ReplicationStateDescriptor.GetReference(), (ReplicationState ? ReplicationState->GetStateBuffer() : nullptr))
```

<a id="sym-615389"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::ApplyReplicatedState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.cpp, строка 75 · function

```
void UE::Net::FMinimalReplicationTagCountMapReplicationFragment::ApplyReplicatedState(FReplicationStateApplyContext & ApplyContext) const
```

AST · строки 75–95

```
77 Объявляет — uint8* ExternalStatePointer = reinterpret_cast<uint8*>(Owner) + ReplicationStateDescriptor->MemberProperties[0]->GetOffset_ForGC();
80 Объявляет — FMinimalReplicationTagCountMap* ExternalSourceState = reinterpret_cast<FMinimalReplicationTagCountMap*>(ExternalStatePointer);
81 Перебор — for (auto& Pair : ExternalSourceState->TagMap)
83   Записывает в Pair.Value значение 0
87 Объявляет — FNetDequantizeArgs DequantizeArgs = {};
88 Записывает в DequantizeArgs.Source значение NetSerializerValuePointer(ApplyContext.StateBufferData.RawStateBuffer)
89 Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(ExternalSourceState)
90 Записывает в DequantizeArgs.NetSerializerConfig значение ReplicationStateDescriptor->MemberSerializerDescriptors[0].SerializerConfig
91 Объявляет — const FNetSerializer* Serializer = ReplicationStateDescriptor->MemberSerializerDescriptors[0].Serializer;
92 Вызывает Serializer->Dequantize(*ApplyContext.NetSerializationContext, DequantizeArgs)
94 Вызывает MimicMinimalReplicationTagCountMapReceiveLogic(ApplyContext)
```

<a id="sym-615390"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::PollReplicatedState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.cpp, строка 97 · function

```
bool UE::Net::FMinimalReplicationTagCountMapReplicationFragment::PollReplicatedState(EReplicationFragmentPollFlags PollOption)
```

AST · строки 97–119

```
100 Объявляет — const bool bPoll = EnumHasAnyFlags(PollOption, EReplicationFragmentPollFlags::PollAllState) || (EnumHasAnyFlags(PollOption, EReplicationFragmentPollFlags::PollDirtyState) && (!EnumHasAnyFlags(EReplicationFragmentTraits::HasPushBasedDirtiness, Traits) || SrcReplicationState->IsDirtyForPolling()));
103 Если (bPoll)
105   Объявляет — const uint8* ExternalStateBuffer = reinterpret_cast<uint8*>(Owner) + ReplicationStateDescriptor->MemberProperties[0]->GetOffset_ForGC();
106   Объявляет — const FMinimalReplicationTagCountMap* ExternalSourceState = reinterpret_cast<const FMinimalReplicationTagCountMap*>(ExternalStateBuffer);
108   Объявляет — void* CachedStateBuffer = SrcReplicationState->GetStateBuffer();
109   Объявляет — FMinimalReplicationTagCountMap* CachedState = reinterpret_cast<FMinimalReplicationTagCountMap*>(static_cast<uint8*>(CachedStateBuffer) + ReplicationStateDescriptor->MemberDescriptors[0].ExternalMemberOffset);
111   Если (ExternalSourceState->MapID != CachedState->MapID)
113     Записывает в CachedState->MapID значение ExternalSourceState->MapID
114     Возвращает SrcReplicationState->PollPropertyReplicationState(Owner)
118 Возвращает SrcReplicationState->IsDirty(0)
```

<a id="sym-615391"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::CollectOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.cpp, строка 121 · function

```
void UE::Net::FMinimalReplicationTagCountMapReplicationFragment::CollectOwner(FReplicationStateOwnerCollector * Owners) const
```

Передаёт управление Owners->AddOwner с аргументами Owner. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает Owners->AddOwner(Owner)
```

<a id="sym-615392"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::CallRepNotifies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.cpp, строка 126 · function

```
void UE::Net::FMinimalReplicationTagCountMapReplicationFragment::CallRepNotifies(FReplicationStateApplyContext & Context)
```

Передаёт управление CallRepNotify с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает CallRepNotify(Context)
```

<a id="sym-615393"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::MimicMinimalReplicationTagCountMapReceiveLogic

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.cpp, строка 131 · function

```
void UE::Net::FMinimalReplicationTagCountMapReplicationFragment::MimicMinimalReplicationTagCountMapReceiveLogic(FReplicationStateApplyContext & Context) const
```

AST · строки 131–150

```
133 Объявляет — uint8* ExternalStatePointer = reinterpret_cast<uint8*>(Owner) + ReplicationStateDescriptor->MemberProperties[0]->GetOffset_ForGC();
134 Объявляет — FMinimalReplicationTagCountMap* ExternalSourceState = reinterpret_cast<FMinimalReplicationTagCountMap*>(ExternalStatePointer);
137 Операция — ExternalSourceState->MapID++
140 Объявляет — const uint32 ConnectionId = Context.NetSerializationContext->GetLocalConnectionId();
141 Объявляет — UObject* UserData = Context.NetSerializationContext->GetLocalConnectionUserData(ConnectionId);
142 Записывает в ExternalSourceState->LastConnection значение Cast<UNetConnection>(UserData)
144 Объявляет — const UAbilitySystemComponent* StateOwner = ExternalSourceState->Owner;
145 Объявляет — const bool bUpdateOwnerTagMap = StateOwner != nullptr;
146 Если (bUpdateOwnerTagMap)
148   Вызывает ExternalSourceState->UpdateOwnerTagMap()
```

<a id="sym-615394"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::CallRepNotify

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.cpp, строка 152 · function

```
void UE::Net::FMinimalReplicationTagCountMapReplicationFragment::CallRepNotify(FReplicationStateApplyContext & ApplyContext)
```

AST · строки 152–169

```
154 Если (const UFunction* RepNotifyFunction = ReplicationStateDescriptor->MemberPropertyDescriptors[0].RepNotifyFunction)
156   Если (ApplyContext.bIsInit)
158     Объявляет — const uint8* ReceivedState = ApplyContext.StateBufferData.RawStateBuffer;
159     Объявляет — const uint8* DefaultState = ReplicationStateDescriptor->DefaultStateBuffer;
161     Если (FReplicationStateOperations::IsEqualQuantizedState(*ApplyContext.NetSerializationContext, ReceivedState, DefaultState, ReplicationStateDescriptor))
163       Завершает вызов без значения
167   Вызывает Owner->ProcessEvent(const_cast<UFunction*>(RepNotifyFunction), nullptr)
```

<a id="sym-615395"></a>

## UE::Net::CreateAndRegisterMinimalReplicationTagCountMapReplicationFragment

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.h, строка 13 · prototype

```
FReplicationFragment * UE::Net::CreateAndRegisterMinimalReplicationTagCountMapReplicationFragment(UObject * Owner,const FReplicationStateDescriptor * Descriptor,FFragmentRegistrationContext & Context)
```

[Разбор связанной реализации](symbols-0616.md#sym-615386)

<a id="sym-615396"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::FMinimalReplicationTagCountMapReplicationFragment

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.h, строка 24 · prototype

```
UE::Net::FMinimalReplicationTagCountMapReplicationFragment::FMinimalReplicationTagCountMapReplicationFragment(EReplicationFragmentTraits InTraits,UObject * InOwner,const FReplicationStateDescriptor * InDescriptor)
```

[Разбор связанной реализации](symbols-0616.md#sym-615387)

<a id="sym-615397"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::Register

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.h, строка 26 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapReplicationFragment::Register(FFragmentRegistrationContext & Context)
```

[Разбор связанной реализации](symbols-0616.md#sym-615388)

<a id="sym-615398"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::ApplyReplicatedState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.h, строка 29 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapReplicationFragment::ApplyReplicatedState(FReplicationStateApplyContext & Context) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615389)

<a id="sym-615399"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::PollReplicatedState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.h, строка 30 · prototype

```
bool UE::Net::FMinimalReplicationTagCountMapReplicationFragment::PollReplicatedState(EReplicationFragmentPollFlags PollOption)
```

[Разбор связанной реализации](symbols-0616.md#sym-615390)

<a id="sym-615400"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::CallRepNotifies

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.h, строка 31 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapReplicationFragment::CallRepNotifies(FReplicationStateApplyContext & Context)
```

[Разбор связанной реализации](symbols-0616.md#sym-615392)

<a id="sym-615401"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::CollectOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.h, строка 32 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapReplicationFragment::CollectOwner(FReplicationStateOwnerCollector * Owners) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615391)

<a id="sym-615402"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::MimicMinimalReplicationTagCountMapReceiveLogic

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.h, строка 35 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapReplicationFragment::MimicMinimalReplicationTagCountMapReceiveLogic(FReplicationStateApplyContext & Context) const
```

[Разбор связанной реализации](symbols-0616.md#sym-615393)

<a id="sym-615403"></a>

## UE::Net::FMinimalReplicationTagCountMapReplicationFragment::CallRepNotify

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountMapReplicationFragment.h, строка 36 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapReplicationFragment::CallRepNotify(FReplicationStateApplyContext & Context)
```

[Разбор связанной реализации](symbols-0616.md#sym-615394)

<a id="sym-615404"></a>

## UE::Net::CreateAndRegisterMinimalReplicationTagCountMapReplicationFragment

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 20 · prototype

```
FReplicationFragment * UE::Net::CreateAndRegisterMinimalReplicationTagCountMapReplicationFragment(UObject * Owner,const FReplicationStateDescriptor * Descriptor,FFragmentRegistrationContext & Context)
```

[Разбор связанной реализации](symbols-0616.md#sym-615386)

<a id="sym-615405"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 43 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615421)

<a id="sym-615406"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 44 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615422)

<a id="sym-615407"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::SerializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 46 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615423)

<a id="sym-615408"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::DeserializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 47 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615424)

<a id="sym-615409"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 49 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615425)

<a id="sym-615410"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 50 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615426)

<a id="sym-615411"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 52 · prototype

```
bool UE::Net::FMinimalReplicationTagCountMapNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615427)

<a id="sym-615412"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 53 · prototype

```
bool UE::Net::FMinimalReplicationTagCountMapNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615428)

<a id="sym-615413"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::CloneDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 55 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615430)

<a id="sym-615414"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::FreeDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 56 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615431)

<a id="sym-615415"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::CollectNetReferences

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 58 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-0616.md#sym-615429)

<a id="sym-615416"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::GetMaxReplicatedTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 61 · prototype

```
SIZE_T UE::Net::FMinimalReplicationTagCountMapNetSerializer::GetMaxReplicatedTagCount()
```

[Разбор связанной реализации](symbols-0616.md#sym-615432)

<a id="sym-615417"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 66 · prototype

```
UE::Net::FMinimalReplicationTagCountMapNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0616.md#sym-615434)

<a id="sym-615418"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 69 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0616.md#sym-615435)

<a id="sym-615419"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 70 · prototype

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0616.md#sym-615436)

<a id="sym-615420"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 78 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FMinimalReplicationTagCountMapNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-615421"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 82 · function

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 82–87

```
84 Объявляет — FNetSerializeArgs NetSerializeArgs = Args;
85 Записывает в NetSerializeArgs.NetSerializerConfig значение &StructNetSerializerConfig
86 Вызывает StructNetSerializer->Serialize(Context, NetSerializeArgs)
```

<a id="sym-615422"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 89 · function

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 89–94

```
91 Объявляет — FNetDeserializeArgs NetDeserializeArgs = Args;
92 Записывает в NetDeserializeArgs.NetSerializerConfig значение &StructNetSerializerConfig
93 Вызывает StructNetSerializer->Deserialize(Context, NetDeserializeArgs)
```

<a id="sym-615423"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::SerializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 96 · function

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 96–101

```
98 Объявляет — FNetSerializeDeltaArgs NetSerializeDeltaArgs = Args;
99 Записывает в NetSerializeDeltaArgs.NetSerializerConfig значение &StructNetSerializerConfig
100 Вызывает StructNetSerializer->SerializeDelta(Context, NetSerializeDeltaArgs)
```

<a id="sym-615424"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::DeserializeDelta

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 103 · function

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 103–108

```
105 Объявляет — FNetDeserializeDeltaArgs NetDeserializeDeltaArgs = Args;
106 Записывает в NetDeserializeDeltaArgs.NetSerializerConfig значение &StructNetSerializerConfig
107 Вызывает StructNetSerializer->DeserializeDelta(Context, NetDeserializeDeltaArgs)
```

<a id="sym-615425"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 110 · function

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 110–125

```
112 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
114 Объявляет — FMinimalReplicationTagCountMapForNetSerializer TempValue;
115 Вызывает TempValue.CopyReplicatedFieldsFrom(SourceValue)
118 Объявляет — const SIZE_T MaxTagCount = GetMaxReplicatedTagCount();
119 Вызывает TempValue.ClampTagCount(MaxTagCount)
121 Объявляет — FNetQuantizeArgs QuantizeArgs = Args;
122 Записывает в QuantizeArgs.NetSerializerConfig значение &StructNetSerializerConfig
123 Записывает в QuantizeArgs.Source значение NetSerializerValuePointer(&TempValue)
124 Вызывает StructNetSerializer->Quantize(Context, QuantizeArgs)
```

<a id="sym-615426"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 127 · function

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 127–148

```
129 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
130 Объявляет — SourceType& TargetValue = *reinterpret_cast<SourceType*>(Args.Target);
133 Объявляет — FMinimalReplicationTagCountMapForNetSerializer TempValue;
135 Объявляет — FNetDequantizeArgs DequantizeArgs = Args;
136 Записывает в DequantizeArgs.NetSerializerConfig значение &StructNetSerializerConfig
137 Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(&TempValue)
138 Вызывает StructNetSerializer->Dequantize(Context, DequantizeArgs)
141 Если (TempValue.GetTagCount() > GetMaxReplicatedTagCount())
143   Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
144   Завершает вызов без значения
147 Вызывает TempValue.AssignReplicatedFieldsTo(TargetValue)
```

<a id="sym-615427"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 150 · function

```
bool UE::Net::FMinimalReplicationTagCountMapNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 150–187

```
152 Если (Args.bStateIsQuantized)
154   Объявляет — FNetIsEqualArgs IsEqualArgs = Args;
155   Записывает в IsEqualArgs.NetSerializerConfig значение &StructNetSerializerConfig
156   Если (!StructNetSerializer->IsEqual(Context, IsEqualArgs))
158     Возвращает false
161 Иначе
163   Объявляет — const SourceType& Source0 = *reinterpret_cast<const SourceType*>(Args.Source0);
164   Объявляет — const SourceType& Source1 = *reinterpret_cast<const SourceType*>(Args.Source1);
166   Объявляет — FMinimalReplicationTagCountMapForNetSerializer TempValue0;
167   Объявляет — FMinimalReplicationTagCountMapForNetSerializer TempValue1;
169   Объявляет — const SIZE_T MaxTagCount = GetMaxReplicatedTagCount();
170   Вызывает TempValue0.CopyReplicatedFieldsFrom(Source0)
171   Вызывает TempValue0.ClampTagCount(MaxTagCount)
173   Вызывает TempValue1.CopyReplicatedFieldsFrom(Source1)
174   Вызывает TempValue1.ClampTagCount(MaxTagCount)
176   Объявляет — FNetIsEqualArgs IsEqualArgs = Args;
177   Записывает в IsEqualArgs.Source0 значение NetSerializerValuePointer(&TempValue0)
178   Записывает в IsEqualArgs.Source1 значение NetSerializerValuePointer(&TempValue1)
179   Записывает в IsEqualArgs.NetSerializerConfig значение &StructNetSerializerConfig
180   Если (!StructNetSerializer->IsEqual(Context, IsEqualArgs))
182     Возвращает false
186 Возвращает true
```

<a id="sym-615428"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 189 · function

```
bool UE::Net::FMinimalReplicationTagCountMapNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 189–208

```
191 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
193 Объявляет — FMinimalReplicationTagCountMapForNetSerializer TempValue;
194 Вызывает TempValue.CopyReplicatedFieldsFrom(SourceValue)
198 Объявляет — const SIZE_T MaxTagCount = GetMaxReplicatedTagCount();
199 Если (TempValue.GetTagCount() > MaxTagCount)
201   Возвращает false
204 Объявляет — FNetValidateArgs ValidateArgs = Args;
205 Записывает в ValidateArgs.NetSerializerConfig значение &StructNetSerializerConfig
206 Записывает в ValidateArgs.Source значение NetSerializerValuePointer(&TempValue)
207 Возвращает StructNetSerializer->Validate(Context, ValidateArgs)
```

<a id="sym-615429"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::CollectNetReferences

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 210 · function

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 210–212

```
211 Пустое тело функции.
```

<a id="sym-615430"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::CloneDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 214 · function

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 214–219

```
216 Объявляет — FNetCloneDynamicStateArgs CloneDynamicStateArgs = Args;
217 Записывает в CloneDynamicStateArgs.NetSerializerConfig значение &StructNetSerializerConfig
218 Вызывает StructNetSerializer->CloneDynamicState(Context, CloneDynamicStateArgs)
```

<a id="sym-615431"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::FreeDynamicState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 221 · function

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 221–226

```
223 Объявляет — FNetFreeDynamicStateArgs FreeDynamicStateArgs = Args;
224 Записывает в FreeDynamicStateArgs.NetSerializerConfig значение &StructNetSerializerConfig
225 Вызывает StructNetSerializer->FreeDynamicState(Context, FreeDynamicStateArgs)
```

<a id="sym-615432"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::GetMaxReplicatedTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 228 · function

```
SIZE_T UE::Net::FMinimalReplicationTagCountMapNetSerializer::GetMaxReplicatedTagCount()
```

AST · строки 228–236

```
230 Объявляет — const UGameplayAbilitiesDeveloperSettings* DeveloperSettings = GetDefault<UGameplayAbilitiesDeveloperSettings>();
231 Объявляет — const int32 BitCount = DeveloperSettings->MinimalReplicationTagCountBits;
232 Объявляет — const int32 ClampedBitCount = FMath::Clamp(BitCount, 1, 16);
234 Объявляет — const uint32 MaxCount = (1U << static_cast<uint32>(ClampedBitCount)) - 1U;
235 Возвращает MaxCount
```

<a id="sym-615433"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_WITH_CUSTOM_FRAGMENT_INFO

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 239 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_WITH_CUSTOM_FRAGMENT_INFO(PropertyNetSerializerRegistry_NAME_MinimalReplicationTagCountMap,FMinimalReplicationTagCountMapNetSerializer,CreateAndRegisterMinimalReplicationTagCountMapReplicationFragment)
```

[Одноимённые определения макроса](macros.md#macro-1960)

<a id="sym-615434"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 241 · function

```
UE::Net::FMinimalReplicationTagCountMapNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_MinimalReplicationTagCountMap. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 241–244

```
243 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_MinimalReplicationTagCountMap)
```

<a id="sym-615435"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 246 · function

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_MinimalReplicationTagCountMap. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 246–249

```
248 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_MinimalReplicationTagCountMap)
```

<a id="sym-615436"></a>

## UE::Net::FMinimalReplicationTagCountMapNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/MinimalReplicationTagCountNetSerializer.cpp, строка 251 · function

```
void UE::Net::FMinimalReplicationTagCountMapNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

Границы Ctags · строки 251–280

```
253 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
254   Объявляет — constexpr SIZE_T ExpectedSizeOfFMinimalReplicationTagCountMap = 32 + sizeof(TMap<FGameplayTag, int32>);
255   Ветка препроцессора — #else
256     Объявляет — constexpr SIZE_T ExpectedSizeOfFMinimalReplicationTagCountMap = 24 + sizeof(TMap<FGameplayTag, int32>);
258 Объявляет — constexpr SIZE_T ExpectedAlignOfFMinimalReplicationTagCountMap = 8;
260 Объявляет — constexpr SIZE_T ActualSizeOfFMinimalReplicationTagCountMap = sizeof(FMinimalReplicationTagCountMap);
261 Объявляет — constexpr SIZE_T ActualAlignOfFMinimalReplicationTagCountMap = alignof(FMinimalReplicationTagCountMap);
264 Вызывает ensureMsgf(ExpectedSizeOfFMinimalReplicationTagCountMap == ActualSizeOfFMinimalReplicationTagCountMap && ExpectedAlignOfFMinimalReplicationTagCountMap == ActualAlignOfFMinimalReplicationTagCountMap, TEXT("%s"), TEXT("FMinimalReplicationTagCountMap layout has changed. Might need to update FMinimalReplicationTagCountMapNetSerializer to include new data."))
266 Объявляет — const UStruct* TagCountMapStruct = FMinimalReplicationTagCountMapForNetSerializer::StaticStruct();
267 Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
268 Записывает в StructNetSerializerConfig.StateDescriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(TagCountMapStruct, Params)
270 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfig.StateDescriptor.GetReference();
273 Если ((sizeof(QuantizedType) < Descriptor->InternalSize) || (alignof(QuantizedType) < Descriptor->InternalAlignment))
275   Вызывает LowLevelFatalError(TEXT("FMinimalReplicationTagCountMapNetSerializer::FQuantizedType has size %u and alignment %u but requires size %u and alignment %u."), uint32(sizeof(FQuantizedType)), uint32(alignof(FQuantizedType)), Descriptor->InternalSize, Descriptor->InternalAlignment)
278 Вызывает ensureMsgf(EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasDynamicState), TEXT("FMinimalReplicationTagCountMapNetSerializer seems to no longer have dynamic state. Should remove trait from the NetSerializer."))
279 Вызывает ensureMsgf(!EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasObjectReference), TEXT("FMinimalReplicationTagCountMapNetSerializer seems to have object references. Need to add trait to the NetSerializer."))
```

<a id="sym-615437"></a>

## UE::Net::FPredictionKeyNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 42 · prototype

```
void UE::Net::FPredictionKeyNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615447)

<a id="sym-615438"></a>

## UE::Net::FPredictionKeyNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 43 · prototype

```
void UE::Net::FPredictionKeyNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615448)

<a id="sym-615439"></a>

## UE::Net::FPredictionKeyNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 45 · prototype

```
void UE::Net::FPredictionKeyNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615449)

<a id="sym-615440"></a>

## UE::Net::FPredictionKeyNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 46 · prototype

```
void UE::Net::FPredictionKeyNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615450)

<a id="sym-615441"></a>

## UE::Net::FPredictionKeyNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 48 · prototype

```
bool UE::Net::FPredictionKeyNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615451)

<a id="sym-615442"></a>

## UE::Net::FPredictionKeyNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 49 · prototype

```
bool UE::Net::FPredictionKeyNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-0616.md#sym-615452)

<a id="sym-615443"></a>

## UE::Net::FPredictionKeyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 54 · prototype

```
UE::Net::FPredictionKeyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0616.md#sym-615454)

<a id="sym-615444"></a>

## UE::Net::FPredictionKeyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 57 · prototype

```
void UE::Net::FPredictionKeyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0616.md#sym-615455)

<a id="sym-615445"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 63 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FPredictionKeyNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-615446"></a>

## UE::Net::GetNetConnectionEnsured

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 68 · function

```
const UNetConnection * UE::Net::GetNetConnectionEnsured(const FNetSerializationContext & Context,uint32 ConnectionId)
```

AST · строки 68–80

```
71 Если (UObject* UserData = Context.GetLocalConnectionUserData(ConnectionId))
73   Объявляет — const UNetConnection* NetConnection = Cast<UNetConnection>(UserData);
74   Вызывает ensureMsgf(NetConnection, TEXT("Expected FNetSerializationContext::GetLocalConnectionUserData to always return a NetConnection. Instead we received %s"), *GetNameSafe(UserData))
76   Возвращает NetConnection
79 Возвращает nullptr
```

<a id="sym-615447"></a>

## UE::Net::FPredictionKeyNetSerializer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 82 · function

```
void UE::Net::FPredictionKeyNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 82–98

```
84 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
86 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
88 Вызывает Writer->WriteBool(Value.bIsServerInitiated)
90 Объявляет — const UNetConnection* NetConnection = GetNetConnectionEnsured(Context, Context.GetLocalConnectionId());
91 Объявляет — const bool bIsServerSendingToProxy = NetConnection && NetConnection->IsProxyConnection();
92 Объявляет — const bool bIsProxySendingToServer = NetConnection && (NetConnection->GetDriver()->GetProxyType() == UE::Net::EProxyType::Backend);
93 Объявляет — const bool bShouldWriteKey = (Value.CurrentKey > 0) && (Value.bIsServerInitiated || (Value.OwningConnectionId == 0) || (Value.OwningConnectionId == Context.GetLocalConnectionId()) || bIsServerSendingToProxy || bIsProxySendingToServer);
94 Если (Writer->WriteBool(bShouldWriteKey))
96   Вызывает Writer->WriteBits(Value.CurrentKey, 15U)
```

<a id="sym-615448"></a>

## UE::Net::FPredictionKeyNetSerializer::Deserialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 100 · function

```
void UE::Net::FPredictionKeyNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 100–118

```
102 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
104 Объявляет — QuantizedType TempValue = {};
105 Записывает в TempValue.bIsServerInitiated значение Reader->ReadBool()
106 Если (Reader->ReadBool())
108   Записывает в TempValue.CurrentKey значение Reader->ReadBits(15U)
111 Если (TempValue.CurrentKey > 0 && !TempValue.bIsServerInitiated)
113   Записывает в TempValue.OwningConnectionId значение Context.GetLocalConnectionId()
116 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
117 Записывает в Target значение TempValue
```

<a id="sym-615449"></a>

## UE::Net::FPredictionKeyNetSerializer::Quantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 120 · function

```
void UE::Net::FPredictionKeyNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

AST · строки 120–145

```
122 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
123 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
124 Записывает в Target значение {}
126 Записывает в Target.bIsServerInitiated значение Source.IsServerInitiatedKey()
127 Если (Source.IsValidKey())
129   Записывает в Target.CurrentKey значение uint16(Source.Current)
132   Если (UPackageMapClient* PackageMap = Cast<UPackageMapClient>(Source.PredictiveConnectionObjectKey.ResolveObjectPtr()))
134     Если (const UNetConnection* Connection = PackageMap->GetConnection())
136       Объявляет — uint32 OwningConnectionId = Connection->GetConnectionHandle().GetParentConnectionId();
138       Вызывает ensureMsgf(!Target.OwningConnectionId || Target.OwningConnectionId == OwningConnectionId, TEXT("FPredictionKeyNetSerializer::Quantize is stomping an existing OwningConnectionId with a new one (this should never happen)"))
141       Записывает в Target.OwningConnectionId значение OwningConnectionId
```

<a id="sym-615450"></a>

## UE::Net::FPredictionKeyNetSerializer::Dequantize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 147 · function

```
void UE::Net::FPredictionKeyNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 147–163

```
149 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
150 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
152 Записывает в Target.bIsServerInitiated значение Source.bIsServerInitiated
153 Записывает в Target.Current значение int16(Source.CurrentKey)
156 Если (Source.OwningConnectionId != 0)
158   Если (const UNetConnection* NetConnection = GetNetConnectionEnsured(Context, Source.OwningConnectionId))
160     Записывает в Target.PredictiveConnectionObjectKey значение FObjectKey(NetConnection->PackageMap)
```

<a id="sym-615451"></a>

## UE::Net::FPredictionKeyNetSerializer::IsEqual

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 165 · function

```
bool UE::Net::FPredictionKeyNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

AST · строки 165–206

```
167 Если (Args.bStateIsQuantized)
169   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
170   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
172   Объявляет — const bool bIsEqual = (Value0.CurrentKey == Value1.CurrentKey) & (Value0.bIsServerInitiated == Value1.bIsServerInitiated) & (Value0.OwningConnectionId == Value1.OwningConnectionId);
174   Возвращает bIsEqual
176 Иначе
178   Объявляет — const SourceType& Value0 = *reinterpret_cast<const SourceType*>(Args.Source0);
179   Объявляет — const SourceType& Value1 = *reinterpret_cast<const SourceType*>(Args.Source1);
180   Если (Value0.IsValidKey() != Value1.IsValidKey())
182     Возвращает false
185   Если (Value0.IsValidKey())
187     Объявляет — const bool bIsSameKey = (Value0.Current == Value1.Current) & (Value0.bIsServerInitiated == Value1.bIsServerInitiated);
188     Если (!bIsSameKey)
190       Возвращает false
193     Если (Value0.GetPredictiveConnectionKey() != Value1.GetPredictiveConnectionKey())
195       Возвращает false
198     Возвращает true
200   Иначе
203     Возвращает true
```

<a id="sym-615452"></a>

## UE::Net::FPredictionKeyNetSerializer::Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 208 · function

```
bool UE::Net::FPredictionKeyNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 208–211

```
210 Возвращает true
```

<a id="sym-615453"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 214 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_PredictionKey,FPredictionKeyNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-615454"></a>

## UE::Net::FPredictionKeyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 216 · function

```
UE::Net::FPredictionKeyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_PredictionKey. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 216–219

```
218 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_PredictionKey)
```

<a id="sym-615455"></a>

## UE::Net::FPredictionKeyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Serialization/PredictionKeyNetSerializer.cpp, строка 221 · function

```
void UE::Net::FPredictionKeyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_PredictionKey. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 221–224

```
223 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_PredictionKey)
```

<a id="sym-615456"></a>

## TestAllAbilitySystemComponentCallbacks::IsSameAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 28 · function

```
bool TestAllAbilitySystemComponentCallbacks::IsSameAbility(const UGameplayAbility * GameplayAbility,const UGameplayAbility * ExpectedAbility)
```

AST · строки 28–38

```
30 Если (ExpectedAbility->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::NonInstanced)
32   Возвращает GameplayAbility == ExpectedAbility
34 Иначе
36   Возвращает GameplayAbility->GetClass()->GetDefaultObject() == ExpectedAbility
```

<a id="sym-615457"></a>

## TestAllAbilitySystemComponentCallbacks::TestAllAbilitySystemComponentCallbacks

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 40 · function

```
TestAllAbilitySystemComponentCallbacks::TestAllAbilitySystemComponentCallbacks(UAbilitySystemComponent * InAbilitySystemComponent,FAutomationTestBase * Test,const UGameplayAbility * ExpectedAbility)
```

AST · строки 40–75

```
41 Инициализирует — : AbilitySystemComponent(InAbilitySystemComponent)
43 Вызывает check(AbilitySystemComponent)
44 Вызывает check(Test)
45 Вызывает check(ExpectedAbility)
48 Записывает в OnAbilityActivated значение AbilitySystemComponent->AbilityActivatedCallbacks.AddLambda([this, ExpectedAbility, Test](UGameplayAbility* InGameplayAbility) { const bool bIsCorrectAbility = IsSameAbility(InGameplayAbility, ExpectedAbility); Test->TestTrue(TEXT(" AbilityActivatedCallbacks with Expected GameplayAbility Instance"), bIsCorrectAbility); bReceivedAbilityActivated = true; })
55 Записывает в OnAbilityCommitted значение AbilitySystemComponent->AbilityCommittedCallbacks.AddLambda([this, ExpectedAbility, Test](UGameplayAbility* InGameplayAbility) { const bool bIsCorrectAbility = IsSameAbility(InGameplayAbility, ExpectedAbility); Test->TestTrue(TEXT(" AbilityCommittedCallbacks with Expected GameplayAbility Instance"), bIsCorrectAbility); bReceivedAbilityCommitted = true; })
62 Записывает в OnAbilityFailed значение AbilitySystemComponent->AbilityFailedCallbacks.AddLambda([this, ExpectedAbility, Test](const UGameplayAbility* InGameplayAbility, const FGameplayTagContainer&) { const bool bIsCorrectAbility = IsSameAbility(InGameplayAbility, ExpectedAbility); Test->TestTrue(TEXT(" AbilityFailedCallbacks with Expected GameplayAbility Instance"), bIsCorrectAbility); bReceiveAbilityFailed = true; })
69 Записывает в OnAbilityEnded значение AbilitySystemComponent->AbilityEndedCallbacks.AddLambda([this, ExpectedAbility, Test](UGameplayAbility* InGameplayAbility) { const bool bIsCorrectAbility = IsSameAbility(InGameplayAbility, ExpectedAbility); Test->TestTrue(TEXT(" AbilityEndedCallbacks with Expected GameplayAbility Instance"), bIsCorrectAbility); bReceiveAbilityEnded = true; })
```

<a id="sym-615458"></a>

## TestAllAbilitySystemComponentCallbacks::TestAllAbilitySystemComponentCallbacks::__anon264479e90102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 49 · function

```
TestAllAbilitySystemComponentCallbacks::TestAllAbilitySystemComponentCallbacks::__anon264479e90102(UGameplayAbility* InGameplayAbility)
```

Лямбда AST · строки 49–53

```
48 Захват лямбды — [this, ExpectedAbility, Test]
50 Объявляет — const bool bIsCorrectAbility = IsSameAbility(InGameplayAbility, ExpectedAbility);
51 Вызывает Test->TestTrue(TEXT(" AbilityActivatedCallbacks with Expected GameplayAbility Instance"), bIsCorrectAbility)
52 Записывает в bReceivedAbilityActivated значение true
```

<a id="sym-615459"></a>

## TestAllAbilitySystemComponentCallbacks::TestAllAbilitySystemComponentCallbacks::__anon264479e90202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 56 · function

```
TestAllAbilitySystemComponentCallbacks::TestAllAbilitySystemComponentCallbacks::__anon264479e90202(UGameplayAbility* InGameplayAbility)
```

Лямбда AST · строки 56–60

```
55 Захват лямбды — [this, ExpectedAbility, Test]
57 Объявляет — const bool bIsCorrectAbility = IsSameAbility(InGameplayAbility, ExpectedAbility);
58 Вызывает Test->TestTrue(TEXT(" AbilityCommittedCallbacks with Expected GameplayAbility Instance"), bIsCorrectAbility)
59 Записывает в bReceivedAbilityCommitted значение true
```

<a id="sym-615460"></a>

## TestAllAbilitySystemComponentCallbacks::TestAllAbilitySystemComponentCallbacks::__anon264479e90302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 63 · function

```
TestAllAbilitySystemComponentCallbacks::TestAllAbilitySystemComponentCallbacks::__anon264479e90302(const UGameplayAbility* InGameplayAbility, const FGameplayTagContainer&)
```

Лямбда AST · строки 63–67

```
62 Захват лямбды — [this, ExpectedAbility, Test]
64 Объявляет — const bool bIsCorrectAbility = IsSameAbility(InGameplayAbility, ExpectedAbility);
65 Вызывает Test->TestTrue(TEXT(" AbilityFailedCallbacks with Expected GameplayAbility Instance"), bIsCorrectAbility)
66 Записывает в bReceiveAbilityFailed значение true
```

<a id="sym-615461"></a>

## TestAllAbilitySystemComponentCallbacks::TestAllAbilitySystemComponentCallbacks::__anon264479e90402

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 70 · function

```
TestAllAbilitySystemComponentCallbacks::TestAllAbilitySystemComponentCallbacks::__anon264479e90402(UGameplayAbility* InGameplayAbility)
```

Лямбда AST · строки 70–74

```
69 Захват лямбды — [this, ExpectedAbility, Test]
71 Объявляет — const bool bIsCorrectAbility = IsSameAbility(InGameplayAbility, ExpectedAbility);
72 Вызывает Test->TestTrue(TEXT(" AbilityEndedCallbacks with Expected GameplayAbility Instance"), bIsCorrectAbility)
73 Записывает в bReceiveAbilityEnded значение true
```

<a id="sym-615462"></a>

## TestAllAbilitySystemComponentCallbacks::~TestAllAbilitySystemComponentCallbacks

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 77 · function

```
TestAllAbilitySystemComponentCallbacks::~TestAllAbilitySystemComponentCallbacks()
```

AST · строки 77–83

```
79 Вызывает AbilitySystemComponent->AbilityActivatedCallbacks.Remove(OnAbilityActivated)
80 Вызывает AbilitySystemComponent->AbilityCommittedCallbacks.Remove(OnAbilityCommitted)
81 Вызывает AbilitySystemComponent->AbilityFailedCallbacks.Remove(OnAbilityFailed)
82 Вызывает AbilitySystemComponent->AbilityEndedCallbacks.Remove(OnAbilityEnded)
```

<a id="sym-615463"></a>

## AbilitySystemComponentTestSuite::AbilitySystemComponentTestSuite

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 99 · function

```
AbilitySystemComponentTestSuite::AbilitySystemComponentTestSuite(UWorld * WorldIn,FAutomationTestBase * TestIn)
```

AST · строки 99–116

```
100 Инициализирует — : World(WorldIn) , Test(TestIn)
106 Записывает в SourceActor значение World->SpawnActor<AAbilitySystemTestPawn>()
107 Записывает в SourceController значение World->SpawnActor<APlayerController>()
108 Вызывает SourceController->Possess(SourceActor)
109 Записывает в SourceLocalPlayer значение NewObject<ULocalPlayer>(GEngine, ULocalPlayer::StaticClass())
110 Вызывает SourceController->SetPlayer(SourceLocalPlayer)
111 Записывает в SourceComponent значение SourceActor->GetAbilitySystemComponent()
114 Записывает в DestActor значение World->SpawnActor<AAbilitySystemTestPawn>()
115 Записывает в DestComponent значение DestActor->GetAbilitySystemComponent()
```

<a id="sym-615464"></a>

## AbilitySystemComponentTestSuite::~AbilitySystemComponentTestSuite

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 118 · function

```
AbilitySystemComponentTestSuite::~AbilitySystemComponentTestSuite()
```

AST · строки 118–131

```
123 Если (SourceActor)
125   Вызывает World->EditorDestroyActor(SourceActor, false)
127 Если (DestActor)
129   Вызывает World->EditorDestroyActor(DestActor, false)
```

<a id="sym-615465"></a>

## AbilitySystemComponentTestSuite::Test_ActivateAbilityFlow

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 135 · function

```
void AbilitySystemComponentTestSuite::Test_ActivateAbilityFlow()
```

AST · строки 135–173

```
138 Объявляет — FGameplayAbilitySpec TempAbilitySpec{ UGameplayAbility::StaticClass(), 1 };
139 Объявляет — FGameplayAbilitySpecHandle GivenAbilitySpecHandle = SourceComponent->GiveAbility(TempAbilitySpec);
140 Объявляет — FGameplayAbilitySpec* AbilitySpec = SourceComponent->FindAbilitySpecFromHandle(GivenAbilitySpecHandle);
142 Объявляет — TArray<FGameplayAbilitySpecHandle> GameplayAbilitySpecHandles;
143 Вызывает SourceComponent->GetAllAbilities(GameplayAbilitySpecHandles)
144 Объявляет — const bool bHasAbility = GameplayAbilitySpecHandles.Num() > 0;
145 Объявляет — const bool bHasCorrectAbility = bHasAbility && (GameplayAbilitySpecHandles[0] == GivenAbilitySpecHandle);
146 Вызывает Test->TestTrue(TEXT("GiveAbility"), bHasCorrectAbility)
148 Объявляет — const TArray<FGameplayAbilitySpec>& ActivatableAbilities = SourceComponent->GetActivatableAbilities();
149 Объявляет — const bool bHasActivatableAbility = ActivatableAbilities.Num() > 0;
150 Объявляет — const bool bBothArraysMatch = bHasAbility && bHasActivatableAbility && (GameplayAbilitySpecHandles[0] == ActivatableAbilities[0].Handle);
151 Вызывает Test->TestTrue(TEXT("GetAllAbilities() == GetActivatableAbilities().Handle"), bBothArraysMatch)
153 Если (!Test->HasAnyErrors())
155   Объявляет — TestAllAbilitySystemComponentCallbacks TestCallbacks{ SourceComponent, Test, AbilitySpec->Ability };
159   Объявляет — constexpr bool bAllowRemoteActivation = false;
160   Объявляет — const bool bLocalActivation = SourceComponent->TryActivateAbility(GivenAbilitySpecHandle, bAllowRemoteActivation);
161   Вызывает Test->TestTrue(TEXT("TryActivateAbility executes successfully (using FGameplayAbilitySpecHandle)"), bLocalActivation)
162   Вызывает Test->TestTrue(TEXT(" AbilitySpec.IsActive() after TryActivateAbility (using FGameplayAbilitySpecHandle)"), AbilitySpec->IsActive())
163   Вызывает Test->TestTrue(TEXT(" AbilityActivated after TryActivateAbility (using FGameplayAbilitySpecHandle)"), TestCallbacks.bReceivedAbilityActivated)
164   Вызывает Test->TestFalse(TEXT(" AbilityCommitted after TryActivateAbility (using FGameplayAbilitySpecHandle)"), TestCallbacks.bReceivedAbilityCommitted)
165   Вызывает Test->TestFalse(TEXT(" AbilityEnded (prematurely) after TryActivateAbility (using FGameplayAbilitySpecHandle)"), TestCallbacks.bReceiveAbilityEnded)
166   Вызывает Test->TestFalse(TEXT(" AbilityFailed after TryActivateAbility (with an Ability that should succeed)"), TestCallbacks.bReceiveAbilityFailed)
169   Вызывает SourceComponent->CancelAbilityHandle(GivenAbilitySpecHandle)
170   Вызывает Test->TestTrue(TEXT(" AbilityEnded (after CancelAbilityHandle)"), TestCallbacks.bReceiveAbilityEnded)
171   Вызывает Test->TestFalse(TEXT(" AbilitySpec.IsActive() (after CancelAbilityHandle)"), AbilitySpec->IsActive())
```

<a id="sym-615466"></a>

## AbilitySystemComponentTestSuite::Test_FailedAbilityFlow

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 175 · function

```
void AbilitySystemComponentTestSuite::Test_FailedAbilityFlow()
```

AST · строки 175–211

```
178 Объявляет — FGameplayAbilitySpec TempAbilitySpec{ UGameplayAbility::StaticClass(), 1 };
179 Объявляет — FGameplayAbilitySpecHandle GivenAbilitySpecHandle = SourceComponent->GiveAbility(TempAbilitySpec);
180 Объявляет — FGameplayAbilitySpec* AbilitySpec = SourceComponent->FindAbilitySpecFromHandle(GivenAbilitySpecHandle);
182 Объявляет — TArray<FGameplayAbilitySpecHandle> GameplayAbilitySpecHandles;
183 Вызывает SourceComponent->GetAllAbilities(GameplayAbilitySpecHandles)
184 Объявляет — const bool bHasAbility = GameplayAbilitySpecHandles.Num() > 0;
185 Объявляет — const bool bHasCorrectAbility = bHasAbility && (GameplayAbilitySpecHandles[0] == GivenAbilitySpecHandle);
186 Вызывает Test->TestTrue(TEXT("GiveAbility"), bHasCorrectAbility)
188 Объявляет — const TArray<FGameplayAbilitySpec>& ActivatableAbilities = SourceComponent->GetActivatableAbilities();
189 Объявляет — const bool bHasActivatableAbility = ActivatableAbilities.Num() > 0;
190 Объявляет — const bool bBothArraysMatch = bHasAbility && bHasActivatableAbility && (GameplayAbilitySpecHandles[0] == ActivatableAbilities[0].Handle);
191 Вызывает Test->TestTrue(TEXT("GetAllAbilities() == GetActivatableAbilities().Handle"), bBothArraysMatch)
193 Если (!Test->HasAnyErrors())
195   Объявляет — TestAllAbilitySystemComponentCallbacks TestCallbacks{ SourceComponent, Test, AbilitySpec->Ability };
199   Вызывает SourceComponent->SetUserAbilityActivationInhibited(true)
201   Объявляет — constexpr bool bAllowRemoteActivation = false;
202   Объявляет — const bool bLocalActivation = SourceComponent->TryActivateAbility(GivenAbilitySpecHandle, bAllowRemoteActivation);
204   Вызывает Test->TestFalse(TEXT("TryActivateAbility fails (using FGameplayAbilitySpecHandle)"), bLocalActivation)
205   Вызывает Test->TestFalse(TEXT(" AbilitySpec.IsActive() after TryActivateAbility (using FGameplayAbilitySpecHandle)"), AbilitySpec->IsActive())
206   Вызывает Test->TestFalse(TEXT(" AbilityActivated after TryActivateAbility (using FGameplayAbilitySpecHandle)"), TestCallbacks.bReceivedAbilityActivated)
207   Вызывает Test->TestFalse(TEXT(" AbilityCommitted after TryActivateAbility (using FGameplayAbilitySpecHandle)"), TestCallbacks.bReceivedAbilityCommitted)
208   Вызывает Test->TestFalse(TEXT(" AbilityEnded (prematurely) after TryActivateAbility (using FGameplayAbilitySpecHandle)"), TestCallbacks.bReceiveAbilityEnded)
209   Вызывает Test->TestTrue(TEXT(" AbilityFailed after TryActivateAbility (with an Ability that should fail)"), TestCallbacks.bReceiveAbilityFailed)
```

<a id="sym-615467"></a>

## AbilitySystemComponentTestSuite::TickWorld

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 215 · function

```
void AbilitySystemComponentTestSuite::TickWorld(float Time)
```

AST · строки 215–227

```
217 Объявляет — const float step = 0.1f;
218 Цикл с условием — while (Time > 0.f)
220   Вызывает World->Tick(ELevelTick::LEVELTICK_All, FMath::Min(Time, step))
221   Обновляет Time операцией -= с step
225   Операция — GFrameCounter++
```

<a id="sym-615468"></a>

## FAbilitySystemComponentTest::FAbilitySystemComponentTest

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 252 · function

```
FAbilitySystemComponentTest::FAbilitySystemComponentTest(const FString & InName)
```

AST · строки 252–264

```
253 Инициализирует — : FAutomationTestBase(InName, false)
255 Объявляет — auto AddTest = [&](const TestFunc& InTestFunction, const FString& InTestName) { TestFunctions.Add(InTestFunction); TestFunctionNames.Add(InTestName); };
262 Вызывает AddTest(&AbilitySystemComponentTestSuite::Test_ActivateAbilityFlow, TEXT("ActivateAbilityFlow"))
263 Вызывает AddTest(&AbilitySystemComponentTestSuite::Test_FailedAbilityFlow, TEXT("FailedAbilityFlow"))
```

<a id="sym-615469"></a>

## FAbilitySystemComponentTest::FAbilitySystemComponentTest::__anon264479e90502

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 256 · function

```
FAbilitySystemComponentTest::FAbilitySystemComponentTest::__anon264479e90502(const TestFunc& InTestFunction, const FString& InTestName)
```

Лямбда AST · строки 256–259

```
255 Захват лямбды — [&]
257 Вызывает TestFunctions.Add(InTestFunction)
258 Вызывает TestFunctionNames.Add(InTestName)
```

<a id="sym-615470"></a>

## FAbilitySystemComponentTest::GetTestFlags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 266 · function

```
EAutomationTestFlags FAbilitySystemComponentTest::GetTestFlags() const
```

AST · строки 266–266

```
266 Возвращает EAutomationTestFlags::EditorContext | EAutomationTestFlags::EngineFilter
```

<a id="sym-615471"></a>

## FAbilitySystemComponentTest::IsStressTest

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 267 · function

```
bool FAbilitySystemComponentTest::IsStressTest() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 267–267

```
267 Возвращает false
```

<a id="sym-615472"></a>

## FAbilitySystemComponentTest::GetRequiredDeviceNum

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 268 · function

```
uint32 FAbilitySystemComponentTest::GetRequiredDeviceNum() const
```

AST · строки 268–268

```
268 Возвращает 1
```

<a id="sym-615473"></a>

## FAbilitySystemComponentTest::GetBeautifiedTestName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 271 · function

```
FString FAbilitySystemComponentTest::GetBeautifiedTestName() const
```

AST · строки 271–271

```
271 Возвращает "System.AbilitySystem.AbilitySystemComponent"
```

<a id="sym-615474"></a>

## FAbilitySystemComponentTest::GetTests

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 272 · function

```
void FAbilitySystemComponentTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 272–279

```
274 Перебор — for (const FString& TestFuncName : TestFunctionNames)
276   Вызывает OutBeautifiedNames.Add(TestFuncName)
277   Вызывает OutTestCommands.Add(TestFuncName)
```

<a id="sym-615475"></a>

## FAbilitySystemComponentTest::RunTest

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/AbilitySystemComponentTests.cpp, строка 281 · function

```
bool FAbilitySystemComponentTest::RunTest(const FString & Parameters)
```

AST · строки 281–324

```
284 Объявляет — TestFunc TestFunction = nullptr;
285 Цикл — for (int32 i = 0; i < TestFunctionNames.Num(); ++i)
287   Если (TestFunctionNames[i] == Parameters)
289     Записывает в TestFunction значение TestFunctions[i]
290     Выходит из ближайшего цикла или switch — break;
293 Если (TestFunction == nullptr)
295   Возвращает false
299 Объявляет — UDataTable *DataTable = IGameplayAbilitiesModule::Get().GetAbilitySystemGlobals()->GetGlobalAttributeMetaDataTable();
301 Объявляет — UWorld *World = UWorld::CreateWorld(EWorldType::Game, false);
302 Объявляет — FWorldContext &WorldContext = GEngine->CreateNewWorldContext(EWorldType::Game);
303 Вызывает WorldContext.SetCurrentWorld(World)
305 Объявляет — FURL URL;
307 Вызывает World->InitializeActorsForPlay(URL)
308 Вызывает World->BeginPlay()
311 Объявляет — uint64 InitialFrameCounter = GFrameCounter;
313 Объявляет — AbilitySystemComponentTestSuite Tester(World, this);
314 Вызывает (Tester.*TestFunction)()
316 Записывает в GFrameCounter значение InitialFrameCounter
318 Вызывает World->EndPlay(EEndPlayReason::Quit)
319 Вызывает GEngine->DestroyWorldContext(World)
320 Вызывает World->DestroyWorld(false)
322 Вызывает IGameplayAbilitiesModule::Get().GetAbilitySystemGlobals()->AutomationTestOnly_SetGlobalAttributeDataTable(DataTable)
323 Возвращает true
```

<a id="sym-615476"></a>

## UE::GameplayTags::UE_DECLARE_GAMEPLAY_TAG_EXTERN

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayCueTests.h, строка 12 · prototype

```
UE::GameplayTags::UE_DECLARE_GAMEPLAY_TAG_EXTERN(GameplayCue_Test)
```

[Одноимённые определения макроса](macros.md#macro-1922)

<a id="sym-615477"></a>

## UGameplayCueNotify_UnitTest::PostInitProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayCueTests.h, строка 22 · function

```
void UGameplayCueNotify_UnitTest::PostInitProperties()
```

AST · строки 22–26

```
24 Вызывает Super::PostInitProperties()
25 Записывает в GameplayCueTag значение UE::GameplayTags::GameplayCue_Test
```

<a id="sym-615478"></a>

## UGameplayCueNotify_UnitTest::OnExecute_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayCueTests.h, строка 29 · function

```
bool UGameplayCueNotify_UnitTest::OnExecute_Implementation(AActor * MyTarget,const FGameplayCueParameters & Parameters) const
```

AST · строки 29–29

```
29 Операция — ++NumOnExecuteCalls
29 Возвращает true
```

<a id="sym-615479"></a>

## UGameplayCueNotify_UnitTest::OnActive_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayCueTests.h, строка 32 · function

```
bool UGameplayCueNotify_UnitTest::OnActive_Implementation(AActor * MyTarget,const FGameplayCueParameters & Parameters) const
```

AST · строки 32–32

```
32 Операция — ++NumOnActiveCalls
32 Возвращает true
```

<a id="sym-615480"></a>

## UGameplayCueNotify_UnitTest::WhileActive_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayCueTests.h, строка 35 · function

```
bool UGameplayCueNotify_UnitTest::WhileActive_Implementation(AActor * MyTarget,const FGameplayCueParameters & Parameters) const
```

AST · строки 35–35

```
35 Операция — ++NumWhileActiveCalls
35 Возвращает true
```

<a id="sym-615481"></a>

## UGameplayCueNotify_UnitTest::OnRemove_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayCueTests.h, строка 38 · function

```
bool UGameplayCueNotify_UnitTest::OnRemove_Implementation(AActor * MyTarget,const FGameplayCueParameters & Parameters) const
```

AST · строки 38–38

```
38 Операция — ++NumOnRemoveCalls
38 Возвращает true
```

<a id="sym-615482"></a>

## UGameplayCueNotify_UnitTest::ResetCallCounts

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayCueTests.h, строка 47 · function

```
void UGameplayCueNotify_UnitTest::ResetCallCounts()
```

AST · строки 47–50

```
49 Записывает в NumOnExecuteCalls значение NumOnActiveCalls = NumWhileActiveCalls = NumOnRemoveCalls = 0
```

<a id="sym-615483"></a>

## CreateGameplayDataTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 37 · function

```
UDataTable * CreateGameplayDataTable()
```

AST · строки 37–75

```
39 Объявляет — FString CSV(TEXT("---,Tag,DevComment"));
40 Вызывает CSV.Append(TEXT("\r\n0,Damage,"))
41 Вызывает CSV.Append(TEXT("\r\n1,Damage.Basic,"))
42 Вызывает CSV.Append(TEXT("\r\n2,Damage.Type1,"))
43 Вызывает CSV.Append(TEXT("\r\n3,Damage.Type2,"))
44 Вызывает CSV.Append(TEXT("\r\n4,Damage.Reduce,"))
45 Вызывает CSV.Append(TEXT("\r\n5,Damage.Buffable,"))
46 Вызывает CSV.Append(TEXT("\r\n6,Damage.Buff,"))
47 Вызывает CSV.Append(TEXT("\r\n7,Damage.Physical,"))
48 Вызывает CSV.Append(TEXT("\r\n8,Damage.Fire,"))
49 Вызывает CSV.Append(TEXT("\r\n9,Damage.Buffed.FireBuff,"))
50 Вызывает CSV.Append(TEXT("\r\n10,Damage.Mitigated.Armor,"))
51 Вызывает CSV.Append(TEXT("\r\n11,Lifesteal,"))
52 Вызывает CSV.Append(TEXT("\r\n12,Shield,"))
53 Вызывает CSV.Append(TEXT("\r\n13,Buff,"))
54 Вызывает CSV.Append(TEXT("\r\n14,Immune,"))
55 Вызывает CSV.Append(TEXT("\r\n15,FireDamage,"))
56 Вызывает CSV.Append(TEXT("\r\n16,ShieldAbsorb,"))
57 Вызывает CSV.Append(TEXT("\r\n17,Stackable,"))
58 Вызывает CSV.Append(TEXT("\r\n18,Stack,"))
59 Вызывает CSV.Append(TEXT("\r\n19,Stack.CappedNumber,"))
60 Вызывает CSV.Append(TEXT("\r\n20,Stack.DiminishingReturns,"))
61 Вызывает CSV.Append(TEXT("\r\n21,Protect.Damage,"))
62 Вызывает CSV.Append(TEXT("\r\n22,SpellDmg.Buff,"))
63 Вызывает CSV.Append(TEXT("\r\n23,GameplayCue.Burning,"))
65 Объявляет — UDataTable* DataTable = NewObject<UDataTable>(GetTransientPackage(), FName(TEXT("TempDataTable")));
66 Записывает в DataTable->RowStruct значение FGameplayTagTableRow::StaticStruct()
67 Вызывает DataTable->CreateTableFromCSVString(CSV)
69 Объявляет — const FGameplayTagTableRow* Row = (const FGameplayTagTableRow*)DataTable->GetRowMap()["0"];
70 Если (Row)
72   Вызывает check(Row->Tag == TEXT("Damage"))
74 Возвращает DataTable
```

<a id="sym-615484"></a>

## GameplayEffectsTestSuite::GameplayEffectsTestSuite

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 83 · function

```
GameplayEffectsTestSuite::GameplayEffectsTestSuite(UWorld * WorldIn,FAutomationTestBase * TestIn)
```

AST · строки 83–107

```
84 Инициализирует — : World(WorldIn) , Test(TestIn)
89 Объявляет — const float StartingHealth = 100.f;
90 Объявляет — const float StartingMana = 200.f;
93 Записывает в SourceActor значение World->SpawnActor<AAbilitySystemTestPawn>()
94 Записывает в SourceComponent значение SourceActor->GetAbilitySystemComponent()
95 Записывает в SourceComponent->GetSet<UAbilitySystemTestAttributeSet>()->Health значение StartingHealth
96 Записывает в SourceComponent->GetSet<UAbilitySystemTestAttributeSet>()->MaxHealth значение StartingHealth
97 Записывает в SourceComponent->GetSet<UAbilitySystemTestAttributeSet>()->Mana значение FGameplayAttributeData(StartingMana)
98 Записывает в SourceComponent->GetSet<UAbilitySystemTestAttributeSet>()->MaxMana значение StartingMana
101 Записывает в DestActor значение World->SpawnActor<AAbilitySystemTestPawn>()
102 Записывает в DestComponent значение DestActor->GetAbilitySystemComponent()
103 Записывает в DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Health значение StartingHealth
104 Записывает в DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->MaxHealth значение StartingHealth
105 Записывает в DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Mana значение FGameplayAttributeData(StartingMana)
106 Записывает в DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->MaxMana значение StartingMana
```

<a id="sym-615485"></a>

## GameplayEffectsTestSuite::~GameplayEffectsTestSuite

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 109 · function

```
GameplayEffectsTestSuite::~GameplayEffectsTestSuite()
```

AST · строки 109–122

```
114 Если (SourceActor)
116   Вызывает World->EditorDestroyActor(SourceActor, false)
118 Если (DestActor)
120   Вызывает World->EditorDestroyActor(DestActor, false)
```

<a id="sym-615486"></a>

## GameplayEffectsTestSuite::Test_InstantDamage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 126 · function

```
void GameplayEffectsTestSuite::Test_InstantDamage()
```

AST · строки 126–143

```
128 Объявляет — const float DamageValue = 5.f;
129 Объявляет — const float StartingHealth = DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Health;
134 Вызывает CONSTRUCT_CLASS(UGameplayEffect, BaseDmgEffect)
135 Вызывает AddModifier(BaseDmgEffect, GET_FIELD_CHECKED(UAbilitySystemTestAttributeSet, Health), EGameplayModOp::Additive, FScalableFloat(-DamageValue))
136 Записывает в BaseDmgEffect->DurationPolicy значение EGameplayEffectDurationType::Instant
138 Вызывает SourceComponent->ApplyGameplayEffectToTarget(BaseDmgEffect, DestComponent, 1.f)
142 Вызывает Test->TestEqual(TEXT("Health Reduced"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Health, StartingHealth - DamageValue)
```

<a id="sym-615487"></a>

## GameplayEffectsTestSuite::Test_InstantDamageRemap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 145 · function

```
void GameplayEffectsTestSuite::Test_InstantDamageRemap()
```

AST · строки 145–164

```
147 Объявляет — const float DamageValue = 5.f;
148 Объявляет — const float StartingHealth = DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Health;
152 Вызывает CONSTRUCT_CLASS(UGameplayEffect, BaseDmgEffect)
153 Вызывает AddModifier(BaseDmgEffect, GET_FIELD_CHECKED(UAbilitySystemTestAttributeSet, Damage), EGameplayModOp::Additive, FScalableFloat(DamageValue))
154 Записывает в BaseDmgEffect->DurationPolicy значение EGameplayEffectDurationType::Instant
156 Вызывает SourceComponent->ApplyGameplayEffectToTarget(BaseDmgEffect, DestComponent, 1.f)
160 Вызывает Test->TestEqual(TEXT("Health Reduced"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Health, StartingHealth - DamageValue)
163 Вызывает Test->TestEqual(TEXT("Damage Applied"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Damage, 0.f)
```

<a id="sym-615488"></a>

## GameplayEffectsTestSuite::Test_ManaBuff

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 166 · function

```
void GameplayEffectsTestSuite::Test_ManaBuff()
```

AST · строки 166–192

```
168 Объявляет — const float BuffValue = 30.f;
169 Объявляет — const float StartingMana = DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Mana.GetCurrentValue();
171 Объявляет — FActiveGameplayEffectHandle BuffHandle;
175 Вызывает CONSTRUCT_CLASS(UGameplayEffect, DamageBuffEffect)
176 Вызывает AddModifier(DamageBuffEffect, GET_FIELD_CHECKED(UAbilitySystemTestAttributeSet, Mana), EGameplayModOp::Additive, FScalableFloat(BuffValue))
177 Записывает в DamageBuffEffect->DurationPolicy значение EGameplayEffectDurationType::Infinite
179 Записывает в BuffHandle значение SourceComponent->ApplyGameplayEffectToTarget(DamageBuffEffect, DestComponent, 1.f)
183 Вызывает Test->TestEqual(TEXT("Mana Buffed"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Mana.GetCurrentValue(), StartingMana + BuffValue)
187 Вызывает DestComponent->RemoveActiveGameplayEffect(BuffHandle)
191 Вызывает Test->TestEqual(TEXT("Mana Restored"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Mana.GetCurrentValue(), StartingMana)
```

<a id="sym-615489"></a>

## GameplayEffectsTestSuite::Test_AttributeAggregators

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 194 · function

```
void GameplayEffectsTestSuite::Test_AttributeAggregators()
```

AST · строки 194–279

```
196 Объявляет — constexpr float BuffValue = 2.0f;
197 Объявляет — const float ManaBaseValue = DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Mana.GetBaseValue();
200 Объявляет — auto ApplyGameplayModOp = [this, BuffValue](EGameplayModOp::Type GameplayModOp, UGameplayEffect* InEffect) { AddModifier(InEffect, GET_FIELD_CHECKED(UAbilitySystemTestAttributeSet, Mana), GameplayModOp, FScalableFloat(BuffValue)); InEffect->DurationPolicy = EGameplayEffectDurationType::Infinite; return SourceComponent->ApplyGameplayEffectToTarget(InEffect, DestComponent, 1.f); };
209 Объявляет — auto TestGameplayModOp = [this, &ApplyGameplayModOp, BuffValue](EGameplayModOp::Type GameplayModOp, UGameplayEffect* InEffect) { const float PrevValue = DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Mana.GetCurrentValue(); const float ExpectedValue = FAggregator::StaticExecModOnBaseValue(PrevValue, GameplayModOp, BuffValue); FActiveGameplayEffectHandle AGEHandle = ApplyGameplayModOp(GameplayModOp, InEffect); const float CurrentValue = DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Mana.GetCurrentValue(); Test->TestEqual(FString::Printf(TEXT("Attribute GameplayModOp %s"), *UEnum::GetValueAsString(GameplayModOp)), CurrentValue, ExpectedValue); return AGEHandle; };
222 Вызывает CONSTRUCT_CLASS(UGameplayEffect, AdditiveEffect)
223 Объявляет — FActiveGameplayEffectHandle AdditiveHandle = TestGameplayModOp(EGameplayModOp::Additive, AdditiveEffect);
224 Вызывает CONSTRUCT_CLASS(UGameplayEffect, MultiplyEffect)
225 Объявляет — FActiveGameplayEffectHandle MultiplicativeHandle = TestGameplayModOp(EGameplayModOp::Multiplicitive, MultiplyEffect);
226 Вызывает CONSTRUCT_CLASS(UGameplayEffect, DivisionEffect)
227 Объявляет — FActiveGameplayEffectHandle DivisionHandle = TestGameplayModOp(EGameplayModOp::Division, DivisionEffect);
228 Вызывает CONSTRUCT_CLASS(UGameplayEffect, CompoundEffect)
229 Объявляет — FActiveGameplayEffectHandle CompoundHandle = TestGameplayModOp(EGameplayModOp::MultiplyCompound, CompoundEffect);
230 Вызывает CONSTRUCT_CLASS(UGameplayEffect, FinalEffect)
231 Объявляет — FActiveGameplayEffectHandle FinalAddHandle = TestGameplayModOp(EGameplayModOp::AddFinal, FinalEffect);
235 Вызывает CONSTRUCT_CLASS(UGameplayEffect, OverrideEffect)
236 Объявляет — FActiveGameplayEffectHandle OverrideHandle = TestGameplayModOp(EGameplayModOp::Override, OverrideEffect);
237 Вызывает DestComponent->RemoveActiveGameplayEffect(OverrideHandle)
240 Вызывает Test->TestEqual(TEXT("Mana BaseValue is Unchanged"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Mana.GetBaseValue(), ManaBaseValue)
244 Вызывает CONSTRUCT_CLASS(UGameplayEffect, Add2Effect)
245 Объявляет — FActiveGameplayEffectHandle BaseAdd2 = ApplyGameplayModOp(EGameplayModOp::Additive, Add2Effect);
246 Вызывает CONSTRUCT_CLASS(UGameplayEffect, Multiply2Effect)
247 Объявляет — FActiveGameplayEffectHandle BaseMultiply2 = ApplyGameplayModOp(EGameplayModOp::Multiplicitive, Multiply2Effect);
248 Вызывает CONSTRUCT_CLASS(UGameplayEffect, Compound2Effect)
249 Объявляет — FActiveGameplayEffectHandle Compound2 = ApplyGameplayModOp(EGameplayModOp::MultiplyCompound, Compound2Effect);
250 Вызывает CONSTRUCT_CLASS(UGameplayEffect, Final2Effect)
251 Объявляет — FActiveGameplayEffectHandle FinalAdd2 = ApplyGameplayModOp(EGameplayModOp::AddFinal, Final2Effect);
256 Объявляет — constexpr float X = BuffValue;
257 Объявляет — const float ExpectedResult = ((ManaBaseValue + X + X) * (1.0f + (X - 1.0f) + (X - 1.0f)) / (1.0f + (X - 1.0f)) * (X * X)) + X + X;
258 Объявляет — const float CurrentValue = DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Mana.GetCurrentValue();
259 Вызывает Test->TestEqual(TEXT("Aggregation Equation Works as Expected"), CurrentValue, ExpectedResult)
262 Вызывает DestComponent->RemoveActiveGameplayEffect(FinalAdd2)
263 Вызывает DestComponent->RemoveActiveGameplayEffect(Compound2)
264 Вызывает DestComponent->RemoveActiveGameplayEffect(BaseMultiply2)
265 Вызывает DestComponent->RemoveActiveGameplayEffect(BaseAdd2)
270 Вызывает DestComponent->RemoveActiveGameplayEffect(FinalAddHandle)
271 Вызывает DestComponent->RemoveActiveGameplayEffect(CompoundHandle)
272 Вызывает DestComponent->RemoveActiveGameplayEffect(DivisionHandle)
273 Вызывает DestComponent->RemoveActiveGameplayEffect(MultiplicativeHandle)
274 Вызывает DestComponent->RemoveActiveGameplayEffect(AdditiveHandle)
278 Вызывает Test->TestEqual(TEXT("Mana Restored to BaseValue"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Mana.GetCurrentValue(), ManaBaseValue)
```

<a id="sym-615490"></a>

## GameplayEffectsTestSuite::Test_AttributeAggregators::__anon483215800102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 201 · function

```
GameplayEffectsTestSuite::Test_AttributeAggregators::__anon483215800102(EGameplayModOp::Type GameplayModOp, UGameplayEffect* InEffect)
```

Лямбда AST · строки 201–206

```
200 Захват лямбды — [this, BuffValue]
202 Вызывает AddModifier(InEffect, GET_FIELD_CHECKED(UAbilitySystemTestAttributeSet, Mana), GameplayModOp, FScalableFloat(BuffValue))
203 Записывает в InEffect->DurationPolicy значение EGameplayEffectDurationType::Infinite
205 Возвращает SourceComponent->ApplyGameplayEffectToTarget(InEffect, DestComponent, 1.f)
```

<a id="sym-615491"></a>

## GameplayEffectsTestSuite::Test_AttributeAggregators::__anon483215800202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 210 · function

```
GameplayEffectsTestSuite::Test_AttributeAggregators::__anon483215800202(EGameplayModOp::Type GameplayModOp, UGameplayEffect* InEffect)
```

Лямбда AST · строки 210–219

```
209 Захват лямбды — [this, &ApplyGameplayModOp, BuffValue]
211 Объявляет — const float PrevValue = DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Mana.GetCurrentValue();
212 Объявляет — const float ExpectedValue = FAggregator::StaticExecModOnBaseValue(PrevValue, GameplayModOp, BuffValue);
214 Объявляет — FActiveGameplayEffectHandle AGEHandle = ApplyGameplayModOp(GameplayModOp, InEffect);
215 Объявляет — const float CurrentValue = DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Mana.GetCurrentValue();
216 Вызывает Test->TestEqual(FString::Printf(TEXT("Attribute GameplayModOp %s"), *UEnum::GetValueAsString(GameplayModOp)), CurrentValue, ExpectedValue)
218 Возвращает AGEHandle
```

<a id="sym-615492"></a>

## GameplayEffectsTestSuite::Test_PeriodicDamage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 281 · function

```
void GameplayEffectsTestSuite::Test_PeriodicDamage()
```

AST · строки 281–328

```
283 Объявляет — const int32 NumPeriods = 10;
284 Объявляет — const float PeriodSecs = 1.0f;
285 Объявляет — const float DamagePerPeriod = 5.f;
286 Объявляет — const float StartingHealth = DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Health;
290 Вызывает CONSTRUCT_CLASS(UGameplayEffect, BaseDmgEffect)
291 Вызывает AddModifier(BaseDmgEffect, GET_FIELD_CHECKED(UAbilitySystemTestAttributeSet, Health), EGameplayModOp::Additive, FScalableFloat(-DamagePerPeriod))
292 Записывает в BaseDmgEffect->DurationPolicy значение EGameplayEffectDurationType::HasDuration
293 Записывает в BaseDmgEffect->DurationMagnitude значение FGameplayEffectModifierMagnitude(FScalableFloat(NumPeriods * PeriodSecs))
294 Записывает в BaseDmgEffect->Period.Value значение PeriodSecs
296 Вызывает SourceComponent->ApplyGameplayEffectToTarget(BaseDmgEffect, DestComponent, 1.f)
299 Объявляет — int32 NumApplications = 0;
302 Вызывает TickWorld(SMALL_NUMBER)
303 Операция — ++NumApplications
305 Вызывает Test->TestEqual(TEXT("Health Reduced"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Health, StartingHealth - (DamagePerPeriod * NumApplications))
308 Вызывает TickWorld(PeriodSecs * .1f)
310 Цикл — for (int32 i = 0; i < NumPeriods; ++i)
313   Вызывает TickWorld(PeriodSecs)
315   Операция — ++NumApplications
318   Вызывает Test->TestEqual(TEXT("Health Reduced"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Health, StartingHealth - (DamagePerPeriod * NumApplications))
322 Вызывает TickWorld(PeriodSecs)
325 Вызывает Test->TestEqual(TEXT("Health Reduced"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->Health, StartingHealth - (DamagePerPeriod * NumApplications))
```

<a id="sym-615493"></a>

## GameplayEffectsTestSuite::Test_StackLimit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 330 · function

```
void GameplayEffectsTestSuite::Test_StackLimit()
```

AST · строки 330–355

```
332 Объявляет — const float Duration = 10.0f;
333 Объявляет — const float HalfDuration = Duration / 2.f;
334 Объявляет — const float ChangePerGE = 5.f;
335 Объявляет — const uint32 StackLimit = 2;
336 Объявляет — const float StartingAttributeValue = DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->StackingAttribute1;
339 Вызывает CONSTRUCT_CLASS(UGameplayEffect, StackingEffect)
340 Вызывает AddModifier(StackingEffect, GET_FIELD_CHECKED(UAbilitySystemTestAttributeSet, StackingAttribute1), EGameplayModOp::Additive, FScalableFloat(ChangePerGE))
341 Записывает в StackingEffect->DurationPolicy значение EGameplayEffectDurationType::HasDuration
342 Записывает в StackingEffect->DurationMagnitude значение FGameplayEffectModifierMagnitude(FScalableFloat(Duration))
343 Записывает в StackingEffect->StackLimitCount значение StackLimit
344 Вызывает StackingEffect->SetStackingType(EGameplayEffectStackingType::AggregateByTarget)
345 Записывает в StackingEffect->StackDurationRefreshPolicy значение EGameplayEffectStackingDurationPolicy::NeverRefresh
346 Записывает в StackingEffect->StackExpirationPolicy значение EGameplayEffectStackingExpirationPolicy::ClearEntireStack
349 Цикл — for (uint32 Idx = 0; Idx <= StackLimit; ++Idx)
351   Вызывает SourceComponent->ApplyGameplayEffectToTarget(StackingEffect, DestComponent, 1.f)
354 Вызывает Test->TestEqual(TEXT("Stacking GEs"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->StackingAttribute1, StartingAttributeValue + (StackLimit * ChangePerGE))
```

<a id="sym-615494"></a>

## GameplayEffectsTestSuite::Test_SetByCallerStackingDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 357 · function

```
void GameplayEffectsTestSuite::Test_SetByCallerStackingDuration()
```

AST · строки 357–415

```
359 Объявляет — const float Duration = 10.0f;
360 Объявляет — const float HalfDuration = Duration / 2.f;
361 Объявляет — const float ChangePerGE = 5.f;
362 Объявляет — const uint32 StackLimit = 2;
363 Объявляет — const float StartingAttributeValue = DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->StackingAttribute1;
365 Объявляет — const FName DurationName(TEXT("Duration"));
366 Объявляет — FSetByCallerFloat SetByCallerDuration;
367 Записывает в SetByCallerDuration.DataName значение DurationName
370 Вызывает CONSTRUCT_CLASS(UGameplayEffect, StackingEffect)
371 Вызывает AddModifier(StackingEffect, GET_FIELD_CHECKED(UAbilitySystemTestAttributeSet, StackingAttribute1), EGameplayModOp::Additive, FScalableFloat(ChangePerGE))
372 Записывает в StackingEffect->DurationPolicy значение EGameplayEffectDurationType::HasDuration
373 Записывает в StackingEffect->DurationMagnitude значение FGameplayEffectModifierMagnitude(SetByCallerDuration)
374 Записывает в StackingEffect->StackLimitCount значение StackLimit
375 Вызывает StackingEffect->SetStackingType(EGameplayEffectStackingType::AggregateByTarget)
376 Записывает в StackingEffect->StackDurationRefreshPolicy значение EGameplayEffectStackingDurationPolicy::NeverRefresh
377 Записывает в StackingEffect->StackExpirationPolicy значение EGameplayEffectStackingExpirationPolicy::RemoveSingleStackAndRefreshDuration
381 Объявляет — FGameplayEffectSpec Spec(StackingEffect, FGameplayEffectContextHandle(), 1.f);
382 Вызывает Spec.SetSetByCallerMagnitude(DurationName, Duration)
383 Вызывает SourceComponent->ApplyGameplayEffectSpecToTarget(Spec, DestComponent, FPredictionKey())
387 Вызывает TickWorld(HalfDuration)
389 Вызывает Test->TestEqual(TEXT("Stacking GEs"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->StackingAttribute1, StartingAttributeValue + ChangePerGE)
393 Объявляет — FGameplayEffectSpec Spec(StackingEffect, FGameplayEffectContextHandle(), 1.f);
394 Вызывает Spec.SetSetByCallerMagnitude(DurationName, Duration)
395 Вызывает SourceComponent->ApplyGameplayEffectSpecToTarget(Spec, DestComponent, FPredictionKey())
398 Вызывает Test->TestEqual(TEXT("Stacking GEs"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->StackingAttribute1, StartingAttributeValue + (2 * ChangePerGE))
401 Вызывает TickWorld(HalfDuration + 0.1f)
404 Вызывает Test->TestEqual(TEXT("Stacking GEs"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->StackingAttribute1, StartingAttributeValue + ChangePerGE)
407 Вызывает TickWorld(Duration - 0.2f)
409 Вызывает Test->TestEqual(TEXT("Stacking GEs"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->StackingAttribute1, StartingAttributeValue + ChangePerGE)
412 Вызывает TickWorld(0.2f)
414 Вызывает Test->TestEqual(TEXT("Stacking GEs"), DestComponent->GetSet<UAbilitySystemTestAttributeSet>()->StackingAttribute1, StartingAttributeValue)
```

<a id="sym-615495"></a>

## GameplayEffectsTestSuite::Test_GameplayCues_DirectAPI

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 417 · function

```
void GameplayEffectsTestSuite::Test_GameplayCues_DirectAPI()
```

AST · строки 417–535

```
420 Объявляет — FGameplayEffectCue GameplayEffectCue{ UE::GameplayTags::GameplayCue_Test, 0.0f, 0.0f };
421 Вызывает CONSTRUCT_CLASS(UGameplayEffect, TestGameplayCuesGE)
422 Вызывает TestGameplayCuesGE->GameplayCues.Emplace(GameplayEffectCue)
423 Записывает в TestGameplayCuesGE->DurationPolicy значение EGameplayEffectDurationType::Infinite
424 Вызывает TestGameplayCuesGE->SetStackingType(EGameplayEffectStackingType::AggregateByTarget)
425 Записывает в TestGameplayCuesGE->StackLimitCount значение 5
427 Объявляет — UGameplayCueNotify_UnitTest* GCNotify_Test_CDO = GetMutableDefault<UGameplayCueNotify_UnitTest>();
428 Объявляет — const FGameplayEffectSpec GESpecInfinite{ TestGameplayCuesGE, FGameplayEffectContextHandle{ new FGameplayEffectContext{SourceActor, SourceActor} }, 1.f };
431 Объявляет — FGameplayCueParameters GameplayCueParameters;
433 Вызывает UAbilitySystemGlobals::Get().InitGameplayCueParameters_GESpec(GameplayCueParameters, GESpecInfinite)
434 Записывает в GameplayCueParameters.EffectCauser значение SourceActor
435 Записывает в GameplayCueParameters.Instigator значение SourceActor
438 Вызывает Test->AddInfo(TEXT(" Testing Duration GameplayCues via UAbilitySystemComponent::AddGameplayCue"))
440 Вызывает GCNotify_Test_CDO->ResetCallCounts()
444 Вызывает DestComponent->AddGameplayCue(UE::GameplayTags::GameplayCue_Test, GameplayCueParameters)
446 Вызывает Test->TestTrue(TEXT("  IsGameplayCueActive"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test))
447 Вызывает Test->TestEqual(TEXT("  OnActive Calls"), GCNotify_Test_CDO->NumOnActiveCalls, DestComponent->bSuppressGameplayCues ? 0 : 1)
448 Вызывает Test->TestEqual(TEXT("  WhileActive Calls"), GCNotify_Test_CDO->NumWhileActiveCalls, DestComponent->bSuppressGameplayCues ? 0 : 1)
449 Вызывает Test->TestEqual(TEXT("  OnExecute Calls"), GCNotify_Test_CDO->NumOnExecuteCalls, 0)
450 Вызывает Test->TestEqual(TEXT("  OnRemove Calls"), GCNotify_Test_CDO->NumOnRemoveCalls, 0)
451 Вызывает Test->TestEqual(TEXT("  OwnerTagCount"), DestComponent->GetTagCount(UE::GameplayTags::GameplayCue_Test), 1)
454 Вызывает Test->AddInfo(TEXT(" Testing Duration GameplayCues via UAbilitySystemComponent::RemoveGameplayCue"))
456 Вызывает GCNotify_Test_CDO->ResetCallCounts()
459 Вызывает DestComponent->RemoveGameplayCue(UE::GameplayTags::GameplayCue_Test)
461 Вызывает Test->TestFalse(TEXT("  IsGameplayCueActive"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test))
462 Вызывает Test->TestEqual(TEXT("  OnActive Calls"), GCNotify_Test_CDO->NumOnActiveCalls, 0)
463 Вызывает Test->TestEqual(TEXT("  WhileActive Calls"), GCNotify_Test_CDO->NumWhileActiveCalls, 0)
464 Вызывает Test->TestEqual(TEXT("  OnExecute Calls"), GCNotify_Test_CDO->NumOnExecuteCalls, 0)
465 Вызывает Test->TestEqual(TEXT("  OnRemove Calls"), GCNotify_Test_CDO->NumOnRemoveCalls, DestComponent->bSuppressGameplayCues ? 0 : 1)
466 Вызывает Test->TestEqual(TEXT("  OwnerTagCount"), DestComponent->GetTagCount(UE::GameplayTags::GameplayCue_Test), 0)
469 Вызывает Test->AddInfo(TEXT(" Testing Duration GameplayCues via UAbilitySystemComponent::AddGameplayCue_MinimalReplication"))
471 Вызывает GCNotify_Test_CDO->ResetCallCounts()
474 Вызывает DestComponent->AddGameplayCue_MinimalReplication(UE::GameplayTags::GameplayCue_Test, GESpecInfinite.GetEffectContext())
476 Вызывает Test->TestTrue(TEXT("  IsGameplayCueActive"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test))
477 Вызывает Test->TestEqual(TEXT("  OnActive Calls"), GCNotify_Test_CDO->NumOnActiveCalls, DestComponent->bSuppressGameplayCues ? 0 : 1)
478 Вызывает Test->TestEqual(TEXT("  WhileActive Calls"), GCNotify_Test_CDO->NumWhileActiveCalls, DestComponent->bSuppressGameplayCues ? 0 : 1)
479 Вызывает Test->TestEqual(TEXT("  OnExecute Calls"), GCNotify_Test_CDO->NumOnExecuteCalls, 0)
480 Вызывает Test->TestEqual(TEXT("  OnRemove Calls"), GCNotify_Test_CDO->NumOnRemoveCalls, 0)
481 Вызывает Test->TestEqual(TEXT("  OwnerTagCount"), DestComponent->GetTagCount(UE::GameplayTags::GameplayCue_Test), 1)
484 Вызывает Test->AddInfo(TEXT(" Testing Duration GameplayCues via UAbilitySystemComponent::RemoveGameplayCue_MinimalReplication"))
486 Вызывает GCNotify_Test_CDO->ResetCallCounts()
489 Вызывает DestComponent->RemoveGameplayCue_MinimalReplication(UE::GameplayTags::GameplayCue_Test)
491 Вызывает Test->TestFalse(TEXT("  IsGameplayCueActive"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test))
492 Вызывает Test->TestEqual(TEXT("  OnActive Calls"), GCNotify_Test_CDO->NumOnActiveCalls, 0)
493 Вызывает Test->TestEqual(TEXT("  WhileActive Calls"), GCNotify_Test_CDO->NumWhileActiveCalls, 0)
494 Вызывает Test->TestEqual(TEXT("  OnExecute Calls"), GCNotify_Test_CDO->NumOnExecuteCalls, 0)
495 Вызывает Test->TestEqual(TEXT("  OnRemove Calls"), GCNotify_Test_CDO->NumOnRemoveCalls, DestComponent->bSuppressGameplayCues ? 0 : 1)
496 Вызывает Test->TestEqual(TEXT("  OwnerTagCount"), DestComponent->GetTagCount(UE::GameplayTags::GameplayCue_Test), 0)
499 Вызывает Test->AddInfo(TEXT(" Testing UAbilitySystemComponent::InvokeGameplayCueEvent"))
501 Вызывает GCNotify_Test_CDO->ResetCallCounts()
503 Вызывает Test->TestFalse(TEXT("  IsGameplayCueActive"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test))
505 Вызывает DestComponent->InvokeGameplayCueEvent(GESpecInfinite, EGameplayCueEvent::OnActive)
506 Вызывает DestComponent->InvokeGameplayCueEvent(GESpecInfinite, EGameplayCueEvent::WhileActive)
507 Вызывает DestComponent->InvokeGameplayCueEvent(GESpecInfinite, EGameplayCueEvent::Executed)
508 Вызывает DestComponent->InvokeGameplayCueEvent(GESpecInfinite, EGameplayCueEvent::Removed)
511 Вызывает DestComponent->InvokeGameplayCueEvent(GESpecInfinite, EGameplayCueEvent::WhileActive)
513 Вызывает Test->TestFalse(TEXT("  IsGameplayCueActive"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test))
514 Вызывает Test->TestEqual(TEXT("  OnActive Calls"), GCNotify_Test_CDO->NumOnActiveCalls, DestComponent->bSuppressGameplayCues ? 0 : 1)
515 Вызывает Test->TestEqual(TEXT("  WhileActive Calls"), GCNotify_Test_CDO->NumWhileActiveCalls, DestComponent->bSuppressGameplayCues ? 0 : 2)
516 Вызывает Test->TestEqual(TEXT("  OnExecute Calls"), GCNotify_Test_CDO->NumOnExecuteCalls, DestComponent->bSuppressGameplayCues ? 0 : 1)
517 Вызывает Test->TestEqual(TEXT("  OnRemove Calls"), GCNotify_Test_CDO->NumOnRemoveCalls, DestComponent->bSuppressGameplayCues ? 0 : 1)
518 Вызывает Test->TestEqual(TEXT("  OwnerTagCount"), DestComponent->GetTagCount(UE::GameplayTags::GameplayCue_Test), 0)
521 Вызывает Test->AddInfo(TEXT(" Testing UAbilitySystemComponent::ExecuteGameplayCue"))
523 Вызывает GCNotify_Test_CDO->ResetCallCounts()
525 Вызывает Test->TestFalse(TEXT("  IsGameplayCueActive"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test))
527 Вызывает DestComponent->ExecuteGameplayCue(UE::GameplayTags::GameplayCue_Test, GameplayCueParameters)
528 Вызывает Test->TestFalse(TEXT("  IsGameplayCueActive"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test))
529 Вызывает Test->TestEqual(TEXT("  OnActive Calls"), GCNotify_Test_CDO->NumOnActiveCalls, 0)
530 Вызывает Test->TestEqual(TEXT("  WhileActive Calls"), GCNotify_Test_CDO->NumWhileActiveCalls, 0)
531 Вызывает Test->TestEqual(TEXT("  OnExecute Calls"), GCNotify_Test_CDO->NumOnExecuteCalls, DestComponent->bSuppressGameplayCues ? 0 : 1)
532 Вызывает Test->TestEqual(TEXT("  OnRemove Calls"), GCNotify_Test_CDO->NumOnRemoveCalls, 0)
533 Вызывает Test->TestEqual(TEXT("  OwnerTagCount"), DestComponent->GetTagCount(UE::GameplayTags::GameplayCue_Test), 0)
```

<a id="sym-615496"></a>

## GameplayEffectsTestSuite::Test_GameplayCues_GameplayEffectsAPI

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 537 · function

```
void GameplayEffectsTestSuite::Test_GameplayCues_GameplayEffectsAPI()
```

AST · строки 537–677

```
540 Объявляет — FGameplayEffectCue GameplayEffectCue{ UE::GameplayTags::GameplayCue_Test, 0.0f, 0.0f };
541 Вызывает CONSTRUCT_CLASS(UGameplayEffect, TestGameplayCuesGE)
542 Вызывает TestGameplayCuesGE->GameplayCues.Emplace(GameplayEffectCue)
543 Записывает в TestGameplayCuesGE->DurationPolicy значение EGameplayEffectDurationType::Infinite
544 Вызывает TestGameplayCuesGE->SetStackingType(EGameplayEffectStackingType::AggregateByTarget)
545 Записывает в TestGameplayCuesGE->StackDurationRefreshPolicy значение EGameplayEffectStackingDurationPolicy::NeverRefresh
546 Записывает в TestGameplayCuesGE->StackPeriodResetPolicy значение EGameplayEffectStackingPeriodPolicy::NeverReset
547 Записывает в TestGameplayCuesGE->StackLimitCount значение 5
549 Объявляет — UGameplayCueNotify_UnitTest* GCNotify_Test_CDO = GetMutableDefault<UGameplayCueNotify_UnitTest>();
550 Объявляет — const FGameplayEffectSpec GESpecInfinite{ TestGameplayCuesGE, FGameplayEffectContextHandle{ new FGameplayEffectContext{SourceActor, SourceActor} }, 1.f };
552 Объявляет — auto TestGameplayEffectsTriggerGameplayCuesProperly = [&](const FGameplayEffectSpec& GESpec) { GCNotify_Test_CDO->ResetCallCounts(); Test->TestFalse(TEXT("  IsGameplayCueActive (Before Apply)"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test)); // Apply the GE. We expect OnActive/WhileActive/OnRemove for non-instant; OnExecute for the instant ones. FActiveGameplayEffectHandle ActiveGEHandle = DestComponent->ApplyGameplayEffectSpecToSelf(GESpec, FPredictionKey::CreateNewPredictionKey(DestComponent)); const bool bPredicted = !DestComponent->IsOwnerActorAuthoritative(); const bool bInstant = (TestGameplayCuesGE->DurationPolicy != EGameplayEffectDurationType::Instant); const bool bExpectedAdd = (!DestComponent->bSuppressGameplayCues) && (bPredicted || bInstant); const int ExpectedOnActive = bExpectedAdd && (TestGameplayCuesGE->DurationPolicy != EGameplayEffectDurationType::Instant); const int ExpectedOnExecute = ((TestGameplayCuesGE->DurationPolicy == EGameplayEffectDurationType::Instant) && (!DestComponent->bSuppressGameplayCues)) ? 1 : 0; const int ExpectedWhileActive = ExpectedOnActive; const int ExpectedOnRemove = bExpectedAdd; const int ExpectedOwnerTagCount = bExpectedAdd; Test->TestEqual(TEXT("  IsGameplayCueActive (After Apply)"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test), bExpectedAdd); Test->TestEqual(TEXT("  OnActive Calls"), GCNotify_Test_CDO->NumOnActiveCalls, ExpectedOnActive); Test->TestEqual(TEXT("  WhileActive Calls"), GCNotify_Test_CDO->NumWhileActiveCalls, ExpectedWhileActive); Test->TestEqual(TEXT("  OnExecute Calls"), GCNotify_Test_CDO->NumOnExecuteCalls, ExpectedOnExecute); Test->TestEqual(TEXT("  OnRemove Calls"), GCNotify_Test_CDO->NumOnRemoveCalls, 0); Test->TestEqual(TEXT("  OwnerTagCount"), DestComponent->GetTagCount(UE::GameplayTags::GameplayCue_Test), ExpectedOwnerTagCount); // Now try to remove it DestComponent->RemoveActiveGameplayEffect_NoReturn(ActiveGEHandle); Test->TestFalse(TEXT("  IsGameplayCueActive (After RemoveActiveEffects)"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test)); Test->TestEqual(TEXT("  OnRemove Calls"), GCNotify_Test_CDO->NumOnRemoveCalls, ExpectedOnRemove); Test->TestEqual(TEXT("  OwnerTagCount"), DestComponent->GetTagCount(UE::GameplayTags::GameplayCue_Test), 0); };
585 Объявляет — auto TestGameplayEffectsStackTriggerGameplayCuesProperly = [&](const FGameplayEffectSpec& GESpec) { GCNotify_Test_CDO->ResetCallCounts(); Test->TestFalse(TEXT("  IsGameplayCueActive (Before Stack Application)"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test)); // Apply the GE until the StackCount. We expect OnActive/WhileActive/OnRemove for non-instant; OnExecute cannot stack. FActiveGameplayEffectHandle ActiveGEHandle = DestComponent->ApplyGameplayEffectSpecToSelf(GESpec, FPredictionKey::CreateNewPredictionKey(DestComponent)); const int StackLimitCount = GESpec.Def->GetStackLimitCount(); for (int Index = 1; Index < StackLimitCount; ++Index) { DestComponent->ApplyGameplayEffectSpecToSelf(GESpec, FPredictionKey::CreateNewPredictionKey(DestComponent)); } // More complex rules: We expect as many OnActive's as there is applications, unless we're predicting. // Unexpected behavior: We can never predict a stacked application (why?!) so it ends up with 1. const bool bPredicting = !DestComponent->IsOwnerActorAuthoritative(); bool bExpectedAdded = (!DestComponent->bSuppressGameplayCues); int ExpectedOnActive = bExpectedAdded ? StackLimitCount : 0; int ExpectedOnExecute = 0; int ExpectedWhileActive = ExpectedOnActive; int ExpectedOnRemove = (ExpectedOnActive > 0) ? 1 : 0; // Even with stacking, the GameplayCue is actually only applied once (and therefore removed once when fully unstacked) int ExpectedOwnerTagCount = (ExpectedOnActive > 0) ? 1 : 0; // Even with stacking, we only have the tag applied once const bool bInstant = (TestGameplayCuesGE->DurationPolicy == EGameplayEffectDurationType::Instant); if (bInstant) { // Instant Cues should not actually stack, so we don't get any of the Added/While/Remove calls, just Execute...
					// Except if we're predicted, in which case we're added so that we can reconcile the prediction.
					bExpectedAdded = (!DestComponent->bSuppressGameplayCues) && bPredicting;
					ExpectedOnExecute = (!DestComponent->bSuppressGameplayCues) ? StackLimitCount : 0;
					ExpectedOnActive = ExpectedWhileActive = 0;

					// Unexpected behavior here:  If we're predicting, we get Tags. If not, we don't get tags. ExpectedOwnerTagCount = bPredicting && (!DestComponent->bSuppressGameplayCues) ? ExpectedOnExecute : 0; ExpectedOnRemove = bExpectedAdded && (!DestComponent->bSuppressGameplayCues) ? ExpectedOnExecute : 0; } Test->TestEqual(TEXT("  IsGameplayCueActive (After Stack Application)"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test), bExpectedAdded); Test->TestEqual(TEXT("  OnActive Calls"), GCNotify_Test_CDO->NumOnActiveCalls, ExpectedOnActive); Test->TestEqual(TEXT("  WhileActive Calls"), GCNotify_Test_CDO->NumWhileActiveCalls, ExpectedWhileActive); Test->TestEqual(TEXT("  OnExecute Calls"), GCNotify_Test_CDO->NumOnExecuteCalls, ExpectedOnExecute); Test->TestEqual(TEXT("  OnRemove Calls"), GCNotify_Test_CDO->NumOnRemoveCalls, 0); Test->TestEqual(TEXT("  OwnerTagCount"), DestComponent->GetTagCount(UE::GameplayTags::GameplayCue_Test), ExpectedOwnerTagCount); // Now try to remove it. If not instant, try one at a time. if (!bInstant) { constexpr int StacksToRemove = 1; for (int Index = 0; Index < ExpectedOnActive; ++Index) { Test->TestEqual(TEXT("  IsGameplayCueActive before RemoveActiveEffects Unstack"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test), (ExpectedOnActive > 0)); DestComponent->RemoveActiveGameplayEffect_NoReturn(ActiveGEHandle, StacksToRemove); } } else { // If instant, since we ActiveGEHandle was different, we need to remove this way. This function for some reason allows us to bypass the Authority check. DestComponent->RemoveActiveGameplayEffectBySourceEffect(UGameplayEffect::StaticClass(), SourceComponent); } Test->TestFalse(TEXT("  IsGameplayCueActive (After Stack Removal)"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test)); Test->TestEqual(TEXT("  OnRemove Calls"), GCNotify_Test_CDO->NumOnRemoveCalls, ExpectedOnRemove); Test->TestEqual(TEXT("  OwnerTagCount"), DestComponent->GetTagCount(UE::GameplayTags::GameplayCue_Test), 0); };
651 Вызывает Test->AddInfo(TEXT(" Testing Infinite Duration GameplayCues via UAbilitySystemComponent::ApplyGameplayEffectSpecToSelf"))
652 Записывает в TestGameplayCuesGE->DurationPolicy значение EGameplayEffectDurationType::Infinite
653 Вызывает TestGameplayEffectsTriggerGameplayCuesProperly(GESpecInfinite)
655 Вызывает Test->AddInfo(TEXT(" Testing Stacking Infinite Duration GameplayCues via UAbilitySystemComponent::ApplyGameplayEffectSpecToSelf"))
656 Вызывает TestGameplayEffectsStackTriggerGameplayCuesProperly(GESpecInfinite)
658 Вызывает Test->AddInfo(TEXT(" Testing HasDuration GameplayCues via UAbilitySystemComponent::ApplyGameplayEffectSpecToSelf"))
659 Записывает в TestGameplayCuesGE->DurationPolicy значение EGameplayEffectDurationType::HasDuration
660 Объявляет — FGameplayEffectSpec GESpecHasDuration{ GESpecInfinite, GESpecInfinite.GetContext() };
661 Вызывает GESpecHasDuration.SetDuration(5.0f, false)
662 Вызывает TestGameplayEffectsTriggerGameplayCuesProperly(GESpecHasDuration)
664 Вызывает Test->AddInfo(TEXT(" Testing Stacking HasDuration GameplayCues via UAbilitySystemComponent::ApplyGameplayEffectSpecToSelf"))
665 Вызывает TestGameplayEffectsStackTriggerGameplayCuesProperly(GESpecHasDuration)
667 Вызывает Test->AddInfo(TEXT(" Testing Instant GameplayCues via UAbilitySystemComponent::ApplyGameplayEffectSpecToSelf"))
668 Записывает в TestGameplayCuesGE->DurationPolicy значение EGameplayEffectDurationType::Instant
669 Объявляет — FGameplayEffectSpec GESpecInstant{ GESpecInfinite, GESpecInfinite.GetContext() };
670 Вызывает GESpecInstant.SetDuration(FGameplayEffectConstants::INSTANT_APPLICATION, false)
671 Вызывает TestGameplayEffectsTriggerGameplayCuesProperly(GESpecInstant)
673 Вызывает Test->AddInfo(TEXT(" Testing Stacking Instant GameplayCues via UAbilitySystemComponent::ApplyGameplayEffectSpecToSelf"))
674 Вызывает TestGameplayEffectsStackTriggerGameplayCuesProperly(GESpecInstant)
676 Вызывает Test->TestFalse(TEXT(" Ending with IsGameplayCueActive?"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test))
```

<a id="sym-615497"></a>

## GameplayEffectsTestSuite::Test_GameplayCues_GameplayEffectsAPI::__anon483215800302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 553 · function

```
GameplayEffectsTestSuite::Test_GameplayCues_GameplayEffectsAPI::__anon483215800302(const FGameplayEffectSpec& GESpec)
```

Лямбда AST · строки 553–583

```
552 Захват лямбды — [&]
554 Вызывает GCNotify_Test_CDO->ResetCallCounts()
556 Вызывает Test->TestFalse(TEXT("  IsGameplayCueActive (Before Apply)"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test))
559 Объявляет — FActiveGameplayEffectHandle ActiveGEHandle = DestComponent->ApplyGameplayEffectSpecToSelf(GESpec, FPredictionKey::CreateNewPredictionKey(DestComponent));
561 Объявляет — const bool bPredicted = !DestComponent->IsOwnerActorAuthoritative();
562 Объявляет — const bool bInstant = (TestGameplayCuesGE->DurationPolicy != EGameplayEffectDurationType::Instant);
563 Объявляет — const bool bExpectedAdd = (!DestComponent->bSuppressGameplayCues) && (bPredicted || bInstant);
564 Объявляет — const int ExpectedOnActive = bExpectedAdd && (TestGameplayCuesGE->DurationPolicy != EGameplayEffectDurationType::Instant);
565 Объявляет — const int ExpectedOnExecute = ((TestGameplayCuesGE->DurationPolicy == EGameplayEffectDurationType::Instant) && (!DestComponent->bSuppressGameplayCues)) ? 1 : 0;
566 Объявляет — const int ExpectedWhileActive = ExpectedOnActive;
567 Объявляет — const int ExpectedOnRemove = bExpectedAdd;
568 Объявляет — const int ExpectedOwnerTagCount = bExpectedAdd;
570 Вызывает Test->TestEqual(TEXT("  IsGameplayCueActive (After Apply)"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test), bExpectedAdd)
571 Вызывает Test->TestEqual(TEXT("  OnActive Calls"), GCNotify_Test_CDO->NumOnActiveCalls, ExpectedOnActive)
572 Вызывает Test->TestEqual(TEXT("  WhileActive Calls"), GCNotify_Test_CDO->NumWhileActiveCalls, ExpectedWhileActive)
573 Вызывает Test->TestEqual(TEXT("  OnExecute Calls"), GCNotify_Test_CDO->NumOnExecuteCalls, ExpectedOnExecute)
574 Вызывает Test->TestEqual(TEXT("  OnRemove Calls"), GCNotify_Test_CDO->NumOnRemoveCalls, 0)
575 Вызывает Test->TestEqual(TEXT("  OwnerTagCount"), DestComponent->GetTagCount(UE::GameplayTags::GameplayCue_Test), ExpectedOwnerTagCount)
578 Вызывает DestComponent->RemoveActiveGameplayEffect_NoReturn(ActiveGEHandle)
580 Вызывает Test->TestFalse(TEXT("  IsGameplayCueActive (After RemoveActiveEffects)"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test))
581 Вызывает Test->TestEqual(TEXT("  OnRemove Calls"), GCNotify_Test_CDO->NumOnRemoveCalls, ExpectedOnRemove)
582 Вызывает Test->TestEqual(TEXT("  OwnerTagCount"), DestComponent->GetTagCount(UE::GameplayTags::GameplayCue_Test), 0)
```

<a id="sym-615498"></a>

## GameplayEffectsTestSuite::Test_GameplayCues_GameplayEffectsAPI::__anon483215800402

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 586 · function

```
GameplayEffectsTestSuite::Test_GameplayCues_GameplayEffectsAPI::__anon483215800402(const FGameplayEffectSpec& GESpec)
```

Лямбда AST · строки 586–649

```
585 Захват лямбды — [&]
587 Вызывает GCNotify_Test_CDO->ResetCallCounts()
589 Вызывает Test->TestFalse(TEXT("  IsGameplayCueActive (Before Stack Application)"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test))
592 Объявляет — FActiveGameplayEffectHandle ActiveGEHandle = DestComponent->ApplyGameplayEffectSpecToSelf(GESpec, FPredictionKey::CreateNewPredictionKey(DestComponent));
593 Объявляет — const int StackLimitCount = GESpec.Def->GetStackLimitCount();
594 Цикл — for (int Index = 1; Index < StackLimitCount; ++Index)
596   Вызывает DestComponent->ApplyGameplayEffectSpecToSelf(GESpec, FPredictionKey::CreateNewPredictionKey(DestComponent))
601 Объявляет — const bool bPredicting = !DestComponent->IsOwnerActorAuthoritative();
602 Объявляет — bool bExpectedAdded = (!DestComponent->bSuppressGameplayCues);
603 Объявляет — int ExpectedOnActive = bExpectedAdded ? StackLimitCount : 0;
604 Объявляет — int ExpectedOnExecute = 0;
605 Объявляет — int ExpectedWhileActive = ExpectedOnActive;
606 Объявляет — int ExpectedOnRemove = (ExpectedOnActive > 0) ? 1 : 0;
607 Объявляет — int ExpectedOwnerTagCount = (ExpectedOnActive > 0) ? 1 : 0;
609 Объявляет — const bool bInstant = (TestGameplayCuesGE->DurationPolicy == EGameplayEffectDurationType::Instant);
610 Если (bInstant)
614   Записывает в bExpectedAdded значение (!DestComponent->bSuppressGameplayCues) && bPredicting
615   Записывает в ExpectedOnExecute значение (!DestComponent->bSuppressGameplayCues) ? StackLimitCount : 0
616   Записывает в ExpectedOnActive значение ExpectedWhileActive = 0
619   Записывает в ExpectedOwnerTagCount значение bPredicting && (!DestComponent->bSuppressGameplayCues) ? ExpectedOnExecute : 0
620   Записывает в ExpectedOnRemove значение bExpectedAdded && (!DestComponent->bSuppressGameplayCues) ? ExpectedOnExecute : 0
623 Вызывает Test->TestEqual(TEXT("  IsGameplayCueActive (After Stack Application)"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test), bExpectedAdded)
624 Вызывает Test->TestEqual(TEXT("  OnActive Calls"), GCNotify_Test_CDO->NumOnActiveCalls, ExpectedOnActive)
625 Вызывает Test->TestEqual(TEXT("  WhileActive Calls"), GCNotify_Test_CDO->NumWhileActiveCalls, ExpectedWhileActive)
626 Вызывает Test->TestEqual(TEXT("  OnExecute Calls"), GCNotify_Test_CDO->NumOnExecuteCalls, ExpectedOnExecute)
627 Вызывает Test->TestEqual(TEXT("  OnRemove Calls"), GCNotify_Test_CDO->NumOnRemoveCalls, 0)
628 Вызывает Test->TestEqual(TEXT("  OwnerTagCount"), DestComponent->GetTagCount(UE::GameplayTags::GameplayCue_Test), ExpectedOwnerTagCount)
631 Если (!bInstant)
633   Объявляет — constexpr int StacksToRemove = 1;
634   Цикл — for (int Index = 0; Index < ExpectedOnActive; ++Index)
636     Вызывает Test->TestEqual(TEXT("  IsGameplayCueActive before RemoveActiveEffects Unstack"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test), (ExpectedOnActive > 0))
637     Вызывает DestComponent->RemoveActiveGameplayEffect_NoReturn(ActiveGEHandle, StacksToRemove)
640 Иначе
643   Вызывает DestComponent->RemoveActiveGameplayEffectBySourceEffect(UGameplayEffect::StaticClass(), SourceComponent)
646 Вызывает Test->TestFalse(TEXT("  IsGameplayCueActive (After Stack Removal)"), DestComponent->IsGameplayCueActive(UE::GameplayTags::GameplayCue_Test))
647 Вызывает Test->TestEqual(TEXT("  OnRemove Calls"), GCNotify_Test_CDO->NumOnRemoveCalls, ExpectedOnRemove)
648 Вызывает Test->TestEqual(TEXT("  OwnerTagCount"), DestComponent->GetTagCount(UE::GameplayTags::GameplayCue_Test), 0)
```

<a id="sym-615499"></a>

## GameplayEffectsTestSuite::Test_GameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 679 · function

```
void GameplayEffectsTestSuite::Test_GameplayCues()
```

AST с фрагментами · строки 679–746

```
681 Вызывает Test->TestTrue(TEXT("DestComponent IsReadyForGameplayCues()"), DestComponent->IsReadyForGameplayCues())
686 Объявляет — const UGameplayCueNotify_UnitTest* GCNotify_Test_CDO = GetDefault<UGameplayCueNotify_UnitTest>();
687 Объявляет — FGameplayCueNotifyData GameplayCueNotifyData;
688 Записывает в GameplayCueNotifyData.GameplayCueTag значение UE::GameplayTags::GameplayCue_Test
689 Записывает в GameplayCueNotifyData.GameplayCueNotifyObj значение GCNotify_Test_CDO->GetPathName()
690 Записывает в GameplayCueNotifyData.LoadedGameplayCueClass значение UGameplayCueNotify_UnitTest::StaticClass()
692 Объявляет — UGameplayCueManager* GameplayCueManager = UAbilitySystemGlobals::Get().GetGameplayCueManager();
693 Объявляет — UGameplayCueSet* RuntimeCueSet = GameplayCueManager->GetRuntimeCueSet();
694 Вызывает RuntimeCueSet->GameplayCueData.Emplace(GameplayCueNotifyData)
697 Вызывает RuntimeCueSet->UpdateCueByStringRefs(GameplayCueNotifyData.GameplayCueNotifyObj, GCNotify_Test_CDO->GetPathName())
698 Операция — ON_SCOPE_EXIT{ RuntimeCueSet->RemoveCuesByStringRefs({ GCNotify_Test_CDO->GetPathName() }); }
701 Вызывает Test->AddInfo(TEXT("--- Testing as ROLE_Authority ---"))
703 Вызывает Test->AddInfo("Testing SetReplicationMode(Full)")
704 Вызывает DestComponent->SetReplicationMode(EGameplayEffectReplicationMode::Full)
705 Вызывает Test_GameplayCues_DirectAPI()
706 Вызывает Test_GameplayCues_GameplayEffectsAPI()
709 Вызывает Test->AddInfo("Testing SetReplicationMode(Mixed)")
710 Вызывает DestComponent->SetReplicationMode(EGameplayEffectReplicationMode::Mixed)
711 Вызывает Test_GameplayCues_DirectAPI()
712 Вызывает Test_GameplayCues_GameplayEffectsAPI()
715 Вызывает Test->AddInfo("Testing SetReplicationMode(Minimal)")
716 Вызывает DestComponent->SetReplicationMode(EGameplayEffectReplicationMode::Minimal)
717 Вызывает Test_GameplayCues_DirectAPI()
718 Вызывает Test_GameplayCues_GameplayEffectsAPI()
721 Записывает в DestComponent->bSuppressGameplayCues значение true
722 Вызывает DestComponent->SetReplicationMode(EGameplayEffectReplicationMode::Full)
723 Вызывает Test->AddInfo(TEXT("Testing bSuppressGameplayCues (expecting no Gameplay Cues)"))
724 Вызывает Test_GameplayCues_DirectAPI()
725 Вызывает Test_GameplayCues_GameplayEffectsAPI()
726 Записывает в DestComponent->bSuppressGameplayCues значение false
730 Вызывает Test->AddInfo(TEXT("--- Testing as ROLE_AutonomousProxy ---"))
731 Вызывает SourceActor->SetRole(ENetRole::ROLE_AutonomousProxy)
732 Вызывает SourceComponent->CacheIsNetSimulated()
733 Вызывает DestActor->SetRole(ENetRole::ROLE_AutonomousProxy)
734 Вызывает DestComponent->CacheIsNetSimulated()
737 Вызывает Test->AddInfo("Testing SetReplicationMode(Mixed)")
738 Вызывает DestComponent->SetReplicationMode(EGameplayEffectReplicationMode::Mixed)
739 Вызывает Test_GameplayCues_GameplayEffectsAPI()
742 Вызывает SourceActor->SetRole(ENetRole::ROLE_Authority)
743 Вызывает SourceComponent->CacheIsNetSimulated()
744 Вызывает DestActor->SetRole(ENetRole::ROLE_Authority)
745 Вызывает DestComponent->CacheIsNetSimulated()
```

<a id="sym-615500"></a>

## GameplayEffectsTestSuite::AddModifier

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 750 · function

```
FGameplayModifierInfo & GameplayEffectsTestSuite::AddModifier(UGameplayEffect * Effect,FProperty * Property,EGameplayModOp::Type Op,const MODIFIER_T & Magnitude)
```

Границы Ctags · строки 750–759

```
752 Объявляет — int32 Idx = Effect->Modifiers.Num();
753 Вызывает Effect->Modifiers.SetNum(Idx+1)
754 Объявляет — FGameplayModifierInfo& Info = Effect->Modifiers[Idx];
755 Записывает в Info.ModifierMagnitude значение Magnitude
756 Записывает в Info.ModifierOp значение Op
757 Вызывает Info.Attribute.SetUProperty(Property)
758 Возвращает Info
```

<a id="sym-615501"></a>

## GameplayEffectsTestSuite::TickWorld

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 761 · function

```
void GameplayEffectsTestSuite::TickWorld(float Time)
```

AST · строки 761–773

```
763 Объявляет — const float step = 0.1f;
764 Цикл с условием — while (Time > 0.f)
766   Вызывает World->Tick(ELevelTick::LEVELTICK_All, FMath::Min(Time, step))
767   Обновляет Time операцией -= с step
771   Операция — GFrameCounter++
```

<a id="sym-615502"></a>

## FGameplayEffectsTest::FGameplayEffectsTest

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 795 · function

```
FGameplayEffectsTest::FGameplayEffectsTest(const FString & InName)
```

AST · строки 795–807

```
796 Инициализирует — : FAutomationTestBase(InName, false)
799 Вызывает ADD_TEST(Test_InstantDamage)
800 Вызывает ADD_TEST(Test_InstantDamageRemap)
801 Вызывает ADD_TEST(Test_ManaBuff)
802 Вызывает ADD_TEST(Test_AttributeAggregators)
803 Вызывает ADD_TEST(Test_PeriodicDamage)
804 Вызывает ADD_TEST(Test_StackLimit)
805 Вызывает ADD_TEST(Test_SetByCallerStackingDuration)
806 Вызывает ADD_TEST(Test_GameplayCues)
```

<a id="sym-615503"></a>

## FGameplayEffectsTest::GetTestFlags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 809 · function

```
EAutomationTestFlags FGameplayEffectsTest::GetTestFlags() const
```

AST · строки 809–809

```
809 Возвращает EAutomationTestFlags::EditorContext | EAutomationTestFlags::EngineFilter
```

<a id="sym-615504"></a>

## FGameplayEffectsTest::IsStressTest

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 810 · function

```
bool FGameplayEffectsTest::IsStressTest() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 810–810

```
810 Возвращает false
```

<a id="sym-615505"></a>

## FGameplayEffectsTest::GetRequiredDeviceNum

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 811 · function

```
uint32 FGameplayEffectsTest::GetRequiredDeviceNum() const
```

AST · строки 811–811

```
811 Возвращает 1
```

<a id="sym-615506"></a>

## FGameplayEffectsTest::GetBeautifiedTestName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 814 · function

```
FString FGameplayEffectsTest::GetBeautifiedTestName() const
```

AST · строки 814–814

```
814 Возвращает "System.AbilitySystem.GameplayEffects"
```

<a id="sym-615507"></a>

## FGameplayEffectsTest::GetTests

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 815 · function

```
void FGameplayEffectsTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 815–822

```
817 Перебор — for (const FString& TestFuncName : TestFunctionNames)
819   Вызывает OutBeautifiedNames.Add(TestFuncName)
820   Вызывает OutTestCommands.Add(TestFuncName)
```

<a id="sym-615508"></a>

## FGameplayEffectsTest::RunTest

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayEffectTests.cpp, строка 824 · function

```
bool FGameplayEffectsTest::RunTest(const FString & Parameters)
```

AST · строки 824–871

```
827 Объявляет — TestFunc TestFunction = nullptr;
828 Цикл — for (int32 i = 0; i < TestFunctionNames.Num(); ++i)
830   Если (TestFunctionNames[i] == Parameters)
832     Записывает в TestFunction значение TestFunctions[i]
833     Выходит из ближайшего цикла или switch — break;
836 Если (TestFunction == nullptr)
838   Возвращает false
842 Объявляет — UDataTable *DataTable = IGameplayAbilitiesModule::Get().GetAbilitySystemGlobals()->GetGlobalAttributeMetaDataTable();
845 Объявляет — UDataTable* TagTable = CreateGameplayDataTable();
847 Вызывает UGameplayTagsManager::Get().PopulateTreeFromDataTable(TagTable)
849 Объявляет — UWorld *World = UWorld::CreateWorld(EWorldType::Game, false);
850 Объявляет — FWorldContext &WorldContext = GEngine->CreateNewWorldContext(EWorldType::Game);
851 Вызывает WorldContext.SetCurrentWorld(World)
853 Объявляет — FURL URL;
854 Вызывает World->InitializeActorsForPlay(URL)
855 Вызывает World->BeginPlay()
858 Объявляет — uint64 InitialFrameCounter = GFrameCounter;
860 Объявляет — GameplayEffectsTestSuite Tester(World, this);
861 Вызывает (Tester.*TestFunction)()
863 Записывает в GFrameCounter значение InitialFrameCounter
865 Вызывает World->EndPlay(EEndPlayReason::Quit)
866 Вызывает GEngine->DestroyWorldContext(World)
867 Вызывает World->DestroyWorld(false)
869 Вызывает IGameplayAbilitiesModule::Get().GetAbilitySystemGlobals()->AutomationTestOnly_SetGlobalAttributeDataTable(DataTable)
870 Возвращает true
```

<a id="sym-615509"></a>

## FGameplayTagCountContainerTests::RunTest

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayTagCountContainerTests.cpp, строка 17 · function

```
bool FGameplayTagCountContainerTests::RunTest(const FString & Parameters)
```

AST · строки 17–65

```
19 Объявляет — using namespace UE::AbilitySystem::Private::GameplayTagCountContainerTests;
22 Объявляет — FGameplayTagCountContainer TagCountContainer;
23 Вызывает TagCountContainer.SetTagCount(TestsDotGenericTagDotOne, 1)
26 Объявляет — FGameplayTagContainer ContainerOne{ TestsDotGenericTagDotOne };
27 Вызывает TestTrue(TEXT("HasAllMatchingGameplayTags after Adding"), TagCountContainer.HasAllMatchingGameplayTags(ContainerOne))
28 Вызывает TestTrue(TEXT("HasAnyMatchingGameplayTags after Adding"), TagCountContainer.HasAnyMatchingGameplayTags(ContainerOne))
29 Вызывает TestTrue(TEXT("HasMatchingGameplayTag after Adding"), TagCountContainer.HasMatchingGameplayTag(TestsDotGenericTagDotOne))
30 Вызывает TestTrue(TEXT("GetTagCount of One == 1"), TagCountContainer.GetTagCount(TestsDotGenericTagDotOne) == 1)
31 Вызывает TestTrue(TEXT("GetTagCount of Parent == 1"), TagCountContainer.GetTagCount(TestsDotGenericTag) == 1)
34 Объявляет — FGameplayTagContainer ContainerTwo{ TestsDotGenericTagDotTwo };
35 Вызывает TestFalse(TEXT("HasAllMatchingGameplayTags before Adding"), TagCountContainer.HasAllMatchingGameplayTags(ContainerTwo))
36 Вызывает TestFalse(TEXT("HasAnyMatchingGameplayTags before Adding"), TagCountContainer.HasAnyMatchingGameplayTags(ContainerTwo))
37 Вызывает TestFalse(TEXT("HasMatchingGameplayTag before Adding"), TagCountContainer.HasMatchingGameplayTag(TestsDotGenericTagDotTwo))
40 Вызывает TagCountContainer.SetTagCount(TestsDotGenericTagDotTwo, 2)
41 Вызывает TestTrue(TEXT("GetTagCount of One == 1"), TagCountContainer.GetTagCount(TestsDotGenericTagDotOne) == 1)
42 Вызывает TestTrue(TEXT("GetTagCount of Two == 2"), TagCountContainer.GetTagCount(TestsDotGenericTagDotTwo) == 2)
43 Вызывает TestTrue(TEXT("GetTagCount of Parent == 3"), TagCountContainer.GetTagCount(TestsDotGenericTag) == 3)
46 Вызывает TagCountContainer.UpdateTagCount(TestsDotGenericTagDotOne, -1, EGameplayTagReplicationState::None)
47 Вызывает TestFalse(TEXT("HasAllMatchingGameplayTags after Removing"), TagCountContainer.HasAllMatchingGameplayTags(ContainerOne))
48 Вызывает TestFalse(TEXT("HasAnyMatchingGameplayTags after Removing"), TagCountContainer.HasAnyMatchingGameplayTags(ContainerOne))
49 Вызывает TestTrue(TEXT("GetTagCount of One == 0"), TagCountContainer.GetTagCount(TestsDotGenericTagDotOne) == 0)
50 Вызывает TestTrue(TEXT("GetTagCount of Two == 2"), TagCountContainer.GetTagCount(TestsDotGenericTagDotTwo) == 2)
51 Вызывает TestTrue(TEXT("GetTagCount of Parent == 2"), TagCountContainer.GetTagCount(TestsDotGenericTag) == 2)
54 Вызывает TestTrue(TEXT("GetExplicitTagCount of Parent == 0"), TagCountContainer.GetExplicitTagCount(TestsDotGenericTag) == 0)
55 Вызывает TestTrue(TEXT("GetExplicitTagCount of One == 0"), TagCountContainer.GetExplicitTagCount(TestsDotGenericTagDotOne) == 0)
56 Вызывает TestTrue(TEXT("GetExplicitTagCount of Two == 2"), TagCountContainer.GetExplicitTagCount(TestsDotGenericTagDotTwo) == 2)
59 Объявляет — FGameplayTagContainer ExplicitTags = TagCountContainer.GetExplicitGameplayTags();
60 Вызывает TestFalse(TEXT("GetExplicitGameplayTags Contains Parent == False"), ExplicitTags.HasTagExact(TestsDotGenericTag))
61 Вызывает TestFalse(TEXT("GetExplicitGameplayTags Contains One == False"), ExplicitTags.HasTagExact(TestsDotGenericTagDotOne))
62 Вызывает TestTrue(TEXT("GetExplicitGameplayTags Contains Two == True"), ExplicitTags.HasTagExact(TestsDotGenericTagDotTwo))
64 Возвращает true
```

<a id="sym-615510"></a>

## FGameplayTagQueryMatchesTagRequirementsTest::RunTest

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/GameplayTagQueryTests.cpp, строка 17 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGameplayTagQueryMatchesTagRequirementsTest,"System.AbilitySystem.GameplayTagRequirements.ConvertTagFieldsToTagQuery",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGameplayTagQueryMatchesTagRequirementsTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 17–133

```
19 Объявляет — constexpr int NumDebugTags = 4;
20 Объявляет — constexpr int NumTestScenarios = 1024;
21 Объявляет — const int32 SomeSeed = FMath::GetRandSeed();
23 Объявляет — int NumTestsPerScenario = 0;
24 Вызывает FParse::Value(FCommandLine::Get(), TEXT("GameplayTagQueryMatchesTagRequirementsTest_NumTestsPerScenario="), NumTestsPerScenario)
25 Если (NumTestsPerScenario <= 0)
27   Записывает в NumTestsPerScenario значение 1024
31 Объявляет — uint32 NumMetRequirements = 0;
32 Объявляет — uint64 MetRequirementsCycles = 0;
34 Объявляет — uint32 NumQueryMatches = 0;
35 Объявляет — uint64 QueryMatchesCycles = 0;
38 Объявляет — TArray<FGameplayTag> PossibleTags;
40 Объявляет — FGameplayTagContainer AllGameplayTags;
41 Вызывает UGameplayTagsManager::Get().RequestAllGameplayTags(AllGameplayTags, true)
43 Если (AllGameplayTags.Num() < NumDebugTags)
45   Вызывает AddInfo(FString::Printf(TEXT("There are only %d defined tags in the Project.  We need at least %d to run this test (skipping)."), AllGameplayTags.Num(), NumDebugTags))
46   Возвращает true
49 Объявляет — int Step = FMath::DivideAndRoundDown(AllGameplayTags.Num(), NumDebugTags);
50 Цикл — for (int Index = 0; Index < NumDebugTags; ++Index)
52   Объявляет — FGameplayTag RandomGameplayTag = AllGameplayTags.GetByIndex(Index * Step);
53   Вызывает PossibleTags.Add(RandomGameplayTag)
58 Объявляет — TArray<FGameplayTagContainer> PossibleTagContainers;
59 Цикл — for (int Index = 0; Index < NumDebugTags; ++Index)
61   Объявляет — FGameplayTagContainer Container;
62   Вызывает Container.AddTag(PossibleTags[Index])
64   Цикл — for (int InnerIndex = Index; InnerIndex < NumDebugTags; ++InnerIndex)
66     Вызывает Container.AddTag(PossibleTags[InnerIndex])
67     Вызывает PossibleTagContainers.Add(Container)
70 Объявляет — const int NumPossibleContainers = PossibleTagContainers.Num();
73 Цикл — for (int ScenarioNum = 0; ScenarioNum < NumTestScenarios; ++ScenarioNum)
76   Объявляет — FGameplayTagRequirements TagReqs;
78   Объявляет — FRandomStream RandomStream{ FMath::GetRandSeed() };
79   Цикл — for (int TagNum = 0; TagNum < NumDebugTags; ++TagNum)
81     Объявляет — FGameplayTag GameplayTag = PossibleTags[TagNum];
82     Выбор ветви — switch (RandomStream.RandHelper(3))
84       Ветка 0
85         Вызывает TagReqs.RequireTags.AddTag(GameplayTag)
86         Выходит из ближайшего цикла или switch — break;
87       Ветка 1
88         Вызывает TagReqs.IgnoreTags.AddTag(GameplayTag)
89         Выходит из ближайшего цикла или switch — break;
90       Ветка 2
91       Ветка default
92         Выходит из ближайшего цикла или switch — break;
93     Операция — ;
99   Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
101   Объявляет — FRandomStream RandomStream{ SomeSeed };
102   Цикл — for (int i = 0; i < NumTestsPerScenario; ++i)
104     Объявляет — FGameplayTagContainer& TestAgainstTags = PossibleTagContainers[RandomStream.RandHelper(NumPossibleContainers)];
105     Обновляет NumMetRequirements операцией += с TagReqs.RequirementsMet(TestAgainstTags) ? 1 : 0
108   Обновляет MetRequirementsCycles операцией += с FPlatformTime::Cycles64() - StartTime
112   Объявляет — FGameplayTagQuery TagQuery = TagReqs.ConvertTagFieldsToTagQuery();
114   Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
116   Объявляет — FRandomStream RandomStream{ SomeSeed };
117   Цикл — for (int i = 0; i < NumTestsPerScenario; ++i)
119     Объявляет — FGameplayTagContainer& TestAgainstTags = PossibleTagContainers[RandomStream.RandHelper(NumPossibleContainers)];
120     Обновляет NumQueryMatches операцией += с TagQuery.Matches(TestAgainstTags) ? 1 : 0
123   Обновляет QueryMatchesCycles операцией += с FPlatformTime::Cycles64() - StartTime
127 Вызывает AddInfo(FString::Printf(TEXT(" Ran %d tests against FGameplayTagRequirements and FGameplayTagQuery in %.4lf ms"), NumTestScenarios * NumTestsPerScenario, FPlatformTime::ToMilliseconds64(MetRequirementsCycles + QueryMatchesCycles)))
128 Вызывает AddInfo(FString::Printf(TEXT("	FGameplayTagRequirements took %" UINT64_FMT " cycles (%.4lf ms) and gave %u matches"), MetRequirementsCycles, FPlatformTime::ToMilliseconds64(MetRequirementsCycles), NumMetRequirements))
129 Вызывает AddInfo(FString::Printf(TEXT("	FGameplayTagQuery took %" UINT64_FMT " cycles (%.4lf ms) and gave %u matches"), QueryMatchesCycles, FPlatformTime::ToMilliseconds64(QueryMatchesCycles), NumQueryMatches))
131 Вызывает TestEqual(TEXT("FGameplayTagRequirements has same matching rules as FGameplayTagQuery"), NumQueryMatches, NumMetRequirements)
132 Возвращает NumMetRequirements == NumQueryMatches
```

<a id="sym-615511"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPredictionKeyTests,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-615512"></a>

## FPredictionKeyTestWrapper::FPredictionKeyTestWrapper

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 30 · prototype

```
FPredictionKeyTestWrapper::FPredictionKeyTestWrapper()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-615513"></a>

## FPredictionKeyTestWrapper::~FPredictionKeyTestWrapper

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 31 · function

```
FPredictionKeyTestWrapper::~FPredictionKeyTestWrapper()
```

Передаёт управление UnbindDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает UnbindDelegates()
```

<a id="sym-615514"></a>

## FPredictionKeyTestWrapper::FPredictionKeyTestWrapper

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 37 · prototype

```
FPredictionKeyTestWrapper::FPredictionKeyTestWrapper(const FPredictionKeyTestWrapper & Other)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-615515"></a>

## FPredictionKeyTestWrapper::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 38 · prototype

```
FPredictionKeyTestWrapper & FPredictionKeyTestWrapper::operator =(const FPredictionKeyTestWrapper &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-615516"></a>

## FPredictionKeyTestWrapper::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 41 · function

```
FPredictionKeyTestWrapper & FPredictionKeyTestWrapper::operator =(FPredictionKeyTestWrapper && Other)
```

Границы Ctags · строки 41–53

```
43 Вызывает Discard()
44 Вызывает Other.Discard()
46 Записывает в bAcknowledged значение bAccepted = bRejected = false
47 Записывает в Key значение MoveTemp(Other.Key)
48 Вызывает BindDelegates()
51 Записывает в Other.Key значение FPredictionKey{}
52 Возвращает *this
```

<a id="sym-615517"></a>

## FPredictionKeyTestWrapper::FPredictionKeyTestWrapper

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 54 · function

```
FPredictionKeyTestWrapper::FPredictionKeyTestWrapper(FPredictionKeyTestWrapper && Other)
```

AST · строки 54–57

```
56 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-615518"></a>

## FPredictionKeyTestWrapper::CreateDependentKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 59 · function

```
FPredictionKeyTestWrapper FPredictionKeyTestWrapper::CreateDependentKey(const FPredictionKey & BasedOn)
```

AST · строки 59–64

```
61 Объявляет — FPredictionKey Key = BasedOn;
62 Вызывает Key.GenerateDependentPredictionKey()
63 Возвращает FPredictionKeyTestWrapper { Key }
```

<a id="sym-615519"></a>

## FPredictionKeyTestWrapper::CreateDependentKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 66 · function

```
FPredictionKeyTestWrapper FPredictionKeyTestWrapper::CreateDependentKey(const FPredictionKeyTestWrapper & BasedOn)
```

AST · строки 66–69

```
68 Возвращает CreateDependentKey(BasedOn.GetKey())
```

<a id="sym-615520"></a>

## FPredictionKeyTestWrapper::CreateNewClientKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 71 · function

```
FPredictionKeyTestWrapper FPredictionKeyTestWrapper::CreateNewClientKey()
```

Возвращает результат CreateDependentKey с аргументами FPredictionKey{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает CreateDependentKey(FPredictionKey{})
```

<a id="sym-615521"></a>

## FPredictionKeyTestWrapper::CopyFromASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 76 · function

```
FPredictionKeyTestWrapper FPredictionKeyTestWrapper::CopyFromASC(const UAbilitySystemComponent * ASC)
```

Возвращает результат FPredictionKeyTestWrapper с аргументами ASC->ScopedPredictionKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает FPredictionKeyTestWrapper(ASC->ScopedPredictionKey)
```

<a id="sym-615522"></a>

## FPredictionKeyTestWrapper::Reject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 81 · function

```
void FPredictionKeyTestWrapper::Reject()
```

Передаёт управление FPredictionKeyDelegates::Reject с аргументами Key.Current. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает FPredictionKeyDelegates::Reject(Key.Current)
```

<a id="sym-615523"></a>

## FPredictionKeyTestWrapper::Accept

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 86 · function

```
void FPredictionKeyTestWrapper::Accept()
```

Передаёт управление FPredictionKeyDelegates::CatchUpTo с аргументами Key.Current. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает FPredictionKeyDelegates::CatchUpTo(Key.Current)
```

<a id="sym-615524"></a>

## FPredictionKeyTestWrapper::GetRejected

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 91 · function

```
bool FPredictionKeyTestWrapper::GetRejected() const
```

AST · строки 91–91

```
91 Возвращает bRejected
```

<a id="sym-615525"></a>

## FPredictionKeyTestWrapper::GetAccepted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 92 · function

```
bool FPredictionKeyTestWrapper::GetAccepted() const
```

AST · строки 92–92

```
92 Возвращает bAccepted
```

<a id="sym-615526"></a>

## FPredictionKeyTestWrapper::GetAcknowledged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 93 · function

```
bool FPredictionKeyTestWrapper::GetAcknowledged() const
```

AST · строки 93–93

```
93 Возвращает bAcknowledged
```

<a id="sym-615527"></a>

## FPredictionKeyTestWrapper::GetKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 94 · function

```
const FPredictionKey & FPredictionKeyTestWrapper::GetKey() const
```

Границы Ctags · строки 94–94

```
94 Возвращает Key
```

<a id="sym-615528"></a>

## FPredictionKeyTestWrapper::Discard

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 97 · function

```
void FPredictionKeyTestWrapper::Discard()
```

Передаёт управление UnbindDelegates с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 97–97

```
97 Вызывает UnbindDelegates(false)
```

<a id="sym-615529"></a>

## FPredictionKeyTestWrapper::FPredictionKeyTestWrapper

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 101 · function

```
FPredictionKeyTestWrapper::FPredictionKeyTestWrapper(const FPredictionKey & InKey)
```

AST · строки 101–105

```
102 Инициализирует — : Key(InKey)
104 Вызывает BindDelegates()
```

<a id="sym-615530"></a>

## FPredictionKeyTestWrapper::BindDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 107 · function

```
void FPredictionKeyTestWrapper::BindDelegates()
```

AST · строки 107–115

```
109 Если (Key.Current > 0)
111   Вызывает Key.NewRejectedDelegate().BindLambda([this]() { bRejected = bAcknowledged = true; })
112   Вызывает Key.NewCaughtUpDelegate().BindLambda([this]() { bAccepted = bAcknowledged = true; })
113   Вызывает Key.NewRejectOrCaughtUpDelegate(FPredictionKeyEvent::CreateLambda([this]() { bAcknowledged = true; }))
```

<a id="sym-615531"></a>

## FPredictionKeyTestWrapper::BindDelegates::__anon4b28013d0102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 111 · function

```
FPredictionKeyTestWrapper::BindDelegates::__anon4b28013d0102()
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — [this]
111 Записывает в bRejected значение bAcknowledged = true
```

<a id="sym-615532"></a>

## FPredictionKeyTestWrapper::BindDelegates::__anon4b28013d0202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 112 · function

```
FPredictionKeyTestWrapper::BindDelegates::__anon4b28013d0202()
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [this]
112 Записывает в bAccepted значение bAcknowledged = true
```

<a id="sym-615533"></a>

## FPredictionKeyTestWrapper::BindDelegates::__anon4b28013d0302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 113 · function

```
FPredictionKeyTestWrapper::BindDelegates::__anon4b28013d0302()
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — [this]
113 Записывает в bAcknowledged значение true
```

<a id="sym-615534"></a>

## FPredictionKeyTestWrapper::UnbindDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 117 · function

```
void FPredictionKeyTestWrapper::UnbindDelegates(bool bWarnIfNotTriggered=true)
```

AST · строки 117–124

```
119 Если (Key.Current > 0)
121   Объявляет — int32 NumRemoved = FPredictionKeyDelegates::Get().DelegateMap.Remove(Key.Current);
122   Вызывает UE_CLOGF(bWarnIfNotTriggered && NumRemoved > 0, LogPredictionKeyTests, Warning, "%s FPredictionKeyDelegate still had entry for %d on destruction", __func__, Key.Current)
```

<a id="sym-615535"></a>

## FGameplayPredictionKeyTest_UnitTest::RunTest

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 138 · function

```
bool FGameplayPredictionKeyTest_UnitTest::RunTest(const FString & Parameters)
```

AST · строки 138–430

```
142 Объявляет — FPredictionKeyTestWrapper BaseKey = FPredictionKeyTestWrapper::CreateNewClientKey();
143 Объявляет — FPredictionKeyTestWrapper DependentKey = FPredictionKeyTestWrapper::CreateDependentKey(BaseKey);
145 Вызывает TestEqual(TEXT("DependentKey is Based on BaseKey"), BaseKey.GetKey().Current, DependentKey.GetKey().Base)
146 Вызывает TestTrue(TEXT("DependentKey is Greater than BaseKey"), DependentKey.GetKey().Current > BaseKey.GetKey().Current)
148 Вызывает DependentKey.Discard()
149 Вызывает BaseKey.Discard()
152 Если (!(UE::AbilitySystem::Private::CVarDependentChainBehaviorValue & 0x1))
155   Вызывает AddInfo(TEXT("AbilitySystem.PredictionKey.DepChainBehavior needs bitflag & 0x01 (new keys accepted imply old keys accepted) to make tests meangingful"))
156   Возвращает true
162 Вызывает AddInfo(TEXT("Testing Branching Keys:  Base->DependentKey->(AcceptKey, RejectKey)"))
165 Объявляет — FPredictionKeyTestWrapper BaseKey = FPredictionKeyTestWrapper::CreateNewClientKey();
166 Объявляет — FPredictionKeyTestWrapper DependentKey = FPredictionKeyTestWrapper::CreateDependentKey(BaseKey);
167 Объявляет — FPredictionKeyTestWrapper AcceptKey = FPredictionKeyTestWrapper::CreateDependentKey(DependentKey);
168 Объявляет — FPredictionKeyTestWrapper RejectKey = FPredictionKeyTestWrapper::CreateDependentKey(DependentKey);
170 Вызывает AddInfo(TEXT("  Rejecting RejectKey only."))
171 Вызывает RejectKey.Reject()
173 Вызывает TestTrue( TEXT("    RejectKey is Acknowledged."), RejectKey.GetAcknowledged())
174 Вызывает TestTrue( TEXT("    RejectKey is Rejected."), RejectKey.GetRejected())
175 Вызывает TestFalse( TEXT("    RejectKey is Accepted."), RejectKey.GetAccepted())
177 Вызывает TestFalse( TEXT("    AcceptKey is Acknowledged."), AcceptKey.GetAcknowledged())
178 Вызывает TestFalse( TEXT("    AcceptKey is Rejected."), AcceptKey.GetRejected())
179 Вызывает TestFalse( TEXT("    AcceptKey is Accepted."), AcceptKey.GetAccepted())
181 Вызывает TestFalse( TEXT("    DependentKey is Acknowledged."), DependentKey.GetAcknowledged())
182 Вызывает TestFalse( TEXT("    DependentKey is Rejected."), DependentKey.GetRejected())
183 Вызывает TestFalse( TEXT("    DependentKey is Accepted."), DependentKey.GetAccepted())
185 Вызывает TestFalse( TEXT("    BaseKey is Acknowledged."), BaseKey.GetAcknowledged())
186 Вызывает TestFalse( TEXT("    BaseKey is Rejected."), BaseKey.GetRejected())
187 Вызывает TestFalse( TEXT("    BaseKey is Accepted."), BaseKey.GetAccepted())
189 Вызывает AddInfo(TEXT("  Accepting AcceptKey."))
190 Вызывает AcceptKey.Accept()
192 Вызывает TestTrue( TEXT("    RejectKey is Acknowledged."), RejectKey.GetAcknowledged())
193 Вызывает TestTrue( TEXT("    RejectKey is Rejected."), RejectKey.GetRejected())
194 Вызывает TestFalse( TEXT("    RejectKey is Accepted."), RejectKey.GetAccepted())
196 Вызывает TestTrue( TEXT("    AcceptKey is Acknowledged."), AcceptKey.GetAcknowledged())
197 Вызывает TestFalse( TEXT("    AcceptKey is Rejected."), AcceptKey.GetRejected())
198 Вызывает TestTrue( TEXT("    AcceptKey is Accepted."), AcceptKey.GetAccepted())
200 Вызывает TestTrue( TEXT("    DependentKey is Acknowledged."), DependentKey.GetAcknowledged())
201 Вызывает TestFalse( TEXT("    DependentKey is Rejected."), DependentKey.GetRejected())
202 Вызывает TestTrue( TEXT("    DependentKey is Accepted."), DependentKey.GetAccepted())
204 Вызывает TestTrue( TEXT("    BaseKey is Acknowledged."), BaseKey.GetAcknowledged())
205 Вызывает TestFalse( TEXT("    BaseKey is Rejected."), BaseKey.GetRejected())
206 Вызывает TestTrue( TEXT("    BaseKey is Accepted."), BaseKey.GetAccepted())
211 Вызывает AddInfo(TEXT("Testing Chained Keys:  Base->DependentKey->AcceptKey->RejectKey"))
213 Объявляет — FPredictionKeyTestWrapper BaseKey = FPredictionKeyTestWrapper::CreateNewClientKey();
214 Объявляет — FPredictionKeyTestWrapper DependentKey = FPredictionKeyTestWrapper::CreateDependentKey(BaseKey);
215 Объявляет — FPredictionKeyTestWrapper AcceptKey = FPredictionKeyTestWrapper::CreateDependentKey(DependentKey);
216 Объявляет — FPredictionKeyTestWrapper RejectKey = FPredictionKeyTestWrapper::CreateDependentKey(AcceptKey);
218 Вызывает AddInfo(TEXT("  Rejecting RejectKey only."))
219 Вызывает RejectKey.Reject()
221 Вызывает TestTrue( TEXT("    RejectKey is Acknowledged."), RejectKey.GetAcknowledged())
222 Вызывает TestTrue( TEXT("    RejectKey is Rejected."), RejectKey.GetRejected())
223 Вызывает TestFalse( TEXT("    RejectKey is Accepted."), RejectKey.GetAccepted())
225 Вызывает TestFalse( TEXT("    AcceptKey is Acknowledged."), AcceptKey.GetAcknowledged())
226 Вызывает TestFalse( TEXT("    AcceptKey is Rejected."), AcceptKey.GetRejected())
227 Вызывает TestFalse( TEXT("    AcceptKey is Accepted."), AcceptKey.GetAccepted())
229 Вызывает TestFalse( TEXT("    DependentKey is Acknowledged."), DependentKey.GetAcknowledged())
230 Вызывает TestFalse( TEXT("    DependentKey is Rejected."), DependentKey.GetRejected())
231 Вызывает TestFalse( TEXT("    DependentKey is Accepted."), DependentKey.GetAccepted())
233 Вызывает TestFalse( TEXT("    BaseKey is Acknowledged."), BaseKey.GetAcknowledged())
234 Вызывает TestFalse( TEXT("    BaseKey is Rejected."), BaseKey.GetRejected())
235 Вызывает TestFalse( TEXT("    BaseKey is Accepted."), BaseKey.GetAccepted())
237 Вызывает AddInfo(TEXT("  Accepting AcceptKey."))
238 Вызывает AcceptKey.Accept()
240 Вызывает TestTrue( TEXT("    RejectKey is Acknowledged."), RejectKey.GetAcknowledged())
241 Вызывает TestTrue( TEXT("    RejectKey is Rejected."), RejectKey.GetRejected())
242 Вызывает TestFalse( TEXT("    RejectKey is Accepted."), RejectKey.GetAccepted())
244 Вызывает TestTrue( TEXT("    AcceptKey is Acknowledged."), AcceptKey.GetAcknowledged())
245 Вызывает TestFalse( TEXT("    AcceptKey is Rejected."), AcceptKey.GetRejected())
246 Вызывает TestTrue( TEXT("    AcceptKey is Accepted."), AcceptKey.GetAccepted())
248 Вызывает TestTrue( TEXT("    DependentKey is Acknowledged."), DependentKey.GetAcknowledged())
249 Вызывает TestFalse( TEXT("    DependentKey is Rejected."), DependentKey.GetRejected())
250 Вызывает TestTrue( TEXT("    DependentKey is Accepted."), DependentKey.GetAccepted())
252 Вызывает TestTrue( TEXT("    BaseKey is Acknowledged."), BaseKey.GetAcknowledged())
253 Вызывает TestFalse( TEXT("    BaseKey is Rejected."), BaseKey.GetRejected())
254 Вызывает TestTrue( TEXT("    BaseKey is Accepted."), BaseKey.GetAccepted())
259 Вызывает AddInfo(TEXT("Testing Chained Keys:  Base->DependentKey->AcceptKey->RejectKey"))
260 Если (UE::AbilitySystem::Private::CVarDependentChainBehaviorValue > 1)
262   Объявляет — FPredictionKeyTestWrapper BaseKey = FPredictionKeyTestWrapper::CreateNewClientKey();
263   Объявляет — FPredictionKeyTestWrapper DependentKey = FPredictionKeyTestWrapper::CreateDependentKey(BaseKey);
264   Объявляет — FPredictionKeyTestWrapper AcceptKey = FPredictionKeyTestWrapper::CreateDependentKey(DependentKey);
265   Объявляет — FPredictionKeyTestWrapper RejectKey = FPredictionKeyTestWrapper::CreateDependentKey(AcceptKey);
267   Вызывает AddInfo(TEXT("  Accepting AcceptKey."))
268   Вызывает AcceptKey.Accept()
270   Вызывает TestFalse( TEXT("    RejectKey is Acknowledged."), RejectKey.GetAcknowledged())
271   Вызывает TestFalse( TEXT("    RejectKey is Rejected."), RejectKey.GetRejected())
272   Вызывает TestFalse( TEXT("    RejectKey is Accepted."), RejectKey.GetAccepted())
274   Вызывает TestTrue( TEXT("    AcceptKey is Acknowledged."), AcceptKey.GetAcknowledged())
275   Вызывает TestFalse( TEXT("    AcceptKey is Rejected."), AcceptKey.GetRejected())
276   Вызывает TestTrue( TEXT("    AcceptKey is Accepted."), AcceptKey.GetAccepted())
278   Вызывает TestTrue( TEXT("    DependentKey is Acknowledged."), DependentKey.GetAcknowledged())
279   Вызывает TestFalse( TEXT("    DependentKey is Rejected."), DependentKey.GetRejected())
280   Вызывает TestTrue( TEXT("    DependentKey is Accepted."), DependentKey.GetAccepted())
282   Вызывает TestTrue( TEXT("    BaseKey is Acknowledged."), BaseKey.GetAcknowledged())
283   Вызывает TestFalse( TEXT("    BaseKey is Rejected."), BaseKey.GetRejected())
284   Вызывает TestTrue( TEXT("    BaseKey is Accepted."), BaseKey.GetAccepted())
286   Вызывает AddInfo(TEXT("  Rejecting RejectKey."))
287   Вызывает RejectKey.Reject()
289   Вызывает TestTrue( TEXT("    RejectKey is Acknowledged."), RejectKey.GetAcknowledged())
290   Вызывает TestTrue( TEXT("    RejectKey is Rejected."), RejectKey.GetRejected())
291   Вызывает TestFalse( TEXT("    RejectKey is Accepted."), RejectKey.GetAccepted())
293   Вызывает TestTrue( TEXT("    AcceptKey is Acknowledged."), AcceptKey.GetAcknowledged())
294   Вызывает TestFalse( TEXT("    AcceptKey is Rejected."), AcceptKey.GetRejected())
295   Вызывает TestTrue( TEXT("    AcceptKey is Accepted."), AcceptKey.GetAccepted())
297   Вызывает TestTrue( TEXT("    DependentKey is Acknowledged."), DependentKey.GetAcknowledged())
298   Вызывает TestFalse( TEXT("    DependentKey is Rejected."), DependentKey.GetRejected())
299   Вызывает TestTrue( TEXT("    DependentKey is Accepted."), DependentKey.GetAccepted())
301   Вызывает TestTrue( TEXT("    BaseKey is Acknowledged."), BaseKey.GetAcknowledged())
302   Вызывает TestFalse( TEXT("    BaseKey is Rejected."), BaseKey.GetRejected())
303   Вызывает TestTrue( TEXT("    BaseKey is Accepted."), BaseKey.GetAccepted())
305 Иначе
307   Вызывает AddInfo(TEXT("  Skip: AbilitySystem.PredictionKey.DepChainBehavior needs to be >= 2 for this test to have correct results"))
313 Вызывает AddInfo(TEXT("Testing Chained Keys:  Base->DependentKey->RejectKey->AcceptKey"))
315 Объявляет — FPredictionKeyTestWrapper BaseKey = FPredictionKeyTestWrapper::CreateNewClientKey();
316 Объявляет — FPredictionKeyTestWrapper DependentKey = FPredictionKeyTestWrapper::CreateDependentKey(BaseKey);
317 Объявляет — FPredictionKeyTestWrapper RejectKey = FPredictionKeyTestWrapper::CreateDependentKey(DependentKey);
318 Объявляет — FPredictionKeyTestWrapper AcceptKey = FPredictionKeyTestWrapper::CreateDependentKey(RejectKey);
320 Вызывает AddInfo(TEXT("  Rejecting RejectKey."))
321 Вызывает RejectKey.Reject()
323 Вызывает TestTrue( TEXT("    RejectKey is Acknowledged."), RejectKey.GetAcknowledged())
324 Вызывает TestTrue( TEXT("    RejectKey is Rejected."), RejectKey.GetRejected())
325 Вызывает TestFalse( TEXT("    RejectKey is Accepted."), RejectKey.GetAccepted())
327 Вызывает TestTrue( TEXT("    AcceptKey is Acknowledged."), AcceptKey.GetAcknowledged())
328 Вызывает TestTrue( TEXT("    AcceptKey is Rejected."), AcceptKey.GetRejected())
329 Вызывает TestFalse( TEXT("    AcceptKey is Accepted."), AcceptKey.GetAccepted())
331 Вызывает TestFalse( TEXT("    DependentKey is Acknowledged."), DependentKey.GetAcknowledged())
332 Вызывает TestFalse( TEXT("    DependentKey is Rejected."), DependentKey.GetRejected())
333 Вызывает TestFalse( TEXT("    DependentKey is Accepted."), DependentKey.GetAccepted())
335 Вызывает TestFalse( TEXT("    BaseKey is Acknowledged."), BaseKey.GetAcknowledged())
336 Вызывает TestFalse( TEXT("    BaseKey is Rejected."), BaseKey.GetRejected())
337 Вызывает TestFalse( TEXT("    BaseKey is Accepted."), BaseKey.GetAccepted())
339 Вызывает AddInfo(TEXT("  Accepting AcceptKey (but it has already been rejected)."))
340 Вызывает AcceptKey.Accept()
342 Вызывает TestTrue( TEXT("    RejectKey is Acknowledged."), RejectKey.GetAcknowledged())
343 Вызывает TestTrue( TEXT("    RejectKey is Rejected."), RejectKey.GetRejected())
344 Вызывает TestFalse( TEXT("    RejectKey is Accepted."), RejectKey.GetAccepted())
346 Вызывает TestTrue( TEXT("    AcceptKey is Acknowledged."), AcceptKey.GetAcknowledged())
347 Вызывает TestTrue( TEXT("    AcceptKey is Rejected."), AcceptKey.GetRejected())
348 Вызывает TestFalse( TEXT("    AcceptKey is Accepted."), AcceptKey.GetAccepted())
351 Вызывает TestFalse( TEXT("    DependentKey is Acknowledged."), DependentKey.GetAcknowledged())
352 Вызывает TestFalse( TEXT("    DependentKey is Rejected."), DependentKey.GetRejected())
353 Вызывает TestFalse( TEXT("    DependentKey is Accepted."), DependentKey.GetAccepted())
355 Вызывает TestFalse( TEXT("    BaseKey is Acknowledged."), BaseKey.GetAcknowledged())
356 Вызывает TestFalse( TEXT("    BaseKey is Rejected."), BaseKey.GetRejected())
357 Вызывает TestFalse( TEXT("    BaseKey is Accepted."), BaseKey.GetAccepted())
359 Вызывает AddInfo(TEXT("  Accepting DependentKey (it should be detached from the dep chain)."))
360 Вызывает DependentKey.Accept()
362 Вызывает TestTrue( TEXT("    RejectKey is Acknowledged."), RejectKey.GetAcknowledged())
363 Вызывает TestTrue( TEXT("    RejectKey is Rejected."), RejectKey.GetRejected())
364 Вызывает TestFalse( TEXT("    RejectKey is Accepted."), RejectKey.GetAccepted())
366 Вызывает TestTrue( TEXT("    AcceptKey is Acknowledged."), AcceptKey.GetAcknowledged())
367 Вызывает TestTrue( TEXT("    AcceptKey is Rejected."), AcceptKey.GetRejected())
368 Вызывает TestFalse( TEXT("    AcceptKey is Accepted."), AcceptKey.GetAccepted())
371 Вызывает TestTrue( TEXT("    DependentKey is Acknowledged."), DependentKey.GetAcknowledged())
372 Вызывает TestFalse( TEXT("    DependentKey is Rejected."), DependentKey.GetRejected())
373 Вызывает TestTrue( TEXT("    DependentKey is Accepted."), DependentKey.GetAccepted())
375 Вызывает TestTrue( TEXT("    BaseKey is Acknowledged."), BaseKey.GetAcknowledged())
376 Вызывает TestFalse( TEXT("    BaseKey is Rejected."), BaseKey.GetRejected())
377 Вызывает TestTrue( TEXT("    BaseKey is Accepted."), BaseKey.GetAccepted())
383 Вызывает AddInfo(TEXT("Testing Chained Keys:  Base->DependentKey->RejectKey->AcceptKey"))
385 Объявляет — FPredictionKeyTestWrapper BaseKey = FPredictionKeyTestWrapper::CreateNewClientKey();
386 Объявляет — FPredictionKeyTestWrapper DependentKey = FPredictionKeyTestWrapper::CreateDependentKey(BaseKey);
387 Объявляет — FPredictionKeyTestWrapper RejectKey = FPredictionKeyTestWrapper::CreateDependentKey(DependentKey);
388 Объявляет — FPredictionKeyTestWrapper AcceptKey = FPredictionKeyTestWrapper::CreateDependentKey(RejectKey);
390 Вызывает AddInfo(TEXT("  Accepting AcceptKey."))
391 Вызывает AcceptKey.Accept()
393 Вызывает TestTrue( TEXT("    RejectKey is Acknowledged."), RejectKey.GetAcknowledged())
394 Вызывает TestFalse( TEXT("    RejectKey is Rejected."), RejectKey.GetRejected())
395 Вызывает TestTrue( TEXT("    RejectKey is Accepted."), RejectKey.GetAccepted())
397 Вызывает TestTrue( TEXT("    AcceptKey is Acknowledged."), AcceptKey.GetAcknowledged())
398 Вызывает TestFalse( TEXT("    AcceptKey is Rejected."), AcceptKey.GetRejected())
399 Вызывает TestTrue( TEXT("    AcceptKey is Accepted."), AcceptKey.GetAccepted())
401 Вызывает TestTrue( TEXT("    DependentKey is Acknowledged."), DependentKey.GetAcknowledged())
402 Вызывает TestFalse( TEXT("    DependentKey is Rejected."), DependentKey.GetRejected())
403 Вызывает TestTrue( TEXT("    DependentKey is Accepted."), DependentKey.GetAccepted())
405 Вызывает TestTrue( TEXT("    BaseKey is Acknowledged."), BaseKey.GetAcknowledged())
406 Вызывает TestFalse( TEXT("    BaseKey is Rejected."), BaseKey.GetRejected())
407 Вызывает TestTrue( TEXT("    BaseKey is Accepted."), BaseKey.GetAccepted())
409 Вызывает AddInfo(TEXT("  Rejecting RejectKey (but it has already been accepted)."))
410 Вызывает RejectKey.Reject()
412 Вызывает TestTrue( TEXT("    RejectKey is Acknowledged."), RejectKey.GetAcknowledged())
413 Вызывает TestFalse( TEXT("    RejectKey is Rejected."), RejectKey.GetRejected())
414 Вызывает TestTrue( TEXT("    RejectKey is Accepted."), RejectKey.GetAccepted())
416 Вызывает TestTrue( TEXT("    AcceptKey is Acknowledged."), AcceptKey.GetAcknowledged())
417 Вызывает TestFalse( TEXT("    AcceptKey is Rejected."), AcceptKey.GetRejected())
418 Вызывает TestTrue( TEXT("    AcceptKey is Accepted."), AcceptKey.GetAccepted())
420 Вызывает TestTrue( TEXT("    DependentKey is Acknowledged."), DependentKey.GetAcknowledged())
421 Вызывает TestFalse( TEXT("    DependentKey is Rejected."), DependentKey.GetRejected())
422 Вызывает TestTrue( TEXT("    DependentKey is Accepted."), DependentKey.GetAccepted())
424 Вызывает TestTrue( TEXT("    BaseKey is Acknowledged."), BaseKey.GetAcknowledged())
425 Вызывает TestFalse( TEXT("    BaseKey is Rejected."), BaseKey.GetRejected())
426 Вызывает TestTrue( TEXT("    BaseKey is Accepted."), BaseKey.GetAccepted())
429 Возвращает true
```

<a id="sym-615536"></a>

## FGameplayPredictionKeyTest_ScopedPredictionsTest::RunTest

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Tests/PredictionKeyTests.cpp, строка 432 · function

```
bool FGameplayPredictionKeyTest_ScopedPredictionsTest::RunTest(const FString & Parameters)
```

AST · строки 432–532

```
435 Объявляет — FTestWorldWrapper WorldWrapper;
436 Вызывает WorldWrapper.CreateTestWorld(EWorldType::Game)
437 Объявляет — UWorld* World = WorldWrapper.GetTestWorld();
439 Если (!World)
441   Возвращает false
444 Вызывает WorldWrapper.BeginPlayInTestWorld()
447 Объявляет — TStrongObjectPtr<AAbilitySystemTestPawn> SourceActor{ World->SpawnActor<AAbilitySystemTestPawn>() };
448 Объявляет — TStrongObjectPtr<APlayerController> SourceController{ World->SpawnActor<APlayerController>() };
449 Если (!SourceActor || !SourceController)
451   Вызывает AddError(TEXT("Could not Spawn SourceActor or SourceController"))
452   Возвращает false
455 Вызывает SourceController->Possess(SourceActor.Get())
456 Объявляет — UAbilitySystemComponent* SourceASC = SourceActor->GetAbilitySystemComponent();
457 Если (!TestNotNull(TEXT("Could Not Obtain AbilitySystemComponent"), SourceASC))
459   Возвращает false
463 Вызывает SourceActor->SetRole(ENetRole::ROLE_SimulatedProxy)
464 Вызывает SourceController->SetRole(ENetRole::ROLE_AutonomousProxy)
465 Вызывает SourceASC->InitAbilityActorInfo(SourceController.Get(), SourceActor.Get())
466 Вызывает SourceASC->CacheIsNetSimulated()
469 Вызывает AddInfo(TEXT("Initial State"))
470 Вызывает TestFalse(TEXT("  CanPredict"), SourceASC->CanPredict())
471 Вызывает TestFalse(TEXT("  ScopedPredictionKey IsValid"), SourceASC->GetPredictionKeyForNewAction().IsValidKey())
474 Вызывает AddInfo(TEXT("Starting Main Prediction Window"))
476 Объявляет — FScopedPredictionWindow ScopedPrediction(SourceASC);
477 Вызывает TestTrue( TEXT("  CanPredict"), SourceASC->CanPredict())
478 Вызывает TestTrue( TEXT("  ScopedPredictionKey IsValid"), SourceASC->GetPredictionKeyForNewAction().IsValidKey())
479 Вызывает TestTrue( TEXT("  ScopedPredictionKey IsLocalClientKey"), SourceASC->GetPredictionKeyForNewAction().IsLocalClientKey())
480 Вызывает TestFalse( TEXT("  ScopedPredictionKey IsServerInitiatedKey"), SourceASC->GetPredictionKeyForNewAction().IsServerInitiatedKey())
482 Вызывает AddInfo(TEXT("  Discard Prediction Window (SilentlyDrop)"))
484 Объявляет — FPredictionKeyTestWrapper DiscardPredictionKey;
486 Объявляет — FScopedDiscardPredictions ScopedDiscardPredictions(SourceASC, EGasPredictionKeyResult::SilentlyDrop);
487 Записывает в DiscardPredictionKey значение FPredictionKeyTestWrapper::CopyFromASC(SourceASC)
489 Вызывает TestFalse(TEXT("    DiscardPredictionKey Acknowledged"), DiscardPredictionKey.GetAcknowledged())
490 Вызывает TestFalse(TEXT("    DiscardPredictionKey Accepted"), DiscardPredictionKey.GetAccepted())
491 Вызывает TestFalse(TEXT("    DiscardPredictionKey Rejected"), DiscardPredictionKey.GetRejected())
493 Вызывает DiscardPredictionKey.Discard()
496 Вызывает AddInfo(TEXT("  Discard Prediction Window (Auto-Accept)"))
498 Объявляет — FPredictionKeyTestWrapper DiscardPredictionKey;
500 Объявляет — FScopedDiscardPredictions ScopedDiscardPredictions(SourceASC, EGasPredictionKeyResult::Accept);
501 Записывает в DiscardPredictionKey значение FPredictionKeyTestWrapper::CopyFromASC(SourceASC)
503 Вызывает TestTrue( TEXT("    DiscardPredictionKey Acknowledged"), DiscardPredictionKey.GetAcknowledged())
504 Вызывает TestTrue( TEXT("    DiscardPredictionKey Accepted"), DiscardPredictionKey.GetAccepted())
505 Вызывает TestFalse( TEXT("    DiscardPredictionKey Rejected"), DiscardPredictionKey.GetRejected())
508 Вызывает AddInfo(TEXT("  Discard Prediction Window (Auto-Reject)"))
510 Объявляет — FPredictionKeyTestWrapper DiscardPredictionKey;
512 Объявляет — FScopedDiscardPredictions ScopedDiscardPredictions(SourceASC, EGasPredictionKeyResult::Reject);
513 Записывает в DiscardPredictionKey значение FPredictionKeyTestWrapper::CopyFromASC(SourceASC)
515 Вызывает TestTrue( TEXT("    DiscardPredictionKey Acknowledged"), DiscardPredictionKey.GetAcknowledged())
516 Вызывает TestFalse( TEXT("    DiscardPredictionKey Accepted"), DiscardPredictionKey.GetAccepted())
517 Вызывает TestTrue( TEXT("    DiscardPredictionKey Rejected"), DiscardPredictionKey.GetRejected())
521 Вызывает TestTrue( TEXT("  CanPredict"), SourceASC->CanPredict())
522 Вызывает TestTrue( TEXT("  ScopedPredictionKey IsValid"), SourceASC->GetPredictionKeyForNewAction().IsValidKey())
523 Вызывает TestTrue( TEXT("  ScopedPredictionKey IsLocalClientKey"), SourceASC->GetPredictionKeyForNewAction().IsLocalClientKey())
524 Вызывает TestFalse( TEXT("  ScopedPredictionKey IsServerInitiatedKey"), SourceASC->GetPredictionKeyForNewAction().IsServerInitiatedKey())
526 Вызывает AddInfo(TEXT("Ending Main Prediction Window"))
527 Вызывает TestFalse(TEXT("  CanPredict"), SourceASC->CanPredict())
528 Вызывает TestFalse(TEXT("  ScopedPredictionKey IsValid"), SourceASC->GetPredictionKeyForNewAction().IsValidKey())
530 Вызывает WorldWrapper.ForwardErrorMessages(this)
531 Возвращает !HasAnyErrors()
```

<a id="sym-615537"></a>

## UTickableAttributeSetInterface::UTickableAttributeSetInterface

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/TickableAttributeSetInterface.cpp, строка 7 · function

```
UTickableAttributeSetInterface::UTickableAttributeSetInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-615538"></a>

## UAbilityAsync::Cancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync.h, строка 27 · prototype

```
UE_API void UAbilityAsync::Cancel()
```

[Разбор связанной реализации](symbols-0613.md#sym-612897)

<a id="sym-615539"></a>

## UAbilityAsync::EndAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync.h, строка 31 · prototype

```
UE_API void UAbilityAsync::EndAction()
```

[Разбор связанной реализации](symbols-0613.md#sym-612898)

Комментарий исходника

```
Explicitly end the action, will disable any callbacks and allow action to be destroyed
```

<a id="sym-615540"></a>

## UAbilityAsync::ShouldBroadcastDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync.h, строка 34 · prototype

```
UE_API bool UAbilityAsync::ShouldBroadcastDelegates() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612899)

Комментарий исходника

```
This should be called prior to broadcasting delegates back into the event graph, this ensures the action and ability system component are still valid
```

<a id="sym-615541"></a>

## UAbilityAsync::GetAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync.h, строка 37 · prototype

```
UE_API UAbilitySystemComponent * UAbilityAsync::GetAbilitySystemComponent() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612900)

Комментарий исходника

```
Returns the ability system component this action is bound to
```

<a id="sym-615542"></a>

## UAbilityAsync::SetAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync.h, строка 40 · prototype

```
UE_API void UAbilityAsync::SetAbilitySystemComponent(UAbilitySystemComponent * InAbilitySystemComponent)
```

[Разбор связанной реализации](symbols-0613.md#sym-612901)

Комментарий исходника

```
Sets the bound component
```

<a id="sym-615543"></a>

## UAbilityAsync::SetAbilityActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync.h, строка 43 · prototype

```
UE_API void UAbilityAsync::SetAbilityActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0613.md#sym-612902)

Комментарий исходника

```
Sets the bound component by searching actor for one
```

<a id="sym-615544"></a>

## UAbilityAsync_WaitAttributeChanged::WaitForAttributeChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitAttributeChanged.h, строка 27 · prototype

```
UE_API UAbilityAsync_WaitAttributeChanged * UAbilityAsync_WaitAttributeChanged::WaitForAttributeChanged(AActor * TargetActor,FGameplayAttribute Attribute,bool OnlyTriggerOnce=false)
```

[Разбор связанной реализации](symbols-0613.md#sym-612903)

Комментарий исходника

```
Wait until the specified gameplay attribute is changed on a target ability system component
It will keep listening as long as OnlyTriggerOnce = false
If used in an ability graph, this async action will wait even after activation ends. It's recommended to use WaitForAttributeChange instead.
```

<a id="sym-615545"></a>

## UAbilityAsync_WaitAttributeChanged::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitAttributeChanged.h, строка 29 · prototype

```
UAbilityAsync_WaitAttributeChanged::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FAsyncWaitAttributeChangedDelegate,FGameplayAttribute,Attribute,float,NewValue,float,OldValue)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FAsyncWaitAttributeChangedDelegate,FGameplayAttribute,Attribute,float,NewValue,float,OldValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-615546"></a>

## UAbilityAsync_WaitAttributeChanged::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitAttributeChanged.h, строка 35 · prototype

```
UE_API void UAbilityAsync_WaitAttributeChanged::Activate()
```

[Разбор связанной реализации](symbols-0613.md#sym-612904)

<a id="sym-615547"></a>

## UAbilityAsync_WaitAttributeChanged::EndAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitAttributeChanged.h, строка 36 · prototype

```
UE_API void UAbilityAsync_WaitAttributeChanged::EndAction()
```

[Разбор связанной реализации](symbols-0613.md#sym-612906)

<a id="sym-615548"></a>

## UAbilityAsync_WaitAttributeChanged::OnAttributeChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitAttributeChanged.h, строка 38 · prototype

```
UE_API void UAbilityAsync_WaitAttributeChanged::OnAttributeChanged(const FOnAttributeChangeData & ChangeData)
```

[Разбор связанной реализации](symbols-0613.md#sym-612905)

<a id="sym-615549"></a>

## UAbilityAsync_WaitGameplayEffectApplied::WaitGameplayEffectAppliedToActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayEffectApplied.h, строка 41 · prototype

```
UE_API UAbilityAsync_WaitGameplayEffectApplied * UAbilityAsync_WaitGameplayEffectApplied::WaitGameplayEffectAppliedToActor(AActor * TargetActor,const FGameplayTargetDataFilterHandle SourceFilter,FGameplayTagRequirements SourceTagRequirements,FGameplayTagRequirements TargetTagRequirements,FGameplayTagRequirements AssetTagRequirements,FGameplayTagRequirements GrantedTagRequirements,bool TriggerOnce=false,bool ListenForPeriodicEffect=false)
```

[Разбор связанной реализации](symbols-0613.md#sym-612907)

Комментарий исходника

```
Wait until a GameplayEffect is applied to a target actor.

@param TargetActor The actor on which to listen for a GameplayEffect being applied to it
@param SourceFilter Actor filter for the source actor applying this effect that must be passed to trigger this task
@param SourceTagRequirements Gameplay tag requirements for the source actor applying this effect
@param TargetTagRequirements Gameplay tag requirements for the target actor receiving this effect (self in this case)
@param AssetTagRequirements Requirements for the asset tags of the applied effect: 'Tags this Effect Has' on the GameplayEffect class
@param GrantedTagRequirements Requirements for the tags granted by the applied effect: 'Grant Tags to Target Actor' on the GameplayEffect class
@param TriggerOnce If TriggerOnce is true, this task will only return one time. Otherwise it will return everytime a GE is applied that meets the requirements over the life of the ability.
@param OptionalExternalOwner Can be used to run this task on someone else (not the owner of the ability). By default you can leave this empty.
@param ListenForPeriodicEffects Whether to also fire on periodic ticks of the applied effect
```

<a id="sym-615550"></a>

## UAbilityAsync_WaitGameplayEffectApplied::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayEffectApplied.h, строка 43 · prototype

```
UAbilityAsync_WaitGameplayEffectApplied::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FOnAppliedDelegate,AActor *,Source,FGameplayEffectSpecHandle,SpecHandle,FActiveGameplayEffectHandle,ActiveHandle)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAppliedDelegate,AActor *,Source,FGameplayEffectSpecHandle,SpecHandle,FActiveGameplayEffectHandle,ActiveHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-615551"></a>

## UAbilityAsync_WaitGameplayEffectApplied::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayEffectApplied.h, строка 48 · prototype

```
UE_API void UAbilityAsync_WaitGameplayEffectApplied::Activate()
```

[Разбор связанной реализации](symbols-0613.md#sym-612908)

<a id="sym-615552"></a>

## UAbilityAsync_WaitGameplayEffectApplied::EndAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayEffectApplied.h, строка 49 · prototype

```
UE_API void UAbilityAsync_WaitGameplayEffectApplied::EndAction()
```

[Разбор связанной реализации](symbols-0613.md#sym-612910)

<a id="sym-615553"></a>

## UAbilityAsync_WaitGameplayEffectApplied::GetBroadcastingEffectStackString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayEffectApplied.h, строка 51 · prototype

```
UE_API FString UAbilityAsync_WaitGameplayEffectApplied::GetBroadcastingEffectStackString() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612911)

<a id="sym-615554"></a>

## UAbilityAsync_WaitGameplayEffectApplied::OnApplyGameplayEffectCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayEffectApplied.h, строка 53 · prototype

```
UE_API void UAbilityAsync_WaitGameplayEffectApplied::OnApplyGameplayEffectCallback(UAbilitySystemComponent * Target,const FGameplayEffectSpec & SpecApplied,FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0613.md#sym-612909)

<a id="sym-615555"></a>

## UAbilityAsync_WaitGameplayEvent::WaitGameplayEventToActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayEvent.h, строка 27 · prototype

```
UE_API UAbilityAsync_WaitGameplayEvent * UAbilityAsync_WaitGameplayEvent::WaitGameplayEventToActor(AActor * TargetActor,FGameplayTag EventTag,bool OnlyTriggerOnce=false,bool OnlyMatchExact=true)
```

[Разбор связанной реализации](symbols-0613.md#sym-612912)

Комментарий исходника

```
Wait until the specified gameplay tag event is triggered on a target ability system component
It will keep listening as long as OnlyTriggerOnce = false
If OnlyMatchExact = false it will trigger for nested tags
If used in an ability graph, this async action will wait even after activation ends. It's recommended to use WaitGameplayEvent instead.
```

<a id="sym-615556"></a>

## UAbilityAsync_WaitGameplayEvent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayEvent.h, строка 29 · prototype

```
UAbilityAsync_WaitGameplayEvent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FEventReceivedDelegate,FGameplayEventData,Payload)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FEventReceivedDelegate,FGameplayEventData,Payload). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-615557"></a>

## UAbilityAsync_WaitGameplayEvent::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayEvent.h, строка 35 · prototype

```
UE_API void UAbilityAsync_WaitGameplayEvent::Activate()
```

[Разбор связанной реализации](symbols-0613.md#sym-612913)

<a id="sym-615558"></a>

## UAbilityAsync_WaitGameplayEvent::EndAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayEvent.h, строка 36 · prototype

```
UE_API void UAbilityAsync_WaitGameplayEvent::EndAction()
```

[Разбор связанной реализации](symbols-0613.md#sym-612916)

<a id="sym-615559"></a>

## UAbilityAsync_WaitGameplayEvent::GameplayEventCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayEvent.h, строка 38 · prototype

```
UE_API void UAbilityAsync_WaitGameplayEvent::GameplayEventCallback(const FGameplayEventData * Payload)
```

[Разбор связанной реализации](symbols-0613.md#sym-612914)

<a id="sym-615560"></a>

## UAbilityAsync_WaitGameplayEvent::GameplayEventContainerCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayEvent.h, строка 39 · prototype

```
UE_API void UAbilityAsync_WaitGameplayEvent::GameplayEventContainerCallback(FGameplayTag MatchingTag,const FGameplayEventData * Payload)
```

[Разбор связанной реализации](symbols-0613.md#sym-612915)

<a id="sym-615561"></a>

## UAbilityAsync_WaitGameplayTag::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTag.h, строка 20 · prototype

```
UAbilityAsync_WaitGameplayTag::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FAsyncWaitGameplayTagDelegate)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FAsyncWaitGameplayTagDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-615562"></a>

## UAbilityAsync_WaitGameplayTag::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTag.h, строка 22 · prototype

```
UE_API void UAbilityAsync_WaitGameplayTag::Activate()
```

[Разбор связанной реализации](symbols-0613.md#sym-612917)

<a id="sym-615563"></a>

## UAbilityAsync_WaitGameplayTag::EndAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTag.h, строка 23 · prototype

```
UE_API void UAbilityAsync_WaitGameplayTag::EndAction()
```

[Разбор связанной реализации](symbols-0613.md#sym-612920)

<a id="sym-615564"></a>

## UAbilityAsync_WaitGameplayTag::GameplayTagCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTag.h, строка 25 · prototype

```
UE_API void UAbilityAsync_WaitGameplayTag::GameplayTagCallback(const FGameplayTag Tag,int32 NewCount)
```

[Разбор связанной реализации](symbols-0613.md#sym-612918)

<a id="sym-615565"></a>

## UAbilityAsync_WaitGameplayTag::BroadcastDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTag.h, строка 26 · prototype

```
UE_API void UAbilityAsync_WaitGameplayTag::BroadcastDelegate()
```

[Разбор связанной реализации](symbols-0613.md#sym-612919)

<a id="sym-615566"></a>

## UAbilityAsync_WaitGameplayTagAdded::WaitGameplayTagAddToActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTag.h, строка 50 · prototype

```
UE_API UAbilityAsync_WaitGameplayTagAdded * UAbilityAsync_WaitGameplayTagAdded::WaitGameplayTagAddToActor(AActor * TargetActor,FGameplayTag Tag,bool OnlyTriggerOnce=false)
```

[Разбор связанной реализации](symbols-0613.md#sym-612921)

Комментарий исходника

```
Wait until the specified gameplay tag is Added to Target Actor's ability component
If the tag is already present when this task is started, it will immediately broadcast the Added event. It will keep listening as long as OnlyTriggerOnce = false.
If used in an ability graph, this async action will wait even after activation ends. It's recommended to use WaitGameplayTagAdd instead.
```

<a id="sym-615567"></a>

## UAbilityAsync_WaitGameplayTagAdded::BroadcastDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTag.h, строка 52 · prototype

```
UE_API void UAbilityAsync_WaitGameplayTagAdded::BroadcastDelegate()
```

[Разбор связанной реализации](symbols-0613.md#sym-612922)

<a id="sym-615568"></a>

## UAbilityAsync_WaitGameplayTagRemoved::WaitGameplayTagRemoveFromActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTag.h, строка 70 · prototype

```
UE_API UAbilityAsync_WaitGameplayTagRemoved * UAbilityAsync_WaitGameplayTagRemoved::WaitGameplayTagRemoveFromActor(AActor * TargetActor,FGameplayTag Tag,bool OnlyTriggerOnce=false)
```

[Разбор связанной реализации](symbols-0613.md#sym-612923)

Комментарий исходника

```
Wait until the specified gameplay tag is Removed from Target Actor's ability component
If the tag is not present when this task is started, it will immediately broadcast the Removed event. It will keep listening as long as OnlyTriggerOnce = false.
If used in an ability graph, this async action will wait even after activation ends. It's recommended to use WaitGameplayTagRemove instead.
```

<a id="sym-615569"></a>

## UAbilityAsync_WaitGameplayTagRemoved::BroadcastDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTag.h, строка 72 · prototype

```
UE_API void UAbilityAsync_WaitGameplayTagRemoved::BroadcastDelegate()
```

[Разбор связанной реализации](symbols-0613.md#sym-612924)

<a id="sym-615570"></a>

## UAbilityAsync_WaitGameplayTagCountChanged::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTagCountChanged.h, строка 15 · prototype

```
UAbilityAsync_WaitGameplayTagCountChanged::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FAsyncWaitGameplayTagCountDelegate,int32,TagCount)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FAsyncWaitGameplayTagCountDelegate,int32,TagCount). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-615571"></a>

## UAbilityAsync_WaitGameplayTagCountChanged::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTagCountChanged.h, строка 17 · prototype

```
UE_API void UAbilityAsync_WaitGameplayTagCountChanged::Activate()
```

[Разбор связанной реализации](symbols-0613.md#sym-612925)

<a id="sym-615572"></a>

## UAbilityAsync_WaitGameplayTagCountChanged::EndAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTagCountChanged.h, строка 18 · prototype

```
UE_API void UAbilityAsync_WaitGameplayTagCountChanged::EndAction()
```

[Разбор связанной реализации](symbols-0613.md#sym-612926)

<a id="sym-615573"></a>

## UAbilityAsync_WaitGameplayTagCountChanged::GameplayTagCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTagCountChanged.h, строка 20 · prototype

```
UE_API void UAbilityAsync_WaitGameplayTagCountChanged::GameplayTagCallback(const FGameplayTag Tag,int32 NewCount)
```

[Разбор связанной реализации](symbols-0613.md#sym-612927)

<a id="sym-615574"></a>

## UAbilityAsync_WaitGameplayTagCountChanged::WaitGameplayTagCountChangedOnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTagCountChanged.h, строка 34 · prototype

```
UE_API UAbilityAsync_WaitGameplayTagCountChanged * UAbilityAsync_WaitGameplayTagCountChanged::WaitGameplayTagCountChangedOnActor(AActor * TargetActor,FGameplayTag Tag)
```

[Разбор связанной реализации](symbols-0613.md#sym-612928)

Комментарий исходника

```
Wait until the specified gameplay tag count changes on Target Actor's ability component
If used in an ability graph, this async action will wait even after activation ends. It's recommended to use WaitGameplayTagCountChange instead.
```

<a id="sym-615575"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTagQuery.h, строка 13 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FAsyncWaitGameplayTagQueryDelegate)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FAsyncWaitGameplayTagQueryDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-615576"></a>

## UAbilityAsync_WaitGameplayTagQuery::WaitGameplayTagQueryOnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTagQuery.h, строка 33 · prototype

```
UE_API UAbilityAsync_WaitGameplayTagQuery * UAbilityAsync_WaitGameplayTagQuery::WaitGameplayTagQueryOnActor(AActor * TargetActor,const FGameplayTagQuery TagQuery,const EWaitGameplayTagQueryTriggerCondition TriggerCondition=EWaitGameplayTagQueryTriggerCondition::WhenTrue,const bool bOnlyTriggerOnce=false)
```

[Разбор связанной реализации](symbols-0613.md#sym-612929)

Комментарий исходника

```
Wait until the given gameplay tag query has become true or false, based on TriggerCondition, looking at the target actors ASC.
 If the the tag query already satisfies the TriggerCondition when this task is started, it will immediately broadcast the Triggered
 event. It will keep listening as long as bOnlyTriggerOnce = false.
 If used in an ability graph, this async action will wait even after activation ends. It's recommended to use WaitGameplayTagQuery instead.
```

<a id="sym-615577"></a>

## UAbilityAsync_WaitGameplayTagQuery::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTagQuery.h, строка 39 · prototype

```
UE_API void UAbilityAsync_WaitGameplayTagQuery::Activate()
```

[Разбор связанной реализации](symbols-0613.md#sym-612930)

Комментарий исходника

```
Activates this AbilityAsync node.
```

<a id="sym-615578"></a>

## UAbilityAsync_WaitGameplayTagQuery::EndAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTagQuery.h, строка 43 · prototype

```
UE_API void UAbilityAsync_WaitGameplayTagQuery::EndAction()
```

[Разбор связанной реализации](symbols-0613.md#sym-612931)

Комментарий исходника

```
Ends this AbilityAsync node, unregistering all tag changed delagates.
```

<a id="sym-615579"></a>

## UAbilityAsync_WaitGameplayTagQuery::ShouldBroadcastDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTagQuery.h, строка 46 · prototype

```
UE_API bool UAbilityAsync_WaitGameplayTagQuery::ShouldBroadcastDelegates() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612932)

Комментарий исходника

```
Returns if this AbilityAsync node should currently broadcast it's delegates.
```

<a id="sym-615580"></a>

## UAbilityAsync_WaitGameplayTagQuery::UpdateTargetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTagQuery.h, строка 49 · prototype

```
UE_API void UAbilityAsync_WaitGameplayTagQuery::UpdateTargetTags(const FGameplayTag Tag,int32 NewCount)
```

[Разбор связанной реализации](symbols-0613.md#sym-612933)

Комментарий исходника

```
This will update the tags in the TargetTags container to reflect that tags that are on the target ASC.
```

<a id="sym-615581"></a>

## UAbilityAsync_WaitGameplayTagQuery::EvaluateTagQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Async/AbilityAsync_WaitGameplayTagQuery.h, строка 52 · prototype

```
UE_API void UAbilityAsync_WaitGameplayTagQuery::EvaluateTagQuery()
```

[Разбор связанной реализации](symbols-0613.md#sym-612934)

Комментарий исходника

```
This will evaluate the TargetTags using the given TagQuery, executing the Trigger delegate if needed.
```

<a id="sym-615582"></a>

## FScopedCanActivateAbilityLogEnabler::FScopedCanActivateAbilityLogEnabler

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 29 · function

```
FScopedCanActivateAbilityLogEnabler::FScopedCanActivateAbilityLogEnabler()
```

AST · строки 29–29

```
29 Операция — ++LogEnablerCounter
```

<a id="sym-615583"></a>

## FScopedCanActivateAbilityLogEnabler::~FScopedCanActivateAbilityLogEnabler

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 31 · function

```
FScopedCanActivateAbilityLogEnabler::~FScopedCanActivateAbilityLogEnabler()
```

AST · строки 31–31

```
31 Операция — --LogEnablerCounter
```

<a id="sym-615584"></a>

## FScopedCanActivateAbilityLogEnabler::IsLoggingEnabled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 33 · function

```
bool FScopedCanActivateAbilityLogEnabler::IsLoggingEnabled()
```

Результат определяет оператор > для левого операнда LogEnablerCounter и правого операнда 0.

AST · строки 33–33

```
33 Возвращает LogEnablerCounter > 0
```

<a id="sym-615585"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 78 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGameplayAbilityEnded,UGameplayAbility *)
```

Явное объявление · строки 78–78

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGameplayAbilityEnded,UGameplayAbility *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-615586"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 81 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnGameplayAbilityCancelled)
```

Явное объявление · строки 81–81

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGameplayAbilityCancelled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-615587"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 84 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGameplayAbilityStateEnded,FName)
```

Явное объявление · строки 84–84

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGameplayAbilityStateEnded,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-615588"></a>

## DECLARE_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 87 · prototype

```
DECLARE_DELEGATE(FPostLockDelegate)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (FPostLockDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-615589"></a>

## UGameplayAbility::GetInstancingPolicy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 128 · prototype

```
UE_API EGameplayAbilityInstancingPolicy::Type UGameplayAbility::GetInstancingPolicy() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612937)

Комментарий исходника

```
Returns how the ability is instanced when executed. This limits what an ability can do in its implementation.
```

<a id="sym-615590"></a>

## UGameplayAbility::GetReplicationPolicy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 131 · function

```
EGameplayAbilityReplicationPolicy::Type UGameplayAbility::GetReplicationPolicy() const
```

AST · строки 131–134

```
133 Возвращает ReplicationPolicy
```

<a id="sym-615591"></a>

## UGameplayAbility::GetNetExecutionPolicy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 137 · function

```
EGameplayAbilityNetExecutionPolicy::Type UGameplayAbility::GetNetExecutionPolicy() const
```

AST · строки 137–140

```
139 Возвращает NetExecutionPolicy
```

<a id="sym-615592"></a>

## UGameplayAbility::GetNetSecurityPolicy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 143 · function

```
EGameplayAbilityNetSecurityPolicy::Type UGameplayAbility::GetNetSecurityPolicy() const
```

AST · строки 143–146

```
145 Возвращает NetSecurityPolicy
```

<a id="sym-615593"></a>

## UGameplayAbility::GetActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 150 · prototype

```
UE_API FGameplayAbilityActorInfo UGameplayAbility::GetActorInfo() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612980)

Комментарий исходника

```
Returns the actor info associated with this ability, has cached pointers to useful objects
```

<a id="sym-615594"></a>

## UGameplayAbility::GetOwningActorFromActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 154 · prototype

```
UE_API AActor * UGameplayAbility::GetOwningActorFromActorInfo() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612981)

Комментарий исходника

```
Returns the actor that owns this ability, which may not have a physical location
```

<a id="sym-615595"></a>

## UGameplayAbility::GetAvatarActorFromActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 158 · prototype

```
UE_API AActor * UGameplayAbility::GetAvatarActorFromActorInfo() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612982)

Комментарий исходника

```
Returns the physical actor that is executing this ability. May be null
```

<a id="sym-615596"></a>

## UGameplayAbility::GetOwningComponentFromActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 162 · prototype

```
UE_API USkeletalMeshComponent * UGameplayAbility::GetOwningComponentFromActorInfo() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612983)

Комментарий исходника

```
Convenience method for abilities to get skeletal mesh component - useful for aiming abilities
```

<a id="sym-615597"></a>

## UGameplayAbility::GetAbilitySystemComponentFromActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 166 · prototype

```
UE_API UAbilitySystemComponent * UGameplayAbility::GetAbilitySystemComponentFromActorInfo() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612984)

Комментарий исходника

```
Returns the AbilitySystemComponent that is activating this ability
```

<a id="sym-615598"></a>

## UGameplayAbility::GetAbilitySystemComponentFromActorInfo_Checked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 169 · prototype

```
UE_API UAbilitySystemComponent * UGameplayAbility::GetAbilitySystemComponentFromActorInfo_Checked() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612985)

<a id="sym-615599"></a>

## UGameplayAbility::GetAbilitySystemComponentFromActorInfo_Ensured

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 170 · prototype

```
UE_API UAbilitySystemComponent * UGameplayAbility::GetAbilitySystemComponentFromActorInfo_Ensured() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612986)

<a id="sym-615600"></a>

## UGameplayAbility::GetAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 173 · prototype

```
UE_API const FGameplayTagContainer & UGameplayAbility::GetAssetTags() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612987)

Комментарий исходника

```
The ability is considered to have these tags.
```

<a id="sym-615601"></a>

## UGameplayAbility::GetCurrentActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 176 · prototype

```
UE_API const FGameplayAbilityActorInfo * UGameplayAbility::GetCurrentActorInfo() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612989)

Комментарий исходника

```
Gets the current actor info bound to this ability - can only be called on instanced abilities.
```

<a id="sym-615602"></a>

## UGameplayAbility::GetCurrentActivationInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 179 · prototype

```
UE_API FGameplayAbilityActivationInfo UGameplayAbility::GetCurrentActivationInfo() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612990)

Комментарий исходника

```
Gets the current activation info bound to this ability - can only be called on instanced abilities.
```

<a id="sym-615603"></a>

## UGameplayAbility::GetCurrentActivationInfoRef

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 182 · function

```
FGameplayAbilityActivationInfo & UGameplayAbility::GetCurrentActivationInfoRef()
```

Границы Ctags · строки 182–186

```
184 Вызывает checkf(IsInstantiated(), TEXT("%s: GetCurrentActivationInfoRef cannot be called on a non-instanced ability. Check the instancing policy."), *GetPathName())
185 Возвращает CurrentActivationInfo
```

<a id="sym-615604"></a>

## UGameplayAbility::GetCurrentAbilitySpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 189 · prototype

```
UE_API FGameplayAbilitySpecHandle UGameplayAbility::GetCurrentAbilitySpecHandle() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612991)

Комментарий исходника

```
Gets the current AbilitySpecHandle- can only be called on instanced abilities.
```

<a id="sym-615605"></a>

## UGameplayAbility::GetCurrentAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 192 · prototype

```
UE_API FGameplayAbilitySpec * UGameplayAbility::GetCurrentAbilitySpec() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613031)

Комментарий исходника

```
Retrieves the actual AbilitySpec for this ability. Can only be called on instanced abilities.
```

<a id="sym-615606"></a>

## UGameplayAbility::GetGrantedByEffectContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 196 · prototype

```
UE_API FGameplayEffectContextHandle UGameplayAbility::GetGrantedByEffectContext() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613032)

Комментарий исходника

```
Retrieves the EffectContext of the GameplayEffect that granted this ability. Can only be called on instanced abilities.
```

<a id="sym-615607"></a>

## UGameplayAbility::GetContextFromOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 200 · prototype

```
UE_API FGameplayEffectContextHandle UGameplayAbility::GetContextFromOwner(FGameplayAbilityTargetDataHandle OptionalTargetData) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613027)

Комментарий исходника

```
Generates a GameplayEffectContextHandle from our owner and an optional TargetData.
```

<a id="sym-615608"></a>

## UGameplayAbility::MakeEffectContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 203 · prototype

```
UE_API FGameplayEffectContextHandle UGameplayAbility::MakeEffectContext(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613037)

Комментарий исходника

```
Returns an effect context, given a specified actor info
```

<a id="sym-615609"></a>

## UGameplayAbility::MakeOutgoingGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 207 · prototype

```
UE_API FGameplayEffectSpecHandle UGameplayAbility::MakeOutgoingGameplayEffectSpec(TSubclassOf<UGameplayEffect> GameplayEffectClass,float Level=1.f) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612992)

Комментарий исходника

```
Convenience method for abilities to get outgoing gameplay effect specs (for example, to pass on to projectiles to apply to whoever they hit)
```

<a id="sym-615610"></a>

## UGameplayAbility::MakeOutgoingGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 210 · prototype

```
UE_API FGameplayEffectSpecHandle UGameplayAbility::MakeOutgoingGameplayEffectSpec(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,TSubclassOf<UGameplayEffect> GameplayEffectClass,float Level=1.f) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612993)

Комментарий исходника

```
Native version of above function
```

<a id="sym-615611"></a>

## UGameplayAbility::ApplyAbilityTagsToGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 213 · prototype

```
UE_API void UGameplayAbility::ApplyAbilityTagsToGameplayEffectSpec(FGameplayEffectSpec & Spec,FGameplayAbilitySpec * AbilitySpec) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612994)

Комментарий исходника

```
Add the Ability's tags to the given GameplayEffectSpec. This is likely to be overridden per project.
```

<a id="sym-615612"></a>

## UGameplayAbility::IsActive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 216 · prototype

```
UE_API bool UGameplayAbility::IsActive() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612943)

Комментарий исходника

```
Returns true if the ability is currently active
```

<a id="sym-615613"></a>

## UGameplayAbility::IsTriggered

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 219 · prototype

```
UE_API bool UGameplayAbility::IsTriggered() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613038)

Комментарий исходника

```
Is this ability triggered from TriggerData (or is it triggered explicitly through input/game code)
```

<a id="sym-615614"></a>

## UGameplayAbility::IsPredictingClient

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 222 · prototype

```
UE_API bool UGameplayAbility::IsPredictingClient() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613039)

Комментарий исходника

```
Is this ability running on a a predicting client, this is false in single player
```

<a id="sym-615615"></a>

## UGameplayAbility::IsForRemoteClient

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 225 · prototype

```
UE_API bool UGameplayAbility::IsForRemoteClient() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613040)

Комментарий исходника

```
True if this is on the server and is being executed for a non-local player, false in single player
```

<a id="sym-615616"></a>

## UGameplayAbility::IsLocallyControlled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 229 · prototype

```
UE_API bool UGameplayAbility::IsLocallyControlled() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613041)

Комментарий исходника

```
True if the owning actor is locally controlled, true in single player
```

<a id="sym-615617"></a>

## UGameplayAbility::HasAuthority

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 232 · prototype

```
UE_API bool UGameplayAbility::HasAuthority(const FGameplayAbilityActivationInfo * ActivationInfo) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613042)

Комментарий исходника

```
True if this is the server or single player
```

<a id="sym-615618"></a>

## UGameplayAbility::K2_HasAuthority

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 235 · prototype

```
UE_API bool UGameplayAbility::K2_HasAuthority() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613043)

<a id="sym-615619"></a>

## UGameplayAbility::HasAuthorityOrPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 238 · prototype

```
UE_API bool UGameplayAbility::HasAuthorityOrPredictionKey(const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo * ActivationInfo) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613044)

Комментарий исходника

```
True if we are authority or we have a valid prediciton key that is expected to work
```

<a id="sym-615620"></a>

## UGameplayAbility::IsInstantiated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 241 · prototype

```
UE_API bool UGameplayAbility::IsInstantiated() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613045)

Комментарий исходника

```
True if this has been instanced, always true for blueprints
```

<a id="sym-615621"></a>

## UGameplayAbility::CanActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 263 · prototype

```
UE_API bool UGameplayAbility::CanActivateAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayTagContainer * SourceTags=nullptr,const FGameplayTagContainer * TargetTags=nullptr,OUT FGameplayTagContainer * OptionalRelevantTags=nullptr) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612952)

Комментарий исходника

```
Returns true if this ability can be activated right now. Has no side effects
```

<a id="sym-615622"></a>

## UGameplayAbility::ShouldAbilityRespondToEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 266 · prototype

```
UE_API bool UGameplayAbility::ShouldAbilityRespondToEvent(const FGameplayAbilityActorInfo * ActorInfo,const FGameplayEventData * Payload) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612953)

Комментарий исходника

```
Returns true if this ability can be triggered right now. Has no side effects
```

<a id="sym-615623"></a>

## UGameplayAbility::ShouldActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 269 · prototype

```
UE_API bool UGameplayAbility::ShouldActivateAbility(ENetRole Role) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612950)

Комментарий исходника

```
Returns true if an an ability should be activated
```

<a id="sym-615624"></a>

## UGameplayAbility::GetCooldownTimeRemaining

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 273 · prototype

```
UE_API float UGameplayAbility::GetCooldownTimeRemaining() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613064)

Комментарий исходника

```
Returns the time in seconds remaining on the currently active cooldown.
```

<a id="sym-615625"></a>

## UGameplayAbility::GetCooldownTimeRemaining

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 276 · prototype

```
UE_API float UGameplayAbility::GetCooldownTimeRemaining(const FGameplayAbilityActorInfo * ActorInfo) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612976)

Комментарий исходника

```
Returns the time in seconds remaining on the currently active cooldown.
```

<a id="sym-615626"></a>

## UGameplayAbility::GetCooldownTimeRemainingAndDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 279 · prototype

```
UE_API void UGameplayAbility::GetCooldownTimeRemainingAndDuration(FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,float & TimeRemaining,float & CooldownDuration) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612978)

Комментарий исходника

```
Returns the time in seconds remaining on the currently active cooldown and the original duration for this cooldown.
```

<a id="sym-615627"></a>

## UGameplayAbility::GetCooldownTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 282 · prototype

```
UE_API const FGameplayTagContainer * UGameplayAbility::GetCooldownTags() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612979)

Комментарий исходника

```
Returns all tags that can put this ability into cooldown
```

<a id="sym-615628"></a>

## UGameplayAbility::DoesAbilitySatisfyTagRequirements

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 285 · prototype

```
UE_API bool UGameplayAbility::DoesAbilitySatisfyTagRequirements(const UAbilitySystemComponent & AbilitySystemComponent,const FGameplayTagContainer * SourceTags=nullptr,const FGameplayTagContainer * TargetTags=nullptr,OUT FGameplayTagContainer * OptionalRelevantTags=nullptr) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612947)

Комментарий исходника

```
Returns true if none of the ability's tags are blocked and if it doesn't have a "Blocking" tag and has all "Required" tags.
```

<a id="sym-615629"></a>

## UGameplayAbility::IsBlockingOtherAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 288 · prototype

```
UE_API bool UGameplayAbility::IsBlockingOtherAbilities() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612961)

Комментарий исходника

```
Returns true if this ability is blocking other abilities
```

<a id="sym-615630"></a>

## UGameplayAbility::SetShouldBlockOtherAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 292 · prototype

```
UE_API void UGameplayAbility::SetShouldBlockOtherAbilities(bool bShouldBlockAbilities)
```

[Разбор связанной реализации](symbols-0613.md#sym-612962)

Комментарий исходника

```
Sets rather ability block flags are enabled or disabled. Only valid on instanced abilities
```

<a id="sym-615631"></a>

## UGameplayAbility::CancelAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 299 · prototype

```
UE_API void UGameplayAbility::CancelAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,bool bReplicateCancelAbility)
```

[Разбор связанной реализации](symbols-0613.md#sym-612963)

Комментарий исходника

```
Destroys instanced-per-execution abilities. Instance-per-actor abilities should 'reset'. Any active ability state tasks receive the 'OnAbilityStateInterrupted' event. Non instance abilities - what can we do?
```

<a id="sym-615632"></a>

## UGameplayAbility::K2_CancelAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 303 · prototype

```
UE_API void UGameplayAbility::K2_CancelAbility()
```

[Разбор связанной реализации](symbols-0613.md#sym-612951)

Комментарий исходника

```
Call from Blueprint to cancel the ability naturally
```

<a id="sym-615633"></a>

## UGameplayAbility::CanBeCanceled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 306 · prototype

```
UE_API bool UGameplayAbility::CanBeCanceled() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612959)

Комментарий исходника

```
Returns true if this ability can be canceled
```

<a id="sym-615634"></a>

## UGameplayAbility::SetCanBeCanceled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 310 · prototype

```
UE_API void UGameplayAbility::SetCanBeCanceled(bool bCanBeCanceled)
```

[Разбор связанной реализации](symbols-0613.md#sym-612960)

Комментарий исходника

```
Sets whether the ability should ignore cancel requests. Only valid on instanced abilities
```

<a id="sym-615635"></a>

## UGameplayAbility::K2_CommitAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 318 · prototype

```
UE_API bool UGameplayAbility::K2_CommitAbility()
```

[Разбор связанной реализации](symbols-0613.md#sym-612995)

Комментарий исходника

```
Attempts to commit the ability (spend resources, etc). This our last chance to fail. Child classes that override ActivateAbility must call this themselves!
```

<a id="sym-615636"></a>

## UGameplayAbility::K2_CommitAbilityCooldown

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 322 · prototype

```
UE_API bool UGameplayAbility::K2_CommitAbilityCooldown(bool BroadcastCommitEvent=false,bool ForceCooldown=false)
```

[Разбор связанной реализации](symbols-0613.md#sym-612996)

Комментарий исходника

```
Attempts to commit the ability's cooldown only. If BroadcastCommitEvent is true, it will broadcast the commit event that tasks like WaitAbilityCommit are listening for.
```

<a id="sym-615637"></a>

## UGameplayAbility::K2_CommitAbilityCost

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 326 · prototype

```
UE_API bool UGameplayAbility::K2_CommitAbilityCost(bool BroadcastCommitEvent=false)
```

[Разбор связанной реализации](symbols-0613.md#sym-612997)

Комментарий исходника

```
Attempts to commit the ability's cost only. If BroadcastCommitEvent is true, it will broadcast the commit event that tasks like WaitAbilityCommit are listening for.
```

<a id="sym-615638"></a>

## UGameplayAbility::K2_CheckAbilityCooldown

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 330 · prototype

```
UE_API bool UGameplayAbility::K2_CheckAbilityCooldown()
```

[Разбор связанной реализации](symbols-0613.md#sym-612998)

Комментарий исходника

```
Checks the ability's cooldown, but does not apply it.
```

<a id="sym-615639"></a>

## UGameplayAbility::K2_CheckAbilityCost

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 334 · prototype

```
UE_API bool UGameplayAbility::K2_CheckAbilityCost()
```

[Разбор связанной реализации](symbols-0613.md#sym-612999)

Комментарий исходника

```
Checks the ability's cost, but does not apply it.
```

<a id="sym-615640"></a>

## UGameplayAbility::CommitAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 336 · prototype

```
UE_API bool UGameplayAbility::CommitAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,OUT FGameplayTagContainer * OptionalRelevantTags=nullptr)
```

[Разбор связанной реализации](symbols-0613.md#sym-612954)

<a id="sym-615641"></a>

## UGameplayAbility::CommitAbilityCooldown

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 337 · prototype

```
UE_API bool UGameplayAbility::CommitAbilityCooldown(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const bool ForceCooldown,OUT FGameplayTagContainer * OptionalRelevantTags=nullptr)
```

[Разбор связанной реализации](symbols-0613.md#sym-612955)

<a id="sym-615642"></a>

## UGameplayAbility::CommitAbilityCost

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 338 · prototype

```
UE_API bool UGameplayAbility::CommitAbilityCost(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,OUT FGameplayTagContainer * OptionalRelevantTags=nullptr)
```

[Разбор связанной реализации](symbols-0613.md#sym-612956)

<a id="sym-615643"></a>

## UGameplayAbility::CommitCheck

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 341 · prototype

```
UE_API bool UGameplayAbility::CommitCheck(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,OUT FGameplayTagContainer * OptionalRelevantTags=nullptr)
```

[Разбор связанной реализации](symbols-0613.md#sym-612957)

Комментарий исходника

```
The last chance to fail before committing, this will usually be the same as CanActivateAbility. Some abilities may need to do extra checks here if they are consuming extra stuff in CommitExecute
```

<a id="sym-615644"></a>

## UGameplayAbility::K2_CommitExecute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 345 · prototype

```
UE_API void UGameplayAbility::K2_CommitExecute()
```

Явное объявление · строки 345–345

```
345 Объявляет событие UGameplayAbility::K2_CommitExecute для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-615645"></a>

## UGameplayAbility::CommitExecute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 348 · prototype

```
UE_API void UGameplayAbility::CommitExecute(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo)
```

[Разбор связанной реализации](symbols-0613.md#sym-612958)

Комментарий исходника

```
Does the commit atomically (consume resources, do cooldowns, etc)
```

<a id="sym-615646"></a>

## UGameplayAbility::GetCooldownGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 351 · prototype

```
UE_API UGameplayEffect * UGameplayAbility::GetCooldownGameplayEffect() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612970)

Комментарий исходника

```
Returns the gameplay effect used to determine cooldown
```

<a id="sym-615647"></a>

## UGameplayAbility::GetCostGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 354 · prototype

```
UE_API UGameplayEffect * UGameplayAbility::GetCostGameplayEffect() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612971)

Комментарий исходника

```
Returns the gameplay effect used to apply cost
```

<a id="sym-615648"></a>

## UGameplayAbility::CheckCooldown

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 357 · prototype

```
UE_API bool UGameplayAbility::CheckCooldown(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,OUT FGameplayTagContainer * OptionalRelevantTags=nullptr) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612972)

Комментарий исходника

```
Checks cooldown. returns true if we can be used again. False if not
```

<a id="sym-615649"></a>

## UGameplayAbility::ApplyCooldown

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 360 · prototype

```
UE_API void UGameplayAbility::ApplyCooldown(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612973)

Комментарий исходника

```
Applies CooldownGameplayEffect to the target
```

<a id="sym-615650"></a>

## UGameplayAbility::CheckCost

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 363 · prototype

```
UE_API bool UGameplayAbility::CheckCost(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,OUT FGameplayTagContainer * OptionalRelevantTags=nullptr) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612974)

Комментарий исходника

```
Checks cost. returns true if we can pay for the ability. False if not
```

<a id="sym-615651"></a>

## UGameplayAbility::ApplyCost

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 366 · prototype

```
UE_API void UGameplayAbility::ApplyCost(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612975)

Комментарий исходника

```
Applies the ability's cost to the target
```

<a id="sym-615652"></a>

## UGameplayAbility::InputPressed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 373 · function

```
void UGameplayAbility::InputPressed(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo)
```

Границы Ctags · строки 373–373

```
373 Пустое тело функции.
```

<a id="sym-615653"></a>

## UGameplayAbility::InputReleased

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 376 · function

```
void UGameplayAbility::InputReleased(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo)
```

Границы Ctags · строки 376–376

```
376 Пустое тело функции.
```

<a id="sym-615654"></a>

## UGameplayAbility::OnWaitingForConfirmInputBegin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 379 · function

```
void UGameplayAbility::OnWaitingForConfirmInputBegin()
```

AST · строки 379–379

```
379 Пустое тело функции.
```

<a id="sym-615655"></a>

## UGameplayAbility::OnWaitingForConfirmInputEnd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 380 · function

```
void UGameplayAbility::OnWaitingForConfirmInputEnd()
```

AST · строки 380–380

```
380 Пустое тело функции.
```

<a id="sym-615656"></a>

## UGameplayAbility::GetCurrentMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 388 · prototype

```
UE_API UAnimMontage * UGameplayAbility::GetCurrentMontage() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613006)

Комментарий исходника

```
Returns the currently playing montage for this ability, if any
```

<a id="sym-615657"></a>

## UGameplayAbility::SetCurrentMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 391 · prototype

```
UE_API void UGameplayAbility::SetCurrentMontage(class UAnimMontage * InCurrentMontage)
```

[Разбор связанной реализации](symbols-0614.md#sym-613005)

Комментарий исходника

```
Call to set/get the current montage from a montage task. Set to allow hooking up montage events to ability events
```

<a id="sym-615658"></a>

## UGameplayAbility::GetAbilityLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 399 · prototype

```
UE_API int32 UGameplayAbility::GetAbilityLevel() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613028)

Комментарий исходника

```
Returns current level of the Ability
```

<a id="sym-615659"></a>

## UGameplayAbility::GetAbilityLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 402 · prototype

```
UE_API int32 UGameplayAbility::GetAbilityLevel(FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613029)

Комментарий исходника

```
Returns current ability level for non instanced abilities. You must call this version in these contexts!
```

<a id="sym-615660"></a>

## UGameplayAbility::GetAbilityLevel_BP

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 406 · prototype

```
UE_API int32 UGameplayAbility::GetAbilityLevel_BP(FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo & ActorInfo) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613030)

Комментарий исходника

```
Returns current ability level for non instanced abilities. You must call this version in these contexts!
```

<a id="sym-615661"></a>

## UGameplayAbility::GetCurrentSourceObject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 410 · prototype

```
UE_API UObject * UGameplayAbility::GetCurrentSourceObject() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613036)

Комментарий исходника

```
Retrieves the SourceObject associated with this ability. Can only be called on instanced abilities.
```

<a id="sym-615662"></a>

## UGameplayAbility::GetSourceObject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 413 · prototype

```
UE_API UObject * UGameplayAbility::GetSourceObject(FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613034)

Комментарий исходника

```
Retrieves the SourceObject associated with this ability. Callable on non instanced
```

<a id="sym-615663"></a>

## UGameplayAbility::GetSourceObject_BP

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 417 · prototype

```
UE_API UObject * UGameplayAbility::GetSourceObject_BP(FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo & ActorInfo) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613035)

Комментарий исходника

```
Retrieves the SourceObject associated with this ability. Callable on non instanced
```

<a id="sym-615664"></a>

## UGameplayAbility::SetRemoteInstanceHasEnded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 424 · prototype

```
UE_API void UGameplayAbility::SetRemoteInstanceHasEnded()
```

[Разбор связанной реализации](symbols-0614.md#sym-613065)

Комментарий исходника

```
Called by ability system component to inform this ability instance the remote instance was ended
```

<a id="sym-615665"></a>

## UGameplayAbility::NotifyAvatarDestroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 427 · prototype

```
UE_API void UGameplayAbility::NotifyAvatarDestroyed()
```

[Разбор связанной реализации](symbols-0614.md#sym-613066)

Комментарий исходника

```
Called to inform the ability that the AvatarActor has been replaced. If the ability is dependent on avatar state, it may want to end itself.
```

<a id="sym-615666"></a>

## UGameplayAbility::NotifyAbilityTaskWaitingOnPlayerData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 430 · prototype

```
UE_API void UGameplayAbility::NotifyAbilityTaskWaitingOnPlayerData(class UAbilityTask * AbilityTask)
```

[Разбор связанной реализации](symbols-0614.md#sym-613067)

Комментарий исходника

```
Called to inform the ability that a task is waiting for the player to do something
```

<a id="sym-615667"></a>

## UGameplayAbility::NotifyAbilityTaskWaitingOnAvatar

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 433 · prototype

```
UE_API void UGameplayAbility::NotifyAbilityTaskWaitingOnAvatar(class UAbilityTask * AbilityTask)
```

[Разбор связанной реализации](symbols-0614.md#sym-613068)

Комментарий исходника

```
Called to inform the ability that a task is waiting for the player's avatar to do something in world
```

<a id="sym-615668"></a>

## UGameplayAbility::OnGiveAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 436 · prototype

```
UE_API void UGameplayAbility::OnGiveAbility(const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilitySpec & Spec)
```

[Разбор связанной реализации](symbols-0614.md#sym-613046)

Комментарий исходника

```
Called when the ability is given to an AbilitySystemComponent
```

<a id="sym-615669"></a>

## UGameplayAbility::OnRemoveAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 439 · function

```
void UGameplayAbility::OnRemoveAbility(const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilitySpec & Spec)
```

AST · строки 439–439

```
439 Пустое тело функции.
```

<a id="sym-615670"></a>

## UGameplayAbility::OnAvatarSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 442 · prototype

```
UE_API void UGameplayAbility::OnAvatarSet(const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilitySpec & Spec)
```

[Разбор связанной реализации](symbols-0614.md#sym-613047)

Комментарий исходника

```
Called when the avatar actor is set/changes
```

<a id="sym-615671"></a>

## UGameplayAbility::ShouldReplicateAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 445 · function

```
bool UGameplayAbility::ShouldReplicateAbilitySpec(const FGameplayAbilitySpec & AbilitySpec) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 445–448

```
447 Возвращает true
```

<a id="sym-615672"></a>

## UGameplayAbility::InvalidateClientPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 455 · prototype

```
UE_API void UGameplayAbility::InvalidateClientPredictionKey() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612977)

Комментарий исходника

```
Invalidates the current prediction key. This should be used in cases where there is a valid prediction window, but the server is doing logic that only it can do, and afterwards performs an action that the client could predict (had the client been able to run the server-only code prior).
This returns instantly and has no other side effects other than clearing the current prediction key.
```

<a id="sym-615673"></a>

## UGameplayAbility::RemoveGrantedByEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 459 · prototype

```
UE_API void UGameplayAbility::RemoveGrantedByEffect()
```

[Разбор связанной реализации](symbols-0614.md#sym-613033)

Комментарий исходника

```
Removes the GameplayEffect that granted this ability. Can only be called on instanced abilities.
```

<a id="sym-615674"></a>

## UGameplayAbility::AddAbilityTaskDebugMessage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 462 · prototype

```
UE_API void UGameplayAbility::AddAbilityTaskDebugMessage(UGameplayTask * AbilityTask,FString DebugMessage)
```

[Разбор связанной реализации](symbols-0614.md#sym-613020)

Комментарий исходника

```
Adds a debug message to display to the user
```

<a id="sym-615675"></a>

## UGameplayAbility::EditorGetAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 466 · prototype

```
UE_API FGameplayTagContainer & UGameplayAbility::EditorGetAssetTags()
```

[Разбор связанной реализации](symbols-0614.md#sym-613021)

Комментарий исходника

```
Allow modification of the AssetTags (AbilityTags) while in editor
```

<a id="sym-615676"></a>

## UGameplayAbility::GetWorld

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 489 · prototype

```
UE_API UWorld * UGameplayAbility::GetWorld() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612938)

Комментарий исходника

```
--------------------------------------
UObject overrides
--------------------------------------
```

<a id="sym-615677"></a>

## UGameplayAbility::GetFunctionCallspace

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 490 · prototype

```
UE_API int32 UGameplayAbility::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

[Разбор связанной реализации](symbols-0613.md#sym-612939)

<a id="sym-615678"></a>

## UGameplayAbility::CallRemoteFunction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 491 · prototype

```
UE_API bool UGameplayAbility::CallRemoteFunction(UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack)
```

[Разбор связанной реализации](symbols-0613.md#sym-612940)

<a id="sym-615679"></a>

## UGameplayAbility::IsSupportedForNetworking

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 492 · prototype

```
UE_API bool UGameplayAbility::IsSupportedForNetworking() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612944)

<a id="sym-615680"></a>

## UGameplayAbility::PreDestroyFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 493 · prototype

```
UE_API void UGameplayAbility::PreDestroyFromReplication()
```

[Разбор связанной реализации](symbols-0613.md#sym-612945)

<a id="sym-615681"></a>

## UGameplayAbility::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 496 · prototype

```
UE_API EDataValidationResult UGameplayAbility::IsDataValid(FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612946)

<a id="sym-615682"></a>

## UGameplayAbility::GetLifetimeReplicatedProps

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 500 · prototype

```
UE_API void UGameplayAbility::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613069)

Комментарий исходника

```
Overridden to allow Blueprint replicated properties to work
```

<a id="sym-615683"></a>

## UGameplayAbility::RegisterReplicationFragments

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 503 · prototype

```
UE_API void UGameplayAbility::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-0614.md#sym-613070)

Комментарий исходника

```
Register all replication fragments
```

<a id="sym-615684"></a>

## UGameplayAbility::GetGameplayTasksComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 508 · prototype

```
UE_API UGameplayTasksComponent * UGameplayAbility::GetGameplayTasksComponent(const UGameplayTask & Task) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613009)

Комментарий исходника

```
--------------------------------------
IGameplayTaskOwnerInterface
--------------------------------------
```

<a id="sym-615685"></a>

## UGameplayAbility::GetGameplayTaskOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 509 · prototype

```
UE_API AActor * UGameplayAbility::GetGameplayTaskOwner(const UGameplayTask * Task) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613010)

<a id="sym-615686"></a>

## UGameplayAbility::GetGameplayTaskAvatar

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 510 · prototype

```
UE_API AActor * UGameplayAbility::GetGameplayTaskAvatar(const UGameplayTask * Task) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613011)

<a id="sym-615687"></a>

## UGameplayAbility::OnGameplayTaskInitialized

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 511 · prototype

```
UE_API void UGameplayAbility::OnGameplayTaskInitialized(UGameplayTask & Task)
```

[Разбор связанной реализации](symbols-0614.md#sym-613012)

<a id="sym-615688"></a>

## UGameplayAbility::OnGameplayTaskActivated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 512 · prototype

```
UE_API void UGameplayAbility::OnGameplayTaskActivated(UGameplayTask & Task)
```

[Разбор связанной реализации](symbols-0614.md#sym-613013)

<a id="sym-615689"></a>

## UGameplayAbility::OnGameplayTaskDeactivated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 513 · prototype

```
UE_API void UGameplayAbility::OnGameplayTaskDeactivated(UGameplayTask & Task)
```

[Разбор связанной реализации](symbols-0614.md#sym-613014)

<a id="sym-615690"></a>

## UGameplayAbility::SetAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 523 · prototype

```
UE_API void UGameplayAbility::SetAssetTags(const FGameplayTagContainer & InAbilityTags)
```

[Разбор связанной реализации](symbols-0613.md#sym-612988)

Комментарий исходника

```
Allows a derived class to set the default GameplayTags that this Ability is considered to have (formerly AbilityTags).
This can only be called during construction.
At runtime, the AbilitySpec is queried through a Gameplay Ability's CDO for its AbilityTags which can be a combination of these
Asset Tags and specifically granted DynamicAbilityTags (all instances generated from an AbilitySpec are expected to share the same AbilityTags).
```

<a id="sym-615691"></a>

## UGameplayAbility::K2_ShouldAbilityRespondToEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 531 · prototype

```
UE_API bool UGameplayAbility::K2_ShouldAbilityRespondToEvent(FGameplayAbilityActorInfo ActorInfo,FGameplayEventData Payload) const
```

Явное объявление · строки 531–531

```
531 Объявляет событие UGameplayAbility::K2_ShouldAbilityRespondToEvent для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-615692"></a>

## UGameplayAbility::SendGameplayEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 537 · prototype

```
UE_API void UGameplayAbility::SendGameplayEvent(FGameplayTag EventTag,FGameplayEventData Payload)
```

[Разбор связанной реализации](symbols-0613.md#sym-612941)

Комментарий исходника

```
Sends a gameplay event, also creates a prediction window
```

<a id="sym-615693"></a>

## UGameplayAbility::K2_CanActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 545 · prototype

```
UE_API bool UGameplayAbility::K2_CanActivateAbility(FGameplayAbilityActorInfo ActorInfo,const FGameplayAbilitySpecHandle Handle,FGameplayTagContainer & RelevantTags) const
```

Явное объявление · строки 545–545

```
545 Объявляет событие UGameplayAbility::K2_CanActivateAbility для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-615694"></a>

## UGameplayAbility::K2_ActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 565 · prototype

```
UE_API void UGameplayAbility::K2_ActivateAbility()
```

Явное объявление · строки 565–565

```
565 Объявляет событие UGameplayAbility::K2_ActivateAbility для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-615695"></a>

## UGameplayAbility::K2_ActivateAbilityFromEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 568 · prototype

```
UE_API void UGameplayAbility::K2_ActivateAbilityFromEvent(const FGameplayEventData & EventData)
```

Явное объявление · строки 568–568

```
568 Объявляет событие UGameplayAbility::K2_ActivateAbilityFromEvent для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-615696"></a>

## UGameplayAbility::ActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 574 · prototype

```
UE_API void UGameplayAbility::ActivateAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const FGameplayEventData * TriggerEventData)
```

[Разбор связанной реализации](symbols-0613.md#sym-612966)

Комментарий исходника

```
Actually activate ability, do not call this directly
```

<a id="sym-615697"></a>

## UGameplayAbility::PreActivate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 577 · prototype

```
UE_API void UGameplayAbility::PreActivate(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,FOnGameplayAbilityEnded::FDelegate * OnGameplayAbilityEndedDelegate,const FGameplayEventData * TriggerEventData=nullptr)
```

[Разбор связанной реализации](symbols-0613.md#sym-612967)

Комментарий исходника

```
Do boilerplate init stuff and then call ActivateAbility
```

<a id="sym-615698"></a>

## UGameplayAbility::CallActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 580 · prototype

```
UE_API void UGameplayAbility::CallActivateAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,FOnGameplayAbilityEnded::FDelegate * OnGameplayAbilityEndedDelegate=nullptr,const FGameplayEventData * TriggerEventData=nullptr)
```

[Разбор связанной реализации](symbols-0613.md#sym-612968)

Комментарий исходника

```
Executes PreActivate and ActivateAbility
```

<a id="sym-615699"></a>

## UGameplayAbility::ConfirmActivateSucceed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 583 · prototype

```
UE_API void UGameplayAbility::ConfirmActivateSucceed()
```

[Разбор связанной реализации](symbols-0613.md#sym-612969)

Комментарий исходника

```
Called on a predictive ability when the server confirms its execution
```

<a id="sym-615700"></a>

## UGameplayAbility::K2_EndAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 590 · prototype

```
UE_API void UGameplayAbility::K2_EndAbility()
```

[Разбор связанной реализации](symbols-0613.md#sym-613000)

Комментарий исходника

```
Call from blueprints to forcibly end the ability without canceling it. This will replicate the end ability to the client or server which can interrupt tasks
```

<a id="sym-615701"></a>

## UGameplayAbility::K2_EndAbilityLocally

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 594 · prototype

```
UE_API void UGameplayAbility::K2_EndAbilityLocally()
```

[Разбор связанной реализации](symbols-0614.md#sym-613001)

Комментарий исходника

```
Call from blueprints to end the ability naturally. This will only end predicted abilities locally, allowing it end naturally on the client or server
```

<a id="sym-615702"></a>

## UGameplayAbility::K2_OnEndAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 598 · prototype

```
UE_API void UGameplayAbility::K2_OnEndAbility(bool bWasCancelled)
```

Явное объявление · строки 598–598

```
598 Объявляет событие UGameplayAbility::K2_OnEndAbility для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-615703"></a>

## UGameplayAbility::IsEndAbilityValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 601 · prototype

```
UE_API bool UGameplayAbility::IsEndAbilityValid(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612964)

Комментарий исходника

```
Check if the ability can be ended
```

<a id="sym-615704"></a>

## UGameplayAbility::EndAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 604 · prototype

```
UE_API void UGameplayAbility::EndAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,bool bReplicateEndAbility,bool bWasCancelled)
```

[Разбор связанной реализации](symbols-0613.md#sym-612965)

Комментарий исходника

```
Native function, called if an ability ends normally or abnormally. If bReplicate is set to true, try to replicate the ending to the client/server
```

<a id="sym-615705"></a>

## UGameplayAbility::BP_ApplyGameplayEffectToOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 612 · prototype

```
UE_API FActiveGameplayEffectHandle UGameplayAbility::BP_ApplyGameplayEffectToOwner(TSubclassOf<UGameplayEffect> GameplayEffectClass,int32 GameplayEffectLevel=1,int32 Stacks=1)
```

[Разбор связанной реализации](symbols-0614.md#sym-613048)

Комментарий исходника

```
Apply a gameplay effect to the owner of this ability
```

<a id="sym-615706"></a>

## UGameplayAbility::ApplyGameplayEffectToOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 615 · prototype

```
UE_API FActiveGameplayEffectHandle UGameplayAbility::ApplyGameplayEffectToOwner(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const UGameplayEffect * GameplayEffect,float GameplayEffectLevel,int32 Stacks=1) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613049)

Комментарий исходника

```
Non blueprintcallable, safe to call on CDO/NonInstance abilities
```

<a id="sym-615707"></a>

## UGameplayAbility::K2_ApplyGameplayEffectSpecToOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 619 · prototype

```
UE_API FActiveGameplayEffectHandle UGameplayAbility::K2_ApplyGameplayEffectSpecToOwner(const FGameplayEffectSpecHandle EffectSpecHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613050)

Комментарий исходника

```
Apply a previously created gameplay effect spec to the owner of this ability
```

<a id="sym-615708"></a>

## UGameplayAbility::ApplyGameplayEffectSpecToOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 621 · prototype

```
UE_API FActiveGameplayEffectHandle UGameplayAbility::ApplyGameplayEffectSpecToOwner(const FGameplayAbilitySpecHandle AbilityHandle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const FGameplayEffectSpecHandle SpecHandle) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613051)

<a id="sym-615709"></a>

## UGameplayAbility::BP_EditSpecValues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 625 · prototype

```
UE_API void UGameplayAbility::BP_EditSpecValues(FGameplayEffectSpecHandle SpecHandle) const
```

Явное объявление · строки 625–625

```
625 Объявляет событие UGameplayAbility::BP_EditSpecValues для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-615710"></a>

## UGameplayAbility::BP_ApplyGameplayEffectToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 633 · prototype

```
UE_API TArray<FActiveGameplayEffectHandle> UGameplayAbility::BP_ApplyGameplayEffectToTarget(FGameplayAbilityTargetDataHandle TargetData,TSubclassOf<UGameplayEffect> GameplayEffectClass,int32 GameplayEffectLevel=1,int32 Stacks=1)
```

[Разбор связанной реализации](symbols-0614.md#sym-613052)

Комментарий исходника

```
Apply a gameplay effect to a Target
```

<a id="sym-615711"></a>

## UGameplayAbility::ApplyGameplayEffectToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 636 · prototype

```
UE_API TArray<FActiveGameplayEffectHandle> UGameplayAbility::ApplyGameplayEffectToTarget(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const FGameplayAbilityTargetDataHandle & Target,TSubclassOf<UGameplayEffect> GameplayEffectClass,float GameplayEffectLevel,int32 Stacks=1) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613053)

Комментарий исходника

```
Non blueprintcallable, safe to call on CDO/NonInstance abilities
```

<a id="sym-615712"></a>

## UGameplayAbility::K2_ApplyGameplayEffectSpecToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 640 · prototype

```
UE_API TArray<FActiveGameplayEffectHandle> UGameplayAbility::K2_ApplyGameplayEffectSpecToTarget(const FGameplayEffectSpecHandle EffectSpecHandle,FGameplayAbilityTargetDataHandle TargetData)
```

[Разбор связанной реализации](symbols-0614.md#sym-613054)

Комментарий исходника

```
Apply a previously created gameplay effect spec to a target
```

<a id="sym-615713"></a>

## UGameplayAbility::ApplyGameplayEffectSpecToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 642 · prototype

```
UE_API TArray<FActiveGameplayEffectHandle> UGameplayAbility::ApplyGameplayEffectSpecToTarget(const FGameplayAbilitySpecHandle AbilityHandle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const FGameplayEffectSpecHandle SpecHandle,const FGameplayAbilityTargetDataHandle & TargetData) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613055)

<a id="sym-615714"></a>

## UGameplayAbility::BP_RemoveGameplayEffectFromOwnerWithAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 650 · prototype

```
UE_API void UGameplayAbility::BP_RemoveGameplayEffectFromOwnerWithAssetTags(FGameplayTagContainer WithAssetTags,int32 StacksToRemove=-1)
```

[Разбор связанной реализации](symbols-0614.md#sym-613061)

Комментарий исходника

```
Removes GameplayEffects from owner which match the given asset level tags
```

<a id="sym-615715"></a>

## UGameplayAbility::BP_RemoveGameplayEffectFromOwnerWithGrantedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 654 · prototype

```
UE_API void UGameplayAbility::BP_RemoveGameplayEffectFromOwnerWithGrantedTags(FGameplayTagContainer WithGrantedTags,int32 StacksToRemove=-1)
```

[Разбор связанной реализации](symbols-0614.md#sym-613062)

Комментарий исходника

```
Removes GameplayEffects from owner which grant the given tags
```

<a id="sym-615716"></a>

## UGameplayAbility::BP_RemoveGameplayEffectFromOwnerWithHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 658 · prototype

```
UE_API void UGameplayAbility::BP_RemoveGameplayEffectFromOwnerWithHandle(FActiveGameplayEffectHandle Handle,int32 StacksToRemove=-1)
```

[Разбор связанной реализации](symbols-0614.md#sym-613063)

Комментарий исходника

```
Removes GameplayEffect from owner that match the given handle
```

<a id="sym-615717"></a>

## UGameplayAbility::K2_ExecuteGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 667 · prototype

```
UE_API void UGameplayAbility::K2_ExecuteGameplayCue(FGameplayTag GameplayCueTag,FGameplayEffectContextHandle Context)
```

[Разбор связанной реализации](symbols-0614.md#sym-613022)

Комментарий исходника

```
Invoke a gameplay cue on the ability owner
```

<a id="sym-615718"></a>

## UGameplayAbility::K2_ExecuteGameplayCueWithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 671 · prototype

```
UE_API void UGameplayAbility::K2_ExecuteGameplayCueWithParams(FGameplayTag GameplayCueTag,const FGameplayCueParameters & GameplayCueParameters)
```

[Разбор связанной реализации](symbols-0614.md#sym-613023)

Комментарий исходника

```
Invoke a gameplay cue on the ability owner, with extra parameters
```

<a id="sym-615719"></a>

## UGameplayAbility::K2_AddGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 675 · prototype

```
UE_API void UGameplayAbility::K2_AddGameplayCue(FGameplayTag GameplayCueTag,FGameplayEffectContextHandle Context,bool bRemoveOnAbilityEnd=true)
```

[Разбор связанной реализации](symbols-0614.md#sym-613024)

Комментарий исходника

```
Adds a persistent gameplay cue to the ability owner. Optionally will remove if ability ends
```

<a id="sym-615720"></a>

## UGameplayAbility::K2_AddGameplayCueWithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 679 · prototype

```
UE_API void UGameplayAbility::K2_AddGameplayCueWithParams(FGameplayTag GameplayCueTag,const FGameplayCueParameters & GameplayCueParameter,bool bRemoveOnAbilityEnd=true)
```

[Разбор связанной реализации](symbols-0614.md#sym-613025)

Комментарий исходника

```
Adds a persistent gameplay cue to the ability owner. Optionally will remove if ability ends
```

<a id="sym-615721"></a>

## UGameplayAbility::K2_RemoveGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 683 · prototype

```
UE_API void UGameplayAbility::K2_RemoveGameplayCue(FGameplayTag GameplayCueTag)
```

[Разбор связанной реализации](symbols-0614.md#sym-613026)

Комментарий исходника

```
Removes a persistent gameplay cue from the ability owner
```

<a id="sym-615722"></a>

## UGameplayAbility::ConfirmTaskByInstanceName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 779 · prototype

```
UE_API void UGameplayAbility::ConfirmTaskByInstanceName(FName InstanceName,bool bEndTask)
```

[Разбор связанной реализации](symbols-0614.md#sym-613015)

Комментарий исходника

```
Finds all currently active tasks named InstanceName and confirms them. What this means depends on the individual task. By default, this does nothing other than ending if bEndTask is true.
```

<a id="sym-615723"></a>

## UGameplayAbility::EndOrCancelTasksByInstanceName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 782 · prototype

```
UE_API void UGameplayAbility::EndOrCancelTasksByInstanceName()
```

[Разбор связанной реализации](symbols-0614.md#sym-613016)

Комментарий исходника

```
Internal function, cancels all the tasks we asked to cancel last frame (by instance name).
```

<a id="sym-615724"></a>

## UGameplayAbility::EndTaskByInstanceName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 787 · prototype

```
UE_API void UGameplayAbility::EndTaskByInstanceName(FName InstanceName)
```

[Разбор связанной реализации](symbols-0614.md#sym-613017)

Комментарий исходника

```
Add any task with this instance name to a list to be ended (not canceled) next frame.  See also CancelTaskByInstanceName.
```

<a id="sym-615725"></a>

## UGameplayAbility::CancelTaskByInstanceName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 792 · prototype

```
UE_API void UGameplayAbility::CancelTaskByInstanceName(FName InstanceName)
```

[Разбор связанной реализации](symbols-0614.md#sym-613018)

Комментарий исходника

```
Add any task with this instance name to a list to be canceled (not ended) next frame.  See also EndTaskByInstanceName.
```

<a id="sym-615726"></a>

## UGameplayAbility::EndAbilityState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 796 · prototype

```
UE_API void UGameplayAbility::EndAbilityState(FName OptionalStateNameToEnd)
```

[Разбор связанной реализации](symbols-0614.md#sym-613019)

Комментарий исходника

```
Ends any active ability state task with the given name. If name is 'None' all active states will be ended (in an arbitrary order).
```

<a id="sym-615727"></a>

## UGameplayAbility::MontageJumpToSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 811 · prototype

```
UE_API void UGameplayAbility::MontageJumpToSection(FName SectionName)
```

[Разбор связанной реализации](symbols-0614.md#sym-613002)

Комментарий исходника

```
Immediately jumps the active montage to a section
```

<a id="sym-615728"></a>

## UGameplayAbility::MontageSetNextSectionName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 815 · prototype

```
UE_API void UGameplayAbility::MontageSetNextSectionName(FName FromSectionName,FName ToSectionName)
```

[Разбор связанной реализации](symbols-0614.md#sym-613003)

Комментарий исходника

```
Sets pending section on active montage
```

<a id="sym-615729"></a>

## UGameplayAbility::MontageStop

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 823 · prototype

```
UE_API void UGameplayAbility::MontageStop(float OverrideBlendOutTime=-1.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613004)

Комментарий исходника

```
Stops the current animation montage.

@param OverrideBlendTime If >= 0, will override the BlendOutTime parameter on the AnimMontage instance
```

<a id="sym-615730"></a>

## UGameplayAbility::MakeTargetLocationInfoFromOwnerActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 835 · prototype

```
UE_API FGameplayAbilityTargetingLocationInfo UGameplayAbility::MakeTargetLocationInfoFromOwnerActor()
```

[Разбор связанной реализации](symbols-0614.md#sym-613007)

Комментарий исходника

```
Creates a target location from where the owner avatar is
```

<a id="sym-615731"></a>

## UGameplayAbility::MakeTargetLocationInfoFromOwnerSkeletalMeshComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 839 · prototype

```
UE_API FGameplayAbilityTargetingLocationInfo UGameplayAbility::MakeTargetLocationInfoFromOwnerSkeletalMeshComponent(FName SocketName)
```

[Разбор связанной реализации](symbols-0614.md#sym-613008)

Комментарий исходника

```
Creates a target location from a socket on the owner avatar's skeletal mesh
```

<a id="sym-615732"></a>

## UGameplayAbility::PostNetInit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 846 · prototype

```
UE_API void UGameplayAbility::PostNetInit()
```

[Разбор связанной реализации](symbols-0613.md#sym-612942)

Комментарий исходника

```
Called to initialize after being created due to replication
```

<a id="sym-615733"></a>

## UGameplayAbility::SetCurrentActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 849 · prototype

```
UE_API void UGameplayAbility::SetCurrentActorInfo(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613056)

Комментарий исходника

```
Modifies actor info, only safe on instanced abilities
```

<a id="sym-615734"></a>

## UGameplayAbility::SetCurrentActivationInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 852 · prototype

```
UE_API void UGameplayAbility::SetCurrentActivationInfo(const FGameplayAbilityActivationInfo ActivationInfo)
```

[Разбор связанной реализации](symbols-0614.md#sym-613057)

Комментарий исходника

```
Modifies activation info, only safe on instanced abilities
```

<a id="sym-615735"></a>

## UGameplayAbility::SetCurrentInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 855 · prototype

```
UE_API void UGameplayAbility::SetCurrentInfo(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo)
```

[Разбор связанной реализации](symbols-0614.md#sym-613058)

Комментарий исходника

```
Sets both actor and activation info
```

<a id="sym-615736"></a>

## UGameplayAbility::IncrementListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 895 · prototype

```
UE_API void UGameplayAbility::IncrementListLock() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613059)

Комментарий исходника

```
Increases the scope lock count.
```

<a id="sym-615737"></a>

## UGameplayAbility::DecrementListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 898 · prototype

```
UE_API void UGameplayAbility::DecrementListLock() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613060)

Комментарий исходника

```
Decreases the scope lock count. Runs the waiting to execute delegates if the count drops to zero.
```

<a id="sym-615738"></a>

## UGameplayAbility::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 901 · prototype

```
UE_API void UGameplayAbility::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0614.md#sym-613071)

Комментарий исходника

```
We need to serialize non-property fields in certain circumstances
```

<a id="sym-615739"></a>

## UGameplayAbility::PostMigrate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility.h, строка 904 · prototype

```
void UGameplayAbility::PostMigrate(const struct FUObjectMigrationContext & MigrationContext)
```

[Разбор связанной реализации](symbols-0614.md#sym-613072)

<a id="sym-615740"></a>

## FGameplayAbilityRepAnimMontage::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityRepAnimMontage.h, строка 25 · prototype

```
FGameplayAbilityRepAnimMontage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-615741"></a>

## FGameplayAbilityRepAnimMontage::FGameplayAbilityRepAnimMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityRepAnimMontage.h, строка 86 · function

```
FGameplayAbilityRepAnimMontage::FGameplayAbilityRepAnimMontage()
```

AST · строки 86–102

```
87 Инициализирует — : Animation(nullptr), SlotName(NAME_None), PlayRate(0.f), Position(0.f), BlendTime(0.f), BlendOutTime(0.f), PlayCount(0.f), NextSectionID(0), PlayInstanceId(0), bRepPosition(true), IsStopped(true), SkipPositionCorrection(false), bSkipPlayRate(false), SectionIdToPlay(0)
101 Пустое тело функции.
```

<a id="sym-615742"></a>

## FGameplayAbilityRepAnimMontage::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityRepAnimMontage.h, строка 104 · prototype

```
UE_API bool FGameplayAbilityRepAnimMontage::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0615.md#sym-614204)

<a id="sym-615743"></a>

## FGameplayAbilityRepAnimMontage::SetRepAnimPositionMethod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityRepAnimMontage.h, строка 106 · prototype

```
UE_API void FGameplayAbilityRepAnimMontage::SetRepAnimPositionMethod(ERepAnimPositionMethod InMethod)
```

[Разбор связанной реализации](symbols-0615.md#sym-614205)

<a id="sym-615744"></a>

## FGameplayAbilityRepAnimMontage::GetAnimMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityRepAnimMontage.h, строка 108 · prototype

```
UE_API UAnimMontage * FGameplayAbilityRepAnimMontage::GetAnimMontage() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614206)

<a id="sym-615745"></a>

## AGameplayAbilityTargetActor::EndPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor.h, строка 33 · prototype

```
UE_API void AGameplayAbilityTargetActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0614.md#sym-613076)

<a id="sym-615746"></a>

## AGameplayAbilityTargetActor::StartTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor.h, строка 45 · prototype

```
UE_API void AGameplayAbilityTargetActor::StartTargeting(UGameplayAbility * Ability)
```

[Разбор связанной реализации](symbols-0614.md#sym-613078)

Комментарий исходника

```
Initialize and begin targeting logic
```

<a id="sym-615747"></a>

## AGameplayAbilityTargetActor::IsConfirmTargetingAllowed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor.h, строка 47 · prototype

```
UE_API bool AGameplayAbilityTargetActor::IsConfirmTargetingAllowed()
```

[Разбор связанной реализации](symbols-0614.md#sym-613079)

<a id="sym-615748"></a>

## AGameplayAbilityTargetActor::ConfirmTargetingAndContinue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor.h, строка 50 · prototype

```
UE_API void AGameplayAbilityTargetActor::ConfirmTargetingAndContinue()
```

[Разбор связанной реализации](symbols-0614.md#sym-613080)

Комментарий исходника

```
Requesting targeting data, but not necessarily stopping/destroying the task. Useful for external target data requests.
```

<a id="sym-615749"></a>

## AGameplayAbilityTargetActor::ConfirmTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor.h, строка 54 · prototype

```
UE_API void AGameplayAbilityTargetActor::ConfirmTargeting()
```

[Разбор связанной реализации](symbols-0614.md#sym-613081)

Комментарий исходника

```
Outside code is saying 'stop and just give me what you have.' Returns true if the ability accepts this and can be forgotten.
```

<a id="sym-615750"></a>

## AGameplayAbilityTargetActor::CancelTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor.h, строка 58 · prototype

```
UE_API void AGameplayAbilityTargetActor::CancelTargeting()
```

[Разбор связанной реализации](symbols-0614.md#sym-613082)

Комментарий исходника

```
Outside code is saying 'stop everything and just forget about it'
```

<a id="sym-615751"></a>

## AGameplayAbilityTargetActor::BindToConfirmCancelInputs

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor.h, строка 60 · prototype

```
UE_API void AGameplayAbilityTargetActor::BindToConfirmCancelInputs()
```

[Разбор связанной реализации](symbols-0614.md#sym-613086)

<a id="sym-615752"></a>

## AGameplayAbilityTargetActor::ShouldProduceTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor.h, строка 62 · prototype

```
UE_API bool AGameplayAbilityTargetActor::ShouldProduceTargetData() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613085)

<a id="sym-615753"></a>

## AGameplayAbilityTargetActor::OnReplicatedTargetDataReceived

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor.h, строка 65 · prototype

```
UE_API bool AGameplayAbilityTargetActor::OnReplicatedTargetDataReceived(FGameplayAbilityTargetDataHandle & Data) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613084)

Комментарий исходника

```
Replicated target data was received from a client. Possibly sanitize/verify. return true if data is good and we should broadcast it as valid data.
```

<a id="sym-615754"></a>

## AGameplayAbilityTargetActor::IsNetRelevantFor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor.h, строка 72 · prototype

```
UE_API bool AGameplayAbilityTargetActor::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613083)

<a id="sym-615755"></a>

## AGameplayAbilityTargetActor_ActorPlacement::EndPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_ActorPlacement.h, строка 19 · prototype

```
void AGameplayAbilityTargetActor_ActorPlacement::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0614.md#sym-613088)

<a id="sym-615756"></a>

## AGameplayAbilityTargetActor_ActorPlacement::StartTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_ActorPlacement.h, строка 21 · prototype

```
void AGameplayAbilityTargetActor_ActorPlacement::StartTargeting(UGameplayAbility * InAbility)
```

[Разбор связанной реализации](symbols-0614.md#sym-613089)

<a id="sym-615757"></a>

## AGameplayAbilityTargetActor_GroundTrace::StartTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_GroundTrace.h, строка 22 · prototype

```
UE_API void AGameplayAbilityTargetActor_GroundTrace::StartTargeting(UGameplayAbility * InAbility)
```

[Разбор связанной реализации](symbols-0614.md#sym-613091)

<a id="sym-615758"></a>

## AGameplayAbilityTargetActor_GroundTrace::PerformTrace

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_GroundTrace.h, строка 35 · prototype

```
UE_API FHitResult AGameplayAbilityTargetActor_GroundTrace::PerformTrace(AActor * InSourceActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613093)

<a id="sym-615759"></a>

## AGameplayAbilityTargetActor_GroundTrace::IsConfirmTargetingAllowed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_GroundTrace.h, строка 37 · prototype

```
UE_API bool AGameplayAbilityTargetActor_GroundTrace::IsConfirmTargetingAllowed()
```

[Разбор связанной реализации](symbols-0614.md#sym-613094)

<a id="sym-615760"></a>

## AGameplayAbilityTargetActor_GroundTrace::AdjustCollisionResultForShape

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_GroundTrace.h, строка 39 · prototype

```
UE_API bool AGameplayAbilityTargetActor_GroundTrace::AdjustCollisionResultForShape(const FVector OriginalStartPoint,const FVector OriginalEndPoint,const FCollisionQueryParams Params,FHitResult & OutHitResult) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613092)

<a id="sym-615761"></a>

## AGameplayAbilityTargetActor_Radius::StartTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_Radius.h, строка 23 · prototype

```
UE_API void AGameplayAbilityTargetActor_Radius::StartTargeting(UGameplayAbility * Ability)
```

[Разбор связанной реализации](symbols-0614.md#sym-613096)

<a id="sym-615762"></a>

## AGameplayAbilityTargetActor_Radius::ConfirmTargetingAndContinue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_Radius.h, строка 25 · prototype

```
UE_API void AGameplayAbilityTargetActor_Radius::ConfirmTargetingAndContinue()
```

[Разбор связанной реализации](symbols-0614.md#sym-613097)

<a id="sym-615763"></a>

## AGameplayAbilityTargetActor_Radius::PerformOverlap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_Radius.h, строка 33 · prototype

```
UE_API TArray<TWeakObjectPtr<AActor>> AGameplayAbilityTargetActor_Radius::PerformOverlap(const FVector & Origin)
```

[Разбор связанной реализации](symbols-0614.md#sym-613099)

<a id="sym-615764"></a>

## AGameplayAbilityTargetActor_Radius::MakeTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_Radius.h, строка 35 · prototype

```
UE_API FGameplayAbilityTargetDataHandle AGameplayAbilityTargetActor_Radius::MakeTargetData(const TArray<TWeakObjectPtr<AActor>> & Actors,const FVector & Origin) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613098)

<a id="sym-615765"></a>

## AGameplayAbilityTargetActor_SingleLineTrace::PerformTrace

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_SingleLineTrace.h, строка 19 · prototype

```
UE_API FHitResult AGameplayAbilityTargetActor_SingleLineTrace::PerformTrace(AActor * InSourceActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613101)

<a id="sym-615766"></a>

## AGameplayAbilityTargetActor_Trace::EndPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_Trace.h, строка 27 · prototype

```
UE_API void AGameplayAbilityTargetActor_Trace::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0614.md#sym-613103)

<a id="sym-615767"></a>

## AGameplayAbilityTargetActor_Trace::LineTraceWithFilter

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_Trace.h, строка 30 · prototype

```
UE_API void AGameplayAbilityTargetActor_Trace::LineTraceWithFilter(FHitResult & OutHitResult,const UWorld * World,const FGameplayTargetDataFilterHandle FilterHandle,const FVector & Start,const FVector & End,FName ProfileName,const FCollisionQueryParams Params)
```

[Разбор связанной реализации](symbols-0614.md#sym-613104)

Комментарий исходника

```
Traces as normal, but will manually filter all hit actors
```

<a id="sym-615768"></a>

## AGameplayAbilityTargetActor_Trace::SweepWithFilter

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_Trace.h, строка 33 · prototype

```
UE_API void AGameplayAbilityTargetActor_Trace::SweepWithFilter(FHitResult & OutHitResult,const UWorld * World,const FGameplayTargetDataFilterHandle FilterHandle,const FVector & Start,const FVector & End,const FQuat & Rotation,const FCollisionShape CollisionShape,FName ProfileName,const FCollisionQueryParams Params)
```

[Разбор связанной реализации](symbols-0614.md#sym-613105)

Комментарий исходника

```
Sweeps as normal, but will manually filter all hit actors
```

<a id="sym-615769"></a>

## AGameplayAbilityTargetActor_Trace::AimWithPlayerController

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_Trace.h, строка 35 · prototype

```
UE_API void AGameplayAbilityTargetActor_Trace::AimWithPlayerController(const AActor * InSourceActor,FCollisionQueryParams Params,const FVector & TraceStart,FVector & OutTraceEnd,bool bIgnorePitch=false) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613106)

<a id="sym-615770"></a>

## AGameplayAbilityTargetActor_Trace::ClipCameraRayToAbilityRange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_Trace.h, строка 37 · prototype

```
UE_API bool AGameplayAbilityTargetActor_Trace::ClipCameraRayToAbilityRange(FVector CameraLocation,FVector CameraDirection,FVector AbilityCenter,float AbilityRange,FVector & ClippedPosition)
```

[Разбор связанной реализации](symbols-0614.md#sym-613107)

<a id="sym-615771"></a>

## AGameplayAbilityTargetActor_Trace::StartTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_Trace.h, строка 39 · prototype

```
UE_API void AGameplayAbilityTargetActor_Trace::StartTargeting(UGameplayAbility * Ability)
```

[Разбор связанной реализации](symbols-0614.md#sym-613108)

<a id="sym-615772"></a>

## AGameplayAbilityTargetActor_Trace::ConfirmTargetingAndContinue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_Trace.h, строка 41 · prototype

```
UE_API void AGameplayAbilityTargetActor_Trace::ConfirmTargetingAndContinue()
```

[Разбор связанной реализации](symbols-0614.md#sym-613110)

<a id="sym-615773"></a>

## AGameplayAbilityTargetActor_Trace::Tick

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_Trace.h, строка 43 · prototype

```
UE_API void AGameplayAbilityTargetActor_Trace::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0614.md#sym-613109)

<a id="sym-615774"></a>

## AGameplayAbilityTargetActor_Trace::PerformTrace

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_Trace.h, строка 56 · prototype

```
FHitResult AGameplayAbilityTargetActor_Trace::PerformTrace(AActor * InSourceActor)
```

Явное объявление · строки 56–56

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-615775"></a>

## AGameplayAbilityTargetActor_Trace::MakeTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetActor_Trace.h, строка 58 · prototype

```
UE_API FGameplayAbilityTargetDataHandle AGameplayAbilityTargetActor_Trace::MakeTargetData(const FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613111)

<a id="sym-615776"></a>

## FGameplayTargetDataFilter::~FGameplayTargetDataFilter

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetDataFilter.h, строка 31 · prototype

```
GENERATED_USTRUCT_BODY () FGameplayTargetDataFilter::~FGameplayTargetDataFilter()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-615777"></a>

## FGameplayTargetDataFilter::FilterPassesForActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetDataFilter.h, строка 34 · function

```
bool FGameplayTargetDataFilter::FilterPassesForActor(const AActor * ActorToBeFiltered) const
```

AST · строки 34–61

```
36 Выбор ветви — switch (SelfFilter.GetValue())
38   Ветка ETargetDataFilterSelf::Type::TDFS_NoOthers
39     Если (ActorToBeFiltered != SelfActor)
41       Возвращает (bReverseFilter ^ false)
43     Выходит из ближайшего цикла или switch — break;
44   Ветка ETargetDataFilterSelf::Type::TDFS_NoSelf
45     Если (ActorToBeFiltered == SelfActor)
47       Возвращает (bReverseFilter ^ false)
49     Выходит из ближайшего цикла или switch — break;
50   Ветка ETargetDataFilterSelf::Type::TDFS_Any
51   Ветка default
52     Выходит из ближайшего цикла или switch — break;
55 Если (RequiredActorClass && !ActorToBeFiltered->IsA(RequiredActorClass))
57   Возвращает (bReverseFilter ^ false)
60 Возвращает (bReverseFilter ^ true)
```

<a id="sym-615778"></a>

## FGameplayTargetDataFilter::InitializeFilterContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetDataFilter.h, строка 64 · prototype

```
UE_API void FGameplayTargetDataFilter::InitializeFilterContext(AActor * FilterActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613112)

Комментарий исходника

```
Initializes SelfActor
```

<a id="sym-615779"></a>

## FGameplayTargetDataFilterHandle::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetDataFilter.h, строка 87 · prototype

```
FGameplayTargetDataFilterHandle::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-615780"></a>

## FGameplayTargetDataFilterHandle::FilterPassesForActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetDataFilter.h, строка 92 · function

```
bool FGameplayTargetDataFilterHandle::FilterPassesForActor(const AActor * ActorToBeFiltered) const
```

AST · строки 92–109

```
94 Если (!ActorToBeFiltered)
98   Возвращает (Filter.IsValid() == false)
101 Если (Filter.IsValid())
103   Если (!Filter.Get()->FilterPassesForActor(ActorToBeFiltered))
105     Возвращает false
108 Возвращает true
```

<a id="sym-615781"></a>

## FGameplayTargetDataFilterHandle::FilterPassesForActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetDataFilter.h, строка 111 · function

```
bool FGameplayTargetDataFilterHandle::FilterPassesForActor(const TWeakObjectPtr<AActor> ActorToBeFiltered) const
```

AST · строки 111–114

```
113 Возвращает FilterPassesForActor(ActorToBeFiltered.Get())
```

<a id="sym-615782"></a>

## FGameplayTargetDataFilterHandle::operator ()

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetDataFilter.h, строка 116 · function

```
bool FGameplayTargetDataFilterHandle::operator ()(const TWeakObjectPtr<AActor> ActorToBeFiltered) const
```

AST · строки 116–119

```
118 Возвращает FilterPassesForActor(ActorToBeFiltered.Get())
```

<a id="sym-615783"></a>

## FGameplayTargetDataFilterHandle::operator ()

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetDataFilter.h, строка 121 · function

```
bool FGameplayTargetDataFilterHandle::operator ()(const AActor * ActorToBeFiltered) const
```

Возвращает результат FilterPassesForActor с аргументами ActorToBeFiltered. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает FilterPassesForActor(ActorToBeFiltered)
```

<a id="sym-615784"></a>

## FGameplayAbilityTargetDataDeleter::operator ()

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 51 · prototype

```
UE_API void FGameplayAbilityTargetDataDeleter::operator ()(FGameplayAbilityTargetData * Object) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614216)

<a id="sym-615785"></a>

## FGameplayAbilityTargetData::~FGameplayAbilityTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 84 · prototype

```
GENERATED_USTRUCT_BODY () FGameplayAbilityTargetData::~FGameplayAbilityTargetData()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-615786"></a>

## FGameplayAbilityTargetData::ApplyGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 87 · prototype

```
UE_API TArray<FActiveGameplayEffectHandle> FGameplayAbilityTargetData::ApplyGameplayEffect(const UGameplayEffect * GameplayEffect,const FGameplayEffectContextHandle & InEffectContext,float Level,FPredictionKey PredictionKey=FPredictionKey ())
```

[Разбор связанной реализации](symbols-0615.md#sym-614208)

Комментарий исходника

```
Applies a gameplay effect to each target represented
```

<a id="sym-615787"></a>

## FGameplayAbilityTargetData::ApplyGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 90 · prototype

```
UE_API TArray<FActiveGameplayEffectHandle> FGameplayAbilityTargetData::ApplyGameplayEffectSpec(FGameplayEffectSpec & Spec,FPredictionKey PredictionKey=FPredictionKey ())
```

[Разбор связанной реализации](symbols-0615.md#sym-614209)

Комментарий исходника

```
Applies a previously created gameplay effect spec to each target represented
```

<a id="sym-615788"></a>

## FGameplayAbilityTargetData::AddTargetDataToContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 93 · prototype

```
UE_API void FGameplayAbilityTargetData::AddTargetDataToContext(FGameplayEffectContextHandle & Context,bool bIncludeActorArray) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614210)

Комментарий исходника

```
Modifies the context and adds this target data to the target data handle stored within
```

<a id="sym-615789"></a>

## FGameplayAbilityTargetData::GetActors

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 96 · function

```
TArray<TWeakObjectPtr<AActor>> FGameplayAbilityTargetData::GetActors() const
```

AST · строки 96–99

```
98 Возвращает TArray<TWeakObjectPtr<AActor>>()
```

<a id="sym-615790"></a>

## FGameplayAbilityTargetData::SetActors

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 102 · function

```
bool FGameplayAbilityTargetData::SetActors(TArray<TWeakObjectPtr<AActor>> NewActorArray)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–106

```
105 Возвращает false
```

<a id="sym-615791"></a>

## FGameplayAbilityTargetData::HasHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 109 · function

```
bool FGameplayAbilityTargetData::HasHitResult() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–112

```
111 Возвращает false
```

<a id="sym-615792"></a>

## FGameplayAbilityTargetData::GetHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 115 · function

```
const FHitResult * FGameplayAbilityTargetData::GetHitResult() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 115–118

```
117 Возвращает nullptr
```

<a id="sym-615793"></a>

## FGameplayAbilityTargetData::HasOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 121 · function

```
bool FGameplayAbilityTargetData::HasOrigin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–124

```
123 Возвращает false
```

<a id="sym-615794"></a>

## FGameplayAbilityTargetData::GetOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 127 · function

```
FTransform FGameplayAbilityTargetData::GetOrigin() const
```

AST · строки 127–130

```
129 Возвращает FTransform::Identity
```

<a id="sym-615795"></a>

## FGameplayAbilityTargetData::HasEndPoint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 133 · function

```
bool FGameplayAbilityTargetData::HasEndPoint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 133–136

```
135 Возвращает false
```

<a id="sym-615796"></a>

## FGameplayAbilityTargetData::GetEndPoint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 139 · function

```
FVector FGameplayAbilityTargetData::GetEndPoint() const
```

AST · строки 139–142

```
141 Возвращает FVector::ZeroVector
```

<a id="sym-615797"></a>

## FGameplayAbilityTargetData::GetEndPointTransform

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 145 · function

```
FTransform FGameplayAbilityTargetData::GetEndPointTransform() const
```

AST · строки 145–148

```
147 Возвращает FTransform(GetEndPoint())
```

<a id="sym-615798"></a>

## FGameplayAbilityTargetData::GetScriptStruct

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 151 · function

```
UScriptStruct * FGameplayAbilityTargetData::GetScriptStruct() const
```

Возвращает результат FGameplayAbilityTargetData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает FGameplayAbilityTargetData::StaticStruct()
```

<a id="sym-615799"></a>

## FGameplayAbilityTargetData::ToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 157 · prototype

```
UE_API FString FGameplayAbilityTargetData::ToString() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614211)

Комментарий исходника

```
Returns a debug string representation
```

<a id="sym-615800"></a>

## FGameplayAbilityTargetData::ShouldCheckForTargetActorSwap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 160 · function

```
bool FGameplayAbilityTargetData::ShouldCheckForTargetActorSwap() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 160–163

```
162 Возвращает false
```

<a id="sym-615801"></a>

## FGameplayAbilityTargetData::ReplaceHitWith

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 165 · function

```
void FGameplayAbilityTargetData::ReplaceHitWith(AActor * NewHitActor,const FHitResult * NewHitResult)
```

AST · строки 165–168

```
166 Пустое тело функции.
```

<a id="sym-615802"></a>

## FGameplayAbilityTargetDataHandle::FGameplayAbilityTargetDataHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 206 · function

```
GENERATED_USTRUCT_BODY () FGameplayAbilityTargetDataHandle::FGameplayAbilityTargetDataHandle()
```

AST · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-615803"></a>

## FGameplayAbilityTargetDataHandle::FGameplayAbilityTargetDataHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 207 · function

```
FGameplayAbilityTargetDataHandle::FGameplayAbilityTargetDataHandle(FGameplayAbilityTargetData * DataPtr)
```

AST · строки 207–210

```
209 Вызывает Data.Add(TSharedPtr<FGameplayAbilityTargetData>(DataPtr))
```

<a id="sym-615804"></a>

## FGameplayAbilityTargetDataHandle::FGameplayAbilityTargetDataHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 212 · function

```
FGameplayAbilityTargetDataHandle::FGameplayAbilityTargetDataHandle(FGameplayAbilityTargetDataHandle && Other)
```

AST · строки 212–212

```
212 Инициализирует — : UniqueId(Other.UniqueId), Data(MoveTemp(Other.Data))
212 Пустое тело функции.
```

<a id="sym-615805"></a>

## FGameplayAbilityTargetDataHandle::FGameplayAbilityTargetDataHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 213 · function

```
FGameplayAbilityTargetDataHandle::FGameplayAbilityTargetDataHandle(const FGameplayAbilityTargetDataHandle & Other)
```

AST · строки 213–213

```
213 Инициализирует — : UniqueId(Other.UniqueId), Data(Other.Data)
213 Пустое тело функции.
```

<a id="sym-615806"></a>

## FGameplayAbilityTargetDataHandle::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 215 · function

```
FGameplayAbilityTargetDataHandle & FGameplayAbilityTargetDataHandle::operator =(FGameplayAbilityTargetDataHandle && Other)
```

Границы Ctags · строки 215–215

```
215 Записывает в UniqueId значение Other.UniqueId
215 Записывает в Data значение MoveTemp(Other.Data)
215 Возвращает *this
```

<a id="sym-615807"></a>

## FGameplayAbilityTargetDataHandle::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 216 · function

```
FGameplayAbilityTargetDataHandle & FGameplayAbilityTargetDataHandle::operator =(const FGameplayAbilityTargetDataHandle & Other)
```

Границы Ctags · строки 216–216

```
216 Записывает в UniqueId значение Other.UniqueId
216 Записывает в Data значение Other.Data
216 Возвращает *this
```

<a id="sym-615808"></a>

## FGameplayAbilityTargetDataHandle::Clear

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 224 · function

```
void FGameplayAbilityTargetDataHandle::Clear()
```

Передаёт управление Data.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает Data.Reset()
```

<a id="sym-615809"></a>

## FGameplayAbilityTargetDataHandle::Num

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 230 · function

```
int32 FGameplayAbilityTargetDataHandle::Num() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает Data.Num()
```

<a id="sym-615810"></a>

## FGameplayAbilityTargetDataHandle::IsValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 236 · function

```
bool FGameplayAbilityTargetDataHandle::IsValid(int32 Index) const
```

AST · строки 236–239

```
238 Возвращает (Data.IsValidIndex(Index) && Data[Index].IsValid())
```

<a id="sym-615811"></a>

## FGameplayAbilityTargetDataHandle::Get

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 242 · function

```
const FGameplayAbilityTargetData * FGameplayAbilityTargetDataHandle::Get(int32 Index) const
```

AST · строки 242–245

```
244 Возвращает IsValid(Index) ? Data[Index].Get() : nullptr
```

<a id="sym-615812"></a>

## FGameplayAbilityTargetDataHandle::Get

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 248 · function

```
FGameplayAbilityTargetData * FGameplayAbilityTargetDataHandle::Get(int32 Index)
```

AST · строки 248–251

```
250 Возвращает IsValid(Index) ? Data[Index].Get() : nullptr
```

<a id="sym-615813"></a>

## FGameplayAbilityTargetDataHandle::Add

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 254 · function

```
void FGameplayAbilityTargetDataHandle::Add(FGameplayAbilityTargetData * DataPtr)
```

AST · строки 254–257

```
256 Вызывает Data.Add(TSharedPtr<FGameplayAbilityTargetData>(DataPtr))
```

<a id="sym-615814"></a>

## FGameplayAbilityTargetDataHandle::Append

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 260 · function

```
void FGameplayAbilityTargetDataHandle::Append(const FGameplayAbilityTargetDataHandle & OtherHandle)
```

Передаёт управление Data.Append с аргументами OtherHandle.Data. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает Data.Append(OtherHandle.Data)
```

<a id="sym-615815"></a>

## FGameplayAbilityTargetDataHandle::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 266 · prototype

```
UE_API bool FGameplayAbilityTargetDataHandle::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0615.md#sym-614217)

Комментарий исходника

```
Serialize for networking, handles polymorphism
```

<a id="sym-615816"></a>

## FGameplayAbilityTargetDataHandle::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 269 · function

```
bool FGameplayAbilityTargetDataHandle::operator ==(const FGameplayAbilityTargetDataHandle & Other) const
```

AST · строки 269–288

```
272 Если (Data.Num() != Other.Data.Num())
274   Возвращает false
276 Цикл — for (int32 i = 0; i < Data.Num(); ++i)
278   Если (Data[i].IsValid() != Other.Data[i].IsValid())
280     Возвращает false
282   Если (Data[i].Get() != Other.Data[i].Get())
284     Возвращает false
287 Возвращает true
```

<a id="sym-615817"></a>

## FGameplayAbilityTargetDataHandle::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 291 · function

```
bool FGameplayAbilityTargetDataHandle::operator !=(const FGameplayAbilityTargetDataHandle & Other) const
```

AST · строки 291–294

```
293 Возвращает !(FGameplayAbilityTargetDataHandle::operator==(Other))
```

<a id="sym-615818"></a>

## FGameplayAbilityTargetingLocationInfoFixLayout::~FGameplayAbilityTargetingLocationInfoFixLayout

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 311 · prototype

```
FGameplayAbilityTargetingLocationInfoFixLayout::~FGameplayAbilityTargetingLocationInfoFixLayout()
```

Явное объявление · строки 311–311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-615819"></a>

## FGameplayAbilityTargetingLocationInfo::FGameplayAbilityTargetingLocationInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 323 · function

```
GENERATED_USTRUCT_BODY () FGameplayAbilityTargetingLocationInfo::FGameplayAbilityTargetingLocationInfo()
```

AST · строки 323–328

```
324 Инициализирует — : SourceActor(nullptr) , SourceComponent(nullptr) , SourceAbility(nullptr) , LocationType(EGameplayAbilityTargetingLocationType::LiteralTransform)
328 Пустое тело функции.
```

<a id="sym-615820"></a>

## FGameplayAbilityTargetingLocationInfo::~FGameplayAbilityTargetingLocationInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 330 · prototype

```
FGameplayAbilityTargetingLocationInfo::~FGameplayAbilityTargetingLocationInfo()
```

Явное объявление · строки 330–330

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-615821"></a>

## FGameplayAbilityTargetingLocationInfo::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 332 · function

```
void FGameplayAbilityTargetingLocationInfo::operator =(const FGameplayAbilityTargetingLocationInfo & Other)
```

AST · строки 332–340

```
334 Записывает в LocationType значение Other.LocationType
335 Записывает в LiteralTransform значение Other.LiteralTransform
336 Записывает в SourceActor значение Other.SourceActor
337 Записывает в SourceComponent значение Other.SourceComponent
338 Записывает в SourceAbility значение Other.SourceAbility
339 Записывает в SourceSocketName значение Other.SourceSocketName
```

<a id="sym-615822"></a>

## FGameplayAbilityTargetingLocationInfo::GetTargetingTransform

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 343 · prototype

```
UE_API FTransform FGameplayAbilityTargetingLocationInfo::GetTargetingTransform() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614212)

Комментарий исходника

```
Converts internal format into a literal world space transform
```

<a id="sym-615823"></a>

## FGameplayAbilityTargetingLocationInfo::MakeTargetDataHandleFromHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 345 · prototype

```
UE_API FGameplayAbilityTargetDataHandle FGameplayAbilityTargetingLocationInfo::MakeTargetDataHandleFromHitResult(TWeakObjectPtr<UGameplayAbility> Ability,const FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614213)

Комментарий исходника

```
Initializes new target data and fills in with hit results
```

<a id="sym-615824"></a>

## FGameplayAbilityTargetingLocationInfo::MakeTargetDataHandleFromHitResults

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 346 · prototype

```
UE_API FGameplayAbilityTargetDataHandle FGameplayAbilityTargetingLocationInfo::MakeTargetDataHandleFromHitResults(TWeakObjectPtr<UGameplayAbility> Ability,const TArray<FHitResult> & HitResults) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614214)

<a id="sym-615825"></a>

## FGameplayAbilityTargetingLocationInfo::MakeTargetDataHandleFromActors

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 349 · prototype

```
UE_API FGameplayAbilityTargetDataHandle FGameplayAbilityTargetingLocationInfo::MakeTargetDataHandleFromActors(const TArray<TWeakObjectPtr<AActor>> & TargetActors,bool OneActorPerHandle=false) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614215)

Комментарий исходника

```
Initializes new actor list target data, and sets this as the origin
```

<a id="sym-615826"></a>

## FGameplayAbilityTargetingLocationInfo::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 376 · prototype

```
UE_API bool FGameplayAbilityTargetingLocationInfo::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0615.md#sym-614218)

Комментарий исходника

```
Optimized serialize function
```

<a id="sym-615827"></a>

## FGameplayAbilityTargetData_LocationInfo::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 392 · prototype

```
FGameplayAbilityTargetData_LocationInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-615828"></a>

## FGameplayAbilityTargetData_LocationInfo::HasOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 404 · function

```
bool FGameplayAbilityTargetData_LocationInfo::HasOrigin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 404–407

```
406 Возвращает true
```

<a id="sym-615829"></a>

## FGameplayAbilityTargetData_LocationInfo::GetOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 409 · function

```
FTransform FGameplayAbilityTargetData_LocationInfo::GetOrigin() const
```

Возвращает результат SourceLocation.GetTargetingTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает SourceLocation.GetTargetingTransform()
```

<a id="sym-615830"></a>

## FGameplayAbilityTargetData_LocationInfo::HasEndPoint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 416 · function

```
bool FGameplayAbilityTargetData_LocationInfo::HasEndPoint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 416–419

```
418 Возвращает true
```

<a id="sym-615831"></a>

## FGameplayAbilityTargetData_LocationInfo::GetEndPoint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 421 · function

```
FVector FGameplayAbilityTargetData_LocationInfo::GetEndPoint() const
```

AST · строки 421–424

```
423 Возвращает TargetLocation.GetTargetingTransform().GetLocation()
```

<a id="sym-615832"></a>

## FGameplayAbilityTargetData_LocationInfo::GetEndPointTransform

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 426 · function

```
FTransform FGameplayAbilityTargetData_LocationInfo::GetEndPointTransform() const
```

Возвращает результат TargetLocation.GetTargetingTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–429

```
428 Возвращает TargetLocation.GetTargetingTransform()
```

<a id="sym-615833"></a>

## FGameplayAbilityTargetData_LocationInfo::GetScriptStruct

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 433 · function

```
UScriptStruct * FGameplayAbilityTargetData_LocationInfo::GetScriptStruct() const
```

Возвращает результат FGameplayAbilityTargetData_LocationInfo::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает FGameplayAbilityTargetData_LocationInfo::StaticStruct()
```

<a id="sym-615834"></a>

## FGameplayAbilityTargetData_LocationInfo::ToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 438 · function

```
FString FGameplayAbilityTargetData_LocationInfo::ToString() const
```

Возвращает результат TEXT с аргументами "FGameplayAbilityTargetData_LocationInfo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–441

```
440 Возвращает TEXT("FGameplayAbilityTargetData_LocationInfo")
```

<a id="sym-615835"></a>

## FGameplayAbilityTargetData_LocationInfo::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 443 · prototype

```
UE_API bool FGameplayAbilityTargetData_LocationInfo::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0615.md#sym-614219)

<a id="sym-615836"></a>

## FGameplayAbilityTargetData_ActorArray::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 459 · prototype

```
FGameplayAbilityTargetData_ActorArray::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-615837"></a>

## FGameplayAbilityTargetData_ActorArray::GetActors

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 469 · function

```
TArray<TWeakObjectPtr<AActor>> FGameplayAbilityTargetData_ActorArray::GetActors() const
```

AST · строки 469–472

```
471 Возвращает TargetActorArray
```

<a id="sym-615838"></a>

## FGameplayAbilityTargetData_ActorArray::SetActors

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 474 · function

```
bool FGameplayAbilityTargetData_ActorArray::SetActors(TArray<TWeakObjectPtr<AActor>> NewActorArray)
```

AST · строки 474–478

```
476 Записывает в TargetActorArray значение NewActorArray
477 Возвращает true
```

<a id="sym-615839"></a>

## FGameplayAbilityTargetData_ActorArray::HasOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 482 · function

```
bool FGameplayAbilityTargetData_ActorArray::HasOrigin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 482–485

```
484 Возвращает true
```

<a id="sym-615840"></a>

## FGameplayAbilityTargetData_ActorArray::GetOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 487 · function

```
FTransform FGameplayAbilityTargetData_ActorArray::GetOrigin() const
```

AST · строки 487–505

```
489 Объявляет — FTransform ReturnTransform = SourceLocation.GetTargetingTransform();
492 Цикл — for (int32 i = 0; i < TargetActorArray.Num(); ++i)
494   Если (TargetActorArray[i].IsValid())
496     Объявляет — FVector Direction = (TargetActorArray[i].Get()->GetActorLocation() - ReturnTransform.GetLocation()).GetSafeNormal();
497     Если (Direction.IsNormalized())
499       Вызывает ReturnTransform.SetRotation(Direction.Rotation().Quaternion())
500       Выходит из ближайшего цикла или switch — break;
504 Возвращает ReturnTransform
```

<a id="sym-615841"></a>

## FGameplayAbilityTargetData_ActorArray::HasEndPoint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 509 · function

```
bool FGameplayAbilityTargetData_ActorArray::HasEndPoint() const
```

AST · строки 509–520

```
512 Цикл — for (int32 i = 0; i < TargetActorArray.Num(); ++i)
514   Если (TargetActorArray[i].IsValid())
516     Возвращает true
519 Возвращает false
```

<a id="sym-615842"></a>

## FGameplayAbilityTargetData_ActorArray::GetEndPoint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 522 · function

```
FVector FGameplayAbilityTargetData_ActorArray::GetEndPoint() const
```

AST · строки 522–532

```
524 Цикл — for (int32 i = 0; i < TargetActorArray.Num(); ++i)
526   Если (TargetActorArray[i].IsValid())
528     Возвращает TargetActorArray[i].Get()->GetActorLocation()
531 Возвращает FVector::ZeroVector
```

<a id="sym-615843"></a>

## FGameplayAbilityTargetData_ActorArray::GetScriptStruct

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 536 · function

```
UScriptStruct * FGameplayAbilityTargetData_ActorArray::GetScriptStruct() const
```

Возвращает результат FGameplayAbilityTargetData_ActorArray::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает FGameplayAbilityTargetData_ActorArray::StaticStruct()
```

<a id="sym-615844"></a>

## FGameplayAbilityTargetData_ActorArray::ToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 541 · function

```
FString FGameplayAbilityTargetData_ActorArray::ToString() const
```

Возвращает результат TEXT с аргументами "FGameplayAbilityTargetData_ActorArray". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–544

```
543 Возвращает TEXT("FGameplayAbilityTargetData_ActorArray")
```

<a id="sym-615845"></a>

## FGameplayAbilityTargetData_ActorArray::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 546 · prototype

```
UE_API bool FGameplayAbilityTargetData_ActorArray::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0615.md#sym-614220)

<a id="sym-615846"></a>

## FGameplayAbilityTargetData_SingleTargetHit::FGameplayAbilityTargetData_SingleTargetHit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 564 · function

```
GENERATED_USTRUCT_BODY () FGameplayAbilityTargetData_SingleTargetHit::FGameplayAbilityTargetData_SingleTargetHit()
```

AST · строки 564–565

```
565 Пустое тело функции.
```

<a id="sym-615847"></a>

## FGameplayAbilityTargetData_SingleTargetHit::FGameplayAbilityTargetData_SingleTargetHit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 567 · function

```
FGameplayAbilityTargetData_SingleTargetHit::FGameplayAbilityTargetData_SingleTargetHit(FHitResult InHitResult)
```

AST · строки 567–569

```
568 Инициализирует — : HitResult(MoveTemp(InHitResult))
569 Пустое тело функции.
```

<a id="sym-615848"></a>

## FGameplayAbilityTargetData_SingleTargetHit::GetActors

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 573 · function

```
TArray<TWeakObjectPtr<AActor>> FGameplayAbilityTargetData_SingleTargetHit::GetActors() const
```

AST · строки 573–581

```
575 Объявляет — TArray<TWeakObjectPtr<AActor> > Actors;
576 Если (HitResult.HasValidHitObjectHandle())
578   Вызывает Actors.Push(HitResult.HitObjectHandle.FetchActor())
580 Возвращает Actors
```

<a id="sym-615849"></a>

## FGameplayAbilityTargetData_SingleTargetHit::HasHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 587 · function

```
bool FGameplayAbilityTargetData_SingleTargetHit::HasHitResult() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 587–590

```
589 Возвращает true
```

<a id="sym-615850"></a>

## FGameplayAbilityTargetData_SingleTargetHit::GetHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 592 · function

```
const FHitResult * FGameplayAbilityTargetData_SingleTargetHit::GetHitResult() const
```

Применяет унарный оператор & к HitResult и возвращает результат.

AST · строки 592–595

```
594 Возвращает &HitResult
```

<a id="sym-615851"></a>

## FGameplayAbilityTargetData_SingleTargetHit::HasOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 597 · function

```
bool FGameplayAbilityTargetData_SingleTargetHit::HasOrigin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 597–600

```
599 Возвращает true
```

<a id="sym-615852"></a>

## FGameplayAbilityTargetData_SingleTargetHit::GetOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 602 · function

```
FTransform FGameplayAbilityTargetData_SingleTargetHit::GetOrigin() const
```

AST · строки 602–605

```
604 Возвращает FTransform((HitResult.TraceEnd - HitResult.TraceStart).Rotation(), HitResult.TraceStart)
```

<a id="sym-615853"></a>

## FGameplayAbilityTargetData_SingleTargetHit::HasEndPoint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 607 · function

```
bool FGameplayAbilityTargetData_SingleTargetHit::HasEndPoint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 607–610

```
609 Возвращает true
```

<a id="sym-615854"></a>

## FGameplayAbilityTargetData_SingleTargetHit::GetEndPoint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 612 · function

```
FVector FGameplayAbilityTargetData_SingleTargetHit::GetEndPoint() const
```

AST · строки 612–615

```
614 Возвращает HitResult.Location
```

<a id="sym-615855"></a>

## FGameplayAbilityTargetData_SingleTargetHit::ReplaceHitWith

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 617 · function

```
void FGameplayAbilityTargetData_SingleTargetHit::ReplaceHitWith(AActor * NewHitActor,const FHitResult * NewHitResult)
```

AST · строки 617–626

```
619 Записывает в bHitReplaced значение true
621 Записывает в HitResult значение FHitResult()
622 Если (NewHitResult != nullptr)
624   Записывает в HitResult значение *NewHitResult
```

<a id="sym-615856"></a>

## FGameplayAbilityTargetData_SingleTargetHit::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 637 · prototype

```
UE_API bool FGameplayAbilityTargetData_SingleTargetHit::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0615.md#sym-614221)

<a id="sym-615857"></a>

## FGameplayAbilityTargetData_SingleTargetHit::GetScriptStruct

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 639 · function

```
UScriptStruct * FGameplayAbilityTargetData_SingleTargetHit::GetScriptStruct() const
```

Возвращает результат FGameplayAbilityTargetData_SingleTargetHit::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–642

```
641 Возвращает FGameplayAbilityTargetData_SingleTargetHit::StaticStruct()
```

<a id="sym-615858"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 655 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FAbilityTargetData,const FGameplayAbilityTargetDataHandle &)
```

Явное объявление · строки 655–655

```
Объявляет многоадресный делегат. Аргументы объявления — (FAbilityTargetData,const FGameplayAbilityTargetDataHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-615859"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 658 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FAbilityTargetDataSetDelegate,const FGameplayAbilityTargetDataHandle &,FGameplayTag)
```

Явное объявление · строки 658–658

```
Объявляет многоадресный делегат. Аргументы объявления — (FAbilityTargetDataSetDelegate,const FGameplayAbilityTargetDataHandle &,FGameplayTag). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-615860"></a>

## FAbilityReplicatedData::FAbilityReplicatedData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTargetTypes.h, строка 692 · function

```
FAbilityReplicatedData::FAbilityReplicatedData()
```

AST · строки 692–692

```
692 Инициализирует — : bTriggered(false), VectorPayload(ForceInitToZero)
692 Пустое тело функции.
```

<a id="sym-615861"></a>

## FAbilityTriggerData::FAbilityTriggerData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTriggerType.h, строка 31 · function

```
GENERATED_USTRUCT_BODY () FAbilityTriggerData::FAbilityTriggerData()
```

AST · строки 31–33

```
32 Инициализирует — : TriggerSource(EGameplayAbilityTriggerSource::GameplayEvent)
33 Пустое тело функции.
```

<a id="sym-615862"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 31 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAbilitySystemComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-615863"></a>

## FGameplayAbilityActorInfo::~FGameplayAbilityActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 127 · prototype

```
GENERATED_USTRUCT_BODY () FGameplayAbilityActorInfo::~FGameplayAbilityActorInfo()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-615864"></a>

## FGameplayAbilityActorInfo::GetAnimInstance

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 162 · prototype

```
UE_API UAnimInstance * FGameplayAbilityActorInfo::GetAnimInstance() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614225)

Комментарий исходника

```
Accessor to get the affected anim instance from the SkeletalMeshComponent
```

<a id="sym-615865"></a>

## FGameplayAbilityActorInfo::IsLocallyControlled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 165 · prototype

```
UE_API bool FGameplayAbilityActorInfo::IsLocallyControlled() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614226)

Комментарий исходника

```
Returns true if this actor is locally controlled. Only true for players on the client that owns them (differs from APawn::IsLocallyControlled which requires a Controller)
```

<a id="sym-615866"></a>

## FGameplayAbilityActorInfo::IsLocallyControlledPlayer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 168 · prototype

```
UE_API bool FGameplayAbilityActorInfo::IsLocallyControlledPlayer() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614227)

Комментарий исходника

```
Returns true if this actor has a PlayerController that is locally controlled.
```

<a id="sym-615867"></a>

## FGameplayAbilityActorInfo::IsNetAuthority

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 171 · prototype

```
UE_API bool FGameplayAbilityActorInfo::IsNetAuthority() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614228)

Комментарий исходника

```
Returns true if the owning actor has net authority
```

<a id="sym-615868"></a>

## FGameplayAbilityActorInfo::InitFromActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 174 · prototype

```
UE_API void FGameplayAbilityActorInfo::InitFromActor(AActor * OwnerActor,AActor * AvatarActor,UAbilitySystemComponent * InAbilitySystemComponent)
```

[Разбор связанной реализации](symbols-0615.md#sym-614222)

Комментарий исходника

```
Initializes the info from an owning actor. Will set both owner and avatar
```

<a id="sym-615869"></a>

## FGameplayAbilityActorInfo::SetAvatarActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 177 · prototype

```
UE_API void FGameplayAbilityActorInfo::SetAvatarActor(AActor * AvatarActor)
```

[Разбор связанной реализации](symbols-0615.md#sym-614223)

Комментарий исходника

```
Sets a new avatar actor, keeps same owner and ability system component
```

<a id="sym-615870"></a>

## FGameplayAbilityActorInfo::ClearActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 180 · prototype

```
UE_API void FGameplayAbilityActorInfo::ClearActorInfo()
```

[Разбор связанной реализации](symbols-0615.md#sym-614224)

Комментарий исходника

```
Clears out any actor info, both owner and avatar
```

<a id="sym-615871"></a>

## FGameplayAbilityLocalAnimMontage::FGameplayAbilityLocalAnimMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 191 · function

```
GENERATED_USTRUCT_BODY () FGameplayAbilityLocalAnimMontage::FGameplayAbilityLocalAnimMontage()
```

AST · строки 191–194

```
192 Инициализирует — : AnimMontage(nullptr), PlayInstanceId(0), AnimatingAbility(nullptr)
193 Пустое тело функции.
```

<a id="sym-615872"></a>

## FGameplayEventData::FGameplayEventData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 220 · function

```
GENERATED_USTRUCT_BODY () FGameplayEventData::FGameplayEventData()
```

AST · строки 220–227

```
221 Инициализирует — : Instigator(nullptr) , Target(nullptr) , OptionalObject(nullptr) , OptionalObject2(nullptr) , EventMagnitude(0.f)
226 Пустое тело функции.
```

<a id="sym-615873"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 271 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FGameplayEventMulticastDelegate,const FGameplayEventData *)
```

Явное объявление · строки 271–271

```
Объявляет многоадресный делегат. Аргументы объявления — (FGameplayEventMulticastDelegate,const FGameplayEventData *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-615874"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 274 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FGameplayEventTagMulticastDelegate,FGameplayTag,const FGameplayEventData *)
```

Явное объявление · строки 274–274

```
Объявляет многоадресный делегат. Аргументы объявления — (FGameplayEventTagMulticastDelegate,FGameplayTag,const FGameplayEventData *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-615875"></a>

## FAbilityEndedData::FAbilityEndedData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 283 · function

```
GENERATED_USTRUCT_BODY () FAbilityEndedData::FAbilityEndedData()
```

AST · строки 283–288

```
284 Инициализирует — : AbilityThatEnded(nullptr) , bReplicateEndAbility(false) , bWasCancelled(false)
287 Пустое тело функции.
```

<a id="sym-615876"></a>

## FAbilityEndedData::FAbilityEndedData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 290 · function

```
FAbilityEndedData::FAbilityEndedData(UGameplayAbility * InAbility,FGameplayAbilitySpecHandle InHandle,bool bInReplicateEndAbility,bool bInWasCancelled)
```

AST · строки 290–296

```
291 Инициализирует — : AbilityThatEnded(InAbility) , AbilitySpecHandle(InHandle) , bReplicateEndAbility(bInReplicateEndAbility) , bWasCancelled(bInWasCancelled)
295 Пустое тело функции.
```

<a id="sym-615877"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 316 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FGameplayAbilityEndedDelegate,const FAbilityEndedData &)
```

Явное объявление · строки 316–316

```
Объявляет многоадресный делегат. Аргументы объявления — (FGameplayAbilityEndedDelegate,const FAbilityEndedData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-615878"></a>

## FGameplayAbilityInputBinds::FGameplayAbilityInputBinds

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 322 · function

```
FGameplayAbilityInputBinds::FGameplayAbilityInputBinds(FString InConfirmTargetCommand,FString InCancelTargetCommand,FTopLevelAssetPath InEnumPathName,int32 InConfirmTargetInputID=INDEX_NONE,int32 InCancelTargetInputID=INDEX_NONE)
```

AST · строки 322–329

```
323 Инициализирует — : ConfirmTargetCommand(InConfirmTargetCommand) , CancelTargetCommand(InCancelTargetCommand) , EnumPathName(InEnumPathName) , ConfirmTargetInputID(InConfirmTargetInputID) , CancelTargetInputID(InCancelTargetInputID)
328 Пустое тело функции.
```

<a id="sym-615879"></a>

## FGameplayAbilityInputBinds::FGameplayAbilityInputBinds

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 331 · prototype

```
FGameplayAbilityInputBinds::FGameplayAbilityInputBinds(FGameplayAbilityInputBinds &&)
```

Явное объявление · строки 331–331

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-615880"></a>

## FGameplayAbilityInputBinds::FGameplayAbilityInputBinds

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 332 · prototype

```
FGameplayAbilityInputBinds::FGameplayAbilityInputBinds(const FGameplayAbilityInputBinds &)
```

Явное объявление · строки 332–332

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-615881"></a>

## FGameplayAbilityInputBinds::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 333 · prototype

```
FGameplayAbilityInputBinds & FGameplayAbilityInputBinds::operator =(FGameplayAbilityInputBinds &&)
```

Явное объявление · строки 333–333

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-615882"></a>

## FGameplayAbilityInputBinds::operator =

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 334 · prototype

```
FGameplayAbilityInputBinds & FGameplayAbilityInputBinds::operator =(const FGameplayAbilityInputBinds &)
```

Явное объявление · строки 334–334

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-615883"></a>

## FGameplayAbilityInputBinds::GetBindEnum

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 351 · function

```
UEnum * FGameplayAbilityInputBinds::GetBindEnum()
```

AST · строки 351–354

```
353 Возвращает FindObject<UEnum>(EnumPathName)
```

<a id="sym-615884"></a>

## FAttributeDefaults::FAttributeDefaults

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 364 · function

```
GENERATED_USTRUCT_BODY () FAttributeDefaults::FAttributeDefaults()
```

AST · строки 364–366

```
365 Инициализирует — : DefaultStartingTable(nullptr)
366 Пустое тело функции.
```

<a id="sym-615885"></a>

## FAbilityTaskDebugMessage::FAbilityTaskDebugMessage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 382 · function

```
GENERATED_USTRUCT_BODY () FAbilityTaskDebugMessage::FAbilityTaskDebugMessage()
```

AST · строки 382–384

```
383 Инициализирует — : FromTask(nullptr)
384 Пустое тело функции.
```

<a id="sym-615886"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 394 · prototype

```
DECLARE_MULTICAST_DELEGATE(FAbilitySystemComponentPredictionKeyClear)
```

Явное объявление · строки 394–394

```
Объявляет многоадресный делегат. Аргументы объявления — (FAbilitySystemComponentPredictionKeyClear). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-615887"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 397 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FGenericAbilityDelegate,UGameplayAbility *)
```

Явное объявление · строки 397–397

```
Объявляет многоадресный делегат. Аргументы объявления — (FGenericAbilityDelegate,UGameplayAbility *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-615888"></a>

## FServerAbilityRPCBatch::FServerAbilityRPCBatch

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 406 · function

```
FServerAbilityRPCBatch::FServerAbilityRPCBatch()
```

AST · строки 406–409

```
407 Инициализирует — : InputPressed(false), Ended(false), Started(false)
408 Пустое тело функции.
```

<a id="sym-615889"></a>

## FServerAbilityRPCBatch::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 431 · function

```
bool FServerAbilityRPCBatch::operator ==(const FGameplayAbilitySpecHandle & InHandle) const
```

Результат определяет оператор == для левого операнда AbilitySpecHandle и правого операнда InHandle.

AST · строки 431–434

```
433 Возвращает AbilitySpecHandle == InHandle
```

<a id="sym-615890"></a>

## FScopedServerAbilityRPCBatcher::FScopedServerAbilityRPCBatcher

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 441 · prototype

```
UE_API FScopedServerAbilityRPCBatcher::FScopedServerAbilityRPCBatcher(UAbilitySystemComponent * InASC,FGameplayAbilitySpecHandle InAbilityHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613992)

<a id="sym-615891"></a>

## FScopedServerAbilityRPCBatcher::~FScopedServerAbilityRPCBatcher

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 442 · prototype

```
UE_API FScopedServerAbilityRPCBatcher::~FScopedServerAbilityRPCBatcher()
```

[Разбор связанной реализации](symbols-0614.md#sym-613993)

<a id="sym-615892"></a>

## FGameplayAbilitySpecHandleAndPredictionKey::FGameplayAbilitySpecHandleAndPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 458 · function

```
GENERATED_USTRUCT_BODY () FGameplayAbilitySpecHandleAndPredictionKey::FGameplayAbilitySpecHandleAndPredictionKey()
```

AST · строки 458–460

```
459 Инициализирует — : PredictionKeyAtCreation(0)
460 Пустое тело функции.
```

<a id="sym-615893"></a>

## FGameplayAbilitySpecHandleAndPredictionKey::FGameplayAbilitySpecHandleAndPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 462 · function

```
FGameplayAbilitySpecHandleAndPredictionKey::FGameplayAbilitySpecHandleAndPredictionKey(const FGameplayAbilitySpecHandle & HandleRef,const FPredictionKey & PredictionKeyAtCreationRef)
```

AST · строки 462–464

```
463 Инициализирует — : AbilityHandle(HandleRef), PredictionKeyAtCreation(PredictionKeyAtCreationRef.Current)
464 Пустое тело функции.
```

<a id="sym-615894"></a>

## FGameplayAbilitySpecHandleAndPredictionKey::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 466 · function

```
bool FGameplayAbilitySpecHandleAndPredictionKey::operator ==(const FGameplayAbilitySpecHandleAndPredictionKey & Other) const
```

AST · строки 466–469

```
468 Возвращает AbilityHandle == Other.AbilityHandle && PredictionKeyAtCreation == Other.PredictionKeyAtCreation
```

<a id="sym-615895"></a>

## FGameplayAbilitySpecHandleAndPredictionKey::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 471 · function

```
bool FGameplayAbilitySpecHandleAndPredictionKey::operator !=(const FGameplayAbilitySpecHandleAndPredictionKey & Other) const
```

AST · строки 471–474

```
473 Возвращает AbilityHandle != Other.AbilityHandle || PredictionKeyAtCreation != Other.PredictionKeyAtCreation
```

<a id="sym-615896"></a>

## GetTypeHash

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 476 · function

```
uint32 GetTypeHash(const FGameplayAbilitySpecHandleAndPredictionKey & Handle)
```

AST · строки 476–479

```
478 Возвращает GetTypeHash(Handle.AbilityHandle) ^ Handle.PredictionKeyAtCreation
```

<a id="sym-615897"></a>

## FAbilityReplicatedDataCache::FAbilityReplicatedDataCache

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 515 · function

```
FAbilityReplicatedDataCache::FAbilityReplicatedDataCache()
```

AST · строки 515–515

```
515 Инициализирует — : bTargetConfirmed(false), bTargetCancelled(false)
515 Пустое тело функции.
```

<a id="sym-615898"></a>

## FAbilityReplicatedDataCache::~FAbilityReplicatedDataCache

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 516 · prototype

```
FAbilityReplicatedDataCache::~FAbilityReplicatedDataCache()
```

Явное объявление · строки 516–516

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-615899"></a>

## FAbilityReplicatedDataCache::Reset

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 519 · function

```
void FAbilityReplicatedDataCache::Reset()
```

AST · строки 519–530

```
521 Записывает в bTargetConfirmed значение bTargetCancelled = false
522 Записывает в TargetData значение FGameplayAbilityTargetDataHandle()
523 Записывает в ApplicationTag значение FGameplayTag()
524 Записывает в PredictionKey значение FPredictionKey()
525 Цикл — for (int32 i=0; i < (int32) EAbilityGenericReplicatedEvent::MAX; ++i)
527   Записывает в GenericEvents[i].bTriggered значение false
528   Записывает в GenericEvents[i].VectorPayload значение FVector::ZeroVector
```

<a id="sym-615900"></a>

## FAbilityReplicatedDataCache::ResetAll

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 533 · function

```
void FAbilityReplicatedDataCache::ResetAll()
```

AST · строки 533–542

```
535 Вызывает Reset()
536 Вызывает TargetSetDelegate.Clear()
537 Вызывает TargetCancelledDelegate.Clear()
538 Цикл — for (int32 i=0; i < (int32) EAbilityGenericReplicatedEvent::MAX; ++i)
540   Вызывает GenericEvents[i].Delegate.Clear()
```

<a id="sym-615901"></a>

## FGameplayAbilityReplicatedDataContainer::Find

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 556 · prototype

```
TSharedPtr<FAbilityReplicatedDataCache> FGameplayAbilityReplicatedDataContainer::Find(const FGameplayAbilitySpecHandleAndPredictionKey & Key) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614252)

<a id="sym-615902"></a>

## FGameplayAbilityReplicatedDataContainer::FindOrAdd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 557 · prototype

```
TSharedRef<FAbilityReplicatedDataCache> FGameplayAbilityReplicatedDataContainer::FindOrAdd(const FGameplayAbilitySpecHandleAndPredictionKey & Key)
```

[Разбор связанной реализации](symbols-0615.md#sym-614253)

<a id="sym-615903"></a>

## FGameplayAbilityReplicatedDataContainer::Remove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 559 · prototype

```
void FGameplayAbilityReplicatedDataContainer::Remove(const FGameplayAbilitySpecHandleAndPredictionKey & Key)
```

[Разбор связанной реализации](symbols-0615.md#sym-614254)

<a id="sym-615904"></a>

## FGameplayAbilityReplicatedDataContainer::PrintDebug

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityTypes.h, строка 560 · prototype

```
void FGameplayAbilityReplicatedDataContainer::PrintDebug()
```

[Разбор связанной реализации](symbols-0615.md#sym-614255)

<a id="sym-615905"></a>

## FWorldReticleParameters::GENERATED_USTRUCT_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityWorldReticle.h, строка 17 · function

```
FWorldReticleParameters::GENERATED_USTRUCT_BODY()
```

Выполняет присваивание AOEScale из InAOEScale. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 17–23

```
22 Записывает в AOEScale значение InAOEScale
```

<a id="sym-615906"></a>

## AGameplayAbilityWorldReticle::Tick

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityWorldReticle.h, строка 37 · prototype

```
UE_API void AGameplayAbilityWorldReticle::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0614.md#sym-613114)

<a id="sym-615907"></a>

## AGameplayAbilityWorldReticle::IsNetRelevantFor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityWorldReticle.h, строка 41 · prototype

```
UE_API bool AGameplayAbilityWorldReticle::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613116)

<a id="sym-615908"></a>

## AGameplayAbilityWorldReticle::InitializeReticle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityWorldReticle.h, строка 43 · prototype

```
UE_API void AGameplayAbilityWorldReticle::InitializeReticle(AGameplayAbilityTargetActor * InTargetingActor,APlayerController * PlayerController,FWorldReticleParameters InParameters)
```

[Разбор связанной реализации](symbols-0614.md#sym-613115)

<a id="sym-615909"></a>

## AGameplayAbilityWorldReticle::SetIsTargetValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityWorldReticle.h, строка 45 · prototype

```
UE_API void AGameplayAbilityWorldReticle::SetIsTargetValid(bool bNewValue)
```

[Разбор связанной реализации](symbols-0614.md#sym-613117)

<a id="sym-615910"></a>

## AGameplayAbilityWorldReticle::SetIsTargetAnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityWorldReticle.h, строка 46 · prototype

```
UE_API void AGameplayAbilityWorldReticle::SetIsTargetAnActor(bool bNewValue)
```

[Разбор связанной реализации](symbols-0614.md#sym-613118)

<a id="sym-615911"></a>

## AGameplayAbilityWorldReticle::OnValidTargetChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityWorldReticle.h, строка 50 · prototype

```
UE_API void AGameplayAbilityWorldReticle::OnValidTargetChanged(bool bNewValue)
```

Явное объявление · строки 50–50

```
50 Объявляет событие AGameplayAbilityWorldReticle::OnValidTargetChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-615912"></a>

## AGameplayAbilityWorldReticle::OnTargetingAnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityWorldReticle.h, строка 54 · prototype

```
UE_API void AGameplayAbilityWorldReticle::OnTargetingAnActor(bool bNewValue)
```

Явное объявление · строки 54–54

```
54 Объявляет событие AGameplayAbilityWorldReticle::OnTargetingAnActor для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-615913"></a>

## AGameplayAbilityWorldReticle::OnParametersInitialized

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityWorldReticle.h, строка 57 · prototype

```
UE_API void AGameplayAbilityWorldReticle::OnParametersInitialized()
```

Явное объявление · строки 57–57

```
57 Объявляет событие AGameplayAbilityWorldReticle::OnParametersInitialized для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-615914"></a>

## AGameplayAbilityWorldReticle::SetReticleMaterialParamFloat

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityWorldReticle.h, строка 60 · prototype

```
UE_API void AGameplayAbilityWorldReticle::SetReticleMaterialParamFloat(FName ParamName,float value)
```

Явное объявление · строки 60–60

```
60 Объявляет событие AGameplayAbilityWorldReticle::SetReticleMaterialParamFloat для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-615915"></a>

## AGameplayAbilityWorldReticle::SetReticleMaterialParamVector

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityWorldReticle.h, строка 63 · prototype

```
UE_API void AGameplayAbilityWorldReticle::SetReticleMaterialParamVector(FName ParamName,FVector value)
```

Явное объявление · строки 63–63

```
63 Объявляет событие AGameplayAbilityWorldReticle::SetReticleMaterialParamVector для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-615916"></a>

## AGameplayAbilityWorldReticle::FaceTowardSource

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityWorldReticle.h, строка 66 · prototype

```
UE_API void AGameplayAbilityWorldReticle::FaceTowardSource(bool bFaceIn2D)
```

[Разбор связанной реализации](symbols-0614.md#sym-613119)

<a id="sym-615917"></a>

## AGameplayAbilityWorldReticle_ActorVisualization::InitializeReticleVisualizationInformation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityWorldReticle_ActorVisualization.h, строка 22 · prototype

```
void AGameplayAbilityWorldReticle_ActorVisualization::InitializeReticleVisualizationInformation(AGameplayAbilityTargetActor * InTargetingActor,AActor * VisualizationActor,UMaterialInterface * VisualizationMaterial)
```

[Разбор связанной реализации](symbols-0614.md#sym-613121)

<a id="sym-615918"></a>

## AGameplayAbilityWorldReticle_ActorVisualization::EndPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityWorldReticle_ActorVisualization.h, строка 34 · prototype

```
void AGameplayAbilityWorldReticle_ActorVisualization::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0614.md#sym-613122)

Комментарий исходника

```
Overridable function called whenever this actor is being removed from a level
```

<a id="sym-615919"></a>

## AGameplayAbilityWorldReticle_ActorVisualization::GetCollisionComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbilityWorldReticle_ActorVisualization.h, строка 37 · function

```
class:UCapsuleComponent * AGameplayAbilityWorldReticle_ActorVisualization::GetCollisionComponent()
```

AST · строки 37–37

```
37 Возвращает CollisionComponent
```

<a id="sym-615920"></a>

## UGameplayAbility_CharacterJump::CanActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility_CharacterJump.h, строка 23 · prototype

```
UE_API bool UGameplayAbility_CharacterJump::CanActivateAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayTagContainer * SourceTags=nullptr,const FGameplayTagContainer * TargetTags=nullptr,OUT FGameplayTagContainer * OptionalRelevantTags=nullptr) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613126)

<a id="sym-615921"></a>

## UGameplayAbility_CharacterJump::ActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility_CharacterJump.h, строка 25 · prototype

```
UE_API void UGameplayAbility_CharacterJump::ActivateAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * OwnerInfo,const FGameplayAbilityActivationInfo ActivationInfo,const FGameplayEventData * TriggerEventData)
```

[Разбор связанной реализации](symbols-0614.md#sym-613124)

<a id="sym-615922"></a>

## UGameplayAbility_CharacterJump::InputReleased

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility_CharacterJump.h, строка 27 · prototype

```
UE_API void UGameplayAbility_CharacterJump::InputReleased(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo)
```

[Разбор связанной реализации](symbols-0614.md#sym-613125)

<a id="sym-615923"></a>

## UGameplayAbility_CharacterJump::CancelAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility_CharacterJump.h, строка 29 · prototype

```
UE_API void UGameplayAbility_CharacterJump::CancelAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,bool bReplicateCancelAbility)
```

[Разбор связанной реализации](symbols-0614.md#sym-613127)

<a id="sym-615924"></a>

## UGameplayAbility_Montage::ActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility_Montage.h, строка 28 · prototype

```
UE_API void UGameplayAbility_Montage::ActivateAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * OwnerInfo,const FGameplayAbilityActivationInfo ActivationInfo,const FGameplayEventData * TriggerEventData)
```

[Разбор связанной реализации](symbols-0614.md#sym-613129)

<a id="sym-615925"></a>

## UGameplayAbility_Montage::OnMontageEnded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility_Montage.h, строка 47 · prototype

```
UE_API void UGameplayAbility_Montage::OnMontageEnded(UAnimMontage * Montage,bool bInterrupted,TWeakObjectPtr<UAbilitySystemComponent> AbilitySystemComponent,TArray<struct FActiveGameplayEffectHandle> AppliedEffects)
```

[Разбор связанной реализации](symbols-0614.md#sym-613130)

<a id="sym-615926"></a>

## UGameplayAbility_Montage::GetGameplayEffectsWhileAnimating

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/GameplayAbility_Montage.h, строка 49 · prototype

```
UE_API void UGameplayAbility_Montage::GetGameplayEffectsWhileAnimating(TArray<const UGameplayEffect * > & OutEffects) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613131)

<a id="sym-615927"></a>

## UAbilityTask::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 94 · prototype

```
UE_API void UAbilityTask::OnDestroy(bool bInOwnerFinished)
```

[Разбор связанной реализации](symbols-0614.md#sym-613136)

<a id="sym-615928"></a>

## UAbilityTask::BeginDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 95 · prototype

```
UE_API void UAbilityTask::BeginDestroy()
```

[Разбор связанной реализации](symbols-0614.md#sym-613137)

<a id="sym-615929"></a>

## UAbilityTask::PreDestroyFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 101 · prototype

```
UE_API void UAbilityTask::PreDestroyFromReplication()
```

[Разбор связанной реализации](symbols-0614.md#sym-613138)

Комментарий исходника

```
Clears potential dangling pointers. Added to prevent dangling pointer to GameplayAbility that issued the task.
When overriding use EndTask() instead.
```

<a id="sym-615930"></a>

## UAbilityTask::GetAbilitySpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 104 · prototype

```
UE_API FGameplayAbilitySpecHandle UAbilityTask::GetAbilitySpecHandle() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613139)

Комментарий исходника

```
Returns spec handle for owning ability
```

<a id="sym-615931"></a>

## UAbilityTask::SetAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 106 · prototype

```
UE_API void UAbilityTask::SetAbilitySystemComponent(UAbilitySystemComponent * InAbilitySystemComponent)
```

[Разбор связанной реализации](symbols-0614.md#sym-613140)

<a id="sym-615932"></a>

## UAbilityTask::IsPredictingClient

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 116 · prototype

```
UE_API bool UAbilityTask::IsPredictingClient() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613144)

Комментарий исходника

```
Returns true if the ability is a locally predicted ability running on a client. Usually this means we need to tell the server something.
```

<a id="sym-615933"></a>

## UAbilityTask::IsForRemoteClient

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 119 · prototype

```
UE_API bool UAbilityTask::IsForRemoteClient() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613145)

Комментарий исходника

```
Returns true if we are executing the ability on the server for a non locally controlled client
```

<a id="sym-615934"></a>

## UAbilityTask::IsLocallyControlled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 122 · prototype

```
UE_API bool UAbilityTask::IsLocallyControlled() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613146)

Комментарий исходника

```
Returns true if we are executing the ability on the locally controlled client
```

<a id="sym-615935"></a>

## UAbilityTask::GetActivationPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 125 · prototype

```
UE_API FPredictionKey UAbilityTask::GetActivationPredictionKey() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613142)

Комментарий исходника

```
Returns ActivationPredictionKey of owning ability
```

<a id="sym-615936"></a>

## UAbilityTask::ShouldBroadcastAbilityTaskDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 128 · prototype

```
UE_API bool UAbilityTask::ShouldBroadcastAbilityTaskDelegates() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613143)

Комментарий исходника

```
This should be called prior to broadcasting delegates back into the ability graph. This makes sure the ability is still active.
```

<a id="sym-615937"></a>

## UAbilityTask::InitSimulatedTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 130 · prototype

```
UE_API void UAbilityTask::InitSimulatedTask(UGameplayTasksComponent & InGameplayTasksComponent)
```

[Разбор связанной реализации](symbols-0614.md#sym-613141)

<a id="sym-615938"></a>

## UAbilityTask::DebugRecordAbilityTaskCreatedByAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 132 · prototype

```
UE_API void UAbilityTask::DebugRecordAbilityTaskCreatedByAbility(const UObject * Ability)
```

[Разбор связанной реализации](symbols-0614.md#sym-613155)

<a id="sym-615939"></a>

## UAbilityTask::NewAbilityTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 136 · function

```
T * UAbilityTask::NewAbilityTask(UGameplayAbility * ThisAbility,FName InstanceName=FName ())
```

AST · строки 136–147

```
138 Вызывает check(ThisAbility)
140 Объявляет — T* MyObj = NewObject<T>();
141 Вызывает MyObj->InitTask(*ThisAbility, ThisAbility->GetGameplayTaskDefaultPriority())
143 Вызывает UAbilityTask::DebugRecordAbilityTaskCreatedByAbility(ThisAbility)
145 Записывает в MyObj->InstanceName значение InstanceName
146 Возвращает MyObj
```

<a id="sym-615940"></a>

## UAbilityTask::DelayedFalse

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 150 · function

```
bool UAbilityTask::DelayedFalse()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 150–153

```
152 Возвращает false
```

<a id="sym-615941"></a>

## UAbilityTask::NewTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 157 · function

```
T * UAbilityTask::NewTask(UObject * WorldContextObject,FName InstanceName=FName ())
```

AST · строки 157–161

```
159 Операция — static_assert(DelayedFalse<T>(), "UAbilityTask::NewTask should never be used. Use NewAbilityTask instead");
160 Возвращает nullptr
```

<a id="sym-615942"></a>

## UAbilityTask::SetWaitingOnRemotePlayerData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 164 · prototype

```
UE_API void UAbilityTask::SetWaitingOnRemotePlayerData()
```

[Разбор связанной реализации](symbols-0614.md#sym-613148)

Комментарий исходника

```
Called when the ability task is waiting on remote player data. IF the remote player ends the ability prematurely, and a task with this set is still running, the ability is killed.
```

<a id="sym-615943"></a>

## UAbilityTask::ClearWaitingOnRemotePlayerData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 165 · prototype

```
UE_API void UAbilityTask::ClearWaitingOnRemotePlayerData()
```

[Разбор связанной реализации](symbols-0614.md#sym-613149)

<a id="sym-615944"></a>

## UAbilityTask::IsWaitingOnRemotePlayerdata

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 166 · prototype

```
UE_API bool UAbilityTask::IsWaitingOnRemotePlayerdata() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613150)

<a id="sym-615945"></a>

## UAbilityTask::SetWaitingOnAvatar

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 169 · prototype

```
UE_API void UAbilityTask::SetWaitingOnAvatar()
```

[Разбор связанной реализации](symbols-0614.md#sym-613151)

Комментарий исходника

```
same as RemotePlayerData but for ACharacter type of state (movement state, etc)
```

<a id="sym-615946"></a>

## UAbilityTask::ClearWaitingOnAvatar

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 170 · prototype

```
UE_API void UAbilityTask::ClearWaitingOnAvatar()
```

[Разбор связанной реализации](symbols-0614.md#sym-613152)

<a id="sym-615947"></a>

## UAbilityTask::IsWaitingOnAvatar

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 171 · prototype

```
UE_API bool UAbilityTask::IsWaitingOnAvatar() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613153)

<a id="sym-615948"></a>

## UAbilityTask::CallOrAddReplicatedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 179 · prototype

```
UE_API bool UAbilityTask::CallOrAddReplicatedDelegate(EAbilityGenericReplicatedEvent::Type Event,FSimpleMulticastDelegate::FDelegate Delegate)
```

[Разбор связанной реализации](symbols-0614.md#sym-613147)

Комментарий исходника

```
Helper method for registering client replicated callbacks
```

<a id="sym-615949"></a>

## FAbilityInstanceNamePredicate::FAbilityInstanceNamePredicate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 185 · function

```
FAbilityInstanceNamePredicate::FAbilityInstanceNamePredicate(FName DesiredInstanceName)
```

Выполняет присваивание InstanceName из DesiredInstanceName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–188

```
187 Записывает в InstanceName значение DesiredInstanceName
```

<a id="sym-615950"></a>

## FAbilityInstanceNamePredicate::operator ()

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 190 · function

```
bool FAbilityInstanceNamePredicate::operator ()(const TWeakObjectPtr<UAbilityTask> A) const
```

AST · строки 190–193

```
192 Возвращает (A.IsValid() && !A.Get()->GetInstanceName().IsNone() && A.Get()->GetInstanceName().IsValid() && (A.Get()->GetInstanceName() == InstanceName))
```

<a id="sym-615951"></a>

## FAbilityInstanceClassPredicate::FAbilityInstanceClassPredicate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 200 · function

```
FAbilityInstanceClassPredicate::FAbilityInstanceClassPredicate(TSubclassOf<UAbilityTask> Class)
```

Выполняет присваивание TaskClass из Class. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в TaskClass значение Class
```

<a id="sym-615952"></a>

## FAbilityInstanceClassPredicate::operator ()

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask.h, строка 205 · function

```
bool FAbilityInstanceClassPredicate::operator ()(const TWeakObjectPtr<UAbilityTask> A) const
```

AST · строки 205–208

```
207 Возвращает (A.IsValid() && (A.Get()->GetClass() == TaskClass))
```

<a id="sym-615953"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionConstantForce.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FApplyRootMotionConstantForceDelegate)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FApplyRootMotionConstantForceDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-615954"></a>

## UAbilityTask_ApplyRootMotionConstantForce::ApplyRootMotionConstantForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionConstantForce.h, строка 33 · prototype

```
UE_API UAbilityTask_ApplyRootMotionConstantForce * UAbilityTask_ApplyRootMotionConstantForce::ApplyRootMotionConstantForce(UGameplayAbility * OwningAbility,FName TaskInstanceName,FVector WorldDirection,float Strength,float Duration,bool bIsAdditive,UCurveFloat * StrengthOverTime,ERootMotionFinishVelocityMode VelocityOnFinishMode,FVector SetVelocityOnFinish,float ClampVelocityOnFinish,bool bEnableGravity)
```

[Разбор связанной реализации](symbols-0614.md#sym-613159)

Комментарий исходника

```
Apply force to character's movement
```

<a id="sym-615955"></a>

## UAbilityTask_ApplyRootMotionConstantForce::TickTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionConstantForce.h, строка 49 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionConstantForce::TickTask(float DeltaTime)
```

[Разбор связанной реализации](symbols-0614.md#sym-613161)

Комментарий исходника

```
Tick function for this task, if bTickingTask == true
```

<a id="sym-615956"></a>

## UAbilityTask_ApplyRootMotionConstantForce::PreDestroyFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionConstantForce.h, строка 51 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionConstantForce::PreDestroyFromReplication()
```

[Разбор связанной реализации](symbols-0614.md#sym-613163)

<a id="sym-615957"></a>

## UAbilityTask_ApplyRootMotionConstantForce::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionConstantForce.h, строка 52 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionConstantForce::OnDestroy(bool AbilityIsEnding)
```

[Разбор связанной реализации](symbols-0614.md#sym-613164)

<a id="sym-615958"></a>

## UAbilityTask_ApplyRootMotionConstantForce::SharedInitAndApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionConstantForce.h, строка 56 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionConstantForce::SharedInitAndApply()
```

[Разбор связанной реализации](symbols-0614.md#sym-613160)

<a id="sym-615959"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FApplyRootMotionJumpForceDelegate)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FApplyRootMotionJumpForceDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-615960"></a>

## UAbilityTask_ApplyRootMotionJumpForce::Finish

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.h, строка 36 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionJumpForce::Finish()
```

[Разбор связанной реализации](symbols-0614.md#sym-613171)

<a id="sym-615961"></a>

## UAbilityTask_ApplyRootMotionJumpForce::OnLandedCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.h, строка 39 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionJumpForce::OnLandedCallback(const FHitResult & Hit)
```

[Разбор связанной реализации](symbols-0614.md#sym-613168)

<a id="sym-615962"></a>

## UAbilityTask_ApplyRootMotionJumpForce::ApplyRootMotionJumpForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.h, строка 43 · prototype

```
UE_API UAbilityTask_ApplyRootMotionJumpForce * UAbilityTask_ApplyRootMotionJumpForce::ApplyRootMotionJumpForce(UGameplayAbility * OwningAbility,FName TaskInstanceName,FRotator Rotation,float Distance,float Height,float Duration,float MinimumLandedTriggerTime,bool bFinishOnLanded,ERootMotionFinishVelocityMode VelocityOnFinishMode,FVector SetVelocityOnFinish,float ClampVelocityOnFinish,UCurveVector * PathOffsetCurve,UCurveFloat * TimeMappingCurve)
```

[Разбор связанной реализации](symbols-0614.md#sym-613166)

Комментарий исходника

```
Apply force to character's movement
```

<a id="sym-615963"></a>

## UAbilityTask_ApplyRootMotionJumpForce::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.h, строка 46 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionJumpForce::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613167)

<a id="sym-615964"></a>

## UAbilityTask_ApplyRootMotionJumpForce::TickTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.h, строка 49 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionJumpForce::TickTask(float DeltaTime)
```

[Разбор связанной реализации](symbols-0614.md#sym-613172)

Комментарий исходника

```
Tick function for this task, if bTickingTask == true
```

<a id="sym-615965"></a>

## UAbilityTask_ApplyRootMotionJumpForce::PreDestroyFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.h, строка 51 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionJumpForce::PreDestroyFromReplication()
```

[Разбор связанной реализации](symbols-0614.md#sym-613174)

<a id="sym-615966"></a>

## UAbilityTask_ApplyRootMotionJumpForce::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.h, строка 52 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionJumpForce::OnDestroy(bool AbilityIsEnding)
```

[Разбор связанной реализации](symbols-0614.md#sym-613175)

<a id="sym-615967"></a>

## UAbilityTask_ApplyRootMotionJumpForce::SharedInitAndApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.h, строка 56 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionJumpForce::SharedInitAndApply()
```

[Разбор связанной реализации](symbols-0614.md#sym-613170)

<a id="sym-615968"></a>

## UAbilityTask_ApplyRootMotionJumpForce::TriggerLanded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.h, строка 64 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionJumpForce::TriggerLanded()
```

[Разбор связанной реализации](symbols-0614.md#sym-613169)

Комментарий исходника

```
Work-around for OnLanded being called during bClientUpdating in movement replay code
Don't want to trigger our Landed logic during a replay, so we wait until next frame
If we don't, we end up removing root motion from a replay root motion set instead
of the real one
```

<a id="sym-615969"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.h, строка 20 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FApplyRootMotionMoveToActorForceDelegate,bool,DestinationReached,bool,TimedOut,FVector,FinalTargetLocation)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FApplyRootMotionMoveToActorForceDelegate,bool,DestinationReached,bool,TimedOut,FVector,FinalTargetLocation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-615970"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::ApplyRootMotionMoveToActorForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.h, строка 48 · prototype

```
UE_API UAbilityTask_ApplyRootMotionMoveToActorForce * UAbilityTask_ApplyRootMotionMoveToActorForce::ApplyRootMotionMoveToActorForce(UGameplayAbility * OwningAbility,FName TaskInstanceName,AActor * TargetActor,FVector TargetLocationOffset,ERootMotionMoveToActorTargetOffsetType OffsetAlignment,float Duration,UCurveFloat * TargetLerpSpeedHorizontal,UCurveFloat * TargetLerpSpeedVertical,bool bSetNewMovementMode,EMovementMode MovementMode,bool bRestrictSpeedToExpected,UCurveVector * PathOffsetCurve,UCurveFloat * TimeMappingCurve,ERootMotionFinishVelocityMode VelocityOnFinishMode,FVector SetVelocityOnFinish,float ClampVelocityOnFinish,bool bDisableDestinationReachedInterrupt,float ReachedDestinationDistance=50.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613178)

Комментарий исходника

```
Apply force to character's movement to move to a target actor
```

<a id="sym-615971"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::ApplyRootMotionMoveToComponentForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.h, строка 52 · prototype

```
UE_API UAbilityTask_ApplyRootMotionMoveToActorForce * UAbilityTask_ApplyRootMotionMoveToActorForce::ApplyRootMotionMoveToComponentForce(UGameplayAbility * OwningAbility,FName TaskInstanceName,USceneComponent * TargetComponent,FVector TargetComponentRelativeLocation,FVector TargetLocationOffset,ERootMotionMoveToActorTargetOffsetType OffsetAlignment,float Duration,UCurveFloat * TargetLerpSpeedHorizontal,UCurveFloat * TargetLerpSpeedVertical,bool bSetNewMovementMode,EMovementMode MovementMode,bool bRestrictSpeedToExpected,UCurveVector * PathOffsetCurve,UCurveFloat * TimeMappingCurve,ERootMotionFinishVelocityMode VelocityOnFinishMode,FVector SetVelocityOnFinish,float ClampVelocityOnFinish,bool bDisableDestinationReachedInterrupt,float ReachedDestinationDistance=50.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613179)

Комментарий исходника

```
Apply force to character's movement to move to a target component with relative location
```

<a id="sym-615972"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::ApplyRootMotionMoveToTargetDataActorForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.h, строка 56 · prototype

```
UE_API UAbilityTask_ApplyRootMotionMoveToActorForce * UAbilityTask_ApplyRootMotionMoveToActorForce::ApplyRootMotionMoveToTargetDataActorForce(UGameplayAbility * OwningAbility,FName TaskInstanceName,FGameplayAbilityTargetDataHandle TargetDataHandle,int32 TargetDataIndex,int32 TargetActorIndex,FVector TargetLocationOffset,ERootMotionMoveToActorTargetOffsetType OffsetAlignment,float Duration,UCurveFloat * TargetLerpSpeedHorizontal,UCurveFloat * TargetLerpSpeedVertical,bool bSetNewMovementMode,EMovementMode MovementMode,bool bRestrictSpeedToExpected,UCurveVector * PathOffsetCurve,UCurveFloat * TimeMappingCurve,ERootMotionFinishVelocityMode VelocityOnFinishMode,FVector SetVelocityOnFinish,float ClampVelocityOnFinish,bool bDisableDestinationReachedInterrupt,float ReachedDestinationDistance=50.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613189)

Комментарий исходника

```
Apply force to character's movement using an index into targetData instead of using an actor directly.
```

<a id="sym-615973"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::TickTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.h, строка 59 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionMoveToActorForce::TickTask(float DeltaTime)
```

[Разбор связанной реализации](symbols-0614.md#sym-613185)

Комментарий исходника

```
Tick function for this task, if bTickingTask == true
```

<a id="sym-615974"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::PreDestroyFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.h, строка 61 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionMoveToActorForce::PreDestroyFromReplication()
```

[Разбор связанной реализации](symbols-0614.md#sym-613187)

<a id="sym-615975"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.h, строка 62 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionMoveToActorForce::OnDestroy(bool AbilityIsEnding)
```

[Разбор связанной реализации](symbols-0614.md#sym-613188)

<a id="sym-615976"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::OnTargetActorSwapped

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.h, строка 65 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionMoveToActorForce::OnTargetActorSwapped(class AActor * OriginalTarget,class AActor * NewTarget)
```

[Разбор связанной реализации](symbols-0614.md#sym-613177)

<a id="sym-615977"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::SharedInitAndApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.h, строка 69 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionMoveToActorForce::SharedInitAndApply()
```

[Разбор связанной реализации](symbols-0614.md#sym-613181)

<a id="sym-615978"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::UpdateTargetLocation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.h, строка 71 · prototype

```
UE_API bool UAbilityTask_ApplyRootMotionMoveToActorForce::UpdateTargetLocation(float DeltaTime)
```

[Разбор связанной реализации](symbols-0614.md#sym-613183)

<a id="sym-615979"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::SetRootMotionTargetLocation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.h, строка 73 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionMoveToActorForce::SetRootMotionTargetLocation(FVector NewTargetLocation)
```

[Разбор связанной реализации](symbols-0614.md#sym-613184)

<a id="sym-615980"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::CalculateTargetOffset

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.h, строка 75 · prototype

```
UE_API FVector UAbilityTask_ApplyRootMotionMoveToActorForce::CalculateTargetOffset() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613182)

<a id="sym-615981"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::OnRep_TargetLocation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.h, строка 78 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionMoveToActorForce::OnRep_TargetLocation()
```

[Разбор связанной реализации](symbols-0614.md#sym-613180)

<a id="sym-615982"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToForce.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FApplyRootMotionMoveToForceDelegate)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FApplyRootMotionMoveToForceDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-615983"></a>

## UAbilityTask_ApplyRootMotionMoveToForce::ApplyRootMotionMoveToForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToForce.h, строка 38 · prototype

```
UE_API UAbilityTask_ApplyRootMotionMoveToForce * UAbilityTask_ApplyRootMotionMoveToForce::ApplyRootMotionMoveToForce(UGameplayAbility * OwningAbility,FName TaskInstanceName,FVector TargetLocation,float Duration,bool bSetNewMovementMode,EMovementMode MovementMode,bool bRestrictSpeedToExpected,UCurveVector * PathOffsetCurve,ERootMotionFinishVelocityMode VelocityOnFinishMode,FVector SetVelocityOnFinish,float ClampVelocityOnFinish)
```

[Разбор связанной реализации](symbols-0614.md#sym-613190)

Комментарий исходника

```
Apply force to character's movement
```

<a id="sym-615984"></a>

## UAbilityTask_ApplyRootMotionMoveToForce::TickTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToForce.h, строка 41 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionMoveToForce::TickTask(float DeltaTime)
```

[Разбор связанной реализации](symbols-0614.md#sym-613192)

Комментарий исходника

```
Tick function for this task, if bTickingTask == true
```

<a id="sym-615985"></a>

## UAbilityTask_ApplyRootMotionMoveToForce::PreDestroyFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToForce.h, строка 43 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionMoveToForce::PreDestroyFromReplication()
```

[Разбор связанной реализации](symbols-0614.md#sym-613194)

<a id="sym-615986"></a>

## UAbilityTask_ApplyRootMotionMoveToForce::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToForce.h, строка 44 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionMoveToForce::OnDestroy(bool AbilityIsEnding)
```

[Разбор связанной реализации](symbols-0614.md#sym-613195)

<a id="sym-615987"></a>

## UAbilityTask_ApplyRootMotionMoveToForce::SharedInitAndApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToForce.h, строка 47 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionMoveToForce::SharedInitAndApply()
```

[Разбор связанной реализации](symbols-0614.md#sym-613191)

<a id="sym-615988"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionRadialForce.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FApplyRootMotionRadialForceDelegate)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FApplyRootMotionRadialForceDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-615989"></a>

## UAbilityTask_ApplyRootMotionRadialForce::ApplyRootMotionRadialForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionRadialForce.h, строка 34 · prototype

```
UE_API UAbilityTask_ApplyRootMotionRadialForce * UAbilityTask_ApplyRootMotionRadialForce::ApplyRootMotionRadialForce(UGameplayAbility * OwningAbility,FName TaskInstanceName,FVector Location,AActor * LocationActor,float Strength,float Duration,float Radius,bool bIsPush,bool bIsAdditive,bool bNoZForce,UCurveFloat * StrengthDistanceFalloff,UCurveFloat * StrengthOverTime,bool bUseFixedWorldDirection,FRotator FixedWorldDirection,ERootMotionFinishVelocityMode VelocityOnFinishMode,FVector SetVelocityOnFinish,float ClampVelocityOnFinish)
```

[Разбор связанной реализации](symbols-0614.md#sym-613197)

Комментарий исходника

```
Apply force to character's movement
```

<a id="sym-615990"></a>

## UAbilityTask_ApplyRootMotionRadialForce::TickTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionRadialForce.h, строка 37 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionRadialForce::TickTask(float DeltaTime)
```

[Разбор связанной реализации](symbols-0614.md#sym-613199)

Комментарий исходника

```
Tick function for this task, if bTickingTask == true
```

<a id="sym-615991"></a>

## UAbilityTask_ApplyRootMotionRadialForce::PreDestroyFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionRadialForce.h, строка 39 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionRadialForce::PreDestroyFromReplication()
```

[Разбор связанной реализации](symbols-0614.md#sym-613201)

<a id="sym-615992"></a>

## UAbilityTask_ApplyRootMotionRadialForce::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionRadialForce.h, строка 40 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionRadialForce::OnDestroy(bool AbilityIsEnding)
```

[Разбор связанной реализации](symbols-0614.md#sym-613202)

<a id="sym-615993"></a>

## UAbilityTask_ApplyRootMotionRadialForce::SharedInitAndApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotionRadialForce.h, строка 44 · prototype

```
UE_API void UAbilityTask_ApplyRootMotionRadialForce::SharedInitAndApply()
```

[Разбор связанной реализации](symbols-0614.md#sym-613198)

<a id="sym-615994"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotion_Base.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnTargetActorSwapped,AActor *,AActor *)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTargetActorSwapped,AActor *,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-615995"></a>

## UAbilityTask_ApplyRootMotion_Base::InitSimulatedTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotion_Base.h, строка 22 · prototype

```
UE_API void UAbilityTask_ApplyRootMotion_Base::InitSimulatedTask(UGameplayTasksComponent & InGameplayTasksComponent)
```

[Разбор связанной реализации](symbols-0614.md#sym-613205)

<a id="sym-615996"></a>

## UAbilityTask_ApplyRootMotion_Base::SharedInitAndApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotion_Base.h, строка 29 · function

```
void UAbilityTask_ApplyRootMotion_Base::SharedInitAndApply()
```

Границы Ctags · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-615997"></a>

## UAbilityTask_ApplyRootMotion_Base::HasTimedOut

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_ApplyRootMotion_Base.h, строка 30 · prototype

```
UE_API bool UAbilityTask_ApplyRootMotion_Base::HasTimedOut() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613206)

<a id="sym-615998"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_MoveToLocation.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FMoveToLocationDelegate)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FMoveToLocationDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-615999"></a>

## UAbilityTask_MoveToLocation::InitSimulatedTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_MoveToLocation.h, строка 40 · prototype

```
UE_API void UAbilityTask_MoveToLocation::InitSimulatedTask(UGameplayTasksComponent & InGameplayTasksComponent)
```

[Разбор связанной реализации](symbols-0614.md#sym-613210)

<a id="sym-616000"></a>

## UAbilityTask_MoveToLocation::MoveToLocation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_MoveToLocation.h, строка 44 · prototype

```
UE_API UAbilityTask_MoveToLocation * UAbilityTask_MoveToLocation::MoveToLocation(UGameplayAbility * OwningAbility,FName TaskInstanceName,FVector Location,float Duration,UCurveFloat * OptionalInterpolationCurve,UCurveVector * OptionalVectorInterpolationCurve)
```

[Разбор связанной реализации](symbols-0614.md#sym-613208)

Комментарий исходника

```
Move to the specified location, using the vector curve (range 0 - 1) if specified, otherwise the float curve (range 0 - 1) or fallback to linear interpolation
```

