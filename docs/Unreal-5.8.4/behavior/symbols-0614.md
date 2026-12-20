# Записи 613001–614000

[По модулям](README.md) · [Предыдущий том](symbols-0613.md) · [Следующий том](symbols-0615.md)

<a id="sym-613001"></a>

## UGameplayAbility::K2_EndAbilityLocally

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1461 · function

```
void UGameplayAbility::K2_EndAbilityLocally()
```

AST · строки 1461–1468

```
1463 Вызывает ensure(CurrentActorInfo)
1465 Объявляет — bool bReplicateEndAbility = false;
1466 Объявляет — bool bWasCancelled = false;
1467 Вызывает EndAbility(CurrentSpecHandle, CurrentActorInfo, CurrentActivationInfo, bReplicateEndAbility, bWasCancelled)
```

<a id="sym-613002"></a>

## UGameplayAbility::MontageJumpToSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1470 · function

```
void UGameplayAbility::MontageJumpToSection(FName SectionName)
```

AST · строки 1470–1481

```
1472 Вызывает ensure(CurrentActorInfo)
1474 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
1476   Если (AbilitySystemComponent->IsAnimatingAbility(this))
1478     Вызывает AbilitySystemComponent->CurrentMontageJumpToSection(SectionName)
```

<a id="sym-613003"></a>

## UGameplayAbility::MontageSetNextSectionName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1483 · function

```
void UGameplayAbility::MontageSetNextSectionName(FName FromSectionName,FName ToSectionName)
```

AST · строки 1483–1492

```
1485 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
1487   Если (AbilitySystemComponent->IsAnimatingAbility(this))
1489     Вызывает AbilitySystemComponent->CurrentMontageSetNextSectionName(FromSectionName, ToSectionName)
```

<a id="sym-613004"></a>

## UGameplayAbility::MontageStop

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1494 · function

```
void UGameplayAbility::MontageStop(float OverrideBlendOutTime)
```

AST · строки 1494–1504

```
1496 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
1499   Если (AbilitySystemComponent->IsAnimatingAbility(this))
1501     Вызывает AbilitySystemComponent->CurrentMontageStop(OverrideBlendOutTime)
```

<a id="sym-613005"></a>

## UGameplayAbility::SetCurrentMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1506 · function

```
void UGameplayAbility::SetCurrentMontage(class UAnimMontage * InCurrentMontage)
```

AST · строки 1506–1513

```
1508 Если (ensureMsgf(UE::AbilitySystem::Private::CVarAllowNonInstancedGAsValue || IsInstantiated(), TEXT("SetCurrentMontage() called on the CDO for %s.  NonInstanced abilities are deprecated, thus we always expect this to be called on an instanced object."), *GetNameSafe(this)))
1511   Записывает в CurrentMontage значение InCurrentMontage
```

<a id="sym-613006"></a>

## UGameplayAbility::GetCurrentMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1515 · function

```
UAnimMontage * UGameplayAbility::GetCurrentMontage() const
```

AST · строки 1515–1520

```
1517 Вызывает ensureMsgf(UE::AbilitySystem::Private::CVarAllowNonInstancedGAsValue || IsInstantiated(), TEXT("GetCurrentMontage() called on the CDO for %s.  NonInstanced abilities are deprecated, thus we always expect this to be called on an instanced object."), *GetNameSafe(this))
1519 Возвращает CurrentMontage
```

<a id="sym-613007"></a>

## UGameplayAbility::MakeTargetLocationInfoFromOwnerActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1522 · function

```
FGameplayAbilityTargetingLocationInfo UGameplayAbility::MakeTargetLocationInfoFromOwnerActor()
```

AST · строки 1522–1529

```
1524 Объявляет — FGameplayAbilityTargetingLocationInfo ReturnLocation;
1525 Записывает в ReturnLocation.LocationType значение EGameplayAbilityTargetingLocationType::ActorTransform
1526 Записывает в ReturnLocation.SourceActor значение GetActorInfo().AvatarActor.Get()
1527 Записывает в ReturnLocation.SourceAbility значение this
1528 Возвращает ReturnLocation
```

<a id="sym-613008"></a>

## UGameplayAbility::MakeTargetLocationInfoFromOwnerSkeletalMeshComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1531 · function

```
FGameplayAbilityTargetingLocationInfo UGameplayAbility::MakeTargetLocationInfoFromOwnerSkeletalMeshComponent(FName SocketName)
```

AST · строки 1531–1539

```
1533 Объявляет — FGameplayAbilityTargetingLocationInfo ReturnLocation;
1534 Записывает в ReturnLocation.LocationType значение EGameplayAbilityTargetingLocationType::SocketTransform
1535 Записывает в ReturnLocation.SourceComponent значение GetActorInfo().SkeletalMeshComponent.Get()
1536 Записывает в ReturnLocation.SourceAbility значение this
1537 Записывает в ReturnLocation.SourceSocketName значение SocketName
1538 Возвращает ReturnLocation
```

<a id="sym-613009"></a>

## UGameplayAbility::GetGameplayTasksComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1541 · function

```
UGameplayTasksComponent * UGameplayAbility::GetGameplayTasksComponent(const UGameplayTask & Task) const
```

AST · строки 1541–1544

```
1543 Возвращает GetCurrentActorInfo() ? GetCurrentActorInfo()->AbilitySystemComponent.Get() : nullptr
```

<a id="sym-613010"></a>

## UGameplayAbility::GetGameplayTaskOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1546 · function

```
AActor * UGameplayAbility::GetGameplayTaskOwner(const UGameplayTask * Task) const
```

AST · строки 1546–1550

```
1548 Объявляет — const FGameplayAbilityActorInfo* Info = GetCurrentActorInfo();
1549 Возвращает Info ? Info->OwnerActor.Get() : nullptr
```

<a id="sym-613011"></a>

## UGameplayAbility::GetGameplayTaskAvatar

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1552 · function

```
AActor * UGameplayAbility::GetGameplayTaskAvatar(const UGameplayTask * Task) const
```

AST · строки 1552–1556

```
1554 Объявляет — const FGameplayAbilityActorInfo* Info = GetCurrentActorInfo();
1555 Возвращает Info ? Info->AvatarActor.Get() : nullptr
```

<a id="sym-613012"></a>

## UGameplayAbility::OnGameplayTaskInitialized

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1558 · function

```
void UGameplayAbility::OnGameplayTaskInitialized(UGameplayTask & Task)
```

AST · строки 1558–1568

```
1560 Объявляет — UAbilityTask* AbilityTask = Cast<UAbilityTask>(&Task);
1561 Объявляет — const FGameplayAbilityActorInfo* ActorInfo = GetCurrentActorInfo();
1563 Если (AbilityTask && ActorInfo)
1565   Вызывает AbilityTask->SetAbilitySystemComponent(ActorInfo->AbilitySystemComponent.Get())
1566   Записывает в AbilityTask->Ability значение this
```

<a id="sym-613013"></a>

## UGameplayAbility::OnGameplayTaskActivated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1570 · function

```
void UGameplayAbility::OnGameplayTaskActivated(UGameplayTask & Task)
```

AST · строки 1570–1576

```
1572 Вызывает UE_VLOG(CastChecked<AActor>(GetOuter()), LogGameplayTasks, VeryVerbose, TEXT("GameplayAbility Task Started %s"), *Task.GetName())
1573 Вызывает UE_LOGF(LogGameplayTasks, VeryVerbose, "GameplayAbility Task Started %ls", *Task.GetName())
1575 Вызывает ActiveTasks.Add(&Task)
```

<a id="sym-613014"></a>

## UGameplayAbility::OnGameplayTaskDeactivated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1578 · function

```
void UGameplayAbility::OnGameplayTaskDeactivated(UGameplayTask & Task)
```

AST · строки 1578–1589

```
1580 Вызывает UE_VLOG(CastChecked<AActor>(GetOuter()), LogGameplayTasks, VeryVerbose, TEXT("GameplayAbility Task Ended %s"), *Task.GetName())
1581 Вызывает UE_LOGF(LogGameplayTasks, VeryVerbose, "GameplayAbility Task Ended %ls", *Task.GetName())
1583 Вызывает ActiveTasks.Remove(&Task)
1585 Если (ENABLE_ABILITYTASK_DEBUGMSG)
1587   Вызывает AddAbilityTaskDebugMessage(&Task, TEXT("Ended."))
```

<a id="sym-613015"></a>

## UGameplayAbility::ConfirmTaskByInstanceName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1591 · function

```
void UGameplayAbility::ConfirmTaskByInstanceName(FName InstanceName,bool bEndTask)
```

AST · строки 1591–1611

```
1593 Объявляет — TArray<UGameplayTask*, TInlineAllocator<8> > NamedTasks;
1595 Перебор — for (UGameplayTask* Task : ActiveTasks)
1597   Если (Task && Task->GetInstanceName() == InstanceName)
1599     Вызывает NamedTasks.Add(Task)
1603 Цикл — for (int32 i = NamedTasks.Num() - 1; i >= 0; --i)
1605   Объявляет — UGameplayTask* CurrentTask = NamedTasks[i];
1606   Если (IsValid(CurrentTask))
1608     Вызывает CurrentTask->ExternalConfirm(bEndTask)
```

<a id="sym-613016"></a>

## UGameplayAbility::EndOrCancelTasksByInstanceName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1613 · function

```
void UGameplayAbility::EndOrCancelTasksByInstanceName()
```

AST · строки 1613–1672

```
1616 Объявляет — TArray<UGameplayTask*, TInlineAllocator<8> > NamedTasks;
1619 Цикл — for (int32 j = 0; j < EndTaskInstanceNames.Num(); ++j)
1621   Объявляет — FName InstanceName = EndTaskInstanceNames[j];
1622   Вызывает NamedTasks.Reset()
1625   Перебор — for (UGameplayTask* Task : ActiveTasks)
1627     Если (Task && Task->GetInstanceName() == InstanceName)
1629       Вызывает NamedTasks.Add(Task)
1634   Цикл — for (int32 i = NamedTasks.Num() - 1; i >= 0; --i)
1636     Объявляет — UGameplayTask* CurrentTask = NamedTasks[i];
1637     Если (IsValid(CurrentTask))
1639       Вызывает CurrentTask->EndTask()
1643 Вызывает EndTaskInstanceNames.Empty()
1647 Цикл — for (int32 j = 0; j < CancelTaskInstanceNames.Num(); ++j)
1649   Объявляет — FName InstanceName = CancelTaskInstanceNames[j];
1650   Вызывает NamedTasks.Reset()
1653   Перебор — for (UGameplayTask* Task : ActiveTasks)
1655     Если (Task && Task->GetInstanceName() == InstanceName)
1657       Вызывает NamedTasks.Add(Task)
1662   Цикл — for (int32 i = NamedTasks.Num() - 1; i >= 0; --i)
1664     Объявляет — UGameplayTask* CurrentTask = NamedTasks[i];
1665     Если (IsValid(CurrentTask))
1667       Вызывает CurrentTask->ExternalCancel()
1671 Вызывает CancelTaskInstanceNames.Empty()
```

<a id="sym-613017"></a>

## UGameplayAbility::EndTaskByInstanceName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1674 · function

```
void UGameplayAbility::EndTaskByInstanceName(FName InstanceName)
```

AST · строки 1674–1679

```
1677 Вызывает EndTaskInstanceNames.AddUnique(InstanceName)
1678 Вызывает GetWorld()->GetTimerManager().SetTimerForNextTick(this, &UGameplayAbility::EndOrCancelTasksByInstanceName)
```

<a id="sym-613018"></a>

## UGameplayAbility::CancelTaskByInstanceName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1681 · function

```
void UGameplayAbility::CancelTaskByInstanceName(FName InstanceName)
```

AST · строки 1681–1686

```
1684 Вызывает CancelTaskInstanceNames.AddUnique(InstanceName)
1685 Вызывает GetWorld()->GetTimerManager().SetTimerForNextTick(this, &UGameplayAbility::EndOrCancelTasksByInstanceName)
```

<a id="sym-613019"></a>

## UGameplayAbility::EndAbilityState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1688 · function

```
void UGameplayAbility::EndAbilityState(FName OptionalStateNameToEnd)
```

AST · строки 1688–1696

```
1690 Вызывает ensure(CurrentActorInfo)
1692 Если (OnGameplayAbilityStateEnded.IsBound())
1694   Вызывает OnGameplayAbilityStateEnded.Broadcast(OptionalStateNameToEnd)
```

<a id="sym-613020"></a>

## UGameplayAbility::AddAbilityTaskDebugMessage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1698 · function

```
void UGameplayAbility::AddAbilityTaskDebugMessage(UGameplayTask * AbilityTask,FString DebugMessage)
```

AST · строки 1698–1704

```
1700 Вызывает TaskDebugMessages.AddDefaulted()
1701 Объявляет — FAbilityTaskDebugMessage& Msg = TaskDebugMessages.Last();
1702 Записывает в Msg.FromTask значение AbilityTask
1703 Записывает в Msg.Message значение FString::Printf(TEXT("{%s} %s"), AbilityTask ? *AbilityTask->GetDebugString() : TEXT(""), *DebugMessage)
```

<a id="sym-613021"></a>

## UGameplayAbility::EditorGetAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1707 · function

```
FGameplayTagContainer & UGameplayAbility::EditorGetAssetTags()
```

Границы Ctags · строки 1707–1710

```
1709 Возвращает AbilityTags
```

<a id="sym-613022"></a>

## UGameplayAbility::K2_ExecuteGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1719 · function

```
void UGameplayAbility::K2_ExecuteGameplayCue(FGameplayTag GameplayCueTag,FGameplayEffectContextHandle Context)
```

AST · строки 1719–1727

```
1721 Вызывает ensure(CurrentActorInfo)
1723 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
1725   Вызывает AbilitySystemComponent->ExecuteGameplayCue(GameplayCueTag, Context)
```

<a id="sym-613023"></a>

## UGameplayAbility::K2_ExecuteGameplayCueWithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1729 · function

```
void UGameplayAbility::K2_ExecuteGameplayCueWithParams(FGameplayTag GameplayCueTag,const FGameplayCueParameters & GameplayCueParameters)
```

AST · строки 1729–1738

```
1731 Вызывает ensure(CurrentActorInfo)
1732 Записывает в const_cast<FGameplayCueParameters&>(GameplayCueParameters).AbilityLevel значение GetAbilityLevel()
1734 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
1736   Вызывает AbilitySystemComponent->ExecuteGameplayCue(GameplayCueTag, GameplayCueParameters)
```

<a id="sym-613024"></a>

## UGameplayAbility::K2_AddGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1740 · function

```
void UGameplayAbility::K2_AddGameplayCue(FGameplayTag GameplayCueTag,FGameplayEffectContextHandle Context,bool bRemoveOnAbilityEnd)
```

AST · строки 1740–1761

```
1742 Вызывает ensure(CurrentActorInfo)
1745 Если (Context.IsValid() == false)
1747   Записывает в Context значение MakeEffectContext(CurrentSpecHandle, CurrentActorInfo)
1750 Вызывает Context.SetAbility(this)
1752 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
1754   Вызывает AbilitySystemComponent->AddGameplayCue(GameplayCueTag, Context)
1757 Если (bRemoveOnAbilityEnd)
1759   Вызывает TrackedGameplayCues.Add(GameplayCueTag)
```

<a id="sym-613025"></a>

## UGameplayAbility::K2_AddGameplayCueWithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1763 · function

```
void UGameplayAbility::K2_AddGameplayCueWithParams(FGameplayTag GameplayCueTag,const FGameplayCueParameters & GameplayCueParameter,bool bRemoveOnAbilityEnd)
```

AST · строки 1763–1776

```
1765 Вызывает ensure(CurrentActorInfo)
1767 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
1769   Вызывает AbilitySystemComponent->AddGameplayCue(GameplayCueTag, GameplayCueParameter)
1772 Если (bRemoveOnAbilityEnd)
1774   Вызывает TrackedGameplayCues.Add(GameplayCueTag)
```

<a id="sym-613026"></a>

## UGameplayAbility::K2_RemoveGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1779 · function

```
void UGameplayAbility::K2_RemoveGameplayCue(FGameplayTag GameplayCueTag)
```

AST · строки 1779–1787

```
1781 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
1783   Вызывает AbilitySystemComponent->RemoveGameplayCue(GameplayCueTag)
1786 Вызывает TrackedGameplayCues.Remove(GameplayCueTag)
```

<a id="sym-613027"></a>

## UGameplayAbility::GetContextFromOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1789 · function

```
FGameplayEffectContextHandle UGameplayAbility::GetContextFromOwner(FGameplayAbilityTargetDataHandle OptionalTargetData) const
```

AST · строки 1789–1803

```
1791 Вызывает ensure(CurrentActorInfo)
1792 Объявляет — FGameplayEffectContextHandle Context = MakeEffectContext(CurrentSpecHandle, CurrentActorInfo);
1794 Перебор — for (auto Data : OptionalTargetData.Data)
1796   Если (Data.IsValid())
1798     Вызывает Data->AddTargetDataToContext(Context, true)
1802 Возвращает Context
```

<a id="sym-613028"></a>

## UGameplayAbility::GetAbilityLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1805 · function

```
int32 UGameplayAbility::GetAbilityLevel() const
```

AST · строки 1805–1813

```
1807 Если (IsInstantiated() == false || CurrentActorInfo == nullptr)
1809   Возвращает 1
1812 Возвращает GetAbilityLevel(CurrentSpecHandle, CurrentActorInfo)
```

<a id="sym-613029"></a>

## UGameplayAbility::GetAbilityLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1816 · function

```
int32 UGameplayAbility::GetAbilityLevel(FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo) const
```

AST · строки 1816–1830

```
1818 Вызывает ensure(ActorInfo)
1819 Объявляет — const UAbilitySystemComponent* AbilitySystemComponent = ActorInfo ? ActorInfo->AbilitySystemComponent.Get() : nullptr;
1820 Объявляет — const FGameplayAbilitySpec* Spec = AbilitySystemComponent ? AbilitySystemComponent->FindAbilitySpecFromHandle(Handle) : nullptr;
1822 Если (Spec)
1824   Возвращает Spec->Level
1828 Вызывает ABILITY_LOG(Warning, TEXT("UGameplayAbility::GetAbilityLevel. Invalid AbilitySpecHandle %s for Ability %s. Returning level 1."), *Handle.ToString(), *GetNameSafe(this))
1829 Возвращает 1
```

<a id="sym-613030"></a>

## UGameplayAbility::GetAbilityLevel_BP

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1832 · function

```
int32 UGameplayAbility::GetAbilityLevel_BP(FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo & ActorInfo) const
```

Возвращает результат GetAbilityLevel с аргументами Handle, &ActorInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1832–1835

```
1834 Возвращает GetAbilityLevel(Handle, &ActorInfo)
```

<a id="sym-613031"></a>

## UGameplayAbility::GetCurrentAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1837 · function

```
FGameplayAbilitySpec * UGameplayAbility::GetCurrentAbilitySpec() const
```

AST · строки 1837–1847

```
1839 Вызывает ensureMsgf(IsInstantiated(), TEXT("%hs called on the CDO.  This function uses instance variables and therefore is invalid on the CDO."), __func__)
1841 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
1843   Возвращает AbilitySystemComponent->FindAbilitySpecFromHandle(CurrentSpecHandle)
1846 Возвращает nullptr
```

<a id="sym-613032"></a>

## UGameplayAbility::GetGrantedByEffectContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1849 · function

```
FGameplayEffectContextHandle UGameplayAbility::GetGrantedByEffectContext() const
```

AST · строки 1849–1861

```
1851 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
1853   Объявляет — FActiveGameplayEffectHandle ActiveHandle = AbilitySystemComponent->FindActiveGameplayEffectHandle(GetCurrentAbilitySpecHandle());
1854   Если (ActiveHandle.IsValid())
1856     Возвращает AbilitySystemComponent->GetEffectContextFromActiveGEHandle(ActiveHandle)
1860 Возвращает FGameplayEffectContextHandle()
```

<a id="sym-613033"></a>

## UGameplayAbility::RemoveGrantedByEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1863 · function

```
void UGameplayAbility::RemoveGrantedByEffect()
```

AST · строки 1863–1873

```
1865 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
1867   Объявляет — FActiveGameplayEffectHandle ActiveHandle = AbilitySystemComponent->FindActiveGameplayEffectHandle(GetCurrentAbilitySpecHandle());
1868   Если (ActiveHandle.IsValid())
1870     Вызывает AbilitySystemComponent->RemoveActiveGameplayEffect(ActiveHandle)
```

<a id="sym-613034"></a>

## UGameplayAbility::GetSourceObject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1875 · function

```
UObject * UGameplayAbility::GetSourceObject(FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo) const
```

AST · строки 1875–1890

```
1877 Если (ActorInfo != nullptr)
1879   Объявляет — UAbilitySystemComponent* const AbilitySystemComponent = ActorInfo->AbilitySystemComponent.Get();
1880   Если (AbilitySystemComponent != nullptr)
1882     Объявляет — FGameplayAbilitySpec* AbilitySpec = AbilitySystemComponent->FindAbilitySpecFromHandle(Handle, EConsiderPending::All);
1883     Если (AbilitySpec)
1885       Возвращает AbilitySpec->SourceObject.Get()
1889 Возвращает nullptr
```

<a id="sym-613035"></a>

## UGameplayAbility::GetSourceObject_BP

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1892 · function

```
UObject * UGameplayAbility::GetSourceObject_BP(FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo & ActorInfo) const
```

Возвращает результат GetSourceObject с аргументами Handle, &ActorInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1892–1895

```
1894 Возвращает GetSourceObject(Handle, &ActorInfo)
```

<a id="sym-613036"></a>

## UGameplayAbility::GetCurrentSourceObject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1897 · function

```
UObject * UGameplayAbility::GetCurrentSourceObject() const
```

AST · строки 1897–1905

```
1899 Объявляет — FGameplayAbilitySpec* AbilitySpec = GetCurrentAbilitySpec();
1900 Если (AbilitySpec)
1902   Возвращает AbilitySpec->SourceObject.Get()
1904 Возвращает nullptr
```

<a id="sym-613037"></a>

## UGameplayAbility::MakeEffectContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1907 · function

```
FGameplayEffectContextHandle UGameplayAbility::MakeEffectContext(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo) const
```

AST · строки 1907–1928

```
1909 Объявляет — FGameplayEffectContextHandle Context = FGameplayEffectContextHandle(UAbilitySystemGlobals::Get().AllocGameplayEffectContext());
1910 Вызывает Context.SetAbility(this)
1912 Если (ensure(ActorInfo))
1915   Вызывает Context.AddInstigator(ActorInfo->OwnerActor.Get(), ActorInfo->AvatarActor.Get())
1918   Если (UAbilitySystemComponent* AbilitySystemComponent = ActorInfo->AbilitySystemComponent.Get())
1920     Если (FGameplayAbilitySpec* AbilitySpec = AbilitySystemComponent->FindAbilitySpecFromHandle(Handle))
1922       Вызывает Context.AddSourceObject(AbilitySpec->SourceObject.Get())
1927 Возвращает Context
```

<a id="sym-613038"></a>

## UGameplayAbility::IsTriggered

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1930 · function

```
bool UGameplayAbility::IsTriggered() const
```

AST · строки 1930–1941

```
1934 Если (AbilityTriggers.IsEmpty())
1936   Объявляет — const FGameplayAbilitySpec* AbilitySpec = GetCurrentAbilitySpec();
1937   Возвращает AbilitySpec != nullptr && !AbilitySpec->DynamicAbilityTriggers.IsEmpty()
1940 Возвращает true
```

<a id="sym-613039"></a>

## UGameplayAbility::IsPredictingClient

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1943 · function

```
bool UGameplayAbility::IsPredictingClient() const
```

AST · строки 1943–1959

```
1945 Объявляет — const FGameplayAbilityActorInfo* const CurrentActorInfoPtr = GetCurrentActorInfo();
1946 Если (CurrentActorInfoPtr->OwnerActor.IsValid())
1948   Объявляет — bool bIsLocallyControlled = CurrentActorInfoPtr->IsLocallyControlled();
1949   Объявляет — bool bIsAuthority = CurrentActorInfoPtr->IsNetAuthority();
1952   Если (!bIsAuthority && bIsLocallyControlled && (GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::LocalPredicted || GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::ServerInitiated))
1954     Возвращает true
1958 Возвращает false
```

<a id="sym-613040"></a>

## UGameplayAbility::IsForRemoteClient

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1961 · function

```
bool UGameplayAbility::IsForRemoteClient() const
```

AST · строки 1961–1976

```
1963 Объявляет — const FGameplayAbilityActorInfo* const CurrentActorInfoPtr = GetCurrentActorInfo();
1964 Если (CurrentActorInfoPtr->OwnerActor.IsValid())
1966   Объявляет — bool bIsLocallyControlled = CurrentActorInfoPtr->IsLocallyControlled();
1967   Объявляет — bool bIsAuthority = CurrentActorInfoPtr->IsNetAuthority();
1969   Если (bIsAuthority && !bIsLocallyControlled)
1971     Возвращает true
1975 Возвращает false
```

<a id="sym-613041"></a>

## UGameplayAbility::IsLocallyControlled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1978 · function

```
bool UGameplayAbility::IsLocallyControlled() const
```

AST · строки 1978–1987

```
1980 Объявляет — const FGameplayAbilityActorInfo* const CurrentActorInfoPtr = GetCurrentActorInfo();
1981 Если (CurrentActorInfoPtr->OwnerActor.IsValid())
1983   Возвращает CurrentActorInfoPtr->IsLocallyControlled()
1986 Возвращает false
```

<a id="sym-613042"></a>

## UGameplayAbility::HasAuthority

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1989 · function

```
bool UGameplayAbility::HasAuthority(const FGameplayAbilityActivationInfo * ActivationInfo) const
```

AST · строки 1989–1992

```
1991 Возвращает (ActivationInfo->ActivationMode == EGameplayAbilityActivationMode::Authority)
```

<a id="sym-613043"></a>

## UGameplayAbility::K2_HasAuthority

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1994 · function

```
bool UGameplayAbility::K2_HasAuthority() const
```

Возвращает результат HasAuthority с аргументами &CurrentActivationInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1994–1997

```
1996 Возвращает HasAuthority(&CurrentActivationInfo)
```

<a id="sym-613044"></a>

## UGameplayAbility::HasAuthorityOrPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1999 · function

```
bool UGameplayAbility::HasAuthorityOrPredictionKey(const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo * ActivationInfo) const
```

Возвращает результат ActorInfo->AbilitySystemComponent->HasAuthorityOrPredictionKey с аргументами ActivationInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1999–2002

```
2001 Возвращает ActorInfo->AbilitySystemComponent->HasAuthorityOrPredictionKey(ActivationInfo)
```

<a id="sym-613045"></a>

## UGameplayAbility::IsInstantiated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2004 · function

```
bool UGameplayAbility::IsInstantiated() const
```

AST · строки 2004–2007

```
2006 Возвращает !HasAllFlags(RF_ClassDefaultObject)
```

<a id="sym-613046"></a>

## UGameplayAbility::OnGiveAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2009 · function

```
void UGameplayAbility::OnGiveAbility(const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilitySpec & Spec)
```

AST · строки 2009–2018

```
2011 Вызывает SetCurrentActorInfo(Spec.Handle, ActorInfo)
2014 Если (ActorInfo && ActorInfo->AvatarActor.IsValid())
2016   Вызывает OnAvatarSet(ActorInfo, Spec)
```

<a id="sym-613047"></a>

## UGameplayAbility::OnAvatarSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2020 · function

```
void UGameplayAbility::OnAvatarSet(const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilitySpec & Spec)
```

AST · строки 2020–2023

```
2021 Пустое тело функции.
```

<a id="sym-613048"></a>

## UGameplayAbility::BP_ApplyGameplayEffectToOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2025 · function

```
FActiveGameplayEffectHandle UGameplayAbility::BP_ApplyGameplayEffectToOwner(TSubclassOf<UGameplayEffect> GameplayEffectClass,int32 GameplayEffectLevel,int32 Stacks)
```

AST · строки 2025–2038

```
2027 Вызывает ensureMsgf(CurrentActorInfo, TEXT("ability %s called BP_ApplyGameplayEffectToOwner but current actor info is null"), *GetNameSafe(this))
2028 Вызывает ensureMsgf(CurrentSpecHandle.IsValid(), TEXT("ability %s called BP_ApplyGameplayEffectToOwner but current spec handle is invalid"), *GetNameSafe(this))
2030 Если ( GameplayEffectClass )
2032   Объявляет — const UGameplayEffect* GameplayEffect = GameplayEffectClass->GetDefaultObject<UGameplayEffect>();
2033   Возвращает ApplyGameplayEffectToOwner(CurrentSpecHandle, CurrentActorInfo, CurrentActivationInfo, GameplayEffect, GameplayEffectLevel, Stacks)
2036 Вызывает ABILITY_LOG(Error, TEXT("BP_ApplyGameplayEffectToOwner called on ability %s with no GameplayEffectClass."), *GetName())
2037 Возвращает FActiveGameplayEffectHandle()
```

<a id="sym-613049"></a>

## UGameplayAbility::ApplyGameplayEffectToOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2040 · function

```
FActiveGameplayEffectHandle UGameplayAbility::ApplyGameplayEffectToOwner(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const UGameplayEffect * GameplayEffect,float GameplayEffectLevel,int32 Stacks) const
```

AST · строки 2040–2054

```
2042 Если (GameplayEffect && (HasAuthorityOrPredictionKey(ActorInfo, &ActivationInfo)))
2044   Объявляет — FGameplayEffectSpecHandle SpecHandle = MakeOutgoingGameplayEffectSpec(Handle, ActorInfo, ActivationInfo, GameplayEffect->GetClass(), GameplayEffectLevel);
2045   Если (SpecHandle.IsValid())
2047     Вызывает SpecHandle.Data->SetStackCount(Stacks)
2048     Возвращает ApplyGameplayEffectSpecToOwner(Handle, ActorInfo, ActivationInfo, SpecHandle)
2053 Возвращает FActiveGameplayEffectHandle()
```

<a id="sym-613050"></a>

## UGameplayAbility::K2_ApplyGameplayEffectSpecToOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2056 · function

```
FActiveGameplayEffectHandle UGameplayAbility::K2_ApplyGameplayEffectSpecToOwner(const FGameplayEffectSpecHandle EffectSpecHandle)
```

Возвращает результат ApplyGameplayEffectSpecToOwner с аргументами CurrentSpecHandle, CurrentActorInfo, CurrentActivationInfo, EffectSpecHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2056–2059

```
2058 Возвращает ApplyGameplayEffectSpecToOwner(CurrentSpecHandle, CurrentActorInfo, CurrentActivationInfo, EffectSpecHandle)
```

<a id="sym-613051"></a>

## UGameplayAbility::ApplyGameplayEffectSpecToOwner

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2061 · function

```
FActiveGameplayEffectHandle UGameplayAbility::ApplyGameplayEffectSpecToOwner(const FGameplayAbilitySpecHandle AbilityHandle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const FGameplayEffectSpecHandle SpecHandle) const
```

AST · строки 2061–2079

```
2064 Объявляет — FScopedGameplayCueSendContext GameplayCueSendContext;
2066 Если (SpecHandle.IsValid() && ActorInfo && (HasAuthorityOrPredictionKey(ActorInfo, &ActivationInfo)))
2068   Объявляет — UAbilitySystemComponent* const AbilitySystemComponent = ActorInfo->AbilitySystemComponent.Get();
2069   Объявляет — FActiveGameplayEffectHandle ReturnHandle = AbilitySystemComponent->ApplyGameplayEffectSpecToSelf(*SpecHandle.Data.Get(), AbilitySystemComponent->GetPredictionKeyForNewAction());
2072   Если (ReturnHandle.IsValid() && ActorInfo->OwnerActor.IsValid() && ActorInfo->OwnerActor->HasAuthority())
2074     Вызывает AbilitySystemComponent->GetOwner()->ForceNetUpdate()
2076   Возвращает ReturnHandle
2078 Возвращает FActiveGameplayEffectHandle()
```

<a id="sym-613052"></a>

## UGameplayAbility::BP_ApplyGameplayEffectToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2081 · function

```
TArray<FActiveGameplayEffectHandle> UGameplayAbility::BP_ApplyGameplayEffectToTarget(FGameplayAbilityTargetDataHandle Target,TSubclassOf<UGameplayEffect> GameplayEffectClass,int32 GameplayEffectLevel,int32 Stacks)
```

Возвращает результат ApplyGameplayEffectToTarget с аргументами CurrentSpecHandle, CurrentActorInfo, CurrentActivationInfo, Target, GameplayEffectClass, GameplayEffectLevel, Stacks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2081–2084

```
2083 Возвращает ApplyGameplayEffectToTarget(CurrentSpecHandle, CurrentActorInfo, CurrentActivationInfo, Target, GameplayEffectClass, GameplayEffectLevel, Stacks)
```

<a id="sym-613053"></a>

## UGameplayAbility::ApplyGameplayEffectToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2086 · function

```
TArray<FActiveGameplayEffectHandle> UGameplayAbility::ApplyGameplayEffectToTarget(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const FGameplayAbilityTargetDataHandle & Target,TSubclassOf<UGameplayEffect> GameplayEffectClass,float GameplayEffectLevel,int32 Stacks) const
```

AST · строки 2086–2124

```
2088 Вызывает SCOPE_CYCLE_COUNTER(STAT_ApplyGameplayEffectToTarget)
2089 Вызывает SCOPE_CYCLE_UOBJECT(This, this)
2090 Вызывает SCOPE_CYCLE_UOBJECT(Effect, GameplayEffectClass)
2092 Объявляет — TArray<FActiveGameplayEffectHandle> EffectHandles;
2094 Если (HasAuthority(&ActivationInfo) == false && UAbilitySystemGlobals::Get().ShouldPredictTargetGameplayEffects() == false)
2097   Возвращает EffectHandles
2101 Объявляет — FScopedGameplayCueSendContext GameplayCueSendContext;
2103 Если (GameplayEffectClass == nullptr)
2105   Вызывает ABILITY_LOG(Error, TEXT("ApplyGameplayEffectToTarget called on ability %s with no GameplayEffect."), *GetName())
2107 Иначе
2107   Если (HasAuthorityOrPredictionKey(ActorInfo, &ActivationInfo))
2109     Объявляет — FGameplayEffectSpecHandle SpecHandle = MakeOutgoingGameplayEffectSpec(Handle, ActorInfo, ActivationInfo, GameplayEffectClass, GameplayEffectLevel);
2110     Если (SpecHandle.Data.IsValid())
2112       Вызывает SpecHandle.Data->SetStackCount(Stacks)
2114       Вызывает SCOPE_CYCLE_UOBJECT(Source, SpecHandle.Data->GetContext().GetSourceObject())
2115       Вызывает EffectHandles.Append(ApplyGameplayEffectSpecToTarget(Handle, ActorInfo, ActivationInfo, SpecHandle, Target))
2117     Иначе
2119       Вызывает ABILITY_LOG(Warning, TEXT("UGameplayAbility::ApplyGameplayEffectToTarget failed to create valid spec handle. Ability: %s"), *GetPathName())
2123 Возвращает EffectHandles
```

<a id="sym-613054"></a>

## UGameplayAbility::K2_ApplyGameplayEffectSpecToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2126 · function

```
TArray<FActiveGameplayEffectHandle> UGameplayAbility::K2_ApplyGameplayEffectSpecToTarget(const FGameplayEffectSpecHandle SpecHandle,FGameplayAbilityTargetDataHandle TargetData)
```

Возвращает результат ApplyGameplayEffectSpecToTarget с аргументами CurrentSpecHandle, CurrentActorInfo, CurrentActivationInfo, SpecHandle, TargetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2126–2129

```
2128 Возвращает ApplyGameplayEffectSpecToTarget(CurrentSpecHandle, CurrentActorInfo, CurrentActivationInfo, SpecHandle, TargetData)
```

<a id="sym-613055"></a>

## UGameplayAbility::ApplyGameplayEffectSpecToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2131 · function

```
TArray<FActiveGameplayEffectHandle> UGameplayAbility::ApplyGameplayEffectSpecToTarget(const FGameplayAbilitySpecHandle AbilityHandle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const FGameplayEffectSpecHandle SpecHandle,const FGameplayAbilityTargetDataHandle & TargetData) const
```

AST · строки 2131–2151

```
2133 Объявляет — TArray<FActiveGameplayEffectHandle> EffectHandles;
2135 Если (SpecHandle.IsValid() && HasAuthorityOrPredictionKey(ActorInfo, &ActivationInfo))
2137   Вызывает TARGETLIST_SCOPE_LOCK(*ActorInfo->AbilitySystemComponent)
2138   Перебор — for (TSharedPtr<FGameplayAbilityTargetData> Data : TargetData.Data)
2140     Если (Data.IsValid())
2142       Вызывает EffectHandles.Append(Data->ApplyGameplayEffectSpec(*SpecHandle.Data.Get(), ActorInfo->AbilitySystemComponent->GetPredictionKeyForNewAction()))
2144     Иначе
2146       Вызывает ABILITY_LOG(Warning, TEXT("UGameplayAbility::ApplyGameplayEffectSpecToTarget invalid target data passed in. Ability: %s"), *GetPathName())
2150 Возвращает EffectHandles
```

<a id="sym-613056"></a>

## UGameplayAbility::SetCurrentActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2153 · function

```
void UGameplayAbility::SetCurrentActorInfo(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo) const
```

AST · строки 2153–2160

```
2155 Если (IsInstantiated())
2157   Записывает в CurrentActorInfo значение ActorInfo
2158   Записывает в CurrentSpecHandle значение Handle
```

<a id="sym-613057"></a>

## UGameplayAbility::SetCurrentActivationInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2162 · function

```
void UGameplayAbility::SetCurrentActivationInfo(const FGameplayAbilityActivationInfo ActivationInfo)
```

AST · строки 2162–2168

```
2164 Если (IsInstantiated())
2166   Записывает в CurrentActivationInfo значение ActivationInfo
```

<a id="sym-613058"></a>

## UGameplayAbility::SetCurrentInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2170 · function

```
void UGameplayAbility::SetCurrentInfo(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo)
```

AST · строки 2170–2174

```
2172 Вызывает SetCurrentActorInfo(Handle, ActorInfo)
2173 Вызывает SetCurrentActivationInfo(ActivationInfo)
```

<a id="sym-613059"></a>

## UGameplayAbility::IncrementListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2176 · function

```
void UGameplayAbility::IncrementListLock() const
```

AST · строки 2176–2179

```
2178 Операция — ++ScopeLockCount
```

<a id="sym-613060"></a>

## UGameplayAbility::DecrementListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2180 · function

```
void UGameplayAbility::DecrementListLock() const
```

AST · строки 2180–2193

```
2182 Если (--ScopeLockCount == 0)
2186   Цикл — for (int32 Idx = 0; Idx < WaitingToExecute.Num(); ++Idx)
2188     Вызывает WaitingToExecute[Idx].ExecuteIfBound()
2191   Вызывает WaitingToExecute.Empty()
```

<a id="sym-613061"></a>

## UGameplayAbility::BP_RemoveGameplayEffectFromOwnerWithAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2195 · function

```
void UGameplayAbility::BP_RemoveGameplayEffectFromOwnerWithAssetTags(FGameplayTagContainer WithTags,int32 StacksToRemove)
```

AST · строки 2195–2207

```
2197 Если (HasAuthority(&CurrentActivationInfo) == false)
2199   Завершает вызов без значения
2202 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
2204   Объявляет — FGameplayEffectQuery const Query = FGameplayEffectQuery::MakeQuery_MatchAnyEffectTags(WithTags);
2205   Вызывает AbilitySystemComponent->RemoveActiveEffects(Query, StacksToRemove)
```

<a id="sym-613062"></a>

## UGameplayAbility::BP_RemoveGameplayEffectFromOwnerWithGrantedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2209 · function

```
void UGameplayAbility::BP_RemoveGameplayEffectFromOwnerWithGrantedTags(FGameplayTagContainer WithGrantedTags,int32 StacksToRemove)
```

AST · строки 2209–2221

```
2211 Если (HasAuthority(&CurrentActivationInfo) == false)
2213   Завершает вызов без значения
2216 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
2218   Объявляет — FGameplayEffectQuery const Query = FGameplayEffectQuery::MakeQuery_MatchAnyOwningTags(WithGrantedTags);
2219   Вызывает AbilitySystemComponent->RemoveActiveEffects(Query, StacksToRemove)
```

<a id="sym-613063"></a>

## UGameplayAbility::BP_RemoveGameplayEffectFromOwnerWithHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2223 · function

```
void UGameplayAbility::BP_RemoveGameplayEffectFromOwnerWithHandle(FActiveGameplayEffectHandle Handle,int32 StacksToRemove)
```

AST · строки 2223–2234

```
2225 Если (HasAuthority(&CurrentActivationInfo) == false)
2227   Завершает вызов без значения
2230 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
2232   Вызывает AbilitySystemComponent->RemoveActiveGameplayEffect(Handle, StacksToRemove)
```

<a id="sym-613064"></a>

## UGameplayAbility::GetCooldownTimeRemaining

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2236 · function

```
float UGameplayAbility::GetCooldownTimeRemaining() const
```

AST · строки 2236–2239

```
2238 Возвращает IsInstantiated() ? GetCooldownTimeRemaining(CurrentActorInfo) : 0.f
```

<a id="sym-613065"></a>

## UGameplayAbility::SetRemoteInstanceHasEnded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2241 · function

```
void UGameplayAbility::SetRemoteInstanceHasEnded()
```

AST · строки 2241–2268

```
2244 Если (!IsValidChecked(this) || CurrentActorInfo == nullptr)
2246   Завершает вызов без значения
2249 Объявляет — UAbilitySystemComponent* const AbilitySystemComponent = CurrentActorInfo->AbilitySystemComponent.Get();
2250 Если (AbilitySystemComponent == nullptr)
2252   Завершает вызов без значения
2255 Записывает в RemoteInstanceEnded значение true
2256 Перебор — for (UGameplayTask* Task : ActiveTasks)
2258   Если (IsValid(Task) && Task->IsWaitingOnRemotePlayerdata())
2263     Вызывает ABILITY_LOG(Log, TEXT("Ability %s is force cancelling because Task %s is waiting on remote player input and the  remote player has just ended the ability."), *GetName(), *Task->GetDebugString())
2264     Вызывает AbilitySystemComponent->ForceCancelAbilityDueToReplication(this)
2265     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-613066"></a>

## UGameplayAbility::NotifyAvatarDestroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2270 · function

```
void UGameplayAbility::NotifyAvatarDestroyed()
```

AST · строки 2270–2296

```
2273 Если (!IsValidChecked(this) || CurrentActorInfo == nullptr)
2275   Завершает вызов без значения
2278 Объявляет — UAbilitySystemComponent* const AbilitySystemComponent = CurrentActorInfo->AbilitySystemComponent.Get();
2279 Если (AbilitySystemComponent == nullptr)
2281   Завершает вызов без значения
2284 Записывает в RemoteInstanceEnded значение true
2285 Перебор — for (UGameplayTask* Task : ActiveTasks)
2287   Если (IsValid(Task) && Task->IsWaitingOnAvatar())
2291     Вызывает ABILITY_LOG(Log, TEXT("Ability %s is force cancelling because Task %s is waiting on avatar data avatar has been destroyed."), *GetName(), *Task->GetDebugString())
2292     Вызывает AbilitySystemComponent->ForceCancelAbilityDueToReplication(this)
2293     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-613067"></a>

## UGameplayAbility::NotifyAbilityTaskWaitingOnPlayerData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2298 · function

```
void UGameplayAbility::NotifyAbilityTaskWaitingOnPlayerData(class UAbilityTask * AbilityTask)
```

AST · строки 2298–2309

```
2301 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
2303   Если (RemoteInstanceEnded)
2305     Вызывает ABILITY_LOG(Log, TEXT("Ability %s is force cancelling because Task %s has started after the remote player has ended the ability."), *GetName(), *AbilityTask->GetDebugString())
2306     Вызывает AbilitySystemComponent->ForceCancelAbilityDueToReplication(this)
```

<a id="sym-613068"></a>

## UGameplayAbility::NotifyAbilityTaskWaitingOnAvatar

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2311 · function

```
void UGameplayAbility::NotifyAbilityTaskWaitingOnAvatar(class UAbilityTask * AbilityTask)
```

AST · строки 2311–2322

```
2313 Если (CurrentActorInfo && CurrentActorInfo->AvatarActor.IsValid() == false)
2315   Вызывает ABILITY_LOG(Log, TEXT("Ability %s is force cancelling because Task %s has started while there is no valid AvatarActor"), *GetName(), *AbilityTask->GetDebugString())
2317   Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
2319     Вызывает AbilitySystemComponent->ForceCancelAbilityDueToReplication(this)
```

<a id="sym-613069"></a>

## UGameplayAbility::GetLifetimeReplicatedProps

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2324 · function

```
void UGameplayAbility::GetLifetimeReplicatedProps(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 2324–2335

```
2326 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
2328 Если (GetReplicationPolicy() != EGameplayAbilityReplicationPolicy::ReplicateNo)
2330   Если (UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(GetClass()))
2332     Вызывает BPClass->GetLifetimeBlueprintReplicationList(OutLifetimeProps)
```

<a id="sym-613070"></a>

## UGameplayAbility::RegisterReplicationFragments

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2337 · function

```
void UGameplayAbility::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

Передаёт управление UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject с аргументами this, Context, RegistrationFlags. Сам вызов записан как отдельная инструкция.

AST · строки 2337–2341

```
2340 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-613071"></a>

## UGameplayAbility::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2343 · function

```
void UGameplayAbility::Serialize(FArchive & Ar)
```

AST · строки 2343–2356

```
2345 Вызывает Super::Serialize(Ar)
2347 Если (Ar.IsMigratingRemoteObjects())
2349   Операция — Ar << bHasBlueprintShouldAbilityRespondToEvent
2350   Операция — Ar << bHasBlueprintCanUse
2351   Операция — Ar << bHasBlueprintActivate
2352   Операция — Ar << bHasBlueprintActivateFromEvent
2353   Операция — Ar << CurrentSpecHandle
2354   Операция — Ar << TrackedGameplayCues
```

<a id="sym-613072"></a>

## UGameplayAbility::PostMigrate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 2359 · function

```
void UGameplayAbility::PostMigrate(const FUObjectMigrationContext & MigrationContext)
```

AST · строки 2359–2368

```
2361 Вызывает Super::PostMigrate(MigrationContext)
2363 Если (MigrationContext.MigrationSide == EObjectMigrationSide::Receive)
2366   Вызывает PostNetInit()
```

<a id="sym-613073"></a>

## UGameplayAbilitySet::UGameplayAbilitySet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilitySet.cpp, строка 16 · function

```
UGameplayAbilitySet::UGameplayAbilitySet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–20

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-613074"></a>

## UGameplayAbilitySet::GiveAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilitySet.cpp, строка 22 · function

```
void UGameplayAbilitySet::GiveAbilities(UAbilitySystemComponent * AbilitySystemComponent) const
```

AST · строки 22–31

```
24 Перебор — for (const FGameplayAbilityBindInfo& BindInfo : Abilities)
26   Если (BindInfo.GameplayAbilityClass)
28     Вызывает AbilitySystemComponent->GiveAbility(FGameplayAbilitySpec(BindInfo.GameplayAbilityClass, 1, (int32)BindInfo.Command))
```

<a id="sym-613075"></a>

## AGameplayAbilityTargetActor::AGameplayAbilityTargetActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor.cpp, строка 18 · function

```
AGameplayAbilityTargetActor::AGameplayAbilityTargetActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–24

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в ShouldProduceTargetDataOnServer значение false
22 Записывает в bDebug значение false
23 Записывает в bDestroyOnConfirmation значение true
```

<a id="sym-613076"></a>

## AGameplayAbilityTargetActor::EndPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor.cpp, строка 26 · function

```
void AGameplayAbilityTargetActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 26–51

```
28 Если (GenericDelegateBoundASC)
33   Объявляет — UAbilitySystemComponent* UnboundASC = nullptr;
34   Объявляет — const FGameplayAbilityActorInfo* Info = (OwningAbility ? OwningAbility->GetCurrentActorInfo() : nullptr);
35   Если (Info && Info->IsLocallyControlled())
37     Объявляет — UAbilitySystemComponent* ASC = Info->AbilitySystemComponent.Get();
38     Если (ASC)
40       Вызывает ASC->GenericLocalConfirmCallbacks.RemoveDynamic(this, &AGameplayAbilityTargetActor::ConfirmTargeting)
41       Вызывает ASC->GenericLocalCancelCallbacks.RemoveDynamic(this, &AGameplayAbilityTargetActor::CancelTargeting)
43       Записывает в UnboundASC значение ASC
47   Вызывает ensure(GenericDelegateBoundASC == UnboundASC)
50 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-613077"></a>

## AGameplayAbilityTargetActor::GetLifetimeReplicatedProps

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor.cpp, строка 53 · function

```
void AGameplayAbilityTargetActor::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 53–62

```
55 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
56 Вызывает DOREPLIFETIME(AGameplayAbilityTargetActor, StartLocation)
57 Вызывает DOREPLIFETIME(AGameplayAbilityTargetActor, SourceActor)
58 Вызывает DOREPLIFETIME(AGameplayAbilityTargetActor, bDebug)
59 Вызывает DOREPLIFETIME(AGameplayAbilityTargetActor, bDestroyOnConfirmation)
61 Вызывает DISABLE_REPLICATED_PROPERTY(AGameplayAbilityTargetActor, Filter)
```

<a id="sym-613078"></a>

## AGameplayAbilityTargetActor::StartTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor.cpp, строка 64 · function

```
void AGameplayAbilityTargetActor::StartTargeting(UGameplayAbility * Ability)
```

Выполняет присваивание OwningAbility из Ability. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в OwningAbility значение Ability
```

<a id="sym-613079"></a>

## AGameplayAbilityTargetActor::IsConfirmTargetingAllowed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor.cpp, строка 69 · function

```
bool AGameplayAbilityTargetActor::IsConfirmTargetingAllowed()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–72

```
71 Возвращает true
```

<a id="sym-613080"></a>

## AGameplayAbilityTargetActor::ConfirmTargetingAndContinue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor.cpp, строка 74 · function

```
void AGameplayAbilityTargetActor::ConfirmTargetingAndContinue()
```

AST · строки 74–81

```
76 Вызывает check(ShouldProduceTargetData())
77 Если (IsConfirmTargetingAllowed())
79   Вызывает TargetDataReadyDelegate.Broadcast(FGameplayAbilityTargetDataHandle())
```

<a id="sym-613081"></a>

## AGameplayAbilityTargetActor::ConfirmTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor.cpp, строка 83 · function

```
void AGameplayAbilityTargetActor::ConfirmTargeting()
```

AST · строки 83–104

```
85 Объявляет — const FGameplayAbilityActorInfo* ActorInfo = (OwningAbility ? OwningAbility->GetCurrentActorInfo() : nullptr);
86 Объявляет — UAbilitySystemComponent* ASC = (ActorInfo ? ActorInfo->AbilitySystemComponent.Get() : nullptr);
87 Если (ASC)
89   Вызывает ASC->AbilityReplicatedEventDelegate(EAbilityGenericReplicatedEvent::GenericConfirm, OwningAbility->GetCurrentAbilitySpecHandle(), OwningAbility->GetCurrentActivationInfo().GetActivationPredictionKey() ).Remove(GenericConfirmHandle)
91 Иначе
93   Вызывает ABILITY_LOG(Warning, TEXT("AGameplayAbilityTargetActor::ConfirmTargeting called with null Ability/ASC! Actor %s"), *GetName())
96 Если (IsConfirmTargetingAllowed())
98   Вызывает ConfirmTargetingAndContinue()
99   Если (bDestroyOnConfirmation)
101     Вызывает Destroy()
```

<a id="sym-613082"></a>

## AGameplayAbilityTargetActor::CancelTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor.cpp, строка 107 · function

```
void AGameplayAbilityTargetActor::CancelTargeting()
```

AST · строки 107–122

```
109 Объявляет — const FGameplayAbilityActorInfo* ActorInfo = (OwningAbility ? OwningAbility->GetCurrentActorInfo() : nullptr);
110 Объявляет — UAbilitySystemComponent* ASC = (ActorInfo ? ActorInfo->AbilitySystemComponent.Get() : nullptr);
111 Если (ASC)
113   Вызывает ASC->AbilityReplicatedEventDelegate(EAbilityGenericReplicatedEvent::GenericCancel, OwningAbility->GetCurrentAbilitySpecHandle(), OwningAbility->GetCurrentActivationInfo().GetActivationPredictionKey() ).Remove(GenericCancelHandle)
115 Иначе
117   Вызывает ABILITY_LOG(Warning, TEXT("AGameplayAbilityTargetActor::CancelTargeting called with null ASC! Actor %s"), *GetName())
120 Вызывает CanceledDelegate.Broadcast(FGameplayAbilityTargetDataHandle())
121 Вызывает Destroy()
```

<a id="sym-613083"></a>

## AGameplayAbilityTargetActor::IsNetRelevantFor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor.cpp, строка 124 · function

```
bool AGameplayAbilityTargetActor::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

AST · строки 124–141

```
127 Если (RealViewer == PrimaryPC)
129   Возвращает false
132 Объявляет — const FGameplayAbilityActorInfo* ActorInfo = (OwningAbility ? OwningAbility->GetCurrentActorInfo() : NULL);
133 Объявляет — AActor* Avatar = (ActorInfo ? ActorInfo->AvatarActor.Get() : NULL);
135 Если (Avatar)
137   Возвращает Avatar->IsNetRelevantFor(RealViewer, ViewTarget, SrcLocation)
140 Возвращает Super::IsNetRelevantFor(RealViewer, ViewTarget, SrcLocation)
```

<a id="sym-613084"></a>

## AGameplayAbilityTargetActor::OnReplicatedTargetDataReceived

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor.cpp, строка 143 · function

```
bool AGameplayAbilityTargetActor::OnReplicatedTargetDataReceived(FGameplayAbilityTargetDataHandle & Data) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 143–146

```
145 Возвращает true
```

<a id="sym-613085"></a>

## AGameplayAbilityTargetActor::ShouldProduceTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor.cpp, строка 148 · function

```
bool AGameplayAbilityTargetActor::ShouldProduceTargetData() const
```

AST · строки 148–152

```
151 Возвращает (PrimaryPC && PrimaryPC->IsLocalController()) || ShouldProduceTargetDataOnServer
```

<a id="sym-613086"></a>

## AGameplayAbilityTargetActor::BindToConfirmCancelInputs

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor.cpp, строка 154 · function

```
void AGameplayAbilityTargetActor::BindToConfirmCancelInputs()
```

AST · строки 154–190

```
156 Вызывает check(OwningAbility)
158 Объявляет — const FGameplayAbilityActorInfo* const Info = OwningAbility->GetCurrentActorInfo();
159 Объявляет — UAbilitySystemComponent* const ASC = Info->AbilitySystemComponent.Get();
160 Если (ASC)
162   Если (Info->IsLocallyControlled())
165     Вызывает ASC->GenericLocalConfirmCallbacks.AddDynamic(this, &AGameplayAbilityTargetActor::ConfirmTargeting)
166     Вызывает ASC->GenericLocalCancelCallbacks.AddDynamic(this, &AGameplayAbilityTargetActor::CancelTargeting)
169     Записывает в GenericDelegateBoundASC значение ASC
171   Иначе
173     Объявляет — FGameplayAbilitySpecHandle Handle = OwningAbility->GetCurrentAbilitySpecHandle();
174     Объявляет — FPredictionKey PredKey = OwningAbility->GetCurrentActivationInfo().GetActivationPredictionKey();
176     Записывает в GenericConfirmHandle значение ASC->AbilityReplicatedEventDelegate(EAbilityGenericReplicatedEvent::GenericConfirm, Handle, PredKey ).AddUObject(this, &AGameplayAbilityTargetActor::ConfirmTargeting)
177     Записывает в GenericCancelHandle значение ASC->AbilityReplicatedEventDelegate(EAbilityGenericReplicatedEvent::GenericCancel, Handle, PredKey ).AddUObject(this, &AGameplayAbilityTargetActor::CancelTargeting)
179     Если (ASC->CallReplicatedEventDelegateIfSet(EAbilityGenericReplicatedEvent::GenericConfirm, Handle, PredKey))
181       Завершает вызов без значения
184     Если (ASC->CallReplicatedEventDelegateIfSet(EAbilityGenericReplicatedEvent::GenericCancel, Handle, PredKey))
186       Завершает вызов без значения
```

<a id="sym-613087"></a>

## AGameplayAbilityTargetActor_ActorPlacement::AGameplayAbilityTargetActor_ActorPlacement

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_ActorPlacement.cpp, строка 15 · function

```
AGameplayAbilityTargetActor_ActorPlacement::AGameplayAbilityTargetActor_ActorPlacement(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-613088"></a>

## AGameplayAbilityTargetActor_ActorPlacement::EndPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_ActorPlacement.cpp, строка 20 · function

```
void AGameplayAbilityTargetActor_ActorPlacement::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 20–28

```
22 Если (ActorVisualizationReticle.IsValid())
24   Вызывает ActorVisualizationReticle.Get()->Destroy()
27 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-613089"></a>

## AGameplayAbilityTargetActor_ActorPlacement::StartTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_ActorPlacement.cpp, строка 30 · function

```
void AGameplayAbilityTargetActor_ActorPlacement::StartTargeting(UGameplayAbility * InAbility)
```

AST · строки 30–48

```
32 Вызывает Super::StartTargeting(InAbility)
33 Если (AActor *VisualizationActor = GetWorld()->SpawnActor(PlacedActorClass))
35   Записывает в ActorVisualizationReticle значение GetWorld()->SpawnActor<AGameplayAbilityWorldReticle_ActorVisualization>()
36   Вызывает ActorVisualizationReticle->InitializeReticleVisualizationInformation(this, VisualizationActor, PlacedActorMaterial)
37   Вызывает GetWorld()->DestroyActor(VisualizationActor)
39 Если (AGameplayAbilityWorldReticle* CachedReticleActor = ReticleActor.Get())
41   Вызывает ActorVisualizationReticle->AttachToActor(CachedReticleActor, FAttachmentTransformRules::KeepRelativeTransform)
43 Иначе
45   Записывает в ReticleActor значение ActorVisualizationReticle
46   Записывает в ActorVisualizationReticle значение nullptr
```

<a id="sym-613090"></a>

## AGameplayAbilityTargetActor_GroundTrace::AGameplayAbilityTargetActor_GroundTrace

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_GroundTrace.cpp, строка 15 · function

```
AGameplayAbilityTargetActor_GroundTrace::AGameplayAbilityTargetActor_GroundTrace(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в CollisionHeightOffset значение 0.0f
```

<a id="sym-613091"></a>

## AGameplayAbilityTargetActor_GroundTrace::StartTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_GroundTrace.cpp, строка 21 · function

```
void AGameplayAbilityTargetActor_GroundTrace::StartTargeting(UGameplayAbility * InAbility)
```

AST · строки 21–45

```
24 Если (CollisionRadius > 0.0f)
27   Если ((CollisionHeight * 0.5f) > CollisionRadius)
29     Записывает в CollisionShape значение FCollisionShape::MakeCapsule(CollisionRadius, CollisionHeight * 0.5f)
30     Записывает в CollisionHeightOffset значение CollisionHeight * 0.5f
32   Иначе
34     Записывает в CollisionShape значение FCollisionShape::MakeSphere(CollisionRadius)
35     Записывает в CollisionHeight значение 0.0f
36     Записывает в CollisionHeightOffset значение CollisionRadius
39 Иначе
42   Записывает в CollisionRadius значение CollisionHeight = 0.0f
44 Вызывает Super::StartTargeting(InAbility)
```

<a id="sym-613092"></a>

## AGameplayAbilityTargetActor_GroundTrace::AdjustCollisionResultForShape

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_GroundTrace.cpp, строка 47 · function

```
bool AGameplayAbilityTargetActor_GroundTrace::AdjustCollisionResultForShape(const FVector OriginalStartPoint,const FVector OriginalEndPoint,const FCollisionQueryParams Params,FHitResult & OutHitResult) const
```

AST · строки 47–141

```
49 Объявляет — UWorld *ThisWorld = GetWorld();
51 Объявляет — FVector Movement = (OriginalEndPoint - OriginalStartPoint);
52 Объявляет — FVector MovementDirection = Movement.GetSafeNormal();
53 Объявляет — float MovementMagnitude2D = Movement.Size2D();
55 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
56   Если (bDebug)
58     Если (CollisionShape.ShapeType == ECollisionShape::Capsule)
60       Вызывает DrawDebugCapsule(ThisWorld, OriginalEndPoint, CollisionHeight * 0.5f, CollisionRadius, FQuat::Identity, FColor::Black)
62     Иначе
64       Вызывает DrawDebugSphere(ThisWorld, OriginalEndPoint, CollisionRadius, 8, FColor::Black)
69 Если (MovementMagnitude2D <= (CollisionRadius * 2.0f))
71   Возвращает false
77 Объявляет — float IncrementSize = FMath::Clamp<float>(CollisionRadius * 0.5f, 20.0f, 50.0f);
78 Объявляет — float LerpIncrement = IncrementSize / MovementMagnitude2D;
79 Объявляет — FHitResult LocalResult;
80 Объявляет — FVector TraceStart;
81 Объявляет — FVector TraceEnd;
82 Цикл — for (float LerpValue = CollisionRadius / MovementMagnitude2D; LerpValue < 1.0f; LerpValue += LerpIncrement)
84   Записывает в TraceEnd значение TraceStart = OriginalEndPoint - (LerpValue * Movement)
85   Обновляет TraceEnd.Z операцией -= с 99999.0f
86   Вызывает SweepWithFilter(LocalResult, ThisWorld, Filter, TraceStart, TraceEnd, FQuat::Identity, CollisionShape, TraceProfile.Name, Params)
87   Если (!LocalResult.bStartPenetrating)
89     Если (!LocalResult.bBlockingHit || (LocalResult.HitObjectHandle.IsValid() && LocalResult.HitObjectHandle.DoesRepresentClass(APawn::StaticClass())))
92       Ветка препроцессора — #if ENABLE_DRAW_DEBUG
93         Если (bDebug)
95           Если (CollisionShape.ShapeType == ECollisionShape::Capsule)
97             Вызывает DrawDebugCapsule(ThisWorld, LocalResult.Location, CollisionHeight * 0.5f, CollisionRadius, FQuat::Identity, FColor::Yellow)
99           Иначе
101             Вызывает DrawDebugSphere(ThisWorld, LocalResult.Location, CollisionRadius, 8, FColor::Yellow)
105       Переходит к следующей итерации — continue;
107     Ветка препроцессора — #if ENABLE_DRAW_DEBUG
108       Если (bDebug)
110         Если (CollisionShape.ShapeType == ECollisionShape::Capsule)
112           Вызывает DrawDebugCapsule(ThisWorld, LocalResult.Location, CollisionHeight * 0.5f, CollisionRadius, FQuat::Identity, FColor::Green)
114         Иначе
116           Вызывает DrawDebugSphere(ThisWorld, LocalResult.Location, CollisionRadius, 8, FColor::Green)
123     Записывает в OutHitResult значение LocalResult
124     Возвращает true
126   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
127     Если (bDebug)
129       Если (CollisionShape.ShapeType == ECollisionShape::Capsule)
131         Вызывает DrawDebugCapsule(ThisWorld, TraceStart, CollisionHeight * 0.5f, CollisionRadius, FQuat::Identity, FColor::Red)
133       Иначе
135         Вызывает DrawDebugSphere(ThisWorld, TraceStart, CollisionRadius, 8, FColor::Red)
140 Возвращает false
```

<a id="sym-613093"></a>

## AGameplayAbilityTargetActor_GroundTrace::PerformTrace

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_GroundTrace.cpp, строка 143 · function

```
FHitResult AGameplayAbilityTargetActor_GroundTrace::PerformTrace(AActor * InSourceActor)
```

AST · строки 143–200

```
145 Объявляет — bool bTraceComplex = false;
147 Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(AGameplayAbilityTargetActor_GroundTrace), bTraceComplex);
148 Записывает в Params.bReturnPhysicalMaterial значение true
149 Вызывает Params.AddIgnoredActor(InSourceActor)
151 Объявляет — FVector TraceStart = StartLocation.GetTargetingTransform().GetLocation();
152 Объявляет — FVector TraceEnd;
153 Вызывает AimWithPlayerController(InSourceActor, Params, TraceStart, TraceEnd)
157 Объявляет — FHitResult ReturnHitResult;
159 Вызывает LineTraceWithFilter(ReturnHitResult, InSourceActor->GetWorld(), Filter, TraceStart, TraceEnd, TraceProfile.Name, Params)
161 Если (!ReturnHitResult.bBlockingHit)
163   Записывает в ReturnHitResult.Location значение TraceEnd
167 Записывает в TraceStart значение ReturnHitResult.Location - (TraceEnd - TraceStart).GetSafeNormal()
168 Записывает в TraceEnd значение TraceStart
169 Обновляет TraceStart.Z операцией += с CollisionHeightOffset
170 Обновляет TraceEnd.Z операцией -= с 99999.0f
171 Вызывает LineTraceWithFilter(ReturnHitResult, InSourceActor->GetWorld(), Filter, TraceStart, TraceEnd, TraceProfile.Name, Params)
174 Записывает в bLastTraceWasGood значение true
177 Если (CollisionShape.ShapeType != ECollisionShape::Line)
179   Обновляет ReturnHitResult.Location.Z операцией += с CollisionHeightOffset
180   Записывает в TraceStart значение InSourceActor->GetActorLocation()
181   Записывает в TraceEnd значение ReturnHitResult.Location
182   Обновляет TraceStart.Z операцией += с CollisionHeightOffset
183   Записывает в bLastTraceWasGood значение AdjustCollisionResultForShape(TraceStart, TraceEnd, Params, ReturnHitResult)
184   Если (bLastTraceWasGood)
186     Обновляет ReturnHitResult.Location.Z операцией -= с CollisionHeightOffset
190 Если (AGameplayAbilityWorldReticle* LocalReticleActor = ReticleActor.Get())
192   Вызывает LocalReticleActor->SetIsTargetValid(bLastTraceWasGood)
193   Вызывает LocalReticleActor->SetActorLocation(ReturnHitResult.Location)
197 Записывает в ReturnHitResult.TraceStart значение StartLocation.GetTargetingTransform().GetLocation()
199 Возвращает ReturnHitResult
```

<a id="sym-613094"></a>

## AGameplayAbilityTargetActor_GroundTrace::IsConfirmTargetingAllowed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_GroundTrace.cpp, строка 202 · function

```
bool AGameplayAbilityTargetActor_GroundTrace::IsConfirmTargetingAllowed()
```

AST · строки 202–205

```
204 Возвращает bLastTraceWasGood
```

<a id="sym-613095"></a>

## AGameplayAbilityTargetActor_Radius::AGameplayAbilityTargetActor_Radius

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_Radius.cpp, строка 20 · function

```
AGameplayAbilityTargetActor_Radius::AGameplayAbilityTargetActor_Radius(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–26

```
21 Инициализирует — : Super(ObjectInitializer)
23 Записывает в PrimaryActorTick.bCanEverTick значение true
24 Записывает в PrimaryActorTick.TickGroup значение TG_PrePhysics
25 Записывает в ShouldProduceTargetDataOnServer значение true
```

<a id="sym-613096"></a>

## AGameplayAbilityTargetActor_Radius::StartTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_Radius.cpp, строка 28 · function

```
void AGameplayAbilityTargetActor_Radius::StartTargeting(UGameplayAbility * InAbility)
```

AST · строки 28–32

```
30 Вызывает Super::StartTargeting(InAbility)
31 Записывает в SourceActor значение InAbility->GetCurrentActorInfo()->AvatarActor.Get()
```

<a id="sym-613097"></a>

## AGameplayAbilityTargetActor_Radius::ConfirmTargetingAndContinue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_Radius.cpp, строка 34 · function

```
void AGameplayAbilityTargetActor_Radius::ConfirmTargetingAndContinue()
```

AST · строки 34–43

```
36 Вызывает check(ShouldProduceTargetData())
37 Если (SourceActor)
39   Объявляет — FVector Origin = StartLocation.GetTargetingTransform().GetLocation();
40   Объявляет — FGameplayAbilityTargetDataHandle Handle = MakeTargetData(PerformOverlap(Origin), Origin);
41   Вызывает TargetDataReadyDelegate.Broadcast(Handle)
```

<a id="sym-613098"></a>

## AGameplayAbilityTargetActor_Radius::MakeTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_Radius.cpp, строка 45 · function

```
FGameplayAbilityTargetDataHandle AGameplayAbilityTargetActor_Radius::MakeTargetData(const TArray<TWeakObjectPtr<AActor>> & Actors,const FVector & Origin) const
```

AST · строки 45–54

```
47 Если (OwningAbility)
50   Возвращает StartLocation.MakeTargetDataHandleFromActors(Actors, false)
53 Возвращает FGameplayAbilityTargetDataHandle()
```

<a id="sym-613099"></a>

## AGameplayAbilityTargetActor_Radius::PerformOverlap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_Radius.cpp, строка 56 · function

```
TArray<TWeakObjectPtr<AActor>> AGameplayAbilityTargetActor_Radius::PerformOverlap(const FVector & Origin)
```

AST · строки 56–92

```
58 Объявляет — bool bTraceComplex = false;
60 Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(RadiusTargetingOverlap), bTraceComplex);
61 Записывает в Params.bReturnPhysicalMaterial значение false
63 Объявляет — TArray<FOverlapResult> Overlaps;
65 Вызывает SourceActor->GetWorld()->OverlapMultiByObjectType(Overlaps, Origin, FQuat::Identity, FCollisionObjectQueryParams(ECC_Pawn), FCollisionShape::MakeSphere(Radius), Params)
67 Объявляет — TArray<TWeakObjectPtr<AActor>> HitActors;
69 Цикл — for (int32 i = 0; i < Overlaps.Num(); ++i)
72   Объявляет — APawn* PawnActor = Overlaps[i].OverlapObjectHandle.FetchActor<APawn>();
73   Если (PawnActor && !HitActors.Contains(PawnActor) && Filter.FilterPassesForActor(PawnActor))
75     Вызывает HitActors.Add(PawnActor)
79 Если (bDebug)
81   Объявляет — const FColor& DebugColor = HitActors.Num() == 0 ? FColor::Red : FColor::Green;
82   Вызывает UE_VLOG_SPHERE(SourceActor, LogAbilitySystem, Log, Origin, Radius, DebugColor, TEXT("TargetActor Radius"))
84   Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
85     Объявляет — constexpr bool bPersistent = false;
86     Объявляет — constexpr float LifeTime = 2.0f;
87     Вызывает DrawDebugSphere(GetWorld(), Origin, Radius, 16, DebugColor, bPersistent, LifeTime)
91 Возвращает HitActors
```

<a id="sym-613100"></a>

## AGameplayAbilityTargetActor_SingleLineTrace::AGameplayAbilityTargetActor_SingleLineTrace

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_SingleLineTrace.cpp, строка 14 · function

```
AGameplayAbilityTargetActor_SingleLineTrace::AGameplayAbilityTargetActor_SingleLineTrace(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-613101"></a>

## AGameplayAbilityTargetActor_SingleLineTrace::PerformTrace

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_SingleLineTrace.cpp, строка 19 · function

```
FHitResult AGameplayAbilityTargetActor_SingleLineTrace::PerformTrace(AActor * InSourceActor)
```

AST · строки 19–62

```
21 Объявляет — bool bTraceComplex = false;
22 Объявляет — TArray<AActor*> ActorsToIgnore;
24 Вызывает ActorsToIgnore.Add(InSourceActor)
26 Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(AGameplayAbilityTargetActor_SingleLineTrace), bTraceComplex);
27 Записывает в Params.bReturnPhysicalMaterial значение true
28 Вызывает Params.AddIgnoredActors(ActorsToIgnore)
30 Объявляет — FVector TraceStart = StartLocation.GetTargetingTransform().GetLocation();
31 Объявляет — FVector TraceEnd;
32 Вызывает AimWithPlayerController(InSourceActor, Params, TraceStart, TraceEnd)
36 Объявляет — FHitResult ReturnHitResult;
37 Вызывает LineTraceWithFilter(ReturnHitResult, InSourceActor->GetWorld(), Filter, TraceStart, TraceEnd, TraceProfile.Name, Params)
39 Если (!ReturnHitResult.bBlockingHit)
41   Записывает в ReturnHitResult.Location значение TraceEnd
43 Если (AGameplayAbilityWorldReticle* LocalReticleActor = ReticleActor.Get())
45   Объявляет — const bool bHitActor = (ReturnHitResult.bBlockingHit && (ReturnHitResult.HitObjectHandle.IsValid()));
46   Объявляет — const FVector ReticleLocation = (bHitActor && LocalReticleActor->bSnapToTargetedActor) ? ReturnHitResult.HitObjectHandle.GetLocation() : ReturnHitResult.Location;
50   Вызывает LocalReticleActor->SetActorLocation(ReticleLocation)
51   Вызывает LocalReticleActor->SetIsTargetAnActor(bHitActor)
54 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
55   Если (bDebug)
57     Вызывает DrawDebugLine(GetWorld(), TraceStart, TraceEnd, FColor::Green)
58     Вызывает DrawDebugSphere(GetWorld(), TraceEnd, 100.0f, 16, FColor::Green)
61 Возвращает ReturnHitResult
```

<a id="sym-613102"></a>

## AGameplayAbilityTargetActor_Trace::AGameplayAbilityTargetActor_Trace

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_Trace.cpp, строка 17 · function

```
AGameplayAbilityTargetActor_Trace::AGameplayAbilityTargetActor_Trace(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–25

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в PrimaryActorTick.bCanEverTick значение true
21 Записывает в PrimaryActorTick.TickGroup значение TG_PostUpdateWork
23 Записывает в MaxRange значение 999999.0f
24 Записывает в bTraceAffectsAimPitch значение true
```

<a id="sym-613103"></a>

## AGameplayAbilityTargetActor_Trace::EndPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_Trace.cpp, строка 27 · function

```
void AGameplayAbilityTargetActor_Trace::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 27–35

```
29 Если (ReticleActor.IsValid())
31   Вызывает ReticleActor.Get()->Destroy()
34 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-613104"></a>

## AGameplayAbilityTargetActor_Trace::LineTraceWithFilter

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_Trace.cpp, строка 37 · function

```
void AGameplayAbilityTargetActor_Trace::LineTraceWithFilter(FHitResult & OutHitResult,const UWorld * World,const FGameplayTargetDataFilterHandle FilterHandle,const FVector & Start,const FVector & End,FName ProfileName,const FCollisionQueryParams Params)
```

AST · строки 37–58

```
39 Вызывает check(World)
41 Объявляет — TArray<FHitResult> HitResults;
42 Вызывает World->LineTraceMultiByProfile(HitResults, Start, End, ProfileName, Params)
44 Записывает в OutHitResult.TraceStart значение Start
45 Записывает в OutHitResult.TraceEnd значение End
47 Цикл — for (int32 HitIdx = 0; HitIdx < HitResults.Num(); ++HitIdx)
49   Объявляет — const FHitResult& Hit = HitResults[HitIdx];
51   Если (!Hit.HitObjectHandle.IsValid() || FilterHandle.FilterPassesForActor(Hit.HitObjectHandle.FetchActor()))
53     Записывает в OutHitResult значение Hit
54     Записывает в OutHitResult.bBlockingHit значение true
55     Завершает вызов без значения
```

<a id="sym-613105"></a>

## AGameplayAbilityTargetActor_Trace::SweepWithFilter

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_Trace.cpp, строка 60 · function

```
void AGameplayAbilityTargetActor_Trace::SweepWithFilter(FHitResult & OutHitResult,const UWorld * World,const FGameplayTargetDataFilterHandle FilterHandle,const FVector & Start,const FVector & End,const FQuat & Rotation,const FCollisionShape CollisionShape,FName ProfileName,const FCollisionQueryParams Params)
```

AST · строки 60–81

```
62 Вызывает check(World)
64 Объявляет — TArray<FHitResult> HitResults;
65 Вызывает World->SweepMultiByProfile(HitResults, Start, End, Rotation, ProfileName, CollisionShape, Params)
67 Записывает в OutHitResult.TraceStart значение Start
68 Записывает в OutHitResult.TraceEnd значение End
70 Цикл — for (int32 HitIdx = 0; HitIdx < HitResults.Num(); ++HitIdx)
72   Объявляет — const FHitResult& Hit = HitResults[HitIdx];
74   Если (!Hit.HitObjectHandle.IsValid() || FilterHandle.FilterPassesForActor(Hit.HitObjectHandle.FetchActor()))
76     Записывает в OutHitResult значение Hit
77     Записывает в OutHitResult.bBlockingHit значение true
78     Завершает вызов без значения
```

<a id="sym-613106"></a>

## AGameplayAbilityTargetActor_Trace::AimWithPlayerController

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_Trace.cpp, строка 83 · function

```
void AGameplayAbilityTargetActor_Trace::AimWithPlayerController(const AActor * InSourceActor,FCollisionQueryParams Params,const FVector & TraceStart,FVector & OutTraceEnd,bool bIgnorePitch) const
```

AST · строки 83–132

```
85 Если (!OwningAbility)
87   Завершает вызов без значения
90 Объявляет — APlayerController* PC = OwningAbility->GetCurrentActorInfo()->PlayerController.Get();
91 Вызывает check(PC)
93 Объявляет — FVector ViewStart;
94 Объявляет — FRotator ViewRot;
95 Вызывает PC->GetPlayerViewPoint(ViewStart, ViewRot)
97 Объявляет — const FVector ViewDir = ViewRot.Vector();
98 Объявляет — FVector ViewEnd = ViewStart + (ViewDir * MaxRange);
100 Вызывает ClipCameraRayToAbilityRange(ViewStart, ViewDir, TraceStart, MaxRange, ViewEnd)
102 Объявляет — FHitResult HitResult;
103 Вызывает LineTraceWithFilter(HitResult, InSourceActor->GetWorld(), Filter, ViewStart, ViewEnd, TraceProfile.Name, Params)
105 Объявляет — const bool bUseTraceResult = HitResult.bBlockingHit && (FVector::DistSquared(TraceStart, HitResult.Location) <= (MaxRange * MaxRange));
107 Объявляет — const FVector AdjustedEnd = (bUseTraceResult) ? HitResult.Location : ViewEnd;
109 Объявляет — FVector AdjustedAimDir = (AdjustedEnd - TraceStart).GetSafeNormal();
110 Если (AdjustedAimDir.IsZero())
112   Записывает в AdjustedAimDir значение ViewDir
115 Если (!bTraceAffectsAimPitch && bUseTraceResult)
117   Объявляет — FVector OriginalAimDir = (ViewEnd - TraceStart).GetSafeNormal();
119   Если (!OriginalAimDir.IsZero())
122     Объявляет — const FRotator OriginalAimRot = OriginalAimDir.Rotation();
124     Объявляет — FRotator AdjustedAimRot = AdjustedAimDir.Rotation();
125     Записывает в AdjustedAimRot.Pitch значение OriginalAimRot.Pitch
127     Записывает в AdjustedAimDir значение AdjustedAimRot.Vector()
131 Записывает в OutTraceEnd значение TraceStart + (AdjustedAimDir * MaxRange)
```

<a id="sym-613107"></a>

## AGameplayAbilityTargetActor_Trace::ClipCameraRayToAbilityRange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_Trace.cpp, строка 134 · function

```
bool AGameplayAbilityTargetActor_Trace::ClipCameraRayToAbilityRange(FVector CameraLocation,FVector CameraDirection,FVector AbilityCenter,float AbilityRange,FVector & ClippedPosition)
```

AST · строки 134–151

```
136 Объявляет — FVector CameraToCenter = AbilityCenter - CameraLocation;
137 Объявляет — float DotToCenter = FVector::DotProduct(CameraToCenter, CameraDirection);
138 Если (DotToCenter >= 0)
140   Объявляет — float DistanceSquared = CameraToCenter.SizeSquared() - (DotToCenter * DotToCenter);
141   Объявляет — float RadiusSquared = (AbilityRange * AbilityRange);
142   Если (DistanceSquared <= RadiusSquared)
144     Объявляет — float DistanceFromCamera = FMath::Sqrt(RadiusSquared - DistanceSquared);
145     Объявляет — float DistanceAlongRay = DotToCenter + DistanceFromCamera;
146     Записывает в ClippedPosition значение CameraLocation + (DistanceAlongRay * CameraDirection)
147     Возвращает true
150 Возвращает false
```

<a id="sym-613108"></a>

## AGameplayAbilityTargetActor_Trace::StartTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_Trace.cpp, строка 153 · function

```
void AGameplayAbilityTargetActor_Trace::StartTargeting(UGameplayAbility * InAbility)
```

AST · строки 153–177

```
155 Вызывает Super::StartTargeting(InAbility)
156 Записывает в SourceActor значение InAbility->GetCurrentActorInfo()->AvatarActor.Get()
158 Если (ReticleClass)
160   Объявляет — AGameplayAbilityWorldReticle* SpawnedReticleActor = GetWorld()->SpawnActor<AGameplayAbilityWorldReticle>(ReticleClass, GetActorLocation(), GetActorRotation());
161   Если (SpawnedReticleActor)
163     Вызывает SpawnedReticleActor->InitializeReticle(this, PrimaryPC, ReticleParams)
164     Записывает в ReticleActor значение SpawnedReticleActor
171     Если (!ShouldProduceTargetDataOnServer)
173       Вызывает SpawnedReticleActor->SetReplicates(false)
```

<a id="sym-613109"></a>

## AGameplayAbilityTargetActor_Trace::Tick

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_Trace.cpp, строка 179 · function

```
void AGameplayAbilityTargetActor_Trace::Tick(float DeltaSeconds)
```

AST · строки 179–197

```
182 Если (SourceActor && SourceActor->GetLocalRole() != ENetRole::ROLE_SimulatedProxy)
184   Объявляет — FHitResult HitResult = PerformTrace(SourceActor);
185   Объявляет — FVector EndPoint = HitResult.Component.IsValid() ? HitResult.ImpactPoint : HitResult.TraceEnd;
187   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
188     Если (bDebug)
190       Вызывает DrawDebugLine(GetWorld(), SourceActor->GetActorLocation(), EndPoint, FColor::Green, false)
191       Вызывает DrawDebugSphere(GetWorld(), EndPoint, 16, 10, FColor::Green, false)
195   Вызывает SetActorLocationAndRotation(EndPoint, SourceActor->GetActorRotation())
```

<a id="sym-613110"></a>

## AGameplayAbilityTargetActor_Trace::ConfirmTargetingAndContinue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_Trace.cpp, строка 199 · function

```
void AGameplayAbilityTargetActor_Trace::ConfirmTargetingAndContinue()
```

AST · строки 199–208

```
201 Вызывает check(ShouldProduceTargetData())
202 Если (SourceActor)
204   Записывает в bDebug значение false
205   Объявляет — FGameplayAbilityTargetDataHandle Handle = MakeTargetData(PerformTrace(SourceActor));
206   Вызывает TargetDataReadyDelegate.Broadcast(Handle)
```

<a id="sym-613111"></a>

## AGameplayAbilityTargetActor_Trace::MakeTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetActor_Trace.cpp, строка 210 · function

```
FGameplayAbilityTargetDataHandle AGameplayAbilityTargetActor_Trace::MakeTargetData(const FHitResult & HitResult) const
```

Возвращает результат StartLocation.MakeTargetDataHandleFromHitResult с аргументами OwningAbility, HitResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–214

```
213 Возвращает StartLocation.MakeTargetDataHandleFromHitResult(OwningAbility, HitResult)
```

<a id="sym-613112"></a>

## FGameplayTargetDataFilter::InitializeFilterContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityTargetDataFilter.cpp, строка 13 · function

```
void FGameplayTargetDataFilter::InitializeFilterContext(AActor * FilterActor)
```

Выполняет присваивание SelfActor из FilterActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в SelfActor значение FilterActor
```

<a id="sym-613113"></a>

## AGameplayAbilityWorldReticle::AGameplayAbilityWorldReticle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityWorldReticle.cpp, строка 15 · function

```
AGameplayAbilityWorldReticle::AGameplayAbilityWorldReticle(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–23

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в PrimaryActorTick.bCanEverTick значение true
19 Записывает в PrimaryActorTick.TickGroup значение TG_PrePhysics
20 Записывает в bIsTargetValid значение true
21 Записывает в bIsTargetAnActor значение false
22 Записывает в bFaceOwnerFlat значение true
```

<a id="sym-613114"></a>

## AGameplayAbilityWorldReticle::Tick

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityWorldReticle.cpp, строка 26 · function

```
void AGameplayAbilityWorldReticle::Tick(float DeltaTime)
```

AST · строки 26–31

```
28 Вызывает Super::Tick(DeltaTime)
30 Вызывает FaceTowardSource(bFaceOwnerFlat)
```

<a id="sym-613115"></a>

## AGameplayAbilityWorldReticle::InitializeReticle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityWorldReticle.cpp, строка 33 · function

```
void AGameplayAbilityWorldReticle::InitializeReticle(AGameplayAbilityTargetActor * InTargetingActor,APlayerController * PlayerController,FWorldReticleParameters InParameters)
```

AST · строки 33–41

```
35 Вызывает check(InTargetingActor)
36 Записывает в TargetingActor значение InTargetingActor
37 Записывает в PrimaryPC значение PlayerController
38 Вызывает AddTickPrerequisiteActor(TargetingActor)
39 Записывает в Parameters значение InParameters
40 Вызывает OnParametersInitialized()
```

<a id="sym-613116"></a>

## AGameplayAbilityWorldReticle::IsNetRelevantFor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityWorldReticle.cpp, строка 43 · function

```
bool AGameplayAbilityWorldReticle::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

AST · строки 43–52

```
46 Если (RealViewer == PrimaryPC)
48   Возвращает false
51 Возвращает Super::IsNetRelevantFor(RealViewer, ViewTarget, SrcLocation)
```

<a id="sym-613117"></a>

## AGameplayAbilityWorldReticle::SetIsTargetValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityWorldReticle.cpp, строка 54 · function

```
void AGameplayAbilityWorldReticle::SetIsTargetValid(bool bNewValue)
```

AST · строки 54–61

```
56 Если (bIsTargetValid != bNewValue)
58   Записывает в bIsTargetValid значение bNewValue
59   Вызывает OnValidTargetChanged(bNewValue)
```

<a id="sym-613118"></a>

## AGameplayAbilityWorldReticle::SetIsTargetAnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityWorldReticle.cpp, строка 63 · function

```
void AGameplayAbilityWorldReticle::SetIsTargetAnActor(bool bNewValue)
```

AST · строки 63–70

```
65 Если (bIsTargetAnActor != bNewValue)
67   Записывает в bIsTargetAnActor значение bNewValue
68   Вызывает OnTargetingAnActor(bNewValue)
```

<a id="sym-613119"></a>

## AGameplayAbilityWorldReticle::FaceTowardSource

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityWorldReticle.cpp, строка 72 · function

```
void AGameplayAbilityWorldReticle::FaceTowardSource(bool bFaceIn2D)
```

AST · строки 72–105

```
74 Объявляет — AActor* FacingActor = TargetingActor.Get();
76 Если (TargetingActor.Get() && TargetingActor->SourceActor)
78   Записывает в FacingActor значение TargetingActor->SourceActor
81 Если (FacingActor)
83   Если (bFaceIn2D)
85     Объявляет — FVector FacingVector = (FacingActor->GetActorLocation() - GetActorLocation()).GetSafeNormal2D();
86     Если (FacingVector.IsZero())
88       Записывает в FacingVector значение -GetActorForwardVector().GetSafeNormal2D()
90     Если (!FacingVector.IsZero())
92       Вызывает SetActorRotation(FacingVector.Rotation())
95   Иначе
97     Объявляет — FVector FacingVector = (FacingActor->GetActorLocation() - GetActorLocation()).GetSafeNormal();
98     Если (FacingVector.IsZero())
100       Записывает в FacingVector значение -GetActorForwardVector().GetSafeNormal()
102     Вызывает SetActorRotation(FacingVector.Rotation())
```

<a id="sym-613120"></a>

## AGameplayAbilityWorldReticle_ActorVisualization::AGameplayAbilityWorldReticle_ActorVisualization

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityWorldReticle_ActorVisualization.cpp, строка 16 · function

```
AGameplayAbilityWorldReticle_ActorVisualization::AGameplayAbilityWorldReticle_ActorVisualization(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–32

```
17 Инициализирует — : Super(ObjectInitializer)
22 Записывает в CollisionComponent значение CreateDefaultSubobject<UCapsuleComponent>(TEXT("CollisionCapsule0"))
23 Вызывает CollisionComponent->InitCapsuleSize(0.f, 0.f)
24 Записывает в CollisionComponent->AlwaysLoadOnClient значение true
25 Вызывает CollisionComponent->SetUsingAbsoluteScale(true)
27 Вызывает CollisionComponent->SetCanEverAffectNavigation(false)
28 Вызывает CollisionComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
31 Записывает в RootComponent значение CollisionComponent
```

<a id="sym-613121"></a>

## AGameplayAbilityWorldReticle_ActorVisualization::InitializeReticleVisualizationInformation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityWorldReticle_ActorVisualization.cpp, строка 35 · function

```
void AGameplayAbilityWorldReticle_ActorVisualization::InitializeReticleVisualizationInformation(AGameplayAbilityTargetActor * InTargetingActor,AActor * VisualizationActor,UMaterialInterface * VisualizationMaterial)
```

AST · строки 35–69

```
37 Если (VisualizationActor)
40   Объявляет — TInlineComponentArray<UMeshComponent*> MeshComps;
41   Объявляет — USceneComponent* MyRoot = GetRootComponent();
42   Вызывает VisualizationActor->GetComponents(MeshComps)
43   Вызывает check(MyRoot)
45   Записывает в TargetingActor значение InTargetingActor
46   Вызывает AddTickPrerequisiteActor(TargetingActor)
48   Перебор — for (UMeshComponent* MeshComp : MeshComps)
51     Если (MeshComp == VisualizationActor->GetRootComponent())
53       Вызывает VisualizationActor->SetRootComponent(NULL)
57     Вызывает MeshComp->SetCollisionEnabled(ECollisionEnabled::NoCollision)
60     Вызывает MeshComp->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
61     Вызывает MeshComp->AttachToComponent(MyRoot, FAttachmentTransformRules::KeepRelativeTransform)
62     Вызывает MeshComp->Rename(nullptr, this)
63     Если (VisualizationMaterial)
65       Вызывает MeshComp->SetMaterial(0, VisualizationMaterial)
```

<a id="sym-613122"></a>

## AGameplayAbilityWorldReticle_ActorVisualization::EndPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbilityWorldReticle_ActorVisualization.cpp, строка 71 · function

```
void AGameplayAbilityWorldReticle_ActorVisualization::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

Передаёт управление Super::EndPlay с аргументами EndPlayReason. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-613123"></a>

## UGameplayAbility_CharacterJump::UGameplayAbility_CharacterJump

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility_CharacterJump.cpp, строка 14 · function

```
UGameplayAbility_CharacterJump::UGameplayAbility_CharacterJump(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–19

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в NetExecutionPolicy значение EGameplayAbilityNetExecutionPolicy::LocalPredicted
18 Записывает в InstancingPolicy значение EGameplayAbilityInstancingPolicy::NonInstanced
```

<a id="sym-613124"></a>

## UGameplayAbility_CharacterJump::ActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility_CharacterJump.cpp, строка 21 · function

```
void UGameplayAbility_CharacterJump::ActivateAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const FGameplayEventData * TriggerEventData)
```

AST · строки 21–34

```
24 Если (HasAuthorityOrPredictionKey(ActorInfo, &ActivationInfo))
26   Если (!CommitAbility(Handle, ActorInfo, ActivationInfo))
28     Завершает вызов без значения
31   Объявляет — ACharacter * Character = CastChecked<ACharacter>(ActorInfo->AvatarActor.Get());
32   Вызывает Character->Jump()
```

<a id="sym-613125"></a>

## UGameplayAbility_CharacterJump::InputReleased

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility_CharacterJump.cpp, строка 36 · function

```
void UGameplayAbility_CharacterJump::InputReleased(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo)
```

AST · строки 36–42

```
38 Если (ActorInfo != NULL && ActorInfo->AvatarActor != NULL)
40   Вызывает CancelAbility(Handle, ActorInfo, ActivationInfo, true)
```

<a id="sym-613126"></a>

## UGameplayAbility_CharacterJump::CanActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility_CharacterJump.cpp, строка 44 · function

```
bool UGameplayAbility_CharacterJump::CanActivateAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayTagContainer * SourceTags,const FGameplayTagContainer * TargetTags,OUT FGameplayTagContainer * OptionalRelevantTags) const
```

AST · строки 44–53

```
46 Если (!Super::CanActivateAbility(Handle, ActorInfo, SourceTags, TargetTags, OptionalRelevantTags))
48   Возвращает false
51 Объявляет — const ACharacter* Character = CastChecked<ACharacter>(ActorInfo->AvatarActor.Get(), ECastCheckedType::NullAllowed);
52 Возвращает (Character && Character->CanJump())
```

<a id="sym-613127"></a>

## UGameplayAbility_CharacterJump::CancelAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility_CharacterJump.cpp, строка 61 · function

```
void UGameplayAbility_CharacterJump::CancelAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,bool bReplicateCancelAbility)
```

AST · строки 61–73

```
63 Если (ScopeLockCount > 0)
65   Вызывает WaitingToExecute.Add(FPostLockDelegate::CreateUObject(this, &UGameplayAbility_CharacterJump::CancelAbility, Handle, ActorInfo, ActivationInfo, bReplicateCancelAbility))
66   Завершает вызов без значения
69 Вызывает Super::CancelAbility(Handle, ActorInfo, ActivationInfo, bReplicateCancelAbility)
71 Объявляет — ACharacter * Character = CastChecked<ACharacter>(ActorInfo->AvatarActor.Get());
72 Вызывает Character->StopJumping()
```

<a id="sym-613128"></a>

## UGameplayAbility_Montage::UGameplayAbility_Montage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility_Montage.cpp, строка 15 · function

```
UGameplayAbility_Montage::UGameplayAbility_Montage(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–20

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в PlayRate значение 1.f
19 Записывает в NetExecutionPolicy значение EGameplayAbilityNetExecutionPolicy::ServerInitiated
```

<a id="sym-613129"></a>

## UGameplayAbility_Montage::ActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility_Montage.cpp, строка 22 · function

```
void UGameplayAbility_Montage::ActivateAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const FGameplayEventData * TriggerEventData)
```

AST · строки 22–62

```
24 Если (!CommitAbility(Handle, ActorInfo, ActivationInfo))
26   Завершает вызов без значения
29 Объявляет — UAnimInstance* AnimInstance = ActorInfo->GetAnimInstance();
31 Если (MontageToPlay != nullptr && AnimInstance != nullptr && AnimInstance->GetActiveMontageInstance() == nullptr)
33   Объявляет — TArray<FActiveGameplayEffectHandle> AppliedEffects;
36   Объявляет — TArray<const UGameplayEffect*> Effects;
37   Вызывает GetGameplayEffectsWhileAnimating(Effects)
38   Если (Effects.Num() > 0)
40     Объявляет — UAbilitySystemComponent* const AbilitySystemComponent = ActorInfo->AbilitySystemComponent.Get();
41     Перебор — for (const UGameplayEffect* Effect : Effects)
43       Объявляет — FActiveGameplayEffectHandle EffectHandle = AbilitySystemComponent->ApplyGameplayEffectToSelf(Effect, 1.f, MakeEffectContext(Handle, ActorInfo));
44       Если (EffectHandle.IsValid())
46         Вызывает AppliedEffects.Add(EffectHandle)
51   Объявляет — float const Duration = AnimInstance->Montage_Play(MontageToPlay, PlayRate);
53   Объявляет — FOnMontageEnded EndDelegate;
54   Вызывает EndDelegate.BindUObject(this, &UGameplayAbility_Montage::OnMontageEnded, ActorInfo->AbilitySystemComponent, AppliedEffects)
55   Вызывает AnimInstance->Montage_SetEndDelegate(EndDelegate)
57   Если (SectionName != NAME_None)
59     Вызывает AnimInstance->Montage_JumpToSection(SectionName)
```

<a id="sym-613130"></a>

## UGameplayAbility_Montage::OnMontageEnded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility_Montage.cpp, строка 64 · function

```
void UGameplayAbility_Montage::OnMontageEnded(UAnimMontage * Montage,bool bInterrupted,TWeakObjectPtr<UAbilitySystemComponent> AbilitySystemComponentPtr,TArray<FActiveGameplayEffectHandle> AppliedEffects)
```

AST · строки 64–75

```
67 Объявляет — UAbilitySystemComponent* const AbilitySystemComponent = AbilitySystemComponentPtr.Get();
68 Если (AbilitySystemComponent)
70   Перебор — for (FActiveGameplayEffectHandle Handle : AppliedEffects)
72     Вызывает AbilitySystemComponent->RemoveActiveGameplayEffect(Handle)
```

<a id="sym-613131"></a>

## UGameplayAbility_Montage::GetGameplayEffectsWhileAnimating

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility_Montage.cpp, строка 77 · function

```
void UGameplayAbility_Montage::GetGameplayEffectsWhileAnimating(TArray<const UGameplayEffect * > & OutEffects) const
```

AST · строки 77–88

```
79 Вызывает OutEffects.Append(GameplayEffectsWhileAnimating)
81 Перебор — for ( TSubclassOf<UGameplayEffect> EffectClass : GameplayEffectClassesWhileAnimating )
83   Если ( EffectClass )
85     Вызывает OutEffects.Add(EffectClass->GetDefaultObject<UGameplayEffect>())
```

<a id="sym-613132"></a>

## DebugRecordAbilityTaskCreated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 11 · prototype

```
void DebugRecordAbilityTaskCreated(const UAbilityTask * NewTask)
```

[Разбор связанной реализации](symbols-0614.md#sym-613154)

<a id="sym-613133"></a>

## DebugRecordAbilityTaskDestroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 12 · prototype

```
void DebugRecordAbilityTaskDestroyed(const UAbilityTask * NewTask)
```

[Разбор связанной реализации](symbols-0614.md#sym-613156)

<a id="sym-613134"></a>

## DebugPrintAbilityTasksByClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 13 · prototype

```
void DebugPrintAbilityTasksByClass()
```

[Разбор связанной реализации](symbols-0614.md#sym-613157)

<a id="sym-613135"></a>

## UAbilityTask::UAbilityTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 71 · function

```
UAbilityTask::UAbilityTask(const FObjectInitializer & ObjectInitializer)
```

AST · строки 71–112

```
72 Инициализирует — : Super(ObjectInitializer)
74 Записывает в WaitStateBitMask значение static_cast<uint8>(EAbilityTaskWaitState::WaitingOnGame)
76 Если (!HasAnyFlags(RF_ClassDefaultObject))
78   Если (AbilityTaskCVars::AbilityTaskRecordingType >= AbilityTaskConstants::DebugMinValueToEnableRecording)
80     Вызывает DebugRecordAbilityTaskCreated(this)
83   Объявляет — bool bExceededAbilityTaskMaxCount = false;
85   Операция — ++GlobalAbilityTaskCount
86   Вызывает SET_DWORD_STAT(STAT_AbilitySystem_TaskCount, GlobalAbilityTaskCount)
87   Если (!(GlobalAbilityTaskCount < AbilityTaskCVars::AbilityTaskMaxCount))
89     Записывает в bExceededAbilityTaskMaxCount значение true
91     Вызывает ABILITY_LOG(Warning, TEXT("Way too many AbilityTasks are currently active! %d. %s"), GlobalAbilityTaskCount, *GetClass()->GetName())
94     Если (AbilityTaskCVars::AbilityTaskRecordingType >= AbilityTaskConstants::DebugMinValueToEnableRecording)
96       Объявляет — static bool bHasDumpedAbilityTasks = false;
98       Если (!bHasDumpedAbilityTasks)
100         Вызывает DebugPrintAbilityTasksByClass()
101         Записывает в bHasDumpedAbilityTasks значение true
104         Вызывает GLog->FlushThreadedLogs()
105         Вызывает GLog->Flush()
110   Вызывает ensureMsgf(!bExceededAbilityTaskMaxCount, TEXT("Exceeded AbilityTaskMaxCount. For more information in log set AbilitySystem.AbilityTask.Debug.SourceRecordingEnabled to 1 for non-shipping builds, or 2 for all builds (including shipping)."))
```

<a id="sym-613136"></a>

## UAbilityTask::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 114 · function

```
void UAbilityTask::OnDestroy(bool bInOwnerFinished)
```

AST · строки 114–142

```
117 Если (!bWasSuccessfullyDestroyed)
119   Если (!HasAnyFlags(RF_ClassDefaultObject))
121     Вызывает ensureMsgf(GlobalAbilityTaskCount > 0, TEXT("Mismatched AbilityTask counting"))
122     Операция — --GlobalAbilityTaskCount
123     Вызывает SET_DWORD_STAT(STAT_AbilitySystem_TaskCount, GlobalAbilityTaskCount)
125     Если (AbilityTaskCVars::AbilityTaskRecordingType >= AbilityTaskConstants::DebugMinValueToEnableRecording)
127       Вызывает DebugRecordAbilityTaskDestroyed(this)
131   Записывает в bWasSuccessfullyDestroyed значение true
134   Записывает в Ability значение nullptr
136   Вызывает Super::OnDestroy(bInOwnerFinished)
138 Иначе
140   Вызывает ensureMsgf(TaskState == EGameplayTaskState::Finished, TEXT("OnDestroy called twice on %s with invalid state %i"), *GetName(), EnumToUnderlyingType(TaskState))
```

<a id="sym-613137"></a>

## UAbilityTask::BeginDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 144 · function

```
void UAbilityTask::BeginDestroy()
```

AST · строки 144–164

```
146 Вызывает Super::BeginDestroy()
148 Если (!bWasSuccessfullyDestroyed)
150   Записывает в bWasSuccessfullyDestroyed значение true
151   Если (!HasAnyFlags(RF_ClassDefaultObject))
154     Вызывает ensureMsgf(GlobalAbilityTaskCount > 0, TEXT("Mismatched AbilityTask counting"))
155     Операция — --GlobalAbilityTaskCount
156     Вызывает SET_DWORD_STAT(STAT_AbilitySystem_TaskCount, GlobalAbilityTaskCount)
158     Если (AbilityTaskCVars::AbilityTaskRecordingType >= AbilityTaskConstants::DebugMinValueToEnableRecording)
160       Вызывает DebugRecordAbilityTaskDestroyed(this)
```

<a id="sym-613138"></a>

## UAbilityTask::PreDestroyFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 166 · function

```
void UAbilityTask::PreDestroyFromReplication()
```

Выполняет присваивание Ability из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–170

```
169 Записывает в Ability значение nullptr
```

<a id="sym-613139"></a>

## UAbilityTask::GetAbilitySpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 172 · function

```
FGameplayAbilitySpecHandle UAbilityTask::GetAbilitySpecHandle() const
```

AST · строки 172–175

```
174 Возвращает Ability ? Ability->GetCurrentAbilitySpecHandle() : FGameplayAbilitySpecHandle()
```

<a id="sym-613140"></a>

## UAbilityTask::SetAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 177 · function

```
void UAbilityTask::SetAbilitySystemComponent(UAbilitySystemComponent * InAbilitySystemComponent)
```

Выполняет присваивание AbilitySystemComponent из InAbilitySystemComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–180

```
179 Записывает в AbilitySystemComponent значение InAbilitySystemComponent
```

<a id="sym-613141"></a>

## UAbilityTask::InitSimulatedTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 182 · function

```
void UAbilityTask::InitSimulatedTask(UGameplayTasksComponent & InGameplayTasksComponent)
```

AST · строки 182–187

```
184 Вызывает UGameplayTask::InitSimulatedTask(InGameplayTasksComponent)
186 Вызывает SetAbilitySystemComponent(Cast<UAbilitySystemComponent>(TasksComponent.Get()))
```

<a id="sym-613142"></a>

## UAbilityTask::GetActivationPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 189 · function

```
FPredictionKey UAbilityTask::GetActivationPredictionKey() const
```

AST · строки 189–192

```
191 Возвращает Ability ? Ability->GetCurrentActivationInfo().GetActivationPredictionKey() : FPredictionKey()
```

<a id="sym-613143"></a>

## UAbilityTask::ShouldBroadcastAbilityTaskDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 197 · function

```
bool UAbilityTask::ShouldBroadcastAbilityTaskDelegates() const
```

AST · строки 197–207

```
199 Объявляет — bool ShouldBroadcast = (Ability && Ability->IsActive());
201 Если (!ShouldBroadcast && AbilityTaskWarnIfBroadcastSuppress)
203   Вызывает ABILITY_LOG(Warning, TEXT("Suppressing ability task %s broadcast"), *GetDebugString())
206 Возвращает ShouldBroadcast
```

<a id="sym-613144"></a>

## UAbilityTask::IsPredictingClient

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 209 · function

```
bool UAbilityTask::IsPredictingClient() const
```

AST · строки 209–212

```
211 Возвращает Ability && Ability->IsPredictingClient()
```

<a id="sym-613145"></a>

## UAbilityTask::IsForRemoteClient

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 214 · function

```
bool UAbilityTask::IsForRemoteClient() const
```

AST · строки 214–217

```
216 Возвращает Ability && Ability->IsForRemoteClient()
```

<a id="sym-613146"></a>

## UAbilityTask::IsLocallyControlled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 219 · function

```
bool UAbilityTask::IsLocallyControlled() const
```

AST · строки 219–222

```
221 Возвращает Ability && Ability->IsLocallyControlled()
```

<a id="sym-613147"></a>

## UAbilityTask::CallOrAddReplicatedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 224 · function

```
bool UAbilityTask::CallOrAddReplicatedDelegate(EAbilityGenericReplicatedEvent::Type Event,FSimpleMulticastDelegate::FDelegate Delegate)
```

AST · строки 224–232

```
226 Если (!AbilitySystemComponent->CallOrAddReplicatedDelegate(Event, GetAbilitySpecHandle(), GetActivationPredictionKey(), Delegate))
228   Вызывает SetWaitingOnRemotePlayerData()
229   Возвращает false
231 Возвращает true
```

<a id="sym-613148"></a>

## UAbilityTask::SetWaitingOnRemotePlayerData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 234 · function

```
void UAbilityTask::SetWaitingOnRemotePlayerData()
```

AST · строки 234–241

```
236 Если (IsValid(Ability) && AbilitySystemComponent.IsValid())
238   Обновляет WaitStateBitMask операцией |= с (uint8)EAbilityTaskWaitState::WaitingOnUser
239   Вызывает Ability->NotifyAbilityTaskWaitingOnPlayerData(this)
```

<a id="sym-613149"></a>

## UAbilityTask::ClearWaitingOnRemotePlayerData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 243 · function

```
void UAbilityTask::ClearWaitingOnRemotePlayerData()
```

AST · строки 243–246

```
245 Обновляет WaitStateBitMask операцией &= с ~((uint8)EAbilityTaskWaitState::WaitingOnUser)
```

<a id="sym-613150"></a>

## UAbilityTask::IsWaitingOnRemotePlayerdata

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 248 · function

```
bool UAbilityTask::IsWaitingOnRemotePlayerdata() const
```

AST · строки 248–251

```
250 Возвращает (WaitStateBitMask & (uint8)EAbilityTaskWaitState::WaitingOnUser) != 0
```

<a id="sym-613151"></a>

## UAbilityTask::SetWaitingOnAvatar

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 253 · function

```
void UAbilityTask::SetWaitingOnAvatar()
```

AST · строки 253–260

```
255 Если (IsValid(Ability) && AbilitySystemComponent.IsValid())
257   Обновляет WaitStateBitMask операцией |= с (uint8)EAbilityTaskWaitState::WaitingOnAvatar
258   Вызывает Ability->NotifyAbilityTaskWaitingOnAvatar(this)
```

<a id="sym-613152"></a>

## UAbilityTask::ClearWaitingOnAvatar

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 262 · function

```
void UAbilityTask::ClearWaitingOnAvatar()
```

AST · строки 262–265

```
264 Обновляет WaitStateBitMask операцией &= с ~((uint8)EAbilityTaskWaitState::WaitingOnAvatar)
```

<a id="sym-613153"></a>

## UAbilityTask::IsWaitingOnAvatar

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 267 · function

```
bool UAbilityTask::IsWaitingOnAvatar() const
```

AST · строки 267–270

```
269 Возвращает (WaitStateBitMask & (uint8)EAbilityTaskWaitState::WaitingOnAvatar) != 0
```

<a id="sym-613154"></a>

## DebugRecordAbilityTaskCreated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 275 · function

```
void DebugRecordAbilityTaskCreated(const UAbilityTask * NewTask)
```

AST · строки 275–291

```
277 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AbilityTaskDebugRecording)
279 Объявляет — const UClass* ClassPtr = (NewTask != nullptr) ? NewTask->GetClass() : nullptr;
280 Если (ClassPtr != nullptr)
282   Если (StaticAbilityTasksByClass.Contains(ClassPtr))
284     Операция — StaticAbilityTasksByClass[ClassPtr]++
286   Иначе
288     Вызывает StaticAbilityTasksByClass.Add(ClassPtr, 1)
```

<a id="sym-613155"></a>

## UAbilityTask::DebugRecordAbilityTaskCreatedByAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 293 · function

```
void UAbilityTask::DebugRecordAbilityTaskCreatedByAbility(const UObject * Ability)
```

AST · строки 293–314

```
295 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AbilityTaskDebugRecording)
297 Если (!AbilityTaskCVars::bRecordAbilityTaskSourceAbilityCounts || AbilityTaskCVars::AbilityTaskRecordingType < AbilityTaskConstants::DebugMinValueToEnableRecording)
299   Завершает вызов без значения
302 Объявляет — const UClass* ClassPtr = (Ability != nullptr) ? Ability->GetClass() : nullptr;
303 Если (ClassPtr != nullptr)
305   Если (StaticAbilityTasksByAbilityClass.Contains(ClassPtr))
307     Операция — StaticAbilityTasksByAbilityClass[ClassPtr]++
309   Иначе
311     Вызывает StaticAbilityTasksByAbilityClass.Add(ClassPtr, 1)
```

<a id="sym-613156"></a>

## DebugRecordAbilityTaskDestroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 316 · function

```
void DebugRecordAbilityTaskDestroyed(const UAbilityTask * DestroyedTask)
```

AST · строки 316–350

```
318 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AbilityTaskDebugRecording)
320 Объявляет — const UClass* ClassPtr = (DestroyedTask != nullptr) ? DestroyedTask->GetClass() : nullptr;
321 Если (ClassPtr != nullptr)
323   Если (AbilityTaskCVars::bRecordAbilityTaskSourceAbilityCounts)
325     Объявляет — const UClass* AbilityClassPtr = (DestroyedTask->Ability != nullptr) ? DestroyedTask->Ability->GetClass() : nullptr;
326     Если (AbilityClassPtr != nullptr)
328       Если (StaticAbilityTasksByAbilityClass.Contains(AbilityClassPtr))
330         Операция — StaticAbilityTasksByAbilityClass[AbilityClassPtr]--
332         Если (StaticAbilityTasksByAbilityClass[AbilityClassPtr] <= 0)
334           Вызывает StaticAbilityTasksByAbilityClass.Remove(AbilityClassPtr)
340   Если (StaticAbilityTasksByClass.Contains(ClassPtr))
342     Операция — StaticAbilityTasksByClass[ClassPtr]--
344     Если (StaticAbilityTasksByClass[ClassPtr] <= 0)
346       Вызывает StaticAbilityTasksByClass.Remove(ClassPtr)
```

<a id="sym-613157"></a>

## DebugPrintAbilityTasksByClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask.cpp, строка 352 · function

```
void DebugPrintAbilityTasksByClass()
```

AST с фрагментами · строки 352–414

```
354 Если (AbilityTaskCVars::AbilityTaskRecordingType >= AbilityTaskConstants::DebugMinValueToEnableRecording)
356   Объявляет — const int32 NumberOfTopResultsToShow = AbilityTaskCVars::AbilityTaskDebugPrintTopNResults;
357   Объявляет — const int32 NumStaticAbilityTasks = StaticAbilityTasksByClass.Num();
360   Объявляет — const int32 LogElementMax = NumberOfTopResultsToShow > 0 ? NumberOfTopResultsToShow : NumStaticAbilityTasks;
361   Объявляет — int32 LogElementCount = 0;
363   Объявляет — int32 AccumulatedAbilityTasks = 0;
364   Вызывает ABILITY_LOG(Display, TEXT("Logging global UAbilityTask counts (showing top %d results):"), NumberOfTopResultsToShow)
365   Вызывает StaticAbilityTasksByClass.ValueSort(TGreater<int32>())
366   Перебор — for (const TPair<const UClass*, int32>& Pair : StaticAbilityTasksByClass)
369     Если (LogElementCount < LogElementMax)
371       Объявляет — FString SafeName = GetNameSafe(Pair.Key);
372       Вызывает ABILITY_LOG(Display, TEXT("- Class '%s': %d"), *SafeName, Pair.Value)
374       Операция — ++LogElementCount
377     Обновляет AccumulatedAbilityTasks операцией += с Pair.Value
380   Объявляет — const int32 UnaccountedAbilityTasks = GlobalAbilityTaskCount - AccumulatedAbilityTasks;
381   Если (UnaccountedAbilityTasks > 0)
385     Вызывает ABILITY_LOG(Display, TEXT("- Unknown (allocated before recording): %d"), UnaccountedAbilityTasks)
388   Если (AbilityTaskCVars::bRecordAbilityTaskSourceAbilityCounts)
390     Записывает в LogElementCount значение 0
391     Вызывает ABILITY_LOG(Display, TEXT("UAbilityTask counts per Ability Class (showing top %d results):"), NumberOfTopResultsToShow)
392     Вызывает StaticAbilityTasksByAbilityClass.ValueSort(TGreater<int32>())
393     Перебор — for (const TPair<const UClass*, int32>& Pair : StaticAbilityTasksByAbilityClass)
396       Если (LogElementCount >= LogElementMax)
398         Выходит из ближайшего цикла или switch — break;
401       Объявляет — FString SafeName = GetNameSafe(Pair.Key);
402       Вызывает ABILITY_LOG(Display, TEXT("- Ability Class '%s': %d"), *SafeName, Pair.Value)
404       Операция — ++LogElementCount
408   Вызывает ABILITY_LOG(Display, TEXT("Total AbilityTask count: %d"), GlobalAbilityTaskCount)
410 Иначе
412   Вызывает ABILITY_LOG(Display, TEXT("Recording of UAbilityTask counts is disabled! Enable 'AbilitySystem.AbilityTask.Debug.RecordingEnabled' (1 for non-shipping builds, 2 for all builds) to turn on recording."))
```

<a id="sym-613158"></a>

## UAbilityTask_ApplyRootMotionConstantForce::UAbilityTask_ApplyRootMotionConstantForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionConstantForce.cpp, строка 14 · function

```
UAbilityTask_ApplyRootMotionConstantForce::UAbilityTask_ApplyRootMotionConstantForce(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–18

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в StrengthOverTime значение nullptr
```

<a id="sym-613159"></a>

## UAbilityTask_ApplyRootMotionConstantForce::ApplyRootMotionConstantForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionConstantForce.cpp, строка 20 · function

```
UAbilityTask_ApplyRootMotionConstantForce * UAbilityTask_ApplyRootMotionConstantForce::ApplyRootMotionConstantForce(UGameplayAbility * OwningAbility,FName TaskInstanceName,FVector WorldDirection,float Strength,float Duration,bool bIsAdditive,UCurveFloat * StrengthOverTime,ERootMotionFinishVelocityMode VelocityOnFinishMode,FVector SetVelocityOnFinish,float ClampVelocityOnFinish,bool bEnableGravity)
```

AST · строки 20–52

```
35 Вызывает UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Duration(Duration)
37 Объявляет — UAbilityTask_ApplyRootMotionConstantForce* MyTask = NewAbilityTask<UAbilityTask_ApplyRootMotionConstantForce>(OwningAbility, TaskInstanceName);
39 Записывает в MyTask->ForceName значение TaskInstanceName
40 Записывает в MyTask->WorldDirection значение WorldDirection.GetSafeNormal()
41 Записывает в MyTask->Strength значение Strength
42 Записывает в MyTask->Duration значение Duration
43 Записывает в MyTask->bIsAdditive значение bIsAdditive
44 Записывает в MyTask->StrengthOverTime значение StrengthOverTime
45 Записывает в MyTask->FinishVelocityMode значение VelocityOnFinishMode
46 Записывает в MyTask->FinishSetVelocity значение SetVelocityOnFinish
47 Записывает в MyTask->FinishClampVelocity значение ClampVelocityOnFinish
48 Записывает в MyTask->bEnableGravity значение bEnableGravity
49 Вызывает MyTask->SharedInitAndApply()
51 Возвращает MyTask
```

<a id="sym-613160"></a>

## UAbilityTask_ApplyRootMotionConstantForce::SharedInitAndApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionConstantForce.cpp, строка 54 · function

```
void UAbilityTask_ApplyRootMotionConstantForce::SharedInitAndApply()
```

AST · строки 54–89

```
56 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
57 Если (ASC && ASC->AbilityActorInfo->MovementComponent.IsValid())
59   Записывает в MovementComponent значение Cast<UCharacterMovementComponent>(ASC->AbilityActorInfo->MovementComponent.Get())
60   Записывает в StartTime значение GetWorld()->GetTimeSeconds()
61   Записывает в EndTime значение StartTime + Duration
63   Если (MovementComponent.IsValid())
65     Записывает в ForceName значение ForceName.IsNone() ? FName("AbilityTaskApplyRootMotionConstantForce"): ForceName
66     Объявляет — TSharedPtr<FRootMotionSource_ConstantForce> ConstantForce = MakeShared<FRootMotionSource_ConstantForce>();
67     Записывает в ConstantForce->InstanceName значение ForceName
68     Записывает в ConstantForce->AccumulateMode значение bIsAdditive ? ERootMotionAccumulateMode::Additive : ERootMotionAccumulateMode::Override
69     Записывает в ConstantForce->Priority значение 5
70     Записывает в ConstantForce->Force значение WorldDirection * Strength
71     Записывает в ConstantForce->Duration значение Duration
72     Записывает в ConstantForce->StrengthOverTime значение StrengthOverTime
73     Записывает в ConstantForce->FinishVelocityParams.Mode значение FinishVelocityMode
74     Записывает в ConstantForce->FinishVelocityParams.SetVelocity значение FinishSetVelocity
75     Записывает в ConstantForce->FinishVelocityParams.ClampVelocity значение FinishClampVelocity
76     Если (bEnableGravity)
78       Вызывает ConstantForce->Settings.SetFlag(ERootMotionSourceSettingsFlags::IgnoreZAccumulate)
80     Записывает в RootMotionSourceID значение MovementComponent->ApplyRootMotionSource(ConstantForce)
83 Иначе
85   Вызывает ABILITY_LOG(Warning, TEXT("UAbilityTask_ApplyRootMotionConstantForce called in Ability %s with null MovementComponent; Task Instance Name %s."), Ability ? *Ability->GetName() : TEXT("NULL"), *InstanceName.ToString())
```

<a id="sym-613161"></a>

## UAbilityTask_ApplyRootMotionConstantForce::TickTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionConstantForce.cpp, строка 91 · function

```
void UAbilityTask_ApplyRootMotionConstantForce::TickTask(float DeltaTime)
```

AST · строки 91–126

```
93 Если (bIsFinished)
95   Завершает вызов без значения
98 Вызывает Super::TickTask(DeltaTime)
100 Объявляет — AActor* MyActor = GetAvatarActor();
101 Если (MyActor)
103   Объявляет — const bool bTimedOut = HasTimedOut();
104   Объявляет — const bool bIsInfiniteDuration = Duration < 0.f;
106   Если (!bIsInfiniteDuration && bTimedOut)
109     Записывает в bIsFinished значение true
110     Если (!bIsSimulating)
112       Вызывает MyActor->ForceNetUpdate()
113       Если (ShouldBroadcastAbilityTaskDelegates())
115         Вызывает OnFinish.Broadcast()
117       Вызывает EndTask()
121 Иначе
123   Записывает в bIsFinished значение true
124   Вызывает EndTask()
```

<a id="sym-613162"></a>

## UAbilityTask_ApplyRootMotionConstantForce::GetLifetimeReplicatedProps

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionConstantForce.cpp, строка 128 · function

```
void UAbilityTask_ApplyRootMotionConstantForce::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 128–138

```
130 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
132 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionConstantForce, WorldDirection)
133 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionConstantForce, Strength)
134 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionConstantForce, Duration)
135 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionConstantForce, bIsAdditive)
136 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionConstantForce, StrengthOverTime)
137 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionConstantForce, bEnableGravity)
```

<a id="sym-613163"></a>

## UAbilityTask_ApplyRootMotionConstantForce::PreDestroyFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionConstantForce.cpp, строка 140 · function

```
void UAbilityTask_ApplyRootMotionConstantForce::PreDestroyFromReplication()
```

AST · строки 140–144

```
142 Записывает в bIsFinished значение true
143 Вызывает EndTask()
```

<a id="sym-613164"></a>

## UAbilityTask_ApplyRootMotionConstantForce::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionConstantForce.cpp, строка 146 · function

```
void UAbilityTask_ApplyRootMotionConstantForce::OnDestroy(bool AbilityIsEnding)
```

AST · строки 146–154

```
148 Если (MovementComponent.IsValid())
150   Вызывает MovementComponent->RemoveRootMotionSourceByID(RootMotionSourceID)
153 Вызывает Super::OnDestroy(AbilityIsEnding)
```

<a id="sym-613165"></a>

## UAbilityTask_ApplyRootMotionJumpForce::UAbilityTask_ApplyRootMotionJumpForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.cpp, строка 15 · function

```
UAbilityTask_ApplyRootMotionJumpForce::UAbilityTask_ApplyRootMotionJumpForce(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–21

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в PathOffsetCurve значение nullptr
19 Записывает в TimeMappingCurve значение nullptr
20 Записывает в bHasLanded значение false
```

<a id="sym-613166"></a>

## UAbilityTask_ApplyRootMotionJumpForce::ApplyRootMotionJumpForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.cpp, строка 23 · function

```
UAbilityTask_ApplyRootMotionJumpForce * UAbilityTask_ApplyRootMotionJumpForce::ApplyRootMotionJumpForce(UGameplayAbility * OwningAbility,FName TaskInstanceName,FRotator Rotation,float Distance,float Height,float Duration,float MinimumLandedTriggerTime,bool bFinishOnLanded,ERootMotionFinishVelocityMode VelocityOnFinishMode,FVector SetVelocityOnFinish,float ClampVelocityOnFinish,UCurveVector * PathOffsetCurve,UCurveFloat * TimeMappingCurve)
```

AST · строки 23–45

```
26 Вызывает UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Duration(Duration)
28 Объявляет — UAbilityTask_ApplyRootMotionJumpForce* MyTask = NewAbilityTask<UAbilityTask_ApplyRootMotionJumpForce>(OwningAbility, TaskInstanceName);
30 Записывает в MyTask->ForceName значение TaskInstanceName
31 Записывает в MyTask->Rotation значение Rotation
32 Записывает в MyTask->Distance значение Distance
33 Записывает в MyTask->Height значение Height
34 Записывает в MyTask->Duration значение FMath::Max(Duration, KINDA_SMALL_NUMBER)
35 Записывает в MyTask->MinimumLandedTriggerTime значение MinimumLandedTriggerTime * Duration
36 Записывает в MyTask->bFinishOnLanded значение bFinishOnLanded
37 Записывает в MyTask->FinishVelocityMode значение VelocityOnFinishMode
38 Записывает в MyTask->FinishSetVelocity значение SetVelocityOnFinish
39 Записывает в MyTask->FinishClampVelocity значение ClampVelocityOnFinish
40 Записывает в MyTask->PathOffsetCurve значение PathOffsetCurve
41 Записывает в MyTask->TimeMappingCurve значение TimeMappingCurve
42 Вызывает MyTask->SharedInitAndApply()
44 Возвращает MyTask
```

<a id="sym-613167"></a>

## UAbilityTask_ApplyRootMotionJumpForce::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.cpp, строка 47 · function

```
void UAbilityTask_ApplyRootMotionJumpForce::Activate()
```

AST · строки 47–55

```
49 Объявляет — ACharacter* Character = Cast<ACharacter>(GetAvatarActor());
50 Если (Character)
52   Вызывает Character->LandedDelegate.AddDynamic(this, &UAbilityTask_ApplyRootMotionJumpForce::OnLandedCallback)
54 Вызывает SetWaitingOnAvatar()
```

<a id="sym-613168"></a>

## UAbilityTask_ApplyRootMotionJumpForce::OnLandedCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.cpp, строка 57 · function

```
void UAbilityTask_ApplyRootMotionJumpForce::OnLandedCallback(const FHitResult & Hit)
```

AST · строки 57–75

```
59 Записывает в bHasLanded значение true
61 Объявляет — ACharacter* Character = Cast<ACharacter>(GetAvatarActor());
62 Если (Character && Character->bClientUpdating)
66 Иначе
69   Объявляет — const float CurrentTime = GetWorld()->GetTimeSeconds();
70   Если (CurrentTime >= (StartTime+MinimumLandedTriggerTime))
72     Вызывает TriggerLanded()
```

<a id="sym-613169"></a>

## UAbilityTask_ApplyRootMotionJumpForce::TriggerLanded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.cpp, строка 77 · function

```
void UAbilityTask_ApplyRootMotionJumpForce::TriggerLanded()
```

AST · строки 77–88

```
79 Если (ShouldBroadcastAbilityTaskDelegates())
81   Вызывает OnLanded.Broadcast()
84 Если (bFinishOnLanded)
86   Вызывает Finish()
```

<a id="sym-613170"></a>

## UAbilityTask_ApplyRootMotionJumpForce::SharedInitAndApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.cpp, строка 90 · function

```
void UAbilityTask_ApplyRootMotionJumpForce::SharedInitAndApply()
```

AST · строки 90–126

```
92 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
93 Если (ASC && ASC->AbilityActorInfo->MovementComponent.IsValid())
95   Записывает в MovementComponent значение Cast<UCharacterMovementComponent>(ASC->AbilityActorInfo->MovementComponent.Get())
96   Записывает в StartTime значение GetWorld()->GetTimeSeconds()
97   Записывает в EndTime значение StartTime + Duration
99   Если (MovementComponent.IsValid())
101     Записывает в ForceName значение ForceName.IsNone() ? FName("AbilityTaskApplyRootMotionJumpForce") : ForceName
102     Объявляет — TSharedPtr<FRootMotionSource_JumpForce> JumpForce = MakeShared<FRootMotionSource_JumpForce>();
103     Записывает в JumpForce->InstanceName значение ForceName
104     Записывает в JumpForce->AccumulateMode значение ERootMotionAccumulateMode::Override
105     Записывает в JumpForce->Priority значение 500
106     Записывает в JumpForce->Duration значение Duration
107     Записывает в JumpForce->Rotation значение Rotation
108     Записывает в JumpForce->Distance значение Distance
109     Записывает в JumpForce->Height значение Height
110     Записывает в JumpForce->Duration значение Duration
111     Записывает в JumpForce->bDisableTimeout значение bFinishOnLanded
112     Записывает в JumpForce->PathOffsetCurve значение PathOffsetCurve
113     Записывает в JumpForce->TimeMappingCurve значение TimeMappingCurve
114     Записывает в JumpForce->FinishVelocityParams.Mode значение FinishVelocityMode
115     Записывает в JumpForce->FinishVelocityParams.SetVelocity значение FinishSetVelocity
116     Записывает в JumpForce->FinishVelocityParams.ClampVelocity значение FinishClampVelocity
117     Записывает в RootMotionSourceID значение MovementComponent->ApplyRootMotionSource(JumpForce)
120 Иначе
122   Вызывает ABILITY_LOG(Warning, TEXT("UAbilityTask_ApplyRootMotionJumpForce called in Ability %s with null MovementComponent; Task Instance Name %s."), Ability ? *Ability->GetName() : TEXT("NULL"), *InstanceName.ToString())
```

<a id="sym-613171"></a>

## UAbilityTask_ApplyRootMotionJumpForce::Finish

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.cpp, строка 128 · function

```
void UAbilityTask_ApplyRootMotionJumpForce::Finish()
```

AST · строки 128–145

```
130 Записывает в bIsFinished значение true
132 Если (!bIsSimulating)
134   Объявляет — AActor* MyActor = GetAvatarActor();
135   Если (MyActor)
137     Вызывает MyActor->ForceNetUpdate()
138     Если (ShouldBroadcastAbilityTaskDelegates())
140       Вызывает OnFinish.Broadcast()
143   Вызывает EndTask()
```

<a id="sym-613172"></a>

## UAbilityTask_ApplyRootMotionJumpForce::TickTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.cpp, строка 147 · function

```
void UAbilityTask_ApplyRootMotionJumpForce::TickTask(float DeltaTime)
```

AST · строки 147–180

```
149 Если (bIsFinished)
151   Завершает вызов без значения
154 Объявляет — const float CurrentTime = GetWorld()->GetTimeSeconds();
156 Если (bHasLanded && CurrentTime >= (StartTime+MinimumLandedTriggerTime))
158   Вызывает TriggerLanded()
159   Завершает вызов без значения
162 Вызывает Super::TickTask(DeltaTime)
164 Объявляет — AActor* MyActor = GetAvatarActor();
165 Если (MyActor)
167   Объявляет — const bool bTimedOut = HasTimedOut();
169   Если (!bFinishOnLanded && bTimedOut)
172     Вызывает Finish()
175 Иначе
177   Записывает в bIsFinished значение true
178   Вызывает EndTask()
```

<a id="sym-613173"></a>

## UAbilityTask_ApplyRootMotionJumpForce::GetLifetimeReplicatedProps

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.cpp, строка 182 · function

```
void UAbilityTask_ApplyRootMotionJumpForce::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 182–194

```
184 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
186 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionJumpForce, Rotation)
187 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionJumpForce, Distance)
188 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionJumpForce, Height)
189 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionJumpForce, Duration)
190 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionJumpForce, MinimumLandedTriggerTime)
191 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionJumpForce, bFinishOnLanded)
192 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionJumpForce, PathOffsetCurve)
193 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionJumpForce, TimeMappingCurve)
```

<a id="sym-613174"></a>

## UAbilityTask_ApplyRootMotionJumpForce::PreDestroyFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.cpp, строка 196 · function

```
void UAbilityTask_ApplyRootMotionJumpForce::PreDestroyFromReplication()
```

AST · строки 196–200

```
198 Записывает в bIsFinished значение true
199 Вызывает EndTask()
```

<a id="sym-613175"></a>

## UAbilityTask_ApplyRootMotionJumpForce::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionJumpForce.cpp, строка 202 · function

```
void UAbilityTask_ApplyRootMotionJumpForce::OnDestroy(bool AbilityIsEnding)
```

AST · строки 202–216

```
204 Объявляет — ACharacter* Character = Cast<ACharacter>(GetAvatarActor());
205 Если (Character)
207   Вызывает Character->LandedDelegate.RemoveDynamic(this, &UAbilityTask_ApplyRootMotionJumpForce::OnLandedCallback)
210 Если (MovementComponent.IsValid())
212   Вызывает MovementComponent->RemoveRootMotionSourceByID(RootMotionSourceID)
215 Вызывает Super::OnDestroy(AbilityIsEnding)
```

<a id="sym-613176"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::UAbilityTask_ApplyRootMotionMoveToActorForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.cpp, строка 29 · function

```
UAbilityTask_ApplyRootMotionMoveToActorForce::UAbilityTask_ApplyRootMotionMoveToActorForce(const FObjectInitializer & ObjectInitializer)
```

AST · строки 29–45

```
30 Инициализирует — : Super(ObjectInitializer)
32 Записывает в bDisableDestinationReachedInterrupt значение false
33 Записывает в ReachedDestinationDistance значение 50.0f
34 Записывает в bSetNewMovementMode значение false
35 Записывает в NewMovementMode значение EMovementMode::MOVE_Walking
36 Записывает в PreviousMovementMode значение EMovementMode::MOVE_None
37 Записывает в PreviousCustomMode значение 0
38 Записывает в TargetLocationOffset значение FVector::ZeroVector
39 Записывает в OffsetAlignment значение ERootMotionMoveToActorTargetOffsetType::AlignFromTargetToSource
40 Записывает в bRestrictSpeedToExpected значение false
41 Записывает в PathOffsetCurve значение nullptr
42 Записывает в TimeMappingCurve значение nullptr
43 Записывает в TargetLerpSpeedHorizontalCurve значение nullptr
44 Записывает в TargetLerpSpeedVerticalCurve значение nullptr
```

<a id="sym-613177"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::OnTargetActorSwapped

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.cpp, строка 47 · function

```
void UAbilityTask_ApplyRootMotionMoveToActorForce::OnTargetActorSwapped(class AActor * OriginalTarget,class AActor * NewTarget)
```

AST · строки 47–57

```
49 Если (OriginalTarget && OriginalTarget == TargetActor)
51   Записывает в TargetActor значение NewTarget
54   Записывает в TargetComponent значение nullptr
55   Записывает в TargetComponentRelativeLocation значение FVector::ZeroVector
```

<a id="sym-613178"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::ApplyRootMotionMoveToActorForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.cpp, строка 59 · function

```
UAbilityTask_ApplyRootMotionMoveToActorForce * UAbilityTask_ApplyRootMotionMoveToActorForce::ApplyRootMotionMoveToActorForce(UGameplayAbility * OwningAbility,FName TaskInstanceName,AActor * TargetActor,FVector TargetLocationOffset,ERootMotionMoveToActorTargetOffsetType OffsetAlignment,float Duration,UCurveFloat * TargetLerpSpeedHorizontal,UCurveFloat * TargetLerpSpeedVertical,bool bSetNewMovementMode,EMovementMode MovementMode,bool bRestrictSpeedToExpected,UCurveVector * PathOffsetCurve,UCurveFloat * TimeMappingCurve,ERootMotionFinishVelocityMode VelocityOnFinishMode,FVector SetVelocityOnFinish,float ClampVelocityOnFinish,bool bDisableDestinationReachedInterrupt,float ReachedDestinationDistance)
```

AST · строки 59–96

```
61 Объявляет — UAbilityTask_ApplyRootMotionMoveToActorForce* MyTask = NewAbilityTask<UAbilityTask_ApplyRootMotionMoveToActorForce>(OwningAbility, TaskInstanceName);
63 Вызывает UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Duration(Duration)
65 Записывает в MyTask->ForceName значение TaskInstanceName
66 Записывает в MyTask->TargetActor значение TargetActor
67 Записывает в MyTask->TargetComponent значение nullptr
68 Записывает в MyTask->TargetComponentRelativeLocation значение FVector::ZeroVector
69 Записывает в MyTask->TargetLocationOffset значение TargetLocationOffset
70 Записывает в MyTask->OffsetAlignment значение OffsetAlignment
71 Записывает в MyTask->Duration значение FMath::Max(Duration, KINDA_SMALL_NUMBER)
72 Записывает в MyTask->bDisableDestinationReachedInterrupt значение bDisableDestinationReachedInterrupt
73 Записывает в MyTask->ReachedDestinationDistance значение ReachedDestinationDistance
74 Записывает в MyTask->TargetLerpSpeedHorizontalCurve значение TargetLerpSpeedHorizontal
75 Записывает в MyTask->TargetLerpSpeedVerticalCurve значение TargetLerpSpeedVertical
76 Записывает в MyTask->bSetNewMovementMode значение bSetNewMovementMode
77 Записывает в MyTask->NewMovementMode значение MovementMode
78 Записывает в MyTask->bRestrictSpeedToExpected значение bRestrictSpeedToExpected
79 Записывает в MyTask->PathOffsetCurve значение PathOffsetCurve
80 Записывает в MyTask->TimeMappingCurve значение TimeMappingCurve
81 Записывает в MyTask->FinishVelocityMode значение VelocityOnFinishMode
82 Записывает в MyTask->FinishSetVelocity значение SetVelocityOnFinish
83 Записывает в MyTask->FinishClampVelocity значение ClampVelocityOnFinish
84 Если (MyTask->GetAvatarActor() != nullptr)
86   Записывает в MyTask->StartLocation значение MyTask->GetAvatarActor()->GetActorLocation()
88 Иначе
90   Вызывает checkf(false, TEXT("UAbilityTask_ApplyRootMotionMoveToActorForce called without valid avatar actor to get start location from."))
91   Записывает в MyTask->StartLocation значение TargetActor ? TargetActor->GetActorLocation() : FVector(0.f)
93 Вызывает MyTask->SharedInitAndApply()
95 Возвращает MyTask
```

<a id="sym-613179"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::ApplyRootMotionMoveToComponentForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.cpp, строка 98 · function

```
UAbilityTask_ApplyRootMotionMoveToActorForce * UAbilityTask_ApplyRootMotionMoveToActorForce::ApplyRootMotionMoveToComponentForce(UGameplayAbility * OwningAbility,FName TaskInstanceName,USceneComponent * TargetComponent,FVector TargetComponentRelativeLocation,FVector TargetLocationOffset,ERootMotionMoveToActorTargetOffsetType OffsetAlignment,float Duration,UCurveFloat * TargetLerpSpeedHorizontal,UCurveFloat * TargetLerpSpeedVertical,bool bSetNewMovementMode,EMovementMode MovementMode,bool bRestrictSpeedToExpected,UCurveVector * PathOffsetCurve,UCurveFloat * TimeMappingCurve,ERootMotionFinishVelocityMode VelocityOnFinishMode,FVector SetVelocityOnFinish,float ClampVelocityOnFinish,bool bDisableDestinationReachedInterrupt,float ReachedDestinationDistance)
```

AST · строки 98–135

```
100 Объявляет — UAbilityTask_ApplyRootMotionMoveToActorForce* MyTask = NewAbilityTask<UAbilityTask_ApplyRootMotionMoveToActorForce>(OwningAbility, TaskInstanceName);
102 Вызывает UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Duration(Duration)
104 Записывает в MyTask->ForceName значение TaskInstanceName
105 Записывает в MyTask->TargetComponent значение TargetComponent
106 Записывает в MyTask->TargetActor значение TargetComponent ? TargetComponent->GetOwner() : nullptr
107 Записывает в MyTask->TargetComponentRelativeLocation значение TargetComponentRelativeLocation
108 Записывает в MyTask->TargetLocationOffset значение TargetLocationOffset
109 Записывает в MyTask->OffsetAlignment значение OffsetAlignment
110 Записывает в MyTask->Duration значение FMath::Max(Duration, KINDA_SMALL_NUMBER)
111 Записывает в MyTask->bDisableDestinationReachedInterrupt значение bDisableDestinationReachedInterrupt
112 Записывает в MyTask->ReachedDestinationDistance значение ReachedDestinationDistance
113 Записывает в MyTask->TargetLerpSpeedHorizontalCurve значение TargetLerpSpeedHorizontal
114 Записывает в MyTask->TargetLerpSpeedVerticalCurve значение TargetLerpSpeedVertical
115 Записывает в MyTask->bSetNewMovementMode значение bSetNewMovementMode
116 Записывает в MyTask->NewMovementMode значение MovementMode
117 Записывает в MyTask->bRestrictSpeedToExpected значение bRestrictSpeedToExpected
118 Записывает в MyTask->PathOffsetCurve значение PathOffsetCurve
119 Записывает в MyTask->TimeMappingCurve значение TimeMappingCurve
120 Записывает в MyTask->FinishVelocityMode значение VelocityOnFinishMode
121 Записывает в MyTask->FinishSetVelocity значение SetVelocityOnFinish
122 Записывает в MyTask->FinishClampVelocity значение ClampVelocityOnFinish
123 Если (MyTask->GetAvatarActor() != nullptr)
125   Записывает в MyTask->StartLocation значение MyTask->GetAvatarActor()->GetActorLocation()
127 Иначе
129   Вызывает checkf(false, TEXT("UAbilityTask_ApplyRootMotionMoveToActorForce called without valid avatar actor to get start location from."))
130   Записывает в MyTask->StartLocation значение TargetComponent ? TargetComponent->GetComponentTransform().TransformPosition(TargetComponentRelativeLocation) : FVector(0.f)
132 Вызывает MyTask->SharedInitAndApply()
134 Возвращает MyTask
```

<a id="sym-613180"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::OnRep_TargetLocation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.cpp, строка 137 · function

```
void UAbilityTask_ApplyRootMotionMoveToActorForce::OnRep_TargetLocation()
```

AST · строки 137–151

```
139 Если (bIsSimulating)
141   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
143     Если (DebugMoveToActorForce > 0)
145       Вызывает DrawDebugSphere(GetWorld(), TargetLocation, 50.f, 10, FColor::Green, false, 15.f)
149   Вызывает SetRootMotionTargetLocation(TargetLocation)
```

<a id="sym-613181"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::SharedInitAndApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.cpp, строка 153 · function

```
void UAbilityTask_ApplyRootMotionMoveToActorForce::SharedInitAndApply()
```

AST · строки 153–202

```
155 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
156 Если (ASC && ASC->AbilityActorInfo->MovementComponent.IsValid())
158   Записывает в MovementComponent значение Cast<UCharacterMovementComponent>(ASC->AbilityActorInfo->MovementComponent.Get())
159   Записывает в StartTime значение GetWorld()->GetTimeSeconds()
160   Записывает в EndTime значение StartTime + Duration
162   Если (MovementComponent.IsValid())
164     Если (bSetNewMovementMode)
166       Записывает в PreviousMovementMode значение MovementComponent->MovementMode
167       Записывает в PreviousCustomMode значение MovementComponent->CustomMovementMode
168       Вызывает MovementComponent->SetMovementMode(NewMovementMode)
172     Если (TargetActor)
174       Записывает в TargetLocation значение CalculateTargetOffset()
177     Записывает в ForceName значение ForceName.IsNone() ? FName("AbilityTaskApplyRootMotionMoveToActorForce") : ForceName
178     Объявляет — TSharedPtr<FRootMotionSource_MoveToDynamicForce> MoveToActorForce = MakeShared<FRootMotionSource_MoveToDynamicForce>();
179     Записывает в MoveToActorForce->InstanceName значение ForceName
180     Записывает в MoveToActorForce->AccumulateMode значение ERootMotionAccumulateMode::Override
181     Вызывает MoveToActorForce->Settings.SetFlag(ERootMotionSourceSettingsFlags::UseSensitiveLiftoffCheck)
182     Записывает в MoveToActorForce->Priority значение 900
183     Записывает в MoveToActorForce->InitialTargetLocation значение TargetLocation
184     Записывает в MoveToActorForce->TargetLocation значение TargetLocation
185     Записывает в MoveToActorForce->StartLocation значение StartLocation
186     Записывает в MoveToActorForce->Duration значение FMath::Max(Duration, KINDA_SMALL_NUMBER)
187     Записывает в MoveToActorForce->bRestrictSpeedToExpected значение bRestrictSpeedToExpected
188     Записывает в MoveToActorForce->PathOffsetCurve значение PathOffsetCurve
189     Записывает в MoveToActorForce->TimeMappingCurve значение TimeMappingCurve
190     Записывает в MoveToActorForce->FinishVelocityParams.Mode значение FinishVelocityMode
191     Записывает в MoveToActorForce->FinishVelocityParams.SetVelocity значение FinishSetVelocity
192     Записывает в MoveToActorForce->FinishVelocityParams.ClampVelocity значение FinishClampVelocity
193     Записывает в RootMotionSourceID значение MovementComponent->ApplyRootMotionSource(MoveToActorForce)
196 Иначе
198   Вызывает ABILITY_LOG(Warning, TEXT("UAbilityTask_ApplyRootMotionMoveToActorForce called in Ability %s with null MovementComponent; Task Instance Name %s."), Ability ? *Ability->GetName() : TEXT("NULL"), *InstanceName.ToString())
```

<a id="sym-613182"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::CalculateTargetOffset

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.cpp, строка 204 · function

```
FVector UAbilityTask_ApplyRootMotionMoveToActorForce::CalculateTargetOffset() const
```

AST · строки 204–233

```
206 Вызывает check(TargetActor != nullptr)
208 Объявляет — const FVector TargetActorLocation = TargetComponent ? TargetComponent->GetComponentTransform().TransformPosition(TargetComponentRelativeLocation) : TargetActor->GetActorLocation();
211 Объявляет — FVector CalculatedTargetLocation = TargetActorLocation;
213 Если (OffsetAlignment == ERootMotionMoveToActorTargetOffsetType::AlignFromTargetToSource)
215   Если (MovementComponent.IsValid())
217     Объявляет — FVector ToSource = MovementComponent->GetActorLocation() - TargetActorLocation;
218     Записывает в ToSource.Z значение 0.f
219     Обновляет CalculatedTargetLocation операцией += с ToSource.ToOrientationQuat().RotateVector(TargetLocationOffset)
223 Иначе
223   Если (OffsetAlignment == ERootMotionMoveToActorTargetOffsetType::AlignToTargetForward)
225     Обновляет CalculatedTargetLocation операцией += с TargetActor->GetActorQuat().RotateVector(TargetLocationOffset)
227   Иначе
227     Если (OffsetAlignment == ERootMotionMoveToActorTargetOffsetType::AlignToWorldSpace)
229       Обновляет CalculatedTargetLocation операцией += с TargetLocationOffset
232 Возвращает CalculatedTargetLocation
```

<a id="sym-613183"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::UpdateTargetLocation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.cpp, строка 235 · function

```
bool UAbilityTask_ApplyRootMotionMoveToActorForce::UpdateTargetLocation(float DeltaTime)
```

AST · строки 235–284

```
237 Если (TargetActor && GetWorld())
239   Объявляет — const FVector PreviousTargetLocation = TargetLocation;
240   Объявляет — FVector ExactTargetLocation = CalculateTargetOffset();
242   Объявляет — const float CurrentTime = GetWorld()->GetTimeSeconds();
243   Объявляет — const float CompletionPercent = (CurrentTime - StartTime) / Duration;
245   Объявляет — const float TargetLerpSpeedHorizontal = TargetLerpSpeedHorizontalCurve ? TargetLerpSpeedHorizontalCurve->GetFloatValue(CompletionPercent) : 1000.f;
246   Объявляет — const float TargetLerpSpeedVertical = TargetLerpSpeedVerticalCurve ? TargetLerpSpeedVerticalCurve->GetFloatValue(CompletionPercent) : 500.f;
248   Объявляет — const float MaxHorizontalChange = FMath::Max(0.f, TargetLerpSpeedHorizontal * DeltaTime);
249   Объявляет — const float MaxVerticalChange = FMath::Max(0.f, TargetLerpSpeedVertical * DeltaTime);
251   Объявляет — FVector ToExactLocation = ExactTargetLocation - PreviousTargetLocation;
252   Объявляет — FVector TargetLocationDelta = ToExactLocation;
255   Если (FMath::Abs(ToExactLocation.Z) > MaxVerticalChange)
257     Если (ToExactLocation.Z >= 0.f)
259       Записывает в TargetLocationDelta.Z значение MaxVerticalChange
261     Иначе
263       Записывает в TargetLocationDelta.Z значение -MaxVerticalChange
268   Если (FMath::Abs(ToExactLocation.SizeSquared2D()) > MaxHorizontalChange*MaxHorizontalChange)
270     Объявляет — FVector ToExactLocationHorizontal(ToExactLocation.X, ToExactLocation.Y, 0.f);
271     Вызывает ToExactLocationHorizontal.Normalize()
272     Обновляет ToExactLocationHorizontal операцией *= с MaxHorizontalChange
274     Записывает в TargetLocationDelta.X значение ToExactLocationHorizontal.X
275     Записывает в TargetLocationDelta.Y значение ToExactLocationHorizontal.Y
278   Обновляет TargetLocation операцией += с TargetLocationDelta
280   Возвращает true
283 Возвращает false
```

<a id="sym-613184"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::SetRootMotionTargetLocation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.cpp, строка 286 · function

```
void UAbilityTask_ApplyRootMotionMoveToActorForce::SetRootMotionTargetLocation(FVector NewTargetLocation)
```

AST · строки 286–303

```
288 Если (MovementComponent.IsValid())
290   Объявляет — TSharedPtr<FRootMotionSource> RMS = MovementComponent->GetRootMotionSourceByID(RootMotionSourceID);
291   Если (RMS.IsValid())
293     Если (RMS->GetScriptStruct() == FRootMotionSource_MoveToDynamicForce::StaticStruct())
295       Объявляет — FRootMotionSource_MoveToDynamicForce* MoveToActorForce = static_cast<FRootMotionSource_MoveToDynamicForce*>(RMS.Get());
296       Если (MoveToActorForce)
298         Вызывает MoveToActorForce->SetTargetLocation(TargetLocation)
```

<a id="sym-613185"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::TickTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.cpp, строка 305 · function

```
void UAbilityTask_ApplyRootMotionMoveToActorForce::TickTask(float DeltaTime)
```

AST · строки 305–363

```
307 Если (bIsFinished)
309   Завершает вызов без значения
312 Вызывает Super::TickTask(DeltaTime)
314 Объявляет — AActor* MyActor = GetAvatarActor();
315 Если (MyActor)
317   Объявляет — const bool bTimedOut = HasTimedOut();
321   Объявляет — const FVector PreviousTargetLocation = TargetLocation;
322   Если (UpdateTargetLocation(DeltaTime))
324     Вызывает SetRootMotionTargetLocation(TargetLocation)
326   Иначе
332   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
334     Если (DebugMoveToActorForce > 0)
336       Вызывает DrawDebugSphere(GetWorld(), TargetLocation, 50.f, 10, FColor::Green, false, 15.f)
340   Объявляет — const float ReachedDestinationDistanceSqr = ReachedDestinationDistance * ReachedDestinationDistance;
341   Объявляет — const bool bReachedDestination = FVector::DistSquared(TargetLocation, MyActor->GetActorLocation()) < ReachedDestinationDistanceSqr;
343   Если (bTimedOut || (bReachedDestination && !bDisableDestinationReachedInterrupt))
346     Записывает в bIsFinished значение true
347     Если (!bIsSimulating)
349       Вызывает MyActor->ForceNetUpdate()
350       Если (ShouldBroadcastAbilityTaskDelegates())
352         Вызывает OnFinished.Broadcast(bReachedDestination, bTimedOut, TargetLocation)
354       Вызывает EndTask()
358 Иначе
360   Записывает в bIsFinished значение true
361   Вызывает EndTask()
```

<a id="sym-613186"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::GetLifetimeReplicatedProps

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.cpp, строка 365 · function

```
void UAbilityTask_ApplyRootMotionMoveToActorForce::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 365–384

```
367 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
369 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToActorForce, StartLocation)
370 Вызывает DOREPLIFETIME_CONDITION(UAbilityTask_ApplyRootMotionMoveToActorForce, TargetLocation, COND_SimulatedOnly)
371 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToActorForce, TargetActor)
372 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToActorForce, TargetLocationOffset)
373 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToActorForce, OffsetAlignment)
374 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToActorForce, Duration)
375 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToActorForce, bDisableDestinationReachedInterrupt)
376 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToActorForce, ReachedDestinationDistance)
377 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToActorForce, TargetLerpSpeedHorizontalCurve)
378 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToActorForce, TargetLerpSpeedVerticalCurve)
379 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToActorForce, bSetNewMovementMode)
380 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToActorForce, NewMovementMode)
381 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToActorForce, bRestrictSpeedToExpected)
382 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToActorForce, PathOffsetCurve)
383 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToActorForce, TimeMappingCurve)
```

<a id="sym-613187"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::PreDestroyFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.cpp, строка 386 · function

```
void UAbilityTask_ApplyRootMotionMoveToActorForce::PreDestroyFromReplication()
```

AST · строки 386–390

```
388 Записывает в bIsFinished значение true
389 Вызывает EndTask()
```

<a id="sym-613188"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.cpp, строка 392 · function

```
void UAbilityTask_ApplyRootMotionMoveToActorForce::OnDestroy(bool AbilityIsEnding)
```

AST · строки 392–410

```
394 Если (TargetActorSwapHandle.IsValid())
396   Вызывает UAbilityTask_ApplyRootMotion_Base::OnTargetActorSwapped.Remove( TargetActorSwapHandle )
399 Если (MovementComponent.IsValid())
401   Вызывает MovementComponent->RemoveRootMotionSourceByID(RootMotionSourceID)
403   Если (bSetNewMovementMode)
405     Вызывает MovementComponent->SetMovementMode(PreviousMovementMode, PreviousCustomMode)
409 Вызывает Super::OnDestroy(AbilityIsEnding)
```

<a id="sym-613189"></a>

## UAbilityTask_ApplyRootMotionMoveToActorForce::ApplyRootMotionMoveToTargetDataActorForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToActorForce.cpp, строка 412 · function

```
UAbilityTask_ApplyRootMotionMoveToActorForce * UAbilityTask_ApplyRootMotionMoveToActorForce::ApplyRootMotionMoveToTargetDataActorForce(UGameplayAbility * OwningAbility,FName TaskInstanceName,FGameplayAbilityTargetDataHandle TargetDataHandle,int32 TargetDataIndex,int32 TargetActorIndex,FVector TargetLocationOffset,ERootMotionMoveToActorTargetOffsetType OffsetAlignment,float Duration,UCurveFloat * TargetLerpSpeedHorizontal,UCurveFloat * TargetLerpSpeedVertical,bool bSetNewMovementMode,EMovementMode MovementMode,bool bRestrictSpeedToExpected,UCurveVector * PathOffsetCurve,UCurveFloat * TimeMappingCurve,ERootMotionFinishVelocityMode VelocityOnFinishMode,FVector SetVelocityOnFinish,float ClampVelocityOnFinish,bool bDisableDestinationReachedInterrupt,float ReachedDestinationDistance)
```

AST · строки 412–440

```
414 Если (TargetDataIndex >= 0 && TargetDataIndex < TargetDataHandle.Num())
416   Объявляет — FGameplayAbilityTargetData* TargetData = TargetDataHandle.Get(TargetDataIndex);
418   Если (TargetData)
420     Объявляет — TArray<TWeakObjectPtr<AActor> > Actors = TargetData->GetActors();
422     Если (TargetActorIndex >= 0 && TargetActorIndex < Actors.Num())
424       Если (Actors[TargetActorIndex].IsValid())
426         Объявляет — AActor* TargetActor = Actors[TargetActorIndex].Get();
427         Объявляет — UAbilityTask_ApplyRootMotionMoveToActorForce* retVal = ApplyRootMotionMoveToActorForce(OwningAbility, TaskInstanceName, TargetActor, TargetLocationOffset, OffsetAlignment, Duration, TargetLerpSpeedHorizontal, TargetLerpSpeedVertical, bSetNewMovementMode, MovementMode, bRestrictSpeedToExpected, PathOffsetCurve, TimeMappingCurve, VelocityOnFinishMode, SetVelocityOnFinish, ClampVelocityOnFinish, bDisableDestinationReachedInterrupt, ReachedDestinationDistance);
429         Если (TargetData->ShouldCheckForTargetActorSwap())
431           Записывает в retVal->TargetActorSwapHandle значение UAbilityTask_ApplyRootMotion_Base::OnTargetActorSwapped.AddUObject( retVal, &ThisClass::OnTargetActorSwapped )
433         Возвращает retVal
439 Возвращает nullptr
```

<a id="sym-613190"></a>

## UAbilityTask_ApplyRootMotionMoveToForce::ApplyRootMotionMoveToForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToForce.cpp, строка 15 · function

```
UAbilityTask_ApplyRootMotionMoveToForce * UAbilityTask_ApplyRootMotionMoveToForce::ApplyRootMotionMoveToForce(UGameplayAbility * OwningAbility,FName TaskInstanceName,FVector TargetLocation,float Duration,bool bSetNewMovementMode,EMovementMode MovementMode,bool bRestrictSpeedToExpected,UCurveVector * PathOffsetCurve,ERootMotionFinishVelocityMode VelocityOnFinishMode,FVector SetVelocityOnFinish,float ClampVelocityOnFinish)
```

AST · строки 15–43

```
17 Вызывает UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Duration(Duration)
19 Объявляет — UAbilityTask_ApplyRootMotionMoveToForce* MyTask = NewAbilityTask<UAbilityTask_ApplyRootMotionMoveToForce>(OwningAbility, TaskInstanceName);
21 Записывает в MyTask->ForceName значение TaskInstanceName
22 Записывает в MyTask->TargetLocation значение TargetLocation
23 Записывает в MyTask->Duration значение FMath::Max(Duration, KINDA_SMALL_NUMBER)
24 Записывает в MyTask->bSetNewMovementMode значение bSetNewMovementMode
25 Записывает в MyTask->NewMovementMode значение MovementMode
26 Записывает в MyTask->bRestrictSpeedToExpected значение bRestrictSpeedToExpected
27 Записывает в MyTask->PathOffsetCurve значение PathOffsetCurve
28 Записывает в MyTask->FinishVelocityMode значение VelocityOnFinishMode
29 Записывает в MyTask->FinishSetVelocity значение SetVelocityOnFinish
30 Записывает в MyTask->FinishClampVelocity значение ClampVelocityOnFinish
31 Если (MyTask->GetAvatarActor() != nullptr)
33   Записывает в MyTask->StartLocation значение MyTask->GetAvatarActor()->GetActorLocation()
35 Иначе
37   Вызывает checkf(false, TEXT("UAbilityTask_ApplyRootMotionMoveToForce called without valid avatar actor to get start location from."))
38   Записывает в MyTask->StartLocation значение TargetLocation
40 Вызывает MyTask->SharedInitAndApply()
42 Возвращает MyTask
```

<a id="sym-613191"></a>

## UAbilityTask_ApplyRootMotionMoveToForce::SharedInitAndApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToForce.cpp, строка 45 · function

```
void UAbilityTask_ApplyRootMotionMoveToForce::SharedInitAndApply()
```

AST · строки 45–86

```
47 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
48 Если (ASC && ASC->AbilityActorInfo->MovementComponent.IsValid())
50   Записывает в MovementComponent значение Cast<UCharacterMovementComponent>(ASC->AbilityActorInfo->MovementComponent.Get())
51   Записывает в StartTime значение GetWorld()->GetTimeSeconds()
52   Записывает в EndTime значение StartTime + Duration
54   Если (MovementComponent.IsValid())
56     Если (bSetNewMovementMode)
58       Записывает в PreviousMovementMode значение MovementComponent->MovementMode
59       Записывает в PreviousCustomMovementMode значение MovementComponent->CustomMovementMode
60       Вызывает MovementComponent->SetMovementMode(NewMovementMode)
63     Записывает в ForceName значение ForceName.IsNone() ? FName("AbilityTaskApplyRootMotionMoveToForce") : ForceName
64     Объявляет — TSharedPtr<FRootMotionSource_MoveToForce> MoveToForce = MakeShared<FRootMotionSource_MoveToForce>();
65     Записывает в MoveToForce->InstanceName значение ForceName
66     Записывает в MoveToForce->AccumulateMode значение ERootMotionAccumulateMode::Override
67     Вызывает MoveToForce->Settings.SetFlag(ERootMotionSourceSettingsFlags::UseSensitiveLiftoffCheck)
68     Записывает в MoveToForce->Priority значение 1000
69     Записывает в MoveToForce->TargetLocation значение TargetLocation
70     Записывает в MoveToForce->StartLocation значение StartLocation
71     Записывает в MoveToForce->Duration значение Duration
72     Записывает в MoveToForce->bRestrictSpeedToExpected значение bRestrictSpeedToExpected
73     Записывает в MoveToForce->PathOffsetCurve значение PathOffsetCurve
74     Записывает в MoveToForce->FinishVelocityParams.Mode значение FinishVelocityMode
75     Записывает в MoveToForce->FinishVelocityParams.SetVelocity значение FinishSetVelocity
76     Записывает в MoveToForce->FinishVelocityParams.ClampVelocity значение FinishClampVelocity
77     Записывает в RootMotionSourceID значение MovementComponent->ApplyRootMotionSource(MoveToForce)
80 Иначе
82   Вызывает ABILITY_LOG(Warning, TEXT("UAbilityTask_ApplyRootMotionMoveToForce called in Ability %s with null MovementComponent; Task Instance Name %s."), Ability ? *Ability->GetName() : TEXT("NULL"), *InstanceName.ToString())
```

<a id="sym-613192"></a>

## UAbilityTask_ApplyRootMotionMoveToForce::TickTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToForce.cpp, строка 88 · function

```
void UAbilityTask_ApplyRootMotionMoveToForce::TickTask(float DeltaTime)
```

AST · строки 88–134

```
90 Если (bIsFinished)
92   Завершает вызов без значения
95 Вызывает Super::TickTask(DeltaTime)
97 Объявляет — AActor* MyActor = GetAvatarActor();
98 Если (MyActor)
100   Объявляет — const bool bTimedOut = HasTimedOut();
101   Объявляет — const float ReachedDestinationDistanceSqr = 50.f * 50.f;
102   Объявляет — const bool bReachedDestination = FVector::DistSquared(TargetLocation, MyActor->GetActorLocation()) < ReachedDestinationDistanceSqr;
104   Если (bTimedOut)
107     Записывает в bIsFinished значение true
108     Если (!bIsSimulating)
110       Вызывает MyActor->ForceNetUpdate()
111       Если (bReachedDestination)
113         Если (ShouldBroadcastAbilityTaskDelegates())
115           Вызывает OnTimedOutAndDestinationReached.Broadcast()
118       Иначе
120         Если (ShouldBroadcastAbilityTaskDelegates())
122           Вызывает OnTimedOut.Broadcast()
125       Вызывает EndTask()
129 Иначе
131   Записывает в bIsFinished значение true
132   Вызывает EndTask()
```

<a id="sym-613193"></a>

## UAbilityTask_ApplyRootMotionMoveToForce::GetLifetimeReplicatedProps

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToForce.cpp, строка 136 · function

```
void UAbilityTask_ApplyRootMotionMoveToForce::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 136–147

```
138 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
140 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToForce, StartLocation)
141 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToForce, TargetLocation)
142 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToForce, Duration)
143 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToForce, bSetNewMovementMode)
144 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToForce, NewMovementMode)
145 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToForce, bRestrictSpeedToExpected)
146 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionMoveToForce, PathOffsetCurve)
```

<a id="sym-613194"></a>

## UAbilityTask_ApplyRootMotionMoveToForce::PreDestroyFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToForce.cpp, строка 149 · function

```
void UAbilityTask_ApplyRootMotionMoveToForce::PreDestroyFromReplication()
```

AST · строки 149–153

```
151 Записывает в bIsFinished значение true
152 Вызывает EndTask()
```

<a id="sym-613195"></a>

## UAbilityTask_ApplyRootMotionMoveToForce::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionMoveToForce.cpp, строка 155 · function

```
void UAbilityTask_ApplyRootMotionMoveToForce::OnDestroy(bool AbilityIsEnding)
```

AST · строки 155–168

```
157 Если (MovementComponent.IsValid())
159   Вызывает MovementComponent->RemoveRootMotionSourceByID(RootMotionSourceID)
161   Если (bSetNewMovementMode)
163     Вызывает MovementComponent->SetMovementMode(PreviousMovementMode, PreviousCustomMovementMode)
167 Вызывает Super::OnDestroy(AbilityIsEnding)
```

<a id="sym-613196"></a>

## UAbilityTask_ApplyRootMotionRadialForce::UAbilityTask_ApplyRootMotionRadialForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionRadialForce.cpp, строка 14 · function

```
UAbilityTask_ApplyRootMotionRadialForce::UAbilityTask_ApplyRootMotionRadialForce(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–20

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в StrengthDistanceFalloff значение nullptr
18 Записывает в StrengthOverTime значение nullptr
19 Записывает в bUseFixedWorldDirection значение false
```

<a id="sym-613197"></a>

## UAbilityTask_ApplyRootMotionRadialForce::ApplyRootMotionRadialForce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionRadialForce.cpp, строка 22 · function

```
UAbilityTask_ApplyRootMotionRadialForce * UAbilityTask_ApplyRootMotionRadialForce::ApplyRootMotionRadialForce(UGameplayAbility * OwningAbility,FName TaskInstanceName,FVector Location,AActor * LocationActor,float Strength,float Duration,float Radius,bool bIsPush,bool bIsAdditive,bool bNoZForce,UCurveFloat * StrengthDistanceFalloff,UCurveFloat * StrengthOverTime,bool bUseFixedWorldDirection,FRotator FixedWorldDirection,ERootMotionFinishVelocityMode VelocityOnFinishMode,FVector SetVelocityOnFinish,float ClampVelocityOnFinish)
```

AST · строки 22–47

```
24 Вызывает UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Duration(Duration)
26 Объявляет — UAbilityTask_ApplyRootMotionRadialForce* MyTask = NewAbilityTask<UAbilityTask_ApplyRootMotionRadialForce>(OwningAbility, TaskInstanceName);
28 Записывает в MyTask->ForceName значение TaskInstanceName
29 Записывает в MyTask->Location значение Location
30 Записывает в MyTask->LocationActor значение LocationActor
31 Записывает в MyTask->Strength значение Strength
32 Записывает в MyTask->Radius значение FMath::Max(Radius, SMALL_NUMBER)
33 Записывает в MyTask->Duration значение Duration
34 Записывает в MyTask->bIsPush значение bIsPush
35 Записывает в MyTask->bIsAdditive значение bIsAdditive
36 Записывает в MyTask->bNoZForce значение bNoZForce
37 Записывает в MyTask->StrengthDistanceFalloff значение StrengthDistanceFalloff
38 Записывает в MyTask->StrengthOverTime значение StrengthOverTime
39 Записывает в MyTask->bUseFixedWorldDirection значение bUseFixedWorldDirection
40 Записывает в MyTask->FixedWorldDirection значение FixedWorldDirection
41 Записывает в MyTask->FinishVelocityMode значение VelocityOnFinishMode
42 Записывает в MyTask->FinishSetVelocity значение SetVelocityOnFinish
43 Записывает в MyTask->FinishClampVelocity значение ClampVelocityOnFinish
44 Вызывает MyTask->SharedInitAndApply()
46 Возвращает MyTask
```

<a id="sym-613198"></a>

## UAbilityTask_ApplyRootMotionRadialForce::SharedInitAndApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionRadialForce.cpp, строка 49 · function

```
void UAbilityTask_ApplyRootMotionRadialForce::SharedInitAndApply()
```

AST · строки 49–88

```
51 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
52 Если (ASC && ASC->AbilityActorInfo->MovementComponent.IsValid())
54   Записывает в MovementComponent значение Cast<UCharacterMovementComponent>(ASC->AbilityActorInfo->MovementComponent.Get())
55   Записывает в StartTime значение GetWorld()->GetTimeSeconds()
56   Записывает в EndTime значение StartTime + Duration
58   Если (MovementComponent.IsValid())
60     Записывает в ForceName значение ForceName.IsNone() ? FName("AbilityTaskApplyRootMotionRadialForce") : ForceName
61     Объявляет — TSharedPtr<FRootMotionSource_RadialForce> RadialForce = MakeShared<FRootMotionSource_RadialForce>();
62     Записывает в RadialForce->InstanceName значение ForceName
63     Записывает в RadialForce->AccumulateMode значение bIsAdditive ? ERootMotionAccumulateMode::Additive : ERootMotionAccumulateMode::Override
64     Записывает в RadialForce->Priority значение 5
65     Записывает в RadialForce->Location значение Location
66     Записывает в RadialForce->LocationActor значение LocationActor
67     Записывает в RadialForce->Duration значение Duration
68     Записывает в RadialForce->Radius значение Radius
69     Записывает в RadialForce->Strength значение Strength
70     Записывает в RadialForce->bIsPush значение bIsPush
71     Записывает в RadialForce->bNoZForce значение bNoZForce
72     Записывает в RadialForce->StrengthDistanceFalloff значение StrengthDistanceFalloff
73     Записывает в RadialForce->StrengthOverTime значение StrengthOverTime
74     Записывает в RadialForce->bUseFixedWorldDirection значение bUseFixedWorldDirection
75     Записывает в RadialForce->FixedWorldDirection значение FixedWorldDirection
76     Записывает в RadialForce->FinishVelocityParams.Mode значение FinishVelocityMode
77     Записывает в RadialForce->FinishVelocityParams.SetVelocity значение FinishSetVelocity
78     Записывает в RadialForce->FinishVelocityParams.ClampVelocity значение FinishClampVelocity
79     Записывает в RootMotionSourceID значение MovementComponent->ApplyRootMotionSource(RadialForce)
82 Иначе
84   Вызывает ABILITY_LOG(Warning, TEXT("UAbilityTask_ApplyRootMotionRadialForce called in Ability %s with null MovementComponent; Task Instance Name %s."), Ability ? *Ability->GetName() : TEXT("NULL"), *InstanceName.ToString())
```

<a id="sym-613199"></a>

## UAbilityTask_ApplyRootMotionRadialForce::TickTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionRadialForce.cpp, строка 90 · function

```
void UAbilityTask_ApplyRootMotionRadialForce::TickTask(float DeltaTime)
```

AST · строки 90–125

```
92 Если (bIsFinished)
94   Завершает вызов без значения
97 Вызывает Super::TickTask(DeltaTime)
99 Объявляет — AActor* MyActor = GetAvatarActor();
100 Если (MyActor)
102   Объявляет — const bool bTimedOut = HasTimedOut();
103   Объявляет — const bool bIsInfiniteDuration = Duration < 0.f;
105   Если (!bIsInfiniteDuration && bTimedOut)
108     Записывает в bIsFinished значение true
109     Если (!bIsSimulating)
111       Вызывает MyActor->ForceNetUpdate()
112       Если (ShouldBroadcastAbilityTaskDelegates())
114         Вызывает OnFinish.Broadcast()
116       Вызывает EndTask()
120 Иначе
122   Записывает в bIsFinished значение true
123   Вызывает EndTask()
```

<a id="sym-613200"></a>

## UAbilityTask_ApplyRootMotionRadialForce::GetLifetimeReplicatedProps

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionRadialForce.cpp, строка 127 · function

```
void UAbilityTask_ApplyRootMotionRadialForce::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 127–143

```
129 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
131 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionRadialForce, Location)
132 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionRadialForce, LocationActor)
133 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionRadialForce, Radius)
134 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionRadialForce, Strength)
135 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionRadialForce, Duration)
136 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionRadialForce, bIsPush)
137 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionRadialForce, bIsAdditive)
138 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionRadialForce, bNoZForce)
139 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionRadialForce, StrengthDistanceFalloff)
140 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionRadialForce, StrengthOverTime)
141 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionRadialForce, bUseFixedWorldDirection)
142 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotionRadialForce, FixedWorldDirection)
```

<a id="sym-613201"></a>

## UAbilityTask_ApplyRootMotionRadialForce::PreDestroyFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionRadialForce.cpp, строка 145 · function

```
void UAbilityTask_ApplyRootMotionRadialForce::PreDestroyFromReplication()
```

AST · строки 145–149

```
147 Записывает в bIsFinished значение true
148 Вызывает EndTask()
```

<a id="sym-613202"></a>

## UAbilityTask_ApplyRootMotionRadialForce::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotionRadialForce.cpp, строка 151 · function

```
void UAbilityTask_ApplyRootMotionRadialForce::OnDestroy(bool AbilityIsEnding)
```

AST · строки 151–159

```
153 Если (MovementComponent.IsValid())
155   Вызывает MovementComponent->RemoveRootMotionSourceByID(RootMotionSourceID)
158 Вызывает Super::OnDestroy(AbilityIsEnding)
```

<a id="sym-613203"></a>

## UAbilityTask_ApplyRootMotion_Base::UAbilityTask_ApplyRootMotion_Base

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotion_Base.cpp, строка 14 · function

```
UAbilityTask_ApplyRootMotion_Base::UAbilityTask_ApplyRootMotion_Base(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–29

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в bTickingTask значение true
18 Записывает в bSimulatedTask значение true
20 Записывает в ForceName значение NAME_None
21 Записывает в FinishVelocityMode значение ERootMotionFinishVelocityMode::MaintainLastRootMotionVelocity
22 Записывает в FinishSetVelocity значение FVector::ZeroVector
23 Записывает в FinishClampVelocity значение 0.0f
24 Записывает в MovementComponent значение nullptr
25 Записывает в RootMotionSourceID значение (uint16)ERootMotionSourceID::Invalid
26 Записывает в bIsFinished значение false
27 Записывает в StartTime значение 0.0f
28 Записывает в EndTime значение 0.0f
```

<a id="sym-613204"></a>

## UAbilityTask_ApplyRootMotion_Base::GetLifetimeReplicatedProps

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotion_Base.cpp, строка 31 · function

```
void UAbilityTask_ApplyRootMotion_Base::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 31–37

```
33 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotion_Base, ForceName)
34 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotion_Base, FinishVelocityMode)
35 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotion_Base, FinishSetVelocity)
36 Вызывает DOREPLIFETIME(UAbilityTask_ApplyRootMotion_Base, FinishClampVelocity)
```

<a id="sym-613205"></a>

## UAbilityTask_ApplyRootMotion_Base::InitSimulatedTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotion_Base.cpp, строка 39 · function

```
void UAbilityTask_ApplyRootMotion_Base::InitSimulatedTask(UGameplayTasksComponent & InGameplayTasksComponent)
```

AST · строки 39–44

```
41 Вызывает Super::InitSimulatedTask(InGameplayTasksComponent)
43 Вызывает SharedInitAndApply()
```

<a id="sym-613206"></a>

## UAbilityTask_ApplyRootMotion_Base::HasTimedOut

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_ApplyRootMotion_Base.cpp, строка 46 · function

```
bool UAbilityTask_ApplyRootMotion_Base::HasTimedOut() const
```

AST · строки 46–55

```
48 Объявляет — const TSharedPtr<FRootMotionSource> RMS = (MovementComponent.IsValid() ? MovementComponent->GetRootMotionSourceByID(RootMotionSourceID) : nullptr);
49 Если (!RMS.IsValid())
51   Возвращает true
54 Возвращает RMS->Status.HasFlag(ERootMotionSourceStatusFlags::Finished)
```

<a id="sym-613207"></a>

## UAbilityTask_MoveToLocation::UAbilityTask_MoveToLocation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_MoveToLocation.cpp, строка 13 · function

```
UAbilityTask_MoveToLocation::UAbilityTask_MoveToLocation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в bTickingTask значение true
17 Записывает в bSimulatedTask значение true
18 Записывает в bIsFinished значение false
```

<a id="sym-613208"></a>

## UAbilityTask_MoveToLocation::MoveToLocation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_MoveToLocation.cpp, строка 21 · function

```
UAbilityTask_MoveToLocation * UAbilityTask_MoveToLocation::MoveToLocation(UGameplayAbility * OwningAbility,FName TaskInstanceName,FVector Location,float Duration,UCurveFloat * OptionalInterpolationCurve,UCurveVector * OptionalVectorInterpolationCurve)
```

AST · строки 21–38

```
23 Объявляет — UAbilityTask_MoveToLocation* MyObj = NewAbilityTask<UAbilityTask_MoveToLocation>(OwningAbility, TaskInstanceName);
25 Если (MyObj->GetAvatarActor() != nullptr)
27   Записывает в MyObj->StartLocation значение MyObj->GetAvatarActor()->GetActorLocation()
30 Записывает в MyObj->TargetLocation значение Location
31 Записывает в MyObj->DurationOfMovement значение FMath::Max(Duration, 0.001f)
32 Записывает в MyObj->TimeMoveStarted значение MyObj->GetWorld()->GetTimeSeconds()
33 Записывает в MyObj->TimeMoveWillEnd значение MyObj->TimeMoveStarted + MyObj->DurationOfMovement
34 Записывает в MyObj->LerpCurve значение OptionalInterpolationCurve
35 Записывает в MyObj->LerpCurveVector значение OptionalVectorInterpolationCurve
37 Возвращает MyObj
```

<a id="sym-613209"></a>

## UAbilityTask_MoveToLocation::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_MoveToLocation.cpp, строка 40 · function

```
void UAbilityTask_MoveToLocation::Activate()
```

AST · строки 40–43

```
41 Пустое тело функции.
```

<a id="sym-613210"></a>

## UAbilityTask_MoveToLocation::InitSimulatedTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_MoveToLocation.cpp, строка 45 · function

```
void UAbilityTask_MoveToLocation::InitSimulatedTask(UGameplayTasksComponent & InGameplayTasksComponent)
```

AST · строки 45–51

```
47 Вызывает Super::InitSimulatedTask(InGameplayTasksComponent)
49 Записывает в TimeMoveStarted значение GetWorld()->GetTimeSeconds()
50 Записывает в TimeMoveWillEnd значение TimeMoveStarted + DurationOfMovement
```

<a id="sym-613211"></a>

## UAbilityTask_MoveToLocation::TickTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_MoveToLocation.cpp, строка 54 · function

```
void UAbilityTask_MoveToLocation::TickTask(float DeltaTime)
```

AST · строки 54–122

```
56 Если (bIsFinished)
58   Завершает вызов без значения
61 Вызывает Super::TickTask(DeltaTime)
62 Объявляет — AActor* MyActor = GetAvatarActor();
63 Если (MyActor)
65   Объявляет — ACharacter* MyCharacter = Cast<ACharacter>(MyActor);
66   Если (MyCharacter)
68     Объявляет — UCharacterMovementComponent* CharMoveComp = Cast<UCharacterMovementComponent>(MyCharacter->GetMovementComponent());
69     Если (CharMoveComp)
71       Вызывает CharMoveComp->SetMovementMode(MOVE_Custom, 0)
76   Объявляет — float CurrentTime = GetWorld()->GetTimeSeconds();
78   Если (CurrentTime >= TimeMoveWillEnd)
80     Записывает в bIsFinished значение true
83     Вызывает MyActor->TeleportTo(TargetLocation, MyActor->GetActorRotation())
84     Если (!bIsSimulating)
86       Вызывает MyActor->ForceNetUpdate()
87       Если (ShouldBroadcastAbilityTaskDelegates())
89         Вызывает OnTargetLocationReached.Broadcast()
91       Вызывает EndTask()
94   Иначе
96     Объявляет — FVector NewLocation;
98     Объявляет — float MoveFraction = (CurrentTime - TimeMoveStarted) / DurationOfMovement;
99     Если (LerpCurveVector)
101       Объявляет — const FVector ComponentInterpolationFraction = LerpCurveVector->GetVectorValue(MoveFraction);
102       Записывает в NewLocation значение FMath::Lerp<FVector, FVector>(StartLocation, TargetLocation, ComponentInterpolationFraction)
104     Иначе
106       Если (LerpCurve)
108         Записывает в MoveFraction значение LerpCurve->GetFloatValue(MoveFraction)
111       Записывает в NewLocation значение FMath::Lerp<FVector, float>(StartLocation, TargetLocation, MoveFraction)
114     Вызывает MyActor->SetActorLocation(NewLocation)
117 Иначе
119   Записывает в bIsFinished значение true
120   Вызывает EndTask()
```

<a id="sym-613212"></a>

## UAbilityTask_MoveToLocation::GetLifetimeReplicatedProps

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_MoveToLocation.cpp, строка 124 · function

```
void UAbilityTask_MoveToLocation::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 124–131

```
126 Вызывает DOREPLIFETIME(UAbilityTask_MoveToLocation, StartLocation)
127 Вызывает DOREPLIFETIME(UAbilityTask_MoveToLocation, TargetLocation)
128 Вызывает DOREPLIFETIME(UAbilityTask_MoveToLocation, DurationOfMovement)
129 Вызывает DOREPLIFETIME(UAbilityTask_MoveToLocation, LerpCurve)
130 Вызывает DOREPLIFETIME(UAbilityTask_MoveToLocation, LerpCurveVector)
```

<a id="sym-613213"></a>

## UAbilityTask_MoveToLocation::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_MoveToLocation.cpp, строка 133 · function

```
void UAbilityTask_MoveToLocation::OnDestroy(bool AbilityIsEnding)
```

AST · строки 133–150

```
135 Объявляет — AActor* MyActor = GetAvatarActor();
136 Если (MyActor)
138   Объявляет — ACharacter* MyCharacter = Cast<ACharacter>(MyActor);
139   Если (MyCharacter)
141     Объявляет — UCharacterMovementComponent* CharMoveComp = Cast<UCharacterMovementComponent>(MyCharacter->GetMovementComponent());
142     Если (CharMoveComp && CharMoveComp->MovementMode == MOVE_Custom)
144       Вызывает CharMoveComp->SetMovementMode(MOVE_Falling)
149 Вызывает Super::OnDestroy(AbilityIsEnding)
```

<a id="sym-613214"></a>

## UAbilityTask_NetworkSyncPoint::UAbilityTask_NetworkSyncPoint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_NetworkSyncPoint.cpp, строка 8 · function

```
UAbilityTask_NetworkSyncPoint::UAbilityTask_NetworkSyncPoint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в ReplicatedEventToListenFor значение EAbilityGenericReplicatedEvent::MAX
```

<a id="sym-613215"></a>

## UAbilityTask_NetworkSyncPoint::OnSignalCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_NetworkSyncPoint.cpp, строка 14 · function

```
void UAbilityTask_NetworkSyncPoint::OnSignalCallback()
```

AST · строки 14–21

```
16 Если (AbilitySystemComponent.IsValid())
18   Вызывает AbilitySystemComponent->ConsumeGenericReplicatedEvent(ReplicatedEventToListenFor, GetAbilitySpecHandle(), GetActivationPredictionKey())
20 Вызывает SyncFinished()
```

<a id="sym-613216"></a>

## UAbilityTask_NetworkSyncPoint::WaitNetSync

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_NetworkSyncPoint.cpp, строка 23 · function

```
UAbilityTask_NetworkSyncPoint * UAbilityTask_NetworkSyncPoint::WaitNetSync(class UGameplayAbility * OwningAbility,EAbilityTaskNetSyncType InSyncType)
```

AST · строки 23–28

```
25 Объявляет — UAbilityTask_NetworkSyncPoint* MyObj = NewAbilityTask<UAbilityTask_NetworkSyncPoint>(OwningAbility);
26 Записывает в MyObj->SyncType значение InSyncType
27 Возвращает MyObj
```

<a id="sym-613217"></a>

## UAbilityTask_NetworkSyncPoint::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_NetworkSyncPoint.cpp, строка 30 · function

```
void UAbilityTask_NetworkSyncPoint::Activate()
```

AST · строки 30–74

```
32 Объявляет — FScopedPredictionWindow ScopedPrediction(AbilitySystemComponent.Get(), IsPredictingClient());
34 Если (AbilitySystemComponent.IsValid())
36   Если (IsPredictingClient())
38     Если (SyncType != EAbilityTaskNetSyncType::OnlyServerWait )
41       Записывает в ReplicatedEventToListenFor значение EAbilityGenericReplicatedEvent::GenericSignalFromServer
43     Если (SyncType != EAbilityTaskNetSyncType::OnlyClientWait)
46       Вызывает AbilitySystemComponent->ServerSetReplicatedEvent(EAbilityGenericReplicatedEvent::GenericSignalFromClient, GetAbilitySpecHandle(), GetActivationPredictionKey(), AbilitySystemComponent->ScopedPredictionKey)
50   Иначе
50     Если (IsForRemoteClient())
52       Если (SyncType != EAbilityTaskNetSyncType::OnlyClientWait )
55         Записывает в ReplicatedEventToListenFor значение EAbilityGenericReplicatedEvent::GenericSignalFromClient
57       Если (SyncType != EAbilityTaskNetSyncType::OnlyServerWait)
60         Вызывает AbilitySystemComponent->ClientSetReplicatedEvent(EAbilityGenericReplicatedEvent::GenericSignalFromServer, GetAbilitySpecHandle(), GetActivationPredictionKey())
64   Если (ReplicatedEventToListenFor != EAbilityGenericReplicatedEvent::MAX)
66     Вызывает CallOrAddReplicatedDelegate(ReplicatedEventToListenFor, FSimpleMulticastDelegate::FDelegate::CreateUObject(this, &UAbilityTask_NetworkSyncPoint::OnSignalCallback))
68   Иначе
71     Вызывает SyncFinished()
```

<a id="sym-613218"></a>

## UAbilityTask_NetworkSyncPoint::SyncFinished

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_NetworkSyncPoint.cpp, строка 76 · function

```
void UAbilityTask_NetworkSyncPoint::SyncFinished()
```

AST с фрагментами · строки 76–88

```
78 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-613219"></a>

## UAbilityTask_PlayAnimAndWait::OnMontageBlendingOut

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayAnimAndWait.cpp, строка 13 · function

```
void UAbilityTask_PlayAnimAndWait::OnMontageBlendingOut(UAnimMontage * Montage,bool bInterrupted)
```

AST · строки 13–49

```
15 Если (Montage && Ability && Ability->GetCurrentMontage() == Montage)
17   Если (Montage->GetFirstAnimReference() == AnimSequenceToPlay)
19     Если (UAbilitySystemComponent* ASC = AbilitySystemComponent.Get())
21       Вызывает ASC->ClearAnimatingAbility(Ability)
25     Объявляет — ACharacter* Character = Cast<ACharacter>(GetAvatarActor());
26     Если (Character && (Character->GetLocalRole() == ROLE_Authority || (Character->GetLocalRole() == ROLE_AutonomousProxy && Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::LocalPredicted)))
29       Вызывает Character->SetAnimRootMotionTranslationScale(1.f)
35 Если (bInterrupted)
37   Если (ShouldBroadcastAbilityTaskDelegates())
39     Вызывает OnInterrupted.Broadcast()
42 Иначе
44   Если (ShouldBroadcastAbilityTaskDelegates())
46     Вызывает OnBlendOut.Broadcast()
```

<a id="sym-613220"></a>

## UAbilityTask_PlayAnimAndWait::OnMontageBlendedIn

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayAnimAndWait.cpp, строка 51 · function

```
void UAbilityTask_PlayAnimAndWait::OnMontageBlendedIn(UAnimMontage * Montage)
```

AST · строки 51–57

```
53 Если (ShouldBroadcastAbilityTaskDelegates())
55   Вызывает OnBlendIn.Broadcast()
```

<a id="sym-613221"></a>

## UAbilityTask_PlayAnimAndWait::OnMontageInterrupted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayAnimAndWait.cpp, строка 59 · function

```
void UAbilityTask_PlayAnimAndWait::OnMontageInterrupted()
```

AST · строки 59–69

```
61 Если (StopPlayingMontage())
64   Если (ShouldBroadcastAbilityTaskDelegates())
66     Вызывает OnInterrupted.Broadcast()
```

<a id="sym-613222"></a>

## UAbilityTask_PlayAnimAndWait::OnMontageEnded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayAnimAndWait.cpp, строка 71 · function

```
void UAbilityTask_PlayAnimAndWait::OnMontageEnded(UAnimMontage * Montage,bool bInterrupted)
```

AST · строки 71–82

```
73 Если (!bInterrupted)
75   Если (ShouldBroadcastAbilityTaskDelegates())
77     Вызывает OnCompleted.Broadcast()
81 Вызывает EndTask()
```

<a id="sym-613223"></a>

## UAbilityTask_PlayAnimAndWait::CreatePlayAnimAndWaitProxy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayAnimAndWait.cpp, строка 84 · function

```
UAbilityTask_PlayAnimAndWait * UAbilityTask_PlayAnimAndWait::CreatePlayAnimAndWaitProxy(UGameplayAbility * OwningAbility,FName TaskInstanceName,UAnimSequence * AnimSequence,FName SlotName,float BlendInTime,float BlendOutTime,float InPlayRate,float StartTimeSeconds,bool bStopWhenAbilityEnds,float AnimRootMotionTranslationScale,float InPlayCount)
```

AST · строки 84–109

```
97 Объявляет — UAbilityTask_PlayAnimAndWait* PlayAnimTask = NewAbilityTask<UAbilityTask_PlayAnimAndWait>(OwningAbility, TaskInstanceName);
98 Записывает в PlayAnimTask->AnimSequenceToPlay значение AnimSequence
99 Записывает в PlayAnimTask->SlotName значение SlotName
100 Записывает в PlayAnimTask->BlendInTime значение BlendInTime
101 Записывает в PlayAnimTask->BlendOutTime значение BlendOutTime
102 Записывает в PlayAnimTask->PlayRate значение InPlayRate
103 Записывает в PlayAnimTask->PlayCount значение InPlayCount
104 Записывает в PlayAnimTask->AnimRootMotionTranslationScale значение AnimRootMotionTranslationScale
105 Записывает в PlayAnimTask->bStopWhenAbilityEnds значение bStopWhenAbilityEnds
106 Записывает в PlayAnimTask->StartTimeSeconds значение StartTimeSeconds
108 Возвращает PlayAnimTask
```

<a id="sym-613224"></a>

## UAbilityTask_PlayAnimAndWait::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayAnimAndWait.cpp, строка 111 · function

```
void UAbilityTask_PlayAnimAndWait::Activate()
```

AST · строки 111–177

```
113 Если (Ability == nullptr)
115   Завершает вызов без значения
118 Объявляет — bool bPlayedMontage = false;
120 Если (UAbilitySystemComponent* ASC = AbilitySystemComponent.Get())
122   Объявляет — const FGameplayAbilityActorInfo* ActorInfo = Ability->GetCurrentActorInfo();
123   Объявляет — UAnimInstance* AnimInstance = ActorInfo->GetAnimInstance();
124   Если (AnimInstance != nullptr)
126     Объявляет — UAnimMontage* NewDynamicMontage = ASC->PlaySlotAnimationAsDynamicMontage_WithFractionalLoops(Ability, Ability->GetCurrentActivationInfo(), AnimSequenceToPlay, SlotName, BlendInTime, BlendOutTime, PlayRate, StartTimeSeconds, PlayCount);
127     Если (NewDynamicMontage)
131       Если (ShouldBroadcastAbilityTaskDelegates() == false)
133         Завершает вызов без значения
136       Записывает в InterruptedHandle значение Ability->OnGameplayAbilityCancelled.AddUObject(this, &UAbilityTask_PlayAnimAndWait::OnMontageInterrupted)
138       Вызывает BlendingOutDelegate.BindUObject(this, &UAbilityTask_PlayAnimAndWait::OnMontageBlendingOut)
139       Вызывает AnimInstance->Montage_SetBlendingOutDelegate(BlendingOutDelegate, NewDynamicMontage)
141       Вызывает BlendedInDelegate.BindUObject(this, &UAbilityTask_PlayAnimAndWait::OnMontageBlendedIn)
142       Вызывает AnimInstance->Montage_SetBlendedInDelegate(BlendedInDelegate, NewDynamicMontage)
144       Вызывает MontageEndedDelegate.BindUObject(this, &UAbilityTask_PlayAnimAndWait::OnMontageEnded)
145       Вызывает AnimInstance->Montage_SetEndDelegate(MontageEndedDelegate, NewDynamicMontage)
147       Объявляет — ACharacter* Character = Cast<ACharacter>(GetAvatarActor());
148       Если (Character && (Character->GetLocalRole() == ROLE_Authority || (Character->GetLocalRole() == ROLE_AutonomousProxy && Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::LocalPredicted)))
151         Вызывает Character->SetAnimRootMotionTranslationScale(AnimRootMotionTranslationScale)
154       Записывает в bPlayedMontage значение true
157   Иначе
159     Вызывает ABILITY_LOG(Warning, TEXT("UAbilityTask_PlayAnimAndWait call to PlayMontage failed!"))
162 Иначе
164   Вызывает ABILITY_LOG(Warning, TEXT("UAbilityTask_PlayAnimAndWait called on invalid AbilitySystemComponent"))
167 Если (!bPlayedMontage)
169   Вызывает ABILITY_LOG(Warning, TEXT("UAbilityTask_PlayAnimAndWait called in Ability %s failed to play dynamic montage %s; Task Instance Name %s."), *Ability->GetName(), *GetNameSafe(AnimSequenceToPlay),*InstanceName.ToString())
170   Если (ShouldBroadcastAbilityTaskDelegates())
172     Вызывает OnCancelled.Broadcast()
176 Вызывает SetWaitingOnAvatar()
```

<a id="sym-613225"></a>

## UAbilityTask_PlayAnimAndWait::ExternalCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayAnimAndWait.cpp, строка 179 · function

```
void UAbilityTask_PlayAnimAndWait::ExternalCancel()
```

AST · строки 179–186

```
181 Если (ShouldBroadcastAbilityTaskDelegates())
183   Вызывает OnCancelled.Broadcast()
185 Вызывает Super::ExternalCancel()
```

<a id="sym-613226"></a>

## UAbilityTask_PlayAnimAndWait::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayAnimAndWait.cpp, строка 188 · function

```
void UAbilityTask_PlayAnimAndWait::OnDestroy(bool AbilityEnded)
```

AST · строки 188–205

```
194 Если (Ability)
196   Вызывает Ability->OnGameplayAbilityCancelled.Remove(InterruptedHandle)
197   Если (AbilityEnded && bStopWhenAbilityEnds)
199     Вызывает StopPlayingMontage()
203 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-613227"></a>

## UAbilityTask_PlayAnimAndWait::StopPlayingMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayAnimAndWait.cpp, строка 207 · function

```
bool UAbilityTask_PlayAnimAndWait::StopPlayingMontage()
```

AST · строки 207–249

```
209 Если (Ability == nullptr)
211   Возвращает false
214 Объявляет — const FGameplayAbilityActorInfo* ActorInfo = Ability->GetCurrentActorInfo();
215 Если (ActorInfo == nullptr)
217   Возвращает false
220 Объявляет — UAnimInstance* AnimInstance = ActorInfo->GetAnimInstance();
221 Если (AnimInstance == nullptr)
223   Возвращает false
228 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
229 Если (ASC && Ability)
231   Объявляет — const UAnimMontage* Montage = ASC->GetCurrentMontage();
232   Если (ASC->GetAnimatingAbility() == Ability && Montage && Montage->IsDynamicMontage() && Montage->GetFirstAnimReference() == AnimSequenceToPlay)
235     Объявляет — FAnimMontageInstance* MontageInstance = AnimInstance->GetActiveInstanceForMontage(Montage);
236     Если (MontageInstance)
238       Вызывает MontageInstance->OnMontageBlendingOutStarted.Unbind()
239       Вызывает MontageInstance->OnMontageBlendedInEnded.Unbind()
240       Вызывает MontageInstance->OnMontageEnded.Unbind()
243     Вызывает ASC->CurrentMontageStop()
244     Возвращает true
248 Возвращает false
```

<a id="sym-613228"></a>

## UAbilityTask_PlayAnimAndWait::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayAnimAndWait.cpp, строка 251 · function

```
FString UAbilityTask_PlayAnimAndWait::GetDebugString() const
```

AST · строки 251–275

```
253 Объявляет — UAnimMontage* PlayingMontage = nullptr;
254 Если (Ability)
256   Объявляет — const FGameplayAbilityActorInfo* ActorInfo = Ability->GetCurrentActorInfo();
257   Объявляет — UAnimInstance* AnimInstance = ActorInfo->GetAnimInstance();
259   Если (AnimInstance != nullptr)
261     Записывает в PlayingMontage значение AnimInstance->GetCurrentActiveMontage()
265 Если (PlayingMontage)
267   Возвращает FString::Printf(TEXT("PlayAnimAndWait. AnimSequenceToPlay: %s Currently Playing: %s IsDynamic: %d AnimSequence: %s"), *GetNameSafe(AnimSequenceToPlay), *GetNameSafe(PlayingMontage), PlayingMontage->IsDynamicMontage(), *GetNameSafe(PlayingMontage->GetFirstAnimReference()))
270 Иначе
272   Возвращает FString::Printf(TEXT("PlayAnimAndWait. AnimSequenceToPlay: %s  (Currently Playing): None"), *GetNameSafe(AnimSequenceToPlay))
```

<a id="sym-613229"></a>

## UAbilityTask_PlayMontageAndWait::OnMontageBlendingOut

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayMontageAndWait.cpp, строка 18 · function

```
void UAbilityTask_PlayMontageAndWait::OnMontageBlendingOut(UAnimMontage * Montage,bool bInterrupted)
```

AST · строки 18–57

```
20 Объявляет — const bool bPlayingThisMontage = (Montage == MontageToPlay) && Ability && Ability->GetCurrentMontage() == MontageToPlay;
21 Если (bPlayingThisMontage)
24   Объявляет — ACharacter* Character = Cast<ACharacter>(GetAvatarActor());
25   Если (Character && (Character->GetLocalRole() == ROLE_Authority || (Character->GetLocalRole() == ROLE_AutonomousProxy && Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::LocalPredicted)))
28     Вызывает Character->SetAnimRootMotionTranslationScale(1.f)
32 Если (bPlayingThisMontage && (bInterrupted || !bAllowInterruptAfterBlendOut))
34   Если (UAbilitySystemComponent* ASC = AbilitySystemComponent.Get())
36     Вызывает ASC->ClearAnimatingAbility(Ability)
40 Если (ShouldBroadcastAbilityTaskDelegates())
42   Если (bInterrupted)
44     Записывает в bAllowInterruptAfterBlendOut значение false
45     Вызывает OnInterrupted.Broadcast()
47     Если (GUseAggressivePlayMontageAndWaitEndTask)
49       Вызывает EndTask()
52   Иначе
54     Вызывает OnBlendOut.Broadcast()
```

<a id="sym-613230"></a>

## UAbilityTask_PlayMontageAndWait::OnMontageBlendedIn

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayMontageAndWait.cpp, строка 59 · function

```
void UAbilityTask_PlayMontageAndWait::OnMontageBlendedIn(UAnimMontage * Montage)
```

AST · строки 59–65

```
61 Если (ShouldBroadcastAbilityTaskDelegates())
63   Вызывает OnBlendedIn.Broadcast()
```

<a id="sym-613231"></a>

## UAbilityTask_PlayMontageAndWait::OnGameplayAbilityCancelled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayMontageAndWait.cpp, строка 67 · function

```
void UAbilityTask_PlayMontageAndWait::OnGameplayAbilityCancelled()
```

AST · строки 67–83

```
69 Если (StopPlayingMontage() || bAllowInterruptAfterBlendOut)
72   Если (ShouldBroadcastAbilityTaskDelegates())
74     Записывает в bAllowInterruptAfterBlendOut значение false
75     Вызывает OnInterrupted.Broadcast()
79 Если (GUseAggressivePlayMontageAndWaitEndTask)
81   Вызывает EndTask()
```

<a id="sym-613232"></a>

## UAbilityTask_PlayMontageAndWait::OnMontageEnded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayMontageAndWait.cpp, строка 85 · function

```
void UAbilityTask_PlayMontageAndWait::OnMontageEnded(UAnimMontage * Montage,bool bInterrupted)
```

AST · строки 85–103

```
87 Если (!bInterrupted)
89   Если (ShouldBroadcastAbilityTaskDelegates())
91     Вызывает OnCompleted.Broadcast()
94 Иначе
94   Если (bAllowInterruptAfterBlendOut && GPlayMontageAndWaitFireInterruptOnAnimEndInterrupt)
96     Если (ShouldBroadcastAbilityTaskDelegates())
98       Вызывает OnInterrupted.Broadcast()
102 Вызывает EndTask()
```

<a id="sym-613233"></a>

## UAbilityTask_PlayMontageAndWait::CreatePlayMontageAndWaitProxy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayMontageAndWait.cpp, строка 105 · function

```
UAbilityTask_PlayMontageAndWait * UAbilityTask_PlayMontageAndWait::CreatePlayMontageAndWaitProxy(UGameplayAbility * OwningAbility,FName TaskInstanceName,UAnimMontage * MontageToPlay,float Rate,FName StartSection,bool bStopWhenAbilityEnds,float AnimRootMotionTranslationScale,float StartTimeSeconds,bool bAllowInterruptAfterBlendOut)
```

AST · строки 105–121

```
109 Вызывает UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Rate(Rate)
111 Объявляет — UAbilityTask_PlayMontageAndWait* MyObj = NewAbilityTask<UAbilityTask_PlayMontageAndWait>(OwningAbility, TaskInstanceName);
112 Записывает в MyObj->MontageToPlay значение MontageToPlay
113 Записывает в MyObj->Rate значение Rate
114 Записывает в MyObj->StartSection значение StartSection
115 Записывает в MyObj->AnimRootMotionTranslationScale значение AnimRootMotionTranslationScale
116 Записывает в MyObj->bStopWhenAbilityEnds значение bStopWhenAbilityEnds
117 Записывает в MyObj->bAllowInterruptAfterBlendOut значение bAllowInterruptAfterBlendOut
118 Записывает в MyObj->StartTimeSeconds значение StartTimeSeconds
120 Возвращает MyObj
```

<a id="sym-613234"></a>

## UAbilityTask_PlayMontageAndWait::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayMontageAndWait.cpp, строка 123 · function

```
void UAbilityTask_PlayMontageAndWait::Activate()
```

AST · строки 123–187

```
125 Если (Ability == nullptr)
127   Завершает вызов без значения
130 Объявляет — bool bPlayedMontage = false;
132 Если (UAbilitySystemComponent* ASC = AbilitySystemComponent.Get())
134   Объявляет — const FGameplayAbilityActorInfo* ActorInfo = Ability->GetCurrentActorInfo();
135   Объявляет — UAnimInstance* AnimInstance = ActorInfo->GetAnimInstance();
136   Если (AnimInstance != nullptr)
138     Если (ASC->PlayMontage(Ability, Ability->GetCurrentActivationInfo(), MontageToPlay, Rate, StartSection, StartTimeSeconds) > 0.f)
141       Если (ShouldBroadcastAbilityTaskDelegates() == false)
143         Завершает вызов без значения
146       Записывает в InterruptedHandle значение Ability->OnGameplayAbilityCancelled.AddUObject(this, &UAbilityTask_PlayMontageAndWait::OnGameplayAbilityCancelled)
148       Вызывает BlendedInDelegate.BindUObject(this, &UAbilityTask_PlayMontageAndWait::OnMontageBlendedIn)
149       Вызывает AnimInstance->Montage_SetBlendedInDelegate(BlendedInDelegate, MontageToPlay)
151       Вызывает BlendingOutDelegate.BindUObject(this, &UAbilityTask_PlayMontageAndWait::OnMontageBlendingOut)
152       Вызывает AnimInstance->Montage_SetBlendingOutDelegate(BlendingOutDelegate, MontageToPlay)
154       Вызывает MontageEndedDelegate.BindUObject(this, &UAbilityTask_PlayMontageAndWait::OnMontageEnded)
155       Вызывает AnimInstance->Montage_SetEndDelegate(MontageEndedDelegate, MontageToPlay)
157       Объявляет — ACharacter* Character = Cast<ACharacter>(GetAvatarActor());
158       Если (Character && (Character->GetLocalRole() == ROLE_Authority || (Character->GetLocalRole() == ROLE_AutonomousProxy && Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::LocalPredicted)))
161         Вызывает Character->SetAnimRootMotionTranslationScale(AnimRootMotionTranslationScale)
164       Записывает в bPlayedMontage значение true
167   Иначе
169     Вызывает ABILITY_LOG(Warning, TEXT("UAbilityTask_PlayMontageAndWait call to PlayMontage failed!"))
172 Иначе
174   Вызывает ABILITY_LOG(Warning, TEXT("UAbilityTask_PlayMontageAndWait called on invalid AbilitySystemComponent"))
177 Если (!bPlayedMontage)
179   Вызывает ABILITY_LOG(Warning, TEXT("UAbilityTask_PlayMontageAndWait called in Ability %s failed to play montage %s; Task Instance Name %s."), *Ability->GetName(), *GetNameSafe(MontageToPlay),*InstanceName.ToString())
180   Если (ShouldBroadcastAbilityTaskDelegates())
182     Вызывает OnCancelled.Broadcast()
186 Вызывает SetWaitingOnAvatar()
```

<a id="sym-613235"></a>

## UAbilityTask_PlayMontageAndWait::ExternalCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayMontageAndWait.cpp, строка 189 · function

```
void UAbilityTask_PlayMontageAndWait::ExternalCancel()
```

AST · строки 189–196

```
191 Если (ShouldBroadcastAbilityTaskDelegates())
193   Вызывает OnCancelled.Broadcast()
195 Вызывает Super::ExternalCancel()
```

<a id="sym-613236"></a>

## UAbilityTask_PlayMontageAndWait::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayMontageAndWait.cpp, строка 198 · function

```
void UAbilityTask_PlayMontageAndWait::OnDestroy(bool AbilityEnded)
```

AST · строки 198–215

```
204 Если (Ability)
206   Вызывает Ability->OnGameplayAbilityCancelled.Remove(InterruptedHandle)
207   Если (AbilityEnded && bStopWhenAbilityEnds)
209     Вызывает StopPlayingMontage()
213 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-613237"></a>

## UAbilityTask_PlayMontageAndWait::StopPlayingMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayMontageAndWait.cpp, строка 217 · function

```
bool UAbilityTask_PlayMontageAndWait::StopPlayingMontage()
```

AST · строки 217–259

```
219 Если (Ability == nullptr)
221   Возвращает false
224 Объявляет — const FGameplayAbilityActorInfo* ActorInfo = Ability->GetCurrentActorInfo();
225 Если (ActorInfo == nullptr)
227   Возвращает false
230 Объявляет — UAnimInstance* AnimInstance = ActorInfo->GetAnimInstance();
231 Если (AnimInstance == nullptr)
233   Возвращает false
238 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
239 Если (ASC && Ability)
241   Если (ASC->GetAnimatingAbility() == Ability && ASC->GetCurrentMontage() == MontageToPlay)
245     Объявляет — FAnimMontageInstance* MontageInstance = AnimInstance->GetActiveInstanceForMontage(MontageToPlay);
246     Если (MontageInstance)
248       Вызывает MontageInstance->OnMontageBlendedInEnded.Unbind()
249       Вызывает MontageInstance->OnMontageBlendingOutStarted.Unbind()
250       Вызывает MontageInstance->OnMontageEnded.Unbind()
253     Вызывает ASC->CurrentMontageStop()
254     Возвращает true
258 Возвращает false
```

<a id="sym-613238"></a>

## UAbilityTask_PlayMontageAndWait::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_PlayMontageAndWait.cpp, строка 261 · function

```
FString UAbilityTask_PlayMontageAndWait::GetDebugString() const
```

AST · строки 261–276

```
263 Объявляет — UAnimMontage* PlayingMontage = nullptr;
264 Если (Ability)
266   Объявляет — const FGameplayAbilityActorInfo* ActorInfo = Ability->GetCurrentActorInfo();
267   Объявляет — UAnimInstance* AnimInstance = ActorInfo->GetAnimInstance();
269   Если (AnimInstance != nullptr)
271     Записывает в PlayingMontage значение AnimInstance->Montage_IsActive(MontageToPlay) ? ToRawPtr(MontageToPlay) : AnimInstance->GetCurrentActiveMontage()
275 Возвращает FString::Printf(TEXT("PlayMontageAndWait. MontageToPlay: %s  (Currently Playing): %s"), *GetNameSafe(MontageToPlay), *GetNameSafe(PlayingMontage))
```

<a id="sym-613239"></a>

## UAbilityTask_Repeat::UAbilityTask_Repeat

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_Repeat.cpp, строка 9 · function

```
UAbilityTask_Repeat::UAbilityTask_Repeat(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-613240"></a>

## UAbilityTask_Repeat::PerformAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_Repeat.cpp, строка 14 · function

```
void UAbilityTask_Repeat::PerformAction()
```

AST · строки 14–26

```
16 Вызывает OnPerformAction.Broadcast(ActionCounter)
17 Операция — ++ActionCounter
18 Если (ActionCounter >= ActionPerformancesDesired)
20   Если (ShouldBroadcastAbilityTaskDelegates())
22     Вызывает OnFinished.Broadcast(-1)
24   Вызывает EndTask()
```

<a id="sym-613241"></a>

## UAbilityTask_Repeat::RepeatAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_Repeat.cpp, строка 28 · function

```
UAbilityTask_Repeat * UAbilityTask_Repeat::RepeatAction(UGameplayAbility * OwningAbility,float InTimeBetweenActions,int32 TotalActionCount)
```

AST · строки 28–38

```
30 Объявляет — UAbilityTask_Repeat* MyObj = NewAbilityTask<UAbilityTask_Repeat>(OwningAbility);
33 Записывает в MyObj->ActionPerformancesDesired значение TotalActionCount
34 Записывает в MyObj->TimeBetweenActions значение InTimeBetweenActions
35 Записывает в MyObj->ActionCounter значение 0
37 Возвращает MyObj
```

<a id="sym-613242"></a>

## UAbilityTask_Repeat::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_Repeat.cpp, строка 40 · function

```
void UAbilityTask_Repeat::Activate()
```

AST · строки 40–62

```
42 Если (ActionCounter < ActionPerformancesDesired)
44   Вызывает PerformAction()
45   Если (ActionCounter < ActionPerformancesDesired)
47     Объявляет — UWorld* World = GetWorld();
48     Если (World)
50       Вызывает World->GetTimerManager().SetTimer(TimerHandle_PerformAction, this, &UAbilityTask_Repeat::PerformAction, TimeBetweenActions, true)
54 Иначе
56   Если (ShouldBroadcastAbilityTaskDelegates())
58     Вызывает OnFinished.Broadcast(-1)
60   Вызывает EndTask()
```

<a id="sym-613243"></a>

## UAbilityTask_Repeat::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_Repeat.cpp, строка 64 · function

```
void UAbilityTask_Repeat::OnDestroy(bool AbilityIsEnding)
```

AST · строки 64–73

```
66 Объявляет — UWorld* World = GetWorld();
67 Если (World)
69   Вызывает World->GetTimerManager().ClearTimer(TimerHandle_PerformAction)
72 Вызывает Super::OnDestroy(AbilityIsEnding)
```

<a id="sym-613244"></a>

## UAbilityTask_Repeat::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_Repeat.cpp, строка 75 · function

```
FString UAbilityTask_Repeat::GetDebugString() const
```

AST · строки 75–78

```
77 Возвращает FString::Printf(TEXT("RepeatAction. TimeBetweenActions: %.2f. ActionCounter: %d"), TimeBetweenActions, ActionCounter)
```

<a id="sym-613245"></a>

## UAbilityTask_SpawnActor::UAbilityTask_SpawnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_SpawnActor.cpp, строка 11 · function

```
UAbilityTask_SpawnActor::UAbilityTask_SpawnActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-613246"></a>

## UAbilityTask_SpawnActor::SpawnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_SpawnActor.cpp, строка 17 · function

```
UAbilityTask_SpawnActor * UAbilityTask_SpawnActor::SpawnActor(UGameplayAbility * OwningAbility,FGameplayAbilityTargetDataHandle TargetData,TSubclassOf<AActor> InClass)
```

AST · строки 17–22

```
19 Объявляет — UAbilityTask_SpawnActor* MyObj = NewAbilityTask<UAbilityTask_SpawnActor>(OwningAbility);
20 Записывает в MyObj->CachedTargetDataHandle значение MoveTemp(TargetData)
21 Возвращает MyObj
```

<a id="sym-613247"></a>

## UAbilityTask_SpawnActor::BeginSpawningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_SpawnActor.cpp, строка 26 · function

```
bool UAbilityTask_SpawnActor::BeginSpawningActor(UGameplayAbility * OwningAbility,FGameplayAbilityTargetDataHandle TargetData,TSubclassOf<AActor> InClass,AActor * & SpawnedActor)
```

AST · строки 26–47

```
28 Если (Ability && Ability->GetCurrentActorInfo()->IsNetAuthority() && ShouldBroadcastAbilityTaskDelegates())
30   Объявляет — UWorld* const World = GEngine->GetWorldFromContextObject(OwningAbility, EGetWorldErrorMode::LogAndReturnNull);
31   Если (World)
33     Записывает в SpawnedActor значение World->SpawnActorDeferred<AActor>(InClass, FTransform::Identity, NULL, NULL, ESpawnActorCollisionHandlingMethod::AlwaysSpawn)
37 Если (SpawnedActor == nullptr)
39   Если (ShouldBroadcastAbilityTaskDelegates())
41     Вызывает DidNotSpawn.Broadcast(nullptr)
43   Возвращает false
46 Возвращает true
```

<a id="sym-613248"></a>

## UAbilityTask_SpawnActor::FinishSpawningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_SpawnActor.cpp, строка 49 · function

```
void UAbilityTask_SpawnActor::FinishSpawningActor(UGameplayAbility * OwningAbility,FGameplayAbilityTargetDataHandle TargetData,AActor * SpawnedActor)
```

AST · строки 49–86

```
51 Если (SpawnedActor)
53   Объявляет — bool bTransformSet = false;
54   Объявляет — FTransform SpawnTransform;
55   Если (FGameplayAbilityTargetData* LocationData = CachedTargetDataHandle.Get(0))
58     Если (LocationData->HasHitResult())
60       Вызывает SpawnTransform.SetLocation(LocationData->GetHitResult()->Location)
61       Записывает в bTransformSet значение true
63     Иначе
63       Если (LocationData->HasEndPoint())
65         Записывает в SpawnTransform значение LocationData->GetEndPointTransform()
66         Записывает в bTransformSet значение true
69   Если (!bTransformSet)
71     Если (UAbilitySystemComponent* ASC = AbilitySystemComponent.Get())
73       Записывает в SpawnTransform значение ASC->GetOwner()->GetTransform()
77   Вызывает SpawnedActor->FinishSpawning(SpawnTransform)
79   Если (ShouldBroadcastAbilityTaskDelegates())
81     Вызывает Success.Broadcast(SpawnedActor)
85 Вызывает EndTask()
```

<a id="sym-613249"></a>

## UE::AbilitySystem::AbilityTask_StartAbilityState::CustomShouldBroadcastAbilityTaskDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_StartAbilityState.cpp, строка 11 · function

```
bool UE::AbilitySystem::AbilityTask_StartAbilityState::CustomShouldBroadcastAbilityTaskDelegates(const UGameplayAbility * Ability)
```

Возвращает результат IsValid с аргументами Ability. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает IsValid(Ability)
```

<a id="sym-613250"></a>

## UAbilityTask_StartAbilityState::UAbilityTask_StartAbilityState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_StartAbilityState.cpp, строка 17 · function

```
UAbilityTask_StartAbilityState::UAbilityTask_StartAbilityState(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–23

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в bEndCurrentState значение true
21 Записывает в bWasEnded значение false
22 Записывает в bWasInterrupted значение false
```

<a id="sym-613251"></a>

## UAbilityTask_StartAbilityState::StartAbilityState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_StartAbilityState.cpp, строка 25 · function

```
UAbilityTask_StartAbilityState * UAbilityTask_StartAbilityState::StartAbilityState(UGameplayAbility * OwningAbility,FName StateName,bool bEndCurrentState)
```

AST · строки 25–30

```
27 Объявляет — UAbilityTask_StartAbilityState* Task = NewAbilityTask<UAbilityTask_StartAbilityState>(OwningAbility, StateName);
28 Записывает в Task->bEndCurrentState значение bEndCurrentState
29 Возвращает Task
```

<a id="sym-613252"></a>

## UAbilityTask_StartAbilityState::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_StartAbilityState.cpp, строка 32 · function

```
void UAbilityTask_StartAbilityState::Activate()
```

AST · строки 32–44

```
34 Если (Ability)
36   Если (bEndCurrentState && Ability->OnGameplayAbilityStateEnded.IsBound())
38     Вызывает Ability->OnGameplayAbilityStateEnded.Broadcast(NAME_None)
41   Записывает в EndStateHandle значение Ability->OnGameplayAbilityStateEnded.AddUObject(this, &UAbilityTask_StartAbilityState::OnEndState)
42   Записывает в InterruptStateHandle значение Ability->OnGameplayAbilityCancelled.AddUObject(this, &UAbilityTask_StartAbilityState::OnInterruptState)
```

<a id="sym-613253"></a>

## UAbilityTask_StartAbilityState::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_StartAbilityState.cpp, строка 46 · function

```
void UAbilityTask_StartAbilityState::OnDestroy(bool AbilityEnded)
```

AST · строки 46–74

```
48 Объявляет — using namespace UE::AbilitySystem::AbilityTask_StartAbilityState;
51 Если (Ability)
53   Вызывает Ability->OnGameplayAbilityCancelled.Remove(InterruptStateHandle)
54   Вызывает Ability->OnGameplayAbilityStateEnded.Remove(EndStateHandle)
57 Если (bWasInterrupted && OnStateInterrupted.IsBound())
59   Если (CustomShouldBroadcastAbilityTaskDelegates(Ability))
61     Вызывает OnStateInterrupted.Broadcast()
64 Иначе
64   Если ((bWasEnded || AbilityEnded) && OnStateEnded.IsBound())
66     Если (CustomShouldBroadcastAbilityTaskDelegates(Ability))
68       Вызывает OnStateEnded.Broadcast()
73 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-613254"></a>

## UAbilityTask_StartAbilityState::OnEndState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_StartAbilityState.cpp, строка 76 · function

```
void UAbilityTask_StartAbilityState::OnEndState(FName StateNameToEnd)
```

AST · строки 76–85

```
79 Если (StateNameToEnd.IsNone() || StateNameToEnd == InstanceName)
81   Записывает в bWasEnded значение true
83   Вызывает EndTask()
```

<a id="sym-613255"></a>

## UAbilityTask_StartAbilityState::OnInterruptState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_StartAbilityState.cpp, строка 87 · function

```
void UAbilityTask_StartAbilityState::OnInterruptState()
```

Выполняет присваивание bWasInterrupted из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–90

```
89 Записывает в bWasInterrupted значение true
```

<a id="sym-613256"></a>

## UAbilityTask_StartAbilityState::ExternalCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_StartAbilityState.cpp, строка 92 · function

```
void UAbilityTask_StartAbilityState::ExternalCancel()
```

AST · строки 92–97

```
94 Записывает в bWasInterrupted значение true
96 Вызывает Super::ExternalCancel()
```

<a id="sym-613257"></a>

## UAbilityTask_StartAbilityState::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_StartAbilityState.cpp, строка 99 · function

```
FString UAbilityTask_StartAbilityState::GetDebugString() const
```

AST · строки 99–102

```
101 Возвращает FString::Printf(TEXT("%s (AbilityState)"), *InstanceName.ToString())
```

<a id="sym-613258"></a>

## UAbilityTask_VisualizeTargeting::UAbilityTask_VisualizeTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_VisualizeTargeting.cpp, строка 11 · function

```
UAbilityTask_VisualizeTargeting::UAbilityTask_VisualizeTargeting(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-613259"></a>

## UAbilityTask_VisualizeTargeting::VisualizeTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_VisualizeTargeting.cpp, строка 17 · function

```
UAbilityTask_VisualizeTargeting * UAbilityTask_VisualizeTargeting::VisualizeTargeting(UGameplayAbility * OwningAbility,TSubclassOf<AGameplayAbilityTargetActor> InTargetClass,FName TaskInstanceName,float Duration)
```

AST · строки 17–24

```
19 Объявляет — UAbilityTask_VisualizeTargeting* MyObj = NewAbilityTask<UAbilityTask_VisualizeTargeting>(OwningAbility, TaskInstanceName);
20 Записывает в MyObj->TargetClass значение InTargetClass
21 Записывает в MyObj->TargetActor значение NULL
22 Вызывает MyObj->SetDuration(Duration)
23 Возвращает MyObj
```

<a id="sym-613260"></a>

## UAbilityTask_VisualizeTargeting::VisualizeTargetingUsingActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_VisualizeTargeting.cpp, строка 26 · function

```
UAbilityTask_VisualizeTargeting * UAbilityTask_VisualizeTargeting::VisualizeTargetingUsingActor(UGameplayAbility * OwningAbility,AGameplayAbilityTargetActor * InTargetActor,FName TaskInstanceName,float Duration)
```

AST · строки 26–33

```
28 Объявляет — UAbilityTask_VisualizeTargeting* MyObj = NewAbilityTask<UAbilityTask_VisualizeTargeting>(OwningAbility, TaskInstanceName);
29 Записывает в MyObj->TargetClass значение NULL
30 Записывает в MyObj->TargetActor значение InTargetActor
31 Вызывает MyObj->SetDuration(Duration)
32 Возвращает MyObj
```

<a id="sym-613261"></a>

## UAbilityTask_VisualizeTargeting::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_VisualizeTargeting.cpp, строка 35 · function

```
void UAbilityTask_VisualizeTargeting::Activate()
```

AST · строки 35–65

```
38 Если (Ability && (TargetClass == NULL))
40   Если (TargetActor.IsValid())
42     Объявляет — AGameplayAbilityTargetActor* SpawnedActor = TargetActor.Get();
44     Записывает в TargetClass значение SpawnedActor->GetClass()
46     Если (ShouldSpawnTargetActor())
48       Вызывает InitializeTargetActor(SpawnedActor)
49       Вызывает FinalizeTargetActor(SpawnedActor)
51     Иначе
53       Записывает в TargetActor значение NULL
56       Вызывает SpawnedActor->Destroy()
57       Записывает в SpawnedActor значение nullptr
60   Иначе
62     Вызывает EndTask()
```

<a id="sym-613262"></a>

## UAbilityTask_VisualizeTargeting::BeginSpawningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_VisualizeTargeting.cpp, строка 67 · function

```
bool UAbilityTask_VisualizeTargeting::BeginSpawningActor(UGameplayAbility * OwningAbility,TSubclassOf<AGameplayAbilityTargetActor> InTargetClass,AGameplayAbilityTargetActor * & SpawnedActor)
```

AST · строки 67–94

```
69 Записывает в SpawnedActor значение nullptr
71 Если (Ability)
73   Если (ShouldSpawnTargetActor())
75     Объявляет — UClass* Class = *InTargetClass;
76     Если (Class != NULL)
78       Объявляет — UWorld* const World = GEngine->GetWorldFromContextObject(OwningAbility, EGetWorldErrorMode::LogAndReturnNull);
79       Если (World)
81         Записывает в SpawnedActor значение World->SpawnActorDeferred<AGameplayAbilityTargetActor>(Class, FTransform::Identity, NULL, NULL, ESpawnActorCollisionHandlingMethod::AlwaysSpawn)
85     Если (SpawnedActor)
87       Записывает в TargetActor значение SpawnedActor
88       Вызывает InitializeTargetActor(SpawnedActor)
93 Возвращает (SpawnedActor != nullptr)
```

<a id="sym-613263"></a>

## UAbilityTask_VisualizeTargeting::FinishSpawningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_VisualizeTargeting.cpp, строка 96 · function

```
void UAbilityTask_VisualizeTargeting::FinishSpawningActor(UGameplayAbility * OwningAbility,AGameplayAbilityTargetActor * SpawnedActor)
```

AST · строки 96–109

```
98 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
99 Если (SpawnedActor && ASC)
101   Вызывает check(TargetActor == SpawnedActor)
103   Объявляет — const FTransform SpawnTransform = ASC->GetOwner()->GetTransform();
105   Вызывает SpawnedActor->FinishSpawning(SpawnTransform)
107   Вызывает FinalizeTargetActor(SpawnedActor)
```

<a id="sym-613264"></a>

## UAbilityTask_VisualizeTargeting::SetDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_VisualizeTargeting.cpp, строка 111 · function

```
void UAbilityTask_VisualizeTargeting::SetDuration(const float Duration)
```

AST · строки 111–117

```
113 Если (Duration > 0.f)
115   Вызывает GetWorld()->GetTimerManager().SetTimer(TimerHandle_OnTimeElapsed, this, &UAbilityTask_VisualizeTargeting::OnTimeElapsed, Duration, false)
```

<a id="sym-613265"></a>

## UAbilityTask_VisualizeTargeting::ShouldSpawnTargetActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_VisualizeTargeting.cpp, строка 119 · function

```
bool UAbilityTask_VisualizeTargeting::ShouldSpawnTargetActor() const
```

AST · строки 119–133

```
121 Вызывает check(TargetClass)
122 Вызывает check(Ability)
127 Объявляет — const AGameplayAbilityTargetActor* CDO = CastChecked<AGameplayAbilityTargetActor>(TargetClass->GetDefaultObject());
129 Объявляет — const bool bReplicates = CDO->GetIsReplicated();
130 Объявляет — const bool bIsLocallyControlled = Ability->GetCurrentActorInfo()->IsLocallyControlled();
132 Возвращает (bReplicates || bIsLocallyControlled)
```

<a id="sym-613266"></a>

## UAbilityTask_VisualizeTargeting::InitializeTargetActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_VisualizeTargeting.cpp, строка 135 · function

```
void UAbilityTask_VisualizeTargeting::InitializeTargetActor(AGameplayAbilityTargetActor * SpawnedActor) const
```

AST · строки 135–141

```
137 Вызывает check(SpawnedActor)
138 Вызывает check(Ability)
140 Записывает в SpawnedActor->PrimaryPC значение Ability->GetCurrentActorInfo()->PlayerController.Get()
```

<a id="sym-613267"></a>

## UAbilityTask_VisualizeTargeting::FinalizeTargetActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_VisualizeTargeting.cpp, строка 143 · function

```
void UAbilityTask_VisualizeTargeting::FinalizeTargetActor(AGameplayAbilityTargetActor * SpawnedActor) const
```

AST · строки 143–154

```
145 Вызывает check(SpawnedActor)
146 Вызывает check(Ability)
148 Если (UAbilitySystemComponent* ASC = AbilitySystemComponent.Get())
150   Вызывает ASC->SpawnedTargetActors.Push(SpawnedActor)
153 Вызывает SpawnedActor->StartTargeting(Ability)
```

<a id="sym-613268"></a>

## UAbilityTask_VisualizeTargeting::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_VisualizeTargeting.cpp, строка 156 · function

```
void UAbilityTask_VisualizeTargeting::OnDestroy(bool AbilityEnded)
```

AST · строки 156–166

```
158 Если (TargetActor.IsValid())
160   Вызывает TargetActor->Destroy()
163 Вызывает GetWorld()->GetTimerManager().ClearTimer(TimerHandle_OnTimeElapsed)
165 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-613269"></a>

## UAbilityTask_VisualizeTargeting::OnTimeElapsed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_VisualizeTargeting.cpp, строка 168 · function

```
void UAbilityTask_VisualizeTargeting::OnTimeElapsed()
```

AST · строки 168–175

```
170 Если (ShouldBroadcastAbilityTaskDelegates())
172   Вызывает TimeElapsed.Broadcast()
174 Вызывает EndTask()
```

<a id="sym-613270"></a>

## UAbilityTask_WaitAbilityActivate::UAbilityTask_WaitAbilityActivate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAbilityActivate.cpp, строка 10 · function

```
UAbilityTask_WaitAbilityActivate::UAbilityTask_WaitAbilityActivate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в IncludeTriggeredAbilities значение false
```

<a id="sym-613271"></a>

## UAbilityTask_WaitAbilityActivate::WaitForAbilityActivate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAbilityActivate.cpp, строка 16 · function

```
UAbilityTask_WaitAbilityActivate * UAbilityTask_WaitAbilityActivate::WaitForAbilityActivate(UGameplayAbility * OwningAbility,FGameplayTag InWithTag,FGameplayTag InWithoutTag,bool InIncludeTriggeredAbilities,bool InTriggerOnce)
```

AST · строки 16–24

```
18 Объявляет — UAbilityTask_WaitAbilityActivate* MyObj = NewAbilityTask<UAbilityTask_WaitAbilityActivate>(OwningAbility);
19 Записывает в MyObj->WithTag значение InWithTag
20 Записывает в MyObj->WithoutTag значение InWithoutTag
21 Записывает в MyObj->IncludeTriggeredAbilities значение InIncludeTriggeredAbilities
22 Записывает в MyObj->TriggerOnce значение InTriggerOnce
23 Возвращает MyObj
```

<a id="sym-613272"></a>

## UAbilityTask_WaitAbilityActivate::WaitForAbilityActivateWithTagRequirements

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAbilityActivate.cpp, строка 26 · function

```
UAbilityTask_WaitAbilityActivate * UAbilityTask_WaitAbilityActivate::WaitForAbilityActivateWithTagRequirements(UGameplayAbility * OwningAbility,FGameplayTagRequirements TagRequirements,bool InIncludeTriggeredAbilities,bool InTriggerOnce)
```

AST · строки 26–33

```
28 Объявляет — UAbilityTask_WaitAbilityActivate* MyObj = NewAbilityTask<UAbilityTask_WaitAbilityActivate>(OwningAbility);
29 Записывает в MyObj->TagRequirements значение TagRequirements
30 Записывает в MyObj->IncludeTriggeredAbilities значение InIncludeTriggeredAbilities
31 Записывает в MyObj->TriggerOnce значение InTriggerOnce
32 Возвращает MyObj
```

<a id="sym-613273"></a>

## UAbilityTask_WaitAbilityActivate::WaitForAbilityActivate_Query

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAbilityActivate.cpp, строка 35 · function

```
UAbilityTask_WaitAbilityActivate * UAbilityTask_WaitAbilityActivate::WaitForAbilityActivate_Query(UGameplayAbility * OwningAbility,FGameplayTagQuery Query,bool InIncludeTriggeredAbilities,bool InTriggerOnce)
```

AST · строки 35–43

```
37 Объявляет — UAbilityTask_WaitAbilityActivate* MyObj = NewAbilityTask<UAbilityTask_WaitAbilityActivate>(OwningAbility);
38 Записывает в MyObj->Query значение Query
39 Записывает в MyObj->IncludeTriggeredAbilities значение InIncludeTriggeredAbilities
40 Записывает в MyObj->TriggerOnce значение InTriggerOnce
41 Возвращает MyObj
```

<a id="sym-613274"></a>

## UAbilityTask_WaitAbilityActivate::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAbilityActivate.cpp, строка 45 · function

```
void UAbilityTask_WaitAbilityActivate::Activate()
```

AST · строки 45–51

```
47 Если (AbilitySystemComponent.IsValid())
49   Записывает в OnAbilityActivateDelegateHandle значение AbilitySystemComponent->AbilityActivatedCallbacks.AddUObject(this, &UAbilityTask_WaitAbilityActivate::OnAbilityActivate)
```

<a id="sym-613275"></a>

## UAbilityTask_WaitAbilityActivate::OnAbilityActivate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAbilityActivate.cpp, строка 53 · function

```
void UAbilityTask_WaitAbilityActivate::OnAbilityActivate(UGameplayAbility * ActivatedAbility)
```

AST · строки 53–98

```
55 Если (!IncludeTriggeredAbilities && ActivatedAbility->IsTriggered())
57   Завершает вызов без значения
60 Объявляет — const FGameplayTagContainer& AbilityTags = ActivatedAbility->GetAssetTags();
62 Если (TagRequirements.IsEmpty())
64   Если ((WithTag.IsValid() && !AbilityTags.HasTag(WithTag)) || (WithoutTag.IsValid() && AbilityTags.HasTag(WithoutTag)))
68     Завершает вызов без значения
71 Иначе
73   Если (!TagRequirements.RequirementsMet(AbilityTags))
76     Завершает вызов без значения
80 Если (Query.IsEmpty() == false)
82   Если (Query.Matches(AbilityTags) == false)
85     Завершает вызов без значения
89 Если (ShouldBroadcastAbilityTaskDelegates())
91   Вызывает OnActivate.Broadcast(ActivatedAbility)
94 Если (TriggerOnce)
96   Вызывает EndTask()
```

<a id="sym-613276"></a>

## UAbilityTask_WaitAbilityActivate::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAbilityActivate.cpp, строка 100 · function

```
void UAbilityTask_WaitAbilityActivate::OnDestroy(bool AbilityEnded)
```

AST · строки 100–108

```
102 Если (AbilitySystemComponent.IsValid())
104   Вызывает AbilitySystemComponent->AbilityActivatedCallbacks.Remove(OnAbilityActivateDelegateHandle)
107 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-613277"></a>

## UAbilityTask_WaitAbilityCommit::UAbilityTask_WaitAbilityCommit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAbilityCommit.cpp, строка 11 · function

```
UAbilityTask_WaitAbilityCommit::UAbilityTask_WaitAbilityCommit(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-613278"></a>

## UAbilityTask_WaitAbilityCommit::WaitForAbilityCommit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAbilityCommit.cpp, строка 16 · function

```
UAbilityTask_WaitAbilityCommit * UAbilityTask_WaitAbilityCommit::WaitForAbilityCommit(UGameplayAbility * OwningAbility,FGameplayTag InWithTag,FGameplayTag InWithoutTag,bool InTriggerOnce)
```

AST · строки 16–24

```
18 Объявляет — UAbilityTask_WaitAbilityCommit* MyObj = NewAbilityTask<UAbilityTask_WaitAbilityCommit>(OwningAbility);
19 Записывает в MyObj->WithTag значение InWithTag
20 Записывает в MyObj->WithoutTag значение InWithoutTag
21 Записывает в MyObj->TriggerOnce значение InTriggerOnce
23 Возвращает MyObj
```

<a id="sym-613279"></a>

## UAbilityTask_WaitAbilityCommit::WaitForAbilityCommit_Query

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAbilityCommit.cpp, строка 26 · function

```
UAbilityTask_WaitAbilityCommit * UAbilityTask_WaitAbilityCommit::WaitForAbilityCommit_Query(UGameplayAbility * OwningAbility,FGameplayTagQuery Query,bool InTriggerOnce)
```

AST · строки 26–32

```
28 Объявляет — UAbilityTask_WaitAbilityCommit* MyObj = NewAbilityTask<UAbilityTask_WaitAbilityCommit>(OwningAbility);
29 Записывает в MyObj->Query значение Query
30 Записывает в MyObj->TriggerOnce значение InTriggerOnce
31 Возвращает MyObj
```

<a id="sym-613280"></a>

## UAbilityTask_WaitAbilityCommit::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAbilityCommit.cpp, строка 34 · function

```
void UAbilityTask_WaitAbilityCommit::Activate()
```

AST · строки 34–40

```
36 Если (AbilitySystemComponent.IsValid())
38   Записывает в OnAbilityCommitDelegateHandle значение AbilitySystemComponent->AbilityCommittedCallbacks.AddUObject(this, &UAbilityTask_WaitAbilityCommit::OnAbilityCommit)
```

<a id="sym-613281"></a>

## UAbilityTask_WaitAbilityCommit::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAbilityCommit.cpp, строка 42 · function

```
void UAbilityTask_WaitAbilityCommit::OnDestroy(bool AbilityEnded)
```

AST · строки 42–50

```
44 Если (AbilitySystemComponent.IsValid())
46   Вызывает AbilitySystemComponent->AbilityCommittedCallbacks.Remove(OnAbilityCommitDelegateHandle)
49 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-613282"></a>

## UAbilityTask_WaitAbilityCommit::OnAbilityCommit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAbilityCommit.cpp, строка 52 · function

```
void UAbilityTask_WaitAbilityCommit::OnAbilityCommit(UGameplayAbility * ActivatedAbility)
```

AST · строки 52–81

```
54 Объявляет — const FGameplayTagContainer& AbilityTags = ActivatedAbility->GetAssetTags();
56 Если ( (WithTag.IsValid() && !AbilityTags.HasTag(WithTag)) || (WithoutTag.IsValid() && AbilityTags.HasTag(WithoutTag)))
60   Завершает вызов без значения
63 Если (Query.IsEmpty() == false)
65   Если (Query.Matches(AbilityTags) == false)
68     Завершает вызов без значения
72 Если (ShouldBroadcastAbilityTaskDelegates())
74   Вызывает OnCommit.Broadcast(ActivatedAbility)
77 Если (TriggerOnce)
79   Вызывает EndTask()
```

<a id="sym-613283"></a>

## UAbilityTask_WaitAttributeChange::UAbilityTask_WaitAttributeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChange.cpp, строка 12 · function

```
UAbilityTask_WaitAttributeChange::UAbilityTask_WaitAttributeChange(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в bTriggerOnce значение false
```

<a id="sym-613284"></a>

## UAbilityTask_WaitAttributeChange::WaitForAttributeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChange.cpp, строка 18 · function

```
UAbilityTask_WaitAttributeChange * UAbilityTask_WaitAttributeChange::WaitForAttributeChange(UGameplayAbility * OwningAbility,FGameplayAttribute InAttribute,FGameplayTag InWithTag,FGameplayTag InWithoutTag,bool TriggerOnce,AActor * OptionalExternalOwner)
```

AST · строки 18–29

```
20 Объявляет — UAbilityTask_WaitAttributeChange* MyObj = NewAbilityTask<UAbilityTask_WaitAttributeChange>(OwningAbility);
21 Записывает в MyObj->WithTag значение InWithTag
22 Записывает в MyObj->WithoutTag значение InWithoutTag
23 Записывает в MyObj->Attribute значение InAttribute
24 Записывает в MyObj->ComparisonType значение EWaitAttributeChangeComparison::None
25 Записывает в MyObj->bTriggerOnce значение TriggerOnce
26 Записывает в MyObj->ExternalOwner значение OptionalExternalOwner ? UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(OptionalExternalOwner) : nullptr
28 Возвращает MyObj
```

<a id="sym-613285"></a>

## UAbilityTask_WaitAttributeChange::WaitForAttributeChangeWithComparison

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChange.cpp, строка 31 · function

```
UAbilityTask_WaitAttributeChange * UAbilityTask_WaitAttributeChange::WaitForAttributeChangeWithComparison(UGameplayAbility * OwningAbility,FGameplayAttribute InAttribute,FGameplayTag InWithTag,FGameplayTag InWithoutTag,TEnumAsByte<EWaitAttributeChangeComparison::Type> InComparisonType,float InComparisonValue,bool TriggerOnce,AActor * OptionalExternalOwner)
```

AST · строки 31–43

```
33 Объявляет — UAbilityTask_WaitAttributeChange* MyObj = NewAbilityTask<UAbilityTask_WaitAttributeChange>(OwningAbility);
34 Записывает в MyObj->WithTag значение InWithTag
35 Записывает в MyObj->WithoutTag значение InWithoutTag
36 Записывает в MyObj->Attribute значение InAttribute
37 Записывает в MyObj->ComparisonType значение InComparisonType
38 Записывает в MyObj->ComparisonValue значение InComparisonValue
39 Записывает в MyObj->bTriggerOnce значение TriggerOnce
40 Записывает в MyObj->ExternalOwner значение OptionalExternalOwner ? UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(OptionalExternalOwner) : nullptr
42 Возвращает MyObj
```

<a id="sym-613286"></a>

## UAbilityTask_WaitAttributeChange::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChange.cpp, строка 45 · function

```
void UAbilityTask_WaitAttributeChange::Activate()
```

AST · строки 45–51

```
47 Если (UAbilitySystemComponent* ASC = GetFocusedASC())
49   Записывает в OnAttributeChangeDelegateHandle значение ASC->GetGameplayAttributeValueChangeDelegate(Attribute).AddUObject(this, &UAbilityTask_WaitAttributeChange::OnAttributeChange)
```

<a id="sym-613287"></a>

## UAbilityTask_WaitAttributeChange::OnAttributeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChange.cpp, строка 53 · function

```
void UAbilityTask_WaitAttributeChange::OnAttributeChange(const FOnAttributeChangeData & CallbackData)
```

AST · строки 53–112

```
55 Объявляет — float NewValue = CallbackData.NewValue;
56 Объявляет — const FGameplayEffectModCallbackData* Data = CallbackData.GEModData;
58 Если (Data == nullptr)
62   Если (WithTag.IsValid())
64     Завершает вызов без значения
67 Иначе
69   Если ((WithTag.IsValid() && !Data->EffectSpec.CapturedSourceTags.GetAggregatedTags()->HasTag(WithTag)) || (WithoutTag.IsValid() && Data->EffectSpec.CapturedSourceTags.GetAggregatedTags()->HasTag(WithoutTag)))
73     Завершает вызов без значения
77 Объявляет — bool PassedComparison = true;
78 Выбор ветви — switch (ComparisonType)
80   Ветка EWaitAttributeChangeComparison::ExactlyEqualTo
81     Записывает в PassedComparison значение (NewValue == ComparisonValue)
82     Выходит из ближайшего цикла или switch — break;
83   Ветка EWaitAttributeChangeComparison::GreaterThan
84     Записывает в PassedComparison значение (NewValue > ComparisonValue)
85     Выходит из ближайшего цикла или switch — break;
86   Ветка EWaitAttributeChangeComparison::GreaterThanOrEqualTo
87     Записывает в PassedComparison значение (NewValue >= ComparisonValue)
88     Выходит из ближайшего цикла или switch — break;
89   Ветка EWaitAttributeChangeComparison::LessThan
90     Записывает в PassedComparison значение (NewValue < ComparisonValue)
91     Выходит из ближайшего цикла или switch — break;
92   Ветка EWaitAttributeChangeComparison::LessThanOrEqualTo
93     Записывает в PassedComparison значение (NewValue <= ComparisonValue)
94     Выходит из ближайшего цикла или switch — break;
95   Ветка EWaitAttributeChangeComparison::NotEqualTo
96     Записывает в PassedComparison значение (NewValue != ComparisonValue)
97     Выходит из ближайшего цикла или switch — break;
98   Ветка default
99     Выходит из ближайшего цикла или switch — break;
101 Если (PassedComparison)
103   Если (ShouldBroadcastAbilityTaskDelegates())
105     Вызывает OnChange.Broadcast()
107   Если (bTriggerOnce)
109     Вызывает EndTask()
```

<a id="sym-613288"></a>

## UAbilityTask_WaitAttributeChange::GetFocusedASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChange.cpp, строка 114 · function

```
UAbilitySystemComponent * UAbilityTask_WaitAttributeChange::GetFocusedASC()
```

AST · строки 114–117

```
116 Возвращает ExternalOwner ? ToRawPtr(ExternalOwner) : AbilitySystemComponent.Get()
```

<a id="sym-613289"></a>

## UAbilityTask_WaitAttributeChange::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChange.cpp, строка 119 · function

```
void UAbilityTask_WaitAttributeChange::OnDestroy(bool AbilityEnded)
```

AST · строки 119–127

```
121 Если (UAbilitySystemComponent* ASC = GetFocusedASC())
123   Вызывает ASC->GetGameplayAttributeValueChangeDelegate(Attribute).Remove(OnAttributeChangeDelegateHandle)
126 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-613290"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::UAbilityTask_WaitAttributeChangeRatioThreshold

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.cpp, строка 12 · function

```
UAbilityTask_WaitAttributeChangeRatioThreshold::UAbilityTask_WaitAttributeChangeRatioThreshold(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–19

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в bTriggerOnce значение false
16 Записывает в bMatchedComparisonLastAttributeChange значение false
17 Записывает в LastAttributeNumeratorValue значение 1.f
18 Записывает в LastAttributeDenominatorValue значение 1.f
```

<a id="sym-613291"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::WaitForAttributeChangeRatioThreshold

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.cpp, строка 21 · function

```
UAbilityTask_WaitAttributeChangeRatioThreshold * UAbilityTask_WaitAttributeChangeRatioThreshold::WaitForAttributeChangeRatioThreshold(UGameplayAbility * OwningAbility,FGameplayAttribute AttributeNumerator,FGameplayAttribute AttributeDenominator,TEnumAsByte<EWaitAttributeChangeComparison::Type> ComparisonType,float ComparisonValue,bool bTriggerOnce,AActor * OptionalExternalOwner)
```

AST · строки 21–32

```
23 Объявляет — UAbilityTask_WaitAttributeChangeRatioThreshold* MyTask = NewAbilityTask<UAbilityTask_WaitAttributeChangeRatioThreshold>(OwningAbility);
24 Записывает в MyTask->AttributeNumerator значение AttributeNumerator
25 Записывает в MyTask->AttributeDenominator значение AttributeDenominator
26 Записывает в MyTask->ComparisonType значение ComparisonType
27 Записывает в MyTask->ComparisonValue значение ComparisonValue
28 Записывает в MyTask->bTriggerOnce значение bTriggerOnce
29 Записывает в MyTask->ExternalOwner значение OptionalExternalOwner ? UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(OptionalExternalOwner) : nullptr
31 Возвращает MyTask
```

<a id="sym-613292"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.cpp, строка 34 · function

```
void UAbilityTask_WaitAttributeChangeRatioThreshold::Activate()
```

AST · строки 34–51

```
36 Если (UAbilitySystemComponent* ASC = GetFocusedASC())
38   Записывает в LastAttributeNumeratorValue значение ASC->GetNumericAttribute(AttributeNumerator)
39   Записывает в LastAttributeDenominatorValue значение ASC->GetNumericAttribute(AttributeDenominator)
40   Записывает в bMatchedComparisonLastAttributeChange значение DoesValuePassComparison(LastAttributeNumeratorValue, LastAttributeDenominatorValue)
43   Если (ShouldBroadcastAbilityTaskDelegates())
45     Вызывает OnChange.Broadcast(bMatchedComparisonLastAttributeChange, LastAttributeDenominatorValue != 0.f ? LastAttributeNumeratorValue/LastAttributeDenominatorValue : 0.f)
48   Записывает в OnNumeratorAttributeChangeDelegateHandle значение ASC->GetGameplayAttributeValueChangeDelegate(AttributeNumerator).AddUObject(this, &UAbilityTask_WaitAttributeChangeRatioThreshold::OnNumeratorAttributeChange)
49   Записывает в OnDenominatorAttributeChangeDelegateHandle значение ASC->GetGameplayAttributeValueChangeDelegate(AttributeDenominator).AddUObject(this, &UAbilityTask_WaitAttributeChangeRatioThreshold::OnDenominatorAttributeChange)
```

<a id="sym-613293"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::GetFocusedASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.cpp, строка 53 · function

```
UAbilitySystemComponent * UAbilityTask_WaitAttributeChangeRatioThreshold::GetFocusedASC()
```

AST · строки 53–56

```
55 Возвращает ExternalOwner ? ToRawPtr(ExternalOwner) : AbilitySystemComponent.Get()
```

<a id="sym-613294"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::OnAttributeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.cpp, строка 58 · function

```
void UAbilityTask_WaitAttributeChangeRatioThreshold::OnAttributeChange()
```

AST · строки 58–67

```
60 Объявляет — UWorld* World = GetWorld();
61 Если (World && !CheckAttributeTimer.IsValid())
65   Вызывает World->GetTimerManager().SetTimer(CheckAttributeTimer, this, &UAbilityTask_WaitAttributeChangeRatioThreshold::OnRatioChange, 0.001f, false)
```

<a id="sym-613295"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::OnRatioChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.cpp, строка 69 · function

```
void UAbilityTask_WaitAttributeChangeRatioThreshold::OnRatioChange()
```

AST · строки 69–86

```
71 Вызывает CheckAttributeTimer.Invalidate()
73 Объявляет — bool bPassedComparison = DoesValuePassComparison(LastAttributeNumeratorValue, LastAttributeDenominatorValue);
74 Если (bPassedComparison != bMatchedComparisonLastAttributeChange)
76   Записывает в bMatchedComparisonLastAttributeChange значение bPassedComparison
77   Если (ShouldBroadcastAbilityTaskDelegates())
79     Вызывает OnChange.Broadcast(bMatchedComparisonLastAttributeChange, LastAttributeDenominatorValue != 0.f ? LastAttributeNumeratorValue/LastAttributeDenominatorValue : 0.f)
81   Если (bTriggerOnce)
83     Вызывает EndTask()
```

<a id="sym-613296"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::OnNumeratorAttributeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.cpp, строка 88 · function

```
void UAbilityTask_WaitAttributeChangeRatioThreshold::OnNumeratorAttributeChange(const FOnAttributeChangeData & CallbackData)
```

AST · строки 88–92

```
90 Записывает в LastAttributeNumeratorValue значение CallbackData.NewValue
91 Вызывает OnAttributeChange()
```

<a id="sym-613297"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::OnDenominatorAttributeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.cpp, строка 94 · function

```
void UAbilityTask_WaitAttributeChangeRatioThreshold::OnDenominatorAttributeChange(const FOnAttributeChangeData & CallbackData)
```

AST · строки 94–98

```
96 Записывает в LastAttributeDenominatorValue значение CallbackData.NewValue
97 Вызывает OnAttributeChange()
```

<a id="sym-613298"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::DoesValuePassComparison

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.cpp, строка 100 · function

```
bool UAbilityTask_WaitAttributeChangeRatioThreshold::DoesValuePassComparison(float ValueNumerator,float ValueDenominator) const
```

AST · строки 100–133

```
102 Если (ValueDenominator == 0.f)
104   Возвращает bMatchedComparisonLastAttributeChange
107 Объявляет — const float CurrentRatio = ValueNumerator / ValueDenominator;
108 Объявляет — bool bPassedComparison = true;
109 Выбор ветви — switch (ComparisonType)
111   Ветка EWaitAttributeChangeComparison::ExactlyEqualTo
112     Записывает в bPassedComparison значение (CurrentRatio == ComparisonValue)
113     Выходит из ближайшего цикла или switch — break;
114   Ветка EWaitAttributeChangeComparison::GreaterThan
115     Записывает в bPassedComparison значение (CurrentRatio > ComparisonValue)
116     Выходит из ближайшего цикла или switch — break;
117   Ветка EWaitAttributeChangeComparison::GreaterThanOrEqualTo
118     Записывает в bPassedComparison значение (CurrentRatio >= ComparisonValue)
119     Выходит из ближайшего цикла или switch — break;
120   Ветка EWaitAttributeChangeComparison::LessThan
121     Записывает в bPassedComparison значение (CurrentRatio < ComparisonValue)
122     Выходит из ближайшего цикла или switch — break;
123   Ветка EWaitAttributeChangeComparison::LessThanOrEqualTo
124     Записывает в bPassedComparison значение (CurrentRatio <= ComparisonValue)
125     Выходит из ближайшего цикла или switch — break;
126   Ветка EWaitAttributeChangeComparison::NotEqualTo
127     Записывает в bPassedComparison значение (CurrentRatio != ComparisonValue)
128     Выходит из ближайшего цикла или switch — break;
129   Ветка default
130     Выходит из ближайшего цикла или switch — break;
132 Возвращает bPassedComparison
```

<a id="sym-613299"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.cpp, строка 135 · function

```
void UAbilityTask_WaitAttributeChangeRatioThreshold::OnDestroy(bool AbilityEnded)
```

AST · строки 135–144

```
137 Если (UAbilitySystemComponent* ASC = GetFocusedASC())
139   Вызывает ASC->GetGameplayAttributeValueChangeDelegate(AttributeNumerator).Remove(OnNumeratorAttributeChangeDelegateHandle)
140   Вызывает ASC->GetGameplayAttributeValueChangeDelegate(AttributeDenominator).Remove(OnDenominatorAttributeChangeDelegateHandle)
143 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-613300"></a>

## UAbilityTask_WaitAttributeChangeThreshold::UAbilityTask_WaitAttributeChangeThreshold

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeThreshold.cpp, строка 11 · function

```
UAbilityTask_WaitAttributeChangeThreshold::UAbilityTask_WaitAttributeChangeThreshold(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–16

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в bTriggerOnce значение false
15 Записывает в bMatchedComparisonLastAttributeChange значение false
```

<a id="sym-613301"></a>

## UAbilityTask_WaitAttributeChangeThreshold::WaitForAttributeChangeThreshold

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeThreshold.cpp, строка 18 · function

```
UAbilityTask_WaitAttributeChangeThreshold * UAbilityTask_WaitAttributeChangeThreshold::WaitForAttributeChangeThreshold(UGameplayAbility * OwningAbility,FGameplayAttribute Attribute,TEnumAsByte<EWaitAttributeChangeComparison::Type> ComparisonType,float ComparisonValue,bool bTriggerOnce,AActor * OptionalExternalOwner)
```

AST · строки 18–28

```
20 Объявляет — UAbilityTask_WaitAttributeChangeThreshold* MyTask = NewAbilityTask<UAbilityTask_WaitAttributeChangeThreshold>(OwningAbility);
21 Записывает в MyTask->Attribute значение Attribute
22 Записывает в MyTask->ComparisonType значение ComparisonType
23 Записывает в MyTask->ComparisonValue значение ComparisonValue
24 Записывает в MyTask->bTriggerOnce значение bTriggerOnce
25 Записывает в MyTask->ExternalOwner значение OptionalExternalOwner ? UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(OptionalExternalOwner) : nullptr
27 Возвращает MyTask
```

<a id="sym-613302"></a>

## UAbilityTask_WaitAttributeChangeThreshold::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeThreshold.cpp, строка 30 · function

```
void UAbilityTask_WaitAttributeChangeThreshold::Activate()
```

AST · строки 30–45

```
32 Если (UAbilitySystemComponent* ASC = GetFocusedASC())
34   Объявляет — const float CurrentValue = ASC->GetNumericAttribute(Attribute);
35   Записывает в bMatchedComparisonLastAttributeChange значение DoesValuePassComparison(CurrentValue)
38   Если (ShouldBroadcastAbilityTaskDelegates())
40     Вызывает OnChange.Broadcast(bMatchedComparisonLastAttributeChange, CurrentValue)
43   Записывает в OnAttributeChangeDelegateHandle значение ASC->GetGameplayAttributeValueChangeDelegate(Attribute).AddUObject(this, &UAbilityTask_WaitAttributeChangeThreshold::OnAttributeChange)
```

<a id="sym-613303"></a>

## UAbilityTask_WaitAttributeChangeThreshold::OnAttributeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeThreshold.cpp, строка 47 · function

```
void UAbilityTask_WaitAttributeChangeThreshold::OnAttributeChange(const FOnAttributeChangeData & CallbackData)
```

AST · строки 47–64

```
49 Объявляет — float NewValue = CallbackData.NewValue;
51 Объявляет — bool bPassedComparison = DoesValuePassComparison(NewValue);
52 Если (bPassedComparison != bMatchedComparisonLastAttributeChange)
54   Записывает в bMatchedComparisonLastAttributeChange значение bPassedComparison
55   Если (ShouldBroadcastAbilityTaskDelegates())
57     Вызывает OnChange.Broadcast(bPassedComparison, NewValue)
59   Если (bTriggerOnce)
61     Вызывает EndTask()
```

<a id="sym-613304"></a>

## UAbilityTask_WaitAttributeChangeThreshold::DoesValuePassComparison

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeThreshold.cpp, строка 66 · function

```
bool UAbilityTask_WaitAttributeChangeThreshold::DoesValuePassComparison(float Value) const
```

AST · строки 66–93

```
68 Объявляет — bool bPassedComparison = true;
69 Выбор ветви — switch (ComparisonType)
71   Ветка EWaitAttributeChangeComparison::ExactlyEqualTo
72     Записывает в bPassedComparison значение (Value == ComparisonValue)
73     Выходит из ближайшего цикла или switch — break;
74   Ветка EWaitAttributeChangeComparison::GreaterThan
75     Записывает в bPassedComparison значение (Value > ComparisonValue)
76     Выходит из ближайшего цикла или switch — break;
77   Ветка EWaitAttributeChangeComparison::GreaterThanOrEqualTo
78     Записывает в bPassedComparison значение (Value >= ComparisonValue)
79     Выходит из ближайшего цикла или switch — break;
80   Ветка EWaitAttributeChangeComparison::LessThan
81     Записывает в bPassedComparison значение (Value < ComparisonValue)
82     Выходит из ближайшего цикла или switch — break;
83   Ветка EWaitAttributeChangeComparison::LessThanOrEqualTo
84     Записывает в bPassedComparison значение (Value <= ComparisonValue)
85     Выходит из ближайшего цикла или switch — break;
86   Ветка EWaitAttributeChangeComparison::NotEqualTo
87     Записывает в bPassedComparison значение (Value != ComparisonValue)
88     Выходит из ближайшего цикла или switch — break;
89   Ветка default
90     Выходит из ближайшего цикла или switch — break;
92 Возвращает bPassedComparison
```

<a id="sym-613305"></a>

## UAbilityTask_WaitAttributeChangeThreshold::GetFocusedASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeThreshold.cpp, строка 95 · function

```
UAbilitySystemComponent * UAbilityTask_WaitAttributeChangeThreshold::GetFocusedASC()
```

AST · строки 95–98

```
97 Возвращает ExternalOwner ? ToRawPtr(ExternalOwner) : AbilitySystemComponent.Get()
```

<a id="sym-613306"></a>

## UAbilityTask_WaitAttributeChangeThreshold::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitAttributeChangeThreshold.cpp, строка 100 · function

```
void UAbilityTask_WaitAttributeChangeThreshold::OnDestroy(bool AbilityEnded)
```

AST · строки 100–108

```
102 Если (UAbilitySystemComponent* ASC = GetFocusedASC())
104   Вызывает ASC->GetGameplayAttributeValueChangeDelegate(Attribute).Remove(OnAttributeChangeDelegateHandle)
107 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-613307"></a>

## UAbilityTask_WaitCancel::UAbilityTask_WaitCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitCancel.cpp, строка 10 · function

```
UAbilityTask_WaitCancel::UAbilityTask_WaitCancel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–15

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в RegisteredCallbacks значение false
```

<a id="sym-613308"></a>

## UAbilityTask_WaitCancel::OnCancelCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitCancel.cpp, строка 17 · function

```
void UAbilityTask_WaitCancel::OnCancelCallback()
```

AST · строки 17–28

```
19 Если (AbilitySystemComponent.IsValid())
21   Вызывает AbilitySystemComponent->ConsumeGenericReplicatedEvent(EAbilityGenericReplicatedEvent::GenericCancel, GetAbilitySpecHandle(), GetActivationPredictionKey())
22   Если (ShouldBroadcastAbilityTaskDelegates())
24     Вызывает OnCancel.Broadcast()
26   Вызывает EndTask()
```

<a id="sym-613309"></a>

## UAbilityTask_WaitCancel::OnLocalCancelCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitCancel.cpp, строка 30 · function

```
void UAbilityTask_WaitCancel::OnLocalCancelCallback()
```

AST · строки 30–39

```
32 Объявляет — FScopedPredictionWindow ScopedPrediction(AbilitySystemComponent.Get(), IsPredictingClient());
34 Если (AbilitySystemComponent.IsValid() && IsPredictingClient())
36   Вызывает AbilitySystemComponent->ServerSetReplicatedEvent(EAbilityGenericReplicatedEvent::GenericCancel, GetAbilitySpecHandle(), GetActivationPredictionKey() ,AbilitySystemComponent->ScopedPredictionKey)
38 Вызывает OnCancelCallback()
```

<a id="sym-613310"></a>

## UAbilityTask_WaitCancel::WaitCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitCancel.cpp, строка 41 · function

```
UAbilityTask_WaitCancel * UAbilityTask_WaitCancel::WaitCancel(UGameplayAbility * OwningAbility)
```

AST · строки 41–44

```
43 Возвращает NewAbilityTask<UAbilityTask_WaitCancel>(OwningAbility)
```

<a id="sym-613311"></a>

## UAbilityTask_WaitCancel::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitCancel.cpp, строка 46 · function

```
void UAbilityTask_WaitCancel::Activate()
```

AST · строки 46–69

```
48 Если (AbilitySystemComponent.IsValid())
50   Объявляет — const FGameplayAbilityActorInfo* Info = Ability->GetCurrentActorInfo();
53   Если (Info->IsLocallyControlled())
56     Вызывает AbilitySystemComponent->GenericLocalCancelCallbacks.AddDynamic(this, &UAbilityTask_WaitCancel::OnLocalCancelCallback)
58     Записывает в RegisteredCallbacks значение true
60   Иначе
62     Если (CallOrAddReplicatedDelegate(EAbilityGenericReplicatedEvent::GenericCancel, FSimpleMulticastDelegate::FDelegate::CreateUObject(this, &UAbilityTask_WaitCancel::OnCancelCallback)) )
65       Завершает вызов без значения
```

<a id="sym-613312"></a>

## UAbilityTask_WaitCancel::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitCancel.cpp, строка 71 · function

```
void UAbilityTask_WaitCancel::OnDestroy(bool AbilityEnding)
```

AST · строки 71–79

```
73 Если (RegisteredCallbacks && AbilitySystemComponent.IsValid())
75   Вызывает AbilitySystemComponent->GenericLocalCancelCallbacks.RemoveDynamic(this, &UAbilityTask_WaitCancel::OnLocalCancelCallback)
78 Вызывает Super::OnDestroy(AbilityEnding)
```

<a id="sym-613313"></a>

## UAbilityTask_WaitConfirm::UAbilityTask_WaitConfirm

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitConfirm.cpp, строка 7 · function

```
UAbilityTask_WaitConfirm::UAbilityTask_WaitConfirm(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в RegisteredCallback значение false
```

<a id="sym-613314"></a>

## UAbilityTask_WaitConfirm::OnConfirmCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitConfirm.cpp, строка 13 · function

```
void UAbilityTask_WaitConfirm::OnConfirmCallback(UGameplayAbility * InAbility)
```

AST · строки 13–23

```
15 Вызывает ABILITYTASK_MSG("OnConfirmCallback")
16 Если (ShouldBroadcastAbilityTaskDelegates())
18   Вызывает OnConfirm.Broadcast()
22 Вызывает EndTask()
```

<a id="sym-613315"></a>

## UAbilityTask_WaitConfirm::WaitConfirm

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitConfirm.cpp, строка 25 · function

```
UAbilityTask_WaitConfirm * UAbilityTask_WaitConfirm::WaitConfirm(class UGameplayAbility * OwningAbility)
```

AST · строки 25–28

```
27 Возвращает NewAbilityTask<UAbilityTask_WaitConfirm>(OwningAbility)
```

<a id="sym-613316"></a>

## UAbilityTask_WaitConfirm::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitConfirm.cpp, строка 30 · function

```
void UAbilityTask_WaitConfirm::Activate()
```

AST · строки 30–47

```
32 Если (Ability)
34   Если (Ability->GetCurrentActivationInfo().ActivationMode == EGameplayAbilityActivationMode::Predicting)
38     Записывает в OnConfirmCallbackDelegateHandle значение Ability->OnConfirmDelegate.AddUObject(this, &UAbilityTask_WaitConfirm::OnConfirmCallback)
39     Записывает в RegisteredCallback значение true
41   Иначе
44     Вызывает OnConfirmCallback(Ability)
```

<a id="sym-613317"></a>

## UAbilityTask_WaitConfirm::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitConfirm.cpp, строка 49 · function

```
void UAbilityTask_WaitConfirm::OnDestroy(bool AbilityEnded)
```

AST · строки 49–57

```
51 Если (RegisteredCallback && Ability)
53   Вызывает Ability->OnConfirmDelegate.Remove(OnConfirmCallbackDelegateHandle)
56 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-613318"></a>

## UAbilityTask_WaitConfirmCancel::UAbilityTask_WaitConfirmCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitConfirmCancel.cpp, строка 10 · function

```
UAbilityTask_WaitConfirmCancel::UAbilityTask_WaitConfirmCancel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–15

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в RegisteredCallbacks значение false
```

<a id="sym-613319"></a>

## UAbilityTask_WaitConfirmCancel::OnConfirmCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitConfirmCancel.cpp, строка 17 · function

```
void UAbilityTask_WaitConfirmCancel::OnConfirmCallback()
```

AST · строки 17–29

```
20 Если (AbilitySystemComponent.IsValid())
22   Вызывает AbilitySystemComponent->ConsumeGenericReplicatedEvent(EAbilityGenericReplicatedEvent::GenericConfirm, GetAbilitySpecHandle(), GetActivationPredictionKey())
23   Если (ShouldBroadcastAbilityTaskDelegates())
25     Вызывает OnConfirm.Broadcast()
27   Вызывает EndTask()
```

<a id="sym-613320"></a>

## UAbilityTask_WaitConfirmCancel::OnCancelCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitConfirmCancel.cpp, строка 31 · function

```
void UAbilityTask_WaitConfirmCancel::OnCancelCallback()
```

AST · строки 31–42

```
33 Если (AbilitySystemComponent.IsValid())
35   Вызывает AbilitySystemComponent->ConsumeGenericReplicatedEvent(EAbilityGenericReplicatedEvent::GenericCancel, GetAbilitySpecHandle(), GetActivationPredictionKey())
36   Если (ShouldBroadcastAbilityTaskDelegates())
38     Вызывает OnCancel.Broadcast()
40   Вызывает EndTask()
```

<a id="sym-613321"></a>

## UAbilityTask_WaitConfirmCancel::OnLocalConfirmCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitConfirmCancel.cpp, строка 44 · function

```
void UAbilityTask_WaitConfirmCancel::OnLocalConfirmCallback()
```

AST · строки 44–53

```
46 Объявляет — FScopedPredictionWindow ScopedPrediction(AbilitySystemComponent.Get(), IsPredictingClient());
48 Если (AbilitySystemComponent.IsValid() && IsPredictingClient())
50   Вызывает AbilitySystemComponent->ServerSetReplicatedEvent(EAbilityGenericReplicatedEvent::GenericConfirm, GetAbilitySpecHandle(), GetActivationPredictionKey() ,AbilitySystemComponent->ScopedPredictionKey)
52 Вызывает OnConfirmCallback()
```

<a id="sym-613322"></a>

## UAbilityTask_WaitConfirmCancel::OnLocalCancelCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitConfirmCancel.cpp, строка 55 · function

```
void UAbilityTask_WaitConfirmCancel::OnLocalCancelCallback()
```

AST · строки 55–64

```
57 Объявляет — FScopedPredictionWindow ScopedPrediction(AbilitySystemComponent.Get(), IsPredictingClient());
59 Если (AbilitySystemComponent.IsValid() && IsPredictingClient())
61   Вызывает AbilitySystemComponent->ServerSetReplicatedEvent(EAbilityGenericReplicatedEvent::GenericCancel, GetAbilitySpecHandle(), GetActivationPredictionKey() ,AbilitySystemComponent->ScopedPredictionKey)
63 Вызывает OnCancelCallback()
```

<a id="sym-613323"></a>

## UAbilityTask_WaitConfirmCancel::WaitConfirmCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitConfirmCancel.cpp, строка 66 · function

```
UAbilityTask_WaitConfirmCancel * UAbilityTask_WaitConfirmCancel::WaitConfirmCancel(UGameplayAbility * OwningAbility)
```

AST · строки 66–69

```
68 Возвращает NewAbilityTask<UAbilityTask_WaitConfirmCancel>(OwningAbility)
```

<a id="sym-613324"></a>

## UAbilityTask_WaitConfirmCancel::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitConfirmCancel.cpp, строка 71 · function

```
void UAbilityTask_WaitConfirmCancel::Activate()
```

AST · строки 71–102

```
73 Если (AbilitySystemComponent.IsValid() && Ability)
75   Объявляет — const FGameplayAbilityActorInfo* Info = Ability->GetCurrentActorInfo();
78   Если (Info->IsLocallyControlled())
81     Вызывает AbilitySystemComponent->GenericLocalConfirmCallbacks.AddDynamic(this, &UAbilityTask_WaitConfirmCancel::OnLocalConfirmCallback)
82     Вызывает AbilitySystemComponent->GenericLocalCancelCallbacks.AddDynamic(this, &UAbilityTask_WaitConfirmCancel::OnLocalCancelCallback)
84     Вызывает Ability->OnWaitingForConfirmInputBegin()
86     Записывает в RegisteredCallbacks значение true
88   Иначе
90     Если (CallOrAddReplicatedDelegate(EAbilityGenericReplicatedEvent::GenericConfirm, FSimpleMulticastDelegate::FDelegate::CreateUObject(this, &UAbilityTask_WaitConfirmCancel::OnConfirmCallback)) )
93       Завершает вызов без значения
95     Если (CallOrAddReplicatedDelegate(EAbilityGenericReplicatedEvent::GenericCancel, FSimpleMulticastDelegate::FDelegate::CreateUObject(this, &UAbilityTask_WaitConfirmCancel::OnCancelCallback)) )
98       Завершает вызов без значения
```

<a id="sym-613325"></a>

## UAbilityTask_WaitConfirmCancel::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitConfirmCancel.cpp, строка 104 · function

```
void UAbilityTask_WaitConfirmCancel::OnDestroy(bool AbilityEnding)
```

AST · строки 104–118

```
106 Если (RegisteredCallbacks && AbilitySystemComponent.IsValid())
108   Вызывает AbilitySystemComponent->GenericLocalConfirmCallbacks.RemoveDynamic(this, &UAbilityTask_WaitConfirmCancel::OnLocalConfirmCallback)
109   Вызывает AbilitySystemComponent->GenericLocalCancelCallbacks.RemoveDynamic(this, &UAbilityTask_WaitConfirmCancel::OnLocalCancelCallback)
111   Если (Ability)
113     Вызывает Ability->OnWaitingForConfirmInputEnd()
117 Вызывает Super::OnDestroy(AbilityEnding)
```

<a id="sym-613326"></a>

## UAbilityTask_WaitDelay::UAbilityTask_WaitDelay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitDelay.cpp, строка 10 · function

```
UAbilityTask_WaitDelay::UAbilityTask_WaitDelay(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–15

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в Time значение 0.f
14 Записывает в TimeStarted значение 0.f
```

<a id="sym-613327"></a>

## UAbilityTask_WaitDelay::WaitDelay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitDelay.cpp, строка 17 · function

```
UAbilityTask_WaitDelay * UAbilityTask_WaitDelay::WaitDelay(UGameplayAbility * OwningAbility,float Time)
```

AST · строки 17–24

```
19 Вызывает UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Duration(Time)
21 Объявляет — UAbilityTask_WaitDelay* MyObj = NewAbilityTask<UAbilityTask_WaitDelay>(OwningAbility);
22 Записывает в MyObj->Time значение Time
23 Возвращает MyObj
```

<a id="sym-613328"></a>

## UAbilityTask_WaitDelay::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitDelay.cpp, строка 26 · function

```
void UAbilityTask_WaitDelay::Activate()
```

AST · строки 26–41

```
28 Объявляет — UWorld* World = GetWorld();
29 Записывает в TimeStarted значение World->GetTimeSeconds()
31 Если (Time <= 0.0f)
33   Вызывает World->GetTimerManager().SetTimerForNextTick(this, &UAbilityTask_WaitDelay::OnTimeFinish)
35 Иначе
38   Объявляет — FTimerHandle TimerHandle;
39   Вызывает World->GetTimerManager().SetTimer(TimerHandle, this, &UAbilityTask_WaitDelay::OnTimeFinish, Time, false)
```

<a id="sym-613329"></a>

## UAbilityTask_WaitDelay::OnTimeFinish

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitDelay.cpp, строка 43 · function

```
void UAbilityTask_WaitDelay::OnTimeFinish()
```

AST · строки 43–50

```
45 Если (ShouldBroadcastAbilityTaskDelegates())
47   Вызывает OnFinish.Broadcast()
49 Вызывает EndTask()
```

<a id="sym-613330"></a>

## UAbilityTask_WaitDelay::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitDelay.cpp, строка 52 · function

```
FString UAbilityTask_WaitDelay::GetDebugString() const
```

AST · строки 52–63

```
54 Если (UWorld* World = GetWorld())
56   Объявляет — const float TimeLeft = Time - World->TimeSince(TimeStarted);
57   Возвращает FString::Printf(TEXT("WaitDelay. Time: %.2f. TimeLeft: %.2f"), Time, TimeLeft)
59 Иначе
61   Возвращает FString::Printf(TEXT("WaitDelay. Time: %.2f. Time Started: %.2f"), Time, TimeStarted)
```

<a id="sym-613331"></a>

## UAbilityTask_WaitGameplayEffectApplied::UAbilityTask_WaitGameplayEffectApplied

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.cpp, строка 10 · function

```
UAbilityTask_WaitGameplayEffectApplied::UAbilityTask_WaitGameplayEffectApplied(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-613332"></a>

## UAbilityTask_WaitGameplayEffectApplied::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.cpp, строка 15 · function

```
void UAbilityTask_WaitGameplayEffectApplied::Activate()
```

AST · строки 15–21

```
17 Если (GetASC())
19   Вызывает RegisterDelegate()
```

<a id="sym-613333"></a>

## UAbilityTask_WaitGameplayEffectApplied::OnApplyGameplayEffectCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.cpp, строка 23 · function

```
void UAbilityTask_WaitGameplayEffectApplied::OnApplyGameplayEffectCallback(UAbilitySystemComponent * Target,const FGameplayEffectSpec & SpecApplied,FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 23–113

```
25 Объявляет — bool PassedComparison = false;
27 Объявляет — AActor* AvatarActor = Target ? Target->GetAvatarActor_Direct() : nullptr;
29 Если (!Filter.FilterPassesForActor(AvatarActor))
31   Завершает вызов без значения
35 Если (!SourceTagRequirements.RequirementsMet(*SpecApplied.CapturedSourceTags.GetAggregatedTags()))
37   Вызывает ABILITY_LOG(Verbose, TEXT("WaitGameplayEffectApplied in Ability '%s': Not triggering for Applied Spec: %s, SourceTagRequirements not passed: %s"), *GetNameSafe(Ability), *SpecApplied.ToSimpleString(), *SourceTagRequirements.ToString())
38   Завершает вызов без значения
41 Если (!TargetTagRequirements.RequirementsMet(*SpecApplied.CapturedTargetTags.GetAggregatedTags()))
43   Вызывает ABILITY_LOG(Verbose, TEXT("WaitGameplayEffectApplied in Ability '%s': Not triggering for Applied Spec: %s, TargetTagRequirements not passed: %s"), *GetNameSafe(Ability), *SpecApplied.ToSimpleString(), *TargetTagRequirements.ToString())
44   Завершает вызов без значения
47 Объявляет — FGameplayTagContainer AllAssetTags;
48 Вызывает SpecApplied.GetAllAssetTags(AllAssetTags)
49 Если (!AssetTagRequirements.RequirementsMet(AllAssetTags))
51   Вызывает ABILITY_LOG(Verbose, TEXT("WaitGameplayEffectApplied in Ability '%s': Not triggering for Applied Spec: %s, AssetTagRequirements not passed: %s"), *GetNameSafe(Ability), *SpecApplied.ToSimpleString(), *AssetTagRequirements.ToString())
52   Завершает вызов без значения
55 Объявляет — FGameplayTagContainer AllGrantedTags;
56 Вызывает SpecApplied.GetAllGrantedTags(AllGrantedTags)
57 Если (!GrantedTagRequirements.RequirementsMet(AllGrantedTags))
59   Вызывает ABILITY_LOG(Verbose, TEXT("WaitGameplayEffectApplied in Ability '%s': Not triggering for Applied Spec: %s, GrantedTagRequirements not passed: %s"), *GetNameSafe(Ability), *SpecApplied.ToSimpleString(), *GrantedTagRequirements.ToString())
60   Завершает вызов без значения
64 Если (!SourceTagQuery.IsEmpty() && !SourceTagQuery.Matches(*SpecApplied.CapturedSourceTags.GetAggregatedTags()))
66   Вызывает ABILITY_LOG(Verbose, TEXT("WaitGameplayEffectApplied in Ability '%s': Not triggering for Applied Spec: %s, SourceTagQuery not passed: %s"), *GetNameSafe(Ability), *SpecApplied.ToSimpleString(), *SourceTagQuery.GetDescription())
67   Завершает вызов без значения
70 Если (!TargetTagQuery.IsEmpty() && !TargetTagQuery.Matches(*SpecApplied.CapturedTargetTags.GetAggregatedTags()))
72   Вызывает ABILITY_LOG(Verbose, TEXT("WaitGameplayEffectApplied in Ability '%s': Not triggering for Applied Spec: %s, TargetTagQuery not passed: %s"), *GetNameSafe(Ability), *SpecApplied.ToSimpleString(), *TargetTagQuery.GetDescription())
73   Завершает вызов без значения
76 Если (!AssetTagQuery.IsEmpty() && !AssetTagQuery.Matches(AllAssetTags))
78   Вызывает ABILITY_LOG(Verbose, TEXT("WaitGameplayEffectApplied in Ability '%s': Not triggering for Applied Spec: %s, AssetTagQuery not passed: %s"), *GetNameSafe(Ability), *SpecApplied.ToSimpleString(), *AssetTagQuery.GetDescription())
79   Завершает вызов без значения
82 Если (!GrantedTagQuery.IsEmpty() && !GrantedTagQuery.Matches(AllGrantedTags))
84   Вызывает ABILITY_LOG(Verbose, TEXT("WaitGameplayEffectApplied in Ability '%s': Not triggering for Applied Spec: %s, GrantedTagQuery not passed: %s"), *GetNameSafe(Ability), *SpecApplied.ToSimpleString(), *GrantedTagQuery.GetDescription())
85   Завершает вызов без значения
91 Объявляет — const TSubclassOf<UGameplayEffect> EffectClass = SpecApplied.Def ? SpecApplied.Def->GetClass() : nullptr;
92 Если (BroadcastingEffectStack.Contains(EffectClass))
94   Вызывает ABILITY_LOG(Error, TEXT("WaitGameplayEffectApplied in Ability '%s': recursive application of '%s' detected. This could cause an infinite loop, ignoring broadcast. Current stack: %s"), *GetNameSafe(Ability), *GetNameSafe(EffectClass), *GetBroadcastingEffectStackString())
95   Завершает вызов без значения
97 Иначе
97   Если (UE_LOG_ACTIVE(LogAbilitySystem, VeryVerbose) && !BroadcastingEffectStack.IsEmpty())
99     Вызывает ABILITY_LOG(VeryVerbose, TEXT("WaitGameplayEffectApplied in Ability '%s': application of '%s' causes no recursion. Current stack: %s"), *GetNameSafe(Ability), *GetNameSafe(EffectClass), *GetBroadcastingEffectStackString())
102 Объявляет — FGameplayEffectSpecHandle SpecHandle(new FGameplayEffectSpec(SpecApplied));
104 Вызывает BroadcastingEffectStack.Add(EffectClass)
105 Вызывает BroadcastDelegate(AvatarActor, SpecHandle, ActiveHandle)
106 Вызывает BroadcastingEffectStack.RemoveSingle(EffectClass)
109 Если (TriggerOnce)
111   Вызывает EndTask()
```

<a id="sym-613334"></a>

## UAbilityTask_WaitGameplayEffectApplied::GetBroadcastingEffectStackString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.cpp, строка 115 · function

```
FString UAbilityTask_WaitGameplayEffectApplied::GetBroadcastingEffectStackString() const
```

AST · строки 115–124

```
117 Объявляет — TArray<FString> AllEffectNames;
118 Перебор — for (const TSubclassOf<UGameplayEffect>& ExistingEffectClass : BroadcastingEffectStack)
120   Вызывает AllEffectNames.Add(GetNameSafe(ExistingEffectClass))
123 Возвращает FString::Join(AllEffectNames, TEXT(","))
```

<a id="sym-613335"></a>

## UAbilityTask_WaitGameplayEffectApplied::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.cpp, строка 126 · function

```
void UAbilityTask_WaitGameplayEffectApplied::OnDestroy(bool AbilityEnded)
```

AST · строки 126–134

```
128 Если (GetASC())
130   Вызывает RemoveDelegate()
133 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-613336"></a>

## UAbilityTask_WaitGameplayEffectApplied::SetExternalActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.cpp, строка 136 · function

```
void UAbilityTask_WaitGameplayEffectApplied::SetExternalActor(AActor * InActor)
```

AST · строки 136–143

```
138 Если (InActor)
140   Записывает в UseExternalOwner значение true
141   Записывает в ExternalOwner значение UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(InActor)
```

<a id="sym-613337"></a>

## UAbilityTask_WaitGameplayEffectApplied::GetASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.cpp, строка 145 · function

```
UAbilitySystemComponent * UAbilityTask_WaitGameplayEffectApplied::GetASC()
```

AST · строки 145–152

```
147 Если (UseExternalOwner)
149   Возвращает ExternalOwner
151 Возвращает AbilitySystemComponent.Get()
```

<a id="sym-613338"></a>

## UAbilityTask_WaitGameplayEffectApplied_Self::UAbilityTask_WaitGameplayEffectApplied_Self

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Self.cpp, строка 10 · function

```
UAbilityTask_WaitGameplayEffectApplied_Self::UAbilityTask_WaitGameplayEffectApplied_Self(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-613339"></a>

## UAbilityTask_WaitGameplayEffectApplied_Self::WaitGameplayEffectAppliedToSelf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Self.cpp, строка 15 · function

```
UAbilityTask_WaitGameplayEffectApplied_Self * UAbilityTask_WaitGameplayEffectApplied_Self::WaitGameplayEffectAppliedToSelf(UGameplayAbility * OwningAbility,const FGameplayTargetDataFilterHandle InFilter,FGameplayTagRequirements InSourceTagRequirements,FGameplayTagRequirements InTargetTagRequirements,FGameplayTagRequirements InAssetTagRequirements,FGameplayTagRequirements InGrantedTagRequirements,bool InTriggerOnce,AActor * OptionalExternalOwner,bool InListenForPeriodicEffect)
```

AST · строки 15–27

```
17 Объявляет — UAbilityTask_WaitGameplayEffectApplied_Self* MyObj = NewAbilityTask<UAbilityTask_WaitGameplayEffectApplied_Self>(OwningAbility);
18 Записывает в MyObj->Filter значение InFilter
19 Записывает в MyObj->SourceTagRequirements значение InSourceTagRequirements
20 Записывает в MyObj->TargetTagRequirements значение InTargetTagRequirements
21 Записывает в MyObj->AssetTagRequirements значение InAssetTagRequirements
22 Записывает в MyObj->GrantedTagRequirements значение InGrantedTagRequirements
23 Записывает в MyObj->TriggerOnce значение InTriggerOnce
24 Вызывает MyObj->SetExternalActor(OptionalExternalOwner)
25 Записывает в MyObj->ListenForPeriodicEffects значение InListenForPeriodicEffect
26 Возвращает MyObj
```

<a id="sym-613340"></a>

## UAbilityTask_WaitGameplayEffectApplied_Self::WaitGameplayEffectAppliedToSelf_Query

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Self.cpp, строка 29 · function

```
UAbilityTask_WaitGameplayEffectApplied_Self * UAbilityTask_WaitGameplayEffectApplied_Self::WaitGameplayEffectAppliedToSelf_Query(UGameplayAbility * OwningAbility,const FGameplayTargetDataFilterHandle InFilter,FGameplayTagQuery InSourceTagQuery,FGameplayTagQuery InTargetTagQuery,FGameplayTagQuery InAssetTagQuery,FGameplayTagQuery InGrantedTagQuery,bool InTriggerOnce,AActor * OptionalExternalOwner,bool InListenForPeriodicEffect)
```

AST · строки 29–41

```
31 Объявляет — UAbilityTask_WaitGameplayEffectApplied_Self* MyObj = NewAbilityTask<UAbilityTask_WaitGameplayEffectApplied_Self>(OwningAbility);
32 Записывает в MyObj->Filter значение InFilter
33 Записывает в MyObj->SourceTagQuery значение InSourceTagQuery
34 Записывает в MyObj->TargetTagQuery значение InTargetTagQuery
35 Записывает в MyObj->AssetTagQuery значение InAssetTagQuery
36 Записывает в MyObj->GrantedTagQuery значение InGrantedTagQuery
37 Записывает в MyObj->TriggerOnce значение InTriggerOnce
38 Вызывает MyObj->SetExternalActor(OptionalExternalOwner)
39 Записывает в MyObj->ListenForPeriodicEffects значение InListenForPeriodicEffect
40 Возвращает MyObj
```

<a id="sym-613341"></a>

## UAbilityTask_WaitGameplayEffectApplied_Self::BroadcastDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Self.cpp, строка 43 · function

```
void UAbilityTask_WaitGameplayEffectApplied_Self::BroadcastDelegate(AActor * Avatar,FGameplayEffectSpecHandle SpecHandle,FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 43–49

```
45 Если (ShouldBroadcastAbilityTaskDelegates())
47   Вызывает OnApplied.Broadcast(Avatar, SpecHandle, ActiveHandle)
```

<a id="sym-613342"></a>

## UAbilityTask_WaitGameplayEffectApplied_Self::RegisterDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Self.cpp, строка 51 · function

```
void UAbilityTask_WaitGameplayEffectApplied_Self::RegisterDelegate()
```

AST · строки 51–58

```
53 Записывает в OnApplyGameplayEffectCallbackDelegateHandle значение GetASC()->OnGameplayEffectAppliedDelegateToSelf.AddUObject(this, &UAbilityTask_WaitGameplayEffectApplied::OnApplyGameplayEffectCallback)
54 Если (ListenForPeriodicEffects)
56   Записывает в OnPeriodicGameplayEffectExecuteCallbackDelegateHandle значение GetASC()->OnPeriodicGameplayEffectExecuteDelegateOnSelf.AddUObject(this, &UAbilityTask_WaitGameplayEffectApplied::OnApplyGameplayEffectCallback)
```

<a id="sym-613343"></a>

## UAbilityTask_WaitGameplayEffectApplied_Self::RemoveDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Self.cpp, строка 60 · function

```
void UAbilityTask_WaitGameplayEffectApplied_Self::RemoveDelegate()
```

AST · строки 60–67

```
62 Вызывает GetASC()->OnGameplayEffectAppliedDelegateToSelf.Remove(OnApplyGameplayEffectCallbackDelegateHandle)
63 Если (OnPeriodicGameplayEffectExecuteCallbackDelegateHandle.IsValid())
65   Вызывает GetASC()->OnPeriodicGameplayEffectExecuteDelegateOnSelf.Remove(OnPeriodicGameplayEffectExecuteCallbackDelegateHandle)
```

<a id="sym-613344"></a>

## UAbilityTask_WaitGameplayEffectApplied_Target::UAbilityTask_WaitGameplayEffectApplied_Target

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Target.cpp, строка 10 · function

```
UAbilityTask_WaitGameplayEffectApplied_Target::UAbilityTask_WaitGameplayEffectApplied_Target(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-613345"></a>

## UAbilityTask_WaitGameplayEffectApplied_Target::WaitGameplayEffectAppliedToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Target.cpp, строка 15 · function

```
UAbilityTask_WaitGameplayEffectApplied_Target * UAbilityTask_WaitGameplayEffectApplied_Target::WaitGameplayEffectAppliedToTarget(UGameplayAbility * OwningAbility,const FGameplayTargetDataFilterHandle InFilter,FGameplayTagRequirements InSourceTagRequirements,FGameplayTagRequirements InTargetTagRequirements,FGameplayTagRequirements InAssetTagRequirements,FGameplayTagRequirements InGrantedTagRequirements,bool InTriggerOnce,AActor * OptionalExternalOwner,bool InListenForPeriodicEffect)
```

AST · строки 15–27

```
17 Объявляет — UAbilityTask_WaitGameplayEffectApplied_Target* MyObj = NewAbilityTask<UAbilityTask_WaitGameplayEffectApplied_Target>(OwningAbility);
18 Записывает в MyObj->Filter значение InFilter
19 Записывает в MyObj->SourceTagRequirements значение InSourceTagRequirements
20 Записывает в MyObj->TargetTagRequirements значение InTargetTagRequirements
21 Записывает в MyObj->AssetTagRequirements значение InAssetTagRequirements
22 Записывает в MyObj->GrantedTagRequirements значение InGrantedTagRequirements
23 Записывает в MyObj->TriggerOnce значение InTriggerOnce
24 Вызывает MyObj->SetExternalActor(OptionalExternalOwner)
25 Записывает в MyObj->ListenForPeriodicEffects значение InListenForPeriodicEffect
26 Возвращает MyObj
```

<a id="sym-613346"></a>

## UAbilityTask_WaitGameplayEffectApplied_Target::WaitGameplayEffectAppliedToTarget_Query

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Target.cpp, строка 29 · function

```
UAbilityTask_WaitGameplayEffectApplied_Target * UAbilityTask_WaitGameplayEffectApplied_Target::WaitGameplayEffectAppliedToTarget_Query(UGameplayAbility * OwningAbility,const FGameplayTargetDataFilterHandle InFilter,FGameplayTagQuery SourceTagQuery,FGameplayTagQuery TargetTagQuery,FGameplayTagQuery AssetTagQuery,FGameplayTagQuery GrantedTagQuery,bool InTriggerOnce,AActor * OptionalExternalOwner,bool InListenForPeriodicEffect)
```

AST · строки 29–41

```
31 Объявляет — UAbilityTask_WaitGameplayEffectApplied_Target* MyObj = NewAbilityTask<UAbilityTask_WaitGameplayEffectApplied_Target>(OwningAbility);
32 Записывает в MyObj->Filter значение InFilter
33 Записывает в MyObj->SourceTagQuery значение SourceTagQuery
34 Записывает в MyObj->TargetTagQuery значение TargetTagQuery
35 Записывает в MyObj->AssetTagQuery значение AssetTagQuery
36 Записывает в MyObj->GrantedTagQuery значение GrantedTagQuery
37 Записывает в MyObj->TriggerOnce значение InTriggerOnce
38 Вызывает MyObj->SetExternalActor(OptionalExternalOwner)
39 Записывает в MyObj->ListenForPeriodicEffects значение InListenForPeriodicEffect
40 Возвращает MyObj
```

<a id="sym-613347"></a>

## UAbilityTask_WaitGameplayEffectApplied_Target::BroadcastDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Target.cpp, строка 43 · function

```
void UAbilityTask_WaitGameplayEffectApplied_Target::BroadcastDelegate(AActor * Avatar,FGameplayEffectSpecHandle SpecHandle,FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 43–49

```
45 Если (ShouldBroadcastAbilityTaskDelegates())
47   Вызывает OnApplied.Broadcast(Avatar, SpecHandle, ActiveHandle)
```

<a id="sym-613348"></a>

## UAbilityTask_WaitGameplayEffectApplied_Target::RegisterDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Target.cpp, строка 51 · function

```
void UAbilityTask_WaitGameplayEffectApplied_Target::RegisterDelegate()
```

AST · строки 51–58

```
53 Записывает в OnApplyGameplayEffectCallbackDelegateHandle значение GetASC()->OnGameplayEffectAppliedDelegateToTarget.AddUObject(this, &UAbilityTask_WaitGameplayEffectApplied::OnApplyGameplayEffectCallback)
54 Если (ListenForPeriodicEffects)
56   Записывает в OnPeriodicGameplayEffectExecuteCallbackDelegateHandle значение GetASC()->OnPeriodicGameplayEffectExecuteDelegateOnTarget.AddUObject(this, &UAbilityTask_WaitGameplayEffectApplied::OnApplyGameplayEffectCallback)
```

<a id="sym-613349"></a>

## UAbilityTask_WaitGameplayEffectApplied_Target::RemoveDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Target.cpp, строка 60 · function

```
void UAbilityTask_WaitGameplayEffectApplied_Target::RemoveDelegate()
```

AST · строки 60–67

```
62 Вызывает GetASC()->OnGameplayEffectAppliedDelegateToTarget.Remove(OnApplyGameplayEffectCallbackDelegateHandle)
63 Если (OnPeriodicGameplayEffectExecuteCallbackDelegateHandle.IsValid())
65   Вызывает GetASC()->OnPeriodicGameplayEffectExecuteDelegateOnTarget.Remove(OnPeriodicGameplayEffectExecuteCallbackDelegateHandle)
```

<a id="sym-613350"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::UAbilityTask_WaitGameplayEffectBlockedImmunity

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.cpp, строка 9 · function

```
UAbilityTask_WaitGameplayEffectBlockedImmunity::UAbilityTask_WaitGameplayEffectBlockedImmunity(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в UseExternalOwner значение false
13 Записывает в ExternalOwner значение nullptr
```

<a id="sym-613351"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::WaitGameplayEffectBlockedByImmunity

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.cpp, строка 16 · function

```
UAbilityTask_WaitGameplayEffectBlockedImmunity * UAbilityTask_WaitGameplayEffectBlockedImmunity::WaitGameplayEffectBlockedByImmunity(UGameplayAbility * OwningAbility,FGameplayTagRequirements InSourceTagRequirements,FGameplayTagRequirements InTargetTagRequirements,AActor * InOptionalExternalTarget,bool InTriggerOnce)
```

AST · строки 16–24

```
18 Объявляет — UAbilityTask_WaitGameplayEffectBlockedImmunity* MyObj = NewAbilityTask<UAbilityTask_WaitGameplayEffectBlockedImmunity>(OwningAbility);
19 Записывает в MyObj->SourceTagRequirements значение InSourceTagRequirements
20 Записывает в MyObj->TargetTagRequirements значение InTargetTagRequirements
21 Записывает в MyObj->TriggerOnce значение InTriggerOnce
22 Вызывает MyObj->SetExternalActor(InOptionalExternalTarget)
23 Возвращает MyObj
```

<a id="sym-613352"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.cpp, строка 26 · function

```
void UAbilityTask_WaitGameplayEffectBlockedImmunity::Activate()
```

AST · строки 26–32

```
28 Если (GetASC())
30   Вызывает RegisterDelegate()
```

<a id="sym-613353"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::ImmunityCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.cpp, строка 34 · function

```
void UAbilityTask_WaitGameplayEffectBlockedImmunity::ImmunityCallback(const FGameplayEffectSpec & BlockedSpec,const FActiveGameplayEffect * ImmunityGE)
```

AST · строки 34–59

```
36 Объявляет — bool PassedComparison = false;
38 Если (!SourceTagRequirements.RequirementsMet(*BlockedSpec.CapturedSourceTags.GetAggregatedTags()))
40   Завершает вызов без значения
42 Если (!TargetTagRequirements.RequirementsMet(*BlockedSpec.CapturedTargetTags.GetAggregatedTags()))
44   Завершает вызов без значения
48 Объявляет — FGameplayEffectSpecHandle SpecHandle(new FGameplayEffectSpec(BlockedSpec));
50 Если (ShouldBroadcastAbilityTaskDelegates())
52   Вызывает Blocked.Broadcast(SpecHandle, ImmunityGE->Handle)
55 Если (TriggerOnce)
57   Вызывает EndTask()
```

<a id="sym-613354"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.cpp, строка 61 · function

```
void UAbilityTask_WaitGameplayEffectBlockedImmunity::OnDestroy(bool AbilityEnded)
```

AST · строки 61–69

```
63 Если (GetASC())
65   Вызывает RemoveDelegate()
68 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-613355"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::SetExternalActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.cpp, строка 71 · function

```
void UAbilityTask_WaitGameplayEffectBlockedImmunity::SetExternalActor(AActor * InActor)
```

AST · строки 71–78

```
73 Если (InActor)
75   Записывает в UseExternalOwner значение true
76   Записывает в ExternalOwner значение UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(InActor)
```

<a id="sym-613356"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::GetASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.cpp, строка 80 · function

```
UAbilitySystemComponent * UAbilityTask_WaitGameplayEffectBlockedImmunity::GetASC()
```

AST · строки 80–87

```
82 Если (UseExternalOwner)
84   Возвращает ExternalOwner
86 Возвращает AbilitySystemComponent.Get()
```

<a id="sym-613357"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::RegisterDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.cpp, строка 89 · function

```
void UAbilityTask_WaitGameplayEffectBlockedImmunity::RegisterDelegate()
```

AST · строки 89–99

```
91 Если (UAbilitySystemComponent* ASC = GetASC())
94   Если (ASC->IsNetSimulating() == false)
96     Записывает в DelegateHandle значение ASC->OnImmunityBlockGameplayEffectDelegate.AddUObject(this, &UAbilityTask_WaitGameplayEffectBlockedImmunity::ImmunityCallback)
```

<a id="sym-613358"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::RemoveDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.cpp, строка 101 · function

```
void UAbilityTask_WaitGameplayEffectBlockedImmunity::RemoveDelegate()
```

AST · строки 101–111

```
103 Если (DelegateHandle.IsValid())
105   Если (UAbilitySystemComponent* ASC = GetASC())
107     Вызывает ASC->OnImmunityBlockGameplayEffectDelegate.Remove(DelegateHandle)
108     Вызывает DelegateHandle.Reset()
```

<a id="sym-613359"></a>

## UAbilityTask_WaitGameplayEffectRemoved::UAbilityTask_WaitGameplayEffectRemoved

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectRemoved.cpp, строка 10 · function

```
UAbilityTask_WaitGameplayEffectRemoved::UAbilityTask_WaitGameplayEffectRemoved(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в Registered значение false
```

<a id="sym-613360"></a>

## UAbilityTask_WaitGameplayEffectRemoved::WaitForGameplayEffectRemoved

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectRemoved.cpp, строка 16 · function

```
UAbilityTask_WaitGameplayEffectRemoved * UAbilityTask_WaitGameplayEffectRemoved::WaitForGameplayEffectRemoved(UGameplayAbility * OwningAbility,FActiveGameplayEffectHandle InHandle)
```

AST · строки 16–22

```
18 Объявляет — UAbilityTask_WaitGameplayEffectRemoved* MyObj = NewAbilityTask<UAbilityTask_WaitGameplayEffectRemoved>(OwningAbility);
19 Записывает в MyObj->Handle значение InHandle
21 Возвращает MyObj
```

<a id="sym-613361"></a>

## UAbilityTask_WaitGameplayEffectRemoved::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectRemoved.cpp, строка 24 · function

```
void UAbilityTask_WaitGameplayEffectRemoved::Activate()
```

AST · строки 24–55

```
26 Объявляет — FGameplayEffectRemovalInfo EmptyGameplayEffectRemovalInfo;
28 Если (Handle.IsValid() == false)
30   Если (ShouldBroadcastAbilityTaskDelegates())
32     Вызывает InvalidHandle.Broadcast(EmptyGameplayEffectRemovalInfo)
34   Вызывает EndTask()
35   Завершает вызов без значения
38 Объявляет — UAbilitySystemComponent* EffectOwningAbilitySystemComponent = Handle.GetOwningAbilitySystemComponent();
40 Если (EffectOwningAbilitySystemComponent)
42   Объявляет — FOnActiveGameplayEffectRemoved_Info* DelPtr = EffectOwningAbilitySystemComponent->OnGameplayEffectRemoved_InfoDelegate(Handle);
43   Если (DelPtr)
45     Записывает в OnGameplayEffectRemovedDelegateHandle значение DelPtr->AddUObject(this, &UAbilityTask_WaitGameplayEffectRemoved::OnGameplayEffectRemoved)
46     Записывает в Registered значение true
50 Если (!Registered)
53   Вызывает OnGameplayEffectRemoved(EmptyGameplayEffectRemovalInfo)
```

<a id="sym-613362"></a>

## UAbilityTask_WaitGameplayEffectRemoved::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectRemoved.cpp, строка 57 · function

```
void UAbilityTask_WaitGameplayEffectRemoved::OnDestroy(bool AbilityIsEnding)
```

AST · строки 57–70

```
59 Объявляет — UAbilitySystemComponent* EffectOwningAbilitySystemComponent = Handle.GetOwningAbilitySystemComponent();
60 Если (EffectOwningAbilitySystemComponent)
62   Объявляет — FOnActiveGameplayEffectRemoved_Info* DelPtr = EffectOwningAbilitySystemComponent->OnGameplayEffectRemoved_InfoDelegate(Handle);
63   Если (DelPtr)
65     Вызывает DelPtr->Remove(OnGameplayEffectRemovedDelegateHandle)
69 Вызывает Super::OnDestroy(AbilityIsEnding)
```

<a id="sym-613363"></a>

## UAbilityTask_WaitGameplayEffectRemoved::OnGameplayEffectRemoved

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectRemoved.cpp, строка 72 · function

```
void UAbilityTask_WaitGameplayEffectRemoved::OnGameplayEffectRemoved(const FGameplayEffectRemovalInfo & InGameplayEffectRemovalInfo)
```

AST · строки 72–79

```
74 Если (ShouldBroadcastAbilityTaskDelegates())
76   Вызывает OnRemoved.Broadcast(InGameplayEffectRemovalInfo)
78 Вызывает EndTask()
```

<a id="sym-613364"></a>

## UAbilityTask_WaitGameplayEffectStackChange::UAbilityTask_WaitGameplayEffectStackChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectStackChange.cpp, строка 10 · function

```
UAbilityTask_WaitGameplayEffectStackChange::UAbilityTask_WaitGameplayEffectStackChange(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в Registered значение false
```

<a id="sym-613365"></a>

## UAbilityTask_WaitGameplayEffectStackChange::WaitForGameplayEffectStackChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectStackChange.cpp, строка 16 · function

```
UAbilityTask_WaitGameplayEffectStackChange * UAbilityTask_WaitGameplayEffectStackChange::WaitForGameplayEffectStackChange(UGameplayAbility * OwningAbility,FActiveGameplayEffectHandle InHandle)
```

AST · строки 16–21

```
18 Объявляет — UAbilityTask_WaitGameplayEffectStackChange* MyObj = NewAbilityTask<UAbilityTask_WaitGameplayEffectStackChange>(OwningAbility);
19 Записывает в MyObj->Handle значение InHandle
20 Возвращает MyObj
```

<a id="sym-613366"></a>

## UAbilityTask_WaitGameplayEffectStackChange::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectStackChange.cpp, строка 23 · function

```
void UAbilityTask_WaitGameplayEffectStackChange::Activate()
```

AST · строки 23–46

```
25 Если (Handle.IsValid() == false)
27   Если (ShouldBroadcastAbilityTaskDelegates())
29     Вызывает InvalidHandle.Broadcast(Handle, 0, 0)
31   Вызывает EndTask()
32   Завершает вызов без значения
32   Операция — ;
35 Объявляет — UAbilitySystemComponent* EffectOwningAbilitySystemComponent = Handle.GetOwningAbilitySystemComponent();
37 Если (EffectOwningAbilitySystemComponent)
39   Объявляет — FOnActiveGameplayEffectStackChange* DelPtr = EffectOwningAbilitySystemComponent->OnGameplayEffectStackChangeDelegate(Handle);
40   Если (DelPtr)
42     Записывает в OnGameplayEffectStackChangeDelegateHandle значение DelPtr->AddUObject(this, &UAbilityTask_WaitGameplayEffectStackChange::OnGameplayEffectStackChange)
43     Записывает в Registered значение true
```

<a id="sym-613367"></a>

## UAbilityTask_WaitGameplayEffectStackChange::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectStackChange.cpp, строка 48 · function

```
void UAbilityTask_WaitGameplayEffectStackChange::OnDestroy(bool AbilityIsEnding)
```

AST · строки 48–61

```
50 Объявляет — UAbilitySystemComponent* EffectOwningAbilitySystemComponent = Handle.GetOwningAbilitySystemComponent();
51 Если (EffectOwningAbilitySystemComponent && OnGameplayEffectStackChangeDelegateHandle.IsValid())
53   Объявляет — FOnActiveGameplayEffectStackChange* DelPtr = EffectOwningAbilitySystemComponent->OnGameplayEffectStackChangeDelegate(Handle);
54   Если (DelPtr)
56     Вызывает DelPtr->Remove(OnGameplayEffectStackChangeDelegateHandle)
60 Вызывает Super::OnDestroy(AbilityIsEnding)
```

<a id="sym-613368"></a>

## UAbilityTask_WaitGameplayEffectStackChange::OnGameplayEffectStackChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEffectStackChange.cpp, строка 63 · function

```
void UAbilityTask_WaitGameplayEffectStackChange::OnGameplayEffectStackChange(FActiveGameplayEffectHandle InHandle,int32 NewCount,int32 OldCount)
```

AST · строки 63–69

```
65 Если (ShouldBroadcastAbilityTaskDelegates())
67   Вызывает OnChange.Broadcast(InHandle, NewCount, OldCount)
```

<a id="sym-613369"></a>

## UAbilityTask_WaitGameplayEvent::UAbilityTask_WaitGameplayEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEvent.cpp, строка 11 · function

```
UAbilityTask_WaitGameplayEvent::UAbilityTask_WaitGameplayEvent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-613370"></a>

## UAbilityTask_WaitGameplayEvent::WaitGameplayEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEvent.cpp, строка 17 · function

```
UAbilityTask_WaitGameplayEvent * UAbilityTask_WaitGameplayEvent::WaitGameplayEvent(UGameplayAbility * OwningAbility,FGameplayTag Tag,AActor * OptionalExternalTarget,bool OnlyTriggerOnce,bool OnlyMatchExact)
```

AST · строки 17–26

```
19 Объявляет — UAbilityTask_WaitGameplayEvent* MyObj = NewAbilityTask<UAbilityTask_WaitGameplayEvent>(OwningAbility);
20 Записывает в MyObj->Tag значение Tag
21 Вызывает MyObj->SetExternalTarget(OptionalExternalTarget)
22 Записывает в MyObj->OnlyTriggerOnce значение OnlyTriggerOnce
23 Записывает в MyObj->OnlyMatchExact значение OnlyMatchExact
25 Возвращает MyObj
```

<a id="sym-613371"></a>

## UAbilityTask_WaitGameplayEvent::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEvent.cpp, строка 28 · function

```
void UAbilityTask_WaitGameplayEvent::Activate()
```

AST · строки 28–44

```
30 Объявляет — UAbilitySystemComponent* ASC = GetTargetASC();
31 Если (ASC)
33   Если (OnlyMatchExact)
35     Записывает в MyHandle значение ASC->GenericGameplayEventCallbacks.FindOrAdd(Tag).AddUObject(this, &UAbilityTask_WaitGameplayEvent::GameplayEventCallback)
37   Иначе
39     Записывает в MyHandle значение ASC->AddGameplayEventTagContainerDelegate(FGameplayTagContainer(Tag), FGameplayEventTagMulticastDelegate::FDelegate::CreateUObject(this, &UAbilityTask_WaitGameplayEvent::GameplayEventContainerCallback))
43 Вызывает Super::Activate()
```

<a id="sym-613372"></a>

## UAbilityTask_WaitGameplayEvent::GameplayEventCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEvent.cpp, строка 46 · function

```
void UAbilityTask_WaitGameplayEvent::GameplayEventCallback(const FGameplayEventData * Payload)
```

Передаёт управление GameplayEventContainerCallback с аргументами Tag, Payload. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает GameplayEventContainerCallback(Tag, Payload)
```

<a id="sym-613373"></a>

## UAbilityTask_WaitGameplayEvent::GameplayEventContainerCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEvent.cpp, строка 51 · function

```
void UAbilityTask_WaitGameplayEvent::GameplayEventContainerCallback(FGameplayTag MatchingTag,const FGameplayEventData * Payload)
```

AST · строки 51–64

```
53 Если (ShouldBroadcastAbilityTaskDelegates())
55   Вызывает ensureMsgf(Payload, TEXT("GameplayEventCallback expected non-null Payload"))
56   Объявляет — FGameplayEventData TempPayload = Payload ? *Payload : FGameplayEventData{};
57   Записывает в TempPayload.EventTag значение MatchingTag
58   Вызывает EventReceived.Broadcast(MoveTemp(TempPayload))
60 Если (OnlyTriggerOnce)
62   Вызывает EndTask()
```

<a id="sym-613374"></a>

## UAbilityTask_WaitGameplayEvent::SetExternalTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEvent.cpp, строка 66 · function

```
void UAbilityTask_WaitGameplayEvent::SetExternalTarget(AActor * Actor)
```

AST · строки 66–73

```
68 Если (Actor)
70   Записывает в UseExternalTarget значение true
71   Записывает в OptionalExternalTarget значение UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(Actor)
```

<a id="sym-613375"></a>

## UAbilityTask_WaitGameplayEvent::GetTargetASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEvent.cpp, строка 75 · function

```
UAbilitySystemComponent * UAbilityTask_WaitGameplayEvent::GetTargetASC()
```

AST · строки 75–83

```
77 Если (UseExternalTarget)
79   Возвращает OptionalExternalTarget
82 Возвращает AbilitySystemComponent.Get()
```

<a id="sym-613376"></a>

## UAbilityTask_WaitGameplayEvent::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayEvent.cpp, строка 85 · function

```
void UAbilityTask_WaitGameplayEvent::OnDestroy(bool AbilityEnding)
```

AST · строки 85–102

```
87 Объявляет — UAbilitySystemComponent* ASC = GetTargetASC();
88 Если (ASC && MyHandle.IsValid())
90   Если (OnlyMatchExact)
92     Вызывает ASC->GenericGameplayEventCallbacks.FindOrAdd(Tag).Remove(MyHandle)
94   Иначе
96     Вызывает ASC->RemoveGameplayEventTagContainerDelegate(FGameplayTagContainer(Tag), MyHandle)
101 Вызывает Super::OnDestroy(AbilityEnding)
```

<a id="sym-613377"></a>

## UAbilityTask_WaitGameplayTagAdded::UAbilityTask_WaitGameplayTagAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTag.cpp, строка 10 · function

```
UAbilityTask_WaitGameplayTagAdded::UAbilityTask_WaitGameplayTagAdded(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-613378"></a>

## UAbilityTask_WaitGameplayTagAdded::WaitGameplayTagAdd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTag.cpp, строка 16 · function

```
UAbilityTask_WaitGameplayTagAdded * UAbilityTask_WaitGameplayTagAdded::WaitGameplayTagAdd(UGameplayAbility * OwningAbility,FGameplayTag Tag,AActor * InOptionalExternalTarget,bool OnlyTriggerOnce)
```

AST · строки 16–24

```
18 Объявляет — UAbilityTask_WaitGameplayTagAdded* MyObj = NewAbilityTask<UAbilityTask_WaitGameplayTagAdded>(OwningAbility);
19 Записывает в MyObj->Tag значение Tag
20 Вызывает MyObj->SetExternalTarget(InOptionalExternalTarget)
21 Записывает в MyObj->OnlyTriggerOnce значение OnlyTriggerOnce
23 Возвращает MyObj
```

<a id="sym-613379"></a>

## UAbilityTask_WaitGameplayTagAdded::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTag.cpp, строка 26 · function

```
void UAbilityTask_WaitGameplayTagAdded::Activate()
```

AST · строки 26–43

```
28 Объявляет — UAbilitySystemComponent* ASC = GetTargetASC();
29 Если (ASC && ASC->HasMatchingGameplayTag(Tag))
31   Если (ShouldBroadcastAbilityTaskDelegates())
33     Вызывает Added.Broadcast()
35   Если (OnlyTriggerOnce)
37     Вызывает EndTask()
38     Завершает вызов без значения
42 Вызывает Super::Activate()
```

<a id="sym-613380"></a>

## UAbilityTask_WaitGameplayTagAdded::GameplayTagCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTag.cpp, строка 45 · function

```
void UAbilityTask_WaitGameplayTagAdded::GameplayTagCallback(const FGameplayTag InTag,int32 NewCount)
```

AST · строки 45–58

```
47 Если (NewCount==1)
49   Если (ShouldBroadcastAbilityTaskDelegates())
51     Вызывает Added.Broadcast()
53   Если (OnlyTriggerOnce)
55     Вызывает EndTask()
```

<a id="sym-613381"></a>

## UAbilityTask_WaitGameplayTagRemoved::UAbilityTask_WaitGameplayTagRemoved

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTag.cpp, строка 62 · function

```
UAbilityTask_WaitGameplayTagRemoved::UAbilityTask_WaitGameplayTagRemoved(const FObjectInitializer & ObjectInitializer)
```

AST · строки 62–66

```
63 Инициализирует — : Super(ObjectInitializer)
64 Пустое тело функции.
```

<a id="sym-613382"></a>

## UAbilityTask_WaitGameplayTagRemoved::WaitGameplayTagRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTag.cpp, строка 68 · function

```
UAbilityTask_WaitGameplayTagRemoved * UAbilityTask_WaitGameplayTagRemoved::WaitGameplayTagRemove(UGameplayAbility * OwningAbility,FGameplayTag Tag,AActor * InOptionalExternalTarget,bool OnlyTriggerOnce)
```

AST · строки 68–76

```
70 Объявляет — UAbilityTask_WaitGameplayTagRemoved* MyObj = NewAbilityTask<UAbilityTask_WaitGameplayTagRemoved>(OwningAbility);
71 Записывает в MyObj->Tag значение Tag
72 Вызывает MyObj->SetExternalTarget(InOptionalExternalTarget)
73 Записывает в MyObj->OnlyTriggerOnce значение OnlyTriggerOnce
75 Возвращает MyObj
```

<a id="sym-613383"></a>

## UAbilityTask_WaitGameplayTagRemoved::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTag.cpp, строка 78 · function

```
void UAbilityTask_WaitGameplayTagRemoved::Activate()
```

AST · строки 78–95

```
80 Объявляет — UAbilitySystemComponent* ASC = GetTargetASC();
81 Если (ASC && ASC->HasMatchingGameplayTag(Tag) == false)
83   Если (ShouldBroadcastAbilityTaskDelegates())
85     Вызывает Removed.Broadcast()
87   Если (OnlyTriggerOnce)
89     Вызывает EndTask()
90     Завершает вызов без значения
94 Вызывает Super::Activate()
```

<a id="sym-613384"></a>

## UAbilityTask_WaitGameplayTagRemoved::GameplayTagCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTag.cpp, строка 97 · function

```
void UAbilityTask_WaitGameplayTagRemoved::GameplayTagCallback(const FGameplayTag InTag,int32 NewCount)
```

AST · строки 97–110

```
99 Если (NewCount==0)
101   Если (ShouldBroadcastAbilityTaskDelegates())
103     Вызывает Removed.Broadcast()
105   Если (OnlyTriggerOnce)
107     Вызывает EndTask()
```

<a id="sym-613385"></a>

## UAbilityTask_WaitGameplayTag::UAbilityTask_WaitGameplayTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagBase.cpp, строка 9 · function

```
UAbilityTask_WaitGameplayTag::UAbilityTask_WaitGameplayTag(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–15

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в RegisteredCallback значение false
13 Записывает в UseExternalTarget значение false
14 Записывает в OnlyTriggerOnce значение false
```

<a id="sym-613386"></a>

## UAbilityTask_WaitGameplayTag::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagBase.cpp, строка 17 · function

```
void UAbilityTask_WaitGameplayTag::Activate()
```

AST · строки 17–25

```
19 Объявляет — UAbilitySystemComponent* ASC = GetTargetASC();
20 Если (ASC)
22   Записывает в DelegateHandle значение ASC->RegisterGameplayTagEvent(Tag).AddUObject(this, &UAbilityTask_WaitGameplayTag::GameplayTagCallback)
23   Записывает в RegisteredCallback значение true
```

<a id="sym-613387"></a>

## UAbilityTask_WaitGameplayTag::GameplayTagCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagBase.cpp, строка 27 · function

```
void UAbilityTask_WaitGameplayTag::GameplayTagCallback(const FGameplayTag InTag,int32 NewCount)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-613388"></a>

## UAbilityTask_WaitGameplayTag::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagBase.cpp, строка 31 · function

```
void UAbilityTask_WaitGameplayTag::OnDestroy(bool AbilityIsEnding)
```

AST · строки 31–40

```
33 Объявляет — UAbilitySystemComponent* ASC = GetTargetASC();
34 Если (RegisteredCallback && ASC)
36   Вызывает ASC->RegisterGameplayTagEvent(Tag).Remove(DelegateHandle)
39 Вызывает Super::OnDestroy(AbilityIsEnding)
```

<a id="sym-613389"></a>

## UAbilityTask_WaitGameplayTag::GetTargetASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagBase.cpp, строка 42 · function

```
UAbilitySystemComponent * UAbilityTask_WaitGameplayTag::GetTargetASC()
```

AST · строки 42–50

```
44 Если (UseExternalTarget)
46   Возвращает OptionalExternalTarget
49 Возвращает AbilitySystemComponent.Get()
```

<a id="sym-613390"></a>

## UAbilityTask_WaitGameplayTag::SetExternalTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagBase.cpp, строка 52 · function

```
void UAbilityTask_WaitGameplayTag::SetExternalTarget(AActor * Actor)
```

AST · строки 52–59

```
54 Если (Actor)
56   Записывает в UseExternalTarget значение true
57   Записывает в OptionalExternalTarget значение UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(Actor)
```

<a id="sym-613391"></a>

## UAbilityTask_WaitGameplayTagCountChanged::WaitGameplayTagCountChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagCountChanged.cpp, строка 10 · function

```
UAbilityTask_WaitGameplayTagCountChanged * UAbilityTask_WaitGameplayTagCountChanged::WaitGameplayTagCountChange(UGameplayAbility * OwningAbility,FGameplayTag Tag,AActor * InOptionalExternalTarget)
```

AST · строки 10–24

```
12 Объявляет — UAbilityTask_WaitGameplayTagCountChanged* MyObj = NewAbilityTask<UAbilityTask_WaitGameplayTagCountChanged>(OwningAbility);
13 Записывает в MyObj->Tag значение Tag
14 Если (InOptionalExternalTarget)
16   Записывает в MyObj->OptionalExternalTarget значение UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(InOptionalExternalTarget)
17   Если (!MyObj->OptionalExternalTarget)
19     Вызывает ABILITY_LOG(Warning, TEXT("%s: Passed OptionalExternalTarget's AbilitySystemComponent is nullptr! Will not be able to register for gameplay tag event with Tag = %s. Will instead register event with the AbilitySystemComponent this task's owner (%s)."), *MyObj->GetName(), *Tag.GetTagName().ToString(), *GetNameSafe(MyObj->GetOwnerActor()))
23 Возвращает MyObj
```

<a id="sym-613392"></a>

## UAbilityTask_WaitGameplayTagCountChanged::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagCountChanged.cpp, строка 26 · function

```
void UAbilityTask_WaitGameplayTagCountChanged::Activate()
```

AST · строки 26–35

```
28 Вызывает Super::Activate()
30 Объявляет — UAbilitySystemComponent* ASC = GetTargetASC();
31 Если (ASC)
33   Записывает в GameplayTagCountChangedHandle значение ASC->RegisterGameplayTagEvent(Tag, EGameplayTagEventType::AnyCountChange).AddUObject(this, &UAbilityTask_WaitGameplayTagCountChanged::GameplayTagCallback)
```

<a id="sym-613393"></a>

## UAbilityTask_WaitGameplayTagCountChanged::GameplayTagCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagCountChanged.cpp, строка 37 · function

```
void UAbilityTask_WaitGameplayTagCountChanged::GameplayTagCallback(const FGameplayTag InTag,int32 NewCount)
```

AST · строки 37–43

```
39 Если (ShouldBroadcastAbilityTaskDelegates())
41   Вызывает TagCountChanged.Broadcast(NewCount)
```

<a id="sym-613394"></a>

## UAbilityTask_WaitGameplayTagCountChanged::GetTargetASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagCountChanged.cpp, строка 45 · function

```
UAbilitySystemComponent * UAbilityTask_WaitGameplayTagCountChanged::GetTargetASC()
```

AST · строки 45–53

```
47 Если (OptionalExternalTarget)
49   Возвращает OptionalExternalTarget
52 Возвращает AbilitySystemComponent.Get()
```

<a id="sym-613395"></a>

## UAbilityTask_WaitGameplayTagCountChanged::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagCountChanged.cpp, строка 55 · function

```
void UAbilityTask_WaitGameplayTagCountChanged::OnDestroy(bool bAbilityIsEnding)
```

AST · строки 55–65

```
57 Объявляет — UAbilitySystemComponent* ASC = GetTargetASC();
58 Если (GameplayTagCountChangedHandle.IsValid() && ASC)
60   Вызывает ASC->RegisterGameplayTagEvent(Tag).Remove(GameplayTagCountChangedHandle)
61   Вызывает GameplayTagCountChangedHandle.Reset()
64 Вызывает Super::OnDestroy(bAbilityIsEnding)
```

<a id="sym-613396"></a>

## UAbilityTask_WaitGameplayTagQuery::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagQuery.cpp, строка 10 · function

```
void UAbilityTask_WaitGameplayTagQuery::Activate()
```

AST · строки 10–35

```
12 Вызывает Super::Activate()
14 Если (UAbilitySystemComponent* ASC = GetTargetASC())
17   Записывает в bQueryState значение TriggerCondition != EWaitGameplayTagQueryTriggerCondition::WhenTrue
19   Объявляет — TArray<FGameplayTag> QueryTags;
20   Вызывает TagQuery.GetGameplayTagArray(QueryTags)
22   Перебор — for (const FGameplayTag& Tag : QueryTags)
24     Если (!TagHandleMap.Contains(Tag))
26       Вызывает UpdateTargetTags(Tag, ASC->GetTagCount(Tag))
27       Вызывает TagHandleMap.Add(Tag, ASC->RegisterGameplayTagEvent(Tag).AddUObject(this, &UAbilityTask_WaitGameplayTagQuery::UpdateTargetTags))
31   Вызывает EvaluateTagQuery()
33   Записывает в bRegisteredCallbacks значение true
```

<a id="sym-613397"></a>

## UAbilityTask_WaitGameplayTagQuery::UpdateTargetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagQuery.cpp, строка 37 · function

```
void UAbilityTask_WaitGameplayTagQuery::UpdateTargetTags(const FGameplayTag Tag,int32 NewCount)
```

AST · строки 37–52

```
39 Если (NewCount <= 0)
41   Вызывает TargetTags.RemoveTag(Tag)
43 Иначе
45   Вызывает TargetTags.AddTag(Tag)
48 Если (bRegisteredCallbacks)
50   Вызывает EvaluateTagQuery()
```

<a id="sym-613398"></a>

## UAbilityTask_WaitGameplayTagQuery::EvaluateTagQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagQuery.cpp, строка 54 · function

```
void UAbilityTask_WaitGameplayTagQuery::EvaluateTagQuery()
```

AST · строки 54–86

```
56 Если (TagQuery.IsEmpty())
58   Завершает вызов без значения
61 Объявляет — const bool bMatchesQuery = TagQuery.Matches(TargetTags);
62 Объявляет — const bool bStateChanged = bMatchesQuery != bQueryState;
63 Записывает в bQueryState значение bMatchesQuery
65 Объявляет — bool bTriggerDelegate = false;
66 Если (bStateChanged)
68   Если (TriggerCondition == EWaitGameplayTagQueryTriggerCondition::WhenTrue && bQueryState)
70     Записывает в bTriggerDelegate значение true
72   Иначе
72     Если (TriggerCondition == EWaitGameplayTagQueryTriggerCondition::WhenFalse && !bQueryState)
74       Записывает в bTriggerDelegate значение true
78 Если (bTriggerDelegate)
80   Вызывает Triggered.Broadcast()
81   Если (bOnlyTriggerOnce)
83     Вызывает EndTask()
```

<a id="sym-613399"></a>

## UAbilityTask_WaitGameplayTagQuery::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagQuery.cpp, строка 88 · function

```
void UAbilityTask_WaitGameplayTagQuery::OnDestroy(bool AbilityIsEnding)
```

AST · строки 88–106

```
90 Объявляет — UAbilitySystemComponent* ASC = bRegisteredCallbacks ? GetTargetASC() : nullptr;
91 Если (ASC != nullptr)
93   Перебор — for (TPair<FGameplayTag, FDelegateHandle> Pair : TagHandleMap)
95     Если (Pair.Value.IsValid())
97       Вызывает ASC->UnregisterGameplayTagEvent(Pair.Value, Pair.Key)
102 Вызывает TagHandleMap.Empty()
103 Вызывает TargetTags.Reset()
105 Вызывает Super::OnDestroy(AbilityIsEnding)
```

<a id="sym-613400"></a>

## UAbilityTask_WaitGameplayTagQuery::GetTargetASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagQuery.cpp, строка 108 · function

```
UAbilitySystemComponent * UAbilityTask_WaitGameplayTagQuery::GetTargetASC()
```

AST · строки 108–111

```
110 Возвращает bUseExternalTarget ? ToRawPtr(OptionalExternalTarget) : AbilitySystemComponent.Get()
```

<a id="sym-613401"></a>

## UAbilityTask_WaitGameplayTagQuery::SetExternalTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagQuery.cpp, строка 113 · function

```
void UAbilityTask_WaitGameplayTagQuery::SetExternalTarget(const AActor * Actor)
```

AST · строки 113–120

```
115 Если (Actor != nullptr)
117   Записывает в bUseExternalTarget значение true
118   Записывает в OptionalExternalTarget значение UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(Actor)
```

<a id="sym-613402"></a>

## UAbilityTask_WaitGameplayTagQuery::WaitGameplayTagQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitGameplayTagQuery.cpp, строка 122 · function

```
UAbilityTask_WaitGameplayTagQuery * UAbilityTask_WaitGameplayTagQuery::WaitGameplayTagQuery(UGameplayAbility * OwningAbility,const FGameplayTagQuery TagQuery,const AActor * InOptionalExternalTarget,const EWaitGameplayTagQueryTriggerCondition TriggerCondition,const bool bOnlyTriggerOnce)
```

AST · строки 122–135

```
128 Объявляет — UAbilityTask_WaitGameplayTagQuery* MyObj = NewAbilityTask<UAbilityTask_WaitGameplayTagQuery>(OwningAbility);
129 Записывает в MyObj->TagQuery значение TagQuery
130 Вызывает MyObj->SetExternalTarget(InOptionalExternalTarget)
131 Записывает в MyObj->TriggerCondition значение TriggerCondition
132 Записывает в MyObj->bOnlyTriggerOnce значение bOnlyTriggerOnce
134 Возвращает MyObj
```

<a id="sym-613403"></a>

## UAbilityTask_WaitInputPress::UAbilityTask_WaitInputPress

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitInputPress.cpp, строка 9 · function

```
UAbilityTask_WaitInputPress::UAbilityTask_WaitInputPress(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в StartTime значение 0.f
13 Записывает в bTestInitialState значение false
```

<a id="sym-613404"></a>

## UAbilityTask_WaitInputPress::OnPressCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitInputPress.cpp, строка 16 · function

```
void UAbilityTask_WaitInputPress::OnPressCallback()
```

AST · строки 16–46

```
18 Объявляет — float ElapsedTime = GetWorld()->GetTimeSeconds() - StartTime;
20 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
21 Если (!Ability || !ASC)
23   Завершает вызов без значения
26 Вызывает ASC->AbilityReplicatedEventDelegate(EAbilityGenericReplicatedEvent::InputPressed, GetAbilitySpecHandle(), GetActivationPredictionKey()).Remove(DelegateHandle)
28 Объявляет — FScopedPredictionWindow ScopedPrediction(ASC, IsPredictingClient());
30 Если (IsPredictingClient())
33   Вызывает ASC->ServerSetReplicatedEvent(EAbilityGenericReplicatedEvent::InputPressed, GetAbilitySpecHandle(), GetActivationPredictionKey(), ASC->ScopedPredictionKey)
35 Иначе
37   Вызывает ASC->ConsumeGenericReplicatedEvent(EAbilityGenericReplicatedEvent::InputPressed, GetAbilitySpecHandle(), GetActivationPredictionKey())
41 Если (ShouldBroadcastAbilityTaskDelegates())
43   Вызывает OnPress.Broadcast(ElapsedTime)
45 Вызывает EndTask()
```

<a id="sym-613405"></a>

## UAbilityTask_WaitInputPress::WaitInputPress

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitInputPress.cpp, строка 48 · function

```
UAbilityTask_WaitInputPress * UAbilityTask_WaitInputPress::WaitInputPress(class UGameplayAbility * OwningAbility,bool bTestAlreadyPressed)
```

AST · строки 48–53

```
50 Объявляет — UAbilityTask_WaitInputPress* Task = NewAbilityTask<UAbilityTask_WaitInputPress>(OwningAbility);
51 Записывает в Task->bTestInitialState значение bTestAlreadyPressed
52 Возвращает Task
```

<a id="sym-613406"></a>

## UAbilityTask_WaitInputPress::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitInputPress.cpp, строка 55 · function

```
void UAbilityTask_WaitInputPress::Activate()
```

AST · строки 55–81

```
57 Записывает в StartTime значение GetWorld()->GetTimeSeconds()
59 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
60 Если (ASC && Ability)
62   Если (bTestInitialState && IsLocallyControlled())
64     Объявляет — FGameplayAbilitySpec *Spec = Ability->GetCurrentAbilitySpec();
65     Если (Spec && Spec->InputPressed)
67       Вызывает OnPressCallback()
68       Завершает вызов без значения
72   Записывает в DelegateHandle значение ASC->AbilityReplicatedEventDelegate(EAbilityGenericReplicatedEvent::InputPressed, GetAbilitySpecHandle(), GetActivationPredictionKey()).AddUObject(this, &UAbilityTask_WaitInputPress::OnPressCallback)
73   Если (IsForRemoteClient())
75     Если (!ASC->CallReplicatedEventDelegateIfSet(EAbilityGenericReplicatedEvent::InputPressed, GetAbilitySpecHandle(), GetActivationPredictionKey()))
77       Вызывает SetWaitingOnRemotePlayerData()
```

<a id="sym-613407"></a>

## UAbilityTask_WaitInputRelease::UAbilityTask_WaitInputRelease

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitInputRelease.cpp, строка 9 · function

```
UAbilityTask_WaitInputRelease::UAbilityTask_WaitInputRelease(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в StartTime значение 0.f
13 Записывает в bTestInitialState значение false
```

<a id="sym-613408"></a>

## UAbilityTask_WaitInputRelease::OnReleaseCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitInputRelease.cpp, строка 16 · function

```
void UAbilityTask_WaitInputRelease::OnReleaseCallback()
```

AST · строки 16–46

```
18 Объявляет — float ElapsedTime = GetWorld()->GetTimeSeconds() - StartTime;
20 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
21 Если (!Ability || !ASC)
23   Завершает вызов без значения
26 Вызывает ASC->AbilityReplicatedEventDelegate(EAbilityGenericReplicatedEvent::InputReleased, GetAbilitySpecHandle(), GetActivationPredictionKey()).Remove(DelegateHandle)
28 Объявляет — FScopedPredictionWindow ScopedPrediction(ASC, IsPredictingClient());
30 Если (IsPredictingClient())
33   Вызывает ASC->ServerSetReplicatedEvent(EAbilityGenericReplicatedEvent::InputReleased, GetAbilitySpecHandle(), GetActivationPredictionKey(), ASC->ScopedPredictionKey)
35 Иначе
37   Вызывает ASC->ConsumeGenericReplicatedEvent(EAbilityGenericReplicatedEvent::InputReleased, GetAbilitySpecHandle(), GetActivationPredictionKey())
41 Если (ShouldBroadcastAbilityTaskDelegates())
43   Вызывает OnRelease.Broadcast(ElapsedTime)
45 Вызывает EndTask()
```

<a id="sym-613409"></a>

## UAbilityTask_WaitInputRelease::WaitInputRelease

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitInputRelease.cpp, строка 48 · function

```
UAbilityTask_WaitInputRelease * UAbilityTask_WaitInputRelease::WaitInputRelease(class UGameplayAbility * OwningAbility,bool bTestAlreadyReleased)
```

AST · строки 48–53

```
50 Объявляет — UAbilityTask_WaitInputRelease* Task = NewAbilityTask<UAbilityTask_WaitInputRelease>(OwningAbility);
51 Записывает в Task->bTestInitialState значение bTestAlreadyReleased
52 Возвращает Task
```

<a id="sym-613410"></a>

## UAbilityTask_WaitInputRelease::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitInputRelease.cpp, строка 55 · function

```
void UAbilityTask_WaitInputRelease::Activate()
```

AST · строки 55–81

```
57 Записывает в StartTime значение GetWorld()->GetTimeSeconds()
59 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
60 Если (ASC && Ability)
62   Если (bTestInitialState && IsLocallyControlled())
64     Объявляет — FGameplayAbilitySpec *Spec = Ability->GetCurrentAbilitySpec();
65     Если (Spec && !Spec->InputPressed)
67       Вызывает OnReleaseCallback()
68       Завершает вызов без значения
72   Записывает в DelegateHandle значение ASC->AbilityReplicatedEventDelegate(EAbilityGenericReplicatedEvent::InputReleased, GetAbilitySpecHandle(), GetActivationPredictionKey()).AddUObject(this, &UAbilityTask_WaitInputRelease::OnReleaseCallback)
73   Если (IsForRemoteClient())
75     Если (!ASC->CallReplicatedEventDelegateIfSet(EAbilityGenericReplicatedEvent::InputReleased, GetAbilitySpecHandle(), GetActivationPredictionKey()))
77       Вызывает SetWaitingOnRemotePlayerData()
```

<a id="sym-613411"></a>

## UAbilityTask_WaitMovementModeChange::UAbilityTask_WaitMovementModeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitMovementModeChange.cpp, строка 9 · function

```
UAbilityTask_WaitMovementModeChange::UAbilityTask_WaitMovementModeChange(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в RequiredMode значение MOVE_None
```

<a id="sym-613412"></a>

## UAbilityTask_WaitMovementModeChange::CreateWaitMovementModeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitMovementModeChange.cpp, строка 15 · function

```
UAbilityTask_WaitMovementModeChange * UAbilityTask_WaitMovementModeChange::CreateWaitMovementModeChange(class UGameplayAbility * OwningAbility,EMovementMode NewMode)
```

AST · строки 15–20

```
17 Объявляет — UAbilityTask_WaitMovementModeChange* MyObj = NewAbilityTask<UAbilityTask_WaitMovementModeChange>(OwningAbility);
18 Записывает в MyObj->RequiredMode значение NewMode
19 Возвращает MyObj
```

<a id="sym-613413"></a>

## UAbilityTask_WaitMovementModeChange::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitMovementModeChange.cpp, строка 22 · function

```
void UAbilityTask_WaitMovementModeChange::Activate()
```

AST · строки 22–32

```
24 Объявляет — ACharacter* Character = Cast<ACharacter>(GetAvatarActor());
25 Если (Character)
27   Вызывает Character->MovementModeChangedDelegate.AddDynamic(this, &UAbilityTask_WaitMovementModeChange::OnMovementModeChange)
28   Записывает в MyCharacter значение Character
31 Вызывает SetWaitingOnAvatar()
```

<a id="sym-613414"></a>

## UAbilityTask_WaitMovementModeChange::OnMovementModeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitMovementModeChange.cpp, строка 34 · function

```
void UAbilityTask_WaitMovementModeChange::OnMovementModeChange(ACharacter * Character,EMovementMode PrevMovementMode,uint8 PreviousCustomMode)
```

AST · строки 34–51

```
36 Если (Character)
38   Если (UCharacterMovementComponent *MoveComp = Cast<UCharacterMovementComponent>(Character->GetMovementComponent()))
40     Если (RequiredMode == MOVE_None || MoveComp->MovementMode == RequiredMode)
42       Если (ShouldBroadcastAbilityTaskDelegates())
44         Вызывает OnChange.Broadcast(MoveComp->MovementMode)
46       Вызывает EndTask()
47       Завершает вызов без значения
```

<a id="sym-613415"></a>

## UAbilityTask_WaitMovementModeChange::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitMovementModeChange.cpp, строка 53 · function

```
void UAbilityTask_WaitMovementModeChange::OnDestroy(bool AbilityEnded)
```

AST · строки 53–61

```
55 Если (MyCharacter.IsValid())
57   Вызывает MyCharacter->MovementModeChangedDelegate.RemoveDynamic(this, &UAbilityTask_WaitMovementModeChange::OnMovementModeChange)
60 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-613416"></a>

## UAbilityTask_WaitOverlap::UAbilityTask_WaitOverlap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitOverlap.cpp, строка 8 · function

```
UAbilityTask_WaitOverlap::UAbilityTask_WaitOverlap(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-613417"></a>

## UAbilityTask_WaitOverlap::OnHitCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitOverlap.cpp, строка 14 · function

```
void UAbilityTask_WaitOverlap::OnHitCallback(UPrimitiveComponent * HitComp,AActor * OtherActor,UPrimitiveComponent * OtherComp,FVector NormalImpulse,const FHitResult & Hit)
```

AST · строки 14–32

```
16 Если (OtherActor)
19   Объявляет — FGameplayAbilityTargetData_SingleTargetHit * TargetData = new FGameplayAbilityTargetData_SingleTargetHit(Hit);
22   Объявляет — FGameplayAbilityTargetDataHandle Handle;
23   Вызывает Handle.Data.Add(TSharedPtr<FGameplayAbilityTargetData>(TargetData))
24   Если (ShouldBroadcastAbilityTaskDelegates())
26     Вызывает OnOverlap.Broadcast(Handle)
30   Вызывает EndTask()
```

<a id="sym-613418"></a>

## UAbilityTask_WaitOverlap::WaitForOverlap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitOverlap.cpp, строка 40 · function

```
UAbilityTask_WaitOverlap * UAbilityTask_WaitOverlap::WaitForOverlap(UGameplayAbility * OwningAbility)
```

AST · строки 40–44

```
42 Объявляет — UAbilityTask_WaitOverlap* MyObj = NewAbilityTask<UAbilityTask_WaitOverlap>(OwningAbility);
43 Возвращает MyObj
```

<a id="sym-613419"></a>

## UAbilityTask_WaitOverlap::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitOverlap.cpp, строка 46 · function

```
void UAbilityTask_WaitOverlap::Activate()
```

AST · строки 46–55

```
48 Вызывает SetWaitingOnAvatar()
50 Объявляет — UPrimitiveComponent* PrimComponent = GetComponent();
51 Если (PrimComponent)
53   Вызывает PrimComponent->OnComponentHit.AddDynamic(this, &UAbilityTask_WaitOverlap::OnHitCallback)
```

<a id="sym-613420"></a>

## UAbilityTask_WaitOverlap::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitOverlap.cpp, строка 57 · function

```
void UAbilityTask_WaitOverlap::OnDestroy(bool AbilityEnded)
```

AST · строки 57–66

```
59 Объявляет — UPrimitiveComponent* PrimComponent = GetComponent();
60 Если (PrimComponent)
62   Вызывает PrimComponent->OnComponentHit.RemoveDynamic(this, &UAbilityTask_WaitOverlap::OnHitCallback)
65 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-613421"></a>

## UAbilityTask_WaitOverlap::GetComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitOverlap.cpp, строка 68 · function

```
UPrimitiveComponent * UAbilityTask_WaitOverlap::GetComponent()
```

AST · строки 68–83

```
71 Объявляет — UPrimitiveComponent * PrimComponent = nullptr;
72 Объявляет — AActor* ActorOwner = GetAvatarActor();
73 Если (ActorOwner)
75   Записывает в PrimComponent значение Cast<UPrimitiveComponent>(ActorOwner->GetRootComponent())
76   Если (!PrimComponent)
78     Записывает в PrimComponent значение ActorOwner->FindComponentByClass<UPrimitiveComponent>()
82 Возвращает PrimComponent
```

<a id="sym-613422"></a>

## UAbilityTask_WaitTargetData::UAbilityTask_WaitTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 10 · function

```
UAbilityTask_WaitTargetData::UAbilityTask_WaitTargetData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-613423"></a>

## UAbilityTask_WaitTargetData::WaitTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 16 · function

```
UAbilityTask_WaitTargetData * UAbilityTask_WaitTargetData::WaitTargetData(UGameplayAbility * OwningAbility,FName TaskInstanceName,TEnumAsByte<EGameplayTargetingConfirmation::Type> ConfirmationType,TSubclassOf<AGameplayAbilityTargetActor> InTargetClass)
```

AST · строки 16–23

```
18 Объявляет — UAbilityTask_WaitTargetData* MyObj = NewAbilityTask<UAbilityTask_WaitTargetData>(OwningAbility, TaskInstanceName);
19 Записывает в MyObj->TargetClass значение InTargetClass
20 Записывает в MyObj->TargetActor значение nullptr
21 Записывает в MyObj->ConfirmationType значение ConfirmationType
22 Возвращает MyObj
```

<a id="sym-613424"></a>

## UAbilityTask_WaitTargetData::WaitTargetDataUsingActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 25 · function

```
UAbilityTask_WaitTargetData * UAbilityTask_WaitTargetData::WaitTargetDataUsingActor(UGameplayAbility * OwningAbility,FName TaskInstanceName,TEnumAsByte<EGameplayTargetingConfirmation::Type> ConfirmationType,AGameplayAbilityTargetActor * InTargetActor)
```

AST · строки 25–32

```
27 Объявляет — UAbilityTask_WaitTargetData* MyObj = NewAbilityTask<UAbilityTask_WaitTargetData>(OwningAbility, TaskInstanceName);
28 Записывает в MyObj->TargetClass значение nullptr
29 Записывает в MyObj->TargetActor значение InTargetActor
30 Записывает в MyObj->ConfirmationType значение ConfirmationType
31 Возвращает MyObj
```

<a id="sym-613425"></a>

## UAbilityTask_WaitTargetData::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 34 · function

```
void UAbilityTask_WaitTargetData::Activate()
```

AST · строки 34–73

```
37 Если (Ability && (TargetClass == nullptr))
39   Если (TargetActor)
41     Объявляет — AGameplayAbilityTargetActor* SpawnedActor = TargetActor;
42     Записывает в TargetClass значение SpawnedActor->GetClass()
44     Вызывает RegisterTargetDataCallbacks()
47     Если (!IsValidChecked(this))
49       Завершает вызов без значения
52     Если (ShouldSpawnTargetActor())
54       Вызывает InitializeTargetActor(SpawnedActor)
55       Вызывает FinalizeTargetActor(SpawnedActor)
59     Иначе
61       Записывает в TargetActor значение nullptr
64       Вызывает SpawnedActor->Destroy()
65       Записывает в SpawnedActor значение nullptr
68   Иначе
70     Вызывает EndTask()
```

<a id="sym-613426"></a>

## UAbilityTask_WaitTargetData::BeginSpawningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 75 · function

```
bool UAbilityTask_WaitTargetData::BeginSpawningActor(UGameplayAbility * OwningAbility,TSubclassOf<AGameplayAbilityTargetActor> InTargetClass,AGameplayAbilityTargetActor * & SpawnedActor)
```

AST · строки 75–103

```
77 Записывает в SpawnedActor значение nullptr
79 Если (Ability)
81   Если (ShouldSpawnTargetActor())
83     Объявляет — UClass* Class = *InTargetClass;
84     Если (Class != nullptr)
86       Если (UWorld* World = GEngine->GetWorldFromContextObject(OwningAbility, EGetWorldErrorMode::LogAndReturnNull))
88         Записывает в SpawnedActor значение World->SpawnActorDeferred<AGameplayAbilityTargetActor>(Class, FTransform::Identity, nullptr, nullptr, ESpawnActorCollisionHandlingMethod::AlwaysSpawn)
92     Если (SpawnedActor)
94       Записывает в TargetActor значение SpawnedActor
95       Вызывает InitializeTargetActor(SpawnedActor)
99   Вызывает RegisterTargetDataCallbacks()
102 Возвращает (SpawnedActor != nullptr)
```

<a id="sym-613427"></a>

## UAbilityTask_WaitTargetData::FinishSpawningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 105 · function

```
void UAbilityTask_WaitTargetData::FinishSpawningActor(UGameplayAbility * OwningAbility,AGameplayAbilityTargetActor * SpawnedActor)
```

AST · строки 105–118

```
107 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
108 Если (ASC && IsValid(SpawnedActor))
110   Вызывает check(TargetActor == SpawnedActor)
112   Объявляет — const FTransform SpawnTransform = ASC->GetOwner()->GetTransform();
114   Вызывает SpawnedActor->FinishSpawning(SpawnTransform)
116   Вызывает FinalizeTargetActor(SpawnedActor)
```

<a id="sym-613428"></a>

## UAbilityTask_WaitTargetData::ShouldSpawnTargetActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 120 · function

```
bool UAbilityTask_WaitTargetData::ShouldSpawnTargetActor() const
```

AST · строки 120–135

```
122 Вызывает check(TargetClass)
123 Вызывает check(Ability)
128 Объявляет — const AGameplayAbilityTargetActor* CDO = CastChecked<AGameplayAbilityTargetActor>(TargetClass->GetDefaultObject());
130 Объявляет — const bool bReplicates = CDO->GetIsReplicated();
131 Объявляет — const bool bIsLocallyControlled = Ability->GetCurrentActorInfo()->IsLocallyControlled();
132 Объявляет — const bool bShouldProduceTargetDataOnServer = CDO->ShouldProduceTargetDataOnServer;
134 Возвращает (bReplicates || bIsLocallyControlled || bShouldProduceTargetDataOnServer)
```

<a id="sym-613429"></a>

## UAbilityTask_WaitTargetData::InitializeTargetActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 137 · function

```
void UAbilityTask_WaitTargetData::InitializeTargetActor(AGameplayAbilityTargetActor * SpawnedActor) const
```

AST · строки 137–147

```
139 Вызывает check(SpawnedActor)
140 Вызывает check(Ability)
142 Записывает в SpawnedActor->PrimaryPC значение Ability->GetCurrentActorInfo()->PlayerController.Get()
145 Вызывает SpawnedActor->TargetDataReadyDelegate.AddUObject(const_cast<UAbilityTask_WaitTargetData*>(this), &UAbilityTask_WaitTargetData::OnTargetDataReadyCallback)
146 Вызывает SpawnedActor->CanceledDelegate.AddUObject(const_cast<UAbilityTask_WaitTargetData*>(this), &UAbilityTask_WaitTargetData::OnTargetDataCancelledCallback)
```

<a id="sym-613430"></a>

## UAbilityTask_WaitTargetData::FinalizeTargetActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 149 · function

```
void UAbilityTask_WaitTargetData::FinalizeTargetActor(AGameplayAbilityTargetActor * SpawnedActor) const
```

AST · строки 149–177

```
151 Вызывает check(SpawnedActor)
152 Вызывает check(Ability)
154 Если (UAbilitySystemComponent* ASC = AbilitySystemComponent.Get())
157   Вызывает ASC->SpawnedTargetActors.Push(SpawnedActor)
160 Вызывает SpawnedActor->StartTargeting(Ability)
162 Если (SpawnedActor->ShouldProduceTargetData())
167   Если (ConfirmationType == EGameplayTargetingConfirmation::Instant)
169     Вызывает SpawnedActor->ConfirmTargeting()
171   Иначе
171     Если (ConfirmationType == EGameplayTargetingConfirmation::UserConfirmed)
174       Вызывает SpawnedActor->BindToConfirmCancelInputs()
```

<a id="sym-613431"></a>

## UAbilityTask_WaitTargetData::RegisterTargetDataCallbacks

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 179 · function

```
void UAbilityTask_WaitTargetData::RegisterTargetDataCallbacks()
```

AST · строки 179–219

```
181 Если (!ensure(IsValidChecked(this)))
183   Завершает вызов без значения
186 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
187 Если (!ASC)
189   Завершает вызов без значения
192 Вызывает check(TargetClass)
193 Вызывает check(Ability)
195 Объявляет — const AGameplayAbilityTargetActor* CDO = CastChecked<AGameplayAbilityTargetActor>(TargetClass->GetDefaultObject());
197 Объявляет — const bool bIsLocallyControlled = Ability->GetCurrentActorInfo()->IsLocallyControlled();
198 Объявляет — const bool bShouldProduceTargetDataOnServer = CDO->ShouldProduceTargetDataOnServer;
202 Если (!bIsLocallyControlled)
205   Если (!bShouldProduceTargetDataOnServer)
207     Объявляет — FGameplayAbilitySpecHandle SpecHandle = GetAbilitySpecHandle();
208     Объявляет — FPredictionKey ActivationPredictionKey = GetActivationPredictionKey();
211     Вызывает ASC->AbilityTargetDataSetDelegate(SpecHandle, ActivationPredictionKey ).AddUObject(this, &UAbilityTask_WaitTargetData::OnTargetDataReplicatedCallback)
212     Вызывает ASC->AbilityTargetDataCancelledDelegate(SpecHandle, ActivationPredictionKey ).AddUObject(this, &UAbilityTask_WaitTargetData::OnTargetDataReplicatedCancelledCallback)
214     Вызывает ASC->CallReplicatedTargetDataDelegatesIfSet(SpecHandle, ActivationPredictionKey )
216     Вызывает SetWaitingOnRemotePlayerData()
```

<a id="sym-613432"></a>

## UAbilityTask_WaitTargetData::OnTargetDataReplicatedCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 222 · function

```
void UAbilityTask_WaitTargetData::OnTargetDataReplicatedCallback(const FGameplayAbilityTargetDataHandle & Data,FGameplayTag ActivationTag)
```

AST · строки 222–259

```
224 Объявляет — FGameplayAbilityTargetDataHandle MutableData = Data;
226 Если (UAbilitySystemComponent* ASC = AbilitySystemComponent.Get())
228   Вызывает ASC->ConsumeClientReplicatedTargetData(GetAbilitySpecHandle(), GetActivationPredictionKey())
240 Если (TargetActor && !TargetActor->OnReplicatedTargetDataReceived(MutableData))
242   Если (ShouldBroadcastAbilityTaskDelegates())
244     Вызывает Cancelled.Broadcast(MutableData)
247 Иначе
249   Если (ShouldBroadcastAbilityTaskDelegates())
251     Вызывает ValidData.Broadcast(MutableData)
255 Если (ConfirmationType != EGameplayTargetingConfirmation::CustomMulti)
257   Вызывает EndTask()
```

<a id="sym-613433"></a>

## UAbilityTask_WaitTargetData::OnTargetDataReplicatedCancelledCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 262 · function

```
void UAbilityTask_WaitTargetData::OnTargetDataReplicatedCancelledCallback()
```

AST · строки 262–269

```
264 Если (ShouldBroadcastAbilityTaskDelegates())
266   Вызывает Cancelled.Broadcast(FGameplayAbilityTargetDataHandle())
268 Вызывает EndTask()
```

<a id="sym-613434"></a>

## UAbilityTask_WaitTargetData::OnTargetDataReadyCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 272 · function

```
void UAbilityTask_WaitTargetData::OnTargetDataReadyCallback(const FGameplayAbilityTargetDataHandle & Data)
```

AST · строки 272–306

```
274 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
275 Если (!Ability || !ASC)
277   Завершает вызов без значения
280 Объявляет — FScopedPredictionWindow ScopedPrediction(ASC, ShouldReplicateDataToServer());
282 Объявляет — const FGameplayAbilityActorInfo* Info = Ability->GetCurrentActorInfo();
283 Если (IsPredictingClient())
285   Если (!TargetActor->ShouldProduceTargetDataOnServer)
287     Объявляет — FGameplayTag ApplicationTag;
288     Вызывает ASC->CallServerSetReplicatedTargetData(GetAbilitySpecHandle(), GetActivationPredictionKey(), Data, ApplicationTag, ASC->ScopedPredictionKey)
290   Иначе
290     Если (ConfirmationType == EGameplayTargetingConfirmation::UserConfirmed)
293       Вызывает ASC->ServerSetReplicatedEvent(EAbilityGenericReplicatedEvent::GenericConfirm, GetAbilitySpecHandle(), GetActivationPredictionKey(), ASC->ScopedPredictionKey)
297 Если (ShouldBroadcastAbilityTaskDelegates())
299   Вызывает ValidData.Broadcast(Data)
302 Если (ConfirmationType != EGameplayTargetingConfirmation::CustomMulti)
304   Вызывает EndTask()
```

<a id="sym-613435"></a>

## UAbilityTask_WaitTargetData::OnTargetDataCancelledCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 309 · function

```
void UAbilityTask_WaitTargetData::OnTargetDataCancelledCallback(const FGameplayAbilityTargetDataHandle & Data)
```

AST · строки 309–333

```
311 Объявляет — UAbilitySystemComponent* ASC = AbilitySystemComponent.Get();
312 Если (!ASC)
314   Завершает вызов без значения
317 Объявляет — FScopedPredictionWindow ScopedPrediction(ASC, IsPredictingClient());
319 Если (IsPredictingClient())
321   Если (!TargetActor->ShouldProduceTargetDataOnServer)
323     Вызывает ASC->ServerSetReplicatedTargetDataCancelled(GetAbilitySpecHandle(), GetActivationPredictionKey(), ASC->ScopedPredictionKey )
325   Иначе
328     Вызывает ASC->ServerSetReplicatedEvent(EAbilityGenericReplicatedEvent::GenericCancel, GetAbilitySpecHandle(), GetActivationPredictionKey(), ASC->ScopedPredictionKey)
331 Вызывает Cancelled.Broadcast(Data)
332 Вызывает EndTask()
```

<a id="sym-613436"></a>

## UAbilityTask_WaitTargetData::ExternalConfirm

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 336 · function

```
void UAbilityTask_WaitTargetData::ExternalConfirm(bool bEndTask)
```

AST · строки 336–346

```
338 Если (TargetActor)
340   Если (TargetActor->ShouldProduceTargetData())
342     Вызывает TargetActor->ConfirmTargetingAndContinue()
345 Вызывает Super::ExternalConfirm(bEndTask)
```

<a id="sym-613437"></a>

## UAbilityTask_WaitTargetData::ExternalCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 349 · function

```
void UAbilityTask_WaitTargetData::ExternalCancel()
```

AST · строки 349–356

```
351 Если (ShouldBroadcastAbilityTaskDelegates())
353   Вызывает Cancelled.Broadcast(FGameplayAbilityTargetDataHandle())
355 Вызывает Super::ExternalCancel()
```

<a id="sym-613438"></a>

## UAbilityTask_WaitTargetData::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 358 · function

```
void UAbilityTask_WaitTargetData::OnDestroy(bool AbilityEnded)
```

AST · строки 358–366

```
360 Если (TargetActor)
362   Вызывает TargetActor->Destroy()
365 Вызывает Super::OnDestroy(AbilityEnded)
```

<a id="sym-613439"></a>

## UAbilityTask_WaitTargetData::ShouldReplicateDataToServer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitTargetData.cpp, строка 368 · function

```
bool UAbilityTask_WaitTargetData::ShouldReplicateDataToServer() const
```

AST · строки 368–383

```
370 Если (!Ability || !TargetActor)
372   Возвращает false
376 Объявляет — const FGameplayAbilityActorInfo* Info = Ability->GetCurrentActorInfo();
377 Если (!Info->IsNetAuthority() && !TargetActor->ShouldProduceTargetDataOnServer)
379   Возвращает true
382 Возвращает false
```

<a id="sym-613440"></a>

## UAbilityTask_WaitVelocityChange::UAbilityTask_WaitVelocityChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitVelocityChange.cpp, строка 9 · function

```
UAbilityTask_WaitVelocityChange::UAbilityTask_WaitVelocityChange(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в bTickingTask значение true
```

<a id="sym-613441"></a>

## UAbilityTask_WaitVelocityChange::TickTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitVelocityChange.cpp, строка 15 · function

```
void UAbilityTask_WaitVelocityChange::TickTask(float DeltaTime)
```

AST · строки 15–35

```
17 Если (UMovementComponent* LocalMoveComp = CachedMovementComponent.Get())
19   Объявляет — float dot = FVector::DotProduct(Direction, LocalMoveComp->Velocity);
21   Если (dot > MinimumMagnitude)
23     Если (ShouldBroadcastAbilityTaskDelegates())
25       Вызывает OnVelocityChage.Broadcast()
27     Вызывает EndTask()
30 Иначе
32   Вызывает ABILITY_LOG(Warning, TEXT("UAbilityTask_WaitVelocityChange ticked without a valid movement component. ending."))
33   Вызывает EndTask()
```

<a id="sym-613442"></a>

## UAbilityTask_WaitVelocityChange::CreateWaitVelocityChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitVelocityChange.cpp, строка 37 · function

```
UAbilityTask_WaitVelocityChange * UAbilityTask_WaitVelocityChange::CreateWaitVelocityChange(UGameplayAbility * OwningAbility,FVector InDirection,float InMinimumMagnitude)
```

AST · строки 37–46

```
39 Объявляет — UAbilityTask_WaitVelocityChange* MyObj = NewAbilityTask<UAbilityTask_WaitVelocityChange>(OwningAbility);
41 Записывает в MyObj->MinimumMagnitude значение InMinimumMagnitude
42 Записывает в MyObj->Direction значение InDirection.GetSafeNormal()
45 Возвращает MyObj
```

<a id="sym-613443"></a>

## UAbilityTask_WaitVelocityChange::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Tasks/AbilityTask_WaitVelocityChange.cpp, строка 48 · function

```
void UAbilityTask_WaitVelocityChange::Activate()
```

AST · строки 48–53

```
50 Объявляет — const FGameplayAbilityActorInfo* ActorInfo = Ability->GetCurrentActorInfo();
51 Записывает в CachedMovementComponent значение ActorInfo->MovementComponent
52 Вызывает SetWaitingOnAvatar()
```

<a id="sym-613444"></a>

## FGameplayTagChangedEventWrapperSpecHandle::FGameplayTagChangedEventWrapperSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 17 · function

```
FGameplayTagChangedEventWrapperSpecHandle::FGameplayTagChangedEventWrapperSpecHandle()
```

AST · строки 17–20

```
18 Инициализирует — : Data(nullptr)
19 Пустое тело функции.
```

<a id="sym-613445"></a>

## FGameplayTagChangedEventWrapperSpecHandle::FGameplayTagChangedEventWrapperSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 22 · function

```
FGameplayTagChangedEventWrapperSpecHandle::FGameplayTagChangedEventWrapperSpecHandle(FGameplayTagChangedEventWrapperSpec * DataPtr)
```

AST · строки 22–25

```
23 Инициализирует — : Data(DataPtr)
24 Пустое тело функции.
```

<a id="sym-613446"></a>

## FGameplayTagChangedEventWrapperSpecHandle::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 27 · function

```
bool FGameplayTagChangedEventWrapperSpecHandle::operator ==(FGameplayTagChangedEventWrapperSpecHandle const & Other) const
```

AST · строки 27–32

```
29 Объявляет — const bool bBothValid = Data.IsValid() && Other.Data.IsValid();
30 Объявляет — const bool bBothInvalid = !Data.IsValid() && !Other.Data.IsValid();
31 Возвращает (bBothInvalid || (bBothValid && (Data.Get() == Other.Data.Get())))
```

<a id="sym-613447"></a>

## FGameplayTagChangedEventWrapperSpecHandle::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 34 · function

```
bool FGameplayTagChangedEventWrapperSpecHandle::operator !=(FGameplayTagChangedEventWrapperSpecHandle const & Other) const
```

AST · строки 34–37

```
36 Возвращает !(FGameplayTagChangedEventWrapperSpecHandle::operator==(Other))
```

<a id="sym-613448"></a>

## FGameplayTagChangedEventWrapperSpec::FGameplayTagChangedEventWrapperSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 39 · function

```
FGameplayTagChangedEventWrapperSpec::FGameplayTagChangedEventWrapperSpec(UAbilitySystemComponent * AbilitySystemComponent,FOnGameplayTagChangedEventWrapperSignature InGameplayTagChangedEventWrapperDelegate,EGameplayTagEventType::Type InTagListeningPolicy)
```

AST · строки 39–48

```
43 Инициализирует — : AbilitySystemComponentWk(AbilitySystemComponent) , GameplayTagChangedEventWrapperDelegate(InGameplayTagChangedEventWrapperDelegate) , TagListeningPolicy(InTagListeningPolicy) , DelegateBindings{}
47 Пустое тело функции.
```

<a id="sym-613449"></a>

## FGameplayTagChangedEventWrapperSpec::~FGameplayTagChangedEventWrapperSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 50 · function

```
FGameplayTagChangedEventWrapperSpec::~FGameplayTagChangedEventWrapperSpec()
```

AST · строки 50–70

```
52 Объявляет — const int32 RemainingDelegateBindingsCount = DelegateBindings.Num();
53 Если (RemainingDelegateBindingsCount > 0)
60   Объявляет — UAbilitySystemComponent* AbilitySystemComponent = AbilitySystemComponentWk.Get();
61   Если (IsValid(AbilitySystemComponent))
63     Вызывает ABILITY_LOG( Error, TEXT("~FGameplayTagChangedEventWrapperSpec: our bound spec is being destroyed but we still have %d delegate bindings bound to the ASC on '%s'! Please cache off the Bound delegate handle and unbind it when finished."), RemainingDelegateBindingsCount, *GetNameSafe(AbilitySystemComponent->GetOwner()))
```

<a id="sym-613450"></a>

## UAbilitySystemBlueprintLibrary::UAbilitySystemBlueprintLibrary

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 72 · function

```
UAbilitySystemBlueprintLibrary::UAbilitySystemBlueprintLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 72–75

```
73 Инициализирует — : Super(ObjectInitializer)
74 Пустое тело функции.
```

<a id="sym-613451"></a>

## UAbilitySystemBlueprintLibrary::GetAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 77 · function

```
UAbilitySystemComponent * UAbilitySystemBlueprintLibrary::GetAbilitySystemComponent(AActor * Actor)
```

Возвращает результат UAbilitySystemGlobals::GetAbilitySystemComponentFromActor с аргументами Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(Actor)
```

<a id="sym-613452"></a>

## UAbilitySystemBlueprintLibrary::SendGameplayEventToActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 82 · function

```
void UAbilitySystemBlueprintLibrary::SendGameplayEventToActor(AActor * Actor,FGameplayTag EventTag,FGameplayEventData Payload)
```

AST · строки 82–105

```
84 Если (::IsValid(Actor))
86   Объявляет — UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponent(Actor);
87   Если (AbilitySystemComponent != nullptr && IsValidChecked(AbilitySystemComponent))
89     Объявляет — using namespace UE::AbilitySystem::Private;
90     Если (EnumHasAnyFlags(static_cast<EAllowPredictiveGEFlags>(CVarAllowPredictiveGEFlagsValue), EAllowPredictiveGEFlags::AllowGameplayEventToApplyGE))
92       Объявляет — FScopedPredictionWindow NewScopedWindow(AbilitySystemComponent, true);
93       Вызывает AbilitySystemComponent->HandleGameplayEvent(EventTag, &Payload)
95     Иначе
97       Вызывает AbilitySystemComponent->HandleGameplayEvent(EventTag, &Payload)
100   Иначе
102     Вызывает ABILITY_LOG(Error, TEXT("UAbilitySystemBlueprintLibrary::SendGameplayEventToActor: Invalid ability system component retrieved from Actor %s. EventTag was %s"), *Actor->GetName(), *EventTag.ToString())
```

<a id="sym-613453"></a>

## UAbilitySystemBlueprintLibrary::BindEventWrapperToGameplayTagChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 107 · function

```
FGameplayTagChangedEventWrapperSpecHandle UAbilitySystemBlueprintLibrary::BindEventWrapperToGameplayTagChanged(UAbilitySystemComponent * AbilitySystemComponent,FGameplayTag Tag,FOnGameplayTagChangedEventWrapperSignature GameplayTagChangedEventWrapperDelegate,bool bExecuteImmediatelyIfTagApplied,EGameplayTagEventType::Type TagListeningPolicy)
```

AST · строки 107–142

```
114 Если (!::IsValid(AbilitySystemComponent))
116   Возвращает FGameplayTagChangedEventWrapperSpecHandle()
119 Объявляет — FGameplayTagChangedEventWrapperSpec* TagBindingSpec = new FGameplayTagChangedEventWrapperSpec(AbilitySystemComponent, GameplayTagChangedEventWrapperDelegate, TagListeningPolicy);
120 Объявляет — FGameplayTagChangedEventWrapperSpecHandle TagBindingHandle(TagBindingSpec);
123 Объявляет — const FDelegateHandle TagChangedDelegateHandle = AbilitySystemComponent->RegisterGameplayTagEvent(Tag, TagListeningPolicy).AddLambda( [GameplayTagChangedEventWrapperDelegate] (const FGameplayTag GameplayTag, int32 GameplayTagCount) { UAbilitySystemBlueprintLibrary::ProcessGameplayTagChangedEventWrapper(GameplayTag, GameplayTagCount, GameplayTagChangedEventWrapperDelegate); });
130 Вызывает TagBindingSpec->DelegateBindings.Add(Tag, TagChangedDelegateHandle)
132 Если (bExecuteImmediatelyIfTagApplied)
134   Объявляет — const int32 GameplayTagCount = AbilitySystemComponent->GetGameplayTagCount(Tag);
135   Если (GameplayTagCount > 0)
137     Вызывает GameplayTagChangedEventWrapperDelegate.ExecuteIfBound(Tag, GameplayTagCount)
141 Возвращает TagBindingHandle
```

<a id="sym-613454"></a>

## UAbilitySystemBlueprintLibrary::BindEventWrapperToGameplayTagChanged::__anon71e47e2b0102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 126 · function

```
UAbilitySystemBlueprintLibrary::BindEventWrapperToGameplayTagChanged::__anon71e47e2b0102(const FGameplayTag GameplayTag, int32 GameplayTagCount)
```

Лямбда AST · строки 126–128

```
124 Захват лямбды — [GameplayTagChangedEventWrapperDelegate]
127 Вызывает UAbilitySystemBlueprintLibrary::ProcessGameplayTagChangedEventWrapper(GameplayTag, GameplayTagCount, GameplayTagChangedEventWrapperDelegate)
```

<a id="sym-613455"></a>

## UAbilitySystemBlueprintLibrary::BindEventWrapperToAnyOfGameplayTagsChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 144 · function

```
FGameplayTagChangedEventWrapperSpecHandle UAbilitySystemBlueprintLibrary::BindEventWrapperToAnyOfGameplayTagsChanged(UAbilitySystemComponent * AbilitySystemComponent,const TArray<FGameplayTag> & Tags,FOnGameplayTagChangedEventWrapperSignature GameplayTagChangedEventWrapperDelegate,bool bExecuteImmediatelyIfTagApplied,EGameplayTagEventType::Type TagListeningPolicy)
```

AST · строки 144–188

```
151 Если (!::IsValid(AbilitySystemComponent))
153   Возвращает FGameplayTagChangedEventWrapperSpecHandle()
156 Объявляет — FGameplayTagChangedEventWrapperSpec* TagBindingSpec = new FGameplayTagChangedEventWrapperSpec(AbilitySystemComponent, GameplayTagChangedEventWrapperDelegate, TagListeningPolicy);
157 Объявляет — FGameplayTagChangedEventWrapperSpecHandle TagBindingHandle(TagBindingSpec);
159 Вызывает TagBindingSpec->DelegateBindings.Reserve(Tags.Num())
162 Перебор — for (const FGameplayTag& Tag : Tags)
165   Объявляет — const FDelegateHandle TagChangedDelegateHandle = AbilitySystemComponent->RegisterGameplayTagEvent(Tag, TagListeningPolicy).AddLambda( [GameplayTagChangedEventWrapperDelegate] (const FGameplayTag GameplayTag, int32 GameplayTagCount) { UAbilitySystemBlueprintLibrary::ProcessGameplayTagChangedEventWrapper(GameplayTag, GameplayTagCount, GameplayTagChangedEventWrapperDelegate); });
172   Вызывает TagBindingSpec->DelegateBindings.Add(Tag, TagChangedDelegateHandle)
175 Если (bExecuteImmediatelyIfTagApplied)
177   Перебор — for (const FGameplayTag& Tag : Tags)
179     Объявляет — const int32 GameplayTagCount = AbilitySystemComponent->GetGameplayTagCount(Tag);
180     Если (GameplayTagCount > 0)
182       Вызывает GameplayTagChangedEventWrapperDelegate.ExecuteIfBound(Tag, GameplayTagCount)
187 Возвращает TagBindingHandle
```

<a id="sym-613456"></a>

## UAbilitySystemBlueprintLibrary::BindEventWrapperToAnyOfGameplayTagsChanged::__anon71e47e2b0202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 168 · function

```
UAbilitySystemBlueprintLibrary::BindEventWrapperToAnyOfGameplayTagsChanged::__anon71e47e2b0202(const FGameplayTag GameplayTag, int32 GameplayTagCount)
```

Лямбда AST · строки 168–170

```
166 Захват лямбды — [GameplayTagChangedEventWrapperDelegate]
169 Вызывает UAbilitySystemBlueprintLibrary::ProcessGameplayTagChangedEventWrapper(GameplayTag, GameplayTagCount, GameplayTagChangedEventWrapperDelegate)
```

<a id="sym-613457"></a>

## UAbilitySystemBlueprintLibrary::BindEventWrapperToAnyOfGameplayTagContainerChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 190 · function

```
FGameplayTagChangedEventWrapperSpecHandle UAbilitySystemBlueprintLibrary::BindEventWrapperToAnyOfGameplayTagContainerChanged(UAbilitySystemComponent * AbilitySystemComponent,const FGameplayTagContainer TagContainer,FOnGameplayTagChangedEventWrapperSignature GameplayTagChangedEventWrapperDelegate,bool bExecuteImmediatelyIfTagApplied,EGameplayTagEventType::Type TagListeningPolicy)
```

AST · строки 190–201

```
197 Объявляет — TArray<FGameplayTag> Tags;
198 Вызывает TagContainer.GetGameplayTagArray(Tags)
200 Возвращает BindEventWrapperToAnyOfGameplayTagsChanged(AbilitySystemComponent, Tags, GameplayTagChangedEventWrapperDelegate, bExecuteImmediatelyIfTagApplied, TagListeningPolicy)
```

<a id="sym-613458"></a>

## UAbilitySystemBlueprintLibrary::UnbindAllGameplayTagChangedEventWrappersForHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 203 · function

```
void UAbilitySystemBlueprintLibrary::UnbindAllGameplayTagChangedEventWrappersForHandle(FGameplayTagChangedEventWrapperSpecHandle Handle)
```

AST · строки 203–223

```
205 Объявляет — FGameplayTagChangedEventWrapperSpec* GameplayTagChangedEventDataPtr = Handle.Data.Get();
206 Если (GameplayTagChangedEventDataPtr == nullptr)
208   Завершает вызов без значения
211 Объявляет — UAbilitySystemComponent* AbilitySystemComponent = GameplayTagChangedEventDataPtr->AbilitySystemComponentWk.Get();
212 Если (AbilitySystemComponent == nullptr)
214   Завершает вызов без значения
217 Цикл — for (auto Iterator = GameplayTagChangedEventDataPtr->DelegateBindings.CreateConstIterator(); Iterator; ++Iterator)
219   Вызывает AbilitySystemComponent->UnregisterGameplayTagEvent(Iterator->Value, Iterator->Key, GameplayTagChangedEventDataPtr->TagListeningPolicy)
222 Вызывает GameplayTagChangedEventDataPtr->DelegateBindings.Reset()
```

<a id="sym-613459"></a>

## UAbilitySystemBlueprintLibrary::UnbindGameplayTagChangedEventWrapperForHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 225 · function

```
void UAbilitySystemBlueprintLibrary::UnbindGameplayTagChangedEventWrapperForHandle(FGameplayTag Tag,FGameplayTagChangedEventWrapperSpecHandle Handle)
```

AST · строки 225–250

```
227 Объявляет — FGameplayTagChangedEventWrapperSpec* GameplayTagChangedEventDataPtr = Handle.Data.Get();
228 Если (GameplayTagChangedEventDataPtr == nullptr)
230   Завершает вызов без значения
233 Объявляет — UAbilitySystemComponent* AbilitySystemComponent = GameplayTagChangedEventDataPtr->AbilitySystemComponentWk.Get();
234 Если (AbilitySystemComponent == nullptr)
236   Завершает вызов без значения
239 Цикл — for (auto DelegateBindingIterator = GameplayTagChangedEventDataPtr->DelegateBindings.CreateIterator(); DelegateBindingIterator; ++DelegateBindingIterator)
241   Объявляет — const FGameplayTag& BoundTag = DelegateBindingIterator->Key;
242   Если (!BoundTag.MatchesTagExact(Tag))
244     Переходит к следующей итерации — continue;
247   Вызывает AbilitySystemComponent->UnregisterGameplayTagEvent(DelegateBindingIterator->Value, BoundTag, GameplayTagChangedEventDataPtr->TagListeningPolicy)
248   Вызывает DelegateBindingIterator.RemoveCurrent()
```

<a id="sym-613460"></a>

## UAbilitySystemBlueprintLibrary::ProcessGameplayTagChangedEventWrapper

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 252 · function

```
void UAbilitySystemBlueprintLibrary::ProcessGameplayTagChangedEventWrapper(const FGameplayTag GameplayTag,int32 GameplayTagCount,FOnGameplayTagChangedEventWrapperSignature GameplayTagChangedEventWrapperDelegate)
```

Передаёт управление GameplayTagChangedEventWrapperDelegate.ExecuteIfBound с аргументами GameplayTag, GameplayTagCount. Сам вызов записан как отдельная инструкция.

AST · строки 252–258

```
257 Вызывает GameplayTagChangedEventWrapperDelegate.ExecuteIfBound(GameplayTag, GameplayTagCount)
```

<a id="sym-613461"></a>

## UAbilitySystemBlueprintLibrary::IsValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 260 · function

```
bool UAbilitySystemBlueprintLibrary::IsValid(FGameplayAttribute Attribute)
```

Возвращает результат Attribute.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает Attribute.IsValid()
```

<a id="sym-613462"></a>

## UAbilitySystemBlueprintLibrary::GetFloatAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 265 · function

```
float UAbilitySystemBlueprintLibrary::GetFloatAttribute(const AActor * Actor,FGameplayAttribute Attribute,bool & bSuccessfullyFoundAttribute)
```

AST · строки 265–270

```
267 Объявляет — const UAbilitySystemComponent* const AbilitySystem = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(Actor);
269 Возвращает GetFloatAttributeFromAbilitySystemComponent(AbilitySystem, Attribute, bSuccessfullyFoundAttribute)
```

<a id="sym-613463"></a>

## UAbilitySystemBlueprintLibrary::GetFloatAttributeFromAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 272 · function

```
float UAbilitySystemBlueprintLibrary::GetFloatAttributeFromAbilitySystemComponent(const UAbilitySystemComponent * AbilitySystem,FGameplayAttribute Attribute,bool & bSuccessfullyFoundAttribute)
```

AST · строки 272–284

```
274 Записывает в bSuccessfullyFoundAttribute значение true
276 Если (!AbilitySystem || !AbilitySystem->HasAttributeSetForAttribute(Attribute))
278   Записывает в bSuccessfullyFoundAttribute значение false
279   Возвращает 0.f
282 Объявляет — const float Result = AbilitySystem->GetNumericAttribute(Attribute);
283 Возвращает Result
```

<a id="sym-613464"></a>

## UAbilitySystemBlueprintLibrary::GetFloatAttributeBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 286 · function

```
float UAbilitySystemBlueprintLibrary::GetFloatAttributeBase(const AActor * Actor,FGameplayAttribute Attribute,bool & bSuccessfullyFoundAttribute)
```

AST · строки 286–290

```
288 Объявляет — const UAbilitySystemComponent* const AbilitySystem = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(Actor);
289 Возвращает GetFloatAttributeBaseFromAbilitySystemComponent(AbilitySystem, Attribute, bSuccessfullyFoundAttribute)
```

<a id="sym-613465"></a>

## UAbilitySystemBlueprintLibrary::GetFloatAttributeBaseFromAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 292 · function

```
float UAbilitySystemBlueprintLibrary::GetFloatAttributeBaseFromAbilitySystemComponent(const UAbilitySystemComponent * AbilitySystemComponent,FGameplayAttribute Attribute,bool & bSuccessfullyFoundAttribute)
```

AST · строки 292–304

```
294 Объявляет — float Result = 0.f;
295 Записывает в bSuccessfullyFoundAttribute значение false
297 Если (AbilitySystemComponent && AbilitySystemComponent->HasAttributeSetForAttribute(Attribute))
299   Записывает в bSuccessfullyFoundAttribute значение true
300   Записывает в Result значение AbilitySystemComponent->GetNumericAttributeBase(Attribute)
303 Возвращает Result
```

<a id="sym-613466"></a>

## UAbilitySystemBlueprintLibrary::EvaluateAttributeValueWithTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 306 · function

```
float UAbilitySystemBlueprintLibrary::EvaluateAttributeValueWithTags(UAbilitySystemComponent * AbilitySystem,FGameplayAttribute Attribute,const FGameplayTagContainer & SourceTags,const FGameplayTagContainer & TargetTags,bool & bSuccess)
```

AST · строки 306–328

```
308 Объявляет — float RetVal = 0.f;
309 Если (!AbilitySystem || !AbilitySystem->HasAttributeSetForAttribute(Attribute))
311   Записывает в bSuccess значение false
312   Возвращает RetVal
315 Объявляет — FGameplayEffectAttributeCaptureDefinition Capture(Attribute, EGameplayEffectAttributeCaptureSource::Source, true);
317 Объявляет — FGameplayEffectAttributeCaptureSpec CaptureSpec(Capture);
318 Вызывает AbilitySystem->CaptureAttributeForGameplayEffect(CaptureSpec)
320 Объявляет — FAggregatorEvaluateParameters EvalParams;
322 Записывает в EvalParams.SourceTags значение &SourceTags
323 Записывает в EvalParams.TargetTags значение &TargetTags
325 Записывает в bSuccess значение CaptureSpec.AttemptCalculateAttributeMagnitude(EvalParams, RetVal)
327 Возвращает RetVal
```

<a id="sym-613467"></a>

## UAbilitySystemBlueprintLibrary::EvaluateAttributeValueWithTagsAndBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 330 · function

```
float UAbilitySystemBlueprintLibrary::EvaluateAttributeValueWithTagsAndBase(UAbilitySystemComponent * AbilitySystem,FGameplayAttribute Attribute,const FGameplayTagContainer & SourceTags,const FGameplayTagContainer & TargetTags,float BaseValue,bool & bSuccess)
```

AST · строки 330–352

```
332 Объявляет — float RetVal = 0.f;
333 Если (!AbilitySystem || !AbilitySystem->HasAttributeSetForAttribute(Attribute))
335   Записывает в bSuccess значение false
336   Возвращает RetVal
339 Объявляет — FGameplayEffectAttributeCaptureDefinition Capture(Attribute, EGameplayEffectAttributeCaptureSource::Source, true);
341 Объявляет — FGameplayEffectAttributeCaptureSpec CaptureSpec(Capture);
342 Вызывает AbilitySystem->CaptureAttributeForGameplayEffect(CaptureSpec)
344 Объявляет — FAggregatorEvaluateParameters EvalParams;
346 Записывает в EvalParams.SourceTags значение &SourceTags
347 Записывает в EvalParams.TargetTags значение &TargetTags
349 Записывает в bSuccess значение CaptureSpec.AttemptCalculateAttributeMagnitudeWithBase(EvalParams, BaseValue, RetVal)
351 Возвращает RetVal
```

<a id="sym-613468"></a>

## UAbilitySystemBlueprintLibrary::EqualEqual_GameplayAttributeGameplayAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 354 · function

```
bool UAbilitySystemBlueprintLibrary::EqualEqual_GameplayAttributeGameplayAttribute(FGameplayAttribute AttributeA,FGameplayAttribute AttributeB)
```

AST · строки 354–357

```
356 Возвращает (AttributeA == AttributeB)
```

<a id="sym-613469"></a>

## UAbilitySystemBlueprintLibrary::NotEqual_GameplayAttributeGameplayAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 359 · function

```
bool UAbilitySystemBlueprintLibrary::NotEqual_GameplayAttributeGameplayAttribute(FGameplayAttribute AttributeA,FGameplayAttribute AttributeB)
```

AST · строки 359–362

```
361 Возвращает (AttributeA != AttributeB)
```

<a id="sym-613470"></a>

## UAbilitySystemBlueprintLibrary::GetDebugStringFromGameplayAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 364 · function

```
FString UAbilitySystemBlueprintLibrary::GetDebugStringFromGameplayAttribute(const FGameplayAttribute & Attribute)
```

AST · строки 364–372

```
366 Если (const UClass* AttributeSetClass = Attribute.GetAttributeSetClass())
368   Возвращает FString::Format(TEXT("{0}.{1}"), { AttributeSetClass->GetName(), Attribute.GetName() })
371 Возвращает Attribute.GetName()
```

<a id="sym-613471"></a>

## UAbilitySystemBlueprintLibrary::AppendTargetDataHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 374 · function

```
FGameplayAbilityTargetDataHandle UAbilitySystemBlueprintLibrary::AppendTargetDataHandle(FGameplayAbilityTargetDataHandle TargetHandle,const FGameplayAbilityTargetDataHandle & HandleToAdd)
```

AST · строки 374–378

```
376 Вызывает TargetHandle.Append(HandleToAdd)
377 Возвращает TargetHandle
```

<a id="sym-613472"></a>

## UAbilitySystemBlueprintLibrary::AbilityTargetDataFromLocations

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 380 · function

```
FGameplayAbilityTargetDataHandle UAbilitySystemBlueprintLibrary::AbilityTargetDataFromLocations(const FGameplayAbilityTargetingLocationInfo & SourceLocation,const FGameplayAbilityTargetingLocationInfo & TargetLocation)
```

AST · строки 380–391

```
383 Объявляет — FGameplayAbilityTargetData_LocationInfo* NewData = new FGameplayAbilityTargetData_LocationInfo();
384 Записывает в NewData->SourceLocation значение SourceLocation
385 Записывает в NewData->TargetLocation значение TargetLocation
388 Объявляет — FGameplayAbilityTargetDataHandle Handle;
389 Вызывает Handle.Data.Add(TSharedPtr<FGameplayAbilityTargetData_LocationInfo>(NewData))
390 Возвращает Handle
```

<a id="sym-613473"></a>

## UAbilitySystemBlueprintLibrary::AbilityTargetDataFromActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 393 · function

```
FGameplayAbilityTargetDataHandle UAbilitySystemBlueprintLibrary::AbilityTargetDataFromActor(AActor * Actor)
```

AST · строки 393–400

```
396 Объявляет — FGameplayAbilityTargetData_ActorArray* NewData = new FGameplayAbilityTargetData_ActorArray();
397 Вызывает NewData->TargetActorArray.Add(Actor)
398 Объявляет — FGameplayAbilityTargetDataHandle Handle(NewData);
399 Возвращает Handle
```

<a id="sym-613474"></a>

## UAbilitySystemBlueprintLibrary::AbilityTargetDataFromActorArray

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 401 · function

```
FGameplayAbilityTargetDataHandle UAbilitySystemBlueprintLibrary::AbilityTargetDataFromActorArray(const TArray<AActor * > & ActorArray,bool OneTargetPerHandle)
```

AST · строки 401–428

```
404 Если (OneTargetPerHandle)
406   Объявляет — FGameplayAbilityTargetDataHandle Handle;
407   Цикл — for (int32 i = 0; i < ActorArray.Num(); ++i)
409     Если (::IsValid(ActorArray[i]))
411       Объявляет — FGameplayAbilityTargetDataHandle TempHandle = AbilityTargetDataFromActor(ActorArray[i]);
412       Вызывает Handle.Append(TempHandle)
415   Возвращает Handle
417 Иначе
419   Объявляет — FGameplayAbilityTargetData_ActorArray* NewData = new FGameplayAbilityTargetData_ActorArray();
420   Вызывает NewData->TargetActorArray.Reset()
421   Перебор — for (auto Actor : ActorArray)
423     Вызывает NewData->TargetActorArray.Add(Actor)
425   Объявляет — FGameplayAbilityTargetDataHandle Handle(NewData);
426   Возвращает Handle
```

<a id="sym-613475"></a>

## UAbilitySystemBlueprintLibrary::FilterTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 430 · function

```
FGameplayAbilityTargetDataHandle UAbilitySystemBlueprintLibrary::FilterTargetData(const FGameplayAbilityTargetDataHandle & TargetDataHandle,FGameplayTargetDataFilterHandle FilterHandle)
```

AST · строки 430–464

```
432 Объявляет — FGameplayAbilityTargetDataHandle ReturnDataHandle;
434 Цикл — for (int32 i = 0; TargetDataHandle.IsValid(i); ++i)
436   Объявляет — const FGameplayAbilityTargetData* UnfilteredData = TargetDataHandle.Get(i);
437   Вызывает check(UnfilteredData)
438   Объявляет — const TArray<TWeakObjectPtr<AActor>> UnfilteredActors = UnfilteredData->GetActors();
439   Если (UnfilteredActors.Num() > 0)
441     Объявляет — TArray<TWeakObjectPtr<AActor>> FilteredActors = UnfilteredActors.FilterByPredicate(FilterHandle);
442     Если (FilteredActors.Num() > 0)
445       Объявляет — const UScriptStruct* ScriptStruct = UnfilteredData->GetScriptStruct();
446       Объявляет — FGameplayAbilityTargetData* NewData = (FGameplayAbilityTargetData*)FMemory::Malloc(ScriptStruct->GetCppStructOps()->GetSize());
447       Вызывает ScriptStruct->InitializeStruct(NewData)
448       Вызывает ScriptStruct->CopyScriptStruct(NewData, UnfilteredData)
449       Вызывает ReturnDataHandle.Data.Add(TSharedPtr<FGameplayAbilityTargetData>(NewData, FGameplayAbilityTargetDataDeleter()))
450       Если (FilteredActors.Num() < UnfilteredActors.Num())
453         Если (!NewData->SetActors(FilteredActors))
456           Вызывает check(false)
463 Возвращает ReturnDataHandle
```

<a id="sym-613476"></a>

## UAbilitySystemBlueprintLibrary::MakeFilterHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 466 · function

```
FGameplayTargetDataFilterHandle UAbilitySystemBlueprintLibrary::MakeFilterHandle(FGameplayTargetDataFilter Filter,AActor * FilterActor)
```

AST · строки 466–473

```
468 Объявляет — FGameplayTargetDataFilterHandle FilterHandle;
469 Объявляет — FGameplayTargetDataFilter* NewFilter = new FGameplayTargetDataFilter(Filter);
470 Вызывает NewFilter->InitializeFilterContext(FilterActor)
471 Записывает в FilterHandle.Filter значение TSharedPtr<FGameplayTargetDataFilter>(NewFilter)
472 Возвращает FilterHandle
```

<a id="sym-613477"></a>

## UAbilitySystemBlueprintLibrary::MakeSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 475 · function

```
FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::MakeSpecHandle(UGameplayEffect * InGameplayEffect,AActor * InInstigator,AActor * InEffectCauser,float InLevel)
```

AST · строки 475–490

```
477 Если (InGameplayEffect)
479   Объявляет — FGameplayEffectContext* EffectContext = UAbilitySystemGlobals::Get().AllocGameplayEffectContext();
480   Вызывает EffectContext->AddInstigator(InInstigator, InEffectCauser)
481   Возвращает FGameplayEffectSpecHandle(new FGameplayEffectSpec(InGameplayEffect, FGameplayEffectContextHandle(EffectContext), InLevel))
484 Объявляет — const FString InstigatorName = InInstigator ? InInstigator->GetActorNameOrLabel() : TEXT("None");
485 Объявляет — const FString CauserName = InEffectCauser ? InEffectCauser->GetActorNameOrLabel() : TEXT("None");
487 Вызывает ABILITY_LOG(Warning, TEXT("[%hs] called with null GameplayEffect. Instigator: %s, Causer: %s"), __func__, *InstigatorName, *CauserName)
489 Возвращает FGameplayEffectSpecHandle()
```

<a id="sym-613478"></a>

## UAbilitySystemBlueprintLibrary::MakeSpecHandleByClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 492 · function

```
FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::MakeSpecHandleByClass(TSubclassOf<UGameplayEffect> GameplayEffect,AActor * Instigator,AActor * EffectCauser,float Level)
```

AST · строки 492–504

```
494 Если (const UGameplayEffect* GameplayEffectCDO = GameplayEffect.GetDefaultObject())
496   Объявляет — FGameplayEffectContext* EffectContext = UAbilitySystemGlobals::Get().AllocGameplayEffectContext();
497   Вызывает EffectContext->AddInstigator(Instigator, EffectCauser)
499   Возвращает FGameplayEffectSpecHandle(new FGameplayEffectSpec(GameplayEffectCDO, FGameplayEffectContextHandle(EffectContext), Level))
502 Вызывает ABILITY_LOG(Warning, TEXT("%hs was called with invalid GameplayEffect"), __func__)
503 Возвращает FGameplayEffectSpecHandle()
```

<a id="sym-613479"></a>

## UAbilitySystemBlueprintLibrary::CloneSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 506 · function

```
FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::CloneSpecHandle(AActor * InNewInstigator,AActor * InEffectCauser,FGameplayEffectSpecHandle GameplayEffectSpecHandle_Clone)
```

AST · строки 506–512

```
508 Объявляет — FGameplayEffectContext* EffectContext = UAbilitySystemGlobals::Get().AllocGameplayEffectContext();
509 Вызывает EffectContext->AddInstigator(InNewInstigator, InEffectCauser)
511 Возвращает FGameplayEffectSpecHandle(new FGameplayEffectSpec(*GameplayEffectSpecHandle_Clone.Data.Get(), FGameplayEffectContextHandle(EffectContext)))
```

<a id="sym-613480"></a>

## UAbilitySystemBlueprintLibrary::AbilityTargetDataFromHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 515 · function

```
FGameplayAbilityTargetDataHandle UAbilitySystemBlueprintLibrary::AbilityTargetDataFromHitResult(const FHitResult & HitResult)
```

AST · строки 515–525

```
518 Объявляет — FGameplayAbilityTargetData_SingleTargetHit* TargetData = new FGameplayAbilityTargetData_SingleTargetHit(HitResult);
521 Объявляет — FGameplayAbilityTargetDataHandle Handle;
522 Вызывает Handle.Data.Add(TSharedPtr<FGameplayAbilityTargetData>(TargetData))
524 Возвращает Handle
```

<a id="sym-613481"></a>

## UAbilitySystemBlueprintLibrary::GetDataCountFromTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 527 · function

```
int32 UAbilitySystemBlueprintLibrary::GetDataCountFromTargetData(const FGameplayAbilityTargetDataHandle & TargetData)
```

Возвращает результат TargetData.Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает TargetData.Data.Num()
```

<a id="sym-613482"></a>

## UAbilitySystemBlueprintLibrary::GetActorsFromTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 532 · function

```
TArray<AActor * > UAbilitySystemBlueprintLibrary::GetActorsFromTargetData(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

AST · строки 532–549

```
534 Если (TargetData.Data.IsValidIndex(Index))
536   Объявляет — const FGameplayAbilityTargetData* Data = TargetData.Data[Index].Get();
537   Объявляет — TArray<AActor*> ResolvedArray;
538   Если (Data)
540     Объявляет — TArray<TWeakObjectPtr<AActor>> WeakArray = Data->GetActors();
541     Перебор — for (TWeakObjectPtr<AActor>& WeakPtr : WeakArray)
543       Вызывает ResolvedArray.Add(WeakPtr.Get())
546   Возвращает ResolvedArray
548 Возвращает TArray<AActor*>()
```

<a id="sym-613483"></a>

## UAbilitySystemBlueprintLibrary::GetAllActorsFromTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 551 · function

```
TArray<AActor * > UAbilitySystemBlueprintLibrary::GetAllActorsFromTargetData(const FGameplayAbilityTargetDataHandle & TargetData)
```

AST · строки 551–570

```
553 Объявляет — TArray<AActor*> Result;
554 Цикл — for (int32 TargetDataIndex = 0; TargetDataIndex < TargetData.Data.Num(); ++TargetDataIndex)
556   Если (TargetData.Data.IsValidIndex(TargetDataIndex))
558     Объявляет — const FGameplayAbilityTargetData* DataAtIndex = TargetData.Data[TargetDataIndex].Get();
559     Если (DataAtIndex)
561       Объявляет — TArray<TWeakObjectPtr<AActor>> WeakArray = DataAtIndex->GetActors();
562       Перебор — for (TWeakObjectPtr<AActor>& WeakPtr : WeakArray)
564         Вызывает Result.Add(WeakPtr.Get())
569 Возвращает Result
```

<a id="sym-613484"></a>

## UAbilitySystemBlueprintLibrary::DoesTargetDataContainActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 572 · function

```
bool UAbilitySystemBlueprintLibrary::DoesTargetDataContainActor(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index,AActor * Actor)
```

AST · строки 572–590

```
574 Если (TargetData.Data.IsValidIndex(Index))
576   Объявляет — FGameplayAbilityTargetData* Data = TargetData.Data[Index].Get();
577   Если (Data)
579     Объявляет — TArray<TWeakObjectPtr<AActor>> WeakArray = Data->GetActors();
580     Перебор — for (TWeakObjectPtr<AActor>& WeakPtr : WeakArray)
582       Если (WeakPtr == Actor)
584         Возвращает true
589 Возвращает false
```

<a id="sym-613485"></a>

## UAbilitySystemBlueprintLibrary::TargetDataHasActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 592 · function

```
bool UAbilitySystemBlueprintLibrary::TargetDataHasActor(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

AST · строки 592–603

```
594 Если (TargetData.Data.IsValidIndex(Index))
596   Объявляет — FGameplayAbilityTargetData* Data = TargetData.Data[Index].Get();
597   Если (Data)
599     Возвращает (Data->GetActors().Num() > 0)
602 Возвращает false
```

<a id="sym-613486"></a>

## UAbilitySystemBlueprintLibrary::TargetDataHasHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 605 · function

```
bool UAbilitySystemBlueprintLibrary::TargetDataHasHitResult(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

AST · строки 605–616

```
607 Если (TargetData.Data.IsValidIndex(Index))
609   Объявляет — FGameplayAbilityTargetData* Data = TargetData.Data[Index].Get();
610   Если (Data)
612     Возвращает Data->HasHitResult()
615 Возвращает false
```

<a id="sym-613487"></a>

## UAbilitySystemBlueprintLibrary::GetHitResultFromTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 618 · function

```
FHitResult UAbilitySystemBlueprintLibrary::GetHitResultFromTargetData(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

AST · строки 618–634

```
620 Если (TargetData.Data.IsValidIndex(Index))
622   Объявляет — FGameplayAbilityTargetData* Data = TargetData.Data[Index].Get();
623   Если (Data)
625     Объявляет — const FHitResult* HitResultPtr = Data->GetHitResult();
626     Если (HitResultPtr)
628       Возвращает *HitResultPtr
633 Возвращает FHitResult()
```

<a id="sym-613488"></a>

## UAbilitySystemBlueprintLibrary::TargetDataHasOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 636 · function

```
bool UAbilitySystemBlueprintLibrary::TargetDataHasOrigin(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

AST · строки 636–649

```
638 Если (TargetData.Data.IsValidIndex(Index) == false)
640   Возвращает false
643 Объявляет — FGameplayAbilityTargetData* Data = TargetData.Data[Index].Get();
644 Если (Data)
646   Возвращает (Data->HasHitResult() || Data->HasOrigin())
648 Возвращает false
```

<a id="sym-613489"></a>

## UAbilitySystemBlueprintLibrary::GetTargetDataOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 651 · function

```
FTransform UAbilitySystemBlueprintLibrary::GetTargetDataOrigin(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

AST · строки 651–676

```
653 Если (TargetData.Data.IsValidIndex(Index) == false)
655   Возвращает FTransform::Identity
658 Объявляет — FGameplayAbilityTargetData* Data = TargetData.Data[Index].Get();
659 Если (Data)
661   Если (Data->HasOrigin())
663     Возвращает Data->GetOrigin()
665   Если (Data->HasHitResult())
667     Объявляет — const FHitResult* HitResultPtr = Data->GetHitResult();
668     Объявляет — FTransform ReturnTransform;
669     Вызывает ReturnTransform.SetLocation(HitResultPtr->TraceStart)
670     Вызывает ReturnTransform.SetRotation((HitResultPtr->Location - HitResultPtr->TraceStart).GetSafeNormal().Rotation().Quaternion())
671     Возвращает ReturnTransform
675 Возвращает FTransform::Identity
```

<a id="sym-613490"></a>

## UAbilitySystemBlueprintLibrary::TargetDataHasEndPoint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 678 · function

```
bool UAbilitySystemBlueprintLibrary::TargetDataHasEndPoint(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

AST · строки 678–689

```
680 Если (TargetData.Data.IsValidIndex(Index))
682   Объявляет — FGameplayAbilityTargetData* Data = TargetData.Data[Index].Get();
683   Если (Data)
685     Возвращает (Data->HasHitResult() || Data->HasEndPoint())
688 Возвращает false
```

<a id="sym-613491"></a>

## UAbilitySystemBlueprintLibrary::GetTargetDataEndPoint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 691 · function

```
FVector UAbilitySystemBlueprintLibrary::GetTargetDataEndPoint(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

AST · строки 691–711

```
693 Если (TargetData.Data.IsValidIndex(Index))
695   Объявляет — FGameplayAbilityTargetData* Data = TargetData.Data[Index].Get();
696   Если (Data)
698     Объявляет — const FHitResult* HitResultPtr = Data->GetHitResult();
699     Если (HitResultPtr)
701       Возвращает HitResultPtr->Location
703     Иначе
703       Если (Data->HasEndPoint())
705         Возвращает Data->GetEndPoint()
710 Возвращает FVector::ZeroVector
```

<a id="sym-613492"></a>

## UAbilitySystemBlueprintLibrary::GetTargetDataEndPointTransform

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 713 · function

```
FTransform UAbilitySystemBlueprintLibrary::GetTargetDataEndPointTransform(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

AST · строки 713–725

```
715 Если (TargetData.Data.IsValidIndex(Index))
717   Объявляет — FGameplayAbilityTargetData* Data = TargetData.Data[Index].Get();
718   Если (Data)
720     Возвращает Data->GetEndPointTransform()
724 Возвращает FTransform::Identity
```

<a id="sym-613493"></a>

## UAbilitySystemBlueprintLibrary::EffectContextIsValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 730 · function

```
bool UAbilitySystemBlueprintLibrary::EffectContextIsValid(FGameplayEffectContextHandle EffectContext)
```

Возвращает результат EffectContext.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 730–733

```
732 Возвращает EffectContext.IsValid()
```

<a id="sym-613494"></a>

## UAbilitySystemBlueprintLibrary::EffectContextIsInstigatorLocallyControlled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 735 · function

```
bool UAbilitySystemBlueprintLibrary::EffectContextIsInstigatorLocallyControlled(FGameplayEffectContextHandle EffectContext)
```

Возвращает результат EffectContext.IsLocallyControlled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–738

```
737 Возвращает EffectContext.IsLocallyControlled()
```

<a id="sym-613495"></a>

## UAbilitySystemBlueprintLibrary::EffectContextGetHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 740 · function

```
FHitResult UAbilitySystemBlueprintLibrary::EffectContextGetHitResult(FGameplayEffectContextHandle EffectContext)
```

AST · строки 740–748

```
742 Если (EffectContext.GetHitResult())
744   Возвращает *EffectContext.GetHitResult()
747 Возвращает FHitResult()
```

<a id="sym-613496"></a>

## UAbilitySystemBlueprintLibrary::EffectContextHasHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 750 · function

```
bool UAbilitySystemBlueprintLibrary::EffectContextHasHitResult(FGameplayEffectContextHandle EffectContext)
```

AST · строки 750–753

```
752 Возвращает EffectContext.GetHitResult() != NULL
```

<a id="sym-613497"></a>

## UAbilitySystemBlueprintLibrary::EffectContextAddHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 755 · function

```
void UAbilitySystemBlueprintLibrary::EffectContextAddHitResult(FGameplayEffectContextHandle EffectContext,FHitResult HitResult,bool bReset)
```

Передаёт управление EffectContext.AddHitResult с аргументами HitResult, bReset. Сам вызов записан как отдельная инструкция.

AST · строки 755–758

```
757 Вызывает EffectContext.AddHitResult(HitResult, bReset)
```

<a id="sym-613498"></a>

## UAbilitySystemBlueprintLibrary::EffectContextGetInstigatorActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 760 · function

```
AActor * UAbilitySystemBlueprintLibrary::EffectContextGetInstigatorActor(FGameplayEffectContextHandle EffectContext)
```

Возвращает результат EffectContext.GetInstigator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–763

```
762 Возвращает EffectContext.GetInstigator()
```

<a id="sym-613499"></a>

## UAbilitySystemBlueprintLibrary::EffectContextGetOriginalInstigatorActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 765 · function

```
AActor * UAbilitySystemBlueprintLibrary::EffectContextGetOriginalInstigatorActor(FGameplayEffectContextHandle EffectContext)
```

Возвращает результат EffectContext.GetOriginalInstigator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–768

```
767 Возвращает EffectContext.GetOriginalInstigator()
```

<a id="sym-613500"></a>

## UAbilitySystemBlueprintLibrary::EffectContextGetEffectCauser

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 770 · function

```
AActor * UAbilitySystemBlueprintLibrary::EffectContextGetEffectCauser(FGameplayEffectContextHandle EffectContext)
```

Возвращает результат EffectContext.GetEffectCauser без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 770–773

```
772 Возвращает EffectContext.GetEffectCauser()
```

<a id="sym-613501"></a>

## UAbilitySystemBlueprintLibrary::EffectContextGetSourceObject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 775 · function

```
UObject * UAbilitySystemBlueprintLibrary::EffectContextGetSourceObject(FGameplayEffectContextHandle EffectContext)
```

AST · строки 775–778

```
777 Возвращает const_cast<UObject*>( EffectContext.GetSourceObject() )
```

<a id="sym-613502"></a>

## UAbilitySystemBlueprintLibrary::EffectContextGetOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 780 · function

```
FVector UAbilitySystemBlueprintLibrary::EffectContextGetOrigin(FGameplayEffectContextHandle EffectContext)
```

AST · строки 780–788

```
782 Если (EffectContext.HasOrigin())
784   Возвращает EffectContext.GetOrigin()
787 Возвращает FVector::ZeroVector
```

<a id="sym-613503"></a>

## UAbilitySystemBlueprintLibrary::EffectContextSetOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 790 · function

```
void UAbilitySystemBlueprintLibrary::EffectContextSetOrigin(FGameplayEffectContextHandle EffectContext,FVector Origin)
```

Передаёт управление EffectContext.AddOrigin с аргументами Origin. Сам вызов записан как отдельная инструкция.

AST · строки 790–793

```
792 Вызывает EffectContext.AddOrigin(Origin)
```

<a id="sym-613504"></a>

## UAbilitySystemBlueprintLibrary::IsInstigatorLocallyControlled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 795 · function

```
bool UAbilitySystemBlueprintLibrary::IsInstigatorLocallyControlled(FGameplayCueParameters Parameters)
```

Возвращает результат Parameters.IsInstigatorLocallyControlled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 795–798

```
797 Возвращает Parameters.IsInstigatorLocallyControlled()
```

<a id="sym-613505"></a>

## UAbilitySystemBlueprintLibrary::IsInstigatorLocallyControlledPlayer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 800 · function

```
bool UAbilitySystemBlueprintLibrary::IsInstigatorLocallyControlledPlayer(FGameplayCueParameters Parameters)
```

Возвращает результат Parameters.IsInstigatorLocallyControlledPlayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–803

```
802 Возвращает Parameters.IsInstigatorLocallyControlledPlayer()
```

<a id="sym-613506"></a>

## UAbilitySystemBlueprintLibrary::GetActorCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 805 · function

```
int32 UAbilitySystemBlueprintLibrary::GetActorCount(FGameplayCueParameters Parameters)
```

AST · строки 805–808

```
807 Возвращает Parameters.EffectContext.GetActors().Num()
```

<a id="sym-613507"></a>

## UAbilitySystemBlueprintLibrary::GetActorByIndex

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 810 · function

```
AActor * UAbilitySystemBlueprintLibrary::GetActorByIndex(FGameplayCueParameters Parameters,int32 Index)
```

AST · строки 810–818

```
812 Объявляет — const TArray<TWeakObjectPtr<AActor>> WeakActors = Parameters.EffectContext.GetActors();
813 Если (WeakActors.IsValidIndex(Index))
815   Возвращает WeakActors[Index].Get()
817 Возвращает NULL
```

<a id="sym-613508"></a>

## UAbilitySystemBlueprintLibrary::GetHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 820 · function

```
FHitResult UAbilitySystemBlueprintLibrary::GetHitResult(FGameplayCueParameters Parameters)
```

AST · строки 820–828

```
822 Если (Parameters.EffectContext.GetHitResult())
824   Возвращает *Parameters.EffectContext.GetHitResult()
827 Возвращает FHitResult()
```

<a id="sym-613509"></a>

## UAbilitySystemBlueprintLibrary::HasHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 830 · function

```
bool UAbilitySystemBlueprintLibrary::HasHitResult(FGameplayCueParameters Parameters)
```

AST · строки 830–833

```
832 Возвращает Parameters.EffectContext.GetHitResult() != NULL
```

<a id="sym-613510"></a>

## UAbilitySystemBlueprintLibrary::ForwardGameplayCueToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 835 · function

```
void UAbilitySystemBlueprintLibrary::ForwardGameplayCueToTarget(TScriptInterface<IGameplayCueInterface> TargetCueInterface,EGameplayCueEvent::Type EventType,FGameplayCueParameters Parameters)
```

AST · строки 835–842

```
837 Объявляет — UObject* TargetObject = TargetCueInterface.GetObject();
838 Если (TargetCueInterface && TargetObject)
840   Вызывает TargetCueInterface->HandleGameplayCue(TargetObject, Parameters.OriginalTag, EventType, Parameters)
```

<a id="sym-613511"></a>

## UAbilitySystemBlueprintLibrary::GetInstigatorActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 844 · function

```
AActor * UAbilitySystemBlueprintLibrary::GetInstigatorActor(FGameplayCueParameters Parameters)
```

Возвращает результат Parameters.GetInstigator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–847

```
846 Возвращает Parameters.GetInstigator()
```

<a id="sym-613512"></a>

## UAbilitySystemBlueprintLibrary::GetInstigatorTransform

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 849 · function

```
FTransform UAbilitySystemBlueprintLibrary::GetInstigatorTransform(FGameplayCueParameters Parameters)
```

AST · строки 849–859

```
851 Объявляет — AActor* InstigatorActor = GetInstigatorActor(Parameters);
852 Если (InstigatorActor)
854   Возвращает InstigatorActor->GetTransform()
857 Вызывает ABILITY_LOG(Warning, TEXT("UAbilitySystemBlueprintLibrary::GetInstigatorTransform called on GameplayCue with no valid instigator"))
858 Возвращает FTransform::Identity
```

<a id="sym-613513"></a>

## UAbilitySystemBlueprintLibrary::GetOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 861 · function

```
FVector UAbilitySystemBlueprintLibrary::GetOrigin(FGameplayCueParameters Parameters)
```

AST · строки 861–869

```
863 Если (Parameters.EffectContext.HasOrigin())
865   Возвращает Parameters.EffectContext.GetOrigin()
868 Возвращает Parameters.Location
```

<a id="sym-613514"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayCueEndLocationAndNormal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 871 · function

```
bool UAbilitySystemBlueprintLibrary::GetGameplayCueEndLocationAndNormal(AActor * TargetActor,FGameplayCueParameters Parameters,FVector & Location,FVector & Normal)
```

AST · строки 871–893

```
873 Объявляет — FGameplayEffectContext* Data = Parameters.EffectContext.Get();
874 Если (Parameters.Location.IsNearlyZero() == false)
876   Записывает в Location значение Parameters.Location
877   Записывает в Normal значение Parameters.Normal
879 Иначе
879   Если (Data && Data->GetHitResult())
881     Записывает в Location значение Data->GetHitResult()->Location
882     Записывает в Normal значение Data->GetHitResult()->Normal
883     Возвращает true
885   Иначе
885     Если (TargetActor)
887       Записывает в Location значение TargetActor->GetActorLocation()
888       Записывает в Normal значение TargetActor->GetActorForwardVector()
889       Возвращает true
892 Возвращает false
```

<a id="sym-613515"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayCueDirection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 895 · function

```
bool UAbilitySystemBlueprintLibrary::GetGameplayCueDirection(AActor * TargetActor,FGameplayCueParameters Parameters,FVector & Direction)
```

AST · строки 895–931

```
897 Если (Parameters.Normal.IsNearlyZero() == false)
899   Записывает в Direction значение -Parameters.Normal
900   Возвращает true
903 Если (FGameplayEffectContext* Ctx = Parameters.EffectContext.Get())
905   Если (Ctx->GetHitResult())
908     Записывает в Direction значение (-1.f * Ctx->GetHitResult()->Normal)
909     Возвращает true
911   Иначе
911     Если (TargetActor && Ctx->HasOrigin())
914       Объявляет — FVector NewVec = (TargetActor->GetActorLocation() - Ctx->GetOrigin());
915       Вызывает NewVec.Normalize()
916       Записывает в Direction значение NewVec
917       Возвращает true
919     Иначе
919       Если (TargetActor && Ctx->GetEffectCauser())
922         Объявляет — FVector NewVec = (TargetActor->GetActorLocation() - Ctx->GetEffectCauser()->GetActorLocation());
923         Вызывает NewVec.Normalize()
924         Записывает в Direction значение NewVec
925         Возвращает true
929 Записывает в Direction значение FVector::ZeroVector
930 Возвращает false
```

<a id="sym-613516"></a>

## UAbilitySystemBlueprintLibrary::DoesGameplayCueMeetTagRequirements

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 933 · function

```
bool UAbilitySystemBlueprintLibrary::DoesGameplayCueMeetTagRequirements(FGameplayCueParameters Parameters,const FGameplayTagRequirements & SourceTagReqs,const FGameplayTagRequirements & TargetTagReqs)
```

AST · строки 933–937

```
935 Возвращает SourceTagReqs.RequirementsMet(Parameters.AggregatedSourceTags) && TargetTagReqs.RequirementsMet(Parameters.AggregatedSourceTags)
```

<a id="sym-613517"></a>

## UAbilitySystemBlueprintLibrary::MakeGameplayCueParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 939 · function

```
FGameplayCueParameters UAbilitySystemBlueprintLibrary::MakeGameplayCueParameters(float NormalizedMagnitude,float RawMagnitude,FGameplayEffectContextHandle EffectContext,FGameplayTag MatchedTagName,FGameplayTag OriginalTag,FGameplayTagContainer AggregatedSourceTags,FGameplayTagContainer AggregatedTargetTags,FVector Location,FVector Normal,AActor * Instigator,AActor * EffectCauser,UObject * SourceObject,UPhysicalMaterial * PhysicalMaterial,int32 GameplayEffectLevel,int32 AbilityLevel,USceneComponent * TargetAttachComponent,bool bReplicateLocationWhenUsingMinimalRepProxy)
```

AST · строки 939–960

```
941 Объявляет — FGameplayCueParameters Parameters;
942 Записывает в Parameters.NormalizedMagnitude значение NormalizedMagnitude
943 Записывает в Parameters.RawMagnitude значение RawMagnitude
944 Записывает в Parameters.EffectContext значение EffectContext
945 Записывает в Parameters.MatchedTagName значение MatchedTagName
946 Записывает в Parameters.OriginalTag значение OriginalTag
947 Записывает в Parameters.AggregatedSourceTags значение AggregatedSourceTags
948 Записывает в Parameters.AggregatedTargetTags значение AggregatedTargetTags
949 Записывает в Parameters.Location значение Location
950 Записывает в Parameters.Normal значение Normal
951 Записывает в Parameters.Instigator значение Instigator
952 Записывает в Parameters.EffectCauser значение EffectCauser
953 Записывает в Parameters.SourceObject значение SourceObject
954 Записывает в Parameters.PhysicalMaterial значение PhysicalMaterial
955 Записывает в Parameters.GameplayEffectLevel значение GameplayEffectLevel
956 Записывает в Parameters.AbilityLevel значение AbilityLevel
957 Записывает в Parameters.TargetAttachComponent значение TargetAttachComponent
958 Записывает в Parameters.bReplicateLocationWhenUsingMinimalRepProxy значение bReplicateLocationWhenUsingMinimalRepProxy
959 Возвращает Parameters
```

<a id="sym-613518"></a>

## UAbilitySystemBlueprintLibrary::BreakGameplayCueParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 962 · function

```
void UAbilitySystemBlueprintLibrary::BreakGameplayCueParameters(const struct FGameplayCueParameters & Parameters,float & NormalizedMagnitude,float & RawMagnitude,FGameplayEffectContextHandle & EffectContext,FGameplayTag & MatchedTagName,FGameplayTag & OriginalTag,FGameplayTagContainer & AggregatedSourceTags,FGameplayTagContainer & AggregatedTargetTags,FVector & Location,FVector & Normal,AActor * & Instigator,AActor * & EffectCauser,UObject * & SourceObject,UPhysicalMaterial * & PhysicalMaterial,int32 & GameplayEffectLevel,int32 & AbilityLevel,USceneComponent * & TargetAttachComponent,bool & bReplicateLocationWhenUsingMinimalRepProxy)
```

AST · строки 962–981

```
964 Записывает в NormalizedMagnitude значение Parameters.NormalizedMagnitude
965 Записывает в RawMagnitude значение Parameters.RawMagnitude
966 Записывает в EffectContext значение Parameters.EffectContext
967 Записывает в MatchedTagName значение Parameters.MatchedTagName
968 Записывает в OriginalTag значение Parameters.OriginalTag
969 Записывает в AggregatedSourceTags значение Parameters.AggregatedSourceTags
970 Записывает в AggregatedTargetTags значение Parameters.AggregatedTargetTags
971 Записывает в Location значение Parameters.Location
972 Записывает в Normal значение Parameters.Normal
973 Записывает в Instigator значение Parameters.Instigator.Get()
974 Записывает в EffectCauser значение Parameters.EffectCauser.Get()
975 Записывает в SourceObject значение const_cast<UObject*>(Parameters.SourceObject.Get())
976 Записывает в PhysicalMaterial значение const_cast<UPhysicalMaterial*>(Parameters.PhysicalMaterial.Get())
977 Записывает в GameplayEffectLevel значение Parameters.GameplayEffectLevel
978 Записывает в AbilityLevel значение Parameters.AbilityLevel
979 Записывает в TargetAttachComponent значение Parameters.TargetAttachComponent.Get()
980 Записывает в bReplicateLocationWhenUsingMinimalRepProxy значение Parameters.bReplicateLocationWhenUsingMinimalRepProxy
```

<a id="sym-613519"></a>

## UAbilitySystemBlueprintLibrary::AssignSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 985 · function

```
FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AssignSetByCallerMagnitude(FGameplayEffectSpecHandle SpecHandle,FName DataName,float Magnitude)
```

AST с фрагментами · строки 985–1002

```
987 Объявляет — FGameplayEffectSpec* Spec = SpecHandle.Data.Get();
988 Если (Spec)
990   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Spec->SetSetByCallerMagnitude(DataName, Magnitude);
994   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
996 Иначе
998   Вызывает ABILITY_LOG(Warning, TEXT("UAbilitySystemBlueprintLibrary::AssignSetByCallerMagnitude called with invalid SpecHandle"))
1001 Возвращает SpecHandle
```

<a id="sym-613520"></a>

## UAbilitySystemBlueprintLibrary::AssignTagSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1004 · function

```
FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AssignTagSetByCallerMagnitude(FGameplayEffectSpecHandle SpecHandle,FGameplayTag DataTag,float Magnitude)
```

AST · строки 1004–1017

```
1006 Объявляет — FGameplayEffectSpec* Spec = SpecHandle.Data.Get();
1007 Если (Spec)
1009   Вызывает Spec->SetSetByCallerMagnitude(DataTag, Magnitude)
1011 Иначе
1013   Вызывает ABILITY_LOG(Warning, TEXT("UAbilitySystemBlueprintLibrary::AssignSetByCallerTagMagnitude called with invalid SpecHandle"))
1016 Возвращает SpecHandle
```

<a id="sym-613521"></a>

## UAbilitySystemBlueprintLibrary::SetDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1019 · function

```
FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::SetDuration(FGameplayEffectSpecHandle SpecHandle,float Duration)
```

AST · строки 1019–1032

```
1021 Объявляет — FGameplayEffectSpec* Spec = SpecHandle.Data.Get();
1022 Если (Spec)
1024   Вызывает Spec->SetDuration(Duration, true)
1026 Иначе
1028   Вызывает ABILITY_LOG(Warning, TEXT("UAbilitySystemBlueprintLibrary::SetDuration called with invalid SpecHandle"))
1031 Возвращает SpecHandle
```

<a id="sym-613522"></a>

## UAbilitySystemBlueprintLibrary::AddGrantedTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1034 · function

```
FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AddGrantedTag(FGameplayEffectSpecHandle SpecHandle,FGameplayTag NewGameplayTag)
```

AST · строки 1034–1047

```
1036 Объявляет — FGameplayEffectSpec* Spec = SpecHandle.Data.Get();
1037 Если (Spec)
1039   Вызывает Spec->DynamicGrantedTags.AddTag(NewGameplayTag)
1041 Иначе
1043   Вызывает ABILITY_LOG(Warning, TEXT("UAbilitySystemBlueprintLibrary::AddGrantedTag called with invalid SpecHandle"))
1046 Возвращает SpecHandle
```

<a id="sym-613523"></a>

## UAbilitySystemBlueprintLibrary::AddGrantedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1049 · function

```
FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AddGrantedTags(FGameplayEffectSpecHandle SpecHandle,FGameplayTagContainer NewGameplayTags)
```

AST · строки 1049–1062

```
1051 Объявляет — FGameplayEffectSpec* Spec = SpecHandle.Data.Get();
1052 Если (Spec)
1054   Вызывает Spec->DynamicGrantedTags.AppendTags(NewGameplayTags)
1056 Иначе
1058   Вызывает ABILITY_LOG(Warning, TEXT("UAbilitySystemBlueprintLibrary::AddGrantedTags called with invalid SpecHandle"))
1061 Возвращает SpecHandle
```

<a id="sym-613524"></a>

## UAbilitySystemBlueprintLibrary::GetGrantedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1064 · function

```
FGameplayTagContainer UAbilitySystemBlueprintLibrary::GetGrantedTags(FGameplayEffectSpecHandle SpecHandle)
```

AST · строки 1064–1073

```
1066 Объявляет — FGameplayTagContainer AllGrantedTags;
1067 Объявляет — FGameplayEffectSpec* Spec = SpecHandle.Data.Get();
1068 Если (Spec)
1070   Вызывает Spec->GetAllGrantedTags(AllGrantedTags)
1072 Возвращает AllGrantedTags
```

<a id="sym-613525"></a>

## UAbilitySystemBlueprintLibrary::AddAssetTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1075 · function

```
FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AddAssetTag(FGameplayEffectSpecHandle SpecHandle,FGameplayTag NewGameplayTag)
```

AST · строки 1075–1088

```
1077 Объявляет — FGameplayEffectSpec* Spec = SpecHandle.Data.Get();
1078 Если (Spec)
1080   Вызывает Spec->AddDynamicAssetTag(NewGameplayTag)
1082 Иначе
1084   Вызывает ABILITY_LOG(Warning, TEXT("UAbilitySystemBlueprintLibrary::AddEffectTag called with invalid SpecHandle"))
1087 Возвращает SpecHandle
```

<a id="sym-613526"></a>

## UAbilitySystemBlueprintLibrary::AddAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1090 · function

```
FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AddAssetTags(FGameplayEffectSpecHandle SpecHandle,FGameplayTagContainer NewGameplayTags)
```

AST · строки 1090–1103

```
1092 Объявляет — FGameplayEffectSpec* Spec = SpecHandle.Data.Get();
1093 Если (Spec)
1095   Вызывает Spec->AppendDynamicAssetTags(NewGameplayTags)
1097 Иначе
1099   Вызывает ABILITY_LOG(Warning, TEXT("UAbilitySystemBlueprintLibrary::AddEffectTags called with invalid SpecHandle"))
1102 Возвращает SpecHandle
```

<a id="sym-613527"></a>

## UAbilitySystemBlueprintLibrary::GetAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1105 · function

```
FGameplayTagContainer UAbilitySystemBlueprintLibrary::GetAssetTags(FGameplayEffectSpecHandle SpecHandle)
```

AST · строки 1105–1114

```
1107 Объявляет — FGameplayTagContainer AllAssetTags;
1108 Объявляет — FGameplayEffectSpec* Spec = SpecHandle.Data.Get();
1109 Если (Spec)
1111   Вызывает Spec->GetAllAssetTags(AllAssetTags)
1113 Возвращает AllAssetTags
```

<a id="sym-613528"></a>

## UAbilitySystemBlueprintLibrary::AddLinkedGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1116 · function

```
FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AddLinkedGameplayEffectSpec(FGameplayEffectSpecHandle SpecHandle,FGameplayEffectSpecHandle LinkedGameplayEffectSpec)
```

AST с фрагментами · строки 1116–1131

```
1118 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FGameplayEffectSpec* Spec = SpecHandle.Data.Get();
1120 Если (Spec)
1122   Вызывает Spec->TargetEffectSpecs.Add(LinkedGameplayEffectSpec)
1124 Иначе
1126   Вызывает ABILITY_LOG(Warning, TEXT("UAbilitySystemBlueprintLibrary::AddLinkedGameplayEffectSpec called with invalid SpecHandle"))
1129 Возвращает SpecHandle
1130 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-613529"></a>

## UAbilitySystemBlueprintLibrary::AddLinkedGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1133 · function

```
FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AddLinkedGameplayEffect(FGameplayEffectSpecHandle SpecHandle,TSubclassOf<UGameplayEffect> LinkedGameplayEffect)
```

AST с фрагментами · строки 1133–1153

```
1135 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FGameplayEffectSpecHandle LinkedSpecHandle;
1137 Объявляет — FGameplayEffectSpec* Spec = SpecHandle.Data.Get();
1138 Если (Spec)
1140   Объявляет — FGameplayEffectSpec* LinkedSpec = new FGameplayEffectSpec();
1141   Вызывает LinkedSpec->InitializeFromLinkedSpec(LinkedGameplayEffect->GetDefaultObject<UGameplayEffect>(), *Spec)
1143   Записывает в LinkedSpecHandle значение FGameplayEffectSpecHandle(LinkedSpec)
1144   Вызывает Spec->TargetEffectSpecs.Add(LinkedSpecHandle)
1146 Иначе
1148   Вызывает ABILITY_LOG(Warning, TEXT("UAbilitySystemBlueprintLibrary::AddLinkedGameplayEffectSpec called with invalid SpecHandle"))
1151 Возвращает LinkedSpecHandle
1152 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-613530"></a>

## UAbilitySystemBlueprintLibrary::SetStackCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1156 · function

```
FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::SetStackCount(FGameplayEffectSpecHandle SpecHandle,int32 StackCount)
```

AST · строки 1156–1168

```
1158 Объявляет — FGameplayEffectSpec* Spec = SpecHandle.Data.Get();
1159 Если (Spec)
1161   Вызывает Spec->SetStackCount(StackCount)
1163 Иначе
1165   Вызывает ABILITY_LOG(Warning, TEXT("%s called with invalid SpecHandle"), ANSI_TO_TCHAR(__func__))
1167 Возвращает SpecHandle
```

<a id="sym-613531"></a>

## UAbilitySystemBlueprintLibrary::SetStackCountToMax

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1170 · function

```
FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::SetStackCountToMax(FGameplayEffectSpecHandle SpecHandle)
```

AST · строки 1170–1182

```
1172 Объявляет — FGameplayEffectSpec* Spec = SpecHandle.Data.Get();
1173 Если (Spec && Spec->Def)
1175   Вызывает Spec->SetStackCount(Spec->Def->StackLimitCount)
1177 Иначе
1179   Вызывает ABILITY_LOG(Warning, TEXT("%s called with invalid SpecHandle"), ANSI_TO_TCHAR(__func__))
1181 Возвращает SpecHandle
```

<a id="sym-613532"></a>

## UAbilitySystemBlueprintLibrary::GetEffectContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1184 · function

```
FGameplayEffectContextHandle UAbilitySystemBlueprintLibrary::GetEffectContext(FGameplayEffectSpecHandle SpecHandle)
```

AST · строки 1184–1196

```
1186 Если (FGameplayEffectSpec* Spec = SpecHandle.Data.Get())
1188   Возвращает Spec->GetEffectContext()
1190 Иначе
1192   Вызывает ABILITY_LOG(Warning, TEXT("%s called with invalid SpecHandle"), ANSI_TO_TCHAR(__func__))
1195 Возвращает FGameplayEffectContextHandle()
```

<a id="sym-613533"></a>

## UAbilitySystemBlueprintLibrary::GetAllLinkedGameplayEffectSpecHandles

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1198 · function

```
TArray<FGameplayEffectSpecHandle> UAbilitySystemBlueprintLibrary::GetAllLinkedGameplayEffectSpecHandles(FGameplayEffectSpecHandle SpecHandle)
```

AST с фрагментами · строки 1198–1214

```
1200 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1206 Операция — else { ABILITY_LOG(Warning, TEXT("%s called with invalid SpecHandle"), ANSI_TO_TCHAR(__func__))
```

<a id="sym-613534"></a>

## UAbilitySystemBlueprintLibrary::IsActiveGameplayEffectHandleValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1216 · function

```
bool UAbilitySystemBlueprintLibrary::IsActiveGameplayEffectHandleValid(FActiveGameplayEffectHandle Handle)
```

Возвращает результат Handle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1216–1219

```
1218 Возвращает Handle.IsValid()
```

<a id="sym-613535"></a>

## UAbilitySystemBlueprintLibrary::IsActiveGameplayEffectHandleActive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1221 · function

```
bool UAbilitySystemBlueprintLibrary::IsActiveGameplayEffectHandleActive(FActiveGameplayEffectHandle Handle)
```

AST · строки 1221–1225

```
1224 Возвращает Handle.IsValid() && Handle.GetOwningAbilitySystemComponent()
```

<a id="sym-613536"></a>

## UAbilitySystemBlueprintLibrary::GetAbilitySystemComponentFromActiveGameplayEffectHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1227 · function

```
UAbilitySystemComponent * UAbilitySystemBlueprintLibrary::GetAbilitySystemComponentFromActiveGameplayEffectHandle(FActiveGameplayEffectHandle Handle)
```

Возвращает результат Handle.GetOwningAbilitySystemComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1227–1230

```
1229 Возвращает Handle.GetOwningAbilitySystemComponent()
```

<a id="sym-613537"></a>

## UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectStackCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1232 · function

```
int32 UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectStackCount(FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 1232–1240

```
1234 Объявляет — UAbilitySystemComponent* ASC = ActiveHandle.GetOwningAbilitySystemComponent();
1235 Если (ASC)
1237   Возвращает ASC->GetCurrentStackCount(ActiveHandle)
1239 Возвращает 0
```

<a id="sym-613538"></a>

## UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectStackLimitCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1242 · function

```
int32 UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectStackLimitCount(FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 1242–1254

```
1244 Объявляет — UAbilitySystemComponent* ASC = ActiveHandle.GetOwningAbilitySystemComponent();
1245 Если (ASC)
1247   Объявляет — const UGameplayEffect* ActiveGE = ASC->GetGameplayEffectDefForHandle(ActiveHandle);
1248   Если (ActiveGE)
1250     Возвращает ActiveGE->GetStackLimitCount()
1253 Возвращает 0
```

<a id="sym-613539"></a>

## UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectStartTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1256 · function

```
float UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectStartTime(FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 1256–1267

```
1258 Объявляет — UAbilitySystemComponent* ASC = ActiveHandle.GetOwningAbilitySystemComponent();
1259 Если (ASC)
1261   Если (const FActiveGameplayEffect* ActiveGE = ASC->GetActiveGameplayEffect(ActiveHandle))
1263     Возвращает ActiveGE->StartWorldTime
1266 Возвращает 0
```

<a id="sym-613540"></a>

## UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectExpectedEndTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1269 · function

```
float UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectExpectedEndTime(FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 1269–1280

```
1271 Объявляет — UAbilitySystemComponent* ASC = ActiveHandle.GetOwningAbilitySystemComponent();
1272 Если (ASC)
1274   Если (const FActiveGameplayEffect* ActiveGE = ASC->GetActiveGameplayEffect(ActiveHandle))
1276     Возвращает ActiveGE->GetEndTime()
1279 Возвращает 0
```

<a id="sym-613541"></a>

## UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectTotalDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1282 · function

```
float UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectTotalDuration(FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 1282–1293

```
1284 Объявляет — UAbilitySystemComponent* ASC = ActiveHandle.GetOwningAbilitySystemComponent();
1285 Если (ASC)
1287   Если (const FActiveGameplayEffect* ActiveGE = ASC->GetActiveGameplayEffect(ActiveHandle))
1289     Возвращает ActiveGE->GetDuration()
1292 Возвращает 0
```

<a id="sym-613542"></a>

## UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectRemainingDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1294 · function

```
float UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectRemainingDuration(UObject * WorldContextObject,FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 1294–1311

```
1296 Объявляет — UAbilitySystemComponent* ASC = ActiveHandle.GetOwningAbilitySystemComponent();
1297 Если (ASC)
1299   Если (const FActiveGameplayEffect* ActiveGE = ASC->GetActiveGameplayEffect(ActiveHandle))
1301     Если (WorldContextObject)
1303       Если (UWorld* World = WorldContextObject->GetWorld())
1305         Возвращает ActiveGE->GetTimeRemaining(World->GetTimeSeconds())
1310 Возвращает 0
```

<a id="sym-613543"></a>

## UAbilitySystemBlueprintLibrary::GetModifiedAttributeMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1313 · function

```
float UAbilitySystemBlueprintLibrary::GetModifiedAttributeMagnitude(const FGameplayEffectSpec & Spec,FGameplayAttribute Attribute)
```

AST · строки 1313–1324

```
1315 Объявляет — float Delta = 0.f;
1316 Перебор — for (const FGameplayEffectModifiedAttribute &Mod : Spec.ModifiedAttributes)
1318   Если (Mod.Attribute == Attribute)
1320     Обновляет Delta операцией += с Mod.TotalMagnitude
1323 Возвращает Delta
```

<a id="sym-613544"></a>

## UAbilitySystemBlueprintLibrary::GetModifiedAttributeMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1326 · function

```
float UAbilitySystemBlueprintLibrary::GetModifiedAttributeMagnitude(FGameplayEffectSpecHandle SpecHandle,FGameplayAttribute Attribute)
```

AST · строки 1326–1335

```
1328 Объявляет — FGameplayEffectSpec* Spec = SpecHandle.Data.Get();
1329 Объявляет — float Delta = 0.f;
1330 Если (Spec)
1332   Возвращает GetModifiedAttributeMagnitude(*Spec, Attribute)
1334 Возвращает 0
```

<a id="sym-613545"></a>

## UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1337 · function

```
FString UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectDebugString(FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 1337–1346

```
1339 Объявляет — FString Str;
1340 Объявляет — UAbilitySystemComponent* ASC = ActiveHandle.GetOwningAbilitySystemComponent();
1341 Если (ASC)
1343   Записывает в Str значение ASC->GetActiveGEDebugString(ActiveHandle)
1345 Возвращает Str
```

<a id="sym-613546"></a>

## UAbilitySystemBlueprintLibrary::AddLooseGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1348 · function

```
bool UAbilitySystemBlueprintLibrary::AddLooseGameplayTags(AActor * Actor,const FGameplayTagContainer & GameplayTags,bool bShouldReplicate)
```

AST · строки 1348–1358

```
1350 Если (UAbilitySystemComponent* AbilitySysComp = GetAbilitySystemComponent(Actor))
1352   Вызывает AbilitySysComp->AddLooseGameplayTags(GameplayTags, 1, bShouldReplicate ? EGameplayTagReplicationState::CountToOwner : EGameplayTagReplicationState::None)
1354   Возвращает true
1357 Возвращает false
```

<a id="sym-613547"></a>

## UAbilitySystemBlueprintLibrary::RemoveLooseGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1360 · function

```
bool UAbilitySystemBlueprintLibrary::RemoveLooseGameplayTags(AActor * Actor,const FGameplayTagContainer & GameplayTags,bool bShouldReplicate)
```

AST · строки 1360–1370

```
1362 Если (UAbilitySystemComponent* AbilitySysComp = GetAbilitySystemComponent(Actor))
1364   Вызывает AbilitySysComp->RemoveLooseGameplayTags(GameplayTags, 1, bShouldReplicate ? EGameplayTagReplicationState::CountToOwner : EGameplayTagReplicationState::None)
1366   Возвращает true
1369 Возвращает false
```

<a id="sym-613548"></a>

## UAbilitySystemBlueprintLibrary::AddGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1372 · function

```
bool UAbilitySystemBlueprintLibrary::AddGameplayTags(AActor * Actor,const FGameplayTagContainer & GameplayTags,EGameplayTagReplicationState ReplicationRule)
```

AST · строки 1372–1382

```
1374 Если (UAbilitySystemComponent* AbilitySysComp = GetAbilitySystemComponent(Actor))
1376   Вызывает AbilitySysComp->AddLooseGameplayTags(GameplayTags, 1, ReplicationRule)
1378   Возвращает true
1381 Возвращает false
```

<a id="sym-613549"></a>

## UAbilitySystemBlueprintLibrary::RemoveGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1384 · function

```
bool UAbilitySystemBlueprintLibrary::RemoveGameplayTags(AActor * Actor,const FGameplayTagContainer & GameplayTags,EGameplayTagReplicationState ReplicationRule)
```

AST · строки 1384–1394

```
1386 Если (UAbilitySystemComponent* AbilitySysComp = GetAbilitySystemComponent(Actor))
1388   Вызывает AbilitySysComp->RemoveLooseGameplayTags(GameplayTags, 1, ReplicationRule)
1390   Возвращает true
1393 Возвращает false
```

<a id="sym-613550"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayEffectFromSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1396 · function

```
const UGameplayEffect * UAbilitySystemBlueprintLibrary::GetGameplayEffectFromSpecHandle(FGameplayEffectSpecHandle Handle)
```

AST · строки 1396–1399

```
1398 Возвращает Handle.Data ? Handle.Data->Def.Get() : nullptr
```

<a id="sym-613551"></a>

## UAbilitySystemBlueprintLibrary::IsDurationGameplayEffectSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1401 · function

```
bool UAbilitySystemBlueprintLibrary::IsDurationGameplayEffectSpecHandle(FGameplayEffectSpecHandle Handle)
```

AST · строки 1401–1410

```
1403 Если (Handle.Data && Handle.Data->Def)
1405   Возвращает Handle.Data->Def->DurationPolicy != EGameplayEffectDurationType::Instant
1408 Вызывает ABILITY_LOG(Warning, TEXT("IsDurationGameplayEffectSpecHandle called on invalid handle"))
1409 Возвращает false
```

<a id="sym-613552"></a>

## UAbilitySystemBlueprintLibrary::GetDurationPolicyFromGameplayEffectSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1412 · function

```
EGameplayEffectDurationType UAbilitySystemBlueprintLibrary::GetDurationPolicyFromGameplayEffectSpecHandle(FGameplayEffectSpecHandle Handle)
```

AST · строки 1412–1421

```
1414 Если (Handle.Data && Handle.Data->Def)
1416   Возвращает Handle.Data->Def->DurationPolicy
1419 Вызывает ABILITY_LOG(Warning, TEXT("GetDurationPolicyFromGameplayEffectSpecHandle called on invalid handle"))
1420 Возвращает EGameplayEffectDurationType::Instant
```

<a id="sym-613553"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayEffectUIData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1423 · function

```
const UGameplayEffectUIData * UAbilitySystemBlueprintLibrary::GetGameplayEffectUIData(TSubclassOf<UGameplayEffect> EffectClass,TSubclassOf<UGameplayEffectUIData> DataType)
```

AST с фрагментами · строки 1423–1442

```
1425 Если (const UGameplayEffect* Effect = EffectClass.GetDefaultObject())
1427   Объявляет — const UGameplayEffectUIData* UIData = Effect->FindComponent<UGameplayEffectUIData>();
1428   Если (!UIData)
1430     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UIData = Effect->UIData;
1432     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1435   Если ((UIData != nullptr) && (DataType != nullptr) && UIData->IsA(DataType))
1437     Возвращает UIData
1441 Возвращает nullptr
```

<a id="sym-613554"></a>

## UAbilitySystemBlueprintLibrary::EqualEqual_ActiveGameplayEffectHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1444 · function

```
bool UAbilitySystemBlueprintLibrary::EqualEqual_ActiveGameplayEffectHandle(const FActiveGameplayEffectHandle & A,const FActiveGameplayEffectHandle & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 1444–1447

```
1446 Возвращает A == B
```

<a id="sym-613555"></a>

## UAbilitySystemBlueprintLibrary::NotEqual_ActiveGameplayEffectHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1449 · function

```
bool UAbilitySystemBlueprintLibrary::NotEqual_ActiveGameplayEffectHandle(const FActiveGameplayEffectHandle & A,const FActiveGameplayEffectHandle & B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 1449–1452

```
1451 Возвращает A != B
```

<a id="sym-613556"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayEffectFromActiveEffectHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1454 · function

```
const UGameplayEffect * UAbilitySystemBlueprintLibrary::GetGameplayEffectFromActiveEffectHandle(const FActiveGameplayEffectHandle & ActiveHandle)
```

AST · строки 1454–1466

```
1456 Объявляет — const UAbilitySystemComponent* ASC = ActiveHandle.GetOwningAbilitySystemComponent();
1458 Если (ASC)
1460   Возвращает ASC->GetGameplayEffectCDO(ActiveHandle)
1463 Вызывает ABILITY_LOG(Error, TEXT("GetGameplayAbilityFromSpecHandle() called with an invalid Active Gameplay Effect Handle"))
1465 Возвращает nullptr
```

<a id="sym-613557"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayEffectAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1468 · function

```
const FGameplayTagContainer & UAbilitySystemBlueprintLibrary::GetGameplayEffectAssetTags(TSubclassOf<UGameplayEffect> EffectClass)
```

Границы Ctags · строки 1468–1477

```
1470 Если (const UGameplayEffect* DefaultGE = EffectClass.GetDefaultObject())
1472   Возвращает DefaultGE->GetAssetTags()
1475 Объявляет — static const FGameplayTagContainer Empty{};
1476 Возвращает Empty
```

<a id="sym-613558"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayEffectGrantedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1479 · function

```
const FGameplayTagContainer & UAbilitySystemBlueprintLibrary::GetGameplayEffectGrantedTags(TSubclassOf<UGameplayEffect> EffectClass)
```

Границы Ctags · строки 1479–1488

```
1481 Если (const UGameplayEffect* DefaultGE = EffectClass.GetDefaultObject())
1483   Возвращает DefaultGE->GetGrantedTags()
1486 Объявляет — static const FGameplayTagContainer Empty{};
1487 Возвращает Empty
```

<a id="sym-613559"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayAbilityFromSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1490 · function

```
const UGameplayAbility * UAbilitySystemBlueprintLibrary::GetGameplayAbilityFromSpecHandle(UAbilitySystemComponent * AbilitySystem,const FGameplayAbilitySpecHandle & AbilitySpecHandle,bool & bIsInstance)
```

AST · строки 1490–1523

```
1493 Если (!AbilitySystem)
1495   Вызывает ABILITY_LOG(Error, TEXT("GetGameplayAbilityFromSpecHandle() called with an invalid Ability System Component"))
1497   Записывает в bIsInstance значение false
1498   Возвращает nullptr
1502 Объявляет — FGameplayAbilitySpec* AbilitySpec = AbilitySystem->FindAbilitySpecFromHandle(AbilitySpecHandle);
1503 Если (!AbilitySpec)
1505   Вызывает ABILITY_LOG(Error, TEXT("GetGameplayAbilityFromSpecHandle() Ability Spec not found on passed Ability System Component"))
1507   Записывает в bIsInstance значение false
1508   Возвращает nullptr
1512 Объявляет — UGameplayAbility* AbilityInstance = AbilitySpec->GetPrimaryInstance();
1513 Записывает в bIsInstance значение true
1516 Если (!AbilityInstance)
1518   Записывает в AbilityInstance значение AbilitySpec->Ability
1519   Записывает в bIsInstance значение false
1522 Возвращает AbilityInstance
```

<a id="sym-613560"></a>

## UAbilitySystemBlueprintLibrary::IsGameplayAbilityActive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1525 · function

```
bool UAbilitySystemBlueprintLibrary::IsGameplayAbilityActive(const UGameplayAbility * GameplayAbility)
```

AST · строки 1525–1539

```
1527 Если (!GameplayAbility)
1529   Вызывает UE_LOGF(LogAbilitySystem, Error, "%s passed in invalid (null) GameplayAbility", __func__)
1530   Возвращает false
1532 Иначе
1532   Если (!GameplayAbility->IsInstantiated())
1534     Вызывает UE_LOGF(LogAbilitySystem, Error, "%s passed a non-instantiated instance: %ls", __func__, *GetNameSafe(GameplayAbility))
1535     Возвращает false
1538 Возвращает GameplayAbility->IsActive()
```

<a id="sym-613561"></a>

## UAbilitySystemBlueprintLibrary::HasAnyAbilitiesByPredicate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1541 · function

```
bool UAbilitySystemBlueprintLibrary::HasAnyAbilitiesByPredicate(const UAbilitySystemComponent * AbilitySystemComponent,const TFunctionRef<bool (const UGameplayAbility & AbilityRef)> Predicate,bool bOnlyRunPredicateOnAbilityCDOs)
```

AST · строки 1541–1587

```
1546 Если (AbilitySystemComponent == nullptr)
1548   Возвращает false
1552 Объявляет — TArray<FGameplayAbilitySpec> ActivatableAbilitiesCopy = AbilitySystemComponent->GetActivatableAbilities();
1553 Перебор — for (const FGameplayAbilitySpec& Spec : ActivatableAbilitiesCopy)
1555   Если (Spec.Ability == nullptr)
1557     Переходит к следующей итерации — continue;
1560   Объявляет — TArray<UGameplayAbility*> AbilitiesToCheck;
1562   Если (!bOnlyRunPredicateOnAbilityCDOs && Spec.Ability->GetInstancingPolicy() != EGameplayAbilityInstancingPolicy::NonInstanced)
1564     Вызывает AbilitiesToCheck.Append(Spec.GetAbilityInstances())
1566   Иначе
1568     Вызывает AbilitiesToCheck.Add(Spec.Ability)
1571   Перебор — for (UGameplayAbility* AbilityToCheck : AbilitiesToCheck)
1573     Если (AbilityToCheck == nullptr)
1575       Переходит к следующей итерации — continue;
1578     Объявляет — const bool bPassesCondition = Predicate(*AbilityToCheck);
1579     Если (bPassesCondition)
1581       Возвращает true
1586 Возвращает false
```

<a id="sym-613562"></a>

## UAbilitySystemBlueprintLibrary::HasAnyAbilitiesWithAssetTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1589 · function

```
bool UAbilitySystemBlueprintLibrary::HasAnyAbilitiesWithAssetTag(const UAbilitySystemComponent * AbilitySystemComponent,FGameplayTag AssetTag)
```

AST · строки 1589–1601

```
1591 Если (AbilitySystemComponent == nullptr)
1593   Возвращает false
1596 Объявляет — constexpr bool bOnlyCheckAbilityCDO = true;
1597 Возвращает HasAnyAbilitiesByPredicate(AbilitySystemComponent, [AssetTag](const UGameplayAbility& AbilityRef) -> bool { return AbilityRef.GetAssetTags().HasTag(AssetTag); }, bOnlyCheckAbilityCDO)
```

<a id="sym-613563"></a>

## UAbilitySystemBlueprintLibrary::HasAnyAbilitiesWithAssetTag::__anon71e47e2b0302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1598 · function

```
bool UAbilitySystemBlueprintLibrary::HasAnyAbilitiesWithAssetTag::__anon71e47e2b0302(const UGameplayAbility& AbilityRef)
```

Лямбда AST · строки 1598–1600

```
1597 Захват лямбды — [AssetTag]
1599 Возвращает AbilityRef.GetAssetTags().HasTag(AssetTag)
```

<a id="sym-613564"></a>

## UAbilitySystemBlueprintLibrary::EqualEqual_GameplayAbilitySpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1603 · function

```
bool UAbilitySystemBlueprintLibrary::EqualEqual_GameplayAbilitySpecHandle(const FGameplayAbilitySpecHandle & A,const FGameplayAbilitySpecHandle & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 1603–1606

```
1605 Возвращает A == B
```

<a id="sym-613565"></a>

## UAbilitySystemBlueprintLibrary::NotEqual_GameplayAbilitySpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1608 · function

```
bool UAbilitySystemBlueprintLibrary::NotEqual_GameplayAbilitySpecHandle(const FGameplayAbilitySpecHandle & A,const FGameplayAbilitySpecHandle & B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 1608–1611

```
1610 Возвращает A != B
```

<a id="sym-613566"></a>

## UAbilitySystemBlueprintLibrary::Conv_ScalableFloatToFloat

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1613 · function

```
float UAbilitySystemBlueprintLibrary::Conv_ScalableFloatToFloat(const FScalableFloat & Input,float Level)
```

Возвращает результат Input.GetValueAtLevel с аргументами Level. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1613–1616

```
1615 Возвращает Input.GetValueAtLevel(Level)
```

<a id="sym-613567"></a>

## UAbilitySystemBlueprintLibrary::Conv_ScalableFloatToDouble

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemBlueprintLibrary.cpp, строка 1618 · function

```
double UAbilitySystemBlueprintLibrary::Conv_ScalableFloatToDouble(const FScalableFloat & Input,float Level)
```

AST · строки 1618–1621

```
1620 Возвращает static_cast<double>(Input.GetValueAtLevel(Level))
```

<a id="sym-613568"></a>

## UE::AbilitySystem::Private::FuzzyFindClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 24 · function

```
TSubclassOf<ClassToFind> UE::AbilitySystem::Private::FuzzyFindClass(FString SearchString)
```

AST · строки 24–78

```
26 Объявляет — TSubclassOf<ClassToFind> FoundClass;
30 Вызывает SearchString.RemoveFromStart(TEXT("Default__"))
31 Объявляет — const int SearchStringLen = SearchString.Len();
32 Объявляет — int BestClassMatchLen = INT_MAX;
33 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
35   Объявляет — const bool bClassMatches = ClassIt->IsChildOf(ClassToFind::StaticClass());
36   Если (!bClassMatches)
38     Переходит к следующей итерации — continue;
42   Объявляет — const FString ClassName = ClassIt->GetName();
43   Объявляет — const int ClassNameLen = ClassName.Len();
44   Если (ClassNameLen < BestClassMatchLen && ClassNameLen >= SearchStringLen)
46     Объявляет — bool bContains = ClassName.Contains(SearchString);
47     Если (bContains)
49       Записывает в FoundClass значение *ClassIt
50       Записывает в BestClassMatchLen значение ClassNameLen
56 Если (!FoundClass)
58   Объявляет — FSoftObjectPath SoftObjectPath{ SearchString };
59   Если (UObject* ReferencedObject = SoftObjectPath.ResolveObject())
61     Если (UPackage* ReferencedPackage = Cast<UPackage>(ReferencedObject))
63       Записывает в ReferencedObject значение ReferencedPackage->FindAssetInPackage()
66     Если (UBlueprint* ReferencedBlueprint = Cast<UBlueprint>(ReferencedObject))
68       Записывает в FoundClass значение ReferencedBlueprint->GeneratedClass
70     Иначе
70       Если (ClassToFind* ReferencedGA = Cast<ClassToFind>(ReferencedObject))
72         Записывает в FoundClass значение ReferencedGA->GetClass()
77 Возвращает FoundClass
```

<a id="sym-613569"></a>

## FScopedCanActivateAbilityLogGatherer::FScopedCanActivateAbilityLogGatherer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 84 · function

```
FScopedCanActivateAbilityLogGatherer::FScopedCanActivateAbilityLogGatherer(const FNoLoggingCategory & InLogCategoryToCapture)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-613570"></a>

## FScopedCanActivateAbilityLogGatherer::GetCapturedLogs

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 106 · function

```
TArray<FLogEntry> && FScopedCanActivateAbilityLogGatherer::GetCapturedLogs()
```

Границы Ctags · строки 106–110

```
108 Объявляет — FScopeLock _(&CriticalSection);
109 Возвращает MoveTemp(Logs)
```

<a id="sym-613571"></a>

## FScopedCanActivateAbilityLogGatherer::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 113 · function

```
void FScopedCanActivateAbilityLogGatherer::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & InCategory)
```

AST · строки 113–122

```
115 Если (InCategory != LogCategoryToCapture)
117   Завершает вызов без значения
120 Объявляет — FScopeLock _(&CriticalSection);
121 Вызывает Logs.Emplace(FLogEntry{ InCategory, Verbosity, V })
```

<a id="sym-613572"></a>

## UAbilitySystemCheatManagerExtension::UAbilitySystemCheatManagerExtension

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 130 · function

```
UAbilitySystemCheatManagerExtension::UAbilitySystemCheatManagerExtension()
```

AST · строки 130–143

```
132 Ветка препроцессора — #if WITH_SERVER_CODE && UE_WITH_CHEAT_MANAGER
133   Если (HasAnyFlags(RF_ClassDefaultObject))
135     Вызывает UCheatManager::RegisterForOnCheatManagerCreated(FOnCheatManagerCreated::FDelegate::CreateLambda( [](UCheatManager* CheatManager) { CheatManager->AddCheatManagerExtension(NewObject<ThisClass>(CheatManager)); }))
```

<a id="sym-613573"></a>

## UAbilitySystemCheatManagerExtension::UAbilitySystemCheatManagerExtension::__anon71218ede0102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 137 · function

```
UAbilitySystemCheatManagerExtension::UAbilitySystemCheatManagerExtension::__anon71218ede0102(UCheatManager* CheatManager)
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — []
138 Вызывает CheatManager->AddCheatManagerExtension(NewObject<ThisClass>(CheatManager))
```

<a id="sym-613574"></a>

## UAbilitySystemCheatManagerExtension::AbilityGrant

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 146 · function

```
void UAbilitySystemCheatManagerExtension::AbilityGrant(const FString & AssetSearchString) const
```

AST · строки 146–205

```
148 Объявляет — UAbilitySystemGlobals& AbilitySystemGlobals = UAbilitySystemGlobals::Get();
150 Объявляет — APlayerController* PC = GetPlayerController();
151 Объявляет — UAbilitySystemComponent* ASC = PC ? AbilitySystemGlobals.GetAbilitySystemComponentFromActor(PC->GetPawn()) : nullptr;
152 Если (!ASC)
154   Вызывает UE_LOGF(LogConsoleResponse, Log, "%ls did not have AbilitySystemComponent", *GetNameSafe(PC))
155   Завершает вызов без значения
158 Если (AssetSearchString.IsEmpty())
160   Вызывает AbilityListGranted()
161   Завершает вызов без значения
165 Объявляет — TSubclassOf<UGameplayAbility> ActivateAbilityClass = UE::AbilitySystem::Private::FuzzyFindClass<UGameplayAbility>(AssetSearchString);
166 Если (!ActivateAbilityClass)
168   Вызывает UE_LOGF(LogConsoleResponse, Log, "Could not find a valid Gameplay Ability based on Search String '%ls'", *AssetSearchString)
169   Если (PC->GetWorld()->IsPlayInEditor())
171     Вызывает UE_LOGF(LogConsoleResponse, Log, "Reminder: If it's a non-native class, make sure it's loaded in the Editor.")
174   Завершает вызов без значения
178 Если (const FGameplayAbilitySpec* ExistingSpec = ASC->FindAbilitySpecFromClass(ActivateAbilityClass))
180   Вызывает UE_LOGF(LogConsoleResponse, Log, "Existing Ability Spec '%ls' on Player '%ls' (It is already granted).", *GetNameSafe(*ActivateAbilityClass), *GetNameSafe(PC))
181   Завершает вызов без значения
185 Если (!ASC->IsOwnerActorAuthoritative())
187   Объявляет — const FString ServerCommand = FString::Printf(TEXT("%hs %s"), __func__, *AssetSearchString);
188   Вызывает PC->ServerExec(ServerCommand)
190   Вызывает UE_LOGF(LogConsoleResponse, Log, "Sent Command 'ServerExec %ls' from Player '%ls' to Server because only the authority can grant abilities.", *ServerCommand, *GetNameSafe(PC))
191   Завершает вызов без значения
195 Объявляет — FGameplayAbilitySpec AbilitySpec{ ActivateAbilityClass };
196 Объявляет — FGameplayAbilitySpecHandle SpecHandle = ASC->GiveAbility(AbilitySpec);
197 Если (SpecHandle.IsValid())
199   Вызывает UE_LOGF(LogConsoleResponse, Log, "Successfully Granted '%ls' on Player '%ls'.", *GetNameSafe(ActivateAbilityClass.Get()), *GetNameSafe(PC))
201 Иначе
203   Вызывает UE_LOGF(LogConsoleResponse, Log, "Failed to Grant '%ls' on Player '%ls'.", *GetNameSafe(ActivateAbilityClass.Get()), *GetNameSafe(PC))
```

<a id="sym-613575"></a>

## UAbilitySystemCheatManagerExtension::AbilityListGranted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 207 · function

```
void UAbilitySystemCheatManagerExtension::AbilityListGranted() const
```

AST · строки 207–230

```
209 Объявляет — APlayerController* PC = GetPlayerController();
210 Объявляет — UAbilitySystemComponent* ASC = PC ? UAbilitySystemGlobals::Get().GetAbilitySystemComponentFromActor(PC->GetPawn()) : nullptr;
211 Если (!ASC)
213   Вызывает UE_LOGF(LogConsoleResponse, Log, "%ls did not have AbilitySystemComponent", *GetNameSafe(PC))
214   Завершает вызов без значения
217 Объявляет — const UEnum* ExecutionEnumPtr = FindObject<UEnum>(nullptr, TEXT("/Script/GameplayAbilities.EGameplayAbilityNetExecutionPolicy"), EFindObjectFlags::ExactClass);
218 Вызывает check(ExecutionEnumPtr && TEXT("Couldn't locate EGameplayAbilityNetExecutionPolicy enum!"))
220 Объявляет — const UEnum* SecurityEnumPtr = FindObject<UEnum>(nullptr, TEXT("/Script/GameplayAbilities.EGameplayAbilityNetSecurityPolicy"), EFindObjectFlags::ExactClass);
221 Вызывает check(SecurityEnumPtr && TEXT("Couldn't locate EGameplayAbilityNetSecurityPolicy enum!"))
223 Вызывает UE_LOGF(LogConsoleResponse, Log, "Granted abilities to %ls (ASC: '%ls'):", *PC->GetName(), *ASC->GetFullName())
225 Перебор — for (FGameplayAbilitySpec& Activatable : ASC->GetActivatableAbilities())
227   Объявляет — const TCHAR* ActiveText = Activatable.IsActive() ? TEXT("**ACTIVE**") : TEXT("");
228   Вызывает UE_LOGF(LogConsoleResponse, Log, "   %ls (%ls - %ls) %ls", *Activatable.Ability->GetName(), *ExecutionEnumPtr->GetDisplayNameTextByIndex(Activatable.Ability->GetNetExecutionPolicy()).ToString(), *SecurityEnumPtr->GetDisplayNameTextByIndex(Activatable.Ability->GetNetSecurityPolicy()).ToString(), ActiveText)
```

<a id="sym-613576"></a>

## UAbilitySystemCheatManagerExtension::AbilityActivate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 232 · function

```
void UAbilitySystemCheatManagerExtension::AbilityActivate(const FString & PartialName) const
```

AST · строки 232–366

```
234 Объявляет — UAbilitySystemGlobals& AbilitySystemGlobals = UAbilitySystemGlobals::Get();
236 Объявляет — APlayerController* PC = GetPlayerController();
237 Объявляет — UAbilitySystemComponent* ASC = PC ? AbilitySystemGlobals.GetAbilitySystemComponentFromActor(PC->GetPawn()) : nullptr;
238 Если (!ASC)
240   Вызывает UE_LOGF(LogConsoleResponse, Log, "%ls did not have AbilitySystemComponent", *GetNameSafe(PC))
241   Завершает вызов без значения
244 Если (PartialName.IsEmpty())
246   Вызывает AbilityListGranted()
247   Завершает вызов без значения
251 Объявляет — const FName SearchName{ TCHAR_TO_ANSI(*PartialName), FNAME_Find };
252 Если (SearchName != NAME_None)
254   Объявляет — const FGameplayTag GameplayTag = FGameplayTag::RequestGameplayTag(SearchName, false);
255   Если (GameplayTag.IsValid())
257     Объявляет — FGameplayTagContainer GameplayTagContainer{ GameplayTag };
258     Объявляет — TArray<FGameplayAbilitySpec*> MatchingSpecs;
259     Объявляет — constexpr bool bTagRequirementsMustMatch = false;
260     Вызывает ASC->GetActivatableGameplayAbilitySpecsByAllMatchingTags(GameplayTagContainer, MatchingSpecs, bTagRequirementsMustMatch)
261     Если (MatchingSpecs.Num() > 0)
263       Объявляет — FString MatchingAbilitiesString = FString::JoinBy(MatchingSpecs, TEXT(", "), [](FGameplayAbilitySpec* Item) { return Item->GetDebugString(); });
265       Объявляет — bool bSuccess = ASC->TryActivateAbilitiesByTag(GameplayTagContainer);
266       Если (bSuccess)
268         Вызывает UE_LOGF(LogConsoleResponse, Log, "Requested Tag '%ls' successfully executed one of: %ls.", *SearchName.ToString(), *MatchingAbilitiesString)
270       Иначе
272         Вызывает UE_LOGF(LogConsoleResponse, Log, "Requested Tag '%ls' was expected to execute one of: %ls. But it failed to do so due to tag requirements.", *SearchName.ToString(), *MatchingAbilitiesString)
275     Иначе
277       Вызывает UE_LOGF(LogConsoleResponse, Log, "Requested Tag '%ls' matched no given Gameplay Abilities to %ls.", *SearchName.ToString(), *GetNameSafe(PC))
280     Завершает вызов без значения
285 Объявляет — TSubclassOf<UGameplayAbility> ActivateAbilityClass = UE::AbilitySystem::Private::FuzzyFindClass<UGameplayAbility>(PartialName);
286 Если (!ActivateAbilityClass)
288   Вызывает UE_LOGF(LogConsoleResponse, Log, "Could not find a valid Gameplay Ability based on Search String '%ls'", *PartialName)
289   Завершает вызов без значения
293 Объявляет — const FGameplayAbilitySpec* ExistingSpec = ASC->FindAbilitySpecFromClass(ActivateAbilityClass);
296 Если (!ASC->IsOwnerActorAuthoritative())
298   Объявляет — const UGameplayAbility* Ability = ActivateAbilityClass.GetDefaultObject();
299   Объявляет — EGameplayAbilityNetExecutionPolicy::Type NetExecutionPolicy = Ability->GetNetExecutionPolicy();
301   Объявляет — const bool bMustActivateLocally = (NetExecutionPolicy == EGameplayAbilityNetExecutionPolicy::LocalOnly || NetExecutionPolicy == EGameplayAbilityNetExecutionPolicy::LocalPredicted);
302   Если (!ExistingSpec && bMustActivateLocally)
304     Вызывает UE_LOGF(LogConsoleResponse, Log, "Cannot Activate '%ls' on '%ls' as the ability is not granted.  Since its NetExecutionPolicy must activate locally, you must first grant it (use the AbilityGrant command).", *GetNameSafe(ActivateAbilityClass.Get()), *GetNameSafe(PC))
305     Завершает вызов без значения
308   Объявляет — const bool bSendToServer = (NetExecutionPolicy >= EGameplayAbilityNetExecutionPolicy::ServerInitiated);
309   Если (bSendToServer)
311     Объявляет — const FString ServerCommand = FString::Printf(TEXT("%hs %s"), __func__, *PartialName);
312     Вызывает PC->ServerExec(ServerCommand)
314     Вызывает UE_LOGF(LogConsoleResponse, Log, "Sent Command '%ls' from Player '%ls' to Server (Reason: Net Execution Policy).", *ServerCommand, *GetNameSafe(PC))
315     Завершает вызов без значения
321 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogAbilitySystem, ELogVerbosity::VeryVerbose)
322 Объявляет — FScopedCanActivateAbilityLogGatherer LogGatherer{ LogAbilitySystem };
323 Объявляет — FScopedCanActivateAbilityLogEnabler LogEnabler;
324 Если (FGameplayAbilitySpec* GrantedAbilitySpec = ASC->FindAbilitySpecFromClass(ActivateAbilityClass))
326   Объявляет — constexpr bool bAllowRemoteActivation = false;
327   Объявляет — bool bSuccess = ASC->TryActivateAbility(GrantedAbilitySpec->Handle, bAllowRemoteActivation);
328   Ветка препроцессора — #if !NO_LOGGING
329     Если (bSuccess)
331       Вызывает UE_LOGF(LogConsoleResponse, Log, "Successfully Activated previously Granted Ability '%ls' on Player '%ls'.", *GetNameSafe(ActivateAbilityClass.Get()), *GetNameSafe(PC))
333     Иначе
335       Вызывает UE_LOGF(LogConsoleResponse, Log, "Failed to Activate previously Granted Ability '%ls' on Player '%ls'. Logs:", *GetNameSafe(ActivateAbilityClass.Get()), *GetNameSafe(PC))
337       Объявляет — TArray<FScopedCanActivateAbilityLogGatherer::FLogEntry> CapturedLogs = LogGatherer.GetCapturedLogs();
338       Перебор — for (const FScopedCanActivateAbilityLogGatherer::FLogEntry& LogEntry : CapturedLogs)
340         Вызывает FMsg::LogV(__FILE__, __LINE__, LogConsoleResponse.GetCategoryName(), LogEntry.Verbosity, *LogEntry.Text, {})
344   Завершает вызов без значения
348 Объявляет — FGameplayAbilitySpec AbilitySpec{ ActivateAbilityClass };
349 Объявляет — FGameplayAbilitySpecHandle SpecHandle = ASC->GiveAbilityAndActivateOnce(AbilitySpec);
350 Ветка препроцессора — #if !NO_LOGGING
351   Если (SpecHandle.IsValid())
353     Вызывает UE_LOGF(LogConsoleResponse, Log, "Successfully Granted, then Activated '%ls' on Player '%ls'.", *GetNameSafe(ActivateAbilityClass.Get()), *GetNameSafe(PC))
355   Иначе
357     Вызывает UE_LOGF(LogConsoleResponse, Log, "Failed to Grant & Activate '%ls' on Player '%ls'. Logs:", *GetNameSafe(ActivateAbilityClass.Get()), *GetNameSafe(PC))
359     Объявляет — TArray<FScopedCanActivateAbilityLogGatherer::FLogEntry> CapturedLogs = LogGatherer.GetCapturedLogs();
360     Перебор — for (const FScopedCanActivateAbilityLogGatherer::FLogEntry& LogEntry : CapturedLogs)
362       Вызывает FMsg::LogV(__FILE__, __LINE__, LogConsoleResponse.GetCategoryName(), LogEntry.Verbosity, *LogEntry.Text, {})
```

<a id="sym-613577"></a>

## UAbilitySystemCheatManagerExtension::AbilityActivate::__anon71218ede0202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 263 · function

```
UAbilitySystemCheatManagerExtension::AbilityActivate::__anon71218ede0202(FGameplayAbilitySpec* Item)
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — []
263 Возвращает Item->GetDebugString()
```

<a id="sym-613578"></a>

## UAbilitySystemCheatManagerExtension::AbilityCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 368 · function

```
void UAbilitySystemCheatManagerExtension::AbilityCancel(const FString & PartialName) const
```

AST с фрагментами · строки 368–419

```
370 Объявляет — APlayerController* PC = GetPlayerController();
371 Объявляет — UAbilitySystemComponent* ASC = PC ? UAbilitySystemGlobals::Get().GetAbilitySystemComponentFromActor(PC->GetPawn()) : nullptr;
372 Если (!ASC)
374   Вызывает UE_LOGF(LogConsoleResponse, Log, "PlayerController %ls did not have an AbilitySystemComponent", *GetNameSafe(PC))
375   Завершает вызов без значения
378 Объявляет — FString SearchString = PartialName;
379 Вызывает SearchString.RemoveFromStart(TEXT("Default__"))
381 Объявляет — bool bFound = false;
382 Перебор — for (FGameplayAbilitySpec& GASpec : ASC->GetActivatableAbilities())
384   Если (GASpec.IsActive())
386     Если (!GASpec.Ability || !GASpec.Ability->GetName().Contains(SearchString))
388       Переходит к следующей итерации — continue;
391     Объявляет — TArray<UGameplayAbility*> ActiveAbilities = GASpec.GetAbilityInstances();
392     Если (ActiveAbilities.Num() > 0)
394       Перебор — for (UGameplayAbility* Instance : ActiveAbilities)
396         Если (Instance)
398           Вызывает UE_LOGF(LogConsoleResponse, Log, "%ls (%ls): Cancelling (instanced) %ls", *PC->GetName(), *ASC->GetName(), *Instance->GetName())
399           Вызывает Instance->CancelAbility(GASpec.Handle, ASC->AbilityActorInfo.Get(), Instance->GetCurrentActivationInfoRef(), true)
400           Записывает в bFound значение true
404     Иначе
406       Вызывает UE_LOGF(LogConsoleResponse, Log, "%ls (%ls): Cancelling (non-instanced) %ls", *PC->GetName(), *ASC->GetName(), *GASpec.Ability->GetName())
407       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GASpec.Ability->CancelAbility(GASpec.Handle, ASC->AbilityActorInfo.Get(), GASpec.ActivationInfo, true);
409       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bFound = true;
415 Если (!bFound)
417   Вызывает UE_LOGF(LogConsoleResponse, Log, "Found no Active Gameplay Abilities on %ls (%ls) that matched '%ls'", *PC->GetName(), *ASC->GetName(), *SearchString)
```

<a id="sym-613579"></a>

## UAbilitySystemCheatManagerExtension::EffectListActive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 421 · function

```
void UAbilitySystemCheatManagerExtension::EffectListActive() const
```

AST · строки 421–444

```
423 Объявляет — APlayerController* PC = GetPlayerController();
424 Объявляет — UAbilitySystemComponent* ASC = PC ? UAbilitySystemGlobals::Get().GetAbilitySystemComponentFromActor(PC->GetPawn()) : nullptr;
425 Если (!ASC)
427   Вызывает UE_LOGF(LogConsoleResponse, Log, "PlayerController %ls did not have an AbilitySystemComponent", *GetNameSafe(PC))
428   Завершает вызов без значения
431 Вызывает UE_LOGF(LogConsoleResponse, Log, "Active Gameplay Effects on %ls (%ls):", *PC->GetName(), *ASC->GetName())
433 Объявляет — const FActiveGameplayEffectsContainer& ActiveGEContainer = ASC->GetActiveGameplayEffects();
434 Перебор — for (const FActiveGameplayEffectHandle& ActiveGEHandle : ActiveGEContainer.GetAllActiveEffectHandles())
436   Если (const FActiveGameplayEffect* ActiveGE = ASC->GetActiveGameplayEffect(ActiveGEHandle))
438     Объявляет — const UGameplayEffect* GESpecDef = ActiveGE->Spec.Def;
439     Объявляет — const FString ActiveState = ActiveGE->bIsInhibited ? FString(TEXT("Inhibited")) : FString::Printf(TEXT("Active (Stack: %d)"), ActiveGE->Spec.GetStackCount());
441     Вызывает UE_LOGF(LogConsoleResponse, Log, " [%u] %ls: %ls", GetTypeHash(ActiveGEHandle), *GetNameSafe(GESpecDef), *ActiveState)
```

<a id="sym-613580"></a>

## UAbilitySystemCheatManagerExtension::EffectApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 446 · function

```
void UAbilitySystemCheatManagerExtension::EffectApply(const FString & PartialName,float EffectLevel) const
```

AST · строки 446–486

```
448 Объявляет — APlayerController* PC = GetPlayerController();
449 Объявляет — UAbilitySystemComponent* ASC = PC ? UAbilitySystemGlobals::Get().GetAbilitySystemComponentFromActor(PC->GetPawn()) : nullptr;
450 Если (!ASC)
452   Вызывает UE_LOGF(LogConsoleResponse, Log, "PlayerController %ls did not have an AbilitySystemComponent", *GetNameSafe(PC))
453   Завершает вызов без значения
457 Объявляет — TSubclassOf<UGameplayEffect> GameplayEffectClass = UE::AbilitySystem::Private::FuzzyFindClass<UGameplayEffect>(PartialName);
458 Если (!GameplayEffectClass)
460   Вызывает UE_LOGF(LogConsoleResponse, Log, "Could not find a valid Gameplay Effect based on Search String '%ls'", *PartialName)
461   Завершает вызов без значения
465 Объявляет — FGameplayEffectContextHandle GEContextHandle = ASC->MakeEffectContext();
466 Объявляет — APawn* Pawn = PC->GetPawn();
467 Вызывает GEContextHandle.AddInstigator(Pawn, Pawn)
468 Вызывает GEContextHandle.AddOrigin(Pawn->GetActorLocation())
469 Объявляет — FGameplayEffectSpec GESpec{ GameplayEffectClass.GetDefaultObject(), GEContextHandle, EffectLevel };
472 Объявляет — FPredictionKey FakePredictionKey = (PC->GetLocalRole() == ENetRole::ROLE_Authority) ? FPredictionKey() : FPredictionKey::CreateNewPredictionKey(ASC);
473 Объявляет — FActiveGameplayEffectHandle ActiveGEHandle = ASC->ApplyGameplayEffectSpecToSelf(GESpec, FakePredictionKey);
474 Если (ActiveGEHandle.IsValid())
476   Вызывает UE_LOGF(LogConsoleResponse, Log, "Successfully Applied (Non-Instant) Gameplay Effect '%ls' on Player '%ls'.", *GameplayEffectClass->GetName(), *PC->GetName())
478 Иначе
478   Если (ActiveGEHandle.WasSuccessfullyApplied())
480     Вызывает UE_LOGF(LogConsoleResponse, Log, "Executed (Instant) Gameplay Effect '%ls' on Player '%ls'.", *GameplayEffectClass->GetName(), *PC->GetName())
482   Иначе
484     Вызывает UE_LOGF(LogConsoleResponse, Log, "Failed to Apply Gameplay Effect '%ls' on Player '%ls'.", *GameplayEffectClass->GetName(), *PC->GetName())
```

<a id="sym-613581"></a>

## UAbilitySystemCheatManagerExtension::EffectRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 488 · function

```
void UAbilitySystemCheatManagerExtension::EffectRemove(const FString & NameOrHandle) const
```

AST · строки 488–533

```
490 Объявляет — UAbilitySystemGlobals& AbilitySystemGlobals = UAbilitySystemGlobals::Get();
492 Объявляет — APlayerController* PC = GetPlayerController();
493 Объявляет — UAbilitySystemComponent* ASC = PC ? AbilitySystemGlobals.GetAbilitySystemComponentFromActor(PC->GetPawn()) : nullptr;
494 Если (!ASC)
496   Вызывает UE_LOGF(LogConsoleResponse, Log, "PlayerController %ls did not have an AbilitySystemComponent", *GetNameSafe(PC))
497   Завершает вызов без значения
500 Объявляет — uint32 SearchHandleValue = 0;
501 Если (NameOrHandle.IsNumeric())
503   Объявляет — int64 SearchHash64 = FCString::Atoi64(*NameOrHandle);
504   Если (SearchHash64 > 0)
506     Записывает в SearchHandleValue значение static_cast<uint32>(SearchHash64 & UINT_MAX)
510 Объявляет — bool bAnyMatch = false;
511 Объявляет — const FActiveGameplayEffectsContainer& ActiveGEContainer = ASC->GetActiveGameplayEffects();
512 Перебор — for (const FActiveGameplayEffectHandle& ActiveGEHandle : ActiveGEContainer.GetAllActiveEffectHandles())
514   Если (const FActiveGameplayEffect* ActiveGE = ASC->GetActiveGameplayEffect(ActiveGEHandle))
516     Объявляет — const UGameplayEffect* GESpecDef = ActiveGE->Spec.Def;
517     Объявляет — const uint32 ActiveGEHandleValue = GetTypeHash(ActiveGEHandle);
519     Объявляет — const bool bMatch = (SearchHandleValue > 0) ? (ActiveGEHandleValue == SearchHandleValue) : GESpecDef->GetName().Contains(NameOrHandle);
520     Если (bMatch)
522       Вызывает UE_LOGF(LogConsoleResponse, Log, "Removing Active GE Handle %u (%ls)", ActiveGEHandleValue, *GESpecDef->GetName())
523       Вызывает ASC->RemoveActiveGameplayEffect(ActiveGEHandle)
524       Записывает в bAnyMatch значение true
529 Если (!bAnyMatch)
531   Вызывает UE_LOGF(LogConsoleResponse, Log, "Found no Active Gameplay Effects on %ls (%ls) that matched '%ls'", *PC->GetName(), *ASC->GetName(), *NameOrHandle)
```

<a id="sym-613582"></a>

## ForwardToAbilitySystemCheatManagerExtension

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 540 · function

```
void ForwardToAbilitySystemCheatManagerExtension(const FName & ExecFunctionName,const TArray<FString> & Args,UWorld * World,FOutputDevice & OutputDevice)
```

AST · строки 540–575

```
542 Если (APlayerController* PlayerController = World->GetFirstPlayerController())
544   Объявляет — APawn* PCPawn = PlayerController->GetPawnOrSpectator();
545   Если (UCheatManager* CheatManager = PlayerController->CheatManager)
548     Объявляет — TArray<FString> MutableArgs = Args;
549     Объявляет — const bool bExecuteOnServer = MutableArgs.RemoveSingle(TEXT("-server")) > 0;
551     Объявляет — const FString Cmd = FString::Printf(TEXT("%s %s"), *ExecFunctionName.ToString(), *FString::Join(MutableArgs, TEXT(" ")));
552     Если (bExecuteOnServer)
554       Вызывает OutputDevice.Logf(TEXT("Executing 'ServerExec %s':"), *Cmd)
555       Вызывает PlayerController->ServerExec(Cmd)
557     Иначе
559       Объявляет — const bool bSuccess = CheatManager->ProcessConsoleExec(*Cmd, OutputDevice, PCPawn);
560       Если (!bSuccess)
562         Вызывает OutputDevice.Logf(TEXT("CheatManager %s on PlayerController %s did not process command '%s'"), *GetNameSafe(CheatManager), *GetNameSafe(PlayerController), *Cmd)
566   Иначе
568     Вызывает OutputDevice.Logf(TEXT("PlayerController %s did not have a CheatManager"), *GetNameSafe(PlayerController))
571 Иначе
573   Вызывает OutputDevice.Logf(TEXT("Could not find Player Controller in %s"), *GetNameSafe(World))
```

<a id="sym-613583"></a>

## __anon71218ede0302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 583 · function

```
__anon71218ede0302(const TArray<FString>& Args, UWorld* World, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 583–595

```
582 Захват лямбды — []
584 Если (Args.Num() < 1)
586   Вызывает OutputDevice.Logf(TEXT("Missing Arguments: <ClassName/AssetName>"))
587   Вызывает OutputDevice.Logf(TEXT(" ClassName: If supplied, the ClassName of the loaded GameplayAbility to Grant."))
588   Вызывает OutputDevice.Logf(TEXT(" AssetName: If supplied, the AssetName of the loaded GameplayAbility to Grant."))
590   Вызывает ForwardToAbilitySystemCheatManagerExtension(GET_FUNCTION_NAME_CHECKED(UAbilitySystemCheatManagerExtension, AbilityListGranted), Args, World, OutputDevice)
591   Завершает вызов без значения
594 Вызывает ForwardToAbilitySystemCheatManagerExtension(GET_FUNCTION_NAME_CHECKED(UAbilitySystemCheatManagerExtension, AbilityGrant), Args, World, OutputDevice)
```

<a id="sym-613584"></a>

## __anon71218ede0402

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 599 · function

```
__anon71218ede0402(const TArray<FString>& Args, UWorld* World, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 599–611

```
598 Захват лямбды — []
600 Если (Args.Num() < 1)
602   Вызывает OutputDevice.Logf(TEXT("Missing Arguments: <PartialName>"))
603   Вызывает OutputDevice.Logf(TEXT(" -Server: Indicates this command should be sent to the server, rather than executed locally."))
604   Вызывает OutputDevice.Logf(TEXT(" PartialName: A substring of the currently active abilities to cancel. All matching abilities will be cancelled."))
606   Вызывает ForwardToAbilitySystemCheatManagerExtension(GET_FUNCTION_NAME_CHECKED(UAbilitySystemCheatManagerExtension, AbilityListGranted), Args, World, OutputDevice)
607   Завершает вызов без значения
610 Вызывает ForwardToAbilitySystemCheatManagerExtension(GET_FUNCTION_NAME_CHECKED(UAbilitySystemCheatManagerExtension, AbilityCancel), Args, World, OutputDevice)
```

<a id="sym-613585"></a>

## __anon71218ede0502

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 615 · function

```
__anon71218ede0502(const TArray<FString>& Args, UWorld* World, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 615–629

```
614 Захват лямбды — []
616 Если (Args.Num() < 1)
618   Вызывает OutputDevice.Logf(TEXT("This command Activates an Ability.  If the Ability is not already granted, then it is activated on the server using GiveAbilityAndActivateOnce, which will remove it after completion."))
619   Вызывает OutputDevice.Logf(TEXT("Missing Arguments: <TagName or ClassName or AssetName>"))
620   Вызывает OutputDevice.Logf(TEXT(" -Server: Indicates this command should be sent to the server, rather than executed locally."))
621   Вызывает OutputDevice.Logf(TEXT(" TagName: If the argument is a GameplayTag, it will be activated using TryActivateAbilitiesByTag which requires the Gameplay Ability be previously granted."))
622   Вызывает OutputDevice.Logf(TEXT(" ClassName or AssetName: A substring of class/asset.  Only the best match that is currently loaded will be considered."))
624   Вызывает ForwardToAbilitySystemCheatManagerExtension(GET_FUNCTION_NAME_CHECKED(UAbilitySystemCheatManagerExtension, AbilityListGranted), Args, World, OutputDevice)
625   Завершает вызов без значения
628 Вызывает ForwardToAbilitySystemCheatManagerExtension(GET_FUNCTION_NAME_CHECKED(UAbilitySystemCheatManagerExtension, AbilityActivate), Args, World, OutputDevice)
```

<a id="sym-613586"></a>

## __anon71218ede0602

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 634 · function

```
__anon71218ede0602(const TArray<FString>& Args, UWorld* World, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 634–636

```
633 Захват лямбды — []
635 Вызывает ForwardToAbilitySystemCheatManagerExtension(GET_FUNCTION_NAME_CHECKED(UAbilitySystemCheatManagerExtension, AbilityListGranted), Args, World, OutputDevice)
```

<a id="sym-613587"></a>

## __anon71218ede0702

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 644 · function

```
__anon71218ede0702(const TArray<FString>& Args, UWorld* World, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 644–646

```
643 Захват лямбды — []
645 Вызывает ForwardToAbilitySystemCheatManagerExtension(GET_FUNCTION_NAME_CHECKED(UAbilitySystemCheatManagerExtension, EffectListActive), Args, World, OutputDevice)
```

<a id="sym-613588"></a>

## __anon71218ede0802

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 650 · function

```
__anon71218ede0802(const TArray<FString>& Args, UWorld* World, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 650–673

```
649 Захват лямбды — []
651 Если (Args.Num() < 1)
653   Вызывает OutputDevice.Logf(TEXT("Missing Arguments: [-Server] <Handle or Name>"))
654   Вызывает OutputDevice.Logf(TEXT(" -Server: Indicates this command should be sent to the server, rather than executed locally."))
655   Вызывает OutputDevice.Logf(TEXT(" Handle: The numeric handle of the Gameplay Effect to remove (found through EffectListActive). This is not compatible with -server."))
656   Вызывает OutputDevice.Logf(TEXT(" Name: Partial name of the Gameplay Effect to remove."))
657   Завершает вызов без значения
661 Объявляет — const bool bExecuteOnServer = Args.Contains("-server");
662 Если (bExecuteOnServer)
664   Объявляет — const bool bArgIsHandle = Args.ContainsByPredicate([](const FString& Value) { return FCString::Atoi64(*Value) > 0; });
665   Если (bArgIsHandle)
667     Вызывает UE_LOGF(LogConsoleResponse, Log, "Error: Search by Handle Value is not permitted with -server (because ActiveGE Handles are not replicated to the same handle value)")
668     Завершает вызов без значения
672 Вызывает ForwardToAbilitySystemCheatManagerExtension(GET_FUNCTION_NAME_CHECKED(UAbilitySystemCheatManagerExtension, EffectRemove), Args, World, OutputDevice)
```

<a id="sym-613589"></a>

## __anon71218ede0802::__anon71218ede0902

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 664 · function

```
__anon71218ede0802::__anon71218ede0902(const FString& Value)
```

Лямбда AST · строки 664–664

```
664 Захват лямбды — []
664 Возвращает FCString::Atoi64(*Value) > 0
```

<a id="sym-613590"></a>

## __anon71218ede0a02

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.cpp, строка 677 · function

```
__anon71218ede0a02(const TArray<FString>& Args, UWorld* World, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 677–688

```
676 Захват лямбды — []
678 Если (Args.Num() < 1)
680   Вызывает OutputDevice.Logf(TEXT("Missing Arguments: [-Server] <MatchString> [Level]"))
681   Вызывает OutputDevice.Logf(TEXT(" -Server: Indicates this command should be sent to the server, rather than predicted locally."))
682   Вызывает OutputDevice.Logf(TEXT(" MatchString: Supply a substring of a class or asset name to match. Only loaded GameplayEffects are searched."))
683   Вызывает OutputDevice.Logf(TEXT(" Level: Optionally supply a Level such as 4.  Can be omitted (in which case the GE is level-less)."))
684   Завершает вызов без значения
687 Вызывает ForwardToAbilitySystemCheatManagerExtension(GET_FUNCTION_NAME_CHECKED(UAbilitySystemCheatManagerExtension, EffectApply), Args, World, OutputDevice)
```

<a id="sym-613591"></a>

## UAbilitySystemCheatManagerExtension::UAbilitySystemCheatManagerExtension

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.h, строка 16 · prototype

```
UAbilitySystemCheatManagerExtension::UAbilitySystemCheatManagerExtension()
```

[Разбор связанной реализации](symbols-0614.md#sym-613572)

<a id="sym-613592"></a>

## UAbilitySystemCheatManagerExtension::AbilityListGranted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.h, строка 22 · prototype

```
void UAbilitySystemCheatManagerExtension::AbilityListGranted() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613575)

Комментарий исходника

```
List all of the Abilities Granted to the owning Player
```

<a id="sym-613593"></a>

## UAbilitySystemCheatManagerExtension::AbilityGrant

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.h, строка 26 · prototype

```
void UAbilitySystemCheatManagerExtension::AbilityGrant(const FString & AssetSearchString) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613574)

Комментарий исходника

```
Grant a specified GameplayAbility to the owning Player
```

<a id="sym-613594"></a>

## UAbilitySystemCheatManagerExtension::AbilityActivate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.h, строка 30 · prototype

```
void UAbilitySystemCheatManagerExtension::AbilityActivate(const FString & PartialName) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613576)

Комментарий исходника

```
Activate a previously granted GameplayAbility on the owning Player
```

<a id="sym-613595"></a>

## UAbilitySystemCheatManagerExtension::AbilityCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.h, строка 34 · prototype

```
void UAbilitySystemCheatManagerExtension::AbilityCancel(const FString & PartialName) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613578)

Комментарий исходника

```
Cancel a previously activated GameplayAbility on the owning Player
```

<a id="sym-613596"></a>

## UAbilitySystemCheatManagerExtension::EffectListActive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.h, строка 40 · prototype

```
void UAbilitySystemCheatManagerExtension::EffectListActive() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613579)

Комментарий исходника

```
List the Active Gameplay Effects on the owning Player
```

<a id="sym-613597"></a>

## UAbilitySystemCheatManagerExtension::EffectApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.h, строка 44 · prototype

```
void UAbilitySystemCheatManagerExtension::EffectApply(const FString & PartialName,float EffectLevel=-1.0f) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613580)

Комментарий исходника

```
Apply a Gameplay Effect on the owning Player
```

<a id="sym-613598"></a>

## UAbilitySystemCheatManagerExtension::EffectRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemCheatManagerExtension.h, строка 48 · prototype

```
void UAbilitySystemCheatManagerExtension::EffectRemove(const FString & NameOrHandle) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613581)

Комментарий исходника

```
Remove an Active Gameplay Effect on the owning Player
```

<a id="sym-613599"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(LogAbilitySystemComponent)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-613600"></a>

## UAbilitySystemComponent::UAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 52 · function

```
UAbilitySystemComponent::UAbilitySystemComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 52–84

```
53 Инициализирует — : Super(ObjectInitializer) , GameplayTagCountContainer()
56 Записывает в bWantsInitializeComponent значение true
58 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
59 Записывает в bAutoActivate значение true
63 Записывает в bCachedIsNetSimulated значение false
64 Записывает в UserAbilityActivationInhibited значение false
66 Записывает в GenericConfirmInputID значение INDEX_NONE
67 Записывает в GenericCancelInputID значение INDEX_NONE
69 Записывает в bSuppressGrantAbility значение false
70 Записывает в bSuppressGameplayCues значение false
71 Записывает в bPendingMontageRep значение false
72 Записывает в AffectedAnimInstanceTag значение NAME_None
74 Записывает в AbilityScopeLockCount значение 0
75 Записывает в bAbilityPendingClearAll значение false
76 Записывает в AbilityLastActivatedTime значение 0.f
78 Записывает в ReplicationMode значение EGameplayEffectReplicationMode::Full
80 Записывает в ClientActivateAbilityFailedStartTime значение 0.f
81 Записывает в ClientActivateAbilityFailedCountRecent значение 0
83 Записывает в bDestroyActiveStateInitiated значение false
```

<a id="sym-613601"></a>

## UAbilitySystemComponent::InitStats

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 86 · function

```
const UAttributeSet * UAbilitySystemComponent::InitStats(TSubclassOf<class UAttributeSet> Attributes,const UDataTable * DataTable)
```

AST · строки 86–100

```
88 Объявляет — const UAttributeSet* AttributeObj = nullptr;
89 Если (Attributes)
91   Записывает в AttributeObj значение GetOrCreateAttributeSubobject(Attributes)
92   Если (AttributeObj && DataTable)
96     Вызывает const_cast<UAttributeSet*>(AttributeObj)->InitFromMetaDataTable(DataTable)
99 Возвращает AttributeObj
```

<a id="sym-613602"></a>

## UAbilitySystemComponent::K2_InitStats

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 102 · function

```
void UAbilitySystemComponent::K2_InitStats(TSubclassOf<class UAttributeSet> Attributes,const UDataTable * DataTable)
```

Передаёт управление InitStats с аргументами Attributes, DataTable. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает InitStats(Attributes, DataTable)
```

<a id="sym-613603"></a>

## UAbilitySystemComponent::GetOrCreateAttributeSubobject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 107 · function

```
const UAttributeSet * UAbilitySystemComponent::GetOrCreateAttributeSubobject(TSubclassOf<UAttributeSet> AttributeClass)
```

AST · строки 107–123

```
109 Объявляет — AActor* OwningActor = GetOwner();
110 Объявляет — const UAttributeSet* MyAttributes = nullptr;
111 Если (OwningActor && AttributeClass)
113   Записывает в MyAttributes значение GetAttributeSubobject(AttributeClass)
114   Если (!MyAttributes)
116     Объявляет — UAttributeSet* Attributes = NewObject<UAttributeSet>(OwningActor, AttributeClass);
117     Вызывает AddSpawnedAttribute(Attributes)
118     Записывает в MyAttributes значение Attributes
122 Возвращает MyAttributes
```

<a id="sym-613604"></a>

## UAbilitySystemComponent::GetAttributeSubobjectChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 125 · function

```
const UAttributeSet * UAbilitySystemComponent::GetAttributeSubobjectChecked(const TSubclassOf<UAttributeSet> AttributeClass) const
```

AST · строки 125–130

```
127 Объявляет — const UAttributeSet* Set = GetAttributeSubobject(AttributeClass);
128 Вызывает check(Set)
129 Возвращает Set
```

<a id="sym-613605"></a>

## UAbilitySystemComponent::GetAttributeSubobject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 132 · function

```
const UAttributeSet * UAbilitySystemComponent::GetAttributeSubobject(const TSubclassOf<UAttributeSet> AttributeClass) const
```

AST · строки 132–142

```
134 Перебор — for (const UAttributeSet* Set : GetSpawnedAttributes())
136   Если (Set && Set->IsA(AttributeClass))
138     Возвращает Set
141 Возвращает nullptr
```

<a id="sym-613606"></a>

## UAbilitySystemComponent::HasAttributeSetForAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 144 · function

```
bool UAbilitySystemComponent::HasAttributeSetForAttribute(FGameplayAttribute Attribute) const
```

AST · строки 144–147

```
146 Возвращает (Attribute.IsValid() && (Attribute.IsSystemAttribute() || GetAttributeSubobject(Attribute.GetAttributeSetClass()) != nullptr))
```

<a id="sym-613607"></a>

## UAbilitySystemComponent::GetAllAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 149 · function

```
void UAbilitySystemComponent::GetAllAttributes(TArray<FGameplayAttribute> & OutAttributes)
```

AST · строки 149–160

```
151 Перебор — for (const UAttributeSet* Set : GetSpawnedAttributes())
153   Если (!Set)
155     Переходит к следующей итерации — continue;
158   Вызывает UAttributeSet::GetAttributesFromSetClass(Set->GetClass(), OutAttributes)
```

<a id="sym-613608"></a>

## UAbilitySystemComponent::GetAttributeSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 162 · function

```
const UAttributeSet * UAbilitySystemComponent::GetAttributeSet(TSubclassOf<UAttributeSet> AttributeSetClass) const
```

AST · строки 162–169

```
165 Объявляет — const UAttributeSet* AttributeSet = GetAttributeSubobject(AttributeSetClass);
168 Возвращает AttributeSet
```

<a id="sym-613609"></a>

## UAbilitySystemComponent::GetGameplayAttributeValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 171 · function

```
float UAbilitySystemComponent::GetGameplayAttributeValue(FGameplayAttribute Attribute,OUT bool & bFound) const
```

AST · строки 171–190

```
174 Если (Attribute.IsValid())
177   Объявляет — const UAttributeSet* InternalAttributeSet = GetAttributeSubobject(Attribute.GetAttributeSetClass());
179   Если (InternalAttributeSet)
182     Записывает в bFound значение true
183     Возвращает Attribute.GetNumericValue(InternalAttributeSet)
188 Записывает в bFound значение false
189 Возвращает 0.0f
```

<a id="sym-613610"></a>

## UAbilitySystemComponent::OnRegister

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 192 · function

```
void UAbilitySystemComponent::OnRegister()
```

AST с фрагментами · строки 192–234

```
194 Вызывает Super::OnRegister()
197 Если (!AbilityActorInfo.IsValid())
199   Записывает в AbilityActorInfo значение TSharedPtr<FGameplayAbilityActorInfo>(UAbilitySystemGlobals::Get().AllocAbilityActorInfo())
203 Вызывает CacheIsNetSimulated()
206 Цикл — for (int32 i=0; i < DefaultStartingData.Num(); ++i)
208   Если (DefaultStartingData[i].Attributes && DefaultStartingData[i].DefaultStartingTable)
210     Объявляет — UAttributeSet* Attributes = const_cast<UAttributeSet*>(GetOrCreateAttributeSubobject(DefaultStartingData[i].Attributes));
211     Вызывает Attributes->InitFromMetaDataTable(DefaultStartingData[i].DefaultStartingTable)
215 Вызывает ActiveGameplayEffects.RegisterWithOwner(this)
216 Вызывает ActiveGameplayEffects.SetIsUsingReplicationCondition(bUseReplicationConditionForActiveGameplayEffects)
217 Вызывает ActivatableAbilities.RegisterWithOwner(this)
218 Записывает в ActiveGameplayCues.bMinimalReplication значение false
219 Вызывает ActiveGameplayCues.SetOwner(this)
220 Записывает в MinimalReplicationGameplayCues.bMinimalReplication значение true
221 Вызывает MinimalReplicationGameplayCues.SetOwner(this)
223 Вызывает UpdateActiveGameplayEffectsReplicationCondition()
224 Вызывает UpdateMinimalReplicationGameplayCuesCondition()
226 Вызывает GameplayTagCountContainer.SetOwner(this)
227 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MinimalReplicationTags.Owner = this;
229 Записывает в ReplicatedLooseTags.Owner значение this
230 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Ensure bDestroyActiveStateInitiated is clear in case component is re-entering play bDestroyActiveStateInitiated = false;
```

<a id="sym-613611"></a>

## UAbilitySystemComponent::OnUnregister

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 236 · function

```
void UAbilitySystemComponent::OnUnregister()
```

AST · строки 236–252

```
238 Вызывает Super::OnUnregister()
240 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
241   Если (const FUObjectMigrationContext* MigrationContext = FUObjectMigrationContext::GetCurrentMigrationContext())
244     Если (MigrationContext->MigrationSide == EObjectMigrationSide::Send)
246       Завершает вызов без значения
251 Вызывает DestroyActiveState()
```

<a id="sym-613612"></a>

## UAbilitySystemComponent::BeginPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 254 · function

```
void UAbilitySystemComponent::BeginPlay()
```

AST · строки 254–260

```
256 Вызывает Super::BeginPlay()
259 Вызывает CacheIsNetSimulated()
```

<a id="sym-613613"></a>

## UAbilitySystemComponent::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 262 · function

```
void UAbilitySystemComponent::Serialize(FArchive & Ar)
```

AST · строки 262–327

```
264 Вызывает Super::Serialize(Ar)
266 Если (Ar.IsMigratingRemoteObjects())
268   Объявляет — bool bHasAbilityActorInfo = AbilityActorInfo.IsValid();
269   Операция — Ar << bHasAbilityActorInfo
270   Если (bHasAbilityActorInfo)
273     Если (!AbilityActorInfo.IsValid())
275       Записывает в AbilityActorInfo значение TSharedPtr<FGameplayAbilityActorInfo>( UAbilitySystemGlobals::Get().AllocAbilityActorInfo() )
279     Вызывает ensureMsgf(sizeof(*AbilityActorInfo.Get()) == sizeof(FGameplayAbilityActorInfo), TEXT("We do not handle polymorphic AbilityActorInfo properly"))
280     Объявляет — FGameplayAbilityActorInfo DefaultStruct;
281     Вызывает FGameplayAbilityActorInfo::StaticStruct()->SerializeItem(Ar, AbilityActorInfo.Get(), &DefaultStruct)
284   Если (Ar.IsSaving())
286     Объявляет — auto SaveTagToGASpecMap = [&Ar](TMap<FGameplayTag, TArray<FGameplayAbilitySpecHandle>>& Map) { int32 NumEntries = Map.Num(); Ar << NumEntries; for (TPair<FGameplayTag, TArray<FGameplayAbilitySpecHandle>>& Pair : Map) { FGameplayTag& GameplayTag = Pair.Key; TArray<FGameplayAbilitySpecHandle>& GASpecs = Pair.Value; Ar << GameplayTag; Ar << GASpecs; } };
300     Вызывает SaveTagToGASpecMap(GameplayEventTriggeredAbilities)
301     Вызывает SaveTagToGASpecMap(OwnedTagTriggeredAbilities)
303   Иначе
303     Если (Ar.IsLoading())
305       Объявляет — auto LoadTagToGASpecMap = [&Ar](TMap<FGameplayTag, TArray<FGameplayAbilitySpecHandle>>& Map) { int32 NumEntries = Map.Num(); Ar << NumEntries; Map.Reset(); FGameplayTag GameplayTag; TArray<FGameplayAbilitySpecHandle> GASpecs; for (int Idx = 0; Idx < NumEntries; ++Idx) { Ar << GameplayTag; Ar << GASpecs; Map.Emplace(GameplayTag, GASpecs); } };
323       Вызывает LoadTagToGASpecMap(GameplayEventTriggeredAbilities)
324       Вызывает LoadTagToGASpecMap(OwnedTagTriggeredAbilities)
```

<a id="sym-613614"></a>

## UAbilitySystemComponent::Serialize::__anonaa0260140102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 287 · function

```
UAbilitySystemComponent::Serialize::__anonaa0260140102(TMap<FGameplayTag, TArray<FGameplayAbilitySpecHandle>>& Map)
```

Лямбда AST · строки 287–298

```
286 Захват лямбды — [&Ar]
288 Объявляет — int32 NumEntries = Map.Num();
289 Операция — Ar << NumEntries
290 Перебор — for (TPair<FGameplayTag, TArray<FGameplayAbilitySpecHandle>>& Pair : Map)
292   Объявляет — FGameplayTag& GameplayTag = Pair.Key;
293   Объявляет — TArray<FGameplayAbilitySpecHandle>& GASpecs = Pair.Value;
295   Операция — Ar << GameplayTag
296   Операция — Ar << GASpecs
```

<a id="sym-613615"></a>

## UAbilitySystemComponent::Serialize::__anonaa0260140202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 306 · function

```
UAbilitySystemComponent::Serialize::__anonaa0260140202(TMap<FGameplayTag, TArray<FGameplayAbilitySpecHandle>>& Map)
```

Лямбда AST · строки 306–321

```
305 Захват лямбды — [&Ar]
307 Объявляет — int32 NumEntries = Map.Num();
308 Операция — Ar << NumEntries
310 Вызывает Map.Reset()
312 Объявляет — FGameplayTag GameplayTag;
313 Объявляет — TArray<FGameplayAbilitySpecHandle> GASpecs;
315 Цикл — for (int Idx = 0; Idx < NumEntries; ++Idx)
317   Операция — Ar << GameplayTag
318   Операция — Ar << GASpecs
319   Вызывает Map.Emplace(GameplayTag, GASpecs)
```

<a id="sym-613616"></a>

## UAbilitySystemComponent::ReadyForReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 329 · function

```
void UAbilitySystemComponent::ReadyForReplication()
```

AST · строки 329–353

```
331 Вызывает Super::ReadyForReplication()
334 Если (IsUsingRegisteredSubObjectList())
336   Перебор — for (UGameplayAbility* ReplicatedAbility : AllReplicatedInstancedAbilities)
338     Если (ReplicatedAbility)
340       Объявляет — const ELifetimeCondition LifetimeCondition = bReplicateAbilitiesToSimulatedProxies ? COND_None : COND_ReplayOrOwner;
341       Вызывает AddReplicatedSubObject(ReplicatedAbility, LifetimeCondition)
345   Перебор — for (UAttributeSet* ReplicatedAttribute : SpawnedAttributes)
347     Если (ReplicatedAttribute)
349       Вызывает AddReplicatedSubObject(ReplicatedAttribute)
```

<a id="sym-613617"></a>

## UAbilitySystemComponent::CacheIsNetSimulated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 355 · function

```
void UAbilitySystemComponent::CacheIsNetSimulated()
```

AST · строки 355–360

```
357 Записывает в bCachedIsNetSimulated значение IsNetSimulating()
358 Записывает в ActiveGameplayEffects.OwnerIsNetAuthority значение IsOwnerActorAuthoritative()
359 Вызывает UpdateActiveGameplayEffectsReplicationCondition()
```

<a id="sym-613618"></a>

## UAbilitySystemComponent::SetActiveGameplayEffectInhibit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 362 · function

```
FActiveGameplayEffectHandle UAbilitySystemComponent::SetActiveGameplayEffectInhibit(FActiveGameplayEffectHandle && ActiveGEHandle,bool bInhibit,bool bInvokePredictedEffects)
```

AST · строки 362–406

```
364 Объявляет — FActiveGameplayEffect* ActiveGE = ActiveGameplayEffects.GetActiveGameplayEffect(ActiveGEHandle);
365 Если (!ActiveGE)
367   Вызывает ABILITY_LOG(Error, TEXT("%s received bad Active GameplayEffect Handle: %s"), ANSI_TO_TCHAR(__func__), *ActiveGEHandle.ToString())
368   Возвращает FActiveGameplayEffectHandle()
371 Если (ActiveGE->bIsInhibited != bInhibit)
373   Записывает в ActiveGE->bIsInhibited значение bInhibit
377   Объявляет — FScopedActiveGameplayEffectLock ScopeLockActiveGameplayEffects(ActiveGameplayEffects);
380   Объявляет — FScopedAggregatorOnDirtyBatch AggregatorOnDirtyBatcher;
381   Если (bInhibit)
384     Вызывает ActiveGameplayEffects.RemoveActiveGameplayEffectGrantedTagsAndModifiers(*ActiveGE, bInvokePredictedEffects)
386   Иначе
388     Вызывает ActiveGameplayEffects.AddActiveGameplayEffectGrantedTagsAndModifiers(*ActiveGE, bInvokePredictedEffects)
392   Если (!ActiveGE->IsPendingRemove)
394     Вызывает ActiveGE->EventSet.OnInhibitionChanged.Broadcast(ActiveGEHandle, ActiveGE->bIsInhibited)
398   Если (ActiveGE->IsPendingRemove)
400     Возвращает FActiveGameplayEffectHandle()
405 Возвращает MoveTemp(ActiveGEHandle)
```

<a id="sym-613619"></a>

## UAbilitySystemComponent::GetActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 410 · function

```
const FActiveGameplayEffect * UAbilitySystemComponent::GetActiveGameplayEffect(const FActiveGameplayEffectHandle Handle) const
```

Возвращает результат ActiveGameplayEffects.GetActiveGameplayEffect с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает ActiveGameplayEffects.GetActiveGameplayEffect(Handle)
```

<a id="sym-613620"></a>

## UAbilitySystemComponent::GetActiveGameplayEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 415 · function

```
const FActiveGameplayEffectsContainer & UAbilitySystemComponent::GetActiveGameplayEffects() const
```

Границы Ctags · строки 415–418

```
417 Возвращает ActiveGameplayEffects
```

<a id="sym-613621"></a>

## UAbilitySystemComponent::GetGameplayEffectCDO

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 420 · function

```
const UGameplayEffect * UAbilitySystemComponent::GetGameplayEffectCDO(const FActiveGameplayEffectHandle Handle) const
```

AST · строки 420–433

```
423 Объявляет — const FActiveGameplayEffect* ActiveGE = GetActiveGameplayEffect(Handle);
425 Если (ActiveGE)
428   Возвращает ActiveGE->Spec.Def
432 Возвращает nullptr
```

<a id="sym-613622"></a>

## UAbilitySystemComponent::GetGameplayEffectSourceTagsFromHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 435 · function

```
const FGameplayTagContainer * UAbilitySystemComponent::GetGameplayEffectSourceTagsFromHandle(FActiveGameplayEffectHandle Handle) const
```

Возвращает результат ActiveGameplayEffects.GetGameplayEffectSourceTagsFromHandle с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает ActiveGameplayEffects.GetGameplayEffectSourceTagsFromHandle(Handle)
```

<a id="sym-613623"></a>

## UAbilitySystemComponent::GetGameplayEffectTargetTagsFromHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 440 · function

```
const FGameplayTagContainer * UAbilitySystemComponent::GetGameplayEffectTargetTagsFromHandle(FActiveGameplayEffectHandle Handle) const
```

Возвращает результат ActiveGameplayEffects.GetGameplayEffectTargetTagsFromHandle с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает ActiveGameplayEffects.GetGameplayEffectTargetTagsFromHandle(Handle)
```

<a id="sym-613624"></a>

## UAbilitySystemComponent::CaptureAttributeForGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 445 · function

```
void UAbilitySystemComponent::CaptureAttributeForGameplayEffect(OUT FGameplayEffectAttributeCaptureSpec & OutCaptureSpec)
```

AST · строки 445–453

```
448 Объявляет — const FGameplayAttribute& AttributeToCapture = OutCaptureSpec.BackingDefinition.AttributeToCapture;
449 Если (AttributeToCapture.IsValid() && (AttributeToCapture.IsSystemAttribute() || GetAttributeSubobject(AttributeToCapture.GetAttributeSetClass())))
451   Вызывает ActiveGameplayEffects.CaptureAttributeForGameplayEffect(OutCaptureSpec)
```

<a id="sym-613625"></a>

## UAbilitySystemComponent::HasNetworkAuthorityToApplyGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 455 · function

```
bool UAbilitySystemComponent::HasNetworkAuthorityToApplyGameplayEffect(FPredictionKey PredictionKey) const
```

AST · строки 455–458

```
457 Возвращает (IsOwnerActorAuthoritative() || PredictionKey.IsValidForMorePrediction())
```

<a id="sym-613626"></a>

## UAbilitySystemComponent::SetNumericAttributeBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 460 · function

```
void UAbilitySystemComponent::SetNumericAttributeBase(const FGameplayAttribute & Attribute,float NewFloatValue)
```

Передаёт управление ActiveGameplayEffects.SetAttributeBaseValue с аргументами Attribute, NewFloatValue. Сам вызов записан как отдельная инструкция.

AST · строки 460–464

```
463 Вызывает ActiveGameplayEffects.SetAttributeBaseValue(Attribute, NewFloatValue)
```

<a id="sym-613627"></a>

## UAbilitySystemComponent::GetNumericAttributeBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 466 · function

```
float UAbilitySystemComponent::GetNumericAttributeBase(const FGameplayAttribute & Attribute) const
```

AST · строки 466–474

```
468 Если (Attribute.IsSystemAttribute())
470   Возвращает 0.f
473 Возвращает ActiveGameplayEffects.GetAttributeBaseValue(Attribute)
```

<a id="sym-613628"></a>

## UAbilitySystemComponent::SetNumericAttribute_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 476 · function

```
void UAbilitySystemComponent::SetNumericAttribute_Internal(const FGameplayAttribute & Attribute,float & NewFloatValue)
```

AST · строки 476–481

```
479 Объявляет — const UAttributeSet* AttributeSet = GetAttributeSubobjectChecked(Attribute.GetAttributeSetClass());
480 Вызывает Attribute.SetNumericValueChecked(NewFloatValue, const_cast<UAttributeSet*>(AttributeSet))
```

<a id="sym-613629"></a>

## UAbilitySystemComponent::GetNumericAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 483 · function

```
float UAbilitySystemComponent::GetNumericAttribute(const FGameplayAttribute & Attribute) const
```

AST · строки 483–497

```
485 Если (Attribute.IsSystemAttribute())
487   Возвращает 0.f
490 Объявляет — const UAttributeSet* const AttributeSetOrNull = GetAttributeSubobject(Attribute.GetAttributeSetClass());
491 Если (AttributeSetOrNull == nullptr)
493   Возвращает 0.f
496 Возвращает Attribute.GetNumericValue(AttributeSetOrNull)
```

<a id="sym-613630"></a>

## UAbilitySystemComponent::GetNumericAttributeChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 499 · function

```
float UAbilitySystemComponent::GetNumericAttributeChecked(const FGameplayAttribute & Attribute) const
```

AST · строки 499–508

```
501 Если (Attribute.IsSystemAttribute())
503   Возвращает 0.f
506 Объявляет — const UAttributeSet* AttributeSet = GetAttributeSubobjectChecked(Attribute.GetAttributeSetClass());
507 Возвращает Attribute.GetNumericValueChecked(AttributeSet)
```

<a id="sym-613631"></a>

## UAbilitySystemComponent::ApplyModToAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 510 · function

```
void UAbilitySystemComponent::ApplyModToAttribute(const FGameplayAttribute & Attribute,TEnumAsByte<EGameplayModOp::Type> ModifierOp,float ModifierMagnitude)
```

AST · строки 510–518

```
514 Если (IsOwnerActorAuthoritative())
516   Вызывает ActiveGameplayEffects.ApplyModToAttribute(Attribute, ModifierOp, ModifierMagnitude)
```

<a id="sym-613632"></a>

## UAbilitySystemComponent::ApplyModToAttributeUnsafe

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 520 · function

```
void UAbilitySystemComponent::ApplyModToAttributeUnsafe(const FGameplayAttribute & Attribute,TEnumAsByte<EGameplayModOp::Type> ModifierOp,float ModifierMagnitude)
```

Передаёт управление ActiveGameplayEffects.ApplyModToAttribute с аргументами Attribute, ModifierOp, ModifierMagnitude. Сам вызов записан как отдельная инструкция.

AST · строки 520–523

```
522 Вызывает ActiveGameplayEffects.ApplyModToAttribute(Attribute, ModifierOp, ModifierMagnitude)
```

<a id="sym-613633"></a>

## UAbilitySystemComponent::MakeOutgoingSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 525 · function

```
FGameplayEffectSpecHandle UAbilitySystemComponent::MakeOutgoingSpec(TSubclassOf<UGameplayEffect> GameplayEffectClass,float Level,FGameplayEffectContextHandle Context) const
```

AST · строки 525–542

```
527 Вызывает SCOPE_CYCLE_COUNTER(STAT_GetOutgoingSpec)
528 Если (Context.IsValid() == false)
530   Записывает в Context значение MakeEffectContext()
533 Если (GameplayEffectClass)
535   Объявляет — UGameplayEffect* GameplayEffect = GameplayEffectClass->GetDefaultObject<UGameplayEffect>();
537   Объявляет — FGameplayEffectSpec* NewSpec = new FGameplayEffectSpec(GameplayEffect, Context, Level);
538   Возвращает FGameplayEffectSpecHandle(NewSpec)
541 Возвращает FGameplayEffectSpecHandle(nullptr)
```

<a id="sym-613634"></a>

## UAbilitySystemComponent::MakeEffectContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 544 · function

```
FGameplayEffectContextHandle UAbilitySystemComponent::MakeEffectContext() const
```

AST · строки 544–555

```
546 Объявляет — FGameplayEffectContextHandle Context = FGameplayEffectContextHandle(UAbilitySystemGlobals::Get().AllocGameplayEffectContext());
549 Если (ensureMsgf(AbilityActorInfo.IsValid(), TEXT("Unable to make effect context because AbilityActorInfo is not valid.")))
551   Вызывает Context.AddInstigator(AbilityActorInfo->OwnerActor.Get(), AbilityActorInfo->AvatarActor.Get())
554 Возвращает Context
```

<a id="sym-613635"></a>

## UAbilitySystemComponent::GetGameplayEffectCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 557 · function

```
int32 UAbilitySystemComponent::GetGameplayEffectCount(TSubclassOf<UGameplayEffect> SourceGameplayEffect,UAbilitySystemComponent * OptionalInstigatorFilterComponent,bool bEnforceOnGoingCheck) const
```

AST · строки 557–589

```
559 Объявляет — int32 Count = 0;
561 Если (SourceGameplayEffect)
563   Объявляет — FGameplayEffectQuery Query;
564   Вызывает Query.CustomMatchDelegate.BindLambda([&](const FActiveGameplayEffect& CurEffect) { bool bMatches = false; // First check at matching: backing GE class must be the exact same if (CurEffect.Spec.Def && SourceGameplayEffect == CurEffect.Spec.Def->GetClass()) { // If an instigator is specified, matching is dependent upon it if (OptionalInstigatorFilterComponent) { bMatches = (OptionalInstigatorFilterComponent == CurEffect.Spec.GetEffectContext().GetInstigatorAbilitySystemComponent()); } else { bMatches = true; } } return bMatches; })
585   Записывает в Count значение ActiveGameplayEffects.GetActiveEffectCount(Query, bEnforceOnGoingCheck)
588 Возвращает Count
```

<a id="sym-613636"></a>

## UAbilitySystemComponent::GetGameplayEffectCount::__anonaa0260140302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 565 · function

```
UAbilitySystemComponent::GetGameplayEffectCount::__anonaa0260140302(const FActiveGameplayEffect& CurEffect)
```

Лямбда AST · строки 565–583

```
564 Захват лямбды — [&]
566 Объявляет — bool bMatches = false;
569 Если (CurEffect.Spec.Def && SourceGameplayEffect == CurEffect.Spec.Def->GetClass())
572   Если (OptionalInstigatorFilterComponent)
574     Записывает в bMatches значение (OptionalInstigatorFilterComponent == CurEffect.Spec.GetEffectContext().GetInstigatorAbilitySystemComponent())
576   Иначе
578     Записывает в bMatches значение true
582 Возвращает bMatches
```

<a id="sym-613637"></a>

## UAbilitySystemComponent::GetGameplayEffectCount_IfLoaded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 591 · function

```
int32 UAbilitySystemComponent::GetGameplayEffectCount_IfLoaded(TSoftClassPtr<UGameplayEffect> SoftSourceGameplayEffect,UAbilitySystemComponent * OptionalInstigatorFilterComponent,bool bEnforceOnGoingCheck) const
```

AST · строки 591–602

```
593 Объявляет — TSubclassOf<UGameplayEffect> SourceGameplayEffect = SoftSourceGameplayEffect.Get();
596 Если (!SourceGameplayEffect)
598   Возвращает 0
601 Возвращает GetGameplayEffectCount(SourceGameplayEffect, OptionalInstigatorFilterComponent, bEnforceOnGoingCheck)
```

<a id="sym-613638"></a>

## UAbilitySystemComponent::GetAggregatedStackCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 604 · function

```
int32 UAbilitySystemComponent::GetAggregatedStackCount(const FGameplayEffectQuery & Query) const
```

Возвращает результат ActiveGameplayEffects.GetActiveEffectCount с аргументами Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–607

```
606 Возвращает ActiveGameplayEffects.GetActiveEffectCount(Query)
```

<a id="sym-613639"></a>

## UAbilitySystemComponent::BP_ApplyGameplayEffectToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 609 · function

```
FActiveGameplayEffectHandle UAbilitySystemComponent::BP_ApplyGameplayEffectToTarget(TSubclassOf<UGameplayEffect> GameplayEffectClass,UAbilitySystemComponent * Target,float Level,FGameplayEffectContextHandle Context)
```

AST · строки 609–625

```
611 Если (Target == nullptr)
613   Вызывает ABILITY_LOG(Log, TEXT("UAbilitySystemComponent::BP_ApplyGameplayEffectToTarget called with null Target. %s. Context: %s"), *GetFullName(), *Context.ToString())
614   Возвращает FActiveGameplayEffectHandle()
617 Если (GameplayEffectClass == nullptr)
619   Вызывает ABILITY_LOG(Error, TEXT("UAbilitySystemComponent::BP_ApplyGameplayEffectToTarget called with null GameplayEffectClass. %s. Context: %s"), *GetFullName(), *Context.ToString())
620   Возвращает FActiveGameplayEffectHandle()
623 Объявляет — UGameplayEffect* GameplayEffect = GameplayEffectClass->GetDefaultObject<UGameplayEffect>();
624 Возвращает ApplyGameplayEffectToTarget(GameplayEffect, Target, Level, Context)
```

<a id="sym-613640"></a>

## UAbilitySystemComponent::ApplyGameplayEffectToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 628 · function

```
FActiveGameplayEffectHandle UAbilitySystemComponent::ApplyGameplayEffectToTarget(UGameplayEffect * GameplayEffect,UAbilitySystemComponent * Target,float Level,FGameplayEffectContextHandle Context,FPredictionKey PredictionKey)
```

AST · строки 628–643

```
630 Вызывает check(GameplayEffect)
631 Если (HasNetworkAuthorityToApplyGameplayEffect(PredictionKey))
633   Если (!Context.IsValid())
635     Записывает в Context значение MakeEffectContext()
638   Объявляет — FGameplayEffectSpec Spec(GameplayEffect, Context, Level);
639   Возвращает ApplyGameplayEffectSpecToTarget(Spec, Target, PredictionKey)
642 Возвращает FActiveGameplayEffectHandle()
```

<a id="sym-613641"></a>

## UAbilitySystemComponent::BP_ApplyGameplayEffectToSelf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 646 · function

```
FActiveGameplayEffectHandle UAbilitySystemComponent::BP_ApplyGameplayEffectToSelf(TSubclassOf<UGameplayEffect> GameplayEffectClass,float Level,FGameplayEffectContextHandle EffectContext)
```

AST · строки 646–660

```
648 Если ( GameplayEffectClass )
650   Если (!EffectContext.IsValid())
652     Записывает в EffectContext значение MakeEffectContext()
655   Объявляет — UGameplayEffect* GameplayEffect = GameplayEffectClass->GetDefaultObject<UGameplayEffect>();
656   Возвращает ApplyGameplayEffectToSelf(GameplayEffect, Level, EffectContext)
659 Возвращает FActiveGameplayEffectHandle()
```

<a id="sym-613642"></a>

## UAbilitySystemComponent::ApplyGameplayEffectToSelf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 663 · function

```
FActiveGameplayEffectHandle UAbilitySystemComponent::ApplyGameplayEffectToSelf(const UGameplayEffect * GameplayEffect,float Level,const FGameplayEffectContextHandle & EffectContext,FPredictionKey PredictionKey)
```

AST · строки 663–678

```
665 Если (GameplayEffect == nullptr)
667   Вызывает ABILITY_LOG(Error, TEXT("UAbilitySystemComponent::ApplyGameplayEffectToSelf called by Instigator %s with a null GameplayEffect."), *EffectContext.ToString())
668   Возвращает FActiveGameplayEffectHandle()
671 Если (HasNetworkAuthorityToApplyGameplayEffect(PredictionKey))
673   Объявляет — FGameplayEffectSpec Spec(GameplayEffect, EffectContext, Level);
674   Возвращает ApplyGameplayEffectSpecToSelf(Spec, PredictionKey)
677 Возвращает FActiveGameplayEffectHandle()
```

<a id="sym-613643"></a>

## UAbilitySystemComponent::GetActiveEffectEventSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 680 · function

```
FActiveGameplayEffectEvents * UAbilitySystemComponent::GetActiveEffectEventSet(FActiveGameplayEffectHandle Handle)
```

AST · строки 680–684

```
682 Объявляет — FActiveGameplayEffect* ActiveEffect = ActiveGameplayEffects.GetActiveGameplayEffect(Handle);
683 Возвращает ActiveEffect ? &ActiveEffect->EventSet : nullptr
```

<a id="sym-613644"></a>

## UAbilitySystemComponent::OnGameplayEffectRemoved_InfoDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 686 · function

```
FOnActiveGameplayEffectRemoved_Info * UAbilitySystemComponent::OnGameplayEffectRemoved_InfoDelegate(FActiveGameplayEffectHandle Handle)
```

AST · строки 686–690

```
688 Объявляет — FActiveGameplayEffect* ActiveEffect = ActiveGameplayEffects.GetActiveGameplayEffect(Handle);
689 Возвращает ActiveEffect ? &ActiveEffect->EventSet.OnEffectRemoved : nullptr
```

<a id="sym-613645"></a>

## UAbilitySystemComponent::OnGameplayEffectStackChangeDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 692 · function

```
FOnActiveGameplayEffectStackChange * UAbilitySystemComponent::OnGameplayEffectStackChangeDelegate(FActiveGameplayEffectHandle Handle)
```

AST · строки 692–696

```
694 Объявляет — FActiveGameplayEffect* ActiveEffect = ActiveGameplayEffects.GetActiveGameplayEffect(Handle);
695 Возвращает ActiveEffect ? &ActiveEffect->EventSet.OnStackChanged : nullptr
```

<a id="sym-613646"></a>

## UAbilitySystemComponent::OnGameplayEffectTimeChangeDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 698 · function

```
FOnActiveGameplayEffectTimeChange * UAbilitySystemComponent::OnGameplayEffectTimeChangeDelegate(FActiveGameplayEffectHandle Handle)
```

AST · строки 698–702

```
700 Объявляет — FActiveGameplayEffect* ActiveEffect = ActiveGameplayEffects.GetActiveGameplayEffect(Handle);
701 Возвращает ActiveEffect ? &ActiveEffect->EventSet.OnTimeChanged : nullptr
```

<a id="sym-613647"></a>

## UAbilitySystemComponent::OnGameplayEffectInhibitionChangedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 704 · function

```
FOnActiveGameplayEffectInhibitionChanged * UAbilitySystemComponent::OnGameplayEffectInhibitionChangedDelegate(FActiveGameplayEffectHandle Handle)
```

AST · строки 704–708

```
706 Объявляет — FActiveGameplayEffect* ActiveEffect = ActiveGameplayEffects.GetActiveGameplayEffect(Handle);
707 Возвращает ActiveEffect ? &ActiveEffect->EventSet.OnInhibitionChanged : nullptr
```

<a id="sym-613648"></a>

## UAbilitySystemComponent::OnAnyGameplayEffectRemovedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 710 · function

```
FOnGivenActiveGameplayEffectRemoved & UAbilitySystemComponent::OnAnyGameplayEffectRemovedDelegate()
```

Границы Ctags · строки 710–713

```
712 Возвращает ActiveGameplayEffects.OnActiveGameplayEffectRemovedDelegate
```

<a id="sym-613649"></a>

## UAbilitySystemComponent::UpdateTagMapSingle_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 715 · function

```
void UAbilitySystemComponent::UpdateTagMapSingle_Internal(const FGameplayTag & Tag,const int32 CountDelta,EGameplayTagReplicationState TagRepState)
```

AST · строки 715–784

```
717 Если (UE::Net::ShouldUseIrisReplication() && !CVarReplicateTagCountContainerWithIris.GetValueOnAnyThread())
720   Объявляет — const UWorld* World = GetWorld();
721   Объявляет — ENetMode NetMode = World ? World->GetNetMode() : NM_Standalone;
722   Если (NetMode == NM_DedicatedServer || NetMode == NM_ListenServer)
724     Если (TagRepState > EGameplayTagReplicationState::TagOnly)
726       Объявляет — int32& TagCount = GetReplicatedLooseTags_Mutable().TagMap.FindOrAdd(Tag);
727       Вызывает GetReplicatedLooseTags_Mutable().SetTagCount(Tag, FMath::Max(0, TagCount + CountDelta))
729     Иначе
729       Если (TagRepState > EGameplayTagReplicationState::None)
731         Объявляет — int32& TagCount = GetMinimalReplicationTags_Mutable().TagMap.FindOrAdd(Tag);
732         Вызывает GetMinimalReplicationTags_Mutable().SetTagCount(Tag, FMath::Max(0, TagCount + CountDelta))
738 Если (CountDelta > 0)
740   Если (GameplayTagCountContainer.UpdateTagCount(Tag, CountDelta, TagRepState))
742     Вызывает OnTagUpdated(Tag, true)
745 Иначе
745   Если (CountDelta < 0)
747     Объявляет — TArray<FDeferredTagChangeDelegate> DeferredTagChangeDelegates;
748     Если (GameplayTagCountContainer.UpdateTagCount_DeferredParentRemoval(Tag, CountDelta, DeferredTagChangeDelegates))
750       Вызывает GameplayTagCountContainer.FillParentTags()
751       Вызывает OnTagUpdated(Tag, false)
752       Если (UE::Net::ShouldUseIrisReplication() && !CVarReplicateTagCountContainerWithIris.GetValueOnAnyThread())
755         Объявляет — const UWorld* World = GetWorld();
756         Объявляет — ENetMode NetMode = World ? World->GetNetMode() : NM_Standalone;
757         Если (NetMode == NM_DedicatedServer || NetMode == NM_ListenServer)
759           Объявляет — FMinimalReplicationTagCountMap& MTagMap = GetMinimalReplicationTags_Mutable();
760           Если (MTagMap.TagMap.Contains(Tag))
762             Вызывает MTagMap.RemoveTag(Tag)
765           Объявляет — FMinimalReplicationTagCountMap& RLTagMap = GetReplicatedLooseTags_Mutable();
766           Если (RLTagMap.TagMap.Contains(Tag))
768             Вызывает RLTagMap.RemoveTag(Tag)
773       Перебор — for (FDeferredTagChangeDelegate& Delegate : DeferredTagChangeDelegates)
775         Вызывает Delegate.Execute()
780 Если (UE::Net::ShouldUseIrisReplication() && CVarReplicateTagCountContainerWithIris.GetValueOnAnyThread())
782   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(ThisClass, GameplayTagCountContainer, this)
```

<a id="sym-613650"></a>

## UAbilitySystemComponent::UpdateTagMap_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 786 · function

```
void UAbilitySystemComponent::UpdateTagMap_Internal(const FGameplayTagContainer & Container,const int32 CountDelta,EGameplayTagReplicationState TagRepState)
```

AST · строки 786–886

```
788 Если (UE::Net::ShouldUseIrisReplication() && !CVarReplicateTagCountContainerWithIris.GetValueOnAnyThread())
791   Объявляет — const UWorld* World = GetWorld();
792   Объявляет — ENetMode NetMode = World ? World->GetNetMode() : NM_Standalone;
793   Если (NetMode == NM_DedicatedServer || NetMode == NM_ListenServer)
795     Если (TagRepState > EGameplayTagReplicationState::TagOnly)
797       Цикл — for (TArray<FGameplayTag>::TConstIterator TagIt = Container.CreateConstIterator(); TagIt; ++TagIt)
799         Объявляет — const FGameplayTag& Tag = *TagIt;
800         Объявляет — int32& TagCount = GetReplicatedLooseTags_Mutable().TagMap.FindOrAdd(Tag);
801         Вызывает GetReplicatedLooseTags_Mutable().SetTagCount(Tag, FMath::Max(0, TagCount + CountDelta))
804     Иначе
804       Если (TagRepState > EGameplayTagReplicationState::None)
806         Цикл — for (TArray<FGameplayTag>::TConstIterator TagIt = Container.CreateConstIterator(); TagIt; ++TagIt)
808           Объявляет — const FGameplayTag& Tag = *TagIt;
809           Объявляет — int32& TagCount = GetMinimalReplicationTags_Mutable().TagMap.FindOrAdd(Tag);
810           Вызывает GetMinimalReplicationTags_Mutable().SetTagCount(Tag, FMath::Max(0, TagCount + CountDelta))
817 Если (CountDelta > 0)
819   Цикл — for (TArray<FGameplayTag>::TConstIterator TagIt = Container.CreateConstIterator(); TagIt; ++TagIt)
821     Объявляет — const FGameplayTag& Tag = *TagIt;
822     Если (GameplayTagCountContainer.UpdateTagCount(Tag, CountDelta, TagRepState))
824       Вызывает OnTagUpdated(Tag, true)
828 Иначе
828   Если (CountDelta < 0)
831     Объявляет — TArray<FGameplayTag> RemovedTags;
832     Вызывает RemovedTags.Reserve(Container.Num())
833     Объявляет — TArray<FDeferredTagChangeDelegate> DeferredTagChangeDelegates;
835     Цикл — for (TArray<FGameplayTag>::TConstIterator TagIt = Container.CreateConstIterator(); TagIt; ++TagIt)
837       Объявляет — const FGameplayTag& Tag = *TagIt;
838       Если (GameplayTagCountContainer.UpdateTagCount_DeferredParentRemoval(Tag, CountDelta, DeferredTagChangeDelegates))
840         Вызывает RemovedTags.Add(Tag)
841         Если (UE::Net::ShouldUseIrisReplication() && !CVarReplicateTagCountContainerWithIris.GetValueOnAnyThread())
844           Объявляет — const UWorld* World = GetWorld();
845           Объявляет — ENetMode NetMode = World ? World->GetNetMode() : NM_Standalone;
846           Если (NetMode == NM_DedicatedServer || NetMode == NM_ListenServer)
848             Объявляет — FMinimalReplicationTagCountMap& MTagMap = GetMinimalReplicationTags_Mutable();
849             Если (MTagMap.TagMap.Contains(Tag))
851               Вызывает MTagMap.SetTagCount(Tag, 0)
854             Объявляет — FMinimalReplicationTagCountMap& RLTagMap = GetReplicatedLooseTags_Mutable();
855             Если (RLTagMap.TagMap.Contains(Tag))
857               Вызывает RLTagMap.SetTagCount(Tag, 0)
865     Если (RemovedTags.Num() > 0)
867       Вызывает GameplayTagCountContainer.FillParentTags()
870     Перебор — for (FDeferredTagChangeDelegate& Delegate : DeferredTagChangeDelegates)
872       Вызывает Delegate.Execute()
876     Перебор — for (FGameplayTag& Tag : RemovedTags)
878       Вызывает OnTagUpdated(Tag, false)
882 Если (UE::Net::ShouldUseIrisReplication() && CVarReplicateTagCountContainerWithIris.GetValueOnAnyThread())
884   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(ThisClass, GameplayTagCountContainer, this)
```

<a id="sym-613651"></a>

## UAbilitySystemComponent::GetGameplayTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 888 · function

```
int32 UAbilitySystemComponent::GetGameplayTagCount(FGameplayTag GameplayTag) const
```

Возвращает результат GetTagCount с аргументами GameplayTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–893

```
892 Возвращает GetTagCount(GameplayTag)
```

<a id="sym-613652"></a>

## UAbilitySystemComponent::RegisterGameplayTagEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 895 · function

```
FOnGameplayEffectTagCountChanged & UAbilitySystemComponent::RegisterGameplayTagEvent(FGameplayTag Tag,EGameplayTagEventType::Type EventType)
```

Возвращает результат GameplayTagCountContainer.RegisterGameplayTagEvent с аргументами Tag, EventType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 895–898

```
897 Возвращает GameplayTagCountContainer.RegisterGameplayTagEvent(Tag, EventType)
```

<a id="sym-613653"></a>

## UAbilitySystemComponent::UnregisterGameplayTagEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 900 · function

```
bool UAbilitySystemComponent::UnregisterGameplayTagEvent(FDelegateHandle DelegateHandle,FGameplayTag Tag,EGameplayTagEventType::Type EventType)
```

AST · строки 900–903

```
902 Возвращает GameplayTagCountContainer.RegisterGameplayTagEvent(Tag, EventType).Remove(DelegateHandle)
```

<a id="sym-613654"></a>

## UAbilitySystemComponent::RegisterAndCallGameplayTagEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 905 · function

```
FDelegateHandle UAbilitySystemComponent::RegisterAndCallGameplayTagEvent(FGameplayTag Tag,FOnGameplayEffectTagCountChanged::FDelegate Delegate,EGameplayTagEventType::Type EventType)
```

AST · строки 905–916

```
907 Объявляет — FDelegateHandle DelegateHandle = GameplayTagCountContainer.RegisterGameplayTagEvent(Tag, EventType).Add(Delegate);
909 Объявляет — const int32 TagCount = GetTagCount(Tag);
910 Если (TagCount > 0)
912   Вызывает Delegate.Execute(Tag, TagCount)
915 Возвращает DelegateHandle
```

<a id="sym-613655"></a>

## UAbilitySystemComponent::RegisterGenericGameplayTagEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 918 · function

```
FOnGameplayEffectTagCountChanged & UAbilitySystemComponent::RegisterGenericGameplayTagEvent()
```

Возвращает результат GameplayTagCountContainer.RegisterGenericGameplayEvent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 918–921

```
920 Возвращает GameplayTagCountContainer.RegisterGenericGameplayEvent()
```

<a id="sym-613656"></a>

## UAbilitySystemComponent::RegisterGameplayAttributeEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 923 · function

```
FOnGameplayAttributeChange & UAbilitySystemComponent::RegisterGameplayAttributeEvent(FGameplayAttribute Attribute)
```

Границы Ctags с фрагментами · строки 923–928

```
925 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ActiveGameplayEffects.RegisterGameplayAttributeEvent(Attribute);
927 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-613657"></a>

## UAbilitySystemComponent::GetGameplayAttributeValueChangeDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 930 · function

```
FOnGameplayAttributeValueChange & UAbilitySystemComponent::GetGameplayAttributeValueChangeDelegate(FGameplayAttribute Attribute)
```

Возвращает результат ActiveGameplayEffects.GetGameplayAttributeValueChangeDelegate с аргументами Attribute. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 930–933

```
932 Возвращает ActiveGameplayEffects.GetGameplayAttributeValueChangeDelegate(Attribute)
```

<a id="sym-613658"></a>

## UAbilitySystemComponent::GetOutgoingDurationProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 935 · function

```
FProperty * UAbilitySystemComponent::GetOutgoingDurationProperty()
```

AST · строки 935–939

```
937 Объявляет — static FProperty* DurationProperty = FindFieldChecked<FProperty>(UAbilitySystemComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UAbilitySystemComponent, OutgoingDuration));
938 Возвращает DurationProperty
```

<a id="sym-613659"></a>

## UAbilitySystemComponent::GetIncomingDurationProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 941 · function

```
FProperty * UAbilitySystemComponent::GetIncomingDurationProperty()
```

AST · строки 941–945

```
943 Объявляет — static FProperty* DurationProperty = FindFieldChecked<FProperty>(UAbilitySystemComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UAbilitySystemComponent, IncomingDuration));
944 Возвращает DurationProperty
```

<a id="sym-613660"></a>

## UAbilitySystemComponent::GetOutgoingDurationCapture

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 947 · function

```
const FGameplayEffectAttributeCaptureDefinition & UAbilitySystemComponent::GetOutgoingDurationCapture()
```

Границы Ctags · строки 947–953

```
950 Объявляет — static FGameplayEffectAttributeCaptureDefinition OutgoingDurationCapture(GetOutgoingDurationProperty(), EGameplayEffectAttributeCaptureSource::Source, true);
951 Возвращает OutgoingDurationCapture
```

<a id="sym-613661"></a>

## UAbilitySystemComponent::GetIncomingDurationCapture

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 954 · function

```
const FGameplayEffectAttributeCaptureDefinition & UAbilitySystemComponent::GetIncomingDurationCapture()
```

Границы Ctags · строки 954–959

```
957 Объявляет — static FGameplayEffectAttributeCaptureDefinition IncomingDurationCapture(GetIncomingDurationProperty(), EGameplayEffectAttributeCaptureSource::Target, false);
958 Возвращает IncomingDurationCapture
```

<a id="sym-613662"></a>

## UAbilitySystemComponent::ResetTagMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 961 · function

```
void UAbilitySystemComponent::ResetTagMap()
```

Передаёт управление GameplayTagCountContainer.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 961–964

```
963 Вызывает GameplayTagCountContainer.Reset()
```

<a id="sym-613663"></a>

## UAbilitySystemComponent::NotifyTagMap_StackCountChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 966 · function

```
void UAbilitySystemComponent::NotifyTagMap_StackCountChange(const FGameplayTagContainer & Container)
```

AST · строки 966–973

```
968 Цикл — for (TArray<FGameplayTag>::TConstIterator TagIt = Container.CreateConstIterator(); TagIt; ++TagIt)
970   Объявляет — const FGameplayTag& Tag = *TagIt;
971   Вызывает GameplayTagCountContainer.Notify_StackCountChange(Tag)
```

<a id="sym-613664"></a>

## UAbilitySystemComponent::ApplyGameplayEffectSpecToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 975 · function

```
FActiveGameplayEffectHandle UAbilitySystemComponent::ApplyGameplayEffectSpecToTarget(const FGameplayEffectSpec & Spec,UAbilitySystemComponent * Target,FPredictionKey PredictionKey)
```

AST · строки 975–994

```
977 Вызывает SCOPE_CYCLE_COUNTER(STAT_AbilitySystemComp_ApplyGameplayEffectSpecToTarget)
978 Объявляет — UAbilitySystemGlobals& AbilitySystemGlobals = UAbilitySystemGlobals::Get();
980 Если (!AbilitySystemGlobals.ShouldPredictTargetGameplayEffects())
983   Записывает в PredictionKey значение FPredictionKey()
986 Объявляет — FActiveGameplayEffectHandle ReturnHandle;
988 Если (Target)
990   Записывает в ReturnHandle значение Target->ApplyGameplayEffectSpecToSelf(Spec, PredictionKey)
993 Возвращает ReturnHandle
```

<a id="sym-613665"></a>

## UAbilitySystemComponent::ApplyGameplayEffectSpecToSelf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 996 · function

```
FActiveGameplayEffectHandle UAbilitySystemComponent::ApplyGameplayEffectSpecToSelf(const FGameplayEffectSpec & Spec,FPredictionKey PredictionKey)
```

AST · строки 996–1179

```
998 Ветка препроцессора — #if WITH_SERVER_CODE
999   Вызывает SCOPE_CYCLE_COUNTER(STAT_AbilitySystemComp_ApplyGameplayEffectSpecToSelf)
1004 Объявляет — FScopedActiveGameplayEffectLock ScopeLock(ActiveGameplayEffects);
1006 Объявляет — FScopeCurrentGameplayEffectBeingApplied ScopedGEApplication(&Spec, this);
1009 Если (Spec.Def == nullptr)
1011   Вызывает ABILITY_LOG(Verbose, TEXT("UAbilitySystemComponent::ApplyGameplayEffectSpecToSelf called with a Null effect definition"))
1012   Возвращает FActiveGameplayEffectHandle()
1016 Если (!HasNetworkAuthorityToApplyGameplayEffect(PredictionKey))
1018   Возвращает FActiveGameplayEffectHandle()
1022 Если (PredictionKey.IsValidKey() && Spec.GetPeriod() > 0.f)
1024   Если (IsOwnerActorAuthoritative())
1027     Записывает в PredictionKey значение FPredictionKey()
1029   Иначе
1032     Возвращает FActiveGameplayEffectHandle()
1037 Перебор — for (const FGameplayEffectApplicationQuery& ApplicationQuery : GameplayEffectApplicationQueries)
1039   Объявляет — const bool bAllowed = ApplicationQuery.Execute(ActiveGameplayEffects, Spec);
1040   Если (!bAllowed)
1042     Возвращает FActiveGameplayEffectHandle()
1047 Если (!Spec.Def->CanApply(ActiveGameplayEffects, Spec))
1049   Возвращает FActiveGameplayEffectHandle()
1055 Перебор — for (const FGameplayModifierInfo& Mod : Spec.Def->Modifiers)
1057   Если (!Mod.Attribute.IsValid())
1059     Вызывает ABILITY_LOG(Warning, TEXT("%s has a null modifier attribute."), *Spec.Def->GetPathName())
1060     Возвращает FActiveGameplayEffectHandle()
1066 Объявляет — bool bTreatAsInfiniteDuration = GetOwnerRole() != ROLE_Authority && PredictionKey.IsLocalClientKey() && Spec.Def->DurationPolicy == EGameplayEffectDurationType::Instant;
1070 Объявляет — FActiveGameplayEffectHandle MyHandle = FActiveGameplayEffectHandle::GetInstantExecutedHandle();
1071 Объявляет — bool bInvokeGameplayCueApplied = Spec.Def->DurationPolicy != EGameplayEffectDurationType::Instant;
1072 Объявляет — bool bFoundExistingStackableGE = false;
1074 Объявляет — FActiveGameplayEffect* AppliedEffect = nullptr;
1075 Объявляет — FGameplayEffectSpec* OurCopyOfSpec = nullptr;
1076 Объявляет — TUniquePtr<FGameplayEffectSpec> StackSpec;
1078 Если (Spec.Def->DurationPolicy != EGameplayEffectDurationType::Instant || bTreatAsInfiniteDuration)
1080   Записывает в AppliedEffect значение ActiveGameplayEffects.ApplyGameplayEffectSpec(Spec, PredictionKey, bFoundExistingStackableGE)
1081   Если (!AppliedEffect)
1083     Возвращает FActiveGameplayEffectHandle()
1086   Записывает в MyHandle значение AppliedEffect->Handle
1087   Записывает в OurCopyOfSpec значение &(AppliedEffect->Spec)
1090   Если (UE_LOG_ACTIVE(VLogAbilitySystem, Log))
1092     Вызывает UE_VLOG(GetOwnerActor(), VLogAbilitySystem, Log, TEXT("Applied %s"), *OurCopyOfSpec->Def->GetFName().ToString())
1094     Перебор — for (const FGameplayModifierInfo& Modifier : Spec.Def->Modifiers)
1096       Объявляет — float Magnitude = 0.f;
1097       Вызывает Modifier.ModifierMagnitude.AttemptCalculateMagnitude(Spec, Magnitude)
1098       Вызывает UE_VLOG(GetOwnerActor(), VLogAbilitySystem, Log, TEXT("         %s: %s %f"), *Modifier.Attribute.GetName(), *EGameplayModOpToString(Modifier.ModifierOp), Magnitude)
1103 Если (!OurCopyOfSpec)
1105   Записывает в StackSpec значение MakeUnique<FGameplayEffectSpec>(Spec)
1106   Записывает в OurCopyOfSpec значение StackSpec.Get()
1108   Вызывает UAbilitySystemGlobals::Get().GlobalPreGameplayEffectSpecApply(*OurCopyOfSpec, this)
1109   Вызывает OurCopyOfSpec->CaptureAttributeDataFromTarget(this)
1113 Если (bTreatAsInfiniteDuration)
1116   Вызывает OurCopyOfSpec->SetDuration(UGameplayEffect::INFINITE_DURATION, true)
1121 Вызывает UAbilitySystemGlobals::Get().SetCurrentAppliedGE(OurCopyOfSpec)
1127 Если (!bSuppressGameplayCues && !Spec.Def->bSuppressStackingCues && bFoundExistingStackableGE && AppliedEffect && !AppliedEffect->bIsInhibited)
1129   Вызывает ensureMsgf(OurCopyOfSpec, TEXT("OurCopyOfSpec will always be valid if bFoundExistingStackableGE"))
1130   Если (OurCopyOfSpec && OurCopyOfSpec->GetStackCount() >= Spec.GetStackCount())
1133     Если (!IsOwnerActorAuthoritative() && PredictionKey.IsLocalClientKey())
1135       Вызывает InvokeGameplayCueEvent(*OurCopyOfSpec, EGameplayCueEvent::OnActive)
1136       Вызывает InvokeGameplayCueEvent(*OurCopyOfSpec, EGameplayCueEvent::WhileActive)
1138     Иначе
1140       Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->InvokeGameplayCueAddedAndWhileActive_FromSpec(this, *OurCopyOfSpec, PredictionKey)
1148 Если (bTreatAsInfiniteDuration)
1153   Если (!bSuppressGameplayCues)
1155     Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->InvokeGameplayCueExecuted_FromSpec(this, *OurCopyOfSpec, PredictionKey)
1158 Иначе
1158   Если (Spec.Def->DurationPolicy == EGameplayEffectDurationType::Instant)
1161     Вызывает ExecuteGameplayEffect(*OurCopyOfSpec, PredictionKey)
1165 Вызывает Spec.Def->OnApplied(ActiveGameplayEffects, *OurCopyOfSpec, PredictionKey)
1167 Объявляет — UAbilitySystemComponent* InstigatorASC = Spec.GetContext().GetInstigatorAbilitySystemComponent();
1170 Вызывает OnGameplayEffectAppliedToSelf(InstigatorASC, *OurCopyOfSpec, MyHandle)
1173 Если (InstigatorASC)
1175   Вызывает InstigatorASC->OnGameplayEffectAppliedToTarget(this, *OurCopyOfSpec, MyHandle)
1178 Возвращает MyHandle
```

<a id="sym-613666"></a>

## UAbilitySystemComponent::BP_ApplyGameplayEffectSpecToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1181 · function

```
FActiveGameplayEffectHandle UAbilitySystemComponent::BP_ApplyGameplayEffectSpecToTarget(const FGameplayEffectSpecHandle & SpecHandle,UAbilitySystemComponent * Target)
```

AST · строки 1181–1190

```
1183 Объявляет — FActiveGameplayEffectHandle ReturnHandle;
1184 Если (SpecHandle.IsValid() && Target)
1186   Записывает в ReturnHandle значение ApplyGameplayEffectSpecToTarget(*SpecHandle.Data.Get(), Target)
1189 Возвращает ReturnHandle
```

<a id="sym-613667"></a>

## UAbilitySystemComponent::BP_ApplyGameplayEffectSpecToSelf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1192 · function

```
FActiveGameplayEffectHandle UAbilitySystemComponent::BP_ApplyGameplayEffectSpecToSelf(const FGameplayEffectSpecHandle & SpecHandle)
```

AST · строки 1192–1201

```
1194 Объявляет — FActiveGameplayEffectHandle ReturnHandle;
1195 Если (SpecHandle.IsValid())
1197   Записывает в ReturnHandle значение ApplyGameplayEffectSpecToSelf(*SpecHandle.Data.Get())
1200 Возвращает ReturnHandle
```

<a id="sym-613668"></a>

## UAbilitySystemComponent::ExecutePeriodicEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1203 · function

```
void UAbilitySystemComponent::ExecutePeriodicEffect(FActiveGameplayEffectHandle Handle)
```

Передаёт управление ActiveGameplayEffects.ExecutePeriodicGameplayEffect с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 1203–1206

```
1205 Вызывает ActiveGameplayEffects.ExecutePeriodicGameplayEffect(Handle)
```

<a id="sym-613669"></a>

## UAbilitySystemComponent::ExecuteGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1208 · function

```
void UAbilitySystemComponent::ExecuteGameplayEffect(FGameplayEffectSpec & Spec,FPredictionKey PredictionKey)
```

AST · строки 1208–1231

```
1210 Ветка препроцессора — #if WITH_SERVER_CODE
1211   Вызывает SCOPE_CYCLE_COUNTER(STAT_AbilitySystemComp_ExecuteGameplayEffect)
1216 Вызывает check( (Spec.GetDuration() == UGameplayEffect::INSTANT_APPLICATION || Spec.GetPeriod() != UGameplayEffect::NO_PERIOD) )
1218 Если (UE_LOG_ACTIVE(VLogAbilitySystem, Log))
1220   Вызывает UE_VLOG(GetOwnerActor(), VLogAbilitySystem, Log, TEXT("Executed %s"), *Spec.Def->GetFName().ToString())
1222   Перебор — for (const FGameplayModifierInfo& Modifier : Spec.Def->Modifiers)
1224     Объявляет — float Magnitude = 0.f;
1225     Вызывает Modifier.ModifierMagnitude.AttemptCalculateMagnitude(Spec, Magnitude)
1226     Вызывает UE_VLOG(GetOwnerActor(), VLogAbilitySystem, Log, TEXT("         %s: %s %f"), *Modifier.Attribute.GetName(), *EGameplayModOpToString(Modifier.ModifierOp), Magnitude)
1230 Вызывает ActiveGameplayEffects.ExecuteActiveEffectsFrom(Spec, PredictionKey)
```

<a id="sym-613670"></a>

## UAbilitySystemComponent::CheckDurationExpired

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1233 · function

```
void UAbilitySystemComponent::CheckDurationExpired(FActiveGameplayEffectHandle Handle)
```

Передаёт управление ActiveGameplayEffects.CheckDuration с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 1233–1236

```
1235 Вызывает ActiveGameplayEffects.CheckDuration(Handle)
```

<a id="sym-613671"></a>

## UAbilitySystemComponent::GetGameplayEffectDefForHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1238 · function

```
const UGameplayEffect * UAbilitySystemComponent::GetGameplayEffectDefForHandle(FActiveGameplayEffectHandle Handle)
```

AST · строки 1238–1247

```
1240 Объявляет — FActiveGameplayEffect* ActiveGE = ActiveGameplayEffects.GetActiveGameplayEffect(Handle);
1241 Если (ActiveGE)
1243   Возвращает ActiveGE->Spec.Def
1246 Возвращает nullptr
```

<a id="sym-613672"></a>

## UAbilitySystemComponent::RemoveActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1249 · function

```
bool UAbilitySystemComponent::RemoveActiveGameplayEffect(FActiveGameplayEffectHandle Handle,int32 StacksToRemove)
```

AST · строки 1249–1263

```
1251 Объявляет — using namespace UE::AbilitySystem::Private;
1252 Если (!EnumHasAnyFlags(static_cast<EAllowPredictiveGEFlags>(CVarAllowPredictiveGEFlagsValue), EAllowPredictiveGEFlags::AllowNativeRemoveByHandle))
1254   Если (!IsOwnerActorAuthoritative())
1256     Объявляет — const UGameplayEffect* GEDef = GetGameplayEffectDefForHandle(Handle);
1257     Вызывает UE_LOGF(LogAbilitySystem, Warning, "%s called without Authority when attempting to remove %ls. Fix-up code, or temporarily patch using AbilitySystem.Fix.AllowPredictiveGEFlags", __func__, *GetNameSafe(GEDef))
1258     Возвращает false
1262 Возвращает ActiveGameplayEffects.RemoveActiveGameplayEffect(Handle, StacksToRemove)
```

<a id="sym-613673"></a>

## UAbilitySystemComponent::RemoveActiveGameplayEffect_NoReturn

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1265 · function

```
void UAbilitySystemComponent::RemoveActiveGameplayEffect_NoReturn(FActiveGameplayEffectHandle Handle,int32 StacksToRemove)
```

Передаёт управление RemoveActiveGameplayEffect_AllowClientRemoval с аргументами Handle, StacksToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 1265–1269

```
1268 Вызывает RemoveActiveGameplayEffect_AllowClientRemoval(Handle, StacksToRemove)
```

<a id="sym-613674"></a>

## UAbilitySystemComponent::RemoveActiveGameplayEffect_AllowClientRemoval

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1271 · function

```
void UAbilitySystemComponent::RemoveActiveGameplayEffect_AllowClientRemoval(FActiveGameplayEffectHandle Handle,int32 StacksToRemove)
```

Передаёт управление ActiveGameplayEffects.RemoveActiveGameplayEffect с аргументами Handle, StacksToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 1271–1274

```
1273 Вызывает ActiveGameplayEffects.RemoveActiveGameplayEffect(Handle, StacksToRemove)
```

<a id="sym-613675"></a>

## UAbilitySystemComponent::OnRejectedActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1276 · function

```
void UAbilitySystemComponent::OnRejectedActiveGameplayEffect(FActiveGameplayEffectHandle Handle,int32 StacksToRemove)
```

AST · строки 1276–1280

```
1278 Объявляет — constexpr bool bPredictionRejected = true;
1279 Вызывает ActiveGameplayEffects.RemoveActiveGameplayEffect(Handle, StacksToRemove, bPredictionRejected)
```

<a id="sym-613676"></a>

## UAbilitySystemComponent::OnCaughtUpActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1282 · function

```
void UAbilitySystemComponent::OnCaughtUpActiveGameplayEffect(FActiveGameplayEffectHandle Handle,int32 StacksToRemove)
```

Передаёт управление ActiveGameplayEffects.RemoveActiveGameplayEffect с аргументами Handle, StacksToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 1282–1285

```
1284 Вызывает ActiveGameplayEffects.RemoveActiveGameplayEffect(Handle, StacksToRemove)
```

<a id="sym-613677"></a>

## UAbilitySystemComponent::OnPredictiveGameplayEffectStackCaughtUp

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1287 · function

```
void UAbilitySystemComponent::OnPredictiveGameplayEffectStackCaughtUp(FActiveGameplayEffectHandle Handle)
```

Передаёт управление ActiveGameplayEffects.OnPredictiveGameplayEffectStackCaughtUp с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 1287–1290

```
1289 Вызывает ActiveGameplayEffects.OnPredictiveGameplayEffectStackCaughtUp(Handle)
```

<a id="sym-613678"></a>

## UAbilitySystemComponent::RemoveActiveGameplayEffectBySourceEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1292 · function

```
void UAbilitySystemComponent::RemoveActiveGameplayEffectBySourceEffect(TSubclassOf<UGameplayEffect> GameplayEffect,UAbilitySystemComponent * InstigatorAbilitySystemComponent,int32 StacksToRemove)
```

AST · строки 1292–1319

```
1294 Если (GameplayEffect)
1296   Объявляет — FGameplayEffectQuery Query;
1297   Вызывает Query.CustomMatchDelegate.BindLambda([&](const FActiveGameplayEffect& CurEffect) { bool bMatches = false; // First check at matching: backing GE class must be the exact same if (CurEffect.Spec.Def && GameplayEffect == CurEffect.Spec.Def->GetClass()) { // If an instigator is specified, matching is dependent upon it if (InstigatorAbilitySystemComponent) { bMatches = (InstigatorAbilitySystemComponent == CurEffect.Spec.GetEffectContext().GetInstigatorAbilitySystemComponent()); } else { bMatches = true; } } return bMatches; })
1317   Вызывает ActiveGameplayEffects.RemoveActiveEffects(Query, StacksToRemove)
```

<a id="sym-613679"></a>

## UAbilitySystemComponent::RemoveActiveGameplayEffectBySourceEffect::__anonaa0260140402

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1298 · function

```
UAbilitySystemComponent::RemoveActiveGameplayEffectBySourceEffect::__anonaa0260140402(const FActiveGameplayEffect& CurEffect)
```

Лямбда AST · строки 1298–1316

```
1297 Захват лямбды — [&]
1299 Объявляет — bool bMatches = false;
1302 Если (CurEffect.Spec.Def && GameplayEffect == CurEffect.Spec.Def->GetClass())
1305   Если (InstigatorAbilitySystemComponent)
1307     Записывает в bMatches значение (InstigatorAbilitySystemComponent == CurEffect.Spec.GetEffectContext().GetInstigatorAbilitySystemComponent())
1309   Иначе
1311     Записывает в bMatches значение true
1315 Возвращает bMatches
```

<a id="sym-613680"></a>

## UAbilitySystemComponent::GetGameplayEffectDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1321 · function

```
float UAbilitySystemComponent::GetGameplayEffectDuration(FActiveGameplayEffectHandle Handle) const
```

AST · строки 1321–1328

```
1323 Объявляет — float StartEffectTime = 0.0f;
1324 Объявляет — float Duration = 0.0f;
1325 Вызывает ActiveGameplayEffects.GetGameplayEffectStartTimeAndDuration(Handle, StartEffectTime, Duration)
1327 Возвращает Duration
```

<a id="sym-613681"></a>

## UAbilitySystemComponent::RecomputeGameplayEffectStartTimes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1330 · function

```
void UAbilitySystemComponent::RecomputeGameplayEffectStartTimes(const float WorldTime,const float ServerWorldTime)
```

Передаёт управление ActiveGameplayEffects.RecomputeStartWorldTimes с аргументами WorldTime, ServerWorldTime. Сам вызов записан как отдельная инструкция.

AST · строки 1330–1333

```
1332 Вызывает ActiveGameplayEffects.RecomputeStartWorldTimes(WorldTime, ServerWorldTime)
```

<a id="sym-613682"></a>

## UAbilitySystemComponent::GetGameplayEffectStartTimeAndDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1335 · function

```
void UAbilitySystemComponent::GetGameplayEffectStartTimeAndDuration(FActiveGameplayEffectHandle Handle,float & StartEffectTime,float & Duration) const
```

Возвращает результат ActiveGameplayEffects.GetGameplayEffectStartTimeAndDuration с аргументами Handle, StartEffectTime, Duration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1335–1338

```
1337 Возвращает ActiveGameplayEffects.GetGameplayEffectStartTimeAndDuration(Handle, StartEffectTime, Duration)
```

<a id="sym-613683"></a>

## UAbilitySystemComponent::UpdateActiveGameplayEffectSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1340 · function

```
void UAbilitySystemComponent::UpdateActiveGameplayEffectSetByCallerMagnitude(FActiveGameplayEffectHandle ActiveHandle,FGameplayTag SetByCallerTag,float NewValue)
```

Передаёт управление ActiveGameplayEffects.UpdateActiveGameplayEffectSetByCallerMagnitude с аргументами ActiveHandle, SetByCallerTag, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 1340–1343

```
1342 Вызывает ActiveGameplayEffects.UpdateActiveGameplayEffectSetByCallerMagnitude(ActiveHandle, SetByCallerTag, NewValue)
```

<a id="sym-613684"></a>

## UAbilitySystemComponent::UpdateActiveGameplayEffectSetByCallerMagnitudes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1345 · function

```
void UAbilitySystemComponent::UpdateActiveGameplayEffectSetByCallerMagnitudes(FActiveGameplayEffectHandle ActiveHandle,const TMap<FGameplayTag,float> & NewSetByCallerValues)
```

Передаёт управление ActiveGameplayEffects.UpdateActiveGameplayEffectSetByCallerMagnitudes с аргументами ActiveHandle, NewSetByCallerValues. Сам вызов записан как отдельная инструкция.

AST · строки 1345–1348

```
1347 Вызывает ActiveGameplayEffects.UpdateActiveGameplayEffectSetByCallerMagnitudes(ActiveHandle, NewSetByCallerValues)
```

<a id="sym-613685"></a>

## UAbilitySystemComponent::GetGameplayEffectMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1350 · function

```
float UAbilitySystemComponent::GetGameplayEffectMagnitude(FActiveGameplayEffectHandle Handle,FGameplayAttribute Attribute) const
```

Возвращает результат ActiveGameplayEffects.GetGameplayEffectMagnitude с аргументами Handle, Attribute. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1350–1353

```
1352 Возвращает ActiveGameplayEffects.GetGameplayEffectMagnitude(Handle, Attribute)
```

<a id="sym-613686"></a>

## UAbilitySystemComponent::SetActiveGameplayEffectLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1355 · function

```
void UAbilitySystemComponent::SetActiveGameplayEffectLevel(FActiveGameplayEffectHandle ActiveHandle,int32 NewLevel)
```

Передаёт управление ActiveGameplayEffects.SetActiveGameplayEffectLevel с аргументами ActiveHandle, NewLevel. Сам вызов записан как отдельная инструкция.

AST · строки 1355–1358

```
1357 Вызывает ActiveGameplayEffects.SetActiveGameplayEffectLevel(ActiveHandle, NewLevel)
```

<a id="sym-613687"></a>

## UAbilitySystemComponent::SetActiveGameplayEffectLevelUsingQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1360 · function

```
void UAbilitySystemComponent::SetActiveGameplayEffectLevelUsingQuery(FGameplayEffectQuery Query,int32 NewLevel)
```

AST · строки 1360–1367

```
1362 Объявляет — TArray<FActiveGameplayEffectHandle> ActiveGameplayEffectHandles = ActiveGameplayEffects.GetActiveEffects(Query);
1363 Перебор — for (FActiveGameplayEffectHandle ActiveHandle : ActiveGameplayEffectHandles)
1365   Вызывает SetActiveGameplayEffectLevel(ActiveHandle, NewLevel)
```

<a id="sym-613688"></a>

## UAbilitySystemComponent::GetCurrentStackCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1369 · function

```
int32 UAbilitySystemComponent::GetCurrentStackCount(FActiveGameplayEffectHandle Handle) const
```

AST · строки 1369–1376

```
1371 Если (const FActiveGameplayEffect* ActiveGE = ActiveGameplayEffects.GetActiveGameplayEffect(Handle))
1373   Возвращает ActiveGE->Spec.GetStackCount()
1375 Возвращает 0
```

<a id="sym-613689"></a>

## UAbilitySystemComponent::GetCurrentStackCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1378 · function

```
int32 UAbilitySystemComponent::GetCurrentStackCount(FGameplayAbilitySpecHandle Handle) const
```

AST · строки 1378–1386

```
1380 Объявляет — FActiveGameplayEffectHandle GEHandle = FindActiveGameplayEffectHandle(Handle);
1381 Если (GEHandle.IsValid())
1383   Возвращает GetCurrentStackCount(GEHandle)
1385 Возвращает 0
```

<a id="sym-613690"></a>

## UAbilitySystemComponent::GetActiveGEDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1388 · function

```
FString UAbilitySystemComponent::GetActiveGEDebugString(FActiveGameplayEffectHandle Handle) const
```

AST · строки 1388–1398

```
1390 Объявляет — FString Str;
1392 Если (const FActiveGameplayEffect* ActiveGE = ActiveGameplayEffects.GetActiveGameplayEffect(Handle))
1394   Записывает в Str значение FString::Printf(TEXT("%s - (Level: %.2f. Stacks: %d)"), *ActiveGE->Spec.Def->GetName(), ActiveGE->Spec.GetLevel(), ActiveGE->Spec.GetStackCount())
1397 Возвращает Str
```

<a id="sym-613691"></a>

## UAbilitySystemComponent::FindActiveGameplayEffectHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1401 · function

```
FActiveGameplayEffectHandle UAbilitySystemComponent::FindActiveGameplayEffectHandle(FGameplayAbilitySpecHandle Handle) const
```

AST с фрагментами · строки 1401–1423

```
1403 Перебор — for (const FActiveGameplayEffect& ActiveGE : &ActiveGameplayEffects)
1406   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1417   Если (ActiveGE.GrantedAbilityHandles.Contains(Handle))
1419     Возвращает ActiveGE.Handle
1422 Возвращает FActiveGameplayEffectHandle()
```

<a id="sym-613692"></a>

## UAbilitySystemComponent::InitDefaultGameplayCueParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1425 · function

```
void UAbilitySystemComponent::InitDefaultGameplayCueParameters(FGameplayCueParameters & Parameters)
```

AST · строки 1425–1429

```
1427 Записывает в Parameters.Instigator значение GetOwnerActor()
1428 Записывает в Parameters.EffectCauser значение GetAvatarActor_Direct()
```

<a id="sym-613693"></a>

## UAbilitySystemComponent::IsReadyForGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1431 · function

```
bool UAbilitySystemComponent::IsReadyForGameplayCues()
```

AST · строки 1431–1440

```
1434 Объявляет — AActor* ActorAvatar = nullptr;
1435 Если (AbilityActorInfo.IsValid())
1437   Записывает в ActorAvatar значение AbilityActorInfo->AvatarActor.Get()
1439 Возвращает ActorAvatar != nullptr
```

<a id="sym-613694"></a>

## UAbilitySystemComponent::InvokeGameplayCueEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1442 · function

```
void UAbilitySystemComponent::InvokeGameplayCueEvent(const FGameplayEffectSpecForRPC & Spec,EGameplayCueEvent::Type EventType)
```

AST · строки 1442–1491

```
1444 Ветка препроцессора — #if WITH_SERVER_CODE
1445   Вызывает SCOPE_CYCLE_COUNTER(STAT_AbilitySystemComp_InvokeGameplayCueEvent)
1448 Объявляет — AActor* ActorAvatar = AbilityActorInfo->AvatarActor.Get();
1449 Если (ActorAvatar == nullptr || bSuppressGameplayCues)
1452   Завершает вызов без значения
1455 Если (!Spec.Def)
1457   Вызывает ABILITY_LOG(Warning, TEXT("InvokeGameplayCueEvent Actor %s that has no gameplay effect!"), ActorAvatar ? *ActorAvatar->GetName() : TEXT("nullptr"))
1458   Завершает вызов без значения
1461 Объявляет — float ExecuteLevel = Spec.GetLevel();
1463 Объявляет — FGameplayCueParameters CueParameters(Spec);
1465 Объявляет — FGameplayEffectQuery EffectQuery;
1466 Записывает в EffectQuery.EffectDefinition значение Spec.Def->GetClass()
1467 Записывает в CueParameters.bGameplayEffectActive значение Spec.Def->DurationPolicy == EGameplayEffectDurationType::Instant || ActiveGameplayEffects.GetActiveEffectCount(EffectQuery) > 0
1469 Перебор — for (FGameplayEffectCue CueInfo : Spec.Def->GameplayCues)
1471   Если (CueInfo.MagnitudeAttribute.IsValid())
1473     Если (const FGameplayEffectModifiedAttribute* ModifiedAttribute = Spec.GetModifiedAttribute(CueInfo.MagnitudeAttribute))
1475       Записывает в CueParameters.RawMagnitude значение ModifiedAttribute->TotalMagnitude
1477     Иначе
1479       Записывает в CueParameters.RawMagnitude значение 0.0f
1482   Иначе
1484     Записывает в CueParameters.RawMagnitude значение 0.0f
1487   Записывает в CueParameters.NormalizedMagnitude значение CueInfo.NormalizeLevel(ExecuteLevel)
1489   Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->HandleGameplayCues(ActorAvatar, CueInfo.GameplayCueTags, EventType, CueParameters)
```

<a id="sym-613695"></a>

## UAbilitySystemComponent::InvokeGameplayCueEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1493 · function

```
void UAbilitySystemComponent::InvokeGameplayCueEvent(const FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,FGameplayEffectContextHandle EffectContext)
```

AST · строки 1493–1501

```
1495 Объявляет — FGameplayCueParameters CueParameters(EffectContext);
1497 Записывает в CueParameters.NormalizedMagnitude значение 1.f
1498 Записывает в CueParameters.RawMagnitude значение 0.f
1500 Вызывает InvokeGameplayCueEvent(GameplayCueTag, EventType, CueParameters)
```

<a id="sym-613696"></a>

## UAbilitySystemComponent::InvokeGameplayCueEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1503 · function

```
void UAbilitySystemComponent::InvokeGameplayCueEvent(const FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & GameplayCueParameters)
```

AST · строки 1503–1514

```
1505 Если (ensureMsgf(AbilityActorInfo != nullptr, TEXT("AbilityActorInfo is null for %s. Probably OnRegister of the AbilitySystemComponent was not called yet."), *this->GetOwner()->GetName()))
1507   Объявляет — AActor* ActorAvatar = AbilityActorInfo->AvatarActor.Get();
1509   Если (ActorAvatar != nullptr && !bSuppressGameplayCues)
1511     Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->HandleGameplayCue(ActorAvatar, GameplayCueTag, EventType, GameplayCueParameters)
```

<a id="sym-613697"></a>

## UAbilitySystemComponent::ExecuteGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1516 · function

```
void UAbilitySystemComponent::ExecuteGameplayCue(const FGameplayTag GameplayCueTag,FGameplayEffectContextHandle EffectContext)
```

AST · строки 1516–1520

```
1519 Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->InvokeGameplayCueExecuted(this, GameplayCueTag, ScopedPredictionKey, EffectContext)
```

<a id="sym-613698"></a>

## UAbilitySystemComponent::ExecuteGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1522 · function

```
void UAbilitySystemComponent::ExecuteGameplayCue(const FGameplayTag GameplayCueTag,const FGameplayCueParameters & GameplayCueParameters)
```

AST · строки 1522–1526

```
1525 Вызывает UAbilitySystemGlobals::Get().GetGameplayCueManager()->InvokeGameplayCueExecuted_WithParams(this, GameplayCueTag, ScopedPredictionKey, GameplayCueParameters)
```

<a id="sym-613699"></a>

## UAbilitySystemComponent::AddGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1528 · function

```
void UAbilitySystemComponent::AddGameplayCue(const FGameplayTag GameplayCueTag,FGameplayEffectContextHandle EffectContext)
```

Передаёт управление AddGameplayCue_Internal с аргументами GameplayCueTag, EffectContext, ActiveGameplayCues. Сам вызов записан как отдельная инструкция.

AST · строки 1528–1531

```
1530 Вызывает AddGameplayCue_Internal(GameplayCueTag, EffectContext, ActiveGameplayCues)
```

<a id="sym-613700"></a>

## UAbilitySystemComponent::AddGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1533 · function

```
void UAbilitySystemComponent::AddGameplayCue(const FGameplayTag GameplayCueTag,const FGameplayCueParameters & GameplayCueParameters)
```

Передаёт управление AddGameplayCue_Internal с аргументами GameplayCueTag, GameplayCueParameters, ActiveGameplayCues. Сам вызов записан как отдельная инструкция.

AST · строки 1533–1536

```
1535 Вызывает AddGameplayCue_Internal(GameplayCueTag, GameplayCueParameters, ActiveGameplayCues)
```

<a id="sym-613701"></a>

## UAbilitySystemComponent::AddGameplayCue_MinimalReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1538 · function

```
void UAbilitySystemComponent::AddGameplayCue_MinimalReplication(const FGameplayTag GameplayCueTag,FGameplayEffectContextHandle EffectContext)
```

Передаёт управление AddGameplayCue_Internal с аргументами GameplayCueTag, EffectContext, MinimalReplicationGameplayCues. Сам вызов записан как отдельная инструкция.

AST · строки 1538–1541

```
1540 Вызывает AddGameplayCue_Internal(GameplayCueTag, EffectContext, MinimalReplicationGameplayCues)
```

<a id="sym-613702"></a>

## UAbilitySystemComponent::AddGameplayCue_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1543 · function

```
void UAbilitySystemComponent::AddGameplayCue_Internal(const FGameplayTag GameplayCueTag,FGameplayEffectContextHandle & EffectContext,FActiveGameplayCueContainer & GameplayCueContainer)
```

AST · строки 1543–1553

```
1545 Если (EffectContext.IsValid() == false)
1547   Записывает в EffectContext значение MakeEffectContext()
1550 Объявляет — FGameplayCueParameters Parameters(EffectContext);
1552 Вызывает AddGameplayCue_Internal(GameplayCueTag, Parameters, GameplayCueContainer)
```

<a id="sym-613703"></a>

## UAbilitySystemComponent::AddGameplayCue_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1555 · function

```
void UAbilitySystemComponent::AddGameplayCue_Internal(const FGameplayTag GameplayCueTag,const FGameplayCueParameters & GameplayCueParameters,FActiveGameplayCueContainer & GameplayCueContainer)
```

AST · строки 1555–1615

```
1557 Если (IsOwnerActorAuthoritative())
1559   Если (!GameplayCueTag.IsValid())
1561     Завершает вызов без значения
1564   Объявляет — const bool bWasInList = GameplayCueContainer.HasCue(GameplayCueTag);
1566   Вызывает ForceReplication()
1567   Вызывает GameplayCueContainer.AddCue(GameplayCueTag, ScopedPredictionKey, GameplayCueParameters)
1572   Объявляет — FPredictionKey PredictionKeyForRPC = ScopedPredictionKey;
1575   Если (ReplicationMode == EGameplayEffectReplicationMode::Mixed)
1577     Если (GameplayCueContainer.bMinimalReplication)
1580       Записывает в PredictionKeyForRPC значение FPredictionKey::CreateNewServerInitiatedKey(this)
1582     Иначе
1587       Если (ScopedPredictionKey.IsServerInitiatedKey())
1589         Записывает в PredictionKeyForRPC значение FPredictionKey()
1595   Если (IAbilitySystemReplicationProxyInterface* ReplicationInterface = GetReplicationInterface())
1597     Вызывает ReplicationInterface->Call_InvokeGameplayCueAdded_WithParams(GameplayCueTag, PredictionKeyForRPC, GameplayCueParameters)
1601   Если (!bWasInList)
1604     Вызывает InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::WhileActive, GameplayCueParameters)
1607 Иначе
1607   Если (ScopedPredictionKey.IsLocalClientKey())
1609     Вызывает GameplayCueContainer.PredictiveAdd(GameplayCueTag, ScopedPredictionKey)
1612     Вызывает InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::OnActive, GameplayCueParameters)
1613     Вызывает InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::WhileActive, GameplayCueParameters)
```

<a id="sym-613704"></a>

## UAbilitySystemComponent::RemoveGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1617 · function

```
void UAbilitySystemComponent::RemoveGameplayCue(const FGameplayTag GameplayCueTag)
```

Передаёт управление RemoveGameplayCue_Internal с аргументами GameplayCueTag, ActiveGameplayCues. Сам вызов записан как отдельная инструкция.

AST · строки 1617–1620

```
1619 Вызывает RemoveGameplayCue_Internal(GameplayCueTag, ActiveGameplayCues)
```

<a id="sym-613705"></a>

## UAbilitySystemComponent::RemoveGameplayCue_MinimalReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1622 · function

```
void UAbilitySystemComponent::RemoveGameplayCue_MinimalReplication(const FGameplayTag GameplayCueTag)
```

Передаёт управление RemoveGameplayCue_Internal с аргументами GameplayCueTag, MinimalReplicationGameplayCues. Сам вызов записан как отдельная инструкция.

AST · строки 1622–1625

```
1624 Вызывает RemoveGameplayCue_Internal(GameplayCueTag, MinimalReplicationGameplayCues)
```

<a id="sym-613706"></a>

## UAbilitySystemComponent::RemoveGameplayCue_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1627 · function

```
void UAbilitySystemComponent::RemoveGameplayCue_Internal(const FGameplayTag GameplayCueTag,FActiveGameplayCueContainer & GameplayCueContainer)
```

AST · строки 1627–1637

```
1629 Если (IsOwnerActorAuthoritative())
1631   Вызывает GameplayCueContainer.RemoveCue(GameplayCueTag)
1633 Иначе
1633   Если (ScopedPredictionKey.IsLocalClientKey())
1635     Вызывает GameplayCueContainer.PredictiveRemove(GameplayCueTag)
```

<a id="sym-613707"></a>

## UAbilitySystemComponent::RemoveAllGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1639 · function

```
void UAbilitySystemComponent::RemoveAllGameplayCues()
```

AST · строки 1639–1650

```
1641 Объявляет — TArray<FGameplayTag, TInlineAllocator<16>> GameplayCueTagsToRemove;
1642 Перебор — for (const FActiveGameplayCue& Cue : ActiveGameplayCues.GameplayCues)
1644   Вызывает GameplayCueTagsToRemove.Emplace(Cue.GameplayCueTag)
1646 Перебор — for (const FGameplayTag& CueTagToRemove : GameplayCueTagsToRemove)
1648   Вызывает RemoveGameplayCue(CueTagToRemove)
```

<a id="sym-613708"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCueExecuted_FromSpec_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1652 · function

```
void UAbilitySystemComponent::NetMulticast_InvokeGameplayCueExecuted_FromSpec_Implementation(const FGameplayEffectSpecForRPC Spec,FPredictionKey PredictionKey)
```

AST · строки 1652–1658

```
1654 Если (IsOwnerActorAuthoritative() || PredictionKey.IsLocalClientKey() == false)
1656   Вызывает InvokeGameplayCueEvent(Spec, EGameplayCueEvent::Executed)
```

<a id="sym-613709"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCueExecuted_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1660 · function

```
void UAbilitySystemComponent::NetMulticast_InvokeGameplayCueExecuted_Implementation(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

AST · строки 1660–1666

```
1662 Если (IsOwnerActorAuthoritative() || PredictionKey.IsLocalClientKey() == false)
1664   Вызывает InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::Executed, EffectContext)
```

<a id="sym-613710"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCuesExecuted_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1668 · function

```
void UAbilitySystemComponent::NetMulticast_InvokeGameplayCuesExecuted_Implementation(const FGameplayTagContainer GameplayCueTags,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

AST · строки 1668–1677

```
1670 Если (IsOwnerActorAuthoritative() || PredictionKey.IsLocalClientKey() == false)
1672   Перебор — for (const FGameplayTag& GameplayCueTag : GameplayCueTags)
1674     Вызывает InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::Executed, EffectContext)
```

<a id="sym-613711"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCueExecuted_WithParams_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1679 · function

```
void UAbilitySystemComponent::NetMulticast_InvokeGameplayCueExecuted_WithParams_Implementation(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

AST · строки 1679–1685

```
1681 Если (IsOwnerActorAuthoritative() || PredictionKey.IsLocalClientKey() == false)
1683   Вызывает InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::Executed, GameplayCueParameters)
```

<a id="sym-613712"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCuesExecuted_WithParams_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1687 · function

```
void UAbilitySystemComponent::NetMulticast_InvokeGameplayCuesExecuted_WithParams_Implementation(const FGameplayTagContainer GameplayCueTags,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

AST · строки 1687–1696

```
1689 Если (IsOwnerActorAuthoritative() || PredictionKey.IsLocalClientKey() == false)
1691   Перебор — for (const FGameplayTag& GameplayCueTag : GameplayCueTags)
1693     Вызывает InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::Executed, GameplayCueParameters)
```

<a id="sym-613713"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAdded_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1698 · function

```
void UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAdded_Implementation(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

AST · строки 1698–1704

```
1700 Если (IsOwnerActorAuthoritative() || PredictionKey.IsLocalClientKey() == false)
1702   Вызывает InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::OnActive, EffectContext)
```

<a id="sym-613714"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAdded_WithParams_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1706 · function

```
void UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAdded_WithParams_Implementation(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters Parameters)
```

AST · строки 1706–1717

```
1711 Объявляет — bool bIsMixedReplicationFromServer = (ReplicationMode == EGameplayEffectReplicationMode::Mixed && PredictionKey.IsServerInitiatedKey() && AbilityActorInfo->IsLocallyControlledPlayer());
1713 Если (IsOwnerActorAuthoritative() || (PredictionKey.IsLocalClientKey() == false && !bIsMixedReplicationFromServer))
1715   Вызывает InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::OnActive, Parameters)
```

<a id="sym-613715"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAddedAndWhileActive_FromSpec_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1719 · function

```
void UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAddedAndWhileActive_FromSpec_Implementation(const FGameplayEffectSpecForRPC & Spec,FPredictionKey PredictionKey)
```

AST · строки 1719–1726

```
1721 Если (IsOwnerActorAuthoritative() || PredictionKey.IsLocalClientKey() == false)
1723   Вызывает InvokeGameplayCueEvent(Spec, EGameplayCueEvent::OnActive)
1724   Вызывает InvokeGameplayCueEvent(Spec, EGameplayCueEvent::WhileActive)
```

<a id="sym-613716"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAddedAndWhileActive_WithParams_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1728 · function

```
void UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAddedAndWhileActive_WithParams_Implementation(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

AST · строки 1728–1735

```
1730 Если (IsOwnerActorAuthoritative() || PredictionKey.IsLocalClientKey() == false)
1732   Вызывает InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::OnActive, GameplayCueParameters)
1733   Вызывает InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::WhileActive, GameplayCueParameters)
```

<a id="sym-613717"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCuesAddedAndWhileActive_WithParams_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1737 · function

```
void UAbilitySystemComponent::NetMulticast_InvokeGameplayCuesAddedAndWhileActive_WithParams_Implementation(const FGameplayTagContainer GameplayCueTags,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

AST · строки 1737–1747

```
1739 Если (IsOwnerActorAuthoritative() || PredictionKey.IsLocalClientKey() == false)
1741   Перебор — for (const FGameplayTag& GameplayCueTag : GameplayCueTags)
1743     Вызывает InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::OnActive, GameplayCueParameters)
1744     Вызывает InvokeGameplayCueEvent(GameplayCueTag, EGameplayCueEvent::WhileActive, GameplayCueParameters)
```

<a id="sym-613718"></a>

## UAbilitySystemComponent::GetActiveEffectsTimeRemaining

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1749 · function

```
TArray<float> UAbilitySystemComponent::GetActiveEffectsTimeRemaining(const FGameplayEffectQuery & Query) const
```

Возвращает результат ActiveGameplayEffects.GetActiveEffectsTimeRemaining с аргументами Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1749–1752

```
1751 Возвращает ActiveGameplayEffects.GetActiveEffectsTimeRemaining(Query)
```

<a id="sym-613719"></a>

## UAbilitySystemComponent::GetActiveEffectsTimeRemainingAndDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1754 · function

```
TArray<TPair<float,float>> UAbilitySystemComponent::GetActiveEffectsTimeRemainingAndDuration(const FGameplayEffectQuery & Query) const
```

Возвращает результат ActiveGameplayEffects.GetActiveEffectsTimeRemainingAndDuration с аргументами Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1754–1757

```
1756 Возвращает ActiveGameplayEffects.GetActiveEffectsTimeRemainingAndDuration(Query)
```

<a id="sym-613720"></a>

## UAbilitySystemComponent::GetActiveEffectsDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1759 · function

```
TArray<float> UAbilitySystemComponent::GetActiveEffectsDuration(const FGameplayEffectQuery & Query) const
```

Возвращает результат ActiveGameplayEffects.GetActiveEffectsDuration с аргументами Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1759–1762

```
1761 Возвращает ActiveGameplayEffects.GetActiveEffectsDuration(Query)
```

<a id="sym-613721"></a>

## UAbilitySystemComponent::GetActiveEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1764 · function

```
TArray<FActiveGameplayEffectHandle> UAbilitySystemComponent::GetActiveEffects(const FGameplayEffectQuery & Query) const
```

Возвращает результат ActiveGameplayEffects.GetActiveEffects с аргументами Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1764–1767

```
1766 Возвращает ActiveGameplayEffects.GetActiveEffects(Query)
```

<a id="sym-613722"></a>

## UAbilitySystemComponent::GetActiveEffectsWithAllTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1769 · function

```
TArray<FActiveGameplayEffectHandle> UAbilitySystemComponent::GetActiveEffectsWithAllTags(FGameplayTagContainer Tags) const
```

AST · строки 1769–1772

```
1771 Возвращает GetActiveEffects(FGameplayEffectQuery::MakeQuery_MatchAllEffectTags(Tags))
```

<a id="sym-613723"></a>

## UAbilitySystemComponent::GetActiveEffectsEndTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1774 · function

```
float UAbilitySystemComponent::GetActiveEffectsEndTime(const FGameplayEffectQuery & Query) const
```

AST · строки 1774–1778

```
1776 Объявляет — TArray<AActor*> DummyInstigators;
1777 Возвращает ActiveGameplayEffects.GetActiveEffectsEndTime(Query, DummyInstigators)
```

<a id="sym-613724"></a>

## UAbilitySystemComponent::GetActiveEffectsEndTimeWithInstigators

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1780 · function

```
float UAbilitySystemComponent::GetActiveEffectsEndTimeWithInstigators(const FGameplayEffectQuery & Query,TArray<AActor * > & Instigators) const
```

Возвращает результат ActiveGameplayEffects.GetActiveEffectsEndTime с аргументами Query, Instigators. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1780–1783

```
1782 Возвращает ActiveGameplayEffects.GetActiveEffectsEndTime(Query, Instigators)
```

<a id="sym-613725"></a>

## UAbilitySystemComponent::GetActiveEffectsEndTimeAndDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1785 · function

```
bool UAbilitySystemComponent::GetActiveEffectsEndTimeAndDuration(const FGameplayEffectQuery & Query,float & EndTime,float & Duration) const
```

AST · строки 1785–1789

```
1787 Объявляет — TArray<AActor*> DummyInstigators;
1788 Возвращает ActiveGameplayEffects.GetActiveEffectsEndTimeAndDuration(Query, EndTime, Duration, DummyInstigators)
```

<a id="sym-613726"></a>

## UAbilitySystemComponent::ModifyActiveEffectStartTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1791 · function

```
void UAbilitySystemComponent::ModifyActiveEffectStartTime(FActiveGameplayEffectHandle Handle,float StartTimeDiff)
```

Передаёт управление ActiveGameplayEffects.ModifyActiveEffectStartTime с аргументами Handle, StartTimeDiff. Сам вызов записан как отдельная инструкция.

AST · строки 1791–1794

```
1793 Вызывает ActiveGameplayEffects.ModifyActiveEffectStartTime(Handle, StartTimeDiff)
```

<a id="sym-613727"></a>

## UAbilitySystemComponent::RemoveActiveEffectsWithTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1796 · function

```
int32 UAbilitySystemComponent::RemoveActiveEffectsWithTags(const FGameplayTagContainer Tags)
```

AST · строки 1796–1803

```
1798 Если (IsOwnerActorAuthoritative())
1800   Возвращает RemoveActiveEffects(FGameplayEffectQuery::MakeQuery_MatchAnyEffectTags(Tags))
1802 Возвращает 0
```

<a id="sym-613728"></a>

## UAbilitySystemComponent::RemoveActiveEffectsWithSourceTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1805 · function

```
int32 UAbilitySystemComponent::RemoveActiveEffectsWithSourceTags(FGameplayTagContainer Tags)
```

AST · строки 1805–1812

```
1807 Если (IsOwnerActorAuthoritative())
1809   Возвращает RemoveActiveEffects(FGameplayEffectQuery::MakeQuery_MatchAnySourceSpecTags(Tags))
1811 Возвращает 0
```

<a id="sym-613729"></a>

## UAbilitySystemComponent::RemoveActiveEffectsWithAppliedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1814 · function

```
int32 UAbilitySystemComponent::RemoveActiveEffectsWithAppliedTags(FGameplayTagContainer Tags)
```

AST · строки 1814–1821

```
1816 Если (IsOwnerActorAuthoritative())
1818   Возвращает RemoveActiveEffects(FGameplayEffectQuery::MakeQuery_MatchAnyOwningTags(Tags))
1820 Возвращает 0
```

<a id="sym-613730"></a>

## UAbilitySystemComponent::RemoveActiveEffectsWithGrantedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1823 · function

```
int32 UAbilitySystemComponent::RemoveActiveEffectsWithGrantedTags(const FGameplayTagContainer Tags)
```

AST · строки 1823–1830

```
1825 Если (IsOwnerActorAuthoritative())
1827   Возвращает RemoveActiveEffects(FGameplayEffectQuery::MakeQuery_MatchAnyOwningTags(Tags))
1829 Возвращает 0
```

<a id="sym-613731"></a>

## UAbilitySystemComponent::RemoveActiveEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1832 · function

```
int32 UAbilitySystemComponent::RemoveActiveEffects(const FGameplayEffectQuery & Query,int32 StacksToRemove)
```

AST · строки 1832–1840

```
1834 Если (IsOwnerActorAuthoritative())
1836   Возвращает ActiveGameplayEffects.RemoveActiveEffects(Query, StacksToRemove)
1839 Возвращает 0
```

<a id="sym-613732"></a>

## UAbilitySystemComponent::GetLifetimeReplicatedProps

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1842 · function

```
void UAbilitySystemComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1842–1877

```
1846 Объявляет — FDoRepLifetimeParams Params;
1847 Записывает в Params.bIsPushBased значение true
1849 Записывает в Params.Condition значение (bUseReplicationConditionForActiveGameplayEffects ? COND_Dynamic : COND_None)
1850 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UAbilitySystemComponent, ActiveGameplayEffects, Params)
1852 Записывает в Params.Condition значение COND_None
1853 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UAbilitySystemComponent, SpawnedAttributes, Params)
1854 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UAbilitySystemComponent, ActiveGameplayCues, Params)
1855 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UAbilitySystemComponent, RepAnimMontageInfo, Params)
1856 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UAbilitySystemComponent, OwnerActor, Params)
1857 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UAbilitySystemComponent, AvatarActor, Params)
1858 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UAbilitySystemComponent, GameplayTagCountContainer, Params)
1859 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UAbilitySystemComponent, ReplicatedLooseTags, Params)
1861 Записывает в Params.Condition значение COND_ReplayOrOwner
1862 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UAbilitySystemComponent, ActivatableAbilities, Params)
1864 Записывает в Params.Condition значение COND_ReplayOnly
1865 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UAbilitySystemComponent, ClientDebugStrings, Params)
1866 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UAbilitySystemComponent, ServerDebugStrings, Params)
1868 Записывает в Params.Condition значение COND_OwnerOnly
1869 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UAbilitySystemComponent, BlockedAbilityBindings, Params)
1870 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UAbilitySystemComponent, ReplicatedPredictionKeyMap, Params)
1872 Записывает в Params.Condition значение COND_SkipOwner
1873 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UAbilitySystemComponent, MinimalReplicationGameplayCues, Params)
1874 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UAbilitySystemComponent, MinimalReplicationTags, Params)
1876 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
```

<a id="sym-613733"></a>

## UAbilitySystemComponent::GetReplicatedCustomConditionState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1879 · function

```
void UAbilitySystemComponent::GetReplicatedCustomConditionState(FCustomPropertyConditionState & OutActiveState) const
```

AST · строки 1879–1886

```
1881 Если (ActiveGameplayEffects.IsUsingReplicationCondition())
1883   Вызывает DOREPDYNAMICCONDITION_INITCONDITION_FAST(ThisClass, ActiveGameplayEffects, ActiveGameplayEffects.GetReplicationCondition())
1885 Вызывает DOREPCUSTOMCONDITION_ACTIVE_FAST(ThisClass, MinimalReplicationGameplayCues, MinimalReplicationGameplayCues.ShouldReplicate())
```

<a id="sym-613734"></a>

## UAbilitySystemComponent::UpdateActiveGameplayEffectsReplicationCondition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1888 · function

```
void UAbilitySystemComponent::UpdateActiveGameplayEffectsReplicationCondition()
```

AST · строки 1888–1894

```
1890 Если (ActiveGameplayEffects.IsUsingReplicationCondition())
1892   Вызывает DOREPDYNAMICCONDITION_SETCONDITION_FAST(ThisClass, ActiveGameplayEffects, ActiveGameplayEffects.GetReplicationCondition())
```

<a id="sym-613735"></a>

## UAbilitySystemComponent::UpdateMinimalReplicationGameplayCuesCondition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1896 · function

```
void UAbilitySystemComponent::UpdateMinimalReplicationGameplayCuesCondition()
```

AST · строки 1896–1899

```
1898 Вызывает DOREPCUSTOMCONDITION_SETACTIVE_FAST(ThisClass, MinimalReplicationGameplayCues, MinimalReplicationGameplayCues.ShouldReplicate())
```

<a id="sym-613736"></a>

## UAbilitySystemComponent::ForceReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1901 · function

```
void UAbilitySystemComponent::ForceReplication()
```

AST · строки 1901–1917

```
1903 Объявляет — AActor *OwningActor = GetOwner();
1904 Если (OwningActor)
1906   Вызывает OwningActor->ForceNetUpdate()
1908   Если (ReplicationProxyEnabled && bForceReplicationAlsoUpdatesReplicatedProxyInterface)
1910     Объявляет — IAbilitySystemReplicationProxyInterface* ReplicationProxy = GetReplicationInterface();
1911     Если (ReplicationProxy && ReplicationProxy != this)
1913       Вызывает ReplicationProxy->ForceReplication()
```

<a id="sym-613737"></a>

## UAbilitySystemComponent::ForceAvatarReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1919 · function

```
void UAbilitySystemComponent::ForceAvatarReplication()
```

AST · строки 1919–1925

```
1921 Если (AActor* LocalAvatarActor = GetAvatarActor_Direct())
1923   Вызывает LocalAvatarActor->ForceNetUpdate()
```

<a id="sym-613738"></a>

## UAbilitySystemComponent::ReplicateSubobjects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1927 · function

```
bool UAbilitySystemComponent::ReplicateSubobjects(UActorChannel * Channel,FOutBunch * Bunch,FReplicationFlags * RepFlags)
```

AST · строки 1927–1957

```
1929 Ветка препроцессора — #if SUBOBJECT_TRANSITION_VALIDATION
1932   Если (UActorChannel::CanIgnoreDeprecatedReplicateSubObjects())
1934     Возвращает false
1938 Объявляет — bool WroteSomething = Super::ReplicateSubobjects(Channel, Bunch, RepFlags);
1940 Перебор — for (const UAttributeSet* Set : GetSpawnedAttributes())
1942   Если (IsValid(Set))
1944     Обновляет WroteSomething операцией |= с Channel->ReplicateSubobject(const_cast<UAttributeSet*>(Set), *Bunch, *RepFlags)
1948 Перебор — for (UGameplayAbility* Ability : GetReplicatedInstancedAbilities())
1950   Если (IsValid(Ability))
1952     Обновляет WroteSomething операцией |= с Channel->ReplicateSubobject(Ability, *Bunch, *RepFlags)
1956 Возвращает WroteSomething
```

<a id="sym-613739"></a>

## UAbilitySystemComponent::PreNetReceive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1959 · function

```
void UAbilitySystemComponent::PreNetReceive()
```

AST · строки 1959–1970

```
1965 Если (!bCachedIsNetSimulated)
1967   Вызывает CacheIsNetSimulated()
1969 Вызывает ActiveGameplayEffects.IncrementLock()
```

<a id="sym-613740"></a>

## UAbilitySystemComponent::PostNetReceive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1972 · function

```
void UAbilitySystemComponent::PostNetReceive()
```

Передаёт управление ActiveGameplayEffects.DecrementLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1972–1975

```
1974 Вызывает ActiveGameplayEffects.DecrementLock()
```

<a id="sym-613741"></a>

## UAbilitySystemComponent::HasAuthorityOrPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1977 · function

```
bool UAbilitySystemComponent::HasAuthorityOrPredictionKey(const FGameplayAbilityActivationInfo * ActivationInfo) const
```

AST · строки 1977–1980

```
1979 Возвращает ((ActivationInfo->ActivationMode == EGameplayAbilityActivationMode::Authority) || CanPredict())
```

<a id="sym-613742"></a>

## UAbilitySystemComponent::SetReplicationMode

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1982 · function

```
void UAbilitySystemComponent::SetReplicationMode(EGameplayEffectReplicationMode NewReplicationMode)
```

AST · строки 1982–1990

```
1984 Записывает в ReplicationMode значение NewReplicationMode
1988 Вызывает UpdateActiveGameplayEffectsReplicationCondition()
1989 Вызывает UpdateMinimalReplicationGameplayCuesCondition()
```

<a id="sym-613743"></a>

## UAbilitySystemComponent::GetReplicationInterface

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 1992 · function

```
IAbilitySystemReplicationProxyInterface * UAbilitySystemComponent::GetReplicationInterface()
```

AST · строки 1992–2001

```
1994 Если (ReplicationProxyEnabled)
1997   Возвращает Cast<IAbilitySystemReplicationProxyInterface>(GetAvatarActor_Direct())
2000 Возвращает Cast<IAbilitySystemReplicationProxyInterface>(this)
```

<a id="sym-613744"></a>

## UAbilitySystemComponent::OnPredictiveGameplayCueCatchup

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2003 · function

```
void UAbilitySystemComponent::OnPredictiveGameplayCueCatchup(FGameplayTag Tag)
```

AST · строки 2003–2013

```
2006 Вызывает RemoveLooseGameplayTag(Tag)
2008 Если (HasMatchingGameplayTag(Tag) == 0)
2011   Вызывает InvokeGameplayCueEvent(Tag, EGameplayCueEvent::Removed)
```

<a id="sym-613745"></a>

## UAbilitySystemComponent::PrintAllGameplayEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2015 · function

```
void UAbilitySystemComponent::PrintAllGameplayEffects() const
```

AST · строки 2015–2019

```
2017 Вызывает ABILITY_LOG(Log, TEXT("Owner: %s. Avatar: %s"), *GetOwner()->GetName(), *AbilityActorInfo->AvatarActor->GetName())
2018 Вызывает ActiveGameplayEffects.PrintAllGameplayEffects()
```

<a id="sym-613746"></a>

## GrabDebugSnapshot_GameplayAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2022 · function

```
FVisualLogStatusCategory GrabDebugSnapshot_GameplayAbilities(const UAbilitySystemComponent * ASC)
```

AST · строки 2022–2098

```
2024 Объявляет — FVisualLogStatusCategory AllAbilitiesStatus;
2025 Записывает в AllAbilitiesStatus.Category значение TEXT("Gameplay Abilities")
2027 Перебор — for (const FGameplayAbilitySpec& Spec : ASC->GetActivatableAbilities())
2029   Объявляет — FVisualLogStatusCategory AbilityStatus;
2030   Объявляет — const UGameplayAbility* AbilitySource = Spec.GetPrimaryInstance() ? Spec.GetPrimaryInstance() : Spec.Ability.Get();
2031   Записывает в AbilityStatus.Category значение FString::Printf(TEXT("%s[%s] %s"), Spec.IsActive() ? TEXT("**") : TEXT(""), *Spec.Handle.ToString(), *GetNameSafe(AbilitySource))
2033   Вызывает AbilityStatus.Add(TEXT("ActiveCount"), FString::Printf(TEXT("%d"), Spec.ActiveCount))
2034   Вызывает AbilityStatus.Add(TEXT("Level"), FString::Printf(TEXT("%d"), Spec.Level))
2036   Если (UObject* SourceObject = Spec.SourceObject.Get())
2038     Вызывает AbilityStatus.Add(TEXT("SourceObject"), *GetNameSafe(SourceObject))
2041   Объявляет — FActiveGameplayEffectHandle AGEHandle = ASC->FindActiveGameplayEffectHandle(Spec.Handle);
2042   Если (AGEHandle.IsValid())
2044     Если (const FActiveGameplayEffect* ActiveGE = ASC->GetActiveGameplayEffect(AGEHandle))
2046       Вызывает AbilityStatus.Add(TEXT("Granting Effect"), FString::Printf(TEXT("[%s] %s"), *AGEHandle.ToString(), *ActiveGE->Spec.ToSimpleString()))
2048     Иначе
2050       Вызывает AbilityStatus.Add(TEXT("Granting Effect"), FString::Printf(TEXT("[%s] NOT FOUND"), *AGEHandle.ToString()))
2054   Если (FGameplayEventData* GameplayEventData = Spec.GameplayEventData.Get())
2056     Объявляет — FVisualLogStatusCategory EventDataStatus;
2057     Записывает в EventDataStatus.Category значение TEXT("GameplayEventData")
2059     Вызывает EventDataStatus.Add(TEXT("EventTag"), GameplayEventData->EventTag.ToString())
2061     Операция — #define EventDataStatus_AddOptional(x) if (GameplayEventData-> x) { EventDataStatus.Add(TEXT("##x"), *GetNameSafe(GameplayEventData-> x)); }
2062     Вызывает EventDataStatus_AddOptional(Instigator)
2063     Вызывает EventDataStatus_AddOptional(Target)
2064     Вызывает EventDataStatus_AddOptional(OptionalObject)
2065     Вызывает EventDataStatus_AddOptional(OptionalObject2)
2066     Операция — #undef EventDataStatus_AddOptional
2068     Вызывает EventDataStatus.Add(TEXT("Context"), GameplayEventData->ContextHandle.ToString())
2070     Если (GameplayEventData->InstigatorTags.Num())
2072       Вызывает EventDataStatus.Add(TEXT("InstigatorTags"), GameplayEventData->InstigatorTags.ToStringSimple())
2075     Если (GameplayEventData->TargetTags.Num())
2077       Вызывает EventDataStatus.Add(TEXT("TargetTags"), GameplayEventData->TargetTags.ToStringSimple())
2080     Если (GameplayEventData->EventMagnitude != 0.0f)
2082       Вызывает EventDataStatus.Add(TEXT("EventMagnitude"), FString::Printf(TEXT("%.3f"), GameplayEventData->EventMagnitude))
2085     Цикл — for (int32 Index = 0; Index < GameplayEventData->TargetData.Num(); ++Index)
2087       Объявляет — FGameplayAbilityTargetData* TargetData = GameplayEventData->TargetData.Get(Index);
2088       Вызывает EventDataStatus.Add(FString::Printf(TEXT("TargetData[%d]"), Index), TargetData ? *TargetData->ToString() : TEXT("null"))
2091     Вызывает AbilityStatus.AddChild(EventDataStatus)
2094   Вызывает AllAbilitiesStatus.AddChild(AbilityStatus)
2097 Возвращает AllAbilitiesStatus
```

<a id="sym-613747"></a>

## UAbilitySystemComponent::GrabDebugSnapshot

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2100 · function

```
void UAbilitySystemComponent::GrabDebugSnapshot(FVisualLogEntry * Snapshot) const
```

AST · строки 2100–2111

```
2102 Вызывает Super::GrabDebugSnapshot(Snapshot)
2104 Если (ActivatableAbilities.Items.Num() > 0)
2106   Объявляет — FVisualLogStatusCategory AbilitiesStatus = GrabDebugSnapshot_GameplayAbilities(this);
2107   Вызывает Snapshot->Status.Add(AbilitiesStatus)
2110 Вызывает ActiveGameplayEffects.DescribeSelfToVisLog(Snapshot)
```

<a id="sym-613748"></a>

## UAbilitySystemComponent::IsOwnerActorAuthoritative

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2115 · function

```
bool UAbilitySystemComponent::IsOwnerActorAuthoritative() const
```

Возвращает результат применения оператора ! к bCachedIsNetSimulated.

AST · строки 2115–2118

```
2117 Возвращает !bCachedIsNetSimulated
```

<a id="sym-613749"></a>

## UAbilitySystemComponent::ShouldRecordMontageReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2120 · function

```
bool UAbilitySystemComponent::ShouldRecordMontageReplication() const
```

AST · строки 2120–2130

```
2123 Если (IsOwnerActorAuthoritative())
2125   Возвращает true
2128 Объявляет — const UWorld* World = GetWorld();
2129 Возвращает World && World->IsRecordingReplay()
```

<a id="sym-613750"></a>

## UAbilitySystemComponent::OnAttributeAggregatorDirty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2132 · function

```
void UAbilitySystemComponent::OnAttributeAggregatorDirty(FAggregator * Aggregator,FGameplayAttribute Attribute,bool bFromRecursiveCall)
```

Передаёт управление ActiveGameplayEffects.OnAttributeAggregatorDirty с аргументами Aggregator, Attribute, bFromRecursiveCall. Сам вызов записан как отдельная инструкция.

AST · строки 2132–2135

```
2134 Вызывает ActiveGameplayEffects.OnAttributeAggregatorDirty(Aggregator, Attribute, bFromRecursiveCall)
```

<a id="sym-613751"></a>

## UAbilitySystemComponent::OnMagnitudeDependencyChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2137 · function

```
void UAbilitySystemComponent::OnMagnitudeDependencyChange(FActiveGameplayEffectHandle Handle,const FAggregator * ChangedAggregator)
```

Передаёт управление ActiveGameplayEffects.OnMagnitudeDependencyChange с аргументами Handle, ChangedAggregator. Сам вызов записан как отдельная инструкция.

AST · строки 2137–2140

```
2139 Вызывает ActiveGameplayEffects.OnMagnitudeDependencyChange(Handle, ChangedAggregator)
```

<a id="sym-613752"></a>

## UAbilitySystemComponent::OnGameplayEffectDurationChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2142 · function

```
void UAbilitySystemComponent::OnGameplayEffectDurationChange(struct FActiveGameplayEffect & ActiveEffect)
```

AST · строки 2142–2145

```
2143 Пустое тело функции.
```

<a id="sym-613753"></a>

## UAbilitySystemComponent::OnGameplayEffectAppliedToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2147 · function

```
void UAbilitySystemComponent::OnGameplayEffectAppliedToTarget(UAbilitySystemComponent * Target,const FGameplayEffectSpec & SpecApplied,FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 2147–2153

```
2149 Ветка препроцессора — #if WITH_SERVER_CODE
2150   Вызывает SCOPE_CYCLE_COUNTER(STAT_AbilitySystemComp_OnGameplayEffectAppliedToTarget)
2152 Вызывает OnGameplayEffectAppliedDelegateToTarget.Broadcast(Target, SpecApplied, ActiveHandle)
```

<a id="sym-613754"></a>

## UAbilitySystemComponent::OnGameplayEffectAppliedToSelf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2155 · function

```
void UAbilitySystemComponent::OnGameplayEffectAppliedToSelf(UAbilitySystemComponent * Source,const FGameplayEffectSpec & SpecApplied,FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 2155–2161

```
2157 Ветка препроцессора — #if WITH_SERVER_CODE
2158   Вызывает SCOPE_CYCLE_COUNTER(STAT_AbilitySystemComp_OnGameplayEffectAppliedToSelf)
2160 Вызывает OnGameplayEffectAppliedDelegateToSelf.Broadcast(Source, SpecApplied, ActiveHandle)
```

<a id="sym-613755"></a>

## UAbilitySystemComponent::OnPeriodicGameplayEffectExecuteOnTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2163 · function

```
void UAbilitySystemComponent::OnPeriodicGameplayEffectExecuteOnTarget(UAbilitySystemComponent * Target,const FGameplayEffectSpec & SpecExecuted,FActiveGameplayEffectHandle ActiveHandle)
```

Передаёт управление OnPeriodicGameplayEffectExecuteDelegateOnTarget.Broadcast с аргументами Target, SpecExecuted, ActiveHandle. Сам вызов записан как отдельная инструкция.

AST · строки 2163–2166

```
2165 Вызывает OnPeriodicGameplayEffectExecuteDelegateOnTarget.Broadcast(Target, SpecExecuted, ActiveHandle)
```

<a id="sym-613756"></a>

## UAbilitySystemComponent::OnPeriodicGameplayEffectExecuteOnSelf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2168 · function

```
void UAbilitySystemComponent::OnPeriodicGameplayEffectExecuteOnSelf(UAbilitySystemComponent * Source,const FGameplayEffectSpec & SpecExecuted,FActiveGameplayEffectHandle ActiveHandle)
```

Передаёт управление OnPeriodicGameplayEffectExecuteDelegateOnSelf.Broadcast с аргументами Source, SpecExecuted, ActiveHandle. Сам вызов записан как отдельная инструкция.

AST · строки 2168–2171

```
2170 Вызывает OnPeriodicGameplayEffectExecuteDelegateOnSelf.Broadcast(Source, SpecExecuted, ActiveHandle)
```

<a id="sym-613757"></a>

## UAbilitySystemComponent::GetAbilityActiveTasks

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2173 · function

```
TArray<TObjectPtr<UGameplayTask>> & UAbilitySystemComponent::GetAbilityActiveTasks(UGameplayAbility * Ability)
```

Границы Ctags · строки 2173–2176

```
2175 Возвращает Ability->ActiveTasks
```

<a id="sym-613758"></a>

## UAbilitySystemComponent::GetGameplayTaskAvatar

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2178 · function

```
AActor * UAbilitySystemComponent::GetGameplayTaskAvatar(const UGameplayTask * Task) const
```

AST · строки 2178–2182

```
2180 Вызывает check(AbilityActorInfo.IsValid())
2181 Возвращает AbilityActorInfo->AvatarActor.Get()
```

<a id="sym-613759"></a>

## UAbilitySystemComponent::GetAvatarActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2184 · function

```
AActor * UAbilitySystemComponent::GetAvatarActor() const
```

AST · строки 2184–2188

```
2186 Вызывает check(AbilityActorInfo.IsValid())
2187 Возвращает AbilityActorInfo->AvatarActor.Get()
```

<a id="sym-613760"></a>

## UAbilitySystemComponent::HandleDeferredGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2190 · function

```
void UAbilitySystemComponent::HandleDeferredGameplayCues(const FActiveGameplayEffectsContainer * GameplayEffectsContainer)
```

AST · строки 2190–2209

```
2192 Перебор — for (const FActiveGameplayEffect& Effect : GameplayEffectsContainer)
2194   Если (Effect.bIsInhibited == false)
2196     Если (Effect.bPendingRepOnActiveGC)
2198       Вызывает InvokeGameplayCueEvent(Effect.Spec, EGameplayCueEvent::OnActive)
2200     Если (Effect.bPendingRepWhileActiveGC)
2202       Вызывает InvokeGameplayCueEvent(Effect.Spec, EGameplayCueEvent::WhileActive)
2206   Записывает в Effect.bPendingRepOnActiveGC значение false
2207   Записывает в Effect.bPendingRepWhileActiveGC значение false
```

<a id="sym-613761"></a>

## UAbilitySystemComponent::DebugCyclicAggregatorBroadcasts

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2211 · function

```
void UAbilitySystemComponent::DebugCyclicAggregatorBroadcasts(FAggregator * Aggregator)
```

Передаёт управление ActiveGameplayEffects.DebugCyclicAggregatorBroadcasts с аргументами Aggregator. Сам вызов записан как отдельная инструкция.

AST · строки 2211–2214

```
2213 Вызывает ActiveGameplayEffects.DebugCyclicAggregatorBroadcasts(Aggregator)
```

<a id="sym-613762"></a>

## UAbilitySystemComponent::OnRep_ClientDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2216 · function

```
void UAbilitySystemComponent::OnRep_ClientDebugString()
```

AST · строки 2216–2226

```
2218 Объявляет — const TArray<FString>& LocalClientStrings = GetClientDebugStrings();
2220 Вызывает ABILITY_LOG(Display, TEXT(" "))
2221 Вызывает ABILITY_LOG(Display, TEXT("Received Client AbilitySystem Debug information: (%d lines)"), LocalClientStrings.Num())
2222 Перебор — for (const FString& Str : LocalClientStrings)
2224   Вызывает ABILITY_LOG(Display, TEXT("%s"), *Str)
```

<a id="sym-613763"></a>

## UAbilitySystemComponent::OnRep_ServerDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2227 · function

```
void UAbilitySystemComponent::OnRep_ServerDebugString()
```

AST · строки 2227–2237

```
2229 Объявляет — const TArray<FString>& LocalServerStrings = GetClientDebugStrings();
2231 Вызывает ABILITY_LOG(Display, TEXT(" "))
2232 Вызывает ABILITY_LOG(Display, TEXT("Server AbilitySystem Debug information: (%d lines)"), LocalServerStrings.Num())
2233 Перебор — for (const FString& Str : LocalServerStrings)
2235   Вызывает ABILITY_LOG(Display, TEXT("%s"), *Str)
```

<a id="sym-613764"></a>

## UAbilitySystemComponent::GetFilteredAttributeValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2239 · function

```
float UAbilitySystemComponent::GetFilteredAttributeValue(const FGameplayAttribute & Attribute,const FGameplayTagRequirements & SourceTags,const FGameplayTagContainer & TargetTags,const TArray<FActiveGameplayEffectHandle> & HandlesToIgnore)
```

AST · строки 2239–2285

```
2241 Объявляет — float AttributeValue = 0.f;
2243 Вызывает UE_CLOGF(!SourceTags.TagQuery.IsEmpty(), LogAbilitySystem, Error, "GetFilteredAttributeValue: SourceTags cannot contain a TagQuery (it is ignored)")
2244 Вызывает UE_CLOGF(!SourceTags.IgnoreTags.IsEmpty(), LogAbilitySystem, Error, "GetFilteredAttributeValue: SourceTags cannot contain IgnoreTags (they are not used)")
2246 Если (SourceTags.RequireTags.Num() == 0 && SourceTags.IgnoreTags.Num() == 0 && HandlesToIgnore.Num() == 0)
2249   Записывает в AttributeValue значение GetNumericAttribute(Attribute)
2251 Иначе
2254   Объявляет — FGameplayEffectAttributeCaptureDefinition CaptureDef(Attribute.GetUProperty(), EGameplayEffectAttributeCaptureSource::Source, false);
2255   Объявляет — FGameplayEffectAttributeCaptureSpec CaptureSpec(CaptureDef);
2257   Вызывает CaptureAttributeForGameplayEffect(CaptureSpec)
2260   Объявляет — static FGameplayTagContainer QuerySourceTags;
2261   Вызывает QuerySourceTags.Reset()
2263   Вызывает GetOwnedGameplayTags(QuerySourceTags)
2264   Вызывает QuerySourceTags.AppendTags(SourceTags.RequireTags)
2267   Объявляет — static FGameplayTagContainer QueryTargetTags;
2268   Вызывает QueryTargetTags.Reset()
2270   Вызывает QueryTargetTags.AppendTags(TargetTags)
2272   Объявляет — FAggregatorEvaluateParameters Params;
2273   Записывает в Params.SourceTags значение &QuerySourceTags
2274   Записывает в Params.TargetTags значение &QueryTargetTags
2275   Записывает в Params.IncludePredictiveMods значение true
2276   Записывает в Params.IgnoreHandles значение HandlesToIgnore
2278   Если (CaptureSpec.AttemptCalculateAttributeMagnitude(Params, AttributeValue) == false)
2280     Вызывает UE_LOGF(LogAbilitySystemComponent, Warning, "Failed to calculate Attribute %ls. On: %ls", *Attribute.GetName(), *GetFullName())
2284 Возвращает AttributeValue
```

<a id="sym-613765"></a>

## UAbilitySystemComponent::ServerPrintDebug_RequestWithStrings_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2287 · function

```
bool UAbilitySystemComponent::ServerPrintDebug_RequestWithStrings_Validate(const TArray<FString> & Strings)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2287–2290

```
2289 Возвращает true
```

<a id="sym-613766"></a>

## UAbilitySystemComponent::ServerPrintDebug_RequestWithStrings_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2292 · function

```
void UAbilitySystemComponent::ServerPrintDebug_RequestWithStrings_Implementation(const TArray<FString> & Strings)
```

AST · строки 2292–2303

```
2294 Вызывает ABILITY_LOG(Display, TEXT(" "))
2295 Вызывает ABILITY_LOG(Display, TEXT("Received Client AbilitySystem Debug information: "))
2296 Перебор — for (const FString& Str : Strings)
2298   Вызывает ABILITY_LOG(Display, TEXT("%s"), *Str)
2301 Вызывает SetClientDebugStrings(TArray<FString>(Strings))
2302 Вызывает ServerPrintDebug_Request_Implementation()
```

<a id="sym-613767"></a>

## UAbilitySystemComponent::ServerPrintDebug_Request_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2305 · function

```
bool UAbilitySystemComponent::ServerPrintDebug_Request_Validate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2305–2308

```
2307 Возвращает true
```

<a id="sym-613768"></a>

## UAbilitySystemComponent::ServerPrintDebug_Request_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2310 · function

```
void UAbilitySystemComponent::ServerPrintDebug_Request_Implementation()
```

AST · строки 2310–2326

```
2312 Вызывает OnServerPrintDebug_Request()
2314 Объявляет — FAbilitySystemComponentDebugInfo DebugInfo;
2315 Записывает в DebugInfo.bShowAbilities значение true
2316 Записывает в DebugInfo.bShowAttributes значение true
2317 Записывает в DebugInfo.bShowGameplayEffects значение true
2318 Записывает в DebugInfo.Accumulate значение true
2319 Записывает в DebugInfo.bPrintToLog значение true
2321 Вызывает Debug_Internal(DebugInfo)
2323 Вызывает SetServerDebugStrings(MoveTemp(DebugInfo.Strings))
2325 Вызывает ClientPrintDebug_Response(DebugInfo.Strings, DebugInfo.GameFlags)
```

<a id="sym-613769"></a>

## UAbilitySystemComponent::OnServerPrintDebug_Request

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2328 · function

```
void UAbilitySystemComponent::OnServerPrintDebug_Request()
```

AST · строки 2328–2331

```
2329 Пустое тело функции.
```

<a id="sym-613770"></a>

## UAbilitySystemComponent::ClientPrintDebug_Response_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2333 · function

```
void UAbilitySystemComponent::ClientPrintDebug_Response_Implementation(const TArray<FString> & Strings,int32 GameFlags)
```

Передаёт управление OnClientPrintDebug_Response с аргументами Strings, GameFlags. Сам вызов записан как отдельная инструкция.

AST · строки 2333–2336

```
2335 Вызывает OnClientPrintDebug_Response(Strings, GameFlags)
```

<a id="sym-613771"></a>

## UAbilitySystemComponent::OnClientPrintDebug_Response

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2337 · function

```
void UAbilitySystemComponent::OnClientPrintDebug_Response(const TArray<FString> & Strings,int32 GameFlags)
```

AST · строки 2337–2351

```
2339 Вызывает ABILITY_LOG(Display, TEXT(" "))
2340 Вызывает ABILITY_LOG(Display, TEXT("Server State: "))
2341 Перебор — for (const FString& Str : Strings)
2343   Вызывает ABILITY_LOG(Display, TEXT("%s"), *Str)
2348 Вызывает UAbilitySystemGlobals::Get().AbilitySystemDebugStrings.Append(Strings)
2349 Вызывает UAbilitySystemGlobals::Get().OnClientServerDebugAvailable.Broadcast()
2350 Вызывает UAbilitySystemGlobals::Get().AbilitySystemDebugStrings.Reset()
```

<a id="sym-613772"></a>

## UAbilitySystemComponent::CleanupName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2353 · function

```
FString UAbilitySystemComponent::CleanupName(FString Str)
```

AST · строки 2353–2358

```
2355 Вызывает Str.RemoveFromStart(TEXT("Default__"))
2356 Вызывает Str.RemoveFromEnd(TEXT("_c"))
2357 Возвращает Str
```

<a id="sym-613773"></a>

## UAbilitySystemComponent::AccumulateScreenPos

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2360 · function

```
void UAbilitySystemComponent::AccumulateScreenPos(FAbilitySystemComponentDebugInfo & Info)
```

AST · строки 2360–2372

```
2362 Объявляет — const float ColumnWidth = Info.Canvas ? Info.Canvas->ClipX * 0.4f : 0.f;
2364 Объявляет — float NewY = Info.YPos + Info.YL;
2365 Если (NewY > Info.MaxY)
2368   Записывает в NewY значение Info.NewColumnYPadding
2369   Обновляет Info.XPos операцией += с ColumnWidth
2371 Записывает в Info.YPos значение NewY
```

<a id="sym-613774"></a>

## UAbilitySystemComponent::DebugLine

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2374 · function

```
void UAbilitySystemComponent::DebugLine(FAbilitySystemComponentDebugInfo & Info,FString Str,float XOffset,float YOffset,int32 MinTextRowsToAdvance)
```

AST · строки 2374–2413

```
2376 Если (Info.Canvas)
2378   Объявляет — FFontRenderInfo RenderInfo = FFontRenderInfo();
2379   Записывает в RenderInfo.bEnableShadow значение true
2380   Если (const UFont* Font = GEngine->GetTinyFont())
2382     Объявляет — float ScaleY = 1.f;
2383     Записывает в Info.YL значение Info.Canvas->DrawText(Font, Str, Info.XPos + XOffset, Info.YPos, 1.f, ScaleY, RenderInfo)
2384     Если (Info.YL < MinTextRowsToAdvance * (Font->GetMaxCharHeight() * ScaleY))
2386       Записывает в Info.YL значение MinTextRowsToAdvance * (Font->GetMaxCharHeight() * ScaleY)
2388     Вызывает AccumulateScreenPos(Info)
2392 Если (Info.bPrintToLog)
2394   Объявляет — FString LogStr;
2395   Цикл — for (int32 i=0; i < (int32)XOffset; ++i)
2397     Обновляет LogStr операцией += с TEXT(" ")
2399   Обновляет LogStr операцией += с Str
2400   Вызывает ABILITY_LOG(Warning, TEXT("%s"), *LogStr)
2403 Если (Info.Accumulate)
2405   Объявляет — FString LogStr;
2406   Цикл — for (int32 i=0; i < (int32)XOffset; ++i)
2408     Обновляет LogStr операцией += с TEXT(" ")
2410   Обновляет LogStr операцией += с Str
2411   Вызывает Info.Strings.Add(Str)
```

<a id="sym-613775"></a>

## FASCDebugTargetInfo::FASCDebugTargetInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2417 · function

```
FASCDebugTargetInfo::FASCDebugTargetInfo()
```

AST · строки 2417–2423

```
2419 Записывает в DebugCategoryIndex значение 0
2420 Вызывает DebugCategories.Add(TEXT("Attributes"))
2421 Вызывает DebugCategories.Add(TEXT("GameplayEffects"))
2422 Вызывает DebugCategories.Add(TEXT("Ability"))
```

<a id="sym-613776"></a>

## GetDebugTargetInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2434 · function

```
FASCDebugTargetInfo * GetDebugTargetInfo(UWorld * World)
```

AST · строки 2434–2451

```
2436 Объявляет — FASCDebugTargetInfo* TargetInfo = nullptr;
2437 Перебор — for (FASCDebugTargetInfo& Info : AbilitySystemDebugInfoList )
2439   Если (Info.TargetWorld.Get() == World)
2441     Записывает в TargetInfo значение &Info
2442     Выходит из ближайшего цикла или switch — break;
2445 Если (TargetInfo == nullptr)
2447   Записывает в TargetInfo значение &AbilitySystemDebugInfoList[AbilitySystemDebugInfoList.AddDefaulted()]
2448   Записывает в TargetInfo->TargetWorld значение World
2450 Возвращает TargetInfo
```

<a id="sym-613777"></a>

## CycleDebugCategory

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2453 · function

```
void CycleDebugCategory(UWorld * InWorld)
```

AST · строки 2453–2457

```
2455 Объявляет — FASCDebugTargetInfo* TargetInfo = GetDebugTargetInfo(InWorld);
2456 Записывает в TargetInfo->DebugCategoryIndex значение (TargetInfo->DebugCategoryIndex+1) % TargetInfo->DebugCategories.Num()
```

<a id="sym-613778"></a>

## SetDebugCategory

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2459 · function

```
void SetDebugCategory(const TArray<FString> & Args,UWorld * InWorld)
```

AST с фрагментами · строки 2459–2481

```
2461 Если (Args.Num() < 1)
2463   Вызывает ABILITY_LOG(Error, TEXT("Missing category name parameter. Usage: AbilitySystem.Debug.SetCategory <CategoryName>"))
2467 Объявляет — FASCDebugTargetInfo* TargetInfo = GetDebugTargetInfo(InWorld);
2468 Вызывает check(TargetInfo)
2470 Цикл — for (int32 CategoryIndex = 0; CategoryIndex < TargetInfo->DebugCategories.Num(); ++CategoryIndex)
2472   Объявляет — const FString CategoryString = TargetInfo->DebugCategories[CategoryIndex].ToString();
2473   Если (CategoryString.Equals(Args[0], ESearchCase::IgnoreCase))
2475     Записывает в TargetInfo->DebugCategoryIndex значение CategoryIndex
2476     Завершает вызов без значения
2480 Вызывает ABILITY_LOG(Error, TEXT("Unable to match category name parameter [%s]. Usage: AbilitySystem.Debug.SetCategory <CategoryName>"), *Args[0])
```

<a id="sym-613779"></a>

## GetDebugTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2483 · function

```
UAbilitySystemComponent * GetDebugTarget(FASCDebugTargetInfo * Info)
```

AST · строки 2483–2510

```
2486 Если (UAbilitySystemComponent* ASC = Info->LastDebugTarget.Get())
2488   Возвращает ASC
2492 Цикл — for (TObjectIterator<UAbilitySystemComponent> It; It; ++It)
2494   Если (UAbilitySystemComponent* ASC = *It)
2497     Если (ASC->GetWorld() == Info->TargetWorld.Get() && MakeWeakObjectPtr(ASC).Get())
2499       Записывает в Info->LastDebugTarget значение ASC
2500       Если (ASC->AbilityActorInfo != nullptr && ASC->AbilityActorInfo->IsLocallyControlledPlayer())
2503         Выходит из ближайшего цикла или switch — break;
2509 Возвращает Info->LastDebugTarget.Get()
```

<a id="sym-613780"></a>

## UAbilitySystemComponent::OnShowDebugInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2524 · function

```
void UAbilitySystemComponent::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

AST · строки 2524–2552

```
2526 Если (DisplayInfo.IsDisplayOn(TEXT("AbilitySystem")))
2528   Объявляет — UWorld* World = HUD->GetWorld();
2529   Объявляет — FASCDebugTargetInfo* TargetInfo = GetDebugTargetInfo(World);
2531   Объявляет — UAbilitySystemComponent* ASC = nullptr;
2533   Если (UAbilitySystemGlobals::Get().ShouldUseDebugTargetFromHud())
2535     Записывает в ASC значение UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(HUD->GetCurrentDebugTargetActor())
2537   Иначе
2539     Записывает в ASC значение GetDebugTarget(TargetInfo)
2542   Если (ASC)
2544     Объявляет — TArray<FName> LocalDisplayNames;
2545     Вызывает LocalDisplayNames.Add( TargetInfo->DebugCategories[ TargetInfo->DebugCategoryIndex ] )
2547     Объявляет — FDebugDisplayInfo LocalDisplayInfo( LocalDisplayNames, TArray<FName>() );
2549     Вызывает ASC->DisplayDebug(Canvas, LocalDisplayInfo, YL, YPos)
```

<a id="sym-613781"></a>

## UAbilitySystemComponent::DisplayDebug

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2554 · function

```
void UAbilitySystemComponent::DisplayDebug(class UCanvas * Canvas,const class FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

AST · строки 2554–2590

```
2556 Объявляет — FAbilitySystemComponentDebugInfo DebugInfo;
2558 Если (DebugDisplay.IsDisplayOn(FName(TEXT("Attributes"))))
2560   Записывает в DebugInfo.bShowAbilities значение false
2561   Записывает в DebugInfo.bShowAttributes значение true
2562   Записывает в DebugInfo.bShowGameplayEffects значение false
2564 Если (DebugDisplay.IsDisplayOn(FName(TEXT("Ability"))))
2566   Записывает в DebugInfo.bShowAbilities значение true
2567   Записывает в DebugInfo.bShowAttributes значение false
2568   Записывает в DebugInfo.bShowGameplayEffects значение false
2570 Иначе
2570   Если (DebugDisplay.IsDisplayOn(FName(TEXT("GameplayEffects"))))
2572     Записывает в DebugInfo.bShowAbilities значение false
2573     Записывает в DebugInfo.bShowAttributes значение false
2574     Записывает в DebugInfo.bShowGameplayEffects значение true
2577 Записывает в DebugInfo.bPrintToLog значение false
2578 Записывает в DebugInfo.Canvas значение Canvas
2579 Записывает в DebugInfo.XPos значение 0.f
2580 Записывает в DebugInfo.YPos значение YPos
2581 Записывает в DebugInfo.OriginalX значение 0.f
2582 Записывает в DebugInfo.OriginalY значение YPos
2583 Записывает в DebugInfo.MaxY значение Canvas->ClipY - 150.f
2584 Записывает в DebugInfo.NewColumnYPadding значение 30.f
2586 Вызывает Debug_Internal(DebugInfo)
2588 Записывает в YPos значение DebugInfo.YPos
2589 Записывает в YL значение DebugInfo.YL
```

<a id="sym-613782"></a>

## UAbilitySystemComponent::ShouldSendClientDebugStringsToServer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2592 · function

```
bool UAbilitySystemComponent::ShouldSendClientDebugStringsToServer() const
```

AST · строки 2592–2605

```
2595 Объявляет — const double MinTimeBetweenClientDebugSends = 1.f;
2596 Объявляет — static double LastSendTime = 0.f;
2598 Объявляет — double CurrentTime = FPlatformTime::Seconds();
2599 Объявляет — bool ShouldSend = (CurrentTime - LastSendTime) > MinTimeBetweenClientDebugSends;
2600 Если (ShouldSend)
2602   Записывает в LastSendTime значение CurrentTime
2604 Возвращает ShouldSend
```

<a id="sym-613783"></a>

## UAbilitySystemComponent::PrintDebug

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2607 · function

```
void UAbilitySystemComponent::PrintDebug()
```

AST · строки 2607–2643

```
2609 Объявляет — FAbilitySystemComponentDebugInfo DebugInfo;
2610 Записывает в DebugInfo.bShowAbilities значение true
2611 Записывает в DebugInfo.bShowAttributes значение true
2612 Записывает в DebugInfo.bShowGameplayEffects значение true
2613 Записывает в DebugInfo.bPrintToLog значение true
2614 Записывает в DebugInfo.Accumulate значение true
2616 Вызывает Debug_Internal(DebugInfo)
2619 Если (UAbilitySystemGlobals::Get().AbilitySystemDebugStrings.Num() > 0)
2621   Вызывает ABILITY_LOG(Warning, TEXT("UAbilitySystemComponent::PrintDebug called while AbilitySystemDebugStrings was not empty. Still waiting for server response from a previous call?"))
2624 Записывает в UAbilitySystemGlobals::Get().AbilitySystemDebugStrings значение DebugInfo.Strings
2626 Если (IsOwnerActorAuthoritative() == false)
2629   Если (ShouldSendClientDebugStringsToServer())
2631     Вызывает ServerPrintDebug_RequestWithStrings(DebugInfo.Strings)
2633   Иначе
2635     Вызывает ServerPrintDebug_Request()
2638 Иначе
2640   Вызывает UAbilitySystemGlobals::Get().OnClientServerDebugAvailable.Broadcast()
2641   Вызывает UAbilitySystemGlobals::Get().AbilitySystemDebugStrings.Reset()
```

<a id="sym-613784"></a>

## UAbilitySystemComponent::Debug_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 2645 · function

```
void UAbilitySystemComponent::Debug_Internal(FAbilitySystemComponentDebugInfo & Info)
```

AST с фрагментами · строки 2645–3117

```
2650 Объявляет — FString DebugTitle("");
2652 Если (Info.bShowAbilities)
2654   Обновляет DebugTitle операцией += с TEXT("ABILITIES ")
2656 Если (Info.bShowAttributes)
2658   Обновляет DebugTitle операцией += с TEXT("ATTRIBUTES ")
2660 Если (Info.bShowGameplayEffects)
2662   Обновляет DebugTitle операцией += с TEXT("GAMEPLAYEFFECTS ")
2664 Объявляет — AActor* LocalAvatarActor = GetAvatarActor_Direct();
2665 Объявляет — AActor* LocalOwnerActor = GetOwnerActor();
2668 Если (LocalAvatarActor)
2670   Объявляет — const ENetRole AvatarRole = LocalAvatarActor->GetLocalRole();
2671   Обновляет DebugTitle операцией += с FString::Printf(TEXT("for avatar %s "), *LocalAvatarActor->GetName())
2672   Если (AvatarRole == ROLE_AutonomousProxy)
2674     Обновляет DebugTitle операцией += с TEXT("(local player) ")
2676   Иначе
2676     Если (AvatarRole == ROLE_SimulatedProxy)
2678       Обновляет DebugTitle операцией += с TEXT("(simulated) ")
2680     Иначе
2680       Если (AvatarRole == ROLE_Authority)
2682         Обновляет DebugTitle операцией += с TEXT("(authority) ")
2686 Если (LocalOwnerActor && LocalOwnerActor != LocalAvatarActor)
2688   Объявляет — const ENetRole OwnerRole = LocalOwnerActor->GetLocalRole();
2689   Обновляет DebugTitle операцией += с FString::Printf(TEXT("for owner %s "), *LocalOwnerActor->GetName())
2690   Если (OwnerRole == ROLE_AutonomousProxy)
2692     Обновляет DebugTitle операцией += с TEXT("(autonomous) ")
2694   Иначе
2694     Если (OwnerRole == ROLE_SimulatedProxy)
2696       Обновляет DebugTitle операцией += с TEXT("(simulated) ")
2698     Иначе
2698       Если (OwnerRole == ROLE_Authority)
2700         Обновляет DebugTitle операцией += с TEXT("(authority) ")
2704 Если (Info.Canvas)
2706   Вызывает Info.Canvas->SetDrawColor(FColor::White)
2707   Объявляет — FFontRenderInfo RenderInfo = FFontRenderInfo();
2708   Записывает в RenderInfo.bEnableShadow значение true
2709   Вызывает Info.Canvas->DrawText(GEngine->GetLargeFont(), DebugTitle, Info.XPos + 4.f, 10.f, 1.5f, 1.5f, RenderInfo)
2711 Иначе
2713   Вызывает DebugLine(Info, DebugTitle, 0.f, 0.f)
2717 Вызывает DebugLine(Info, TEXT("Tip: Use the GameplayDebugger for enhanced functionality"), 4.0f, 0.0f)
2719 Объявляет — FGameplayTagContainer OwnerTags;
2720 Вызывает GetOwnedGameplayTags(OwnerTags)
2722 Если (Info.Canvas)
2724   Вызывает Info.Canvas->SetDrawColor(FColor::White)
2727 Объявляет — FString TagsStrings;
2728 Объявляет — int32 TagCount = 1;
2729 Объявляет — const int32 NumTags = OwnerTags.Num();
2730 Перебор — for (FGameplayTag Tag : OwnerTags)
2732   Вызывает TagsStrings.Append(FString::Printf(TEXT("%s (%d)"), *Tag.ToString(), GetTagCount(Tag)))
2734   Если (TagCount++ < NumTags)
2736     Обновляет TagsStrings операцией += с TEXT(", ")
2739 Вызывает DebugLine(Info, FString::Printf(TEXT("Owned Tags: %s"), *TagsStrings), 4.f, 0.f, 4)
2741 Если (BlockedAbilityTags.GetExplicitGameplayTags().Num() > 0)
2743   Объявляет — FString BlockedTagsStrings;
2744   Объявляет — int32 BlockedTagCount = 1;
2745   Перебор — for (FGameplayTag Tag : BlockedAbilityTags.GetExplicitGameplayTags())
2747     Вызывает BlockedTagsStrings.Append(FString::Printf(TEXT("%s (%d)"), *Tag.ToString(), BlockedAbilityTags.GetTagCount(Tag)))
2749     Если (BlockedTagCount++ < NumTags)
2751       Обновляет BlockedTagsStrings операцией += с TEXT(", ")
2754   Вызывает DebugLine(Info, FString::Printf(TEXT("BlockedAbilityTags: %s"), *BlockedTagsStrings), 4.f, 0.f)
2756 Иначе
2758   Вызывает DebugLine(Info, FString::Printf(TEXT("BlockedAbilityTags: ")), 4.f, 0.f)
2761 Объявляет — TSet<FGameplayAttribute> DrawAttributes;
2763 Объявляет — float MaxCharHeight = 10;
2764 Если (GetOwner()->GetNetMode() != NM_DedicatedServer)
2766   Записывает в MaxCharHeight значение GEngine->GetTinyFont()->GetMaxCharHeight()
2771 Если (Info.bShowAttributes)
2774   Цикл — for (auto It = ActiveGameplayEffects.AttributeAggregatorMap.CreateConstIterator(); It; ++It)
2776     Объявляет — FGameplayAttribute Attribute = It.Key();
2777     Объявляет — const FAggregatorRef& AggregatorRef = It.Value();
2778     Если (AggregatorRef.Get())
2780       Объявляет — FAggregator& Aggregator = *AggregatorRef.Get();
2782       Объявляет — FAggregatorEvaluateParameters EmptyParams;
2784       Объявляет — TMap<EGameplayModEvaluationChannel, const TArray<FAggregatorMod>*> ModMap;
2785       Вызывает Aggregator.EvaluateQualificationForAllMods(EmptyParams)
2786       Вызывает Aggregator.GetAllAggregatorMods(ModMap)
2788       Если (ModMap.Num() == 0)
2790         Переходит к следующей итерации — continue;
2793       Объявляет — float FinalValue = GetNumericAttribute(Attribute);
2794       Объявляет — float BaseValue = Aggregator.GetBaseValue();
2796       Объявляет — FString AttributeString = FString::Printf(TEXT("%s %.2f "), *Attribute.GetName(), GetNumericAttribute(Attribute));
2797       Если (FMath::Abs<float>(BaseValue - FinalValue) > SMALL_NUMBER)
2799         Обновляет AttributeString операцией += с FString::Printf(TEXT(" (Base: %.2f)"), BaseValue)
2802       Если (Info.Canvas)
2804         Вызывает Info.Canvas->SetDrawColor(FColor::White)
2807       Вызывает DebugLine(Info, AttributeString, 4.f, 0.f)
2809       Вызывает DrawAttributes.Add(Attribute)
2811       Перебор — for (const auto& CurMapElement : ModMap)
2813         Объявляет — const EGameplayModEvaluationChannel Channel = CurMapElement.Key;
2814         Объявляет — const TArray<FAggregatorMod>* ModArrays = CurMapElement.Value;
2816         Объявляет — const FString ChannelNameString = UAbilitySystemGlobals::Get().GetGameplayModEvaluationChannelAlias(Channel).ToString();
2817         Цикл — for (int32 ModOpIdx = 0; ModOpIdx < EGameplayModOp::Max; ++ModOpIdx)
2819           Объявляет — const TArray<FAggregatorMod>& CurModArray = ModArrays[ModOpIdx];
2820           Перебор — for (const FAggregatorMod& Mod : CurModArray)
2822             Объявляет — bool IsActivelyModifyingAttribute = Mod.Qualifies();
2823             Если (Info.Canvas)
2825               Вызывает Info.Canvas->SetDrawColor(IsActivelyModifyingAttribute ? FColor::Yellow : FColor(128, 128, 128))
2828             Объявляет — FActiveGameplayEffect* ActiveGE = ActiveGameplayEffects.GetActiveGameplayEffect(Mod.ActiveHandle);
2829             Объявляет — FString SrcName = ActiveGE ? ActiveGE->Spec.Def->GetName() : FString(TEXT(""));
2831             Если (IsActivelyModifyingAttribute == false)
2833               Если (Mod.SourceTagReqs)
2835                 Обновляет SrcName операцией += с FString::Printf(TEXT(" SourceTags: [%s] "), *Mod.SourceTagReqs->ToString())
2837               Если (Mod.TargetTagReqs)
2839                 Обновляет SrcName операцией += с FString::Printf(TEXT("TargetTags: [%s]"), *Mod.TargetTagReqs->ToString())
2843             Вызывает DebugLine(Info, FString::Printf(TEXT("   %s %s\t %.2f - %s"), *ChannelNameString, *EGameplayModOpToString(ModOpIdx), Mod.EvaluatedMagnitude, *SrcName), 7.f, 0.f)
2844             Записывает в Info.NewColumnYPadding значение FMath::Max<float>(Info.NewColumnYPadding, Info.YPos + Info.YL)
2849       Вызывает AccumulateScreenPos(Info)
2856 Если (Info.bShowGameplayEffects)
2858   Перебор — for (FActiveGameplayEffect& ActiveGE : &ActiveGameplayEffects)
2860     Если (Info.Canvas)
2862       Вызывает Info.Canvas->SetDrawColor(FColor::White)
2865     Объявляет — FString DurationStr = TEXT("Infinite Duration ");
2866     Если (ActiveGE.GetDuration() > 0.f)
2868       Записывает в DurationStr значение FString::Printf(TEXT("Duration: %.2f. Remaining: %.2f (Start: %.2f / %.2f / %.2f) %s "), ActiveGE.GetDuration(), ActiveGE.GetTimeRemaining(GetWorld()->GetTimeSeconds()), ActiveGE.StartServerWorldTime, ActiveGE.CachedStartServerWorldTime, ActiveGE.StartWorldTime, ActiveGE.DurationHandle.IsValid() ? TEXT("Valid Handle") : TEXT("INVALID Handle") )
2869       Если (ActiveGE.DurationHandle.IsValid())
2871         Обновляет DurationStr операцией += с FString::Printf(TEXT("(Local Duration: %.2f)"), GetWorld()->GetTimerManager().GetTimerRemaining(ActiveGE.DurationHandle))
2874     Если (ActiveGE.GetPeriod() > 0.f)
2876       Обновляет DurationStr операцией += с FString::Printf(TEXT("Period: %.2f"), ActiveGE.GetPeriod())
2879     Объявляет — FString StackString;
2880     Если (ActiveGE.Spec.GetStackCount() > 1)
2883       Если (ActiveGE.Spec.Def->GetStackingType() == EGameplayEffectStackingType::AggregateBySource)
2885         Записывает в StackString значение FString::Printf(TEXT("(Stacks: %d. From: %s) "), ActiveGE.Spec.GetStackCount(), ActiveGE.Spec.GetContext().GetInstigatorAbilitySystemComponent() ? *GetNameSafe(ActiveGE.Spec.GetContext().GetInstigatorAbilitySystemComponent()->GetAvatarActor_Direct()) : TEXT("Invalid"))
2887       Иначе
2889         Записывает в StackString значение FString::Printf(TEXT("(Stacks: %d) "), ActiveGE.Spec.GetStackCount())
2893     Объявляет — FString LevelString;
2894     Если (ActiveGE.Spec.GetLevel() > 1.f)
2896       Записывает в LevelString значение FString::Printf(TEXT("Level: %.2f"), ActiveGE.Spec.GetLevel())
2899     Объявляет — FString PredictionString;
2900     Если (ActiveGE.PredictionKey.IsValidKey())
2902       Если (ActiveGE.PredictionKey.WasLocallyGenerated() )
2904         Записывает в PredictionString значение FString::Printf(TEXT("(Predicted and Waiting)"))
2906       Иначе
2908         Записывает в PredictionString значение FString::Printf(TEXT("(Predicted and Caught Up)"))
2912     Если (Info.Canvas)
2914       Вызывает Info.Canvas->SetDrawColor(ActiveGE.bIsInhibited ? FColor(128, 128, 128) : FColor::White)
2917     Вызывает DebugLine(Info, FString::Printf(TEXT("%s %s %s %s %s"), *CleanupName(GetNameSafe(ActiveGE.Spec.Def)), *DurationStr, *StackString, *LevelString, *PredictionString), 4.f, 0.f)
2919     Объявляет — FGameplayTagContainer GrantedTags;
2920     Вызывает ActiveGE.Spec.GetAllGrantedTags(GrantedTags)
2921     Если (GrantedTags.Num() > 0)
2923       Вызывает DebugLine(Info, FString::Printf(TEXT("Granted Tags: %s"), *GrantedTags.ToStringSimple()), 7.f, 0.f)
2926     Цикл — for (int32 ModIdx = 0; ModIdx < ActiveGE.Spec.Modifiers.Num(); ++ModIdx)
2928       Если (ActiveGE.Spec.Def == nullptr)
2930         Вызывает DebugLine(Info, FString::Printf(TEXT("null def! (Backwards compat?)")), 7.f, 0.f)
2931         Переходит к следующей итерации — continue;
2934       Объявляет — const FModifierSpec& ModSpec = ActiveGE.Spec.Modifiers[ModIdx];
2935       Объявляет — const FGameplayModifierInfo& ModInfo = ActiveGE.Spec.Def->Modifiers[ModIdx];
2937       Вызывает DebugLine(Info, FString::Printf(TEXT("Mod: %s. %s. %.2f"), *ModInfo.Attribute.GetName(), *EGameplayModOpToString(ModInfo.ModifierOp), ModSpec.GetEvaluatedMagnitude()), 7.f, 0.f)
2939       Если (Info.Canvas)
2941         Вызывает Info.Canvas->SetDrawColor(ActiveGE.bIsInhibited ? FColor(128, 128, 128) : FColor::White)
2945     Вызывает AccumulateScreenPos(Info)
2951 Если (Info.bShowAttributes)
2953   Если (Info.Canvas)
2955     Вызывает Info.Canvas->SetDrawColor(FColor::White)
2957   Перебор — for (UAttributeSet* Set : GetSpawnedAttributes())
2959     Если (!Set)
2961       Переходит к следующей итерации — continue;
2964     Объявляет — TArray<FGameplayAttribute> Attributes;
2965     Вызывает UAttributeSet::GetAttributesFromSetClass(Set->GetClass(), Attributes)
2966     Перебор — for (const FGameplayAttribute& Attribute : Attributes)
2968       Если (DrawAttributes.Contains(Attribute))
2969         Переходит к следующей итерации — continue;
2971       Если (Attribute.IsValid())
2973         Объявляет — const float Value = GetNumericAttribute(Attribute);
2974         Вызывает DebugLine(Info, FString::Printf(TEXT("%s %.2f"), *Attribute.GetName(), Value), 4.f, 0.f)
2978   Вызывает AccumulateScreenPos(Info)
2983 Объявляет — bool bShowAbilityTaskDebugMessages = true;
2985 Если (Info.bShowAbilities)
2987   Перебор — for (const FGameplayAbilitySpec& AbilitySpec : GetActivatableAbilities())
2989     Если (AbilitySpec.Ability == nullptr)
2990       Переходит к следующей итерации — continue;
2992     Объявляет — FString StatusText;
2993     Объявляет — FColor AbilityTextColor = FColor(128, 128, 128);
2994     Объявляет — FGameplayTagContainer FailureTags;
2995     Объявляет — const TArray<uint8>& LocalBlockedAbilityBindings = GetBlockedAbilityBindings();
2998     Объявляет — UGameplayAbility* AbilitySource = AbilitySpec.GetPrimaryInstance();
2999     Если (!AbilitySource)
3001       Записывает в AbilitySource значение AbilitySpec.Ability.Get()
3004     Если (AbilitySpec.IsActive())
3006       Записывает в StatusText значение FString::Printf(TEXT(" (Active %d)"), AbilitySpec.ActiveCount)
3007       Записывает в AbilityTextColor значение FColor::Yellow
3009     Иначе
3009       Если (LocalBlockedAbilityBindings.IsValidIndex(AbilitySpec.InputID) && LocalBlockedAbilityBindings[AbilitySpec.InputID])
3011         Записывает в StatusText значение TEXT(" (InputBlocked)")
3012         Записывает в AbilityTextColor значение FColor::Red
3014       Иначе
3014         Если (AbilitySource->GetAssetTags().HasAny(BlockedAbilityTags.GetExplicitGameplayTags()))
3016           Записывает в StatusText значение TEXT(" (TagBlocked)")
3017           Записывает в AbilityTextColor значение FColor::Red
3019         Иначе
3019           Если (AbilitySource->CanActivateAbility(AbilitySpec.Handle, AbilityActorInfo.Get(), nullptr, nullptr, &FailureTags) == false)
3021             Записывает в StatusText значение FString::Printf(TEXT(" (CantActivate %s)"), *FailureTags.ToString())
3022             Записывает в AbilityTextColor значение FColor::Red
3024             Объявляет — float Cooldown = AbilitySpec.Ability->GetCooldownTimeRemaining(AbilityActorInfo.Get());
3025             Если (Cooldown > 0.f)
3027               Обновляет StatusText операцией += с FString::Printf(TEXT("   Cooldown: %.2f\n"), Cooldown)
3031     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FString InputPressedStr = AbilitySpec.InputPressed ? TEXT("(InputPressed)") : TEXT("");
3033     Объявляет — FString ActivationModeStr = AbilitySpec.IsActive() ? UEnum::GetValueAsString(TEXT("GameplayAbilities.EGameplayAbilityActivationMode"), AbilitySpec.ActivationInfo.ActivationMode) : TEXT("");
3034     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Info.Canvas)
3038     Вызывает Info.Canvas->SetDrawColor(AbilityTextColor)
3041     Вызывает DebugLine(Info, FString::Printf(TEXT("%s %s %s %s"), *CleanupName(GetNameSafe(AbilitySpec.Ability)), *StatusText, *InputPressedStr, *ActivationModeStr), 4.f, 0.f)
3043     Если (AbilitySpec.IsActive())
3045       Объявляет — TArray<UGameplayAbility*> Instances = AbilitySpec.GetAbilityInstances();
3046       Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Instances.Num(); ++InstanceIdx)
3048         Объявляет — UGameplayAbility* Instance = Instances[InstanceIdx];
3049         Если (!Instance)
3050           Переходит к следующей итерации — continue;
3052         Если (Info.Canvas)
3054           Вызывает Info.Canvas->SetDrawColor(FColor::White)
3056         Перебор — for (UGameplayTask* Task : Instance->ActiveTasks)
3058           Если (Task)
3060             Вызывает DebugLine(Info, FString::Printf(TEXT("%s"), *Task->GetDebugString()), 7.f, 0.f)
3062             Если (bShowAbilityTaskDebugMessages)
3064               Перебор — for (FAbilityTaskDebugMessage& Msg : Instance->TaskDebugMessages)
3066                 Если (Msg.FromTask == Task)
3068                   Вызывает DebugLine(Info, FString::Printf(TEXT("%s"), *Msg.Message), 9.f, 0.f)
3075         Объявляет — bool FirstTaskMsg=true;
3076         Объявляет — int32 MsgCount = 0;
3077         Перебор — for (FAbilityTaskDebugMessage& Msg : Instance->TaskDebugMessages)
3080           Если ( Info.Canvas && ++MsgCount > 5 )
3082             Выходит из ближайшего цикла или switch — break;
3085           Если (Instance->ActiveTasks.Contains(Msg.FromTask) == false)
3087             Если (FirstTaskMsg)
3089               Вызывает DebugLine(Info, TEXT("[FinishedTasks]"), 7.f, 0.f)
3090               Записывает в FirstTaskMsg значение false
3093             Вызывает DebugLine(Info, FString::Printf(TEXT("%s"), *Msg.Message), 9.f, 0.f)
3097         Если (InstanceIdx < Instances.Num() - 2)
3099           Если (Info.Canvas)
3101             Вызывает Info.Canvas->SetDrawColor(FColor(128, 128, 128))
3103           Вызывает DebugLine(Info, FString::Printf(TEXT("--------")), 7.f, 0.f)
3108   Вызывает AccumulateScreenPos(Info)
3111 Если (Info.XPos > Info.OriginalX)
3114   Записывает в Info.YPos значение Info.MaxY + MaxCharHeight*2.f
3116 Записывает в Info.YL значение MaxCharHeight
```

<a id="sym-613785"></a>

## UAbilitySystemComponent::SetOwnerActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3119 · function

```
void UAbilitySystemComponent::SetOwnerActor(AActor * NewOwnerActor)
```

AST · строки 3119–3131

```
3121 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UAbilitySystemComponent, OwnerActor, this)
3122 Если (OwnerActor)
3124   Вызывает OwnerActor->OnDestroyed.RemoveDynamic(this, &UAbilitySystemComponent::OnOwnerActorDestroyed)
3126 Записывает в OwnerActor значение NewOwnerActor
3127 Если (OwnerActor)
3129   Вызывает OwnerActor->OnDestroyed.AddUniqueDynamic(this, &UAbilitySystemComponent::OnOwnerActorDestroyed)
```

<a id="sym-613786"></a>

## UAbilitySystemComponent::SetAvatarActor_Direct

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3133 · function

```
void UAbilitySystemComponent::SetAvatarActor_Direct(AActor * NewAvatarActor)
```

AST · строки 3133–3145

```
3135 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UAbilitySystemComponent, AvatarActor, this)
3136 Если (AvatarActor)
3138   Вызывает AvatarActor->OnDestroyed.RemoveDynamic(this, &UAbilitySystemComponent::OnAvatarActorDestroyed)
3140 Записывает в AvatarActor значение NewAvatarActor
3141 Если (AvatarActor)
3143   Вызывает AvatarActor->OnDestroyed.AddUniqueDynamic(this, &UAbilitySystemComponent::OnAvatarActorDestroyed)
```

<a id="sym-613787"></a>

## UAbilitySystemComponent::OnAvatarActorDestroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3147 · function

```
void UAbilitySystemComponent::OnAvatarActorDestroyed(AActor * InActor)
```

AST · строки 3147–3154

```
3149 Если (InActor == AvatarActor)
3151   Записывает в AvatarActor значение nullptr
3152   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UAbilitySystemComponent, AvatarActor, this)
```

<a id="sym-613788"></a>

## UAbilitySystemComponent::OnOwnerActorDestroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3156 · function

```
void UAbilitySystemComponent::OnOwnerActorDestroyed(AActor * InActor)
```

AST · строки 3156–3163

```
3158 Если (InActor == OwnerActor)
3160   Записывает в OwnerActor значение nullptr
3161   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UAbilitySystemComponent, OwnerActor, this)
```

<a id="sym-613789"></a>

## UAbilitySystemComponent::SetSpawnedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3165 · function

```
void UAbilitySystemComponent::SetSpawnedAttributes(const TArray<UAttributeSet * > & NewSpawnedAttributes)
```

AST · строки 3165–3198

```
3167 Перебор — for (UAttributeSet* AttributeSet : SpawnedAttributes)
3169   Если (AttributeSet)
3171     Объявляет — AActor* ActorOwner = AttributeSet->GetTypedOuter<AActor>();
3172     Если (ActorOwner)
3174       Вызывает ActorOwner->OnEndPlay.RemoveDynamic(this, &UAbilitySystemComponent::OnSpawnedAttributesEndPlayed)
3180 Вызывает RemoveAllSpawnedAttributes()
3183 Перебор — for (UAttributeSet* NewAttribute : NewSpawnedAttributes)
3185   Если (NewAttribute)
3187     Вызывает AddSpawnedAttribute(NewAttribute)
3189     Объявляет — AActor* ActorOwner = NewAttribute->GetTypedOuter<AActor>();
3190     Если (ActorOwner)
3192       Вызывает ActorOwner->OnEndPlay.AddUniqueDynamic(this, &UAbilitySystemComponent::OnSpawnedAttributesEndPlayed)
3197 Вызывает SetSpawnedAttributesListDirty()
```

<a id="sym-613790"></a>

## UAbilitySystemComponent::AddSpawnedAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3200 · function

```
void UAbilitySystemComponent::AddSpawnedAttribute(UAttributeSet * Attribute)
```

AST · строки 3200–3217

```
3202 Если (!IsValid(Attribute))
3204   Завершает вызов без значения
3207 Если (SpawnedAttributes.Find(Attribute) == INDEX_NONE)
3209   Если (IsUsingRegisteredSubObjectList() && IsReadyForReplication())
3211     Вызывает AddReplicatedSubObject(Attribute)
3214   Вызывает SpawnedAttributes.Add(Attribute)
3215   Вызывает SetSpawnedAttributesListDirty()
```

<a id="sym-613791"></a>

## UAbilitySystemComponent::RemoveSpawnedAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3219 · function

```
void UAbilitySystemComponent::RemoveSpawnedAttribute(UAttributeSet * AttributeSet)
```

AST · строки 3219–3238

```
3221 Если (SpawnedAttributes.RemoveSingle(AttributeSet) > 0)
3223   Если (IsUsingRegisteredSubObjectList())
3225     Вызывает RemoveReplicatedSubObject(AttributeSet)
3228   Объявляет — TArray<FGameplayAttribute> Attributes;
3229   Вызывает UAttributeSet::GetAttributesFromSetClass(AttributeSet->GetClass(), Attributes)
3230   Перебор — for (const FGameplayAttribute& Attribute : Attributes)
3232     Вызывает ABILITY_LOG(Log, TEXT("Cleaning up aggregator for attribute '%s' due to RemoveSpawnedAttribute removing attribute set '%s'"), *Attribute.GetName(), *AttributeSet->GetName())
3233     Вызывает ActiveGameplayEffects.CleanupAttributeAggregator(Attribute)
3236   Вызывает SetSpawnedAttributesListDirty()
```

<a id="sym-613792"></a>

## UAbilitySystemComponent::RemoveAllSpawnedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3240 · function

```
void UAbilitySystemComponent::RemoveAllSpawnedAttributes()
```

AST · строки 3240–3252

```
3242 Если (IsUsingRegisteredSubObjectList())
3244   Перебор — for (UAttributeSet* OldAttribute : SpawnedAttributes)
3246     Вызывает RemoveReplicatedSubObject(OldAttribute)
3250 Вызывает SpawnedAttributes.Empty()
3251 Вызывает SetSpawnedAttributesListDirty()
```

<a id="sym-613793"></a>

## UAbilitySystemComponent::SetSpawnedAttributesListDirty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3254 · function

```
void UAbilitySystemComponent::SetSpawnedAttributesListDirty()
```

Передаёт управление MARK_PROPERTY_DIRTY_FROM_NAME с аргументами UAbilitySystemComponent, SpawnedAttributes, this. Сам вызов записан как отдельная инструкция.

AST · строки 3254–3257

```
3256 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UAbilitySystemComponent, SpawnedAttributes, this)
```

<a id="sym-613794"></a>

## UAbilitySystemComponent::GetSpawnedAttributes_Mutable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3259 · function

```
TArray<TObjectPtr<UAttributeSet>> & UAbilitySystemComponent::GetSpawnedAttributes_Mutable()
```

Границы Ctags · строки 3259–3263

```
3261 Вызывает SetSpawnedAttributesListDirty()
3262 Возвращает SpawnedAttributes
```

<a id="sym-613795"></a>

## UAbilitySystemComponent::GetSpawnedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3265 · function

```
const TArray<UAttributeSet * > & UAbilitySystemComponent::GetSpawnedAttributes() const
```

Границы Ctags · строки 3265–3268

```
3267 Возвращает SpawnedAttributes
```

<a id="sym-613796"></a>

## UAbilitySystemComponent::OnRep_SpawnedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3270 · function

```
void UAbilitySystemComponent::OnRep_SpawnedAttributes(const TArray<UAttributeSet * > & PreviousSpawnedAttributes)
```

AST · строки 3270–3355

```
3272 Если (IsUsingRegisteredSubObjectList())
3275   Перебор — for (UAttributeSet* PreviousAttributeSet : PreviousSpawnedAttributes)
3277     Если (PreviousAttributeSet)
3279       Объявляет — const bool bWasRemoved = SpawnedAttributes.Find(PreviousAttributeSet) == INDEX_NONE;
3280       Если (bWasRemoved)
3282         Вызывает RemoveReplicatedSubObject(PreviousAttributeSet)
3288   Перебор — for (UAttributeSet* NewAttributeSet : SpawnedAttributes)
3290     Если (IsValid(NewAttributeSet))
3292       Объявляет — const bool bIsAdded = PreviousSpawnedAttributes.Find(NewAttributeSet) == INDEX_NONE;
3293       Если (bIsAdded)
3295         Вызывает AddReplicatedSubObject(NewAttributeSet)
3302 Объявляет — TMap<TSubclassOf<UAttributeSet>, UAttributeSet*> NewAttributeSetClasses;
3303 Перебор — for (UAttributeSet* NewAttributeSet : SpawnedAttributes)
3305   Если (IsValid(NewAttributeSet))
3307     Вызывает NewAttributeSetClasses.Add(NewAttributeSet->GetClass(), NewAttributeSet)
3315 Перебор — for (UAttributeSet* PreviousAttributeSet : PreviousSpawnedAttributes)
3317   Если (PreviousAttributeSet)
3319     Объявляет — UClass* AttributeSetClass = PreviousAttributeSet->GetClass();
3320     Объявляет — TArray<FGameplayAttribute> Attributes;
3321     Вызывает UAttributeSet::GetAttributesFromSetClass(PreviousAttributeSet->GetClass(), Attributes)
3324     Если (!NewAttributeSetClasses.Contains(PreviousAttributeSet->GetClass()))
3328       Перебор — for (const FGameplayAttribute& Attribute : Attributes)
3330         Вызывает ABILITY_LOG(Log, TEXT("Cleaning up aggregator for attribute '%s' due to OnRep_SpawnedAttributes detecting removal of '%s' without replacement"), *Attribute.GetName(), *PreviousAttributeSet->GetName())
3331         Вызывает ActiveGameplayEffects.CleanupAttributeAggregator(Attribute)
3335     Иначе
3335       Если (PreviousAttributeSet != NewAttributeSetClasses[AttributeSetClass])
3337         Объявляет — UAttributeSet* NewAttributeSet = NewAttributeSetClasses[AttributeSetClass];
3338         Перебор — for (const FGameplayAttribute& Attribute : Attributes)
3340           Вызывает ABILITY_LOG(Log, TEXT("Keeping aggregator for attribute '%s' due to OnRep_SpawnedAttributes detecting replacement '%s' for '%s'"), *Attribute.GetName(), *NewAttributeSet->GetName(), *PreviousAttributeSet->GetName())
3346           Если (Attribute.IsSystemAttribute() == false && ActiveGameplayEffects.AttributeAggregatorMap.Contains(Attribute))
3348             Объявляет — FAggregatorRef& Aggregator = ActiveGameplayEffects.FindOrCreateAttributeAggregator(Attribute);
3349             Вызывает NewAttributeSet->OnAttributeAggregatorCreated(Attribute, Aggregator.Get())
```

<a id="sym-613797"></a>

## UAbilitySystemComponent::AddReplicatedInstancedAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3357 · function

```
void UAbilitySystemComponent::AddReplicatedInstancedAbility(UGameplayAbility * GameplayAbility)
```

AST · строки 3357–3369

```
3359 Если (AllReplicatedInstancedAbilities.Find(GameplayAbility) == INDEX_NONE)
3361   Вызывает AllReplicatedInstancedAbilities.Add(GameplayAbility)
3363   Если (IsUsingRegisteredSubObjectList() && IsReadyForReplication())
3365     Объявляет — const ELifetimeCondition LifetimeCondition = bReplicateAbilitiesToSimulatedProxies ? COND_None : COND_ReplayOrOwner;
3366     Вызывает AddReplicatedSubObject(GameplayAbility, LifetimeCondition)
```

<a id="sym-613798"></a>

## UAbilitySystemComponent::RemoveReplicatedInstancedAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3371 · function

```
void UAbilitySystemComponent::RemoveReplicatedInstancedAbility(UGameplayAbility * GameplayAbility)
```

AST · строки 3371–3378

```
3373 Объявляет — const bool bWasRemoved = AllReplicatedInstancedAbilities.RemoveSingle(GameplayAbility) > 0;
3374 Если (bWasRemoved && IsUsingRegisteredSubObjectList() && IsReadyForReplication())
3376   Вызывает RemoveReplicatedSubObject(GameplayAbility)
```

<a id="sym-613799"></a>

## UAbilitySystemComponent::RemoveAllReplicatedInstancedAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3380 · function

```
void UAbilitySystemComponent::RemoveAllReplicatedInstancedAbilities()
```

AST · строки 3380–3391

```
3382 Если (IsUsingRegisteredSubObjectList() && IsReadyForReplication())
3384   Перебор — for (UGameplayAbility* ReplicatedAbility : AllReplicatedInstancedAbilities)
3386     Вызывает RemoveReplicatedSubObject(ReplicatedAbility)
3390 Вызывает AllReplicatedInstancedAbilities.Empty()
```

<a id="sym-613800"></a>

## UAbilitySystemComponent::OnSpawnedAttributesEndPlayed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3393 · function

```
void UAbilitySystemComponent::OnSpawnedAttributesEndPlayed(AActor * InActor,EEndPlayReason::Type EndPlayReason)
```

AST · строки 3393–3410

```
3395 Цикл — for (int32 Index = SpawnedAttributes.Num() - 1; Index >= 0; --Index)
3397   Объявляет — UAttributeSet* AttributeSet = SpawnedAttributes[Index];
3398   Если (AttributeSet && AttributeSet->GetTypedOuter<AActor>() == InActor)
3400     Если (IsUsingRegisteredSubObjectList())
3402       Вызывает RemoveReplicatedSubObject(AttributeSet)
3405     Записывает в SpawnedAttributes[Index] значение nullptr
3409 Вызывает SetSpawnedAttributesListDirty()
```

<a id="sym-613801"></a>

## UAbilitySystemComponent::SetClientDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3412 · function

```
void UAbilitySystemComponent::SetClientDebugStrings(TArray<FString> && NewClientDebugStrings)
```

AST · строки 3412–3415

```
3414 Записывает в GetClientDebugStrings_Mutable() значение NewClientDebugStrings
```

<a id="sym-613802"></a>

## UAbilitySystemComponent::GetClientDebugStrings_Mutable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3418 · function

```
TArray<FString> & UAbilitySystemComponent::GetClientDebugStrings_Mutable()
```

Границы Ctags · строки 3418–3422

```
3420 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UAbilitySystemComponent, ClientDebugStrings, this)
3421 Возвращает ClientDebugStrings
```

<a id="sym-613803"></a>

## UAbilitySystemComponent::GetClientDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3424 · function

```
const TArray<FString> & UAbilitySystemComponent::GetClientDebugStrings() const
```

Границы Ctags · строки 3424–3428

```
3426 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UAbilitySystemComponent, ClientDebugStrings, this)
3427 Возвращает ClientDebugStrings
```

<a id="sym-613804"></a>

## UAbilitySystemComponent::SetServerDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3430 · function

```
void UAbilitySystemComponent::SetServerDebugStrings(TArray<FString> && NewServerDebugStrings)
```

AST · строки 3430–3433

```
3432 Записывает в GetServerDebugStrings_Mutable() значение NewServerDebugStrings
```

<a id="sym-613805"></a>

## UAbilitySystemComponent::GetServerDebugStrings_Mutable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3435 · function

```
TArray<FString> & UAbilitySystemComponent::GetServerDebugStrings_Mutable()
```

Границы Ctags · строки 3435–3439

```
3437 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UAbilitySystemComponent, ServerDebugStrings, this)
3438 Возвращает ServerDebugStrings
```

<a id="sym-613806"></a>

## UAbilitySystemComponent::GetServerDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3441 · function

```
const TArray<FString> & UAbilitySystemComponent::GetServerDebugStrings() const
```

Границы Ctags · строки 3441–3444

```
3443 Возвращает ServerDebugStrings
```

<a id="sym-613807"></a>

## UAbilitySystemComponent::SetRepAnimMontageInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3447 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UAbilitySystemComponent::SetRepAnimMontageInfo(const FGameplayAbilityRepAnimMontage & NewRepAnimMontageInfo)
```

AST · строки 3447–3450

```
3449 Записывает в GetRepAnimMontageInfo_Mutable() значение NewRepAnimMontageInfo
```

<a id="sym-613808"></a>

## UAbilitySystemComponent::GetRepAnimMontageInfo_Mutable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3452 · function

```
FGameplayAbilityRepAnimMontage & UAbilitySystemComponent::GetRepAnimMontageInfo_Mutable()
```

Границы Ctags · строки 3452–3456

```
3454 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UAbilitySystemComponent, RepAnimMontageInfo, this)
3455 Возвращает RepAnimMontageInfo
```

<a id="sym-613809"></a>

## UAbilitySystemComponent::GetRepAnimMontageInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3458 · function

```
const FGameplayAbilityRepAnimMontage & UAbilitySystemComponent::GetRepAnimMontageInfo() const
```

Границы Ctags · строки 3458–3461

```
3460 Возвращает RepAnimMontageInfo
```

<a id="sym-613810"></a>

## UAbilitySystemComponent::SetBlockedAbilityBindings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3463 · function

```
void UAbilitySystemComponent::SetBlockedAbilityBindings(const TArray<uint8> & NewBlockedAbilityBindings)
```

AST · строки 3463–3466

```
3465 Записывает в GetBlockedAbilityBindings_Mutable() значение NewBlockedAbilityBindings
```

<a id="sym-613811"></a>

## UAbilitySystemComponent::GetBlockedAbilityBindings_Mutable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3468 · function

```
TArray<uint8> & UAbilitySystemComponent::GetBlockedAbilityBindings_Mutable()
```

Границы Ctags · строки 3468–3472

```
3470 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UAbilitySystemComponent, BlockedAbilityBindings, this)
3471 Возвращает BlockedAbilityBindings
```

<a id="sym-613812"></a>

## UAbilitySystemComponent::GetBlockedAbilityBindings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3474 · function

```
const TArray<uint8> & UAbilitySystemComponent::GetBlockedAbilityBindings() const
```

Границы Ctags · строки 3474–3477

```
3476 Возвращает BlockedAbilityBindings
```

<a id="sym-613813"></a>

## UAbilitySystemComponent::SetMinimalReplicationTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3479 · function

```
void UAbilitySystemComponent::SetMinimalReplicationTags(const FMinimalReplicationTagCountMap & NewMinimalReplicationTags)
```

AST · строки 3479–3482

```
3481 Записывает в GetMinimalReplicationTags_Mutable() значение NewMinimalReplicationTags
```

<a id="sym-613814"></a>

## UAbilitySystemComponent::GetMinimalReplicationTags_Mutable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3484 · function

```
FMinimalReplicationTagCountMap & UAbilitySystemComponent::GetMinimalReplicationTags_Mutable()
```

Границы Ctags · строки 3484–3488

```
3486 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UAbilitySystemComponent, MinimalReplicationTags, this)
3487 Возвращает MinimalReplicationTags
```

<a id="sym-613815"></a>

## UAbilitySystemComponent::GetMinimalReplicationTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3490 · function

```
const FMinimalReplicationTagCountMap & UAbilitySystemComponent::GetMinimalReplicationTags() const
```

Границы Ctags · строки 3490–3493

```
3492 Возвращает MinimalReplicationTags
```

<a id="sym-613816"></a>

## UAbilitySystemComponent::GetReplicatedLooseTags_Mutable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3495 · function

```
FMinimalReplicationTagCountMap & UAbilitySystemComponent::GetReplicatedLooseTags_Mutable()
```

Границы Ctags · строки 3495–3499

```
3497 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UAbilitySystemComponent, ReplicatedLooseTags, this)
3498 Возвращает ReplicatedLooseTags
```

<a id="sym-613817"></a>

## UAbilitySystemComponent::GetReplicatedLooseTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent.cpp, строка 3501 · function

```
const FMinimalReplicationTagCountMap & UAbilitySystemComponent::GetReplicatedLooseTags() const
```

Границы Ctags · строки 3501–3504

```
3503 Возвращает ReplicatedLooseTags
```

<a id="sym-613818"></a>

## MarkAbilityAsGarbage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 60 · function

```
void MarkAbilityAsGarbage(UGameplayAbility * GameplayAbility)
```

AST · строки 60–76

```
62 Если (GameplayAbility)
64   Вызывает GameplayAbility->MarkAsGarbage()
67   Объявляет — TArray<UObject*> GASubObjects;
68   Объявляет — constexpr EObjectFlags ExclusionFlags = EObjectFlags::RF_MirroredGarbage;
69   Вызывает GetObjectsWithOuter(GameplayAbility, GASubObjects, EGetObjectsFlags::IncludeNestedObjects, ExclusionFlags)
71   Перебор — for (UObject* GASubObject : GASubObjects)
73     Вызывает GASubObject->MarkAsGarbage()
```

<a id="sym-613819"></a>

## UAbilitySystemComponent::InitializeComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 78 · function

```
void UAbilitySystemComponent::InitializeComponent()
```

AST · строки 78–108

```
80 Вызывает Super::InitializeComponent()
83 Объявляет — AActor *Owner = GetOwner();
84 Вызывает InitAbilityActorInfo(Owner, Owner)
87 Цикл — for (int32 Idx = SpawnedAttributes.Num()-1; Idx >= 0; --Idx)
89   Если (SpawnedAttributes[Idx] == nullptr)
91     Вызывает SpawnedAttributes.RemoveAt(Idx)
95 Объявляет — TArray<UObject*> ChildObjects;
96 Вызывает GetObjectsWithOuter(Owner, ChildObjects, EGetObjectsFlags::None, RF_NoFlags, EInternalObjectFlags::Garbage)
98 Перебор — for (UObject* Obj : ChildObjects)
100   Объявляет — UAttributeSet* Set = Cast<UAttributeSet>(Obj);
101   Если (Set)
103     Вызывает SpawnedAttributes.AddUnique(Set)
107 Вызывает SetSpawnedAttributesListDirty()
```

<a id="sym-613820"></a>

## UAbilitySystemComponent::UninitializeComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 110 · function

```
void UAbilitySystemComponent::UninitializeComponent()
```

AST · строки 110–115

```
112 Вызывает Super::UninitializeComponent()
114 Вызывает ActiveGameplayEffects.Uninitialize()
```

<a id="sym-613821"></a>

## UAbilitySystemComponent::OnComponentDestroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 117 · function

```
void UAbilitySystemComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 117–137

```
119 Вызывает DestroyActiveState()
127 Перебор — for (UAttributeSet* Set : GetSpawnedAttributes())
129   Если (Set)
131     Вызывает Set->MarkAsGarbage()
136 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
```

<a id="sym-613822"></a>

## UAbilitySystemComponent::TickComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 139 · function

```
void UAbilitySystemComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 139–159

```
141 Вызывает SCOPE_CYCLE_COUNTER(STAT_TickAbilityTasks)
142 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(AbilityTasks)
144 Если (IsOwnerActorAuthoritative())
146   Вызывает AnimMontage_UpdateReplicatedData()
149 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
151 Перебор — for (UAttributeSet* AttributeSet : GetSpawnedAttributes())
153   Объявляет — ITickableAttributeSetInterface* TickableSet = Cast<ITickableAttributeSetInterface>(AttributeSet);
154   Если (TickableSet && TickableSet->ShouldTick())
156     Вызывает TickableSet->Tick(DeltaTime)
```

<a id="sym-613823"></a>

## UAbilitySystemComponent::InitAbilityActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 161 · function

```
void UAbilitySystemComponent::InitAbilityActorInfo(AActor * InOwnerActor,AActor * InAvatarActor)
```

AST · строки 161–221

```
163 Вызывает check(AbilityActorInfo.IsValid())
164 Объявляет — bool WasAbilityActorNull = (AbilityActorInfo->AvatarActor == nullptr);
165 Объявляет — bool AvatarChanged = (InAvatarActor != AbilityActorInfo->AvatarActor);
167 Вызывает AbilityActorInfo->InitFromActor(InOwnerActor, InAvatarActor, this)
169 Вызывает SetOwnerActor(InOwnerActor)
172 Объявляет — const AActor* PrevAvatarActor = GetAvatarActor_Direct();
173 Вызывает SetAvatarActor_Direct(InAvatarActor)
177 Если ((WasAbilityActorNull || PrevAvatarActor == nullptr) && InAvatarActor != nullptr)
179   Вызывает HandleDeferredGameplayCues(&ActiveGameplayEffects)
182 Если (AvatarChanged)
184   Вызывает ABILITYLIST_SCOPE_LOCK()
185   Перебор — for (FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
187     Если (Spec.Ability)
189       Если (Spec.Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::InstancedPerActor)
191         Объявляет — UGameplayAbility* AbilityInstance = Spec.GetPrimaryInstance();
193         Если (AbilityInstance)
195           Вызывает AbilityInstance->OnAvatarSet(AbilityActorInfo.Get(), Spec)
198       Иначе
200         Вызывает Spec.Ability->OnAvatarSet(AbilityActorInfo.Get(), Spec)
206 Если (UGameplayTagReponseTable* TagTable = UAbilitySystemGlobals::Get().GetGameplayTagResponseTable())
208   Вызывает TagTable->RegisterResponseForEvents(this)
211 Записывает в LocalAnimMontageInfo значение FGameplayAbilityLocalAnimMontage()
212 Если (IsOwnerActorAuthoritative())
214   Вызывает SetRepAnimMontageInfo(FGameplayAbilityRepAnimMontage())
217 Если (bPendingMontageRep)
219   Вызывает OnRep_ReplicatedAnimMontage()
```

<a id="sym-613824"></a>

## UAbilitySystemComponent::GetShouldTick

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 223 · function

```
bool UAbilitySystemComponent::GetShouldTick() const
```

AST · строки 223–247

```
225 Объявляет — const bool bHasReplicatedMontageInfoToUpdate = (IsOwnerActorAuthoritative() && GetRepAnimMontageInfo().IsStopped == false);
227 Если (bHasReplicatedMontageInfoToUpdate)
229   Возвращает true
232 Объявляет — bool bResult = Super::GetShouldTick();
233 Если (bResult == false)
235   Перебор — for (const UAttributeSet* AttributeSet : GetSpawnedAttributes())
237     Объявляет — const ITickableAttributeSetInterface* TickableAttributeSet = Cast<const ITickableAttributeSetInterface>(AttributeSet);
238     Если (TickableAttributeSet && TickableAttributeSet->ShouldTick())
240       Записывает в bResult значение true
241       Выходит из ближайшего цикла или switch — break;
246 Возвращает bResult
```

<a id="sym-613825"></a>

## UAbilitySystemComponent::SetAvatarActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 249 · function

```
void UAbilitySystemComponent::SetAvatarActor(AActor * InAvatarActor)
```

AST · строки 249–253

```
251 Вызывает check(AbilityActorInfo.IsValid())
252 Вызывает InitAbilityActorInfo(GetOwnerActor(), InAvatarActor)
```

<a id="sym-613826"></a>

## UAbilitySystemComponent::ClearActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 255 · function

```
void UAbilitySystemComponent::ClearActorInfo()
```

AST · строки 255–261

```
257 Вызывает check(AbilityActorInfo.IsValid())
258 Вызывает AbilityActorInfo->ClearActorInfo()
259 Вызывает SetOwnerActor(nullptr)
260 Вызывает SetAvatarActor_Direct(nullptr)
```

<a id="sym-613827"></a>

## UAbilitySystemComponent::OnRep_OwningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 263 · function

```
void UAbilitySystemComponent::OnRep_OwningActor()
```

AST · строки 263–284

```
265 Если (!ensure(AbilityActorInfo.IsValid()))
267   Завершает вызов без значения
270 Объявляет — AActor* LocalOwnerActor = GetOwnerActor();
271 Объявляет — AActor* LocalAvatarActor = GetAvatarActor_Direct();
273 Если (LocalOwnerActor != AbilityActorInfo->OwnerActor || LocalAvatarActor != AbilityActorInfo->AvatarActor)
275   Если (LocalOwnerActor != nullptr)
277     Вызывает InitAbilityActorInfo(LocalOwnerActor, LocalAvatarActor)
279   Иначе
281     Вызывает ClearActorInfo()
```

<a id="sym-613828"></a>

## UAbilitySystemComponent::RefreshAbilityActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 286 · function

```
void UAbilitySystemComponent::RefreshAbilityActorInfo()
```

AST · строки 286–290

```
288 Вызывает check(AbilityActorInfo.IsValid())
289 Вызывает AbilityActorInfo->InitFromActor(AbilityActorInfo->OwnerActor.Get(), AbilityActorInfo->AvatarActor.Get(), this)
```

<a id="sym-613829"></a>

## UAbilitySystemComponent::GiveAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 292 · function

```
FGameplayAbilitySpecHandle UAbilitySystemComponent::GiveAbility(const FGameplayAbilitySpec & Spec)
```

AST · строки 292–331

```
294 Если (!IsValid(Spec.Ability))
296   Вызывает ABILITY_LOG(Error, TEXT("GiveAbility called with an invalid Ability Class."))
298   Возвращает FGameplayAbilitySpecHandle()
301 Если (!IsOwnerActorAuthoritative())
303   Вызывает ABILITY_LOG(Error, TEXT("GiveAbility called on ability %s on the client, not allowed!"), *Spec.Ability->GetName())
305   Возвращает FGameplayAbilitySpecHandle()
309 Если (AbilityScopeLockCount > 0)
311   Вызывает UE_LOGF(LogAbilitySystem, Verbose, "%ls: GiveAbility %ls delayed (ScopeLocked)", *GetNameSafe(GetOwner()), *GetNameSafe(Spec.Ability))
312   Вызывает AbilityPendingAdds.Add(Spec)
313   Возвращает Spec.Handle
316 Вызывает ABILITYLIST_SCOPE_LOCK()
317 Объявляет — FGameplayAbilitySpec& OwnedSpec = ActivatableAbilities.Items[ActivatableAbilities.Items.Add(Spec)];
319 Если (OwnedSpec.Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::InstancedPerActor)
322   Вызывает CreateNewInstanceOfAbility(OwnedSpec, Spec.Ability)
325 Вызывает OnGiveAbility(OwnedSpec)
326 Вызывает MarkAbilitySpecDirty(OwnedSpec, true)
328 Вызывает UE_LOGF(LogAbilitySystem, Log, "%ls: GiveAbility %ls [%ls] Level: %d Source: %ls", *GetNameSafe(GetOwner()), *GetNameSafe(Spec.Ability), *Spec.Handle.ToString(), Spec.Level, *GetNameSafe(Spec.SourceObject.Get()))
329 Вызывает UE_VLOG(GetOwner(), VLogAbilitySystem, Log, TEXT("GiveAbility %s [%s] Level: %d Source: %s"), *GetNameSafe(Spec.Ability), *Spec.Handle.ToString(), Spec.Level, *GetNameSafe(Spec.SourceObject.Get()))
330 Возвращает OwnedSpec.Handle
```

<a id="sym-613830"></a>

## UAbilitySystemComponent::GiveAbilityAndActivateOnce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 333 · function

```
FGameplayAbilitySpecHandle UAbilitySystemComponent::GiveAbilityAndActivateOnce(FGameplayAbilitySpec & Spec,const FGameplayEventData * GameplayEventData)
```

AST · строки 333–385

```
335 Если (!IsValid(Spec.Ability))
337   Вызывает ABILITY_LOG(Error, TEXT("GiveAbilityAndActivateOnce called with an invalid Ability Class."))
339   Возвращает FGameplayAbilitySpecHandle()
342 Если (Spec.Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::NonInstanced || Spec.Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::LocalOnly)
344   Вызывает ABILITY_LOG(Error, TEXT("GiveAbilityAndActivateOnce called on ability %s that is non instanced or won't execute on server, not allowed!"), *Spec.Ability->GetName())
346   Возвращает FGameplayAbilitySpecHandle()
349 Если (!IsOwnerActorAuthoritative())
351   Вызывает ABILITY_LOG(Error, TEXT("GiveAbilityAndActivateOnce called on ability %s on the client, not allowed!"), *Spec.Ability->GetName())
353   Возвращает FGameplayAbilitySpecHandle()
356 Записывает в Spec.bActivateOnce значение true
358 Объявляет — FGameplayAbilitySpecHandle AddedAbilityHandle = GiveAbility(Spec);
360 Объявляет — FGameplayAbilitySpec* FoundSpec = FindAbilitySpecFromHandle(AddedAbilityHandle);
362 Если (FoundSpec)
364   Записывает в FoundSpec->RemoveAfterActivation значение true
366   Если (!InternalTryActivateAbility(AddedAbilityHandle, FPredictionKey(), nullptr, nullptr, GameplayEventData))
369     Вызывает ClearAbility(AddedAbilityHandle)
371     Возвращает FGameplayAbilitySpecHandle()
374 Иначе
374   Если (GameplayEventData)
377     Объявляет — FGameplayAbilitySpec& PendingSpec = AbilityPendingAdds.Last();
378     Если (PendingSpec.Handle == AddedAbilityHandle)
380       Записывает в PendingSpec.GameplayEventData значение MakeShared<FGameplayEventData>(*GameplayEventData)
384 Возвращает AddedAbilityHandle
```

<a id="sym-613831"></a>

## UAbilitySystemComponent::K2_GiveAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 387 · function

```
FGameplayAbilitySpecHandle UAbilitySystemComponent::K2_GiveAbility(TSubclassOf<UGameplayAbility> AbilityClass,int32 Level,int32 InputID)
```

AST · строки 387–402

```
390 Объявляет — FGameplayAbilitySpec AbilitySpec = BuildAbilitySpecFromClass(AbilityClass, Level, InputID);
393 Если (!IsValid(AbilitySpec.Ability))
395   Вызывает ABILITY_LOG(Error, TEXT("K2_GiveAbility() called with an invalid Ability Class."))
397   Возвращает FGameplayAbilitySpecHandle()
401 Возвращает GiveAbility(AbilitySpec)
```

<a id="sym-613832"></a>

## UAbilitySystemComponent::K2_GiveAbilityAndActivateOnce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 404 · function

```
FGameplayAbilitySpecHandle UAbilitySystemComponent::K2_GiveAbilityAndActivateOnce(TSubclassOf<UGameplayAbility> AbilityClass,int32 Level,int32 InputID)
```

AST · строки 404–418

```
407 Объявляет — FGameplayAbilitySpec AbilitySpec = BuildAbilitySpecFromClass(AbilityClass, Level, InputID);
410 Если (!IsValid(AbilitySpec.Ability))
412   Вызывает ABILITY_LOG(Error, TEXT("K2_GiveAbilityAndActivateOnce() called with an invalid Ability Class."))
414   Возвращает FGameplayAbilitySpecHandle()
417 Возвращает GiveAbilityAndActivateOnce(AbilitySpec)
```

<a id="sym-613833"></a>

## UAbilitySystemComponent::SetRemoveAbilityOnEnd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 420 · function

```
void UAbilitySystemComponent::SetRemoveAbilityOnEnd(FGameplayAbilitySpecHandle AbilitySpecHandle)
```

AST · строки 420–434

```
422 Объявляет — FGameplayAbilitySpec* FoundSpec = FindAbilitySpecFromHandle(AbilitySpecHandle);
423 Если (FoundSpec)
425   Если (FoundSpec->IsActive())
427     Записывает в FoundSpec->RemoveAfterActivation значение true
429   Иначе
431     Вызывает ClearAbility(AbilitySpecHandle)
```

<a id="sym-613834"></a>

## UAbilitySystemComponent::ClearAllAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 436 · function

```
void UAbilitySystemComponent::ClearAllAbilities()
```

AST · строки 436–479

```
441 Если (AbilityScopeLockCount > 0)
443   Записывает в bAbilityPendingClearAll значение true
444   Завершает вызов без значения
447 Если (!IsOwnerActorAuthoritative())
449   Вызывает ABILITY_LOG(Error, TEXT("Attempted to call ClearAllAbilities() without authority."))
451   Завершает вызов без значения
455 Вызывает ABILITYLIST_SCOPE_LOCK()
456 Перебор — for (FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
458   Вызывает OnRemoveAbility(Spec)
462 Если (CVarEnsureAbilitiesEndGracefully.GetValueOnGameThread())
464   Перебор — for (FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
466     Если (Spec.IsActive())
468       Вызывает ensureAlwaysMsgf(Spec.Ability->GetInstancingPolicy() != EGameplayAbilityInstancingPolicy::NonInstanced, TEXT("%hs: %s was still active (ActiveCount = %d). Since it's not instanced, it's likely that TryActivateAbility and EndAbility are not matched."), __func__, *GetNameSafe(Spec.Ability), Spec.ActiveCount)
469       Вызывает ensureAlwaysMsgf(Spec.Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::NonInstanced, TEXT("%hs: %s was still active. Since it's an instanced ability, it's likely that there's an issue with the flow of EndAbility or RemoveAbility (such as not calling the Super function)."), __func__, *GetNameSafe(Spec.Ability))
474 Вызывает ActivatableAbilities.Items.Empty(ActivatableAbilities.Items.Num())
475 Вызывает ActivatableAbilities.MarkArrayDirty()
477 Вызывает CheckForClearedAbilities()
478 Записывает в bAbilityPendingClearAll значение false
```

<a id="sym-613835"></a>

## UAbilitySystemComponent::ClearAllAbilitiesWithInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 481 · function

```
void UAbilitySystemComponent::ClearAllAbilitiesWithInputID(int32 InputID)
```

AST · строки 481–493

```
484 Объявляет — TArray<const FGameplayAbilitySpec*> OutSpecs;
485 Вызывает FindAllAbilitySpecsFromInputID(InputID, OutSpecs)
488 Перебор — for (const FGameplayAbilitySpec* CurrentSpec : OutSpecs)
491   Вызывает ClearAbility(CurrentSpec->Handle)
```

<a id="sym-613836"></a>

## UAbilitySystemComponent::ClearAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 495 · function

```
void UAbilitySystemComponent::ClearAbility(const FGameplayAbilitySpecHandle & Handle)
```

AST · строки 495–540

```
497 Если (!IsOwnerActorAuthoritative())
499   Вызывает ABILITY_LOG(Error, TEXT("Attempted to call ClearAbility() on the client. This is not allowed!"))
501   Завершает вызов без значения
504 Цикл — for (int Idx = 0; Idx < AbilityPendingAdds.Num(); ++Idx)
506   Если (AbilityPendingAdds[Idx].Handle == Handle)
508     Вызывает AbilityPendingAdds.RemoveAtSwap(Idx, EAllowShrinking::No)
509     Завершает вызов без значения
513 Цикл — for (int Idx = 0; Idx < ActivatableAbilities.Items.Num(); ++Idx)
515   Вызывает check(ActivatableAbilities.Items[Idx].Handle.IsValid())
516   Если (ActivatableAbilities.Items[Idx].Handle == Handle)
518     Если (AbilityScopeLockCount > 0)
520       Если (ActivatableAbilities.Items[Idx].PendingRemove == false)
522         Записывает в ActivatableAbilities.Items[Idx].PendingRemove значение true
523         Вызывает AbilityPendingRemoves.Add(Handle)
526     Иначе
530       Вызывает ABILITYLIST_SCOPE_LOCK()
531       Вызывает OnRemoveAbility(ActivatableAbilities.Items[Idx])
532       Вызывает ActivatableAbilities.Items.RemoveAtSwap(Idx)
533       Вызывает ActivatableAbilities.MarkArrayDirty()
535       Вызывает CheckForClearedAbilities()
537     Завершает вызов без значения
```

<a id="sym-613837"></a>

## UAbilitySystemComponent::OnGiveAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 542 · function

```
void UAbilitySystemComponent::OnGiveAbility(FGameplayAbilitySpec & Spec)
```

AST · строки 542–590

```
544 Если (!Spec.Ability)
546   Завершает вызов без значения
549 Объявляет — const UGameplayAbility* SpecAbility = Spec.Ability;
550 Объявляет — const bool bInstancedPerActor = SpecAbility->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::InstancedPerActor;
551 Если (bInstancedPerActor && SpecAbility->GetReplicationPolicy() == EGameplayAbilityReplicationPolicy::ReplicateNo)
554   Если (Spec.NonReplicatedInstances.Num() == 0)
556     Вызывает CreateNewInstanceOfAbility(Spec, SpecAbility)
561 Если (Spec.GameplayEffectHandle.IsValid())
563   Объявляет — UAbilitySystemComponent* SourceASC = Spec.GameplayEffectHandle.GetOwningAbilitySystemComponent();
564   Вызывает UE_CLOGF(!SourceASC, LogAbilitySystem, Error, "OnGiveAbility Spec '%ls' GameplayEffectHandle had invalid Owning Ability System Component", *Spec.GetDebugString())
565   Если (SourceASC)
567     Объявляет — FActiveGameplayEffect* SourceActiveGE = SourceASC->ActiveGameplayEffects.GetActiveGameplayEffect(Spec.GameplayEffectHandle);
568     Вызывает UE_CLOGF(!SourceActiveGE, LogAbilitySystem, Error, "OnGiveAbility Spec '%ls' GameplayEffectHandle was not active on Owning Ability System Component '%ls'", *Spec.GetDebugString(), *SourceASC->GetName())
569     Если (SourceActiveGE)
571       Вызывает SourceActiveGE->GrantedAbilityHandles.AddUnique(Spec.Handle)
572       Вызывает SourceASC->ActiveGameplayEffects.MarkItemDirty(*SourceActiveGE)
577 Вызывает RegisterAbilityTriggers(Spec, Spec.Ability->AbilityTriggers)
578 Вызывает RegisterAbilityTriggers(Spec, Spec.DynamicAbilityTriggers)
581 Объявляет — UGameplayAbility* PrimaryInstance = bInstancedPerActor ? Spec.GetPrimaryInstance() : nullptr;
582 Если (PrimaryInstance)
584   Вызывает PrimaryInstance->OnGiveAbility(AbilityActorInfo.Get(), Spec)
586 Иначе
588   Вызывает Spec.Ability->OnGiveAbility(AbilityActorInfo.Get(), Spec)
```

<a id="sym-613838"></a>

## UAbilitySystemComponent::RegisterAbilityTriggers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 592 · function

```
void UAbilitySystemComponent::RegisterAbilityTriggers(const FGameplayAbilitySpec & Spec,TConstArrayView<FAbilityTriggerData> AbilityTriggers)
```

AST · строки 592–622

```
594 Перебор — for (const FAbilityTriggerData& TriggerData : AbilityTriggers)
596   Объявляет — FGameplayTag EventTag = TriggerData.TriggerTag;
598   Объявляет — TMap<FGameplayTag, TArray<FGameplayAbilitySpecHandle>>& TriggeredAbilityMap = (TriggerData.TriggerSource == EGameplayAbilityTriggerSource::GameplayEvent) ? GameplayEventTriggeredAbilities : OwnedTagTriggeredAbilities;
600   Если (TriggeredAbilityMap.Contains(EventTag))
602     Вызывает TriggeredAbilityMap[EventTag].AddUnique(Spec.Handle)
604   Иначе
606     Объявляет — TArray<FGameplayAbilitySpecHandle> Triggers;
607     Вызывает Triggers.Add(Spec.Handle)
608     Вызывает TriggeredAbilityMap.Add(EventTag, Triggers)
611   Если (TriggerData.TriggerSource != EGameplayAbilityTriggerSource::GameplayEvent)
613     Объявляет — FOnGameplayEffectTagCountChanged& CountChangedEvent = RegisterGameplayTagEvent(EventTag);
616     Если (!CountChangedEvent.IsBoundToObject(this))
618       Записывает в MonitoredTagChangedDelegateHandle значение CountChangedEvent.AddUObject(this, &UAbilitySystemComponent::MonitoredTagChanged)
```

<a id="sym-613839"></a>

## UAbilitySystemComponent::OnRemoveAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 624 · function

```
void UAbilitySystemComponent::OnRemoveAbility(FGameplayAbilitySpec & Spec)
```

AST с фрагментами · строки 624–739

```
626 Вызывает ensureMsgf(AbilityScopeLockCount > 0, TEXT("%hs called without an Ability List Lock.  It can produce side effects and should be locked to pin the Spec argument."), __func__)
628 Если (!Spec.Ability)
630   Завершает вызов без значения
633 Вызывает UE_LOGF(LogAbilitySystem, Log, "%ls: Removing Ability [%ls] %ls Level: %d", *GetNameSafe(GetOwner()), *Spec.Handle.ToString(), *GetNameSafe(Spec.Ability), Spec.Level)
634 Вызывает UE_VLOG(GetOwner(), VLogAbilitySystem, Log, TEXT("Removing Ability [%s] %s Level: %d"), *Spec.Handle.ToString(), *GetNameSafe(Spec.Ability), Spec.Level)
636 Вызывает UnregisterAbilityTriggers(Spec, Spec.Ability->AbilityTriggers)
637 Вызывает UnregisterAbilityTriggers(Spec, Spec.DynamicAbilityTriggers)
639 Объявляет — TArray<UGameplayAbility*> Instances = Spec.GetAbilityInstances();
641 Перебор — for (auto Instance : Instances)
643   Если (Instance)
645     Если (Instance->IsActive())
648       Объявляет — bool bReplicateEndAbility = Instance->GetReplicationPolicy() == EGameplayAbilityReplicationPolicy::ReplicateNo;
649       Объявляет — bool bWasCancelled = false;
650       Вызывает Instance->EndAbility(Instance->CurrentSpecHandle, Instance->CurrentActorInfo, Instance->CurrentActivationInfo, bReplicateEndAbility, bWasCancelled)
652     Иначе
655       Если (GetOwnerRole() == ROLE_Authority)
658         Вызывает RemoveReplicatedInstancedAbility(Instance)
661       Если (Instance->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::InstancedPerExecution)
663         Вызывает ABILITY_LOG(Error, TEXT("%s was InActive, yet still instanced during OnRemove"), *Instance->GetName())
664         Вызывает MarkAbilityAsGarbage(Instance)
671 Объявляет — UGameplayAbility* PrimaryInstance = Spec.GetPrimaryInstance();
672 Если (PrimaryInstance)
674   Вызывает PrimaryInstance->OnRemoveAbility(AbilityActorInfo.Get(), Spec)
677   Если (GetOwnerRole() == ROLE_Authority)
679     Вызывает RemoveReplicatedInstancedAbility(PrimaryInstance)
681   Вызывает MarkAbilityAsGarbage(PrimaryInstance)
683 Иначе
686   Если (Spec.IsActive())
688     Если (Spec.Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::InstancedPerExecution)
690       Ветка препроцессора — #if DO_ENSURE
692         Записывает в Instances значение Spec.GetAbilityInstances()
693         Перебор — for (UGameplayAbility* Instance : Instances)
695           Вызывает ensureMsgf(Instance->bIsAbilityEnding, TEXT("All instances of %s on %s should have been ended by now. Maybe it was retriggered from OnEndAbility (bad)?"), *GetNameSafe(Spec.Ability), *GetName())
700       Если (IsOwnerActorAuthoritative())
703         Записывает в Spec.RemoveAfterActivation значение true
704         Завершает вызов без значения
707     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS else if (ensureMsgf(Spec.Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::NonInstanced, TEXT("We should never have an instanced Gameplay Ability that is still active by this point. All instances should have EndAbility called just before here.")))
711     Объявляет — constexpr bool bReplicateEndAbility = false;
712     Объявляет — constexpr bool bWasCancelled = false;
713     Вызывает Spec.Ability->EndAbility(Spec.Handle, AbilityActorInfo.Get(), Spec.ActivationInfo, bReplicateEndAbility, bWasCancelled)
715     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
718   Вызывает Spec.Ability->OnRemoveAbility(AbilityActorInfo.Get(), Spec)
725 Если (Spec.GameplayEffectHandle.IsValid())
727   Если (UAbilitySystemComponent* SourceASC = Spec.GameplayEffectHandle.GetOwningAbilitySystemComponent())
729     Объявляет — FActiveGameplayEffect* SourceActiveGE = SourceASC->ActiveGameplayEffects.GetActiveGameplayEffect(Spec.GameplayEffectHandle);
730     Если (ensureMsgf(SourceActiveGE, TEXT("FActiveGameplayEffectHandle::GetOwningAbilitySystemComponent returned an ASC which did not contain the handle")))
732       Вызывает SourceActiveGE->GrantedAbilityHandles.Remove(Spec.Handle)
737 Вызывает Spec.ReplicatedInstances.Empty()
738 Вызывает Spec.NonReplicatedInstances.Empty()
```

<a id="sym-613840"></a>

## UAbilitySystemComponent::UnregisterAbilityTriggers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 741 · function

```
void UAbilitySystemComponent::UnregisterAbilityTriggers(const FGameplayAbilitySpec & Spec,TConstArrayView<FAbilityTriggerData> AbilityTriggers)
```

AST · строки 741–759

```
743 Перебор — for (const FAbilityTriggerData& TriggerData : AbilityTriggers)
745   Объявляет — FGameplayTag EventTag = TriggerData.TriggerTag;
747   Объявляет — TMap<FGameplayTag, TArray<FGameplayAbilitySpecHandle>>& TriggeredAbilityMap = (TriggerData.TriggerSource == EGameplayAbilityTriggerSource::GameplayEvent) ? GameplayEventTriggeredAbilities : OwnedTagTriggeredAbilities;
749   Если (ensureMsgf(TriggeredAbilityMap.Contains(EventTag), TEXT("%s::%s not found in TriggeredAbilityMap while removing, TriggerSource: %d"), *Spec.Ability->GetName(), *EventTag.ToString(), (int32)TriggerData.TriggerSource))
752     Вызывает TriggeredAbilityMap[EventTag].Remove(Spec.Handle)
753     Если (TriggeredAbilityMap[EventTag].Num() == 0)
755       Вызывает TriggeredAbilityMap.Remove(EventTag)
```

<a id="sym-613841"></a>

## UAbilitySystemComponent::CheckForClearedAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 761 · function

```
void UAbilitySystemComponent::CheckForClearedAbilities()
```

AST с фрагментами · строки 761–872

```
763 Перебор — for (auto& Triggered : GameplayEventTriggeredAbilities)
766   Цикл — for (int32 i = 0; i < Triggered.Value.Num(); i++)
768     Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(Triggered.Value[i]);
770     Если (!Spec)
772       Вызывает Triggered.Value.RemoveAt(i)
773       Операция — i--
780 Перебор — for (auto& Triggered : OwnedTagTriggeredAbilities)
782   Объявляет — bool bRemovedTrigger = false;
784   Цикл — for (int32 i = 0; i < Triggered.Value.Num(); i++)
786     Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(Triggered.Value[i]);
788     Если (!Spec)
790       Вызывает Triggered.Value.RemoveAt(i)
791       Операция — i--
792       Записывает в bRemovedTrigger значение true
796   Если (bRemovedTrigger && Triggered.Value.Num() == 0)
799     Объявляет — FOnGameplayEffectTagCountChanged& CountChangedEvent = RegisterGameplayTagEvent(Triggered.Key);
801     Если (CountChangedEvent.IsBoundToObject(this))
803       Вызывает CountChangedEvent.Remove(MonitoredTagChangedDelegateHandle)
810 Цикл — for (int32 i = 0; i < AllReplicatedInstancedAbilities.Num(); i++)
812   Объявляет — UGameplayAbility* Ability = AllReplicatedInstancedAbilities[i];
813   Если (!IsValid(Ability))
815     Если (Ability && IsUsingRegisteredSubObjectList())
817       Вызывает RemoveReplicatedSubObject(Ability)
820     Вызывает AllReplicatedInstancedAbilities.RemoveAt(i)
821     Операция — i--
826 Перебор — for (FActiveGameplayEffect& ActiveGE : &ActiveGameplayEffects)
828   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS for (FGameplayAbilitySpecDef& AbilitySpec : ActiveGE.Spec.GrantedAbilitySpecs)
830   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { if (AbilitySpec.AssignedHandle.IsValid() && FindAbilitySpecFromHandle(AbilitySpec.AssignedHandle) == nullptr) { bool bIsPendingAdd = false; for (const FAbilityListLockActiveChange* ActiveChange : AbilityListLockActiveChanges) { for (const FGameplayAbilitySpec& PendingSpec : ActiveChange->Adds) { if (PendingSpec.Handle == AbilitySpec.AssignedHandle) { bIsPendingAdd = true; break; } } if (bIsPendingAdd) { break; } } for (const FGameplayAbilitySpec& PendingSpec : AbilityPendingAdds) { if (PendingSpec.Handle == AbilitySpec.AssignedHandle) { bIsPendingAdd = true; break; } } if (bIsPendingAdd) { ABILITY_LOG(Verbose, TEXT("Skipped clearing AssignedHandle %s from GE %s / %s, as it is pending being added."), *AbilitySpec.AssignedHandle.ToString(), *ActiveGE.GetDebugString(), *ActiveGE.Handle.ToString()); continue; } ABILITY_LOG(Verbose, TEXT("::CheckForClearedAbilities is clearing AssignedHandle %s from GE %s / %s"), *AbilitySpec.AssignedHandle.ToString(), *ActiveGE.GetDebugString(), *ActiveGE.Handle.ToString() ); AbilitySpec.AssignedHandle = FGameplayAbilitySpecHandle(); } }
```

<a id="sym-613842"></a>

## UAbilitySystemComponent::IncrementAbilityListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 874 · function

```
void UAbilitySystemComponent::IncrementAbilityListLock()
```

AST · строки 874–877

```
876 Операция — AbilityScopeLockCount++
```

<a id="sym-613843"></a>

## UAbilitySystemComponent::DecrementAbilityListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 878 · function

```
void UAbilitySystemComponent::DecrementAbilityListLock()
```

AST · строки 878–921

```
880 Если (--AbilityScopeLockCount == 0)
882   Если (bAbilityPendingClearAll)
884     Вызывает ClearAllAbilities()
890     Если (AbilityPendingAdds.Num() > 0)
892       Вызывает ABILITY_LOG(Warning, TEXT("GiveAbility and ClearAllAbilities were both called within an ability scope lock. Prioritizing clear all abilities by ignoring pending adds."))
893       Вызывает AbilityPendingAdds.Reset()
897     Вызывает AbilityPendingRemoves.Reset()
899   Иначе
899     Если (AbilityPendingAdds.Num() > 0 || AbilityPendingRemoves.Num() > 0)
901       Объявляет — FAbilityListLockActiveChange ActiveChange(*this, AbilityPendingAdds, AbilityPendingRemoves);
903       Перебор — for (FGameplayAbilitySpec& Spec : ActiveChange.Adds)
905         Если (Spec.bActivateOnce)
907           Вызывает GiveAbilityAndActivateOnce(Spec, Spec.GameplayEventData.Get())
909         Иначе
911           Вызывает GiveAbility(Spec)
915       Перебор — for (FGameplayAbilitySpecHandle& Handle : ActiveChange.Removes)
917         Вызывает ClearAbility(Handle)
```

<a id="sym-613844"></a>

## UAbilitySystemComponent::FindAbilitySpecFromHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 923 · function

```
FGameplayAbilitySpec * UAbilitySystemComponent::FindAbilitySpecFromHandle(FGameplayAbilitySpecHandle Handle,EConsiderPending ConsiderPending) const
```

AST · строки 923–950

```
925 Вызывает SCOPE_CYCLE_COUNTER(STAT_FindAbilitySpecFromHandle)
927 Перебор — for (const FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
929   Если (Spec.Handle == Handle)
931     Если (!Spec.PendingRemove || EnumHasAnyFlags(ConsiderPending, EConsiderPending::PendingRemove))
933       Возвращает const_cast<FGameplayAbilitySpec*>(&Spec)
938 Если (EnumHasAnyFlags(ConsiderPending, EConsiderPending::PendingAdd))
940   Перебор — for (const FGameplayAbilitySpec& Spec : AbilityPendingAdds)
942     Если (!Spec.PendingRemove || EnumHasAnyFlags(ConsiderPending, EConsiderPending::PendingRemove))
944       Возвращает const_cast<FGameplayAbilitySpec*>(&Spec)
949 Возвращает nullptr
```

<a id="sym-613845"></a>

## UAbilitySystemComponent::FindAbilitySpecsFromGEHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 952 · function

```
TArray<const FGameplayAbilitySpec * > UAbilitySystemComponent::FindAbilitySpecsFromGEHandle(const FScopedAbilityListLock &,FActiveGameplayEffectHandle ActiveGEHandle,EConsiderPending ConsiderPending) const
```

AST · строки 952–985

```
954 Объявляет — TArray<const FGameplayAbilitySpec*> ReturnValue;
956 Если (!ensureMsgf(IsOwnerActorAuthoritative(), TEXT("%hs is only valid on authority as FGameplayAbilitySpec::GameplayEffectHandle is not replicated and ability granting only happens on the server"), __func__))
958   Возвращает ReturnValue
961 Объявляет — auto GatherGAsByGEHandle = [ActiveGEHandle, ConsiderPending, &ReturnValue](const TArrayView<const FGameplayAbilitySpec> AbilitiesToConsider) { for (const FGameplayAbilitySpec& GASpec : AbilitiesToConsider) { if (GASpec.GameplayEffectHandle == ActiveGEHandle) { if (!GASpec.PendingRemove || EnumHasAnyFlags(ConsiderPending, EConsiderPending::PendingRemove)) { ReturnValue.Emplace(&GASpec); } } } };
976 Вызывает GatherGAsByGEHandle(GetActivatableAbilities())
979 Если (EnumHasAnyFlags(ConsiderPending,EConsiderPending::PendingAdd))
981   Вызывает GatherGAsByGEHandle(AbilityPendingAdds)
984 Возвращает ReturnValue
```

<a id="sym-613846"></a>

## UAbilitySystemComponent::FindAbilitySpecsFromGEHandle::__anon4d5829090102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 962 · function

```
UAbilitySystemComponent::FindAbilitySpecsFromGEHandle::__anon4d5829090102(const TArrayView<const FGameplayAbilitySpec> AbilitiesToConsider)
```

Лямбда AST · строки 962–973

```
961 Захват лямбды — [ActiveGEHandle, ConsiderPending, &ReturnValue]
963 Перебор — for (const FGameplayAbilitySpec& GASpec : AbilitiesToConsider)
965   Если (GASpec.GameplayEffectHandle == ActiveGEHandle)
967     Если (!GASpec.PendingRemove || EnumHasAnyFlags(ConsiderPending, EConsiderPending::PendingRemove))
969       Вызывает ReturnValue.Emplace(&GASpec)
```

<a id="sym-613847"></a>

## UAbilitySystemComponent::FindAbilitySpecFromClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 988 · function

```
FGameplayAbilitySpec * UAbilitySystemComponent::FindAbilitySpecFromClass(TSubclassOf<UGameplayAbility> InAbilityClass) const
```

AST · строки 988–1006

```
990 Вызывает SCOPE_CYCLE_COUNTER(STAT_FindAbilitySpecFromHandle)
992 Перебор — for (const FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
994   Если (Spec.Ability == nullptr)
996     Переходит к следующей итерации — continue;
999   Если (Spec.Ability->GetClass() == InAbilityClass)
1001     Возвращает const_cast<FGameplayAbilitySpec*>(&Spec)
1005 Возвращает nullptr
```

<a id="sym-613848"></a>

## UAbilitySystemComponent::MarkAbilitySpecDirty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1008 · function

```
void UAbilitySystemComponent::MarkAbilitySpecDirty(FGameplayAbilitySpec & Spec,bool WasAddOrRemove)
```

AST · строки 1008–1024

```
1010 Если (IsOwnerActorAuthoritative())
1013   Если (!(Spec.Ability && Spec.Ability->NetExecutionPolicy == EGameplayAbilityNetExecutionPolicy::ServerOnly && !WasAddOrRemove))
1015     Вызывает ActivatableAbilities.MarkItemDirty(Spec)
1017   Вызывает AbilitySpecDirtiedCallbacks.Broadcast(Spec)
1019 Иначе
1022   Вызывает ActivatableAbilities.MarkArrayDirty()
```

<a id="sym-613849"></a>

## UAbilitySystemComponent::FindAbilitySpecFromInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1026 · function

```
FGameplayAbilitySpec * UAbilitySystemComponent::FindAbilitySpecFromInputID(int32 InputID) const
```

AST · строки 1026–1039

```
1028 Если (InputID != INDEX_NONE)
1030   Перебор — for (const FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
1032     Если (Spec.InputID == InputID)
1034       Возвращает const_cast<FGameplayAbilitySpec*>(&Spec)
1038 Возвращает nullptr
```

<a id="sym-613850"></a>

## UAbilitySystemComponent::FindAllAbilitySpecsFromInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1041 · function

```
void UAbilitySystemComponent::FindAllAbilitySpecsFromInputID(int32 InputID,TArray<const FGameplayAbilitySpec * > & OutAbilitySpecs) const
```

AST · строки 1041–1056

```
1044 Если (InputID != INDEX_NONE)
1047   Перебор — for (const FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
1050     Если (Spec.InputID == InputID)
1052       Вызывает OutAbilitySpecs.Add(&Spec)
```

<a id="sym-613851"></a>

## UAbilitySystemComponent::BuildAbilitySpecFromClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1058 · function

```
FGameplayAbilitySpec UAbilitySystemComponent::BuildAbilitySpecFromClass(TSubclassOf<UGameplayAbility> AbilityClass,int32 Level,int32 InputID)
```

AST · строки 1058–1075

```
1061 Если (!ensure(AbilityClass))
1063   Вызывает ABILITY_LOG(Error, TEXT("BuildAbilitySpecFromClass called with an invalid Ability Class."))
1065   Возвращает FGameplayAbilitySpec()
1069 Объявляет — UGameplayAbility* AbilityCDO = AbilityClass->GetDefaultObject<UGameplayAbility>();
1074 Возвращает FGameplayAbilitySpec(AbilityClass, Level, InputID)
```

<a id="sym-613852"></a>

## UAbilitySystemComponent::GetAllAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1077 · function

```
void UAbilitySystemComponent::GetAllAbilities(OUT TArray<FGameplayAbilitySpecHandle> & OutAbilityHandles) const
```

AST · строки 1077–1089

```
1080 Вызывает OutAbilityHandles.Empty(ActivatableAbilities.Items.Num())
1084 Перебор — for (const FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
1087   Вызывает OutAbilityHandles.Add(Spec.Handle)
```

<a id="sym-613853"></a>

## UAbilitySystemComponent::FindAllAbilitiesWithTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1091 · function

```
void UAbilitySystemComponent::FindAllAbilitiesWithTags(OUT TArray<FGameplayAbilitySpecHandle> & OutAbilityHandles,FGameplayTagContainer Tags,bool bExactMatch) const
```

AST · строки 1091–1138

```
1094 Вызывает OutAbilityHandles.Empty()
1097 Перебор — for (const FGameplayAbilitySpec& CurrentSpec : ActivatableAbilities.Items)
1099   Если (!CurrentSpec.Ability)
1101     Переходит к следующей итерации — continue;
1105   Объявляет — UGameplayAbility* AbilityInstance = CurrentSpec.GetPrimaryInstance();
1108   Если (!AbilityInstance)
1110     Записывает в AbilityInstance значение CurrentSpec.Ability
1114   Если (IsValid(AbilityInstance))
1117     Если (bExactMatch)
1120       Если (AbilityInstance->GetAssetTags().HasAll(Tags))
1123         Вызывает OutAbilityHandles.Add(CurrentSpec.Handle)
1126     Иначе
1130       Если (AbilityInstance->GetAssetTags().HasAny(Tags))
1133         Вызывает OutAbilityHandles.Add(CurrentSpec.Handle)
```

<a id="sym-613854"></a>

## UAbilitySystemComponent::FindAllAbilitiesMatchingQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1140 · function

```
void UAbilitySystemComponent::FindAllAbilitiesMatchingQuery(OUT TArray<FGameplayAbilitySpecHandle> & OutAbilityHandles,FGameplayTagQuery Query) const
```

AST · строки 1140–1167

```
1143 Вызывает OutAbilityHandles.Empty()
1146 Перебор — for (const FGameplayAbilitySpec& CurrentSpec : ActivatableAbilities.Items)
1149   Объявляет — UGameplayAbility* AbilityInstance = CurrentSpec.GetPrimaryInstance();
1152   Если (!AbilityInstance)
1154     Записывает в AbilityInstance значение CurrentSpec.Ability
1158   Если (IsValid(AbilityInstance))
1160     Если (AbilityInstance->GetAssetTags().MatchesQuery(Query))
1163       Вызывает OutAbilityHandles.Add(CurrentSpec.Handle)
```

<a id="sym-613855"></a>

## UAbilitySystemComponent::FindAllAbilitiesWithInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1169 · function

```
void UAbilitySystemComponent::FindAllAbilitiesWithInputID(OUT TArray<FGameplayAbilitySpecHandle> & OutAbilityHandles,int32 InputID) const
```

AST · строки 1169–1183

```
1172 Вызывает OutAbilityHandles.Empty()
1175 Объявляет — TArray<const FGameplayAbilitySpec*> MatchingSpecs;
1176 Вызывает FindAllAbilitySpecsFromInputID(InputID, MatchingSpecs)
1179 Перебор — for (const FGameplayAbilitySpec* CurrentSpec : MatchingSpecs)
1181   Вызывает OutAbilityHandles.Add(CurrentSpec->Handle)
```

<a id="sym-613856"></a>

## UAbilitySystemComponent::GetEffectContextFromActiveGEHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1185 · function

```
FGameplayEffectContextHandle UAbilitySystemComponent::GetEffectContextFromActiveGEHandle(FActiveGameplayEffectHandle Handle)
```

AST · строки 1185–1194

```
1187 Объявляет — FActiveGameplayEffect* ActiveGE = ActiveGameplayEffects.GetActiveGameplayEffect(Handle);
1188 Если (ActiveGE)
1190   Возвращает ActiveGE->Spec.GetEffectContext()
1193 Возвращает FGameplayEffectContextHandle()
```

<a id="sym-613857"></a>

## UAbilitySystemComponent::CreateNewInstanceOfAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1196 · function

```
UGameplayAbility * UAbilitySystemComponent::CreateNewInstanceOfAbility(FGameplayAbilitySpec & Spec,const UGameplayAbility * Ability)
```

AST · строки 1196–1223

```
1198 Вызывает check(Ability)
1199 Вызывает check(Ability->HasAllFlags(RF_ClassDefaultObject))
1201 Объявляет — AActor* Owner = GetOwner();
1202 Вызывает check(Owner)
1204 Объявляет — UGameplayAbility * AbilityInstance = NewObject<UGameplayAbility>(Owner, Ability->GetClass());
1205 Вызывает check(AbilityInstance)
1207 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1208   Вызывает UE_LOGF(LogAbilitySystem, Verbose, "%s: %ls (%ls)", __FUNCTION__, *GetNameSafe(AbilityInstance), *FRemoteObjectId(AbilityInstance).ToString())
1212 Если (AbilityInstance->GetReplicationPolicy() != EGameplayAbilityReplicationPolicy::ReplicateNo)
1214   Вызывает Spec.ReplicatedInstances.Add(AbilityInstance)
1215   Вызывает AddReplicatedInstancedAbility(AbilityInstance)
1217 Иначе
1219   Вызывает Spec.NonReplicatedInstances.Add(AbilityInstance)
1222 Возвращает AbilityInstance
```

<a id="sym-613858"></a>

## UAbilitySystemComponent::NotifyAbilityEnded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1225 · function

```
void UAbilitySystemComponent::NotifyAbilityEnded(FGameplayAbilitySpecHandle Handle,UGameplayAbility * Ability,bool bWasCancelled)
```

AST · строки 1225–1297

```
1227 Вызывает check(Ability)
1228 Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(Handle);
1229 Если (Spec == nullptr)
1232   Завершает вызов без значения
1235 Вызывает UE_LOGF(LogAbilitySystem, Log, "%ls: Ended [%ls] %ls. Level: %d. WasCancelled: %d.", *GetNameSafe(GetOwner()), *Handle.ToString(), Spec->GetPrimaryInstance() ? *Spec->GetPrimaryInstance()->GetName() : *Ability->GetName(), Spec->Level, bWasCancelled)
1236 Вызывает UE_VLOG(GetOwner(), VLogAbilitySystem, Log, TEXT("Ended [%s] %s. Level: %d. WasCancelled: %d."), *Handle.ToString(), Spec->GetPrimaryInstance() ? *Spec->GetPrimaryInstance()->GetName() : *Ability->GetName(), Spec->Level, bWasCancelled)
1238 Объявляет — ENetRole OwnerRole = GetOwnerRole();
1241 Если (LocalAnimMontageInfo.AnimatingAbility.Get() == Ability)
1243   Вызывает ClearAnimatingAbility(Ability)
1247 Если (ensureMsgf(Spec->ActiveCount > 0, TEXT("NotifyAbilityEnded called when the Spec->ActiveCount <= 0 for ability %s"), *Ability->GetName()))
1249   Операция — Spec->ActiveCount--
1253 Вызывает AbilityEndedCallbacks.Broadcast(Ability)
1254 Вызывает OnAbilityEnded.Broadcast(FAbilityEndedData(Ability, Handle, false, bWasCancelled))
1257 Записывает в Spec значение FindAbilitySpecFromHandle(Handle)
1258 Если (!Spec)
1260   Вызывает ABILITY_LOG(Error, TEXT("%hs(%s): %s lost its active handle halfway through the function."), __func__, *GetNameSafe(Ability), *Handle.ToString())
1261   Завершает вызов без значения
1265 Если (Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::InstancedPerExecution)
1267   Вызывает check(Ability->HasAnyFlags(RF_ClassDefaultObject) == false)
1269   Если (Ability->GetReplicationPolicy() != EGameplayAbilityReplicationPolicy::ReplicateNo)
1271     Если (OwnerRole == ROLE_Authority)
1273       Вызывает Spec->ReplicatedInstances.Remove(Ability)
1274       Вызывает RemoveReplicatedInstancedAbility(Ability)
1277   Иначе
1279     Вызывает Spec->NonReplicatedInstances.Remove(Ability)
1282   Вызывает MarkAbilityAsGarbage(Ability)
1285 Если (OwnerRole == ROLE_Authority)
1287   Если (Spec->RemoveAfterActivation && !Spec->IsActive())
1290     Вызывает ClearAbility(Handle)
1292   Иначе
1294     Вызывает MarkAbilitySpecDirty(*Spec)
```

<a id="sym-613859"></a>

## UAbilitySystemComponent::ClearAbilityReplicatedDataCache

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1299 · function

```
void UAbilitySystemComponent::ClearAbilityReplicatedDataCache(FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActivationInfo & ActivationInfo)
```

AST · строки 1299–1302

```
1301 Вызывает AbilityTargetDataMap.Remove( FGameplayAbilitySpecHandleAndPredictionKey(Handle, ActivationInfo.GetActivationPredictionKey()) )
```

<a id="sym-613860"></a>

## UAbilitySystemComponent::CancelAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1304 · function

```
void UAbilitySystemComponent::CancelAbility(UGameplayAbility * Ability)
```

AST · строки 1304–1314

```
1306 Вызывает ABILITYLIST_SCOPE_LOCK()
1307 Перебор — for (FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
1309   Если (Spec.Ability == Ability)
1311     Вызывает CancelAbilitySpec(Spec, nullptr)
```

<a id="sym-613861"></a>

## UAbilitySystemComponent::CancelAbilityHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1316 · function

```
void UAbilitySystemComponent::CancelAbilityHandle(const FGameplayAbilitySpecHandle & AbilityHandle)
```

AST · строки 1316–1327

```
1318 Вызывает ABILITYLIST_SCOPE_LOCK()
1319 Перебор — for (FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
1321   Если (Spec.Handle == AbilityHandle)
1323     Вызывает CancelAbilitySpec(Spec, nullptr)
1324     Завершает вызов без значения
```

<a id="sym-613862"></a>

## UAbilitySystemComponent::CancelAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1329 · function

```
void UAbilitySystemComponent::CancelAbilities(const FGameplayTagContainer * WithTags,const FGameplayTagContainer * WithoutTags,UGameplayAbility * Ignore)
```

AST · строки 1329–1348

```
1331 Вызывает ABILITYLIST_SCOPE_LOCK()
1332 Перебор — for (FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
1334   Если (!Spec.IsActive() || Spec.Ability == nullptr)
1336     Переходит к следующей итерации — continue;
1339   Объявляет — const FGameplayTagContainer& AbilityTags = Spec.Ability->GetAssetTags();
1340   Объявляет — bool WithTagPass = (!WithTags || AbilityTags.HasAny(*WithTags));
1341   Объявляет — bool WithoutTagPass = (!WithoutTags || !AbilityTags.HasAny(*WithoutTags));
1343   Если (WithTagPass && WithoutTagPass)
1345     Вызывает CancelAbilitySpec(Spec, Ignore)
```

<a id="sym-613863"></a>

## UAbilitySystemComponent::CancelAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1350 · function

```
void UAbilitySystemComponent::CancelAbilitySpec(FGameplayAbilitySpec & Spec,UGameplayAbility * Ignore)
```

AST · строки 1350–1372

```
1352 Объявляет — FGameplayAbilityActorInfo* ActorInfo = AbilityActorInfo.Get();
1354 Если (Spec.Ability->GetInstancingPolicy() != EGameplayAbilityInstancingPolicy::NonInstanced)
1357   Объявляет — TArray<UGameplayAbility*> AbilitiesToCancel = Spec.GetAbilityInstances();
1358   Перебор — for (UGameplayAbility* InstanceAbility : AbilitiesToCancel)
1360     Если (InstanceAbility && Ignore != InstanceAbility)
1362       Вызывает InstanceAbility->CancelAbility(Spec.Handle, ActorInfo, InstanceAbility->GetCurrentActivationInfoRef(), !bDestroyActiveStateInitiated)
1366 Иначе
1369   Вызывает Spec.Ability->CancelAbility(Spec.Handle, ActorInfo, FGameplayAbilityActivationInfo(), !bDestroyActiveStateInitiated)
1371 Вызывает MarkAbilitySpecDirty(Spec)
```

<a id="sym-613864"></a>

## UAbilitySystemComponent::CancelAllAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1374 · function

```
void UAbilitySystemComponent::CancelAllAbilities(UGameplayAbility * Ignore)
```

AST · строки 1374–1384

```
1376 Вызывает ABILITYLIST_SCOPE_LOCK()
1377 Перебор — for (FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
1379   Если (Spec.IsActive())
1381     Вызывает CancelAbilitySpec(Spec, Ignore)
```

<a id="sym-613865"></a>

## UAbilitySystemComponent::DestroyActiveState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1386 · function

```
void UAbilitySystemComponent::DestroyActiveState()
```

AST · строки 1386–1429

```
1389 Если (!bDestroyActiveStateInitiated && ((GetFlags() & RF_BeginDestroyed) == 0))
1392   Записывает в bDestroyActiveStateInitiated значение true
1395   Объявляет — FGameplayAbilityActorInfo* ActorInfo = AbilityActorInfo.Get();
1399   Если (ActorInfo && ActorInfo->OwnerActor.IsValid(true) && ActorInfo->AbilitySystemComponent.IsValid(true))
1401     Вызывает CancelAbilities()
1404   Если (IsOwnerActorAuthoritative())
1408     Вызывает ClearAllAbilities()
1410   Иначе
1416     Перебор — for (FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
1418       Объявляет — TArray<UGameplayAbility*> AbilitiesToCancel = Spec.GetAbilityInstances();
1419       Перебор — for (UGameplayAbility* InstanceAbility : AbilitiesToCancel)
1421         Вызывает MarkAbilityAsGarbage(InstanceAbility)
1424       Вызывает Spec.ReplicatedInstances.Empty()
1425       Вызывает Spec.NonReplicatedInstances.Empty()
```

<a id="sym-613866"></a>

## UAbilitySystemComponent::ApplyAbilityBlockAndCancelTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1431 · function

```
void UAbilitySystemComponent::ApplyAbilityBlockAndCancelTags(const FGameplayTagContainer & AbilityTags,UGameplayAbility * RequestingAbility,bool bEnableBlockTags,const FGameplayTagContainer & BlockTags,bool bExecuteCancelTags,const FGameplayTagContainer & CancelTags)
```

AST · строки 1431–1446

```
1433 Если (bEnableBlockTags)
1435   Вызывает BlockAbilitiesWithTags(BlockTags)
1437 Иначе
1439   Вызывает UnBlockAbilitiesWithTags(BlockTags)
1442 Если (bExecuteCancelTags)
1444   Вызывает CancelAbilities(&CancelTags, nullptr, RequestingAbility)
```

<a id="sym-613867"></a>

## UAbilitySystemComponent::AreAbilityTagsBlocked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1448 · function

```
bool UAbilitySystemComponent::AreAbilityTagsBlocked(const FGameplayTagContainer & Tags) const
```

AST · строки 1448–1452

```
1451 Возвращает Tags.HasAny(BlockedAbilityTags.GetExplicitGameplayTags())
```

<a id="sym-613868"></a>

## UAbilitySystemComponent::BlockAbilitiesWithTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1454 · function

```
void UAbilitySystemComponent::BlockAbilitiesWithTags(const FGameplayTagContainer & Tags)
```

Передаёт управление BlockedAbilityTags.UpdateTagCount с аргументами Tags, 1. Сам вызов записан как отдельная инструкция.

AST · строки 1454–1457

```
1456 Вызывает BlockedAbilityTags.UpdateTagCount(Tags, 1)
```

<a id="sym-613869"></a>

## UAbilitySystemComponent::UnBlockAbilitiesWithTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1459 · function

```
void UAbilitySystemComponent::UnBlockAbilitiesWithTags(const FGameplayTagContainer & Tags)
```

Передаёт управление BlockedAbilityTags.UpdateTagCount с аргументами Tags, -1. Сам вызов записан как отдельная инструкция.

AST · строки 1459–1462

```
1461 Вызывает BlockedAbilityTags.UpdateTagCount(Tags, -1)
```

<a id="sym-613870"></a>

## UAbilitySystemComponent::BlockAbilityByInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1464 · function

```
void UAbilitySystemComponent::BlockAbilityByInputID(int32 InputID)
```

AST · строки 1464–1471

```
1466 Объявляет — const TArray<uint8>& ConstBlockedAbilityBindings = GetBlockedAbilityBindings();
1467 Если (InputID >= 0 && InputID < ConstBlockedAbilityBindings.Num())
1469   Операция — ++GetBlockedAbilityBindings_Mutable()[InputID]
```

<a id="sym-613871"></a>

## UAbilitySystemComponent::UnBlockAbilityByInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1473 · function

```
void UAbilitySystemComponent::UnBlockAbilityByInputID(int32 InputID)
```

AST · строки 1473–1480

```
1475 Объявляет — const TArray<uint8>& ConstBlockedAbilityBindings = GetBlockedAbilityBindings();
1476 Если (InputID >= 0 && InputID < ConstBlockedAbilityBindings.Num() && ConstBlockedAbilityBindings[InputID] > 0)
1478   Операция — --GetBlockedAbilityBindings_Mutable()[InputID]
```

<a id="sym-613872"></a>

## UAbilitySystemComponent::OnRep_ActivateAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1492 · function

```
void UAbilitySystemComponent::OnRep_ActivateAbilities()
```

AST · строки 1492–1538

```
1494 Перебор — for (FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
1496   Объявляет — const UGameplayAbility* SpecAbility = Spec.Ability;
1497   Если (!SpecAbility)
1500     Вызывает GetWorld()->GetTimerManager().SetTimer(OnRep_ActivateAbilitiesTimerHandle, this, &UAbilitySystemComponent::OnRep_ActivateAbilities, 0.5)
1501     Завершает вызов без значения
1505 Вызывает CheckForClearedAbilities()
1508 Объявляет — TArray<FPendingAbilityInfo> PendingCopy = PendingServerActivatedAbilities;
1509 Вызывает PendingServerActivatedAbilities.Empty()
1512 Перебор — for (const FPendingAbilityInfo& PendingAbilityInfo : PendingCopy)
1514   Если (PendingAbilityInfo.bPartiallyActivated)
1516     Вызывает ClientActivateAbilitySucceedWithEventData_Implementation(PendingAbilityInfo.Handle, PendingAbilityInfo.PredictionKey, PendingAbilityInfo.TriggerEventData)
1518   Иначе
1520     Вызывает ClientTryActivateAbility(PendingAbilityInfo.Handle)
1524   Если (!PendingServerActivatedAbilities.IsEmpty())
1526     Объявляет — const bool bIsSame = (PendingServerActivatedAbilities[0] == PendingAbilityInfo);
1527     Объявляет — const bool bHasNewItem = !bIsSame || (PendingServerActivatedAbilities.Num() > 1);
1528     Вызывает UE_CLOGF(bIsSame, LogAbilitySystem, Warning, "Failed to execute Pending Ability %ls (Handle %ls) because it was not replicated in time for second-chance activation (it will be ignored)", *PendingAbilityInfo.PredictionKey.ToString(), *PendingAbilityInfo.Handle.ToString())
1529     Вызывает UE_CLOGF(bHasNewItem, LogAbilitySystem, Warning, "New Pending Ability added during existing execution of %ls (Handle %ls). New ability will be ignored.", *PendingAbilityInfo.PredictionKey.ToString(), *PendingAbilityInfo.Handle.ToString())
1532     Вызывает PendingServerActivatedAbilities.Empty()
1537 Вызывает PendingServerActivatedAbilities.Empty()
```

<a id="sym-613873"></a>

## UAbilitySystemComponent::GetActivatableGameplayAbilitySpecsByAllMatchingTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1540 · function

```
void UAbilitySystemComponent::GetActivatableGameplayAbilitySpecsByAllMatchingTags(const FGameplayTagContainer & GameplayTagContainer,TArray<struct FGameplayAbilitySpec * > & MatchingGameplayAbilities,bool bOnlyAbilitiesThatSatisfyTagRequirements) const
```

AST · строки 1540–1560

```
1542 Если (!GameplayTagContainer.IsValid())
1544   Завершает вызов без значения
1547 Перебор — for (const FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
1549   Если (Spec.Ability && Spec.Ability->GetAssetTags().HasAll(GameplayTagContainer))
1554     Если (!bOnlyAbilitiesThatSatisfyTagRequirements || Spec.Ability->DoesAbilitySatisfyTagRequirements(*this))
1556       Вызывает MatchingGameplayAbilities.Add(const_cast<FGameplayAbilitySpec*>(&Spec))
```

<a id="sym-613874"></a>

## UAbilitySystemComponent::TryActivateAbilitiesByTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1562 · function

```
bool UAbilitySystemComponent::TryActivateAbilitiesByTag(const FGameplayTagContainer & GameplayTagContainer,bool bAllowRemoteActivation)
```

AST · строки 1562–1584

```
1564 Объявляет — TArray<FGameplayAbilitySpec*> AbilitiesToActivatePtrs;
1565 Вызывает GetActivatableGameplayAbilitySpecsByAllMatchingTags(GameplayTagContainer, AbilitiesToActivatePtrs)
1566 Если (AbilitiesToActivatePtrs.Num() < 1)
1568   Возвращает false
1572 Объявляет — TArray<FGameplayAbilitySpec> AbilitiesToActivate;
1573 Вызывает AbilitiesToActivate.Reserve(AbilitiesToActivatePtrs.Num())
1574 Вызывает Algo::Transform(AbilitiesToActivatePtrs, AbilitiesToActivate, [](FGameplayAbilitySpec* SpecPtr) { return *SpecPtr; })
1576 Объявляет — bool bSuccess = false;
1577 Перебор — for (const FGameplayAbilitySpec& GameplayAbilitySpec : AbilitiesToActivate)
1579   Вызывает ensure(IsValid(GameplayAbilitySpec.Ability))
1580   Обновляет bSuccess операцией |= с TryActivateAbility(GameplayAbilitySpec.Handle, bAllowRemoteActivation)
1583 Возвращает bSuccess
```

<a id="sym-613875"></a>

## UAbilitySystemComponent::TryActivateAbilitiesByTag::__anon4d5829090202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1574 · function

```
UAbilitySystemComponent::TryActivateAbilitiesByTag::__anon4d5829090202(FGameplayAbilitySpec* SpecPtr)
```

Лямбда AST · строки 1574–1574

```
1574 Захват лямбды — []
1574 Возвращает *SpecPtr
```

<a id="sym-613876"></a>

## UAbilitySystemComponent::TryActivateAbilityByClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1586 · function

```
bool UAbilitySystemComponent::TryActivateAbilityByClass(TSubclassOf<UGameplayAbility> InAbilityToActivate,bool bAllowRemoteActivation)
```

AST · строки 1586–1602

```
1588 Объявляет — bool bSuccess = false;
1590 Объявляет — const UGameplayAbility* const InAbilityCDO = InAbilityToActivate.GetDefaultObject();
1592 Перебор — for (const FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
1594   Если (Spec.Ability == InAbilityCDO)
1596     Обновляет bSuccess операцией |= с TryActivateAbility(Spec.Handle, bAllowRemoteActivation)
1597     Выходит из ближайшего цикла или switch — break;
1601 Возвращает bSuccess
```

<a id="sym-613877"></a>

## UAbilitySystemComponent::TryActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1604 · function

```
bool UAbilitySystemComponent::TryActivateAbility(FGameplayAbilitySpecHandle AbilityToActivate,bool bAllowRemoteActivation)
```

AST · строки 1604–1683

```
1606 Объявляет — FGameplayTagContainer FailureTags;
1607 Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(AbilityToActivate);
1608 Если (!Spec)
1610   Вызывает ABILITY_LOG(Warning, TEXT("TryActivateAbility called with invalid Handle"))
1611   Возвращает false
1615 Если (Spec->PendingRemove || Spec->RemoveAfterActivation)
1617   Возвращает false
1620 Объявляет — UGameplayAbility* Ability = Spec->Ability;
1622 Если (!Ability)
1624   Вызывает ABILITY_LOG(Warning, TEXT("TryActivateAbility called with invalid Ability"))
1625   Возвращает false
1628 Объявляет — const FGameplayAbilityActorInfo* ActorInfo = AbilityActorInfo.Get();
1631 Если (ActorInfo == nullptr || !ActorInfo->OwnerActor.IsValid() || !ActorInfo->AvatarActor.IsValid())
1633   Возвращает false
1637 Объявляет — const ENetRole NetMode = ActorInfo->AvatarActor->GetLocalRole();
1640 Если (NetMode == ROLE_SimulatedProxy)
1642   Возвращает false
1645 Объявляет — bool bIsLocal = AbilityActorInfo->IsLocallyControlled();
1648 Если (!bIsLocal && (Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::LocalOnly || Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::LocalPredicted))
1650   Если (bAllowRemoteActivation)
1652     Вызывает ClientTryActivateAbility(AbilityToActivate)
1653     Возвращает true
1656   Вызывает ABILITY_LOG(Log, TEXT("Can't activate LocalOnly or LocalPredicted ability %s when not local."), *Ability->GetName())
1657   Возвращает false
1660 Если (NetMode != ROLE_Authority && (Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::ServerOnly || Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::ServerInitiated))
1662   Если (bAllowRemoteActivation)
1664     Объявляет — FScopedCanActivateAbilityLogEnabler LogEnabler;
1665     Если (Ability->CanActivateAbility(AbilityToActivate, ActorInfo, nullptr, nullptr, &FailureTags))
1668       Вызывает CallServerTryActivateAbility(AbilityToActivate, Spec->InputPressed, FPredictionKey())
1669       Возвращает true
1671     Иначе
1673       Вызывает NotifyAbilityFailed(AbilityToActivate, Ability, FailureTags)
1674       Возвращает false
1678   Вызывает ABILITY_LOG(Log, TEXT("Can't activate ServerOnly or ServerInitiated ability %s when not the server."), *Ability->GetName())
1679   Возвращает false
1682 Возвращает InternalTryActivateAbility(AbilityToActivate)
```

<a id="sym-613878"></a>

## UAbilitySystemComponent::IsAbilityInputBlocked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1685 · function

```
bool UAbilitySystemComponent::IsAbilityInputBlocked(int32 InputID) const
```

AST · строки 1685–1695

```
1688 Объявляет — const TArray<uint8>& ConstBlockedAbilityBindings = GetBlockedAbilityBindings();
1689 Если (InputID >= 0 && InputID < ConstBlockedAbilityBindings.Num() && ConstBlockedAbilityBindings[InputID] > 0)
1691   Возвращает true
1694 Возвращает false
```

<a id="sym-613879"></a>

## UAbilitySystemComponent::InternalTryActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1704 · function

```
bool UAbilitySystemComponent::InternalTryActivateAbility(FGameplayAbilitySpecHandle Handle,FPredictionKey InPredictionKey,UGameplayAbility ** OutInstancedAbility,FOnGameplayAbilityEnded::FDelegate * OnGameplayAbilityEndedDelegate,const FGameplayEventData * TriggerEventData)
```

AST с фрагментами · строки 1704–1994

```
1706 Объявляет — const FGameplayTag& NetworkFailTag = UAbilitySystemGlobals::Get().ActivateFailNetworkingTag;
1708 Вызывает InternalTryActivateAbilityFailureTags.Reset()
1710 Если (Handle.IsValid() == false)
1712   Вызывает ABILITY_LOG(Warning, TEXT("InternalTryActivateAbility called with invalid Handle! ASC: %s. AvatarActor: %s"), *GetPathName(), *GetNameSafe(GetAvatarActor_Direct()))
1713   Возвращает false
1716 Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(Handle);
1717 Если (!Spec)
1719   Вызывает ABILITY_LOG(Warning, TEXT("InternalTryActivateAbility called with a valid handle but no matching ability was found. Handle: %s ASC: %s. AvatarActor: %s"), *Handle.ToString(), *GetPathName(), *GetNameSafe(GetAvatarActor_Direct()))
1720   Возвращает false
1724 Вызывает ABILITYLIST_SCOPE_LOCK()
1726 Объявляет — const FGameplayAbilityActorInfo* ActorInfo = AbilityActorInfo.Get();
1729 Если (ActorInfo == nullptr || !ActorInfo->OwnerActor.IsValid() || !ActorInfo->AvatarActor.IsValid())
1731   Возвращает false
1735 Объявляет — ENetRole NetMode = ROLE_SimulatedProxy;
1738 Если (APlayerController* PC = ActorInfo->PlayerController.Get())
1740   Записывает в NetMode значение PC->GetLocalRole()
1743 Иначе
1743   Если (AActor* LocalAvatarActor = GetAvatarActor_Direct())
1745     Записывает в NetMode значение LocalAvatarActor->GetLocalRole()
1748 Если (NetMode == ROLE_SimulatedProxy)
1750   Возвращает false
1753 Объявляет — bool bIsLocal = AbilityActorInfo->IsLocallyControlled();
1755 Объявляет — UGameplayAbility* Ability = Spec->Ability;
1757 Если (!Ability)
1759   Вызывает ABILITY_LOG(Warning, TEXT("InternalTryActivateAbility called with invalid Ability"))
1760   Возвращает false
1764 Если (!bIsLocal)
1766   Если (Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::LocalOnly || (Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::LocalPredicted && !InPredictionKey.IsValidKey()))
1769     Вызывает UE_LOGF(LogAbilitySystem, Warning, "%ls: Can't activate %ls ability %ls when not local", *GetNameSafe(GetOwner()), *UEnum::GetValueAsString<EGameplayAbilityNetExecutionPolicy::Type>(Ability->GetNetExecutionPolicy()), *Ability->GetName())
1770     Вызывает UE_VLOG(GetOwner(), VLogAbilitySystem, Warning, TEXT("Can't activate %s ability %s when not local"), *UEnum::GetValueAsString<EGameplayAbilityNetExecutionPolicy::Type>(Ability->GetNetExecutionPolicy()), *Ability->GetName())
1772     Если (NetworkFailTag.IsValid())
1774       Вызывает InternalTryActivateAbilityFailureTags.AddTag(NetworkFailTag)
1775       Вызывает NotifyAbilityFailed(Handle, Ability, InternalTryActivateAbilityFailureTags)
1778     Возвращает false
1782 Если (NetMode != ROLE_Authority && (Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::ServerOnly || Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::ServerInitiated))
1784   Вызывает UE_LOGF(LogAbilitySystem, Warning, "%ls: Can't activate %ls ability %ls when not the server", *GetNameSafe(GetOwner()), *UEnum::GetValueAsString<EGameplayAbilityNetExecutionPolicy::Type>(Ability->GetNetExecutionPolicy()), *Ability->GetName())
1785   Вызывает UE_VLOG(GetOwner(), VLogAbilitySystem, Warning, TEXT("Can't activate %s ability %s when not the server"), *UEnum::GetValueAsString<EGameplayAbilityNetExecutionPolicy::Type>(Ability->GetNetExecutionPolicy()), *Ability->GetName())
1787   Если (NetworkFailTag.IsValid())
1789     Вызывает InternalTryActivateAbilityFailureTags.AddTag(NetworkFailTag)
1790     Вызывает NotifyAbilityFailed(Handle, Ability, InternalTryActivateAbilityFailureTags)
1793   Возвращает false
1797 Объявляет — UGameplayAbility* InstancedAbility = Spec->GetPrimaryInstance();
1798 Объявляет — UGameplayAbility* AbilitySource = InstancedAbility ? InstancedAbility : Ability;
1800 Если (TriggerEventData)
1802   Если (!AbilitySource->ShouldAbilityRespondToEvent(ActorInfo, TriggerEventData))
1804     Вызывает UE_LOGF(LogAbilitySystem, Verbose, "%ls: Can't activate %ls because ShouldAbilityRespondToEvent was false.", *GetNameSafe(GetOwner()), *Ability->GetName())
1805     Вызывает UE_VLOG(GetOwner(), VLogAbilitySystem, Verbose, TEXT("Can't activate %s because ShouldAbilityRespondToEvent was false."), *Ability->GetName())
1807     Вызывает NotifyAbilityFailed(Handle, AbilitySource, InternalTryActivateAbilityFailureTags)
1808     Возвращает false
1813 Объявляет — const FGameplayTagContainer* SourceTags = TriggerEventData ? &TriggerEventData->InstigatorTags : nullptr;
1814 Объявляет — const FGameplayTagContainer* TargetTags = TriggerEventData ? &TriggerEventData->TargetTags : nullptr;
1816 Объявляет — FScopedCanActivateAbilityLogEnabler LogEnabler;
1817 Если (!AbilitySource->CanActivateAbility(Handle, ActorInfo, SourceTags, TargetTags, &InternalTryActivateAbilityFailureTags))
1820   Если (InternalTryActivateAbilityFailureTags.IsEmpty())
1822     Вызывает InternalTryActivateAbilityFailureTags.AddTag(GetDefault<UGameplayAbilitiesDeveloperSettings>()->ActivateFailCanActivateAbilityTag)
1826   Вызывает NotifyAbilityFailed(Handle, AbilitySource, InternalTryActivateAbilityFailureTags)
1827   Возвращает false
1832 Если (Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::InstancedPerActor)
1834   Если (Spec->IsActive())
1836     Если (Ability->bRetriggerInstancedAbility && InstancedAbility)
1838       Вызывает UE_LOGF(LogAbilitySystem, Verbose, "%ls: Ending %ls prematurely to retrigger.", *GetNameSafe(GetOwner()), *Ability->GetName())
1839       Вызывает UE_VLOG(GetOwner(), VLogAbilitySystem, Verbose, TEXT("Ending %s prematurely to retrigger."), *Ability->GetName())
1841       Объявляет — constexpr bool bReplicateEndAbility = true;
1842       Объявляет — constexpr bool bWasCancelled = false;
1843       Объявляет — const FGameplayAbilityActivationInfo& ActivationInfo = InstancedAbility->GetCurrentActivationInfoRef();
1844       Вызывает InstancedAbility->EndAbility(Handle, ActorInfo, ActivationInfo, bReplicateEndAbility, bWasCancelled)
1846     Иначе
1848       Вызывает UE_LOGF(LogAbilitySystem, Verbose, "Can't activate instanced per actor ability %ls when their is already a currently active instance for this actor.", *Ability->GetName())
1849       Возвращает false
1855 Если (Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::InstancedPerActor && !InstancedAbility)
1857   Вызывает UE_LOGF(LogAbilitySystem, Warning, "InternalTryActivateAbility called but instanced ability is missing! NetMode: %d. Ability: %ls", (int32)NetMode, *Ability->GetName())
1858   Возвращает false
1861 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // We have deprecated NonInstanced and Spec.ActivationInfo but keep backwards compatibility const bool bNonInstanced = Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::NonInstanced;
1864 Объявляет — FGameplayAbilityActivationInfo NewActivationInfo;
1865 Объявляет — FGameplayAbilityActivationInfo& ActivationInfo = bNonInstanced ? Spec->ActivationInfo : NewActivationInfo;
1866 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Setup a fresh ActivationInfo (possibly overwriting the Spec's ActivationInfo if non-instanced) ActivationInfo = FGameplayAbilityActivationInfo(ActorInfo->OwnerActor.Get());
1872 Если (Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::LocalOnly || (NetMode == ROLE_Authority))
1875   Объявляет — bool bCreateNewServerKey = NetMode == ROLE_Authority && (!InPredictionKey.IsValidKey() || (Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::ServerInitiated || Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::ServerOnly));
1879   Если (bCreateNewServerKey)
1881     Вызывает ActivationInfo.ServerSetActivationPredictionKey(FPredictionKey::CreateNewServerInitiatedKey(this))
1883   Иначе
1883     Если (InPredictionKey.IsValidKey())
1886       Вызывает ActivationInfo.ServerSetActivationPredictionKey(InPredictionKey)
1890   Объявляет — FScopedPredictionWindow ScopedPredictionWindow(this, ActivationInfo.GetActivationPredictionKey());
1895   Если (!bIsLocal && Ability->GetNetExecutionPolicy() != EGameplayAbilityNetExecutionPolicy::ServerOnly)
1897     Если (TriggerEventData)
1899       Вызывает ClientActivateAbilitySucceedWithEventData(Handle, ActivationInfo.GetActivationPredictionKey(), *TriggerEventData)
1901     Иначе
1903       Вызывает ClientActivateAbilitySucceed(Handle, ActivationInfo.GetActivationPredictionKey())
1907     Записывает в ActivationInfo.bCanBeEndedByOtherInstance значение Ability->bServerRespectsRemoteAbilityCancellation
1915   Если (Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::InstancedPerExecution)
1917     Записывает в InstancedAbility значение CreateNewInstanceOfAbility(*Spec, Ability)
1918     Вызывает InstancedAbility->CallActivateAbility(Handle, ActorInfo, ActivationInfo, OnGameplayAbilityEndedDelegate, TriggerEventData)
1920   Иначе
1922     Вызывает AbilitySource->CallActivateAbility(Handle, ActorInfo, ActivationInfo, OnGameplayAbilityEndedDelegate, TriggerEventData)
1925 Иначе
1925   Если (Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::LocalPredicted)
1927     Вызывает PrePredictionActivation(Ability)
1930     Объявляет — FScopedPredictionWindow ScopedPredictionWindow(this, true);
1932     Вызывает ActivationInfo.SetPredicting(ScopedPredictionKey)
1935     Если (TriggerEventData)
1937       Вызывает ServerTryActivateAbilityWithEventData(Handle, Spec->InputPressed, ScopedPredictionKey, *TriggerEventData)
1939     Иначе
1941       Вызывает CallServerTryActivateAbility(Handle, Spec->InputPressed, ScopedPredictionKey)
1945     Вызывает ScopedPredictionKey.NewCaughtUpDelegate().BindUObject(this, &UAbilitySystemComponent::OnClientActivateAbilityCaughtUp, Handle, ScopedPredictionKey.Current)
1947     Если (Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::InstancedPerExecution)
1953       Если (Ability->GetReplicationPolicy() == EGameplayAbilityReplicationPolicy::ReplicateNo)
1955         Записывает в InstancedAbility значение CreateNewInstanceOfAbility(*Spec, Ability)
1956         Вызывает InstancedAbility->CallActivateAbility(Handle, ActorInfo, ActivationInfo, OnGameplayAbilityEndedDelegate, TriggerEventData)
1958       Иначе
1960         Вызывает ABILITY_LOG(Error, TEXT("InternalTryActivateAbility called on ability %s that is InstancedPerExecution and Replicated. This is an invalid configuration."), *Ability->GetName() )
1963     Иначе
1965       Вызывает AbilitySource->CallActivateAbility(Handle, ActorInfo, ActivationInfo, OnGameplayAbilityEndedDelegate, TriggerEventData)
1969 Если (InstancedAbility)
1971   Если (OutInstancedAbility)
1973     Записывает в *OutInstancedAbility значение InstancedAbility
1977   Если (CVarAbilitySystemSetActivationInfoMultipleTimes.GetValueOnGameThread())
1979     Вызывает InstancedAbility->SetCurrentActivationInfo(ActivationInfo)
1983 Вызывает MarkAbilitySpecDirty(*Spec)
1985 Объявляет — const UWorld* LocalWorld = GetWorld();
1986 Если (ensureMsgf(LocalWorld, TEXT("%hs: Could not GetWorld during activation of %s"), __func__, *GetNameSafe(Ability)))
1988   Записывает в AbilityLastActivatedTime значение LocalWorld->GetTimeSeconds()
1991 Вызывает UE_LOGF(LogAbilitySystem, Log, "%ls: Activated [%ls] %ls. Level: %d. PredictionKey: %ls.", *GetNameSafe(GetOwner()), *Spec->Handle.ToString(), *GetNameSafe(AbilitySource), Spec->Level, *ActivationInfo.GetActivationPredictionKey().ToString())
1992 Вызывает UE_VLOG(GetOwner(), VLogAbilitySystem, Log, TEXT("Activated [%s] %s. Level: %d. PredictionKey: %s."), *Spec->Handle.ToString(), *GetNameSafe(AbilitySource), Spec->Level, *ActivationInfo.GetActivationPredictionKey().ToString())
1993 Возвращает true
```

<a id="sym-613880"></a>

## UAbilitySystemComponent::PrePredictionActivation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 1996 · function

```
void UAbilitySystemComponent::PrePredictionActivation(const UGameplayAbility * Ability)
```

AST · строки 1996–2014

```
2000 Если (Ability && Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::LocalPredicted)
2002   Объявляет — const FGameplayAbilityActorInfo* ActorInfo = AbilityActorInfo.Get();
2003   Если (ActorInfo && !ActorInfo->IsNetAuthority())
2005     Если (ACharacter* AvatarCharacter = Cast<ACharacter>(ActorInfo->AvatarActor.Get()))
2007       Если (UCharacterMovementComponent* AvatarCharMoveComp = Cast<UCharacterMovementComponent>(AvatarCharacter->GetMovementComponent()))
2009         Вызывает AvatarCharMoveComp->FlushServerMoves()
```

<a id="sym-613881"></a>

## UAbilitySystemComponent::ServerTryActivateAbility_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2016 · function

```
void UAbilitySystemComponent::ServerTryActivateAbility_Implementation(FGameplayAbilitySpecHandle Handle,bool InputPressed,FPredictionKey PredictionKey)
```

Передаёт управление InternalServerTryActivateAbility с аргументами Handle, InputPressed, PredictionKey, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 2016–2019

```
2018 Вызывает InternalServerTryActivateAbility(Handle, InputPressed, PredictionKey, nullptr)
```

<a id="sym-613882"></a>

## UAbilitySystemComponent::ServerTryActivateAbility_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2021 · function

```
bool UAbilitySystemComponent::ServerTryActivateAbility_Validate(FGameplayAbilitySpecHandle Handle,bool InputPressed,FPredictionKey PredictionKey)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2021–2024

```
2023 Возвращает true
```

<a id="sym-613883"></a>

## UAbilitySystemComponent::ServerTryActivateAbilityWithEventData_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2026 · function

```
void UAbilitySystemComponent::ServerTryActivateAbilityWithEventData_Implementation(FGameplayAbilitySpecHandle Handle,bool InputPressed,FPredictionKey PredictionKey,FGameplayEventData TriggerEventData)
```

Передаёт управление InternalServerTryActivateAbility с аргументами Handle, InputPressed, PredictionKey, &TriggerEventData. Сам вызов записан как отдельная инструкция.

AST · строки 2026–2029

```
2028 Вызывает InternalServerTryActivateAbility(Handle, InputPressed, PredictionKey, &TriggerEventData)
```

<a id="sym-613884"></a>

## UAbilitySystemComponent::ServerTryActivateAbilityWithEventData_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2031 · function

```
bool UAbilitySystemComponent::ServerTryActivateAbilityWithEventData_Validate(FGameplayAbilitySpecHandle Handle,bool InputPressed,FPredictionKey PredictionKey,FGameplayEventData TriggerEventData)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2031–2034

```
2033 Возвращает true
```

<a id="sym-613885"></a>

## UAbilitySystemComponent::ClientTryActivateAbility_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2036 · function

```
void UAbilitySystemComponent::ClientTryActivateAbility_Implementation(FGameplayAbilitySpecHandle Handle)
```

AST · строки 2036–2052

```
2038 Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(Handle);
2039 Если (!Spec)
2042   Объявляет — FPendingAbilityInfo AbilityInfo;
2043   Записывает в AbilityInfo.Handle значение Handle
2044   Записывает в AbilityInfo.bPartiallyActivated значение false
2047   Вызывает PendingServerActivatedAbilities.AddUnique(AbilityInfo)
2048   Завершает вызов без значения
2051 Вызывает InternalTryActivateAbility(Handle)
```

<a id="sym-613886"></a>

## UAbilitySystemComponent::InternalServerTryActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2054 · function

```
void UAbilitySystemComponent::InternalServerTryActivateAbility(FGameplayAbilitySpecHandle Handle,bool InputPressed,const FPredictionKey & PredictionKey,const FGameplayEventData * TriggerEventData)
```

AST · строки 2054–2125

```
2056 Ветка препроцессора — #if WITH_SERVER_CODE
2057   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2058     Если (DenyClientActivation > 0)
2060       Операция — DenyClientActivation--
2061       Вызывает ClientActivateAbilityFailed(Handle, PredictionKey.Current)
2062       Завершает вызов без значения
2066   Вызывает ABILITYLIST_SCOPE_LOCK()
2068   Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(Handle);
2069   Если (!Spec)
2072     Вызывает UE_VLOG_UELOG(GetOwner(), LogAbilitySystem, Display, TEXT("%hs: Rejecting ClientActivation of ability with invalid SpecHandle!"), __func__)
2073     Вызывает ClientActivateAbilityFailed(Handle, PredictionKey.Current)
2074     Завершает вызов без значения
2077   Объявляет — const UGameplayAbility* AbilityToActivate = Spec->Ability;
2079   Если (!ensure(AbilityToActivate))
2081     Вызывает UE_VLOG_UELOG(GetOwner(), LogAbilitySystem, Error, TEXT("%hs: Rejecting ClientActivation of unconfigured spec ability!"), __func__)
2082     Вызывает ClientActivateAbilityFailed(Handle, PredictionKey.Current)
2083     Завершает вызов без значения
2087   Если (AbilityToActivate->GetNetSecurityPolicy() == EGameplayAbilityNetSecurityPolicy::ServerOnlyExecution || AbilityToActivate->GetNetSecurityPolicy() == EGameplayAbilityNetSecurityPolicy::ServerOnly)
2090     Вызывает UE_VLOG_UELOG(GetOwner(), LogAbilitySystem, Display, TEXT("%hs: Rejecting ClientActivation of %s due to security policy violation."), __func__, *GetNameSafe(AbilityToActivate))
2091     Вызывает ClientActivateAbilityFailed(Handle, PredictionKey.Current)
2092     Завершает вызов без значения
2096   Вызывает ConsumeAllReplicatedData(Handle, PredictionKey)
2098   Объявляет — FScopedPredictionWindow ScopedPredictionWindow(this, PredictionKey);
2100   Вызывает ensure(AbilityActorInfo.IsValid())
2102   Вызывает SCOPE_CYCLE_COUNTER(STAT_AbilitySystemComp_ServerTryActivate)
2103   Вызывает SCOPE_CYCLE_UOBJECT(Ability, AbilityToActivate)
2105   Объявляет — UGameplayAbility* InstancedAbility = nullptr;
2106   Записывает в Spec->InputPressed значение true
2109   Если (InternalTryActivateAbility(Handle, PredictionKey, &InstancedAbility, nullptr, TriggerEventData))
2112     Вызывает UE_VLOG_UELOG(GetOwner(), LogAbilitySystem, Verbose, TEXT("%hs: Accepted ClientActivation of %s with PredictionKey %s."), __func__, *GetNameSafe(Spec->Ability), *PredictionKey.ToString())
2114   Иначе
2116     Вызывает UE_VLOG_UELOG(GetOwner(), LogAbilitySystem, Display, TEXT("%hs: Rejecting ClientActivation of %s with PredictionKey %s. InternalTryActivateAbility failed: %s"), __func__, *GetNameSafe(Spec->Ability), *PredictionKey.ToString(), *InternalTryActivateAbilityFailureTags.ToStringSimple() )
2119     Вызывает ClientActivateAbilityFailed(Handle, PredictionKey.Current)
2120     Записывает в Spec->InputPressed значение false
2122     Вызывает MarkAbilitySpecDirty(*Spec)
```

<a id="sym-613887"></a>

## UAbilitySystemComponent::ReplicateEndOrCancelAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2127 · function

```
void UAbilitySystemComponent::ReplicateEndOrCancelAbility(FGameplayAbilitySpecHandle Handle,FGameplayAbilityActivationInfo ActivationInfo,UGameplayAbility * Ability,bool bWasCanceled)
```

AST · строки 2127–2160

```
2129 Если (Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::LocalPredicted || Ability->GetNetExecutionPolicy() == EGameplayAbilityNetExecutionPolicy::ServerInitiated)
2132   Если (GetOwnerRole() == ROLE_Authority)
2134     Если (!AbilityActorInfo->IsLocallyControlled())
2137       Если (bWasCanceled)
2139         Вызывает ClientCancelAbility(Handle, ActivationInfo)
2141       Иначе
2143         Вызывает ClientEndAbility(Handle, ActivationInfo)
2147   Иначе
2147     Если (Ability->GetNetSecurityPolicy() != EGameplayAbilityNetSecurityPolicy::ServerOnlyTermination && Ability->GetNetSecurityPolicy() != EGameplayAbilityNetSecurityPolicy::ServerOnly)
2150       Если (bWasCanceled)
2152         Вызывает ServerCancelAbility(Handle, ActivationInfo)
2154       Иначе
2156         Вызывает CallServerEndAbility(Handle, ActivationInfo, ScopedPredictionKey)
```

<a id="sym-613888"></a>

## UAbilitySystemComponent::RemoteEndOrCancelAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2163 · function

```
void UAbilitySystemComponent::RemoteEndOrCancelAbility(FGameplayAbilitySpecHandle AbilityToEnd,FGameplayAbilityActivationInfo ActivationInfo,bool bWasCanceled)
```

AST · строки 2163–2211

```
2165 Объявляет — FGameplayAbilitySpec* AbilitySpec = FindAbilitySpecFromHandle(AbilityToEnd);
2166 Если (AbilitySpec && AbilitySpec->Ability && AbilitySpec->IsActive())
2169   Если (AbilitySpec->Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::NonInstanced)
2172     Если (bWasCanceled)
2174       Вызывает AbilitySpec->Ability->CancelAbility(AbilityToEnd, AbilityActorInfo.Get(), ActivationInfo, false)
2176     Иначе
2178       Вызывает AbilitySpec->Ability->EndAbility(AbilityToEnd, AbilityActorInfo.Get(), ActivationInfo, false, bWasCanceled)
2181   Иначе
2183     Объявляет — TArray<UGameplayAbility*> Instances = AbilitySpec->GetAbilityInstances();
2185     Перебор — for (auto Instance : Instances)
2187       Вызывает UE_CLOGF(Instance == nullptr, LogAbilitySystem, Fatal, "UAbilitySystemComponent::RemoteEndOrCancelAbility null instance for %ls", *GetNameSafe(AbilitySpec->Ability))
2190       Если (Instance->GetCurrentActivationInfoRef().GetActivationPredictionKey() == ActivationInfo.GetActivationPredictionKey())
2193         Вызывает Instance->SetRemoteInstanceHasEnded()
2195         Если (Instance->GetCurrentActivationInfoRef().bCanBeEndedByOtherInstance)
2198           Если (bWasCanceled)
2200             Вызывает ForceCancelAbilityDueToReplication(Instance)
2202           Иначе
2204             Вызывает Instance->EndAbility(Instance->CurrentSpecHandle, Instance->CurrentActorInfo, Instance->CurrentActivationInfo, false, bWasCanceled)
```

<a id="sym-613889"></a>

## UAbilitySystemComponent::ForceCancelAbilityDueToReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2213 · function

```
void UAbilitySystemComponent::ForceCancelAbilityDueToReplication(UGameplayAbility * Instance)
```

AST · строки 2213–2220

```
2215 Вызывает check(Instance)
2218 Вызывает Instance->SetCanBeCanceled(true)
2219 Вызывает Instance->CancelAbility(Instance->CurrentSpecHandle, Instance->CurrentActorInfo, Instance->CurrentActivationInfo, false)
```

<a id="sym-613890"></a>

## UAbilitySystemComponent::ServerEndAbility_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2222 · function

```
void UAbilitySystemComponent::ServerEndAbility_Implementation(FGameplayAbilitySpecHandle AbilityToEnd,FGameplayAbilityActivationInfo ActivationInfo,FPredictionKey PredictionKey)
```

AST · строки 2222–2236

```
2224 Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(AbilityToEnd);
2226 Если (Spec && Spec->Ability && Spec->Ability->GetNetSecurityPolicy() != EGameplayAbilityNetSecurityPolicy::ServerOnlyTermination && Spec->Ability->GetNetSecurityPolicy() != EGameplayAbilityNetSecurityPolicy::ServerOnly)
2230   Вызывает SCOPE_CYCLE_COUNTER(STAT_AbilitySystemComp_ServerEndAbility)
2232   Объявляет — FScopedPredictionWindow ScopedPrediction(this, PredictionKey);
2234   Вызывает RemoteEndOrCancelAbility(AbilityToEnd, ActivationInfo, false)
```

<a id="sym-613891"></a>

## UAbilitySystemComponent::ServerEndAbility_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2238 · function

```
bool UAbilitySystemComponent::ServerEndAbility_Validate(FGameplayAbilitySpecHandle AbilityToEnd,FGameplayAbilityActivationInfo ActivationInfo,FPredictionKey PredictionKey)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2238–2241

```
2240 Возвращает true
```

<a id="sym-613892"></a>

## UAbilitySystemComponent::ClientEndAbility_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2243 · function

```
void UAbilitySystemComponent::ClientEndAbility_Implementation(FGameplayAbilitySpecHandle AbilityToEnd,FGameplayAbilityActivationInfo ActivationInfo)
```

Передаёт управление RemoteEndOrCancelAbility с аргументами AbilityToEnd, ActivationInfo, false. Сам вызов записан как отдельная инструкция.

AST · строки 2243–2246

```
2245 Вызывает RemoteEndOrCancelAbility(AbilityToEnd, ActivationInfo, false)
```

<a id="sym-613893"></a>

## UAbilitySystemComponent::ServerCancelAbility_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2248 · function

```
void UAbilitySystemComponent::ServerCancelAbility_Implementation(FGameplayAbilitySpecHandle AbilityToCancel,FGameplayAbilityActivationInfo ActivationInfo)
```

AST · строки 2248–2258

```
2250 Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(AbilityToCancel);
2252 Если (Spec && Spec->Ability && Spec->Ability->GetNetSecurityPolicy() != EGameplayAbilityNetSecurityPolicy::ServerOnlyTermination && Spec->Ability->GetNetSecurityPolicy() != EGameplayAbilityNetSecurityPolicy::ServerOnly)
2256   Вызывает RemoteEndOrCancelAbility(AbilityToCancel, ActivationInfo, true)
```

<a id="sym-613894"></a>

## UAbilitySystemComponent::ServerCancelAbility_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2260 · function

```
bool UAbilitySystemComponent::ServerCancelAbility_Validate(FGameplayAbilitySpecHandle AbilityToCancel,FGameplayAbilityActivationInfo ActivationInfo)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2260–2263

```
2262 Возвращает true
```

<a id="sym-613895"></a>

## UAbilitySystemComponent::ClientCancelAbility_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2265 · function

```
void UAbilitySystemComponent::ClientCancelAbility_Implementation(FGameplayAbilitySpecHandle AbilityToCancel,FGameplayAbilityActivationInfo ActivationInfo)
```

Передаёт управление RemoteEndOrCancelAbility с аргументами AbilityToCancel, ActivationInfo, true. Сам вызов записан как отдельная инструкция.

AST · строки 2265–2268

```
2267 Вызывает RemoteEndOrCancelAbility(AbilityToCancel, ActivationInfo, true)
```

<a id="sym-613896"></a>

## UAbilitySystemComponent::ClientActivateAbilityFailed_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2279 · function

```
void UAbilitySystemComponent::ClientActivateAbilityFailed_Implementation(FGameplayAbilitySpecHandle Handle,int16 PredictionKey)
```

AST с фрагментами · строки 2279–2333

```
2282 Если (PredictionKey > 0)
2284   Вызывает FPredictionKeyDelegates::BroadcastRejectedDelegate(PredictionKey)
2288 Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(Handle);
2289 Если (Spec == nullptr)
2291   Вызывает ABILITY_LOG(Display, TEXT("ClientActivateAbilityFailed_Implementation. PredictionKey: %d Ability: Could not find!"), PredictionKey)
2292   Завершает вызов без значения
2295 Вызывает ABILITY_LOG(Display, TEXT("ClientActivateAbilityFailed_Implementation. PredictionKey :%d Ability: %s"), PredictionKey, *GetNameSafe(Spec->Ability))
2297 Если (ClientActivateAbilityFailedPrintDebugThreshhold > 0)
2299   Если ((ClientActivateAbilityFailedStartTime <= 0.f) || ((GetWorld()->GetTimeSeconds() - ClientActivateAbilityFailedStartTime) > ClientActivateAbilityFailedPrintDebugThreshholdTime))
2301     Записывает в ClientActivateAbilityFailedStartTime значение GetWorld()->GetTimeSeconds()
2302     Записывает в ClientActivateAbilityFailedCountRecent значение 0
2306   Если (++ClientActivateAbilityFailedCountRecent > ClientActivateAbilityFailedPrintDebugThreshhold)
2308     Вызывает ABILITY_LOG(Display, TEXT("Threshold hit! Printing debug information"))
2309     Вызывает PrintDebug()
2310     Записывает в ClientActivateAbilityFailedCountRecent значение 0
2311     Записывает в ClientActivateAbilityFailedStartTime значение 0.f
2316 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // The ability should be either confirmed or rejected by the time we get here if (Spec->ActivationInfo.GetActivationPredictionKey().Current == PredictionKey)
2320 Вызывает Spec->ActivationInfo.SetActivationRejected()
2322 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<UGameplayAbility*> Instances = Spec->GetAbilityInstances();
2325 Перебор — for (UGameplayAbility* Ability : Instances)
2327   Если (Ability->CurrentActivationInfo.GetActivationPredictionKey().Current == PredictionKey)
2329     Вызывает Ability->CurrentActivationInfo.SetActivationRejected()
2330     Вызывает Ability->K2_EndAbility()
```

<a id="sym-613897"></a>

## UAbilitySystemComponent::OnClientActivateAbilityCaughtUp

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2335 · function

```
void UAbilitySystemComponent::OnClientActivateAbilityCaughtUp(FGameplayAbilitySpecHandle Handle,FPredictionKey::KeyType PredictionKey)
```

AST с фрагментами · строки 2335–2360

```
2337 Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(Handle);
2338 Если (Spec && Spec->IsActive())
2340   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FGameplayAbilityActivationInfo* ActivationInfo = (Spec->ActivationInfo.GetActivationPredictionKey().Current == PredictionKey) ? &Spec->ActivationInfo : nullptr;
2342   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2354   Если (ActivationInfo && ActivationInfo->ActivationMode == EGameplayAbilityActivationMode::Predicting)
2357     Вызывает ABILITY_LOG(Display, TEXT("%hs. Ability %s caught up to PredictionKey %d but instance is still active and in predicting state."), __func__, *GetNameSafe(Spec->Ability), PredictionKey)
```

<a id="sym-613898"></a>

## UAbilitySystemComponent::ClientActivateAbilitySucceed_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2362 · function

```
void UAbilitySystemComponent::ClientActivateAbilitySucceed_Implementation(FGameplayAbilitySpecHandle Handle,FPredictionKey PredictionKey)
```

AST · строки 2362–2365

```
2364 Вызывает ClientActivateAbilitySucceedWithEventData_Implementation(Handle, PredictionKey, FGameplayEventData())
```

<a id="sym-613899"></a>

## UAbilitySystemComponent::ClientActivateAbilitySucceedWithEventData_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2367 · function

```
void UAbilitySystemComponent::ClientActivateAbilitySucceedWithEventData_Implementation(FGameplayAbilitySpecHandle Handle,FPredictionKey PredictionKey,FGameplayEventData TriggerEventData)
```

AST с фрагментами · строки 2367–2471

```
2369 Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(Handle);
2370 Если (!Spec)
2373   Объявляет — FPendingAbilityInfo AbilityInfo;
2374   Записывает в AbilityInfo.PredictionKey значение PredictionKey
2375   Записывает в AbilityInfo.Handle значение Handle
2376   Записывает в AbilityInfo.TriggerEventData значение TriggerEventData
2377   Записывает в AbilityInfo.bPartiallyActivated значение true
2380   Вызывает PendingServerActivatedAbilities.AddUnique(AbilityInfo)
2381   Завершает вызов без значения
2384 Объявляет — UGameplayAbility* AbilityToActivate = Spec->Ability;
2386 Вызывает check(AbilityToActivate)
2387 Вызывает ensure(AbilityActorInfo.IsValid())
2389 Если (!AbilityActorInfo->OwnerActor.IsValid())
2392   Вызывает UE_LOGF(LogAbilitySystem, Verbose, "%ls: server confirmed [%ls] %ls (Prediction key %ls), but failed with invalid OwnerActor", *GetNameSafe(GetOwner()), *Handle.ToString(), *GetNameSafe(AbilityToActivate), *PredictionKey.ToString())
2393   Завершает вызов без значения
2396 Вызывает UE_LOGF(LogAbilitySystem, Verbose, "%ls: Server Confirmed [%ls] %ls. PredictionKey: %ls", *GetNameSafe(GetOwner()), *Handle.ToString(), *GetNameSafe(AbilityToActivate), *PredictionKey.ToString())
2397 Вызывает UE_VLOG(GetOwner(), VLogAbilitySystem, Verbose, TEXT("Server Confirmed [%s] %s. PredictionKey: %s"), *Handle.ToString(), *GetNameSafe(AbilityToActivate), *PredictionKey.ToString())
2402 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bNonInstanced = AbilityToActivate->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::NonInstanced;
2404 Объявляет — FGameplayAbilityActivationInfo NewActivationInfo{ AbilityActorInfo->OwnerActor.Get() };
2405 Объявляет — FGameplayAbilityActivationInfo& ActivationInfo = bNonInstanced ? Spec->ActivationInfo : NewActivationInfo;
2406 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Confirm and allow the remote ending of the ability ActivationInfo.SetActivationConfirmed();
2411 Объявляет — const bool bLocallyPredicted = AbilityToActivate->NetExecutionPolicy == EGameplayAbilityNetExecutionPolicy::LocalPredicted;
2412 Если (bLocallyPredicted)
2414   Если (bNonInstanced)
2418   Иначе
2421     Объявляет — bool found = false;
2422     Объявляет — TArray<UGameplayAbility*> Instances = Spec->GetAbilityInstances();
2423     Перебор — for (UGameplayAbility* LocalAbility : Instances)
2425       Если (LocalAbility != nullptr && LocalAbility->GetCurrentActivationInfo().GetActivationPredictionKey() == PredictionKey)
2427         Вызывает LocalAbility->ConfirmActivateSucceed()
2428         Записывает в found значение true
2429         Выходит из ближайшего цикла или switch — break;
2433     Если (!found)
2435       Вызывает ABILITY_LOG(Verbose, TEXT("Ability %s was confirmed by server but no longer exists on client (replication key: %s)"), *AbilityToActivate->GetName(), *PredictionKey.ToString())
2439 Иначе
2443   Если (PredictionKey.bIsServerInitiated)
2446     Вызывает ActivationInfo.ServerSetActivationPredictionKey(PredictionKey)
2449   Если (AbilityToActivate->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::InstancedPerExecution)
2452     Объявляет — UGameplayAbility* InstancedAbility = CreateNewInstanceOfAbility(*Spec, AbilityToActivate);
2453     Вызывает InstancedAbility->CallActivateAbility(Handle, AbilityActorInfo.Get(), ActivationInfo, nullptr, TriggerEventData.EventTag.IsValid() ? &TriggerEventData : nullptr)
2455   Иначе
2455     Если (AbilityToActivate->GetInstancingPolicy() != EGameplayAbilityInstancingPolicy::NonInstanced)
2457       Объявляет — UGameplayAbility* InstancedAbility = Spec->GetPrimaryInstance();
2459       Если (!InstancedAbility)
2461         Вызывает ABILITY_LOG(Warning, TEXT("Ability %s cannot be activated on the client because it's missing a primary instance!"), *AbilityToActivate->GetName())
2462         Завершает вызов без значения
2464       Вызывает InstancedAbility->CallActivateAbility(Handle, AbilityActorInfo.Get(), ActivationInfo, nullptr, TriggerEventData.EventTag.IsValid() ? &TriggerEventData : nullptr)
2466     Иначе
2468       Вызывает AbilityToActivate->CallActivateAbility(Handle, AbilityActorInfo.Get(), ActivationInfo, nullptr, TriggerEventData.EventTag.IsValid() ? &TriggerEventData : nullptr)
```

<a id="sym-613900"></a>

## UAbilitySystemComponent::HasActivatableTriggeredAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2473 · function

```
bool UAbilitySystemComponent::HasActivatableTriggeredAbility(FGameplayTag Tag)
```

AST · строки 2473–2494

```
2475 Объявляет — TArray<FGameplayAbilitySpec> Specs = GetActivatableAbilities();
2476 Объявляет — const FGameplayAbilityActorInfo* ActorInfo = AbilityActorInfo.Get();
2477 Перебор — for (const FGameplayAbilitySpec& Spec : Specs)
2479   Если (Spec.Ability == nullptr)
2481     Переходит к следующей итерации — continue;
2484   Объявляет — TArray<FAbilityTriggerData>& Triggers = Spec.Ability->AbilityTriggers;
2485   Перебор — for (const FAbilityTriggerData& Data : Triggers)
2487     Если (Data.TriggerTag == Tag && Spec.Ability->CanActivateAbility(Spec.Handle, ActorInfo))
2489       Возвращает true
2493 Возвращает false
```

<a id="sym-613901"></a>

## UAbilitySystemComponent::TriggerAbilityFromGameplayEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2496 · function

```
bool UAbilitySystemComponent::TriggerAbilityFromGameplayEvent(FGameplayAbilitySpecHandle Handle,FGameplayAbilityActorInfo * ActorInfo,FGameplayTag EventTag,const FGameplayEventData * Payload,UAbilitySystemComponent & Component)
```

AST · строки 2496–2528

```
2498 Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(Handle);
2499 Если (!ensureMsgf(Spec, TEXT("Failed to find gameplay ability spec %s"), *EventTag.ToString()))
2501   Возвращает false
2504 Объявляет — const UGameplayAbility* InstancedAbility = Spec->GetPrimaryInstance();
2505 Объявляет — const UGameplayAbility* Ability = InstancedAbility ? InstancedAbility : Spec->Ability.Get();
2506 Если (!ensure(Ability))
2508   Возвращает false
2511 Если (!ensure(Payload))
2513   Возвращает false
2516 Если (!HasNetworkAuthorityToActivateTriggeredAbility(*Spec))
2519   Возвращает false
2523 Объявляет — FGameplayEventData TempEventData = *Payload;
2524 Записывает в TempEventData.EventTag значение EventTag
2527 Возвращает InternalTryActivateAbility(Handle, ScopedPredictionKey, nullptr, nullptr, &TempEventData)
```

<a id="sym-613902"></a>

## UAbilitySystemComponent::GetUserAbilityActivationInhibited

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2530 · function

```
bool UAbilitySystemComponent::GetUserAbilityActivationInhibited() const
```

AST · строки 2530–2533

```
2532 Возвращает UserAbilityActivationInhibited
```

<a id="sym-613903"></a>

## UAbilitySystemComponent::SetUserAbilityActivationInhibited

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2535 · function

```
void UAbilitySystemComponent::SetUserAbilityActivationInhibited(bool NewInhibit)
```

AST · строки 2535–2547

```
2537 Если (AbilityActorInfo->IsLocallyControlled())
2539   Если (NewInhibit && UserAbilityActivationInhibited)
2542     Вызывает ABILITY_LOG(Warning, TEXT("Call to SetUserAbilityActivationInhibited(true) when UserAbilityActivationInhibited was already true"))
2545   Записывает в UserAbilityActivationInhibited значение NewInhibit
```

<a id="sym-613904"></a>

## UAbilitySystemComponent::NotifyAbilityCommit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2549 · function

```
void UAbilitySystemComponent::NotifyAbilityCommit(UGameplayAbility * Ability)
```

Передаёт управление AbilityCommittedCallbacks.Broadcast с аргументами Ability. Сам вызов записан как отдельная инструкция.

AST · строки 2549–2552

```
2551 Вызывает AbilityCommittedCallbacks.Broadcast(Ability)
```

<a id="sym-613905"></a>

## UAbilitySystemComponent::NotifyAbilityActivated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2554 · function

```
void UAbilitySystemComponent::NotifyAbilityActivated(FGameplayAbilitySpecHandle Handle,UGameplayAbility * Ability)
```

Передаёт управление AbilityActivatedCallbacks.Broadcast с аргументами Ability. Сам вызов записан как отдельная инструкция.

AST · строки 2554–2557

```
2556 Вызывает AbilityActivatedCallbacks.Broadcast(Ability)
```

<a id="sym-613906"></a>

## UAbilitySystemComponent::NotifyAbilityFailed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2559 · function

```
void UAbilitySystemComponent::NotifyAbilityFailed(const FGameplayAbilitySpecHandle Handle,UGameplayAbility * Ability,const FGameplayTagContainer & FailureReason)
```

Передаёт управление AbilityFailedCallbacks.Broadcast с аргументами Ability, FailureReason. Сам вызов записан как отдельная инструкция.

AST · строки 2559–2562

```
2561 Вызывает AbilityFailedCallbacks.Broadcast(Ability, FailureReason)
```

<a id="sym-613907"></a>

## UAbilitySystemComponent::HandleGameplayEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2564 · function

```
int32 UAbilitySystemComponent::HandleGameplayEvent(FGameplayTag EventTag,const FGameplayEventData * Payload)
```

AST · строки 2564–2605

```
2566 Объявляет — int32 TriggeredCount = 0;
2567 Объявляет — FGameplayTag CurrentTag = EventTag;
2568 Вызывает ABILITYLIST_SCOPE_LOCK()
2569 Цикл с условием — while (CurrentTag.IsValid())
2571   Если (GameplayEventTriggeredAbilities.Contains(CurrentTag))
2573     Объявляет — TArray<FGameplayAbilitySpecHandle> TriggeredAbilityHandles = GameplayEventTriggeredAbilities[CurrentTag];
2575     Перебор — for (const FGameplayAbilitySpecHandle& AbilityHandle : TriggeredAbilityHandles)
2577       Если (TriggerAbilityFromGameplayEvent(AbilityHandle, AbilityActorInfo.Get(), EventTag, Payload, *this))
2579         Операция — TriggeredCount++
2584   Записывает в CurrentTag значение CurrentTag.RequestDirectParent()
2587 Если (FGameplayEventMulticastDelegate* Delegate = GenericGameplayEventCallbacks.Find(EventTag))
2590   Объявляет — FGameplayEventMulticastDelegate DelegateCopy = *Delegate;
2591   Вызывает DelegateCopy.Broadcast(Payload)
2595 Объявляет — TArray<TPair<FGameplayTagContainer, FGameplayEventTagMulticastDelegate>> LocalGameplayEventTagContainerDelegates = GameplayEventTagContainerDelegates;
2596 Перебор — for (TPair<FGameplayTagContainer, FGameplayEventTagMulticastDelegate>& SearchPair : LocalGameplayEventTagContainerDelegates)
2598   Если (SearchPair.Key.IsEmpty() || EventTag.MatchesAny(SearchPair.Key))
2600     Вызывает SearchPair.Value.Broadcast(EventTag, Payload)
2604 Возвращает TriggeredCount
```

<a id="sym-613908"></a>

## UAbilitySystemComponent::AddGameplayEventTagContainerDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2607 · function

```
FDelegateHandle UAbilitySystemComponent::AddGameplayEventTagContainerDelegate(const FGameplayTagContainer & TagFilter,const FGameplayEventTagMulticastDelegate::FDelegate & Delegate)
```

AST · строки 2607–2626

```
2609 Объявляет — TPair<FGameplayTagContainer, FGameplayEventTagMulticastDelegate>* FoundPair = nullptr;
2611 Перебор — for (TPair<FGameplayTagContainer, FGameplayEventTagMulticastDelegate>& SearchPair : GameplayEventTagContainerDelegates)
2613   Если (TagFilter == SearchPair.Key)
2615     Записывает в FoundPair значение &SearchPair
2616     Выходит из ближайшего цикла или switch — break;
2620 Если (!FoundPair)
2622   Записывает в FoundPair значение new(GameplayEventTagContainerDelegates) TPair<FGameplayTagContainer, FGameplayEventTagMulticastDelegate>(TagFilter, FGameplayEventTagMulticastDelegate())
2625 Возвращает FoundPair->Value.Add(Delegate)
```

<a id="sym-613909"></a>

## UAbilitySystemComponent::RemoveGameplayEventTagContainerDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2628 · function

```
void UAbilitySystemComponent::RemoveGameplayEventTagContainerDelegate(const FGameplayTagContainer & TagFilter,FDelegateHandle DelegateHandle)
```

AST · строки 2628–2644

```
2631 Цикл — for (int32 Index = 0; Index < GameplayEventTagContainerDelegates.Num(); Index++)
2633   Объявляет — TPair<FGameplayTagContainer, FGameplayEventTagMulticastDelegate>& SearchPair = GameplayEventTagContainerDelegates[Index];
2634   Если (TagFilter == SearchPair.Key)
2636     Вызывает SearchPair.Value.Remove(DelegateHandle)
2637     Если (!SearchPair.Value.IsBound())
2639       Вызывает GameplayEventTagContainerDelegates.RemoveAt(Index)
2641     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-613910"></a>

## UAbilitySystemComponent::MonitoredTagChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2646 · function

```
void UAbilitySystemComponent::MonitoredTagChanged(const FGameplayTag Tag,int32 NewCount)
```

AST · строки 2646–2697

```
2648 Вызывает ABILITYLIST_SCOPE_LOCK()
2650 Объявляет — int32 TriggeredCount = 0;
2651 Если (OwnedTagTriggeredAbilities.Contains(Tag))
2653   Объявляет — TArray<FGameplayAbilitySpecHandle> TriggeredAbilityHandles = OwnedTagTriggeredAbilities[Tag];
2655   Перебор — for (auto AbilityHandle : TriggeredAbilityHandles)
2657     Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(AbilityHandle);
2659     Если (!Spec || !HasNetworkAuthorityToActivateTriggeredAbility(*Spec))
2661       Переходит к следующей итерации — continue;
2664     Если (Spec->Ability)
2666       Объявляет — TArray<FAbilityTriggerData> AbilityTriggers = Spec->Ability->AbilityTriggers;
2667       Вызывает AbilityTriggers.Append(Spec->DynamicAbilityTriggers)
2668       Перебор — for (const FAbilityTriggerData& TriggerData : AbilityTriggers)
2670         Объявляет — FGameplayTag EventTag = TriggerData.TriggerTag;
2672         Если (EventTag == Tag)
2674           Если (NewCount > 0)
2677             Объявляет — FGameplayEventData EventData;
2678             Записывает в EventData.EventMagnitude значение NewCount
2679             Записывает в EventData.EventTag значение EventTag
2680             Записывает в EventData.Instigator значение GetOwnerActor()
2681             Записывает в EventData.Target значение EventData.Instigator
2683             Вызывает InternalTryActivateAbility(Spec->Handle, FPredictionKey(), nullptr, nullptr, &EventData)
2687           Иначе
2687             Если (NewCount == 0 && TriggerData.TriggerSource == EGameplayAbilityTriggerSource::OwnedTagPresent)
2690               Вызывает CancelAbilitySpec(*Spec, nullptr)
```

<a id="sym-613911"></a>

## UAbilitySystemComponent::HasNetworkAuthorityToActivateTriggeredAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2699 · function

```
bool UAbilitySystemComponent::HasNetworkAuthorityToActivateTriggeredAbility(const FGameplayAbilitySpec & Spec) const
```

AST · строки 2699–2715

```
2701 Объявляет — bool bIsAuthority = IsOwnerActorAuthoritative();
2702 Объявляет — bool bIsLocal = AbilityActorInfo->IsLocallyControlled();
2704 Выбор ветви — switch (Spec.Ability->GetNetExecutionPolicy())
2706   Ветка EGameplayAbilityNetExecutionPolicy::LocalOnly
2707   Ветка EGameplayAbilityNetExecutionPolicy::LocalPredicted
2708     Возвращает bIsLocal
2709   Ветка EGameplayAbilityNetExecutionPolicy::ServerOnly
2710   Ветка EGameplayAbilityNetExecutionPolicy::ServerInitiated
2711     Возвращает bIsAuthority
2714 Возвращает false
```

<a id="sym-613912"></a>

## UAbilitySystemComponent::BindToInputComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2717 · function

```
void UAbilitySystemComponent::BindToInputComponent(UInputComponent * InputComponent)
```

AST · строки 2717–2735

```
2719 Объявляет — static const FName ConfirmBindName(TEXT("AbilityConfirm"));
2720 Объявляет — static const FName CancelBindName(TEXT("AbilityCancel"));
2724 Объявляет — FInputActionBinding AB(ConfirmBindName, IE_Pressed);
2725 Вызывает AB.ActionDelegate.GetDelegateForManualSet().BindUObject(this, &UAbilitySystemComponent::LocalInputConfirm)
2726 Вызывает InputComponent->AddActionBinding(AB)
2731 Объявляет — FInputActionBinding AB(CancelBindName, IE_Pressed);
2732 Вызывает AB.ActionDelegate.GetDelegateForManualSet().BindUObject(this, &UAbilitySystemComponent::LocalInputCancel)
2733 Вызывает InputComponent->AddActionBinding(AB)
```

<a id="sym-613913"></a>

## UAbilitySystemComponent::BindAbilityActivationToInputComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2737 · function

```
void UAbilitySystemComponent::BindAbilityActivationToInputComponent(UInputComponent * InputComponent,FGameplayAbilityInputBinds BindInfo)
```

AST · строки 2737–2785

```
2739 Объявляет — UEnum* EnumBinds = BindInfo.GetBindEnum();
2741 Вызывает SetBlockAbilityBindingsArray(BindInfo)
2743 Цикл — for(int32 idx=0; idx < EnumBinds->NumEnums(); ++idx)
2745   Объявляет — const FString FullStr = EnumBinds->GetNameStringByIndex(idx);
2749   Объявляет — FInputActionBinding AB(FName(*FullStr), IE_Pressed);
2750   Вызывает AB.ActionDelegate.GetDelegateForManualSet().BindUObject(this, &UAbilitySystemComponent::AbilityLocalInputPressed, idx)
2751   Вызывает InputComponent->AddActionBinding(AB)
2756   Объявляет — FInputActionBinding AB(FName(*FullStr), IE_Released);
2757   Вызывает AB.ActionDelegate.GetDelegateForManualSet().BindUObject(this, &UAbilitySystemComponent::AbilityLocalInputReleased, idx)
2758   Вызывает InputComponent->AddActionBinding(AB)
2763 Если (BindInfo.ConfirmTargetCommand.IsEmpty() == false)
2765   Объявляет — FInputActionBinding AB(FName(*BindInfo.ConfirmTargetCommand), IE_Pressed);
2766   Вызывает AB.ActionDelegate.GetDelegateForManualSet().BindUObject(this, &UAbilitySystemComponent::LocalInputConfirm)
2767   Вызывает InputComponent->AddActionBinding(AB)
2770 Если (BindInfo.CancelTargetCommand.IsEmpty() == false)
2772   Объявляет — FInputActionBinding AB(FName(*BindInfo.CancelTargetCommand), IE_Pressed);
2773   Вызывает AB.ActionDelegate.GetDelegateForManualSet().BindUObject(this, &UAbilitySystemComponent::LocalInputCancel)
2774   Вызывает InputComponent->AddActionBinding(AB)
2777 Если (BindInfo.CancelTargetInputID >= 0)
2779   Записывает в GenericCancelInputID значение BindInfo.CancelTargetInputID
2781 Если (BindInfo.ConfirmTargetInputID >= 0)
2783   Записывает в GenericConfirmInputID значение BindInfo.ConfirmTargetInputID
```

<a id="sym-613914"></a>

## UAbilitySystemComponent::SetBlockAbilityBindingsArray

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2787 · function

```
void UAbilitySystemComponent::SetBlockAbilityBindingsArray(FGameplayAbilityInputBinds BindInfo)
```

AST · строки 2787–2791

```
2789 Объявляет — UEnum* EnumBinds = BindInfo.GetBindEnum();
2790 Вызывает GetBlockedAbilityBindings_Mutable().SetNumZeroed(EnumBinds->NumEnums())
```

<a id="sym-613915"></a>

## UAbilitySystemComponent::AbilityLocalInputPressed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2793 · function

```
void UAbilitySystemComponent::AbilityLocalInputPressed(int32 InputID)
```

AST · строки 2793–2844

```
2796 Если (IsGenericConfirmInputBound(InputID))
2798   Вызывает LocalInputConfirm()
2799   Завершает вызов без значения
2802 Если (IsGenericCancelInputBound(InputID))
2804   Вызывает LocalInputCancel()
2805   Завершает вызов без значения
2810 Вызывает ABILITYLIST_SCOPE_LOCK()
2811 Перебор — for (FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
2813   Если (Spec.InputID == InputID)
2815     Если (Spec.Ability)
2817       Записывает в Spec.InputPressed значение true
2818       Если (Spec.IsActive())
2820         Если (Spec.Ability->bReplicateInputDirectly && IsOwnerActorAuthoritative() == false)
2822           Вызывает ServerSetInputPressed(Spec.Handle)
2825         Вызывает AbilitySpecInputPressed(Spec)
2827         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Fixing this up to use the instance activation, but this function should be deprecated as it cannot work with InstancedPerExecution UE_CLOGF(Spec.Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::InstancedPerExecution, LogAbilitySystem, Warning, "%s: %ls is InstancedPerExecution. This is unreliable for Input as you may only interact with the latest spawned Instance", __func__, *GetNameSafe(Spec.Ability));
2830         Объявляет — TArray<UGameplayAbility*> Instances = Spec.GetAbilityInstances();
2831         Объявляет — const FGameplayAbilityActivationInfo& ActivationInfo = Instances.IsEmpty() ? Spec.ActivationInfo : Instances.Last()->GetCurrentActivationInfoRef();
2832         Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Invoke the InputPressed event. This is not replicated here. If someone is listening, they may replicate the InputPressed event to the server. InvokeReplicatedEvent(EAbilityGenericReplicatedEvent::InputPressed, Spec.Handle, ActivationInfo.GetActivationPredictionKey());
2836       Иначе
2839         Вызывает TryActivateAbility(Spec.Handle)
```

<a id="sym-613916"></a>

## UAbilitySystemComponent::AbilityLocalInputReleased

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2846 · function

```
void UAbilitySystemComponent::AbilityLocalInputReleased(int32 InputID)
```

AST · строки 2846–2873

```
2848 Вызывает ABILITYLIST_SCOPE_LOCK()
2849 Перебор — for (FGameplayAbilitySpec& Spec : ActivatableAbilities.Items)
2851   Если (Spec.InputID == InputID)
2853     Записывает в Spec.InputPressed значение false
2854     Если (Spec.Ability && Spec.IsActive())
2856       Если (Spec.Ability->bReplicateInputDirectly && IsOwnerActorAuthoritative() == false)
2858         Вызывает ServerSetInputReleased(Spec.Handle)
2861       Вызывает AbilitySpecInputReleased(Spec)
2863       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Fixing this up to use the instance activation, but this function should be deprecated as it cannot work with InstancedPerExecution UE_CLOGF(Spec.Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::InstancedPerExecution, LogAbilitySystem, Warning, "%s: %ls is InstancedPerExecution. This is unreliable for Input as you may only interact with the latest spawned Instance", __func__, *GetNameSafe(Spec.Ability));
2866       Объявляет — TArray<UGameplayAbility*> Instances = Spec.GetAbilityInstances();
2867       Объявляет — const FGameplayAbilityActivationInfo& ActivationInfo = Instances.IsEmpty() ? Spec.ActivationInfo : Instances.Last()->GetCurrentActivationInfoRef();
2868       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InvokeReplicatedEvent(EAbilityGenericReplicatedEvent::InputReleased, Spec.Handle, ActivationInfo.GetActivationPredictionKey());
```

<a id="sym-613917"></a>

## UAbilitySystemComponent::PressInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2875 · function

```
void UAbilitySystemComponent::PressInputID(int32 InputID)
```

Передаёт управление AbilityLocalInputPressed с аргументами InputID. Сам вызов записан как отдельная инструкция.

AST · строки 2875–2878

```
2877 Вызывает AbilityLocalInputPressed(InputID)
```

<a id="sym-613918"></a>

## UAbilitySystemComponent::ReleaseInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2880 · function

```
void UAbilitySystemComponent::ReleaseInputID(int32 InputID)
```

Передаёт управление AbilityLocalInputReleased с аргументами InputID. Сам вызов записан как отдельная инструкция.

AST · строки 2880–2883

```
2882 Вызывает AbilityLocalInputReleased(InputID)
```

<a id="sym-613919"></a>

## UAbilitySystemComponent::ServerSetInputPressed_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2885 · function

```
void UAbilitySystemComponent::ServerSetInputPressed_Implementation(FGameplayAbilitySpecHandle AbilityHandle)
```

AST · строки 2885–2893

```
2887 Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(AbilityHandle);
2888 Если (Spec)
2890   Вызывает AbilitySpecInputPressed(*Spec)
```

<a id="sym-613920"></a>

## UAbilitySystemComponent::ServerSetInputReleased_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2895 · function

```
void UAbilitySystemComponent::ServerSetInputReleased_Implementation(FGameplayAbilitySpecHandle AbilityHandle)
```

AST · строки 2895–2902

```
2897 Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(AbilityHandle);
2898 Если (Spec)
2900   Вызывает AbilitySpecInputReleased(*Spec)
```

<a id="sym-613921"></a>

## UAbilitySystemComponent::ServerSetInputPressed_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2904 · function

```
bool UAbilitySystemComponent::ServerSetInputPressed_Validate(FGameplayAbilitySpecHandle AbilityHandle)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2904–2907

```
2906 Возвращает true
```

<a id="sym-613922"></a>

## UAbilitySystemComponent::ServerSetInputReleased_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2909 · function

```
bool UAbilitySystemComponent::ServerSetInputReleased_Validate(FGameplayAbilitySpecHandle AbilityHandle)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2909–2912

```
2911 Возвращает true
```

<a id="sym-613923"></a>

## UAbilitySystemComponent::AbilitySpecInputPressed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2914 · function

```
void UAbilitySystemComponent::AbilitySpecInputPressed(FGameplayAbilitySpec & Spec)
```

AST с фрагментами · строки 2914–2935

```
2916 Записывает в Spec.InputPressed значение true
2917 Если (Spec.IsActive())
2920   Если (Spec.Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::NonInstanced)
2922     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Spec.Ability->InputPressed(Spec.Handle, AbilityActorInfo.Get(), Spec.ActivationInfo);
2924     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2926   Иначе
2928     Объявляет — TArray<UGameplayAbility*> Instances = Spec.GetAbilityInstances();
2929     Перебор — for (UGameplayAbility* Instance : Instances)
2931       Вызывает Instance->InputPressed(Spec.Handle, AbilityActorInfo.Get(), Instance->CurrentActivationInfo)
```

<a id="sym-613924"></a>

## UAbilitySystemComponent::AbilitySpecInputReleased

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2937 · function

```
void UAbilitySystemComponent::AbilitySpecInputReleased(FGameplayAbilitySpec & Spec)
```

AST с фрагментами · строки 2937–2958

```
2939 Записывает в Spec.InputPressed значение false
2940 Если (Spec.IsActive())
2943   Если (Spec.Ability->GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::NonInstanced)
2945     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Spec.Ability->InputReleased(Spec.Handle, AbilityActorInfo.Get(), Spec.ActivationInfo);
2947     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2949   Иначе
2951     Объявляет — TArray<UGameplayAbility*> Instances = Spec.GetAbilityInstances();
2952     Перебор — for (UGameplayAbility* Instance : Instances)
2954       Вызывает Instance->InputReleased(Spec.Handle, AbilityActorInfo.Get(), Instance->CurrentActivationInfo)
```

<a id="sym-613925"></a>

## UAbilitySystemComponent::LocalInputConfirm

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2960 · function

```
void UAbilitySystemComponent::LocalInputConfirm()
```

AST · строки 2960–2965

```
2962 Объявляет — FAbilityConfirmOrCancel Temp = GenericLocalConfirmCallbacks;
2963 Вызывает GenericLocalConfirmCallbacks.Clear()
2964 Вызывает Temp.Broadcast()
```

<a id="sym-613926"></a>

## UAbilitySystemComponent::LocalInputCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2967 · function

```
void UAbilitySystemComponent::LocalInputCancel()
```

AST · строки 2967–2972

```
2969 Объявляет — FAbilityConfirmOrCancel Temp = GenericLocalCancelCallbacks;
2970 Вызывает GenericLocalCancelCallbacks.Clear()
2971 Вызывает Temp.Broadcast()
```

<a id="sym-613927"></a>

## UAbilitySystemComponent::InputConfirm

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2974 · function

```
void UAbilitySystemComponent::InputConfirm()
```

Передаёт управление LocalInputConfirm без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2974–2977

```
2976 Вызывает LocalInputConfirm()
```

<a id="sym-613928"></a>

## UAbilitySystemComponent::InputCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2979 · function

```
void UAbilitySystemComponent::InputCancel()
```

Передаёт управление LocalInputCancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2979–2982

```
2981 Вызывает LocalInputCancel()
```

<a id="sym-613929"></a>

## UAbilitySystemComponent::TargetConfirm

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 2984 · function

```
void UAbilitySystemComponent::TargetConfirm()
```

AST · строки 2984–3008

```
2987 Объявляет — TArray<AGameplayAbilityTargetActor*> LocalTargetActors = SpawnedTargetActors;
2988 Вызывает SpawnedTargetActors.Reset()
2989 Перебор — for (AGameplayAbilityTargetActor* TargetActor : LocalTargetActors)
2991   Если (TargetActor)
2993     Если (TargetActor->IsConfirmTargetingAllowed())
2996       Если (!TargetActor->bDestroyOnConfirmation)
2998         Вызывает SpawnedTargetActors.Add(TargetActor)
3000       Вызывает TargetActor->ConfirmTargeting()
3002     Иначе
3004       Вызывает SpawnedTargetActors.Add(TargetActor)
```

<a id="sym-613930"></a>

## UAbilitySystemComponent::TargetCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3010 · function

```
void UAbilitySystemComponent::TargetCancel()
```

AST · строки 3010–3022

```
3013 Объявляет — TArray<AGameplayAbilityTargetActor*> LocalTargetActors = SpawnedTargetActors;
3014 Вызывает SpawnedTargetActors.Reset()
3015 Перебор — for (AGameplayAbilityTargetActor* TargetActor : LocalTargetActors)
3017   Если (TargetActor)
3019     Вызывает TargetActor->CancelTargeting()
```

<a id="sym-613931"></a>

## UAbilitySystemComponent::ClearDebugInstantEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3027 · function

```
void UAbilitySystemComponent::ClearDebugInstantEffects()
```

Передаёт управление ActiveGameplayEffects.DebugExecutedGameplayEffects.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3027–3030

```
3029 Вызывает ActiveGameplayEffects.DebugExecutedGameplayEffects.Empty()
```

<a id="sym-613932"></a>

## UAbilitySystemComponent::PlayMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3035 · function

```
float UAbilitySystemComponent::PlayMontage(UGameplayAbility * InAnimatingAbility,FGameplayAbilityActivationInfo ActivationInfo,UAnimMontage * NewAnimMontage,float InPlayRate,FName StartSectionName,float StartTimeSeconds)
```

AST · строки 3035–3038

```
3037 Возвращает PlayMontageInternal(InAnimatingAbility, ActivationInfo, NewAnimMontage, InPlayRate, StartSectionName, StartTimeSeconds, [](FGameplayAbilityRepAnimMontage&){})
```

<a id="sym-613933"></a>

## UAbilitySystemComponent::PlayMontage::__anon4d5829090302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3037 · function

```
UAbilitySystemComponent::PlayMontage::__anon4d5829090302(FGameplayAbilityRepAnimMontage&)
```

Лямбда AST · строки 3037–3037

```
3037 Захват лямбды — []
3037 Пустое тело функции.
```

<a id="sym-613934"></a>

## UAbilitySystemComponent::PlayMontageInternal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3040 · function

```
float UAbilitySystemComponent::PlayMontageInternal(UGameplayAbility * InAnimatingAbility,FGameplayAbilityActivationInfo ActivationInfo,UAnimMontage * NewAnimMontage,float InPlayRate,FName StartSectionName,float StartTimeSeconds,TFunctionRef<void (FGameplayAbilityRepAnimMontage &)> MutateRepAnimMontageFunction)
```

AST · строки 3040–3140

```
3042 Объявляет — float Duration = -1.f;
3044 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3045 Если (AnimInstance && NewAnimMontage)
3047   Записывает в Duration значение AnimInstance->Montage_Play(NewAnimMontage, InPlayRate, EMontagePlayReturnType::MontageLength, StartTimeSeconds)
3048   Если (Duration > 0.f)
3050     Если (const UGameplayAbility* RawAnimatingAbility = LocalAnimMontageInfo.AnimatingAbility.Get())
3052       Если (RawAnimatingAbility != InAnimatingAbility)
3061     Объявляет — UAnimSequenceBase* Animation = NewAnimMontage->IsDynamicMontage() ? NewAnimMontage->GetFirstAnimReference() : NewAnimMontage;
3063     Если (NewAnimMontage->HasRootMotion() && AnimInstance->GetOwningActor())
3065       Вызывает UE_LOGF(LogRootMotion, Log, "UAbilitySystemComponent::PlayMontage %ls, Role: %ls" , *GetNameSafe(Animation) , *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), AnimInstance->GetOwningActor()->GetLocalRole()) )
3071     Записывает в LocalAnimMontageInfo.AnimMontage значение NewAnimMontage
3072     Записывает в LocalAnimMontageInfo.AnimatingAbility значение InAnimatingAbility
3073     Записывает в LocalAnimMontageInfo.PlayInstanceId значение (LocalAnimMontageInfo.PlayInstanceId < UINT8_MAX ? LocalAnimMontageInfo.PlayInstanceId + 1 : 0)
3075     Если (InAnimatingAbility)
3077       Вызывает InAnimatingAbility->SetCurrentMontage(NewAnimMontage)
3081     Если (StartSectionName != NAME_None)
3083       Вызывает AnimInstance->Montage_JumpToSection(StartSectionName, NewAnimMontage)
3089     Если (ShouldRecordMontageReplication())
3091       Объявляет — FGameplayAbilityRepAnimMontage& MutableRepAnimMontageInfo = GetRepAnimMontageInfo_Mutable();
3094       Записывает в MutableRepAnimMontageInfo.Animation значение Animation
3095       Записывает в MutableRepAnimMontageInfo.PlayInstanceId значение (MutableRepAnimMontageInfo.PlayInstanceId < UINT8_MAX ? MutableRepAnimMontageInfo.PlayInstanceId + 1 : 0)
3097       Записывает в MutableRepAnimMontageInfo.SectionIdToPlay значение 0
3098       Если (MutableRepAnimMontageInfo.Animation && StartSectionName != NAME_None)
3101         Записывает в MutableRepAnimMontageInfo.SectionIdToPlay значение NewAnimMontage->GetSectionIndex(StartSectionName) + 1
3104       Если (NewAnimMontage->IsDynamicMontage())
3106         Вызывает check(!NewAnimMontage->SlotAnimTracks.IsEmpty())
3107         Записывает в MutableRepAnimMontageInfo.SlotName значение NewAnimMontage->SlotAnimTracks[0].SlotName
3108         Записывает в MutableRepAnimMontageInfo.BlendOutTime значение NewAnimMontage->GetDefaultBlendInTime()
3112       Вызывает MutateRepAnimMontageFunction(MutableRepAnimMontageInfo)
3115       Вызывает AnimMontage_UpdateReplicatedData()
3119     Если (IsOwnerActorAuthoritative())
3122       Если (AbilityActorInfo->AvatarActor != nullptr)
3124         Вызывает AbilityActorInfo->AvatarActor->ForceNetUpdate()
3127     Иначе
3130       Объявляет — FPredictionKey PredictionKey = GetPredictionKeyForNewAction();
3131       Если (PredictionKey.IsValidKey())
3133         Вызывает PredictionKey.NewRejectedDelegate().BindUObject(this, &UAbilitySystemComponent::OnPredictiveMontageRejected, NewAnimMontage)
3139 Возвращает Duration
```

<a id="sym-613935"></a>

## UAbilitySystemComponent::PlayMontageSimulated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3142 · function

```
float UAbilitySystemComponent::PlayMontageSimulated(UAnimMontage * NewAnimMontage,float InPlayRate,FName StartSectionName)
```

AST · строки 3142–3156

```
3144 Объявляет — float Duration = -1.f;
3145 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3146 Если (AnimInstance && NewAnimMontage)
3148   Записывает в Duration значение AnimInstance->Montage_Play(NewAnimMontage, InPlayRate)
3149   Если (Duration > 0.f)
3151     Записывает в LocalAnimMontageInfo.AnimMontage значение NewAnimMontage
3155 Возвращает Duration
```

<a id="sym-613936"></a>

## UAbilitySystemComponent::AnimMontage_UpdateReplicatedData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3158 · function

```
void UAbilitySystemComponent::AnimMontage_UpdateReplicatedData()
```

AST · строки 3158–3163

```
3160 Вызывает check(ShouldRecordMontageReplication())
3162 Вызывает AnimMontage_UpdateReplicatedData(GetRepAnimMontageInfo_Mutable())
```

<a id="sym-613937"></a>

## UAbilitySystemComponent::AnimMontage_UpdateReplicatedData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3165 · function

```
void UAbilitySystemComponent::AnimMontage_UpdateReplicatedData(FGameplayAbilityRepAnimMontage & OutRepAnimMontageInfo)
```

AST · строки 3165–3250

```
3167 Объявляет — const UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3168 Если (AnimInstance && LocalAnimMontageInfo.AnimMontage)
3170   Если (LocalAnimMontageInfo.AnimMontage->IsDynamicMontage())
3172     Записывает в OutRepAnimMontageInfo.Animation значение LocalAnimMontageInfo.AnimMontage->GetFirstAnimReference()
3173     Записывает в OutRepAnimMontageInfo.BlendOutTime значение LocalAnimMontageInfo.AnimMontage->GetDefaultBlendOutTime()
3175   Иначе
3177     Записывает в OutRepAnimMontageInfo.Animation значение LocalAnimMontageInfo.AnimMontage
3178     Записывает в OutRepAnimMontageInfo.BlendOutTime значение 0.0f
3182   Объявляет — const bool bIsStopped = AnimInstance->Montage_GetIsStopped(LocalAnimMontageInfo.AnimMontage);
3184   Если (!bIsStopped)
3186     Записывает в OutRepAnimMontageInfo.PlayRate значение AnimInstance->Montage_GetPlayRate(LocalAnimMontageInfo.AnimMontage)
3187     Записывает в OutRepAnimMontageInfo.Position значение AnimInstance->Montage_GetPosition(LocalAnimMontageInfo.AnimMontage)
3188     Записывает в OutRepAnimMontageInfo.BlendTime значение AnimInstance->Montage_GetBlendTime(LocalAnimMontageInfo.AnimMontage)
3191   Если (OutRepAnimMontageInfo.IsStopped != bIsStopped)
3194     Записывает в OutRepAnimMontageInfo.IsStopped значение bIsStopped
3196     Если (bIsStopped)
3199       Объявляет — constexpr bool bForceGameThreadValue = true;
3200       Если (CVarGasFixClientSideMontageBlendOutTime.GetValueOnAnyThread(bForceGameThreadValue))
3204         Перебор — for (const FAnimMontageInstance* MontageInstance : AnimInstance->MontageInstances)
3206           Если (MontageInstance->Montage == LocalAnimMontageInfo.AnimMontage)
3208             Записывает в OutRepAnimMontageInfo.BlendTime значение MontageInstance->GetBlendTime()
3209             Выходит из ближайшего цикла или switch — break;
3216     Если (AbilityActorInfo->AvatarActor != nullptr)
3218       Вызывает AbilityActorInfo->AvatarActor->ForceNetUpdate()
3222     Вызывает UpdateShouldTick()
3227   Объявляет — int32 CurrentSectionID = LocalAnimMontageInfo.AnimMontage->GetSectionIndexFromPosition(OutRepAnimMontageInfo.Position);
3228   Если (CurrentSectionID != INDEX_NONE)
3230     Объявляет — constexpr bool bForceGameThreadValue = true;
3231     Если (CVarUpdateMontageSectionIdToPlay.GetValueOnAnyThread(bForceGameThreadValue))
3233       Записывает в OutRepAnimMontageInfo.SectionIdToPlay значение uint8(CurrentSectionID + 1)
3236     Объявляет — int32 NextSectionID = AnimInstance->Montage_GetNextSectionID(LocalAnimMontageInfo.AnimMontage, CurrentSectionID);
3237     Если (NextSectionID >= (256 - 1))
3239       Вызывает ABILITY_LOG( Error, TEXT("AnimMontage_UpdateReplicatedData. NextSectionID = %d.  RepAnimMontageInfo.Position: %.2f, CurrentSectionID: %d. LocalAnimMontageInfo.AnimMontage %s"), NextSectionID, OutRepAnimMontageInfo.Position, CurrentSectionID, *GetNameSafe(LocalAnimMontageInfo.AnimMontage) )
3241       Вызывает ensure(NextSectionID < (256 - 1))
3243     Записывает в OutRepAnimMontageInfo.NextSectionID значение uint8(NextSectionID + 1)
3245   Иначе
3247     Записывает в OutRepAnimMontageInfo.NextSectionID значение 0
```

<a id="sym-613938"></a>

## UAbilitySystemComponent::AnimMontage_UpdateForcedPlayFlags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3252 · function

```
void UAbilitySystemComponent::AnimMontage_UpdateForcedPlayFlags(FGameplayAbilityRepAnimMontage & OutRepAnimMontageInfo)
```

Выполняет присваивание OutRepAnimMontageInfo.PlayInstanceId из LocalAnimMontageInfo.PlayInstanceId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3252–3255

```
3254 Записывает в OutRepAnimMontageInfo.PlayInstanceId значение LocalAnimMontageInfo.PlayInstanceId
```

<a id="sym-613939"></a>

## UAbilitySystemComponent::OnPredictiveMontageRejected

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3257 · function

```
void UAbilitySystemComponent::OnPredictiveMontageRejected(UAnimMontage * PredictiveMontage)
```

AST · строки 3257–3270

```
3259 Объявляет — static const float MONTAGE_PREDICTION_REJECT_FADETIME = 0.25f;
3261 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3262 Если (AnimInstance && PredictiveMontage)
3265   Если (AnimInstance->Montage_IsPlaying(PredictiveMontage))
3267     Вызывает AnimInstance->Montage_Stop(MONTAGE_PREDICTION_REJECT_FADETIME, PredictiveMontage)
```

<a id="sym-613940"></a>

## UAbilitySystemComponent::IsReadyForReplicatedMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3272 · function

```
bool UAbilitySystemComponent::IsReadyForReplicatedMontage()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3272–3276

```
3275 Возвращает true
```

<a id="sym-613941"></a>

## UAbilitySystemComponent::OnRep_ReplicatedAnimMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3279 · function

```
void UAbilitySystemComponent::OnRep_ReplicatedAnimMontage()
```

AST · строки 3279–3502

```
3281 Объявляет — UWorld* World = GetWorld();
3283 Объявляет — const FGameplayAbilityRepAnimMontage& ConstRepAnimMontageInfo = GetRepAnimMontageInfo_Mutable();
3285 Если (ConstRepAnimMontageInfo.bSkipPlayRate)
3287   Записывает в GetRepAnimMontageInfo_Mutable().PlayRate значение 1.f
3290 Объявляет — const bool bIsPlayingReplay = World && World->IsPlayingReplay();
3292 Объявляет — const float MONTAGE_REP_POS_ERR_THRESH = bIsPlayingReplay ? CVarReplayMontageErrorThreshold.GetValueOnGameThread() : 0.1f;
3294 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3295 Если (AnimInstance == nullptr || !IsReadyForReplicatedMontage())
3298   Записывает в bPendingMontageRep значение true
3299   Завершает вызов без значения
3301 Записывает в bPendingMontageRep значение false
3303 Если (!AbilityActorInfo->IsLocallyControlled())
3305   Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("net.Montage.Debug"));
3306   Объявляет — bool DebugMontage = (CVar && CVar->GetValueOnGameThread() == 1);
3307   Если (DebugMontage)
3309     Вызывает ABILITY_LOG( Warning, TEXT("\n\nOnRep_ReplicatedAnimMontage, %s"), *GetNameSafe(this))
3310     Вызывает ABILITY_LOG( Warning, TEXT("\tAnimMontage: %s\n\tPlayRate: %f\n\tPosition: %f\n\tBlendTime: %f\n\tNextSectionID: %d\n\tIsStopped: %d\n\tPlayInstanceId: %d"), *GetNameSafe(ConstRepAnimMontageInfo.Animation), ConstRepAnimMontageInfo.PlayRate, ConstRepAnimMontageInfo.Position, ConstRepAnimMontageInfo.BlendTime, ConstRepAnimMontageInfo.NextSectionID, ConstRepAnimMontageInfo.IsStopped, ConstRepAnimMontageInfo.PlayInstanceId)
3318     Вызывает ABILITY_LOG( Warning, TEXT("\tLocalAnimMontageInfo.AnimMontage: %s\n\tPosition: %f"), *GetNameSafe(LocalAnimMontageInfo.AnimMontage), AnimInstance->Montage_GetPosition(LocalAnimMontageInfo.AnimMontage))
3322   Если (ConstRepAnimMontageInfo.Animation)
3325     Объявляет — UAnimSequenceBase* LocalAnimation = LocalAnimMontageInfo.AnimMontage && LocalAnimMontageInfo.AnimMontage->IsDynamicMontage() ? LocalAnimMontageInfo.AnimMontage->GetFirstAnimReference() : LocalAnimMontageInfo.AnimMontage.Get();
3328     Объявляет — const bool bSimulatedMontageRequiresRestart = LocalAnimMontageInfo.AnimMontage && !ConstRepAnimMontageInfo.IsStopped && AnimInstance->Montage_GetIsStopped(LocalAnimMontageInfo.AnimMontage) && CVarAllowSimulatedMontageRestart.GetValueOnGameThread();
3331     Если ((LocalAnimation != ConstRepAnimMontageInfo.Animation) || (LocalAnimMontageInfo.PlayInstanceId != ConstRepAnimMontageInfo.PlayInstanceId) || bSimulatedMontageRequiresRestart)
3335       Записывает в LocalAnimMontageInfo.PlayInstanceId значение ConstRepAnimMontageInfo.PlayInstanceId
3337       Если (UAnimMontage* MontageToPlay = Cast<UAnimMontage>(ConstRepAnimMontageInfo.Animation))
3339         Вызывает PlayMontageSimulated(MontageToPlay, ConstRepAnimMontageInfo.PlayRate)
3341       Иначе
3343         Если (ConstRepAnimMontageInfo.PlayCount == 1.0f)
3345           Вызывает PlaySlotAnimationAsDynamicMontageSimulated( ConstRepAnimMontageInfo.Animation, ConstRepAnimMontageInfo.SlotName, ConstRepAnimMontageInfo.BlendTime, ConstRepAnimMontageInfo.BlendOutTime, ConstRepAnimMontageInfo.PlayRate)
3352         Иначе
3354           Вызывает PlaySlotAnimationAsDynamicMontage_WithFractionalLoopsSimulated( ConstRepAnimMontageInfo.Animation, ConstRepAnimMontageInfo.SlotName, ConstRepAnimMontageInfo.BlendTime, ConstRepAnimMontageInfo.BlendOutTime, ConstRepAnimMontageInfo.PlayRate, ConstRepAnimMontageInfo.PlayCount )
3366     Если (LocalAnimMontageInfo.AnimMontage == nullptr)
3368       Вызывает ABILITY_LOG(Warning, TEXT("OnRep_ReplicatedAnimMontage: PlayMontageSimulated failed. Name: %s, Animation: %s"), *GetNameSafe(this), *GetNameSafe(ConstRepAnimMontageInfo.Animation))
3369       Завершает вызов без значения
3373     Если (AnimInstance->Montage_GetPlayRate(LocalAnimMontageInfo.AnimMontage) != ConstRepAnimMontageInfo.PlayRate)
3375       Вызывает AnimInstance->Montage_SetPlayRate(LocalAnimMontageInfo.AnimMontage, ConstRepAnimMontageInfo.PlayRate)
3379     Объявляет — const bool bIsStopped = AnimInstance->Montage_GetIsStopped(LocalAnimMontageInfo.AnimMontage);
3380     Объявляет — const bool bReplicatedIsStopped = bool(ConstRepAnimMontageInfo.IsStopped);
3383     Если (bReplicatedIsStopped)
3385       Если (!bIsStopped)
3387         Вызывает CurrentMontageStop(ConstRepAnimMontageInfo.BlendTime)
3390     Иначе
3390       Если (!ConstRepAnimMontageInfo.SkipPositionCorrection)
3392         Объявляет — const int32 RepSectionID = LocalAnimMontageInfo.AnimMontage->GetSectionIndexFromPosition(ConstRepAnimMontageInfo.Position);
3393         Объявляет — const int32 RepNextSectionID = int32(ConstRepAnimMontageInfo.NextSectionID) - 1;
3396         Если ( RepSectionID != INDEX_NONE )
3398           Объявляет — const int32 NextSectionID = AnimInstance->Montage_GetNextSectionID(LocalAnimMontageInfo.AnimMontage, RepSectionID);
3401           Если ( NextSectionID != RepNextSectionID )
3403             Вызывает AnimInstance->Montage_SetNextSection(LocalAnimMontageInfo.AnimMontage->GetSectionName(RepSectionID), LocalAnimMontageInfo.AnimMontage->GetSectionName(RepNextSectionID), LocalAnimMontageInfo.AnimMontage)
3404             Вызывает ABILITY_LOG(Verbose, TEXT("OnRep_ReplicatedAnimMontage: Setting NextSection of %s to %s"), *GetNameSafe(LocalAnimMontageInfo.AnimMontage), *LocalAnimMontageInfo.AnimMontage->GetSectionName(RepNextSectionID).ToString())
3408           Объявляет — const int32 CurrentSectionID = LocalAnimMontageInfo.AnimMontage->GetSectionIndexFromPosition(AnimInstance->Montage_GetPosition(LocalAnimMontageInfo.AnimMontage));
3409           Если ((CurrentSectionID != RepSectionID) && (CurrentSectionID != RepNextSectionID))
3412             Объявляет — const float SectionStartTime = LocalAnimMontageInfo.AnimMontage->GetAnimCompositeSection(RepSectionID).GetTime();
3413             Вызывает AnimInstance->Montage_SetPosition(LocalAnimMontageInfo.AnimMontage, SectionStartTime)
3414             Вызывает ABILITY_LOG(Verbose, TEXT("OnRep_ReplicatedAnimMontage: Setting Section Start Position of %s to %.3f"), *GetNameSafe(LocalAnimMontageInfo.AnimMontage), SectionStartTime)
3419         Объявляет — const float CurrentPosition = AnimInstance->Montage_GetPosition(LocalAnimMontageInfo.AnimMontage);
3420         Объявляет — const int32 CurrentSectionID = LocalAnimMontageInfo.AnimMontage->GetSectionIndexFromPosition(CurrentPosition);
3421         Объявляет — const float DeltaPosition = ConstRepAnimMontageInfo.Position - CurrentPosition;
3425         Если ((CurrentSectionID == RepSectionID) && (FMath::Abs(DeltaPosition) > MONTAGE_REP_POS_ERR_THRESH) && (ConstRepAnimMontageInfo.IsStopped == 0))
3428           Если (FAnimMontageInstance* MontageInstance = AnimInstance->GetActiveInstanceForMontage(LocalAnimMontageInfo.AnimMontage))
3431             Объявляет — const float DeltaTime = !FMath::IsNearlyZero(ConstRepAnimMontageInfo.PlayRate) ? (DeltaPosition / ConstRepAnimMontageInfo.PlayRate) : 0.f;
3432             Если (DeltaTime >= 0.f)
3434               Вызывает MontageInstance->UpdateWeight(DeltaTime)
3435               Вызывает MontageInstance->HandleEvents(CurrentPosition, ConstRepAnimMontageInfo.Position, nullptr)
3440               Вызывает AnimInstance->TriggerAnimNotifies(DeltaTime, UAnimInstance::ENotifyTriggerMode::ForceMontageOnly)
3446           Вызывает AnimInstance->Montage_SetPosition(LocalAnimMontageInfo.AnimMontage, ConstRepAnimMontageInfo.Position)
3447           Вызывает ABILITY_LOG(Verbose, TEXT("OnRep_ReplicatedAnimMontage: Setting Position of %s to %.3f"), *GetNameSafe(LocalAnimMontageInfo.AnimMontage), ConstRepAnimMontageInfo.Position)
3451       Иначе
3453         Объявляет — const float CurrentPosition = AnimInstance->Montage_GetPosition(LocalAnimMontageInfo.AnimMontage);
3454         Объявляет — int32 CurrentSectionID = LocalAnimMontageInfo.AnimMontage->GetSectionIndexFromPosition(CurrentPosition);
3455         Объявляет — const int32 RepSectionIdToPlay = (static_cast<int32>(ConstRepAnimMontageInfo.SectionIdToPlay) - 1);
3456         Объявляет — FName CurrentSectionName = LocalAnimMontageInfo.AnimMontage->GetSectionName(CurrentSectionID);
3459         Если (RepSectionIdToPlay != INDEX_NONE && RepSectionIdToPlay != CurrentSectionID )
3461           Записывает в CurrentSectionName значение LocalAnimMontageInfo.AnimMontage->GetSectionName(RepSectionIdToPlay)
3462           Если (CurrentSectionName != NAME_None)
3464             Вызывает ABILITY_LOG(Verbose, TEXT("OnRep_ReplicatedAnimMontage: %s jumping to section %s"), *GetNameSafe(LocalAnimMontageInfo.AnimMontage), *CurrentSectionName.ToString())
3465             Вызывает AnimInstance->Montage_JumpToSection(CurrentSectionName)
3466             Записывает в CurrentSectionID значение RepSectionIdToPlay
3468           Иначе
3470             Вызывает ABILITY_LOG(Warning, TEXT("OnRep_ReplicatedAnimMontage: Failed to replicate current section due to invalid name. Name: %s, Section ID: %i"), *GetNameSafe(this), CurrentSectionID)
3476         Объявляет — constexpr bool bForceGameThreadValue = true;
3477         Если (CVarReplicateMontageNextSectionId.GetValueOnAnyThread(bForceGameThreadValue))
3479           Объявляет — const int32 NextSectionID = AnimInstance->Montage_GetNextSectionID(LocalAnimMontageInfo.AnimMontage, CurrentSectionID);
3480           Объявляет — const int32 RepNextSectionID = int32(ConstRepAnimMontageInfo.NextSectionID) - 1;
3483           Если (RepNextSectionID != INDEX_NONE && NextSectionID != RepNextSectionID)
3485             Объявляет — const FName NextSectionName = LocalAnimMontageInfo.AnimMontage->GetSectionName(RepNextSectionID);
3486             Если (CurrentSectionName != NAME_None && NextSectionName != NAME_None)
3488               Вызывает AnimInstance->Montage_SetNextSection(CurrentSectionName, NextSectionName, LocalAnimMontageInfo.AnimMontage)
3490             Иначе
3492               Вызывает ABILITY_LOG(Warning, TEXT("OnRep_ReplicatedAnimMontage: Failed to replicate next section due to invalid name. Name: %s, Current Section ID: %i, Next Section ID: %i"), *GetNameSafe(this), CurrentSectionID, RepNextSectionID)
```

<a id="sym-613942"></a>

## UAbilitySystemComponent::CurrentMontageStop

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3504 · function

```
void UAbilitySystemComponent::CurrentMontageStop(float OverrideBlendOutTime)
```

AST · строки 3504–3521

```
3506 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3507 Объявляет — UAnimMontage* MontageToStop = LocalAnimMontageInfo.AnimMontage;
3508 Объявляет — bool bShouldStopMontage = AnimInstance && MontageToStop && !AnimInstance->Montage_GetIsStopped(MontageToStop);
3510 Если (bShouldStopMontage)
3512   Объявляет — const float BlendOutTime = (OverrideBlendOutTime >= 0.0f ? OverrideBlendOutTime : MontageToStop->BlendOut.GetBlendTime());
3514   Вызывает AnimInstance->Montage_Stop(BlendOutTime, MontageToStop)
3516   Если (IsOwnerActorAuthoritative())
3518     Вызывает AnimMontage_UpdateReplicatedData()
```

<a id="sym-613943"></a>

## UAbilitySystemComponent::StopMontageIfCurrent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3523 · function

```
void UAbilitySystemComponent::StopMontageIfCurrent(const UAnimMontage & Montage,float OverrideBlendOutTime)
```

AST · строки 3523–3529

```
3525 Если (&Montage == LocalAnimMontageInfo.AnimMontage)
3527   Вызывает CurrentMontageStop(OverrideBlendOutTime)
```

<a id="sym-613944"></a>

## UAbilitySystemComponent::ClearAnimatingAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3531 · function

```
void UAbilitySystemComponent::ClearAnimatingAbility(UGameplayAbility * Ability)
```

AST · строки 3531–3538

```
3533 Если (LocalAnimMontageInfo.AnimatingAbility.Get() == Ability)
3535   Вызывает Ability->SetCurrentMontage(nullptr)
3536   Записывает в LocalAnimMontageInfo.AnimatingAbility значение nullptr
```

<a id="sym-613945"></a>

## UAbilitySystemComponent::CurrentMontageJumpToSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3540 · function

```
void UAbilitySystemComponent::CurrentMontageJumpToSection(FName SectionName)
```

AST · строки 3540–3574

```
3542 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3543 Если ((SectionName != NAME_None) && AnimInstance && LocalAnimMontageInfo.AnimMontage)
3545   Вызывает AnimInstance->Montage_JumpToSection(SectionName, LocalAnimMontageInfo.AnimMontage)
3549   Если (ShouldRecordMontageReplication())
3551     Объявляет — FGameplayAbilityRepAnimMontage& MutableRepAnimMontageInfo = GetRepAnimMontageInfo_Mutable();
3553     Записывает в MutableRepAnimMontageInfo.SectionIdToPlay значение 0
3554     Если (MutableRepAnimMontageInfo.Animation)
3557       Если (const UAnimMontage* RepAnimMontage = Cast<UAnimMontage>(MutableRepAnimMontageInfo.Animation))
3560         Записывает в MutableRepAnimMontageInfo.SectionIdToPlay значение RepAnimMontage->GetSectionIndex(SectionName) + 1
3564     Вызывает AnimMontage_UpdateReplicatedData()
3568   Если (!IsOwnerActorAuthoritative())
3570     Объявляет — UAnimSequenceBase* Animation = LocalAnimMontageInfo.AnimMontage->IsDynamicMontage() ? LocalAnimMontageInfo.AnimMontage->GetFirstAnimReference() : LocalAnimMontageInfo.AnimMontage.Get();
3571     Вызывает ServerCurrentMontageJumpToSectionName(Animation, SectionName)
```

<a id="sym-613946"></a>

## UAbilitySystemComponent::CurrentMontageSetNextSectionName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3576 · function

```
void UAbilitySystemComponent::CurrentMontageSetNextSectionName(FName FromSectionName,FName ToSectionName)
```

AST · строки 3576–3596

```
3578 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3579 Если (LocalAnimMontageInfo.AnimMontage && AnimInstance)
3582   Вызывает AnimInstance->Montage_SetNextSection(FromSectionName, ToSectionName, LocalAnimMontageInfo.AnimMontage)
3585   Если ( IsOwnerActorAuthoritative() )
3587     Вызывает AnimMontage_UpdateReplicatedData()
3589   Иначе
3591     Объявляет — float CurrentPosition = AnimInstance->Montage_GetPosition(LocalAnimMontageInfo.AnimMontage);
3592     Объявляет — UAnimSequenceBase* Animation = LocalAnimMontageInfo.AnimMontage->IsDynamicMontage() ? LocalAnimMontageInfo.AnimMontage->GetFirstAnimReference() : LocalAnimMontageInfo.AnimMontage.Get();
3593     Вызывает ServerCurrentMontageSetNextSectionName(Animation, CurrentPosition, FromSectionName, ToSectionName)
```

<a id="sym-613947"></a>

## UAbilitySystemComponent::CurrentMontageGetNextSectionName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3598 · function

```
FName UAbilitySystemComponent::CurrentMontageGetNextSectionName() const
```

AST · строки 3598–3611

```
3600 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3601 Если (LocalAnimMontageInfo.AnimMontage && AnimInstance)
3603   Объявляет — FAnimMontageInstance* MontageInstance = AnimInstance->GetActiveInstanceForMontage(LocalAnimMontageInfo.AnimMontage);
3604   Если (MontageInstance)
3606     Возвращает MontageInstance->GetNextSection()
3610 Возвращает NAME_None
```

<a id="sym-613948"></a>

## UAbilitySystemComponent::CurrentMontageSetPlayRate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3613 · function

```
void UAbilitySystemComponent::CurrentMontageSetPlayRate(float InPlayRate)
```

AST · строки 3613–3632

```
3615 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3616 Если (LocalAnimMontageInfo.AnimMontage && AnimInstance)
3619   Вызывает AnimInstance->Montage_SetPlayRate(LocalAnimMontageInfo.AnimMontage, InPlayRate)
3622   Если (IsOwnerActorAuthoritative())
3624     Вызывает AnimMontage_UpdateReplicatedData()
3626   Иначе
3628     Объявляет — UAnimSequenceBase* Animation = LocalAnimMontageInfo.AnimMontage->IsDynamicMontage() ? LocalAnimMontageInfo.AnimMontage->GetFirstAnimReference() : LocalAnimMontageInfo.AnimMontage.Get();
3629     Вызывает ServerCurrentMontageSetPlayRate(Animation, InPlayRate)
```

<a id="sym-613949"></a>

## UAbilitySystemComponent::ServerCurrentMontageSetNextSectionName_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3634 · function

```
bool UAbilitySystemComponent::ServerCurrentMontageSetNextSectionName_Validate(UAnimSequenceBase * ClientAnimation,float ClientPosition,FName SectionName,FName NextSectionName)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3634–3637

```
3636 Возвращает true
```

<a id="sym-613950"></a>

## UAbilitySystemComponent::ServerCurrentMontageSetNextSectionName_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3639 · function

```
void UAbilitySystemComponent::ServerCurrentMontageSetNextSectionName_Implementation(UAnimSequenceBase * ClientAnimation,float ClientPosition,FName SectionName,FName NextSectionName)
```

AST · строки 3639–3672

```
3641 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3642 Если (AnimInstance && LocalAnimMontageInfo.AnimMontage)
3644   Объявляет — UAnimSequenceBase* CurrentAnimation = LocalAnimMontageInfo.AnimMontage->IsDynamicMontage() ? LocalAnimMontageInfo.AnimMontage->GetFirstAnimReference() : LocalAnimMontageInfo.AnimMontage.Get();
3645   Если (ClientAnimation == CurrentAnimation)
3647     Объявляет — UAnimMontage* CurrentAnimMontage = LocalAnimMontageInfo.AnimMontage;
3650     Вызывает AnimInstance->Montage_SetNextSection(SectionName, NextSectionName, CurrentAnimMontage)
3653     Объявляет — float CurrentPosition = AnimInstance->Montage_GetPosition(CurrentAnimMontage);
3654     Объявляет — int32 CurrentSectionID = CurrentAnimMontage->GetSectionIndexFromPosition(CurrentPosition);
3655     Объявляет — FName CurrentSectionName = CurrentAnimMontage->GetSectionName(CurrentSectionID);
3657     Объявляет — int32 ClientSectionID = CurrentAnimMontage->GetSectionIndexFromPosition(ClientPosition);
3658     Объявляет — FName ClientCurrentSectionName = CurrentAnimMontage->GetSectionName(ClientSectionID);
3659     Если ((CurrentSectionName != ClientCurrentSectionName) || (CurrentSectionName != SectionName))
3662       Вызывает AnimInstance->Montage_SetPosition(CurrentAnimMontage, ClientPosition)
3666     Если (IsOwnerActorAuthoritative())
3668       Вызывает AnimMontage_UpdateReplicatedData()
```

<a id="sym-613951"></a>

## UAbilitySystemComponent::ServerCurrentMontageJumpToSectionName_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3674 · function

```
bool UAbilitySystemComponent::ServerCurrentMontageJumpToSectionName_Validate(UAnimSequenceBase * ClientAnimation,FName SectionName)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3674–3677

```
3676 Возвращает true
```

<a id="sym-613952"></a>

## UAbilitySystemComponent::ServerCurrentMontageJumpToSectionName_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3679 · function

```
void UAbilitySystemComponent::ServerCurrentMontageJumpToSectionName_Implementation(UAnimSequenceBase * ClientAnimation,FName SectionName)
```

AST · строки 3679–3712

```
3681 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3682 Если (AnimInstance && LocalAnimMontageInfo.AnimMontage)
3684   Объявляет — UAnimSequenceBase* CurrentAnimation = LocalAnimMontageInfo.AnimMontage->IsDynamicMontage() ? LocalAnimMontageInfo.AnimMontage->GetFirstAnimReference() : LocalAnimMontageInfo.AnimMontage.Get();
3685   Если (ClientAnimation == CurrentAnimation)
3687     Объявляет — UAnimMontage* CurrentAnimMontage = LocalAnimMontageInfo.AnimMontage;
3690     Вызывает AnimInstance->Montage_JumpToSection(SectionName, CurrentAnimMontage)
3693     Если (IsOwnerActorAuthoritative())
3695       Объявляет — FGameplayAbilityRepAnimMontage& MutableRepAnimMontageInfo = GetRepAnimMontageInfo_Mutable();
3697       Записывает в MutableRepAnimMontageInfo.SectionIdToPlay значение 0
3698       Если (MutableRepAnimMontageInfo.Animation && SectionName != NAME_None)
3701         Если (const UAnimMontage* RepAnimMontage = Cast<UAnimMontage>(MutableRepAnimMontageInfo.Animation))
3704           Записывает в MutableRepAnimMontageInfo.SectionIdToPlay значение RepAnimMontage->GetSectionIndex(SectionName) + 1
3708       Вызывает AnimMontage_UpdateReplicatedData()
```

<a id="sym-613953"></a>

## UAbilitySystemComponent::ServerCurrentMontageSetPlayRate_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3714 · function

```
bool UAbilitySystemComponent::ServerCurrentMontageSetPlayRate_Validate(UAnimSequenceBase * ClientAnimation,float InPlayRate)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3714–3717

```
3716 Возвращает true
```

<a id="sym-613954"></a>

## UAbilitySystemComponent::ServerCurrentMontageSetPlayRate_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3719 · function

```
void UAbilitySystemComponent::ServerCurrentMontageSetPlayRate_Implementation(UAnimSequenceBase * ClientAnimation,float InPlayRate)
```

AST · строки 3719–3739

```
3721 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3722 Если (AnimInstance && LocalAnimMontageInfo.AnimMontage)
3724   Объявляет — UAnimSequenceBase* CurrentAnimation = LocalAnimMontageInfo.AnimMontage->IsDynamicMontage() ? LocalAnimMontageInfo.AnimMontage->GetFirstAnimReference() : LocalAnimMontageInfo.AnimMontage.Get();
3725   Если (ClientAnimation == CurrentAnimation)
3727     Объявляет — UAnimMontage* CurrentAnimMontage = LocalAnimMontageInfo.AnimMontage;
3730     Вызывает AnimInstance->Montage_SetPlayRate(CurrentAnimMontage, InPlayRate)
3733     Если (IsOwnerActorAuthoritative())
3735       Вызывает AnimMontage_UpdateReplicatedData()
```

<a id="sym-613955"></a>

## UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3741 · function

```
UAnimMontage * UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontage(UGameplayAbility * AnimatingAbility,FGameplayAbilityActivationInfo ActivationInfo,UAnimSequenceBase * AnimAsset,FName SlotName,float BlendInTime,float BlendOutTime,float InPlayRate,float StartTimeSeconds)
```

AST · строки 3741–3746

```
3743 Объявляет — UAnimMontage* DynamicMontage = UAnimMontage::CreateSlotAnimationAsDynamicMontage(AnimAsset, SlotName, BlendInTime, BlendOutTime, InPlayRate, 1, -1.0f, 0.0f);
3744 Вызывает PlayMontage(AnimatingAbility, ActivationInfo, DynamicMontage, InPlayRate, NAME_None, StartTimeSeconds)
3745 Возвращает DynamicMontage
```

<a id="sym-613956"></a>

## UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontageSimulated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3748 · function

```
UAnimMontage * UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontageSimulated(UAnimSequenceBase * AnimAsset,FName SlotName,float BlendInTime,float BlendOutTime,float InPlayRate)
```

AST · строки 3748–3753

```
3750 Объявляет — UAnimMontage* DynamicMontage = UAnimMontage::CreateSlotAnimationAsDynamicMontage(AnimAsset, SlotName, BlendInTime, BlendOutTime, InPlayRate, 1, -1.0f, 0.0f);
3751 Вызывает PlayMontageSimulated(DynamicMontage, InPlayRate, NAME_None)
3752 Возвращает DynamicMontage
```

<a id="sym-613957"></a>

## UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontage_WithFractionalLoopsSimulated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3755 · function

```
UAnimMontage * UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontage_WithFractionalLoopsSimulated(UAnimSequenceBase * AnimAsset,FName SlotName,float BlendInTime,float BlendOutTime,float InPlayRate,float PlayCount)
```

AST · строки 3755–3760

```
3757 Объявляет — UAnimMontage* DynamicMontage = UAnimMontage::CreateSlotAnimationAsDynamicMontage_WithFractionalLoops(AnimAsset, SlotName, BlendInTime, BlendOutTime, PlayCount);
3758 Вызывает PlayMontageSimulated(DynamicMontage, InPlayRate, NAME_None)
3759 Возвращает DynamicMontage
```

<a id="sym-613958"></a>

## UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontage_WithFractionalLoops

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3762 · function

```
UAnimMontage * UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontage_WithFractionalLoops(UGameplayAbility * AnimatingAbility,FGameplayAbilityActivationInfo ActivationInfo,UAnimSequenceBase * AnimAsset,FName SlotName,float BlendInTime,float BlendOutTime,float InPlayRate,float StartTimeSeconds,float PlayCount)
```

AST · строки 3762–3770

```
3764 Объявляет — UAnimMontage* DynamicMontage = UAnimMontage::CreateSlotAnimationAsDynamicMontage_WithFractionalLoops(AnimAsset, SlotName, BlendInTime, BlendOutTime, PlayCount);
3765 Вызывает PlayMontageInternal(AnimatingAbility, ActivationInfo, DynamicMontage, InPlayRate, NAME_None, StartTimeSeconds, [PlayCount](FGameplayAbilityRepAnimMontage& MutableRepAnimMontageInfo) { MutableRepAnimMontageInfo.PlayCount = PlayCount; })
3769 Возвращает DynamicMontage
```

<a id="sym-613959"></a>

## UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontage_WithFractionalLoops::__anon4d5829090402

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3766 · function

```
UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontage_WithFractionalLoops::__anon4d5829090402(FGameplayAbilityRepAnimMontage& MutableRepAnimMontageInfo)
```

Лямбда AST · строки 3766–3768

```
3765 Захват лямбды — [PlayCount]
3767 Записывает в MutableRepAnimMontageInfo.PlayCount значение PlayCount
```

<a id="sym-613960"></a>

## UAbilitySystemComponent::GetCurrentMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3772 · function

```
UAnimMontage * UAbilitySystemComponent::GetCurrentMontage() const
```

AST · строки 3772–3781

```
3774 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3775 Если (LocalAnimMontageInfo.AnimMontage && AnimInstance && AnimInstance->Montage_IsActive(LocalAnimMontageInfo.AnimMontage))
3777   Возвращает LocalAnimMontageInfo.AnimMontage
3780 Возвращает nullptr
```

<a id="sym-613961"></a>

## UAbilitySystemComponent::GetCurrentMontageSectionID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3783 · function

```
int32 UAbilitySystemComponent::GetCurrentMontageSectionID() const
```

AST · строки 3783–3795

```
3785 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3786 Объявляет — UAnimMontage* CurrentAnimMontage = GetCurrentMontage();
3788 Если (CurrentAnimMontage && AnimInstance)
3790   Объявляет — float MontagePosition = AnimInstance->Montage_GetPosition(CurrentAnimMontage);
3791   Возвращает CurrentAnimMontage->GetSectionIndexFromPosition(MontagePosition)
3794 Возвращает INDEX_NONE
```

<a id="sym-613962"></a>

## UAbilitySystemComponent::GetCurrentMontageSectionName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3797 · function

```
FName UAbilitySystemComponent::GetCurrentMontageSectionName() const
```

AST · строки 3797–3811

```
3799 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3800 Объявляет — UAnimMontage* CurrentAnimMontage = GetCurrentMontage();
3802 Если (CurrentAnimMontage && AnimInstance)
3804   Объявляет — float MontagePosition = AnimInstance->Montage_GetPosition(CurrentAnimMontage);
3805   Объявляет — int32 CurrentSectionID = CurrentAnimMontage->GetSectionIndexFromPosition(MontagePosition);
3807   Возвращает CurrentAnimMontage->GetSectionName(CurrentSectionID)
3810 Возвращает NAME_None
```

<a id="sym-613963"></a>

## UAbilitySystemComponent::GetCurrentMontageSectionLength

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3813 · function

```
float UAbilitySystemComponent::GetCurrentMontageSectionLength() const
```

AST · строки 3813–3841

```
3815 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3816 Объявляет — UAnimMontage* CurrentAnimMontage = GetCurrentMontage();
3817 Если (CurrentAnimMontage && AnimInstance)
3819   Объявляет — int32 CurrentSectionID = GetCurrentMontageSectionID();
3820   Если (CurrentSectionID != INDEX_NONE)
3822     Объявляет — TArray<FCompositeSection>& CompositeSections = CurrentAnimMontage->CompositeSections;
3825     Если (CurrentSectionID < (CompositeSections.Num() - 1))
3827       Возвращает (CompositeSections[CurrentSectionID + 1].GetTime() - CompositeSections[CurrentSectionID].GetTime())
3830     Иначе
3832       Возвращает (CurrentAnimMontage->GetPlayLength() - CompositeSections[CurrentSectionID].GetTime())
3837   Возвращает CurrentAnimMontage->GetPlayLength()
3840 Возвращает 0.f
```

<a id="sym-613964"></a>

## UAbilitySystemComponent::GetCurrentMontageSectionTimeLeft

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3843 · function

```
float UAbilitySystemComponent::GetCurrentMontageSectionTimeLeft() const
```

AST · строки 3843–3854

```
3845 Объявляет — UAnimInstance* AnimInstance = AbilityActorInfo.IsValid() ? AbilityActorInfo->GetAnimInstance() : nullptr;
3846 Объявляет — UAnimMontage* CurrentAnimMontage = GetCurrentMontage();
3847 Если (CurrentAnimMontage && AnimInstance && AnimInstance->Montage_IsActive(CurrentAnimMontage))
3849   Объявляет — const float CurrentPosition = AnimInstance->Montage_GetPosition(CurrentAnimMontage);
3850   Возвращает CurrentAnimMontage->GetSectionTimeLeftFromPos(CurrentPosition)
3853 Возвращает -1.f
```

<a id="sym-613965"></a>

## UAbilitySystemComponent::SetMontageRepAnimPositionMethod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3856 · function

```
void UAbilitySystemComponent::SetMontageRepAnimPositionMethod(ERepAnimPositionMethod InMethod)
```

AST · строки 3856–3860

```
3858 Вызывает UE_LOGF(LogAbilitySystem, Verbose, "SetMontageRepAnimPositionMethod %ls to %ls", *GetNameSafe(GetOwner()), *UEnum::GetValueAsString(InMethod))
3859 Вызывает GetRepAnimMontageInfo_Mutable().SetRepAnimPositionMethod(InMethod)
```

<a id="sym-613966"></a>

## UAbilitySystemComponent::IsAnimatingAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3862 · function

```
bool UAbilitySystemComponent::IsAnimatingAbility(UGameplayAbility * InAbility) const
```

AST · строки 3862–3865

```
3864 Возвращает (LocalAnimMontageInfo.AnimatingAbility.Get() == InAbility)
```

<a id="sym-613967"></a>

## UAbilitySystemComponent::GetAnimatingAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3867 · function

```
UGameplayAbility * UAbilitySystemComponent::GetAnimatingAbility() const
```

Возвращает результат LocalAnimMontageInfo.AnimatingAbility.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3867–3870

```
3869 Возвращает LocalAnimMontageInfo.AnimatingAbility.Get()
```

<a id="sym-613968"></a>

## UAbilitySystemComponent::ConfirmAbilityTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3872 · function

```
void UAbilitySystemComponent::ConfirmAbilityTargetData(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,const FGameplayAbilityTargetDataHandle & TargetData,const FGameplayTag & ApplicationTag)
```

AST · строки 3872–3879

```
3874 Объявляет — TSharedPtr<FAbilityReplicatedDataCache> CachedData = AbilityTargetDataMap.Find(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey));
3875 Если (CachedData.IsValid())
3877   Вызывает CachedData->TargetSetDelegate.Broadcast(TargetData, ApplicationTag)
```

<a id="sym-613969"></a>

## UAbilitySystemComponent::CancelAbilityTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3881 · function

```
void UAbilitySystemComponent::CancelAbilityTargetData(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

AST · строки 3881–3889

```
3883 Объявляет — TSharedPtr<FAbilityReplicatedDataCache> CachedData = AbilityTargetDataMap.Find(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey));
3884 Если (CachedData.IsValid())
3886   Вызывает CachedData->Reset()
3887   Вызывает CachedData->TargetCancelledDelegate.Broadcast()
```

<a id="sym-613970"></a>

## UAbilitySystemComponent::ConsumeAllReplicatedData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3891 · function

```
void UAbilitySystemComponent::ConsumeAllReplicatedData(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

AST · строки 3891–3898

```
3893 Объявляет — TSharedPtr<FAbilityReplicatedDataCache> CachedData = AbilityTargetDataMap.Find(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey));
3894 Если (CachedData.IsValid())
3896   Вызывает CachedData->Reset()
```

<a id="sym-613971"></a>

## UAbilitySystemComponent::ConsumeClientReplicatedTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3900 · function

```
void UAbilitySystemComponent::ConsumeClientReplicatedTargetData(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

AST · строки 3900–3909

```
3902 Объявляет — TSharedPtr<FAbilityReplicatedDataCache> CachedData = AbilityTargetDataMap.Find(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey));
3903 Если (CachedData.IsValid())
3905   Вызывает CachedData->TargetData.Clear()
3906   Записывает в CachedData->bTargetConfirmed значение false
3907   Записывает в CachedData->bTargetCancelled значение false
```

<a id="sym-613972"></a>

## UAbilitySystemComponent::ConsumeGenericReplicatedEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3911 · function

```
void UAbilitySystemComponent::ConsumeGenericReplicatedEvent(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

AST · строки 3911–3918

```
3913 Объявляет — TSharedPtr<FAbilityReplicatedDataCache> CachedData = AbilityTargetDataMap.Find(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey));
3914 Если (CachedData.IsValid())
3916   Записывает в CachedData->GenericEvents[EventType].bTriggered значение false
```

<a id="sym-613973"></a>

## UAbilitySystemComponent::GetReplicatedDataOfGenericReplicatedEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3920 · function

```
FAbilityReplicatedData UAbilitySystemComponent::GetReplicatedDataOfGenericReplicatedEvent(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

AST · строки 3920–3932

```
3922 Объявляет — FAbilityReplicatedData ReturnData;
3924 Объявляет — TSharedPtr<FAbilityReplicatedDataCache> CachedData = AbilityTargetDataMap.Find(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey));
3925 Если (CachedData.IsValid())
3927   Записывает в ReturnData.bTriggered значение CachedData->GenericEvents[EventType].bTriggered
3928   Записывает в ReturnData.VectorPayload значение CachedData->GenericEvents[EventType].VectorPayload
3931 Возвращает ReturnData
```

<a id="sym-613974"></a>

## UAbilitySystemComponent::ServerSetReplicatedEvent_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3934 · function

```
void UAbilitySystemComponent::ServerSetReplicatedEvent_Implementation(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,FPredictionKey CurrentPredictionKey)
```

AST · строки 3934–3939

```
3936 Объявляет — FScopedPredictionWindow ScopedPrediction(this, CurrentPredictionKey);
3938 Вызывает InvokeReplicatedEvent(EventType, AbilityHandle, AbilityOriginalPredictionKey, CurrentPredictionKey)
```

<a id="sym-613975"></a>

## UAbilitySystemComponent::ServerSetReplicatedEventWithPayload_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3941 · function

```
void UAbilitySystemComponent::ServerSetReplicatedEventWithPayload_Implementation(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,FPredictionKey CurrentPredictionKey,FVector_NetQuantize100 VectorPayload)
```

AST · строки 3941–3946

```
3943 Объявляет — FScopedPredictionWindow ScopedPrediction(this, CurrentPredictionKey);
3945 Вызывает InvokeReplicatedEventWithPayload(EventType, AbilityHandle, AbilityOriginalPredictionKey, CurrentPredictionKey, VectorPayload)
```

<a id="sym-613976"></a>

## UAbilitySystemComponent::InvokeReplicatedEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3948 · function

```
bool UAbilitySystemComponent::InvokeReplicatedEvent(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,FPredictionKey CurrentPredictionKey)
```

AST · строки 3948–3964

```
3950 Объявляет — TSharedRef<FAbilityReplicatedDataCache> ReplicatedData = AbilityTargetDataMap.FindOrAdd(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey));
3952 Записывает в ReplicatedData->GenericEvents[(uint8)EventType].bTriggered значение true
3953 Записывает в ReplicatedData->PredictionKey значение CurrentPredictionKey
3955 Если (ReplicatedData->GenericEvents[EventType].Delegate.IsBound())
3957   Вызывает ReplicatedData->GenericEvents[EventType].Delegate.Broadcast()
3958   Возвращает true
3960 Иначе
3962   Возвращает false
```

<a id="sym-613977"></a>

## UAbilitySystemComponent::InvokeReplicatedEventWithPayload

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3966 · function

```
bool UAbilitySystemComponent::InvokeReplicatedEventWithPayload(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,FPredictionKey CurrentPredictionKey,FVector_NetQuantize100 VectorPayload)
```

AST · строки 3966–3982

```
3968 Объявляет — TSharedRef<FAbilityReplicatedDataCache> ReplicatedData = AbilityTargetDataMap.FindOrAdd(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey));
3969 Записывает в ReplicatedData->GenericEvents[(uint8)EventType].bTriggered значение true
3970 Записывает в ReplicatedData->GenericEvents[(uint8)EventType].VectorPayload значение VectorPayload
3971 Записывает в ReplicatedData->PredictionKey значение CurrentPredictionKey
3973 Если (ReplicatedData->GenericEvents[EventType].Delegate.IsBound())
3975   Вызывает ReplicatedData->GenericEvents[EventType].Delegate.Broadcast()
3976   Возвращает true
3978 Иначе
3980   Возвращает false
```

<a id="sym-613978"></a>

## UAbilitySystemComponent::ServerSetReplicatedEvent_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3984 · function

```
bool UAbilitySystemComponent::ServerSetReplicatedEvent_Validate(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,FPredictionKey CurrentPredictionKey)
```

AST · строки 3984–3991

```
3986 Если (EventType >= EAbilityGenericReplicatedEvent::MAX)
3988   Возвращает false
3990 Возвращает true
```

<a id="sym-613979"></a>

## UAbilitySystemComponent::ServerSetReplicatedEventWithPayload_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 3993 · function

```
bool UAbilitySystemComponent::ServerSetReplicatedEventWithPayload_Validate(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,FPredictionKey CurrentPredictionKey,FVector_NetQuantize100 VectorPayload)
```

AST · строки 3993–4000

```
3995 Если (EventType >= EAbilityGenericReplicatedEvent::MAX)
3997   Возвращает false
3999 Возвращает true
```

<a id="sym-613980"></a>

## UAbilitySystemComponent::ClientSetReplicatedEvent_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4002 · function

```
void UAbilitySystemComponent::ClientSetReplicatedEvent_Implementation(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

Передаёт управление InvokeReplicatedEvent с аргументами EventType, AbilityHandle, AbilityOriginalPredictionKey, ScopedPredictionKey. Сам вызов записан как отдельная инструкция.

AST · строки 4002–4005

```
4004 Вызывает InvokeReplicatedEvent(EventType, AbilityHandle, AbilityOriginalPredictionKey, ScopedPredictionKey)
```

<a id="sym-613981"></a>

## UAbilitySystemComponent::ServerSetReplicatedTargetData_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4007 · function

```
void UAbilitySystemComponent::ServerSetReplicatedTargetData_Implementation(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,const FGameplayAbilityTargetDataHandle & ReplicatedTargetDataHandle,FGameplayTag ApplicationTag,FPredictionKey CurrentPredictionKey)
```

AST · строки 4007–4031

```
4009 Объявляет — FScopedPredictionWindow ScopedPrediction(this, CurrentPredictionKey);
4012 Объявляет — TSharedRef<FAbilityReplicatedDataCache> ReplicatedData = AbilityTargetDataMap.FindOrAdd(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey));
4014 Если (ReplicatedData->TargetData.Num() > 0)
4016   Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(AbilityHandle);
4017   Если (Spec && Spec->Ability)
4020     Вызывает ABILITY_LOG(Display, TEXT("Ability %s is overriding pending replicated target data."), *Spec->Ability->GetName())
4024 Записывает в ReplicatedData->TargetData значение ReplicatedTargetDataHandle
4025 Записывает в ReplicatedData->ApplicationTag значение ApplicationTag
4026 Записывает в ReplicatedData->bTargetConfirmed значение true
4027 Записывает в ReplicatedData->bTargetCancelled значение false
4028 Записывает в ReplicatedData->PredictionKey значение CurrentPredictionKey
4030 Вызывает ReplicatedData->TargetSetDelegate.Broadcast(ReplicatedTargetDataHandle, ReplicatedData->ApplicationTag)
```

<a id="sym-613982"></a>

## UAbilitySystemComponent::ServerSetReplicatedTargetData_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4033 · function

```
bool UAbilitySystemComponent::ServerSetReplicatedTargetData_Validate(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,const FGameplayAbilityTargetDataHandle & ReplicatedTargetDataHandle,FGameplayTag ApplicationTag,FPredictionKey CurrentPredictionKey)
```

AST · строки 4033–4045

```
4036 Перебор — for (const TSharedPtr<FGameplayAbilityTargetData>& TgtData : ReplicatedTargetDataHandle.Data)
4038   Если (!ensure(TgtData.IsValid()))
4040     Возвращает false
4044 Возвращает true
```

<a id="sym-613983"></a>

## UAbilitySystemComponent::ServerSetReplicatedTargetDataCancelled_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4047 · function

```
void UAbilitySystemComponent::ServerSetReplicatedTargetDataCancelled_Implementation(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,FPredictionKey CurrentPredictionKey)
```

AST · строки 4047–4058

```
4049 Объявляет — FScopedPredictionWindow ScopedPrediction(this, CurrentPredictionKey);
4052 Объявляет — TSharedRef<FAbilityReplicatedDataCache> ReplicatedData = AbilityTargetDataMap.FindOrAdd(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey));
4054 Вызывает ReplicatedData->Reset()
4055 Записывает в ReplicatedData->bTargetCancelled значение true
4056 Записывает в ReplicatedData->PredictionKey значение CurrentPredictionKey
4057 Вызывает ReplicatedData->TargetCancelledDelegate.Broadcast()
```

<a id="sym-613984"></a>

## UAbilitySystemComponent::ServerSetReplicatedTargetDataCancelled_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4060 · function

```
bool UAbilitySystemComponent::ServerSetReplicatedTargetDataCancelled_Validate(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,FPredictionKey CurrentPredictionKey)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4060–4063

```
4062 Возвращает true
```

<a id="sym-613985"></a>

## UAbilitySystemComponent::CallAllReplicatedDelegatesIfSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4065 · function

```
void UAbilitySystemComponent::CallAllReplicatedDelegatesIfSet(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

AST · строки 4065–4088

```
4067 Объявляет — TSharedPtr<FAbilityReplicatedDataCache> CachedData = AbilityTargetDataMap.Find(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey));
4068 Если (CachedData.IsValid())
4070   Объявляет — FScopedPredictionWindow ScopedWindow(this, CachedData->PredictionKey, false);
4071   Если (CachedData->bTargetConfirmed)
4073     Вызывает CachedData->TargetSetDelegate.Broadcast(CachedData->TargetData, CachedData->ApplicationTag)
4075   Иначе
4075     Если (CachedData->bTargetCancelled)
4077       Вызывает CachedData->TargetCancelledDelegate.Broadcast()
4080   Цикл — for (int32 idx=0; idx < EAbilityGenericReplicatedEvent::MAX; ++idx)
4082     Если (CachedData->GenericEvents[idx].bTriggered)
4084       Вызывает CachedData->GenericEvents[idx].Delegate.Broadcast()
```

<a id="sym-613986"></a>

## UAbilitySystemComponent::CallReplicatedTargetDataDelegatesIfSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4090 · function

```
bool UAbilitySystemComponent::CallReplicatedTargetDataDelegatesIfSet(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

AST · строки 4090–4112

```
4092 Объявляет — bool CalledDelegate = false;
4093 Объявляет — TSharedPtr<FAbilityReplicatedDataCache> CachedData = AbilityTargetDataMap.Find(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey));
4094 Если (CachedData.IsValid())
4097   Объявляет — FScopedPredictionWindow ScopedWindow(this, CachedData->PredictionKey, false);
4099   Если (CachedData->bTargetConfirmed)
4101     Вызывает CachedData->TargetSetDelegate.Broadcast(CachedData->TargetData, CachedData->ApplicationTag)
4102     Записывает в CalledDelegate значение true
4104   Иначе
4104     Если (CachedData->bTargetCancelled)
4106       Вызывает CachedData->TargetCancelledDelegate.Broadcast()
4107       Записывает в CalledDelegate значение true
4111 Возвращает CalledDelegate
```

<a id="sym-613987"></a>

## UAbilitySystemComponent::CallReplicatedEventDelegateIfSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4114 · function

```
bool UAbilitySystemComponent::CallReplicatedEventDelegateIfSet(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

AST · строки 4114–4126

```
4116 Объявляет — TSharedPtr<FAbilityReplicatedDataCache> CachedData = AbilityTargetDataMap.Find(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey));
4117 Если (CachedData.IsValid() && CachedData->GenericEvents[EventType].bTriggered)
4119   Объявляет — FScopedPredictionWindow ScopedWindow(this, CachedData->PredictionKey, false);
4122   Вызывает CachedData->GenericEvents[EventType].Delegate.Broadcast()
4123   Возвращает true
4125 Возвращает false
```

<a id="sym-613988"></a>

## UAbilitySystemComponent::CallOrAddReplicatedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4128 · function

```
bool UAbilitySystemComponent::CallOrAddReplicatedDelegate(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,FSimpleMulticastDelegate::FDelegate Delegate)
```

AST · строки 4128–4143

```
4130 Объявляет — TSharedRef<FAbilityReplicatedDataCache> CachedData = AbilityTargetDataMap.FindOrAdd(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey));
4131 Если (CachedData->GenericEvents[EventType].bTriggered)
4133   Объявляет — FScopedPredictionWindow ScopedWindow(this, CachedData->PredictionKey, false);
4136   Вызывает Delegate.Execute()
4137   Возвращает true
4141 Вызывает CachedData->GenericEvents[EventType].Delegate.Add(Delegate)
4142 Возвращает false
```

<a id="sym-613989"></a>

## UAbilitySystemComponent::AbilityTargetDataSetDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4145 · function

```
FAbilityTargetDataSetDelegate & UAbilitySystemComponent::AbilityTargetDataSetDelegate(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

Границы Ctags · строки 4145–4148

```
4147 Возвращает AbilityTargetDataMap.FindOrAdd(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey))->TargetSetDelegate
```

<a id="sym-613990"></a>

## UAbilitySystemComponent::AbilityTargetDataCancelledDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4150 · function

```
FSimpleMulticastDelegate & UAbilitySystemComponent::AbilityTargetDataCancelledDelegate(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

Границы Ctags · строки 4150–4153

```
4152 Возвращает AbilityTargetDataMap.FindOrAdd(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey))->TargetCancelledDelegate
```

<a id="sym-613991"></a>

## UAbilitySystemComponent::AbilityReplicatedEventDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4155 · function

```
FSimpleMulticastDelegate & UAbilitySystemComponent::AbilityReplicatedEventDelegate(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

Границы Ctags · строки 4155–4158

```
4157 Возвращает AbilityTargetDataMap.FindOrAdd(FGameplayAbilitySpecHandleAndPredictionKey(AbilityHandle, AbilityOriginalPredictionKey))->GenericEvents[EventType].Delegate
```

<a id="sym-613992"></a>

## FScopedServerAbilityRPCBatcher::FScopedServerAbilityRPCBatcher

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4163 · function

```
FScopedServerAbilityRPCBatcher::FScopedServerAbilityRPCBatcher(UAbilitySystemComponent * InASC,FGameplayAbilitySpecHandle InAbilityHandle)
```

AST · строки 4163–4174

```
4164 Инициализирует — : ASC(InASC), AbilityHandle(InAbilityHandle), ScopedPredictionWindow(InASC)
4166 Если (ASC && AbilityHandle.IsValid() && ASC->ShouldDoServerAbilityRPCBatch())
4168   Вызывает ASC->BeginServerAbilityRPCBatch(InAbilityHandle)
4170 Иначе
4172   Записывает в ASC значение nullptr
```

<a id="sym-613993"></a>

## FScopedServerAbilityRPCBatcher::~FScopedServerAbilityRPCBatcher

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4176 · function

```
FScopedServerAbilityRPCBatcher::~FScopedServerAbilityRPCBatcher()
```

AST · строки 4176–4182

```
4178 Если (ASC)
4180   Вызывает ASC->EndServerAbilityRPCBatch(AbilityHandle)
```

<a id="sym-613994"></a>

## UAbilitySystemComponent::ServerAbilityRPCBatch_Validate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4184 · function

```
bool UAbilitySystemComponent::ServerAbilityRPCBatch_Validate(FServerAbilityRPCBatch BatchInfo)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4184–4187

```
4186 Возвращает true
```

<a id="sym-613995"></a>

## UAbilitySystemComponent::ServerAbilityRPCBatch_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4189 · function

```
void UAbilitySystemComponent::ServerAbilityRPCBatch_Implementation(FServerAbilityRPCBatch BatchInfo)
```

Передаёт управление ServerAbilityRPCBatch_Internal с аргументами BatchInfo. Сам вызов записан как отдельная инструкция.

AST · строки 4189–4192

```
4191 Вызывает ServerAbilityRPCBatch_Internal(BatchInfo)
```

<a id="sym-613996"></a>

## UAbilitySystemComponent::ServerAbilityRPCBatch_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4194 · function

```
void UAbilitySystemComponent::ServerAbilityRPCBatch_Internal(FServerAbilityRPCBatch & BatchInfo)
```

AST · строки 4194–4208

```
4196 Вызывает UE_CLOGF(AbilitySystemLogServerRPCBatching, LogAbilitySystem, Display, "::ServerAbilityRPCBatch_Implementation %ls %ls", *BatchInfo.AbilitySpecHandle.ToString(), *BatchInfo.PredictionKey.ToString())
4198 Вызывает ServerTryActivateAbility_Implementation(BatchInfo.AbilitySpecHandle, BatchInfo.InputPressed, BatchInfo.PredictionKey)
4199 Вызывает ServerSetReplicatedTargetData_Implementation(BatchInfo.AbilitySpecHandle, BatchInfo.PredictionKey, BatchInfo.TargetData, FGameplayTag(), BatchInfo.PredictionKey)
4201 Если (BatchInfo.Ended)
4204   Объявляет — FGameplayAbilityActivationInfo FakeInfo;
4205   Вызывает FakeInfo.ServerSetActivationPredictionKey(BatchInfo.PredictionKey)
4206   Вызывает ServerEndAbility(BatchInfo.AbilitySpecHandle, FakeInfo, BatchInfo.PredictionKey)
```

<a id="sym-613997"></a>

## UAbilitySystemComponent::BeginServerAbilityRPCBatch

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4210 · function

```
void UAbilitySystemComponent::BeginServerAbilityRPCBatch(FGameplayAbilitySpecHandle AbilityHandle)
```

AST · строки 4210–4224

```
4212 Вызывает UE_CLOGF(AbilitySystemLogServerRPCBatching, LogAbilitySystem, Display, "::BeginServerAbilityRPCBatch %ls", *AbilityHandle.ToString())
4214 Если (FServerAbilityRPCBatch* ExistingBatchData = LocalServerAbilityRPCBatchData.FindByKey(AbilityHandle))
4216   Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(AbilityHandle);
4217   Вызывает ABILITY_LOG(Warning, TEXT("::BeginServerAbilityRPCBatch called when there is already a batch started for ability (%s)"), Spec ? *GetNameSafe(Spec->Ability) : TEXT("INVALID"))
4218   Завершает вызов без значения
4222 Объявляет — FServerAbilityRPCBatch& NewBatchData = LocalServerAbilityRPCBatchData[LocalServerAbilityRPCBatchData.AddDefaulted()];
4223 Записывает в NewBatchData.AbilitySpecHandle значение AbilityHandle
```

<a id="sym-613998"></a>

## UAbilitySystemComponent::EndServerAbilityRPCBatch

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4226 · function

```
void UAbilitySystemComponent::EndServerAbilityRPCBatch(FGameplayAbilitySpecHandle AbilityHandle)
```

AST · строки 4226–4252

```
4229 Объявляет — int32 idx = LocalServerAbilityRPCBatchData.IndexOfByKey(AbilityHandle);
4230 Если (idx != INDEX_NONE)
4232   Вызывает UE_CLOGF(AbilitySystemLogServerRPCBatching, LogAbilitySystem, Display, "::EndServerAbilityRPCBatch. Calling ServerAbilityRPCBatch. Handle: %ls. PredictionKey: %ls.", *LocalServerAbilityRPCBatchData[idx].AbilitySpecHandle.ToString(), *LocalServerAbilityRPCBatchData[idx].PredictionKey.ToString())
4234   Объявляет — FServerAbilityRPCBatch& ThisBatch = LocalServerAbilityRPCBatchData[idx];
4235   Если (ThisBatch.Started)
4237     Если (ThisBatch.PredictionKey.IsValidKey() == false)
4239       Вызывает ABILITY_LOG(Warning, TEXT("::EndServerAbilityRPCBatch was started but has an invalid prediction key. Handle: %s. PredictionKey: %s."), *ThisBatch.AbilitySpecHandle.ToString(), *ThisBatch.PredictionKey.ToString())
4242     Вызывает ServerAbilityRPCBatch(ThisBatch)
4245   Вызывает LocalServerAbilityRPCBatchData.RemoveAt(idx, EAllowShrinking::No)
4247 Иначе
4249   Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(AbilityHandle);
4250   Вызывает ABILITY_LOG(Warning, TEXT("::EndServerAbilityRPCBatch called on ability %s when no batch has been started."), Spec ? *GetNameSafe(Spec->Ability) : TEXT("INVALID"))
```

<a id="sym-613999"></a>

## UAbilitySystemComponent::CallServerTryActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4254 · function

```
void UAbilitySystemComponent::CallServerTryActivateAbility(FGameplayAbilitySpecHandle AbilityHandle,bool InputPressed,FPredictionKey PredictionKey)
```

AST · строки 4254–4277

```
4256 Вызывает UE_CLOGF(AbilitySystemLogServerRPCBatching, LogAbilitySystem, Display, "::CallServerTryActivateAbility %ls %d %ls", *AbilityHandle.ToString(), InputPressed, *PredictionKey.ToString())
4259 Если (FServerAbilityRPCBatch* ExistingBatchData = LocalServerAbilityRPCBatchData.FindByKey(AbilityHandle))
4261   Если (ExistingBatchData->Started)
4263     Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(AbilityHandle);
4264     Вызывает ABILITY_LOG(Warning, TEXT("::CallServerTryActivateAbility called multiple times for ability (%s) during a single batch."), Spec ? *GetNameSafe(Spec->Ability) : TEXT("INVALID"))
4265     Завершает вызов без значения
4268   Записывает в ExistingBatchData->Started значение true
4269   Записывает в ExistingBatchData->InputPressed значение InputPressed
4270   Записывает в ExistingBatchData->PredictionKey значение PredictionKey
4272 Иначе
4274   Вызывает UE_CLOGF(AbilitySystemLogServerRPCBatching, LogAbilitySystem, Display, "    NO BATCH IN SCOPE")
4275   Вызывает ServerTryActivateAbility(AbilityHandle, InputPressed, PredictionKey)
```

<a id="sym-614000"></a>

## UAbilitySystemComponent::CallServerSetReplicatedTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/AbilitySystemComponent_Abilities.cpp, строка 4279 · function

```
void UAbilitySystemComponent::CallServerSetReplicatedTargetData(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,const FGameplayAbilityTargetDataHandle & ReplicatedTargetDataHandle,FGameplayTag ApplicationTag,FPredictionKey CurrentPredictionKey)
```

AST · строки 4279–4310

```
4281 Вызывает UE_CLOGF(AbilitySystemLogServerRPCBatching, LogAbilitySystem, Display, "::CallServerSetReplicatedTargetData %ls %ls %ls %ls %ls", *AbilityHandle.ToString(), *AbilityOriginalPredictionKey.ToString(), ReplicatedTargetDataHandle.IsValid(0) ? *ReplicatedTargetDataHandle.Get(0)->ToString() : TEXT("NULL"), *ApplicationTag.ToString(), *CurrentPredictionKey.ToString())
4285 Если (FServerAbilityRPCBatch* ExistingBatchData = LocalServerAbilityRPCBatchData.FindByKey(AbilityHandle))
4287   Если (!ExistingBatchData->Started)
4290     Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(AbilityHandle);
4291     Вызывает UE_CLOGF(AbilitySystemLogServerRPCBatching, LogAbilitySystem, Display, "::CallServerSetReplicatedTargetData called for ability (%ls) when CallServerTryActivateAbility has not been called", Spec ? *GetNameSafe(Spec->Ability) : TEXT("INVALID"))
4292     Вызывает ServerSetReplicatedTargetData(AbilityHandle, AbilityOriginalPredictionKey, ReplicatedTargetDataHandle, ApplicationTag, CurrentPredictionKey)
4293     Завершает вызов без значения
4296   Если (ExistingBatchData->PredictionKey.IsValidKey() == false)
4298     Объявляет — FGameplayAbilitySpec* Spec = FindAbilitySpecFromHandle(AbilityHandle);
4299     Вызывает ABILITY_LOG(Warning, TEXT("::CallServerSetReplicatedTargetData called for ability (%s) when the prediction key is not valid."), Spec ? *GetNameSafe(Spec->Ability) : TEXT("INVALID"))
4303   Записывает в ExistingBatchData->TargetData значение ReplicatedTargetDataHandle
4305 Иначе
4307   Вызывает ServerSetReplicatedTargetData(AbilityHandle, AbilityOriginalPredictionKey, ReplicatedTargetDataHandle, ApplicationTag, CurrentPredictionKey)
```

