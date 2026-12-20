# Записи 890001–891000

[По модулям](README.md) · [Предыдущий том](symbols-0890.md) · [Следующий том](symbols-0892.md)

<a id="sym-890001"></a>

## UPropertyAnimatorCoreBase::OnPreSaveWorld

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 627 · function

```
void UPropertyAnimatorCoreBase::OnPreSaveWorld(UWorld * InWorld,FObjectPreSaveContext InContext)
```

AST · строки 627–635

```
629 Если (InWorld != GetWorld())
631   Завершает вызов без значения
634 Вызывает RestoreProperties()
```

<a id="sym-890002"></a>

## UPropertyAnimatorCoreBase::OnPreBeginPIE

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 637 · function

```
void UPropertyAnimatorCoreBase::OnPreBeginPIE(bool bInSimulating)
```

Передаёт управление RestoreProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 637–640

```
639 Вызывает RestoreProperties()
```

<a id="sym-890003"></a>

## UPropertyAnimatorCoreBase::RestoreProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 643 · function

```
void UPropertyAnimatorCoreBase::RestoreProperties()
```

AST · строки 643–651

```
645 Объявляет — constexpr bool bResolve = false;
646 Объявляет — bool bResult = ForEachLinkedProperty<UPropertyAnimatorCoreContext>([](UPropertyAnimatorCoreContext* InOptions, const FPropertyAnimatorCoreData& InPropertyData) { InOptions->Restore(); return true; }, bResolve);
```

<a id="sym-890004"></a>

## UPropertyAnimatorCoreBase::RestoreProperties::__anon0f7d8dbf0602

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 647 · function

```
UPropertyAnimatorCoreBase::RestoreProperties::__anon0f7d8dbf0602(UPropertyAnimatorCoreContext* InOptions, const FPropertyAnimatorCoreData& InPropertyData)
```

Лямбда AST · строки 647–650

```
646 Захват лямбды — []
648 Вызывает InOptions->Restore()
649 Возвращает true
```

<a id="sym-890005"></a>

## UPropertyAnimatorCoreBase::SaveProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 653 · function

```
void UPropertyAnimatorCoreBase::SaveProperties()
```

AST · строки 653–661

```
655 Объявляет — constexpr bool bResolve = false;
656 Объявляет — bool bResult = ForEachLinkedProperty<UPropertyAnimatorCoreContext>([](UPropertyAnimatorCoreContext* InOptions, const FPropertyAnimatorCoreData& InPropertyData) { InOptions->Save(); return true; }, bResolve);
```

<a id="sym-890006"></a>

## UPropertyAnimatorCoreBase::SaveProperties::__anon0f7d8dbf0702

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 657 · function

```
UPropertyAnimatorCoreBase::SaveProperties::__anon0f7d8dbf0702(UPropertyAnimatorCoreContext* InOptions, const FPropertyAnimatorCoreData& InPropertyData)
```

Лямбда AST · строки 657–660

```
656 Захват лямбды — []
658 Вызывает InOptions->Save()
659 Возвращает true
```

<a id="sym-890007"></a>

## UPropertyAnimatorCoreBase::GetTimeSourceNames

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 663 · function

```
TArray<FName> UPropertyAnimatorCoreBase::GetTimeSourceNames() const
```

AST · строки 663–679

```
665 Объявляет — TArray<FName> TimeSourceNames;
667 Если (const UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
669   Перебор — for (UPropertyAnimatorCoreTimeSourceBase* TimeSource : AnimatorSubsystem->GetTimeSources())
671     Если (TimeSource && IsTimeSourceSupported(TimeSource))
673       Вызывает TimeSourceNames.Add(TimeSource->GetTimeSourceName())
678 Возвращает TimeSourceNames
```

<a id="sym-890008"></a>

## UPropertyAnimatorCoreBase::FindOrAddTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 681 · function

```
UPropertyAnimatorCoreTimeSourceBase * UPropertyAnimatorCoreBase::FindOrAddTimeSource(FName InTimeSourceName)
```

AST · строки 681–718

```
683 Если (IsTemplate())
685   Возвращает nullptr
688 Объявляет — UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
690 Если (!Subsystem || InTimeSourceName.IsNone())
692   Возвращает nullptr
696 Объявляет — UPropertyAnimatorCoreTimeSourceBase* NewTimeSource = nullptr;
698 Перебор — for (const TObjectPtr<UPropertyAnimatorCoreTimeSourceBase>& TimeSource : TimeSources)
700   Если (TimeSource && TimeSource->GetTimeSourceName() == InTimeSourceName)
702     Записывает в NewTimeSource значение TimeSource.Get()
707 Если (!NewTimeSource)
709   Записывает в NewTimeSource значение Subsystem->CreateNewTimeSource(InTimeSourceName, this)
711   Если (NewTimeSource)
713     Вызывает TimeSources.Add(NewTimeSource)
717 Возвращает NewTimeSource
```

<a id="sym-890009"></a>

## UPropertyAnimatorCoreBase::GetActiveTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 720 · function

```
UPropertyAnimatorCoreTimeSourceBase * UPropertyAnimatorCoreBase::GetActiveTimeSource() const
```

AST · строки 720–734

```
722 Объявляет — UPropertyAnimatorCoreTimeSourceBase* TimeSource = nullptr;
724 Если (bOverrideTimeSource)
726   Записывает в TimeSource значение ActiveTimeSource
728 Иначе
728   Если (const UPropertyAnimatorCoreComponent* AnimatorComponent = GetAnimatorComponent())
730     Записывает в TimeSource значение AnimatorComponent->GetAnimatorsActiveTimeSource()
733 Возвращает TimeSource
```

<a id="sym-890010"></a>

## UPropertyAnimatorCoreBase::SetAnimatorDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 736 · function

```
void UPropertyAnimatorCoreBase::SetAnimatorDisplayName(FName InName)
```

AST · строки 736–747

```
738 Если (AnimatorDisplayName == InName)
740   Завершает вызов без значения
743 Записывает в AnimatorDisplayName значение InName
744 Вызывает OnAnimatorDisplayNameChanged()
746 Вызывает OnAnimatorRenamedDelegate.Broadcast(GetAnimatorComponent(), this, EPropertyAnimatorCoreUpdateEvent::User)
```

<a id="sym-890011"></a>

## UPropertyAnimatorCoreBase::GetLinkedProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 749 · function

```
TSet<FPropertyAnimatorCoreData> UPropertyAnimatorCoreBase::GetLinkedProperties() const
```

AST · строки 749–762

```
751 Объявляет — TSet<FPropertyAnimatorCoreData> LinkedPropertiesSet;
753 Перебор — for (const TObjectPtr<UPropertyAnimatorCoreContext>& Options : LinkedProperties)
755   Если (Options)
757     Вызывает LinkedPropertiesSet.Emplace(Options->GetAnimatedProperty())
761 Возвращает LinkedPropertiesSet
```

<a id="sym-890012"></a>

## UPropertyAnimatorCoreBase::GetLinkedPropertiesCount

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 764 · function

```
int32 UPropertyAnimatorCoreBase::GetLinkedPropertiesCount() const
```

Возвращает результат LinkedProperties.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 764–767

```
766 Возвращает LinkedProperties.Num()
```

<a id="sym-890013"></a>

## UPropertyAnimatorCoreBase::LinkProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 769 · function

```
UPropertyAnimatorCoreContext * UPropertyAnimatorCoreBase::LinkProperty(const FPropertyAnimatorCoreData & InLinkProperty)
```

AST · строки 769–815

```
771 Объявляет — UPropertyAnimatorCoreContext* PropertyContext = nullptr;
773 Если (!InLinkProperty.IsResolved())
775   Возвращает PropertyContext
778 Объявляет — const UObject* Owner = InLinkProperty.GetOwner();
779 Объявляет — const AActor* OwningActor = GetTypedOuter<AActor>();
781 Если (Owner != OwningActor && !Owner->IsIn(OwningActor))
783   Возвращает PropertyContext
786 Объявляет — const EPropertyAnimatorPropertySupport Support = GetPropertySupport(InLinkProperty);
788 Если (Support == EPropertyAnimatorPropertySupport::None)
790   Возвращает PropertyContext
793 Если (IsPropertyLinked(InLinkProperty) || !GetInnerPropertiesLinked(InLinkProperty).IsEmpty())
795   Возвращает GetLinkedPropertyContext(InLinkProperty)
798 Объявляет — const TSubclassOf<UPropertyAnimatorCoreContext> ContextSubclass = GetPropertyContextClass(InLinkProperty);
799 Объявляет — const UClass* ContextClass = ContextSubclass.Get();
801 Если (!IsValid(ContextClass))
803   Возвращает PropertyContext
806 Записывает в PropertyContext значение NewObject<UPropertyAnimatorCoreContext>(this, ContextClass, NAME_None, RF_Transactional)
807 Вызывает PropertyContext->ConstructInternal(InLinkProperty)
809 Вызывает LinkedProperties.Add(PropertyContext)
810 Вызывает OnPropertyLinked(PropertyContext, Support)
812 Вызывает UPropertyAnimatorCoreBase::OnAnimatorPropertyLinkedDelegate.Broadcast(this, InLinkProperty)
814 Возвращает PropertyContext
```

<a id="sym-890014"></a>

## UPropertyAnimatorCoreBase::UnlinkProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 817 · function

```
bool UPropertyAnimatorCoreBase::UnlinkProperty(const FPropertyAnimatorCoreData & InUnlinkProperty)
```

AST · строки 817–834

```
819 Если (!IsPropertyLinked(InUnlinkProperty))
821   Возвращает false
824 Если (UPropertyAnimatorCoreContext* PropertyContext = GetLinkedPropertyContext(InUnlinkProperty))
826   Вызывает PropertyContext->Restore()
827   Вызывает LinkedProperties.Remove(PropertyContext)
828   Вызывает OnPropertyUnlinked(PropertyContext)
831 Вызывает UPropertyAnimatorCoreBase::OnAnimatorPropertyUnlinkedDelegate.Broadcast(this, InUnlinkProperty)
833 Возвращает true
```

<a id="sym-890015"></a>

## UPropertyAnimatorCoreBase::IsPropertyLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 836 · function

```
bool UPropertyAnimatorCoreBase::IsPropertyLinked(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 836–846

```
838 Возвращает LinkedProperties.ContainsByPredicate([&InPropertyData](const UPropertyAnimatorCoreContext* InOptions) { return InOptions && ( InOptions->GetAnimatedProperty() == InPropertyData || InOptions->GetAnimatedProperty().IsOwning(InPropertyData) ); })
```

<a id="sym-890016"></a>

## UPropertyAnimatorCoreBase::IsPropertyLinked::__anon0f7d8dbf0802

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 839 · function

```
UPropertyAnimatorCoreBase::IsPropertyLinked::__anon0f7d8dbf0802(const UPropertyAnimatorCoreContext* InOptions)
```

Лямбда AST · строки 839–845

```
838 Захват лямбды — [&InPropertyData]
840 Возвращает InOptions && ( InOptions->GetAnimatedProperty() == InPropertyData || InOptions->GetAnimatedProperty().IsOwning(InPropertyData) )
```

<a id="sym-890017"></a>

## UPropertyAnimatorCoreBase::IsPropertiesLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 848 · function

```
bool UPropertyAnimatorCoreBase::IsPropertiesLinked(const TSet<FPropertyAnimatorCoreData> & InProperties) const
```

AST · строки 848–859

```
850 Перебор — for (const FPropertyAnimatorCoreData& Property : InProperties)
852   Если (!IsPropertyLinked(Property))
854     Возвращает false
858 Возвращает !InProperties.IsEmpty()
```

<a id="sym-890018"></a>

## UPropertyAnimatorCoreBase::GetInnerPropertiesLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 861 · function

```
TSet<FPropertyAnimatorCoreData> UPropertyAnimatorCoreBase::GetInnerPropertiesLinked(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 861–879

```
863 Объявляет — TSet<FPropertyAnimatorCoreData> OutProperties;
865 Если (!InPropertyData.IsResolved())
867   Возвращает OutProperties
870 Перебор — for (const FPropertyAnimatorCoreData& LinkedProperty : GetLinkedProperties())
872   Если (InPropertyData.IsOwning(LinkedProperty))
874     Вызывает OutProperties.Add(LinkedProperty)
878 Возвращает OutProperties
```

<a id="sym-890019"></a>

## UPropertyAnimatorCoreComponent::AddAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 11 · function

```
UPropertyAnimatorCoreBase * UPropertyAnimatorCoreComponent::AddAnimator(const UClass * InAnimatorClass)
```

AST · строки 11–29

```
13 Если (!InAnimatorClass)
15   Возвращает nullptr
18 Объявляет — UPropertyAnimatorCoreBase* NewAnimator = NewObject<UPropertyAnimatorCoreBase>(this, InAnimatorClass, NAME_None, RF_Transactional);
20 Если (NewAnimator)
22   Записывает в PropertyAnimatorsInternal значение PropertyAnimators
23   Вызывает PropertyAnimators.Add(NewAnimator)
25   Вызывает OnAnimatorsChanged(EPropertyAnimatorCoreUpdateEvent::User)
28 Возвращает NewAnimator
```

<a id="sym-890020"></a>

## UPropertyAnimatorCoreComponent::CloneAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 31 · function

```
UPropertyAnimatorCoreBase * UPropertyAnimatorCoreComponent::CloneAnimator(UPropertyAnimatorCoreBase * InAnimator)
```

AST · строки 31–53

```
33 Объявляет — UPropertyAnimatorCoreBase* CloneAnimator = nullptr;
35 Если (!InAnimator)
37   Возвращает CloneAnimator
41 Объявляет — FObjectDuplicationParameters Parameters = InitStaticDuplicateObjectParams(InAnimator, this);
42 Записывает в CloneAnimator значение Cast<UPropertyAnimatorCoreBase>(StaticDuplicateObjectEx(Parameters))
45 Вызывает CloneAnimator->OnAnimatorEnabledChanged(EPropertyAnimatorCoreUpdateEvent::User)
47 Записывает в PropertyAnimatorsInternal значение PropertyAnimators
48 Вызывает PropertyAnimators.Add(CloneAnimator)
50 Вызывает OnAnimatorsChanged(EPropertyAnimatorCoreUpdateEvent::User)
52 Возвращает CloneAnimator
```

<a id="sym-890021"></a>

## UPropertyAnimatorCoreComponent::RemoveAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 55 · function

```
bool UPropertyAnimatorCoreComponent::RemoveAnimator(UPropertyAnimatorCoreBase * InAnimator)
```

AST · строки 55–68

```
57 Если (!PropertyAnimators.Contains(InAnimator))
59   Возвращает false
62 Записывает в PropertyAnimatorsInternal значение PropertyAnimators
63 Вызывает PropertyAnimators.Remove(InAnimator)
65 Вызывает OnAnimatorsChanged(EPropertyAnimatorCoreUpdateEvent::User)
67 Возвращает true
```

<a id="sym-890022"></a>

## UPropertyAnimatorCoreComponent::OnAnimatorsSetEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 70 · function

```
void UPropertyAnimatorCoreComponent::OnAnimatorsSetEnabled(const UWorld * InWorld,bool bInEnabled,bool bInTransact)
```

AST · строки 70–83

```
72 Если (GetWorld() == InWorld)
74   Ветка препроцессора — #if WITH_EDITOR
75     Если (bInTransact)
77       Вызывает Modify()
81   Вызывает SetAnimatorsEnabled(bInEnabled)
```

<a id="sym-890023"></a>

## UPropertyAnimatorCoreComponent::OnAnimatorsChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 85 · function

```
void UPropertyAnimatorCoreComponent::OnAnimatorsChanged(EPropertyAnimatorCoreUpdateEvent InType)
```

AST · строки 85–121

```
87 Объявляет — const TSet<TObjectPtr<UPropertyAnimatorCoreBase>> AnimatorsSet(PropertyAnimators);
88 Объявляет — const TSet<TObjectPtr<UPropertyAnimatorCoreBase>> AnimatorsInternalSet(PropertyAnimatorsInternal);
90 Объявляет — TSet<TObjectPtr<UPropertyAnimatorCoreBase>> RemovedAnimators = AnimatorsInternalSet.Difference(AnimatorsSet);
91 Объявляет — TSet<TObjectPtr<UPropertyAnimatorCoreBase>> AddedAnimators = AnimatorsSet.Difference(AnimatorsInternalSet);
92 Вызывает PropertyAnimatorsInternal.Empty()
94 Перебор — for (const TObjectPtr<UPropertyAnimatorCoreBase>& RemovedAnimator : RemovedAnimators)
96   Если (RemovedAnimator)
98     Ветка препроцессора — #if WITH_EDITOR
99       Вызывает RemovedAnimator->Modify()
102     Вызывает RemovedAnimator->SetAnimatorEnabled(false)
103     Вызывает RemovedAnimator->OnAnimatorRemoved(InType)
106 Перебор — for (const TObjectPtr<UPropertyAnimatorCoreBase>& AddedAnimator : AddedAnimators)
108   Если (AddedAnimator)
110     Ветка препроцессора — #if WITH_EDITOR
111       Вызывает AddedAnimator->Modify()
114     Вызывает AddedAnimator->SetAnimatorDisplayName(GetAnimatorName(AddedAnimator))
115     Вызывает AddedAnimator->OnAnimatorAdded(InType)
116     Вызывает AddedAnimator->SetAnimatorEnabled(true)
120 Вызывает OnAnimatorsEnabledChanged(InType)
```

<a id="sym-890024"></a>

## UPropertyAnimatorCoreComponent::OnAnimatorsEnabledChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 123 · function

```
void UPropertyAnimatorCoreComponent::OnAnimatorsEnabledChanged(EPropertyAnimatorCoreUpdateEvent InType)
```

AST · строки 123–150

```
125 Объявляет — const bool bEnableAnimators = ShouldAnimate();
127 Перебор — for (const TObjectPtr<UPropertyAnimatorCoreBase>& Animator : PropertyAnimators)
129   Если (!IsValid(Animator))
131     Переходит к следующей итерации — continue;
135   Если (bEnableAnimators && !Animator->GetAnimatorEnabled())
137     Переходит к следующей итерации — continue;
141   Если (!bEnableAnimators && !Animator->GetAnimatorEnabled())
143     Переходит к следующей итерации — continue;
146   Вызывает Animator->OnAnimatorEnabledChanged(InType)
149 Вызывает SetComponentTickEnabled(bEnableAnimators)
```

<a id="sym-890025"></a>

## UPropertyAnimatorCoreComponent::OnTimeSourceNameChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 152 · function

```
void UPropertyAnimatorCoreComponent::OnTimeSourceNameChanged()
```

AST · строки 152–165

```
154 Если (ActiveAnimatorsTimeSource)
156   Вызывает ActiveAnimatorsTimeSource->DeactivateTimeSource()
159 Записывает в ActiveAnimatorsTimeSource значение FindOrAddTimeSource(AnimatorsTimeSourceName)
161 Если (ActiveAnimatorsTimeSource)
163   Вызывает ActiveAnimatorsTimeSource->ActivateTimeSource()
```

<a id="sym-890026"></a>

## UPropertyAnimatorCoreComponent::FindOrAddTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 167 · function

```
UPropertyAnimatorCoreTimeSourceBase * UPropertyAnimatorCoreComponent::FindOrAddTimeSource(FName InTimeSourceName)
```

AST · строки 167–204

```
169 Если (IsTemplate())
171   Возвращает nullptr
174 Объявляет — UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
176 Если (!Subsystem || InTimeSourceName.IsNone())
178   Возвращает nullptr
182 Объявляет — UPropertyAnimatorCoreTimeSourceBase* NewTimeSource = nullptr;
184 Перебор — for (const TObjectPtr<UPropertyAnimatorCoreTimeSourceBase>& TimeSource : TimeSources)
186   Если (TimeSource && TimeSource->GetTimeSourceName() == InTimeSourceName)
188     Записывает в NewTimeSource значение TimeSource.Get()
193 Если (!NewTimeSource)
195   Записывает в NewTimeSource значение Subsystem->CreateNewTimeSource(InTimeSourceName, this)
197   Если (NewTimeSource)
199     Вызывает TimeSources.Add(NewTimeSource)
203 Возвращает NewTimeSource
```

<a id="sym-890027"></a>

## UPropertyAnimatorCoreComponent::ShouldAnimate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 206 · function

```
bool UPropertyAnimatorCoreComponent::ShouldAnimate() const
```

AST · строки 206–211

```
208 Возвращает bAnimatorsEnabled && !PropertyAnimators.IsEmpty() && !FMath::IsNearlyZero(AnimatorsMagnitude)
```

<a id="sym-890028"></a>

## UPropertyAnimatorCoreComponent::GetAnimatorName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 213 · function

```
FName UPropertyAnimatorCoreComponent::GetAnimatorName(const UPropertyAnimatorCoreBase * InAnimator)
```

AST · строки 213–229

```
215 Если (!InAnimator)
217   Возвращает NAME_None
220 Объявляет — FString NewAnimatorName = InAnimator->GetName();
222 Объявляет — const int32 Idx = NewAnimatorName.Find(InAnimator->GetAnimatorMetadata()->Name.ToString());
223 Если (Idx != INDEX_NONE)
225   Записывает в NewAnimatorName значение NewAnimatorName.RightChop(Idx)
228 Возвращает FName(NewAnimatorName)
```

<a id="sym-890029"></a>

## UPropertyAnimatorCoreComponent::OnComponentCreated

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 231 · function

```
void UPropertyAnimatorCoreComponent::OnComponentCreated()
```

AST · строки 231–249

```
233 Вызывает Super::OnComponentCreated()
235 Если (AActor* OwningActor = GetOwner())
238   Перебор — for (const TObjectPtr<UPropertyAnimatorCoreBase>& Animator : PropertyAnimators)
240     Если (Animator)
242       Вызывает Animator->RestoreProperties()
243       Вызывает Animator->ResolvePropertiesOwner(OwningActor)
248 Вызывает UPropertyAnimatorCoreBase::OnAnimatorAddedDelegate.Broadcast(this, nullptr, EPropertyAnimatorCoreUpdateEvent::User)
```

<a id="sym-890030"></a>

## UPropertyAnimatorCoreComponent::FindOrAdd

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 251 · function

```
UPropertyAnimatorCoreComponent * UPropertyAnimatorCoreComponent::FindOrAdd(AActor * InActor)
```

AST · строки 251–286

```
253 Если (!IsValid(InActor))
255   Возвращает nullptr
258 Если (UPropertyAnimatorCoreComponent* ExistingComponent = InActor->FindComponentByClass<UPropertyAnimatorCoreComponent>())
260   Возвращает ExistingComponent
263 Ветка препроцессора — #if WITH_EDITOR
264   Вызывает InActor->Modify()
267 Объявляет — const UClass* const ComponentClass = UPropertyAnimatorCoreComponent::StaticClass();
270 Объявляет — UPropertyAnimatorCoreComponent* const PropertyAnimatorComponent = NewObject<UPropertyAnimatorCoreComponent>(InActor , ComponentClass , MakeUniqueObjectName(InActor, ComponentClass, TEXT("PropertyAnimatorComponent")) , RF_Transactional);
276 Вызывает InActor->AddInstanceComponent(PropertyAnimatorComponent)
277 Вызывает PropertyAnimatorComponent->OnComponentCreated()
278 Вызывает PropertyAnimatorComponent->RegisterComponent()
280 Ветка препроцессора — #if WITH_EDITOR
282   Вызывает InActor->RerunConstructionScripts()
285 Возвращает PropertyAnimatorComponent
```

<a id="sym-890031"></a>

## UPropertyAnimatorCoreComponent::UPropertyAnimatorCoreComponent

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 288 · function

```
UPropertyAnimatorCoreComponent::UPropertyAnimatorCoreComponent()
```

AST · строки 288–303

```
290 Если (!IsTemplate())
292   Записывает в bTickInEditor значение true
293   Записывает в PrimaryComponentTick.bCanEverTick значение true
296   Вызывает UPropertyAnimatorCoreSubsystem::OnAnimatorsSetEnabledDelegate.AddUObject(this, &UPropertyAnimatorCoreComponent::OnAnimatorsSetEnabled)
298   Если (const UPropertyAnimatorCoreSettings* AnimatorSettings = UPropertyAnimatorCoreSettings::Get())
300     Вызывает SetAnimatorsTimeSourceName(AnimatorSettings->GetDefaultTimeSourceName())
```

<a id="sym-890032"></a>

## UPropertyAnimatorCoreComponent::SetAnimatorsEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 305 · function

```
void UPropertyAnimatorCoreComponent::SetAnimatorsEnabled(bool bInEnabled)
```

AST · строки 305–314

```
307 Если (bAnimatorsEnabled == bInEnabled)
309   Завершает вызов без значения
312 Записывает в bAnimatorsEnabled значение bInEnabled
313 Вызывает OnAnimatorsEnabledChanged(EPropertyAnimatorCoreUpdateEvent::User)
```

<a id="sym-890033"></a>

## UPropertyAnimatorCoreComponent::SetAnimatorsMagnitude

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 316 · function

```
void UPropertyAnimatorCoreComponent::SetAnimatorsMagnitude(float InMagnitude)
```

AST · строки 316–327

```
318 Записывает в InMagnitude значение FMath::Clamp(InMagnitude, 0.f, 1.f)
320 Если (FMath::IsNearlyEqual(AnimatorsMagnitude, InMagnitude))
322   Завершает вызов без значения
325 Записывает в AnimatorsMagnitude значение InMagnitude
326 Вызывает OnAnimatorsEnabledChanged(EPropertyAnimatorCoreUpdateEvent::User)
```

<a id="sym-890034"></a>

## UPropertyAnimatorCoreComponent::OnComponentDestroyed

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 329 · function

```
void UPropertyAnimatorCoreComponent::OnComponentDestroyed(bool bInDestroyingHierarchy)
```

AST · строки 329–339

```
331 Вызывает Super::OnComponentDestroyed(bInDestroyingHierarchy)
333 Записывает в PropertyAnimatorsInternal значение PropertyAnimators
334 Вызывает PropertyAnimators.Empty()
336 Вызывает OnAnimatorsChanged(EPropertyAnimatorCoreUpdateEvent::Destroyed)
338 Вызывает UPropertyAnimatorCoreBase::OnAnimatorRemovedDelegate.Broadcast(this, nullptr, EPropertyAnimatorCoreUpdateEvent::Destroyed)
```

<a id="sym-890035"></a>

## UPropertyAnimatorCoreComponent::TickComponent

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 341 · function

```
void UPropertyAnimatorCoreComponent::TickComponent(float InDeltaTime,ELevelTick InTickType,FActorComponentTickFunction * InTickFunction)
```

AST · строки 341–349

```
343 Вызывает Super::TickComponent(InDeltaTime, InTickType, InTickFunction)
345 Если (!EvaluateAnimators())
347   Вызывает SetComponentTickEnabled(false)
```

<a id="sym-890036"></a>

## UPropertyAnimatorCoreComponent::PostLoad

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 351 · function

```
void UPropertyAnimatorCoreComponent::PostLoad()
```

AST с фрагментами · строки 351–369

```
353 Вызывает Super::PostLoad()
355 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Migrate animators to new array property if (!Animators.IsEmpty() && PropertyAnimators.IsEmpty())
360 Записывает в PropertyAnimators значение Animators.Array()
361 Вызывает Animators.Empty()
364 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnTimeSourceNameChanged();
368 Вызывает UPropertyAnimatorCoreBase::OnAnimatorAddedDelegate.Broadcast(this, nullptr, EPropertyAnimatorCoreUpdateEvent::Load)
```

<a id="sym-890037"></a>

## UPropertyAnimatorCoreComponent::PostEditImport

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 371 · function

```
void UPropertyAnimatorCoreComponent::PostEditImport()
```

AST · строки 371–378

```
373 Вызывает Super::PostEditImport()
375 Вызывает OnTimeSourceNameChanged()
377 Вызывает UPropertyAnimatorCoreBase::OnAnimatorAddedDelegate.Broadcast(this, nullptr, EPropertyAnimatorCoreUpdateEvent::Duplicate)
```

<a id="sym-890038"></a>

## UPropertyAnimatorCoreComponent::PostDuplicate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 380 · function

```
void UPropertyAnimatorCoreComponent::PostDuplicate(EDuplicateMode::Type InMode)
```

AST · строки 380–387

```
382 Вызывает Super::PostDuplicate(InMode)
384 Вызывает OnTimeSourceNameChanged()
386 Вызывает UPropertyAnimatorCoreBase::OnAnimatorAddedDelegate.Broadcast(this, nullptr, EPropertyAnimatorCoreUpdateEvent::Duplicate)
```

<a id="sym-890039"></a>

## UPropertyAnimatorCoreComponent::GetAnimatorsEnabledPropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 390 · function

```
FName UPropertyAnimatorCoreComponent::GetAnimatorsEnabledPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UPropertyAnimatorCoreComponent, bAnimatorsEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreComponent, bAnimatorsEnabled)
```

<a id="sym-890040"></a>

## UPropertyAnimatorCoreComponent::GetPropertyAnimatorsPropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 395 · function

```
FName UPropertyAnimatorCoreComponent::GetPropertyAnimatorsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UPropertyAnimatorCoreComponent, PropertyAnimators. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreComponent, PropertyAnimators)
```

<a id="sym-890041"></a>

## UPropertyAnimatorCoreComponent::PreEditUndo

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 400 · function

```
void UPropertyAnimatorCoreComponent::PreEditUndo()
```

AST · строки 400–405

```
402 Вызывает Super::PreEditUndo()
404 Записывает в PropertyAnimatorsInternal значение PropertyAnimators
```

<a id="sym-890042"></a>

## UPropertyAnimatorCoreComponent::PostEditUndo

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 407 · function

```
void UPropertyAnimatorCoreComponent::PostEditUndo()
```

AST · строки 407–417

```
409 Вызывает Super::PostEditUndo()
411 Если (!bRegistered && IsValidChecked(this))
413   Вызывает UPropertyAnimatorCoreBase::OnAnimatorAddedDelegate.Broadcast(this, nullptr, EPropertyAnimatorCoreUpdateEvent::Undo)
416 Вызывает OnAnimatorsChanged(EPropertyAnimatorCoreUpdateEvent::Undo)
```

<a id="sym-890043"></a>

## UPropertyAnimatorCoreComponent::PreEditChange

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 419 · function

```
void UPropertyAnimatorCoreComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 419–429

```
421 Вызывает Super::PreEditChange(PropertyAboutToChange)
423 Объявляет — const FName MemberName = PropertyAboutToChange ? PropertyAboutToChange->GetFName() : NAME_None;
425 Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreComponent, PropertyAnimators))
427   Записывает в PropertyAnimatorsInternal значение PropertyAnimators
```

<a id="sym-890044"></a>

## UPropertyAnimatorCoreComponent::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 431 · function

```
void UPropertyAnimatorCoreComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 431–450

```
433 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
435 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
437 Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreComponent, bAnimatorsEnabled) || MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreComponent, AnimatorsMagnitude))
440   Вызывает OnAnimatorsEnabledChanged(EPropertyAnimatorCoreUpdateEvent::User)
442 Иначе
442   Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreComponent, PropertyAnimators))
444     Вызывает OnAnimatorsChanged(EPropertyAnimatorCoreUpdateEvent::User)
446   Иначе
446     Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreComponent, AnimatorsTimeSourceName))
448       Вызывает OnTimeSourceNameChanged()
```

<a id="sym-890045"></a>

## UPropertyAnimatorCoreComponent::SetAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 453 · function

```
void UPropertyAnimatorCoreComponent::SetAnimators(const TArray<TObjectPtr<UPropertyAnimatorCoreBase>> & InAnimators)
```

AST · строки 453–458

```
455 Записывает в PropertyAnimatorsInternal значение PropertyAnimators
456 Записывает в PropertyAnimators значение InAnimators
457 Вызывает OnAnimatorsChanged(EPropertyAnimatorCoreUpdateEvent::User)
```

<a id="sym-890046"></a>

## UPropertyAnimatorCoreComponent::SetAnimatorsTimeSourceName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 460 · function

```
void UPropertyAnimatorCoreComponent::SetAnimatorsTimeSourceName(FName InTimeSourceName)
```

AST · строки 460–475

```
462 Если (AnimatorsTimeSourceName == InTimeSourceName)
464   Завершает вызов без значения
467 Объявляет — const TArray<FName> TimeSourceNames = GetTimeSourceNames();
468 Если (!TimeSourceNames.Contains(InTimeSourceName))
470   Завершает вызов без значения
473 Записывает в AnimatorsTimeSourceName значение InTimeSourceName
474 Вызывает OnTimeSourceNameChanged()
```

<a id="sym-890047"></a>

## UPropertyAnimatorCoreComponent::ForEachAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 477 · function

```
void UPropertyAnimatorCoreComponent::ForEachAnimator(const TFunctionRef<bool (UPropertyAnimatorCoreBase *)> InFunction) const
```

AST · строки 477–489

```
479 Перебор — for (const TObjectPtr<UPropertyAnimatorCoreBase>& Animator : PropertyAnimators)
481   Если (Animator)
483     Если (!InFunction(Animator))
485       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-890048"></a>

## UPropertyAnimatorCoreComponent::EvaluateAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 491 · function

```
bool UPropertyAnimatorCoreComponent::EvaluateAnimators()
```

AST · строки 491–561

```
493 Если (!ShouldAnimate())
495   Возвращает false
498 Если (UE::IsSavingPackage(this))
500   Возвращает true
503 Объявляет — const UWorld* World = GetWorld();
504 Объявляет — const bool bIsSupportedWorld = IsValid(World) && (World->IsGameWorld() || World->IsEditorWorld());
506 Если (!bIsSupportedWorld || !ActiveAnimatorsTimeSource)
508   Возвращает false
511 Объявляет — FInstancedPropertyBag Parameters;
513 Объявляет — FPropertyAnimatorCoreTimeSourceEvaluationData GlobalEvaluationData;
514 Объявляет — EPropertyAnimatorCoreTimeSourceResult GlobalTimeResult = ActiveAnimatorsTimeSource->FetchEvaluationData(GlobalEvaluationData);
516 Перебор — for (const TObjectPtr<UPropertyAnimatorCoreBase>& Animator : PropertyAnimators)
518   Если (!IsValid(Animator) || !Animator->GetAnimatorEnabled())
520     Переходит к следующей итерации — continue;
523   Объявляет — UPropertyAnimatorCoreTimeSourceBase* AnimatorTimeSource = Animator->GetActiveTimeSource();
525   Если (!AnimatorTimeSource)
527     Переходит к следующей итерации — continue;
530   Объявляет — FPropertyAnimatorCoreTimeSourceEvaluationData AnimatorEvaluationData = GlobalEvaluationData;
531   Объявляет — EPropertyAnimatorCoreTimeSourceResult AnimatorTimeResult = GlobalTimeResult;
533   Если (Animator->GetOverrideTimeSource())
535     Записывает в AnimatorTimeResult значение AnimatorTimeSource->FetchEvaluationData(AnimatorEvaluationData)
538   Если (AnimatorTimeResult != EPropertyAnimatorCoreTimeSourceResult::Evaluate)
540     Если (AnimatorTimeResult == EPropertyAnimatorCoreTimeSourceResult::Idle)
542       Вызывает Animator->OnTimeSourceEnterIdleState()
545     Переходит к следующей итерации — continue;
549   Вызывает Parameters.Reset()
551   Вызывает Parameters.AddProperty(UPropertyAnimatorCoreBase::MagnitudeParameterName, EPropertyBagPropertyType::Float)
552   Вызывает Parameters.SetValueFloat(UPropertyAnimatorCoreBase::MagnitudeParameterName, AnimatorsMagnitude * AnimatorEvaluationData.Magnitude)
554   Вызывает Parameters.AddProperty(UPropertyAnimatorCoreBase::TimeElapsedParameterName, EPropertyBagPropertyType::Double)
555   Вызывает Parameters.SetValueDouble(UPropertyAnimatorCoreBase::TimeElapsedParameterName, AnimatorEvaluationData.TimeElapsed)
557   Вызывает Animator->EvaluateAnimator(Parameters)
560 Возвращает true
```

<a id="sym-890049"></a>

## UPropertyAnimatorCoreComponent::GetTimeSourceNames

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Components/PropertyAnimatorCoreComponent.cpp, строка 563 · function

```
TArray<FName> UPropertyAnimatorCoreComponent::GetTimeSourceNames() const
```

AST · строки 563–573

```
565 Объявляет — TArray<FName> TimeSourceNames;
567 Если (const UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
569   Записывает в TimeSourceNames значение AnimatorSubsystem->GetTimeSourceNames()
572 Возвращает TimeSourceNames
```

<a id="sym-890050"></a>

## UPropertyAnimatorCoreAnimatorPreset::IsPresetApplied

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreAnimatorPreset.cpp, строка 8 · function

```
bool UPropertyAnimatorCoreAnimatorPreset::IsPresetApplied(const UPropertyAnimatorCoreBase * InAnimator) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 8–11

```
10 Возвращает false
```

<a id="sym-890051"></a>

## UPropertyAnimatorCoreAnimatorPreset::IsPresetSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreAnimatorPreset.cpp, строка 13 · function

```
bool UPropertyAnimatorCoreAnimatorPreset::IsPresetSupported(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator) const
```

AST · строки 13–16

```
15 Возвращает InAnimator && InAnimator->IsA(TargetAnimatorClass)
```

<a id="sym-890052"></a>

## UPropertyAnimatorCoreAnimatorPreset::ApplyPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreAnimatorPreset.cpp, строка 18 · function

```
bool UPropertyAnimatorCoreAnimatorPreset::ApplyPreset(UPropertyAnimatorCoreBase * InAnimator)
```

AST · строки 18–26

```
20 Если (InAnimator->IsTemplate() || !AnimatorPreset.IsValid())
22   Возвращает false
25 Возвращает InAnimator->ImportPreset(this, AnimatorPreset.ToSharedRef())
```

<a id="sym-890053"></a>

## UPropertyAnimatorCoreAnimatorPreset::UnapplyPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreAnimatorPreset.cpp, строка 28 · function

```
bool UPropertyAnimatorCoreAnimatorPreset::UnapplyPreset(UPropertyAnimatorCoreBase * InAnimator)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–31

```
30 Возвращает false
```

<a id="sym-890054"></a>

## UPropertyAnimatorCoreAnimatorPreset::CreatePreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreAnimatorPreset.cpp, строка 33 · function

```
void UPropertyAnimatorCoreAnimatorPreset::CreatePreset(FName InName,const TArray<IPropertyAnimatorCorePresetable * > & InPresetableItem)
```

AST · строки 33–51

```
35 Вызывает Super::CreatePreset(InName, InPresetableItem)
37 Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> ItemArchive;
39 Если (InPresetableItem[0] && InPresetableItem[0]->ExportPreset(this, ItemArchive) && ItemArchive.IsValid())
43   Объявляет — FString OutputString;
44   Если (ItemArchive->ToString(OutputString))
46     Записывает в PresetVersion значение 0
47     Записывает в PresetFormat значение ItemArchive->GetImplementationType()
48     Записывает в PresetContent значение OutputString
```

<a id="sym-890055"></a>

## UPropertyAnimatorCoreAnimatorPreset::LoadPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreAnimatorPreset.cpp, строка 53 · function

```
bool UPropertyAnimatorCoreAnimatorPreset::LoadPreset()
```

AST · строки 53–77

```
55 Если (PresetContent.IsEmpty())
57   Возвращает false
60 Объявляет — TSharedRef<FPropertyAnimatorCorePresetObjectArchive> ObjectArchive = GetArchiveImplementation()->CreateObject();
61 Если (!ObjectArchive->FromString(PresetContent))
63   Возвращает false
66 Объявляет — FString Class;
67 Вызывает ObjectArchive->Get(TEXT("AnimatorClass"), Class)
69 Если (UClass* AnimatorClass = LoadObject<UClass>(nullptr, *Class))
71   Записывает в TargetAnimatorClass значение AnimatorClass
72   Записывает в AnimatorPreset значение ObjectArchive
73   Возвращает true
76 Возвращает false
```

<a id="sym-890056"></a>

## UPropertyAnimatorCoreAnimatorPreset::GetAnimatorTemplate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreAnimatorPreset.cpp, строка 79 · function

```
UPropertyAnimatorCoreBase * UPropertyAnimatorCoreAnimatorPreset::GetAnimatorTemplate() const
```

Возвращает результат TargetAnimatorClass.GetDefaultObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает TargetAnimatorClass.GetDefaultObject()
```

<a id="sym-890057"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 13 · function

```
TSharedPtr<FPropertyAnimatorCorePresetJsonArchiveImplementation> FPropertyAnimatorCorePresetJsonArchiveImplementation::Get()
```

AST · строки 13–21

```
15 Если (!Instance.IsValid())
17   Записывает в Instance значение MakeShared<FPropertyAnimatorCorePresetJsonArchiveImplementation>()
20 Возвращает Instance
```

<a id="sym-890058"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateObject

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 23 · function

```
TSharedRef<FPropertyAnimatorCorePresetObjectArchive> FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateObject()
```

AST · строки 23–26

```
25 Возвращает MakeShared<FPropertyAnimatorCorePresetJsonObjectArchive>()
```

<a id="sym-890059"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateArray

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 28 · function

```
TSharedRef<FPropertyAnimatorCorePresetArrayArchive> FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateArray()
```

AST · строки 28–31

```
30 Возвращает MakeShared<FPropertyAnimatorCorePresetJsonArrayArchive>()
```

<a id="sym-890060"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 33 · function

```
TSharedRef<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue(bool bInValue)
```

AST · строки 33–36

```
35 Возвращает MakeShared<FPropertyAnimatorCorePresetJsonValueArchive>(bInValue)
```

<a id="sym-890061"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 38 · function

```
TSharedRef<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue(const FString & InValue)
```

AST · строки 38–41

```
40 Возвращает MakeShared<FPropertyAnimatorCorePresetJsonValueArchive>(InValue)
```

<a id="sym-890062"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 43 · function

```
TSharedRef<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue(uint64 InValue)
```

AST · строки 43–46

```
45 Возвращает MakeShared<FPropertyAnimatorCorePresetJsonValueArchive>(InValue)
```

<a id="sym-890063"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 48 · function

```
TSharedRef<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue(int64 InValue)
```

AST · строки 48–51

```
50 Возвращает MakeShared<FPropertyAnimatorCorePresetJsonValueArchive>(InValue)
```

<a id="sym-890064"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 53 · function

```
TSharedRef<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue(double InValue)
```

AST · строки 53–56

```
55 Возвращает MakeShared<FPropertyAnimatorCorePresetJsonValueArchive>(InValue)
```

<a id="sym-890065"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::FPropertyAnimatorCorePresetJsonObjectArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 58 · function

```
FPropertyAnimatorCorePresetJsonObjectArchive::FPropertyAnimatorCorePresetJsonObjectArchive()
```

AST · строки 58–61

```
60 Записывает в JsonObject значение MakeShared<FJsonObject>()
```

<a id="sym-890066"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::FPropertyAnimatorCorePresetJsonObjectArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 63 · function

```
FPropertyAnimatorCorePresetJsonObjectArchive::FPropertyAnimatorCorePresetJsonObjectArchive(TSharedRef<FJsonObject> InJsonObject)
```

Выполняет присваивание JsonObject из InJsonObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в JsonObject значение InJsonObject
```

<a id="sym-890067"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Remove

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 68 · function

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Remove(const FString & InKey)
```

AST · строки 68–77

```
70 Если (!JsonObject->HasField(InKey))
72   Возвращает false
75 Вызывает JsonObject->RemoveField(InKey)
76 Возвращает true
```

<a id="sym-890068"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Clear

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 79 · function

```
void FPropertyAnimatorCorePresetJsonObjectArchive::Clear()
```

Передаёт управление JsonObject->Values.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает JsonObject->Values.Empty()
```

<a id="sym-890069"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 84 · function

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Set(const FString & InKey,TSharedRef<FPropertyAnimatorCorePresetArchive> InValue)
```

AST с фрагментами · строки 84–102

```
86 Вызывает check(InValue->GetImplementationType().IsEqual(GetImplementationType()))
88 Если (const FPropertyAnimatorCorePresetJsonArrayArchive* Array = static_cast<FPropertyAnimatorCorePresetJsonArrayArchive*>(InValue->AsMutableArray().Get()))
90   Вызывает JsonObject->SetArrayField(InKey, Array->GetJsonValues())
92 Иначе
92   Если (const FPropertyAnimatorCorePresetJsonObjectArchive* Object = static_cast<FPropertyAnimatorCorePresetJsonObjectArchive*>(InValue->AsMutableObject().Get()))
94     Вызывает JsonObject->SetObjectField(InKey, Object->GetJsonObject())
96   Иначе
96     Если (const FPropertyAnimatorCorePresetJsonValueArchive* Value = static_cast<FPropertyAnimatorCorePresetJsonValueArchive*>(InValue->AsMutableValue().Get()))
98       Вызывает JsonObject->SetField(InKey, Value->GetJsonValue())
101 Возвращает true
```

<a id="sym-890070"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 104 · function

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Set(const FString & InKey,bool bInValue)
```

AST · строки 104–107

```
106 Возвращает Set(InKey, GetImplementation()->CreateValue(bInValue))
```

<a id="sym-890071"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 109 · function

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Set(const FString & InKey,uint64 InValue)
```

AST · строки 109–112

```
111 Возвращает Set(InKey, GetImplementation()->CreateValue(InValue))
```

<a id="sym-890072"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 114 · function

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Set(const FString & InKey,int64 InValue)
```

AST · строки 114–117

```
116 Возвращает Set(InKey, GetImplementation()->CreateValue(InValue))
```

<a id="sym-890073"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 119 · function

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Set(const FString & InKey,double InValue)
```

AST · строки 119–122

```
121 Возвращает Set(InKey, GetImplementation()->CreateValue(InValue))
```

<a id="sym-890074"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 124 · function

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Set(const FString & InKey,const FString & InValue)
```

AST · строки 124–127

```
126 Возвращает Set(InKey, GetImplementation()->CreateValue(InValue))
```

<a id="sym-890075"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 129 · function

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Get(const FString & InKey,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 129–156

```
131 Объявляет — TSharedPtr<FJsonValue> JsonValue = JsonObject->TryGetField(InKey);
133 Если (!JsonValue.IsValid())
135   Возвращает false
138 Если (JsonValue->Type == EJson::Array)
140   Записывает в OutValue значение MakeShared<FPropertyAnimatorCorePresetJsonArrayArchive>(JsonValue->AsArray())
142 Иначе
142   Если (JsonValue->Type == EJson::Object)
144     Записывает в OutValue значение MakeShared<FPropertyAnimatorCorePresetJsonObjectArchive>(JsonValue->AsObject().ToSharedRef())
146   Иначе
146     Если (JsonValue->Type != EJson::None)
148       Записывает в OutValue значение MakeShared<FPropertyAnimatorCorePresetJsonValueArchive>(JsonValue.ToSharedRef())
150     Иначе
152       Возвращает false
155 Возвращает true
```

<a id="sym-890076"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 158 · function

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Get(const FString & InKey,bool & bOutValue) const
```

AST · строки 158–165

```
160 Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> Value;
162 Возвращает Get(InKey, Value) && Value->IsValue() && Value->AsMutableValue()->Get(bOutValue)
```

<a id="sym-890077"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 167 · function

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Get(const FString & InKey,uint64 & OutValue) const
```

AST · строки 167–174

```
169 Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> Value;
171 Возвращает Get(InKey, Value) && Value->IsValue() && Value->AsMutableValue()->Get(OutValue)
```

<a id="sym-890078"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 176 · function

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Get(const FString & InKey,int64 & OutValue) const
```

AST · строки 176–183

```
178 Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> Value;
180 Возвращает Get(InKey, Value) && Value->IsValue() && Value->AsMutableValue()->Get(OutValue)
```

<a id="sym-890079"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 185 · function

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Get(const FString & InKey,double & OutValue) const
```

AST · строки 185–192

```
187 Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> Value;
189 Возвращает Get(InKey, Value) && Value->IsValue() && Value->AsMutableValue()->Get(OutValue)
```

<a id="sym-890080"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 194 · function

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Get(const FString & InKey,FString & OutValue) const
```

AST · строки 194–201

```
196 Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> Value;
198 Возвращает Get(InKey, Value) && Value->IsValue() && Value->AsMutableValue()->Get(OutValue)
```

<a id="sym-890081"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::ToString

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 203 · function

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::ToString(FString & OutString) const
```

AST · строки 203–207

```
205 Объявляет — const TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&OutString);
206 Возвращает JsonObject.IsValid() && FJsonSerializer::Serialize(JsonObject.ToSharedRef(), JsonWriter)
```

<a id="sym-890082"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::FromString

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 209 · function

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::FromString(const FString & InString)
```

AST · строки 209–213

```
211 Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(InString);
212 Возвращает FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid()
```

<a id="sym-890083"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::GetImplementation

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 215 · function

```
TSharedRef<FPropertyAnimatorCorePresetArchiveImplementation> FPropertyAnimatorCorePresetJsonObjectArchive::GetImplementation() const
```

AST · строки 215–218

```
217 Возвращает FPropertyAnimatorCorePresetJsonArchiveImplementation::Get().ToSharedRef()
```

<a id="sym-890084"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::FPropertyAnimatorCorePresetJsonArrayArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 220 · function

```
FPropertyAnimatorCorePresetJsonArrayArchive::FPropertyAnimatorCorePresetJsonArrayArchive(const TArray<TSharedPtr<FJsonValue>> & InJsonArray)
```

Выполняет присваивание JsonValues из InJsonArray. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–223

```
222 Записывает в JsonValues значение InJsonArray
```

<a id="sym-890085"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 225 · function

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Get(int32 InIndex,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 225–250

```
227 Если (!JsonValues.IsValidIndex(InIndex) || !JsonValues[InIndex].IsValid())
229   Возвращает false
232 Если (JsonValues[InIndex]->Type == EJson::Array)
234   Записывает в OutValue значение MakeShared<FPropertyAnimatorCorePresetJsonArrayArchive>(JsonValues[InIndex]->AsArray())
236 Иначе
236   Если (JsonValues[InIndex]->Type == EJson::Object)
238     Записывает в OutValue значение MakeShared<FPropertyAnimatorCorePresetJsonObjectArchive>(JsonValues[InIndex]->AsObject().ToSharedRef())
240   Иначе
240     Если (JsonValues[InIndex]->Type != EJson::None)
242       Записывает в OutValue значение MakeShared<FPropertyAnimatorCorePresetJsonValueArchive>(JsonValues[InIndex].ToSharedRef())
244     Иначе
246       Возвращает false
249 Возвращает true
```

<a id="sym-890086"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Num

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 252 · function

```
int32 FPropertyAnimatorCorePresetJsonArrayArchive::Num() const
```

Возвращает результат JsonValues.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает JsonValues.Num()
```

<a id="sym-890087"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Remove

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 257 · function

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Remove(int32 InIndex)
```

AST · строки 257–266

```
259 Если (!JsonValues.IsValidIndex(InIndex))
261   Возвращает false
264 Вызывает JsonValues.RemoveAt(InIndex)
265 Возвращает true
```

<a id="sym-890088"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Clear

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 268 · function

```
void FPropertyAnimatorCorePresetJsonArrayArchive::Clear()
```

Передаёт управление JsonValues.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает JsonValues.Empty()
```

<a id="sym-890089"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 273 · function

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Add(TSharedRef<FPropertyAnimatorCorePresetArchive> InValue)
```

AST с фрагментами · строки 273–291

```
275 Вызывает check(InValue->GetImplementationType().IsEqual(GetImplementationType()))
277 Если (FPropertyAnimatorCorePresetJsonArrayArchive* Array = static_cast<FPropertyAnimatorCorePresetJsonArrayArchive*>(InValue->AsMutableArray().Get()))
279   Вызывает JsonValues.Add(MakeShared<FJsonValueArray>(Array->GetJsonValues()))
281 Иначе
281   Если (FPropertyAnimatorCorePresetJsonObjectArchive* Object = static_cast<FPropertyAnimatorCorePresetJsonObjectArchive*>(InValue->AsMutableObject().Get()))
283     Вызывает JsonValues.Add(MakeShared<FJsonValueObject>(Object->GetJsonObject()))
285   Иначе
285     Если (FPropertyAnimatorCorePresetJsonValueArchive* Value = static_cast<FPropertyAnimatorCorePresetJsonValueArchive*>(InValue->AsMutableValue().Get()))
287       Вызывает JsonValues.Add(Value->GetJsonValue())
290 Возвращает true
```

<a id="sym-890090"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 293 · function

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Add(bool bInValue)
```

AST · строки 293–296

```
295 Возвращает Add(GetImplementation()->CreateValue(bInValue))
```

<a id="sym-890091"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 298 · function

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Add(uint64 InValue)
```

AST · строки 298–301

```
300 Возвращает Add(GetImplementation()->CreateValue(InValue))
```

<a id="sym-890092"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 303 · function

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Add(int64 InValue)
```

AST · строки 303–306

```
305 Возвращает Add(GetImplementation()->CreateValue(InValue))
```

<a id="sym-890093"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 308 · function

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Add(double InValue)
```

AST · строки 308–311

```
310 Возвращает Add(GetImplementation()->CreateValue(InValue))
```

<a id="sym-890094"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 313 · function

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Add(const FString & InValue)
```

AST · строки 313–316

```
315 Возвращает Add(GetImplementation()->CreateValue(InValue))
```

<a id="sym-890095"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::FromString

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 318 · function

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::FromString(const FString & InString)
```

AST · строки 318–322

```
320 Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(InString);
321 Возвращает FJsonSerializer::Deserialize(JsonReader, JsonValues)
```

<a id="sym-890096"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::ToString

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 324 · function

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::ToString(FString & OutString) const
```

AST · строки 324–328

```
326 Объявляет — const TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&OutString);
327 Возвращает FJsonSerializer::Serialize(JsonValues, JsonWriter)
```

<a id="sym-890097"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::GetImplementation

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 330 · function

```
TSharedRef<FPropertyAnimatorCorePresetArchiveImplementation> FPropertyAnimatorCorePresetJsonArrayArchive::GetImplementation() const
```

AST · строки 330–333

```
332 Возвращает FPropertyAnimatorCorePresetJsonArchiveImplementation::Get().ToSharedRef()
```

<a id="sym-890098"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 335 · function

```
FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive(bool bInValue)
```

AST · строки 335–338

```
337 Записывает в JsonValue значение MakeShared<FJsonValueBoolean>(bInValue)
```

<a id="sym-890099"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 340 · function

```
FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive(uint64 InValue)
```

AST · строки 340–343

```
342 Записывает в JsonValue значение MakeShared<FJsonValueNumber>(InValue)
```

<a id="sym-890100"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 345 · function

```
FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive(int64 InValue)
```

AST · строки 345–348

```
347 Записывает в JsonValue значение MakeShared<FJsonValueNumber>(InValue)
```

<a id="sym-890101"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 350 · function

```
FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive(double InValue)
```

AST · строки 350–353

```
352 Записывает в JsonValue значение MakeShared<FJsonValueNumber>(InValue)
```

<a id="sym-890102"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 355 · function

```
FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive(const FString & InValue)
```

AST · строки 355–358

```
357 Записывает в JsonValue значение MakeShared<FJsonValueString>(InValue)
```

<a id="sym-890103"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 360 · function

```
FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive(TSharedRef<FJsonValue> InJsonValue)
```

AST с фрагментами · строки 360–364

```
362 Обновляет check(InJsonValue->Type != EJson::Array && InJsonValue->Type != EJson::Object && InJsonValue->Type != EJson::None) операцией JsonValue = с InJsonValue
```

<a id="sym-890104"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::FromString

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 366 · function

```
bool FPropertyAnimatorCorePresetJsonValueArchive::FromString(const FString & InString)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 366–369

```
368 Возвращает false
```

<a id="sym-890105"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::ToString

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 371 · function

```
bool FPropertyAnimatorCorePresetJsonValueArchive::ToString(FString & OutString) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 371–374

```
373 Возвращает false
```

<a id="sym-890106"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 376 · function

```
bool FPropertyAnimatorCorePresetJsonValueArchive::Get(double & OutValue) const
```

AST · строки 376–379

```
378 Возвращает JsonValue.IsValid() && JsonValue->TryGetNumber(OutValue)
```

<a id="sym-890107"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 381 · function

```
bool FPropertyAnimatorCorePresetJsonValueArchive::Get(bool & bOutValue) const
```

AST · строки 381–384

```
383 Возвращает JsonValue.IsValid() && JsonValue->TryGetBool(bOutValue)
```

<a id="sym-890108"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 386 · function

```
bool FPropertyAnimatorCorePresetJsonValueArchive::Get(FString & OutValue) const
```

AST · строки 386–389

```
388 Возвращает JsonValue.IsValid() && JsonValue->TryGetString(OutValue)
```

<a id="sym-890109"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 391 · function

```
bool FPropertyAnimatorCorePresetJsonValueArchive::Get(uint64 & OutValue) const
```

AST · строки 391–394

```
393 Возвращает JsonValue.IsValid() && JsonValue->TryGetNumber(OutValue)
```

<a id="sym-890110"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 396 · function

```
bool FPropertyAnimatorCorePresetJsonValueArchive::Get(int64 & OutValue) const
```

AST · строки 396–399

```
398 Возвращает JsonValue.IsValid() && JsonValue->TryGetNumber(OutValue)
```

<a id="sym-890111"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::GetImplementation

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.cpp, строка 401 · function

```
TSharedRef<FPropertyAnimatorCorePresetArchiveImplementation> FPropertyAnimatorCorePresetJsonValueArchive::GetImplementation() const
```

AST · строки 401–404

```
403 Возвращает FPropertyAnimatorCorePresetJsonArchiveImplementation::Get().ToSharedRef()
```

<a id="sym-890112"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 16 · prototype

```
TSharedPtr<FPropertyAnimatorCorePresetJsonArchiveImplementation> FPropertyAnimatorCorePresetJsonArchiveImplementation::Get()
```

[Разбор связанной реализации](symbols-0891.md#sym-890057)

<a id="sym-890113"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateObject

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 19 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetObjectArchive> FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateObject()
```

[Разбор связанной реализации](symbols-0891.md#sym-890058)

Комментарий исходника

```
~ Begin FPropertyAnimatorCorePresetArchiveImplementation
```

<a id="sym-890114"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateArray

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 20 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetArrayArchive> FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateArray()
```

[Разбор связанной реализации](symbols-0891.md#sym-890059)

<a id="sym-890115"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 21 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue(bool bInValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890060)

<a id="sym-890116"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 22 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue(const FString & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890061)

<a id="sym-890117"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 23 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue(uint64 InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890062)

<a id="sym-890118"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 24 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue(int64 InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890063)

<a id="sym-890119"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 25 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetJsonArchiveImplementation::CreateValue(double InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890064)

<a id="sym-890120"></a>

## FPropertyAnimatorCorePresetJsonArchiveImplementation::GetImplementationType

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 26 · function

```
FName FPropertyAnimatorCorePresetJsonArchiveImplementation::GetImplementationType() const
```

AST · строки 26–26

```
26 Возвращает Type
```

<a id="sym-890121"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::FPropertyAnimatorCorePresetJsonObjectArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 35 · prototype

```
FPropertyAnimatorCorePresetJsonObjectArchive::FPropertyAnimatorCorePresetJsonObjectArchive()
```

[Разбор связанной реализации](symbols-0891.md#sym-890065)

<a id="sym-890122"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::FPropertyAnimatorCorePresetJsonObjectArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 36 · prototype

```
FPropertyAnimatorCorePresetJsonObjectArchive::FPropertyAnimatorCorePresetJsonObjectArchive(TSharedRef<FJsonObject> InJsonObject)
```

[Разбор связанной реализации](symbols-0891.md#sym-890066)

<a id="sym-890123"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Remove

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 39 · prototype

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Remove(const FString & InKey)
```

[Разбор связанной реализации](symbols-0891.md#sym-890067)

Комментарий исходника

```
~ Begin FPropertyAnimatorCorePresetObjectArchive
```

<a id="sym-890124"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Clear

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 40 · prototype

```
void FPropertyAnimatorCorePresetJsonObjectArchive::Clear()
```

[Разбор связанной реализации](symbols-0891.md#sym-890068)

<a id="sym-890125"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 42 · prototype

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Set(const FString & InKey,TSharedRef<FPropertyAnimatorCorePresetArchive> InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890069)

<a id="sym-890126"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 43 · prototype

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Set(const FString & InKey,bool bInValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890070)

<a id="sym-890127"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 44 · prototype

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Set(const FString & InKey,uint64 InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890071)

<a id="sym-890128"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 45 · prototype

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Set(const FString & InKey,int64 InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890072)

<a id="sym-890129"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 46 · prototype

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Set(const FString & InKey,double InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890073)

<a id="sym-890130"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 47 · prototype

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Set(const FString & InKey,const FString & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890074)

<a id="sym-890131"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 49 · prototype

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Get(const FString & InKey,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890075)

<a id="sym-890132"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 50 · prototype

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Get(const FString & InKey,bool & bOutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890076)

<a id="sym-890133"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 51 · prototype

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Get(const FString & InKey,uint64 & OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890077)

<a id="sym-890134"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 52 · prototype

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Get(const FString & InKey,int64 & OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890078)

<a id="sym-890135"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 53 · prototype

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Get(const FString & InKey,double & OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890079)

<a id="sym-890136"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 54 · prototype

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::Get(const FString & InKey,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890080)

<a id="sym-890137"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::ToString

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 56 · prototype

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::ToString(FString & OutString) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890081)

<a id="sym-890138"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::FromString

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 57 · prototype

```
bool FPropertyAnimatorCorePresetJsonObjectArchive::FromString(const FString & InString)
```

[Разбор связанной реализации](symbols-0891.md#sym-890082)

<a id="sym-890139"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::GetImplementation

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 58 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetArchiveImplementation> FPropertyAnimatorCorePresetJsonObjectArchive::GetImplementation() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890083)

<a id="sym-890140"></a>

## FPropertyAnimatorCorePresetJsonObjectArchive::GetJsonObject

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 61 · function

```
TSharedPtr<FJsonObject> FPropertyAnimatorCorePresetJsonObjectArchive::GetJsonObject() const
```

AST · строки 61–64

```
63 Возвращает JsonObject
```

<a id="sym-890141"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::FPropertyAnimatorCorePresetJsonArrayArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 72 · prototype

```
FPropertyAnimatorCorePresetJsonArrayArchive::FPropertyAnimatorCorePresetJsonArrayArchive()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-890142"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::FPropertyAnimatorCorePresetJsonArrayArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 73 · prototype

```
FPropertyAnimatorCorePresetJsonArrayArchive::FPropertyAnimatorCorePresetJsonArrayArchive(const TArray<TSharedPtr<FJsonValue>> & InJsonArray)
```

[Разбор связанной реализации](symbols-0891.md#sym-890084)

<a id="sym-890143"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 76 · prototype

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Get(int32 InIndex,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890085)

Комментарий исходника

```
~ Begin FPropertyAnimatorCorePresetArrayArchive
```

<a id="sym-890144"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Num

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 77 · prototype

```
int32 FPropertyAnimatorCorePresetJsonArrayArchive::Num() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890086)

<a id="sym-890145"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Remove

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 78 · prototype

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Remove(int32 InIndex)
```

[Разбор связанной реализации](symbols-0891.md#sym-890087)

<a id="sym-890146"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Clear

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 79 · prototype

```
void FPropertyAnimatorCorePresetJsonArrayArchive::Clear()
```

[Разбор связанной реализации](symbols-0891.md#sym-890088)

<a id="sym-890147"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 81 · prototype

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Add(TSharedRef<FPropertyAnimatorCorePresetArchive> InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890089)

<a id="sym-890148"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 82 · prototype

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Add(bool bInValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890090)

<a id="sym-890149"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 83 · prototype

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Add(uint64 InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890091)

<a id="sym-890150"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 84 · prototype

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Add(int64 InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890092)

<a id="sym-890151"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 85 · prototype

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Add(double InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890093)

<a id="sym-890152"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 86 · prototype

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::Add(const FString & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890094)

<a id="sym-890153"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::ToString

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 88 · prototype

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::ToString(FString & OutString) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890096)

<a id="sym-890154"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::FromString

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 89 · prototype

```
bool FPropertyAnimatorCorePresetJsonArrayArchive::FromString(const FString & InString)
```

[Разбор связанной реализации](symbols-0891.md#sym-890095)

<a id="sym-890155"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::GetImplementation

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 90 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetArchiveImplementation> FPropertyAnimatorCorePresetJsonArrayArchive::GetImplementation() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890097)

<a id="sym-890156"></a>

## FPropertyAnimatorCorePresetJsonArrayArchive::GetJsonValues

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 93 · function

```
const TArray<TSharedPtr<FJsonValue>> & FPropertyAnimatorCorePresetJsonArrayArchive::GetJsonValues() const
```

Границы Ctags · строки 93–96

```
95 Возвращает JsonValues
```

<a id="sym-890157"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 104 · prototype

```
FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive(bool bInValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890098)

<a id="sym-890158"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 105 · prototype

```
FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive(uint64 InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890099)

<a id="sym-890159"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 106 · prototype

```
FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive(int64 InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890100)

<a id="sym-890160"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 107 · prototype

```
FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive(double InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890101)

<a id="sym-890161"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 108 · prototype

```
FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive(const FString & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890102)

<a id="sym-890162"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 109 · prototype

```
FPropertyAnimatorCorePresetJsonValueArchive::FPropertyAnimatorCorePresetJsonValueArchive(TSharedRef<FJsonValue> InJsonValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890103)

<a id="sym-890163"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 112 · prototype

```
bool FPropertyAnimatorCorePresetJsonValueArchive::Get(double & OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890106)

Комментарий исходника

```
~ Begin FPropertyAnimatorCorePresetValueArchive
```

<a id="sym-890164"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 113 · prototype

```
bool FPropertyAnimatorCorePresetJsonValueArchive::Get(bool & bOutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890107)

<a id="sym-890165"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 114 · prototype

```
bool FPropertyAnimatorCorePresetJsonValueArchive::Get(FString & OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890108)

<a id="sym-890166"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 115 · prototype

```
bool FPropertyAnimatorCorePresetJsonValueArchive::Get(uint64 & OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890109)

<a id="sym-890167"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 116 · prototype

```
bool FPropertyAnimatorCorePresetJsonValueArchive::Get(int64 & OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890110)

<a id="sym-890168"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::ToString

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 117 · prototype

```
bool FPropertyAnimatorCorePresetJsonValueArchive::ToString(FString & OutString) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890105)

<a id="sym-890169"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::FromString

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 118 · prototype

```
bool FPropertyAnimatorCorePresetJsonValueArchive::FromString(const FString & InString)
```

[Разбор связанной реализации](symbols-0891.md#sym-890104)

<a id="sym-890170"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::GetImplementation

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 119 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetArchiveImplementation> FPropertyAnimatorCorePresetJsonValueArchive::GetImplementation() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890111)

<a id="sym-890171"></a>

## FPropertyAnimatorCorePresetJsonValueArchive::GetJsonValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCoreJsonPresetArchive.h, строка 122 · function

```
TSharedPtr<FJsonValue> FPropertyAnimatorCorePresetJsonValueArchive::GetJsonValue() const
```

AST · строки 122–125

```
124 Возвращает JsonValue
```

<a id="sym-890172"></a>

## FPropertyAnimatorCorePresetArchive::IsObject

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePresetArchive.cpp, строка 5 · function

```
bool FPropertyAnimatorCorePresetArchive::IsObject() const
```

AST · строки 5–8

```
7 Возвращает !!AsObject()
```

<a id="sym-890173"></a>

## FPropertyAnimatorCorePresetArchive::IsArray

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePresetArchive.cpp, строка 10 · function

```
bool FPropertyAnimatorCorePresetArchive::IsArray() const
```

AST · строки 10–13

```
12 Возвращает !!AsArray()
```

<a id="sym-890174"></a>

## FPropertyAnimatorCorePresetArchive::IsValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePresetArchive.cpp, строка 15 · function

```
bool FPropertyAnimatorCorePresetArchive::IsValue() const
```

AST · строки 15–18

```
17 Возвращает !!AsValue()
```

<a id="sym-890175"></a>

## FPropertyAnimatorCorePresetArchive::GetType

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePresetArchive.cpp, строка 20 · function

```
EPropertyAnimatorCorePresetArchiveType FPropertyAnimatorCorePresetArchive::GetType() const
```

AST · строки 20–39

```
22 Если (IsObject())
24   Возвращает EPropertyAnimatorCorePresetArchiveType::Object
27 Если (IsArray())
29   Возвращает EPropertyAnimatorCorePresetArchiveType::Array
32 Если (IsValue())
34   Возвращает EPropertyAnimatorCorePresetArchiveType::Value
37 Вызывает check(false)
38 Возвращает EPropertyAnimatorCorePresetArchiveType::Value
```

<a id="sym-890176"></a>

## FPropertyAnimatorCorePresetArchive::GetImplementationType

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePresetArchive.cpp, строка 41 · function

```
FName FPropertyAnimatorCorePresetArchive::GetImplementationType() const
```

AST · строки 41–44

```
43 Возвращает GetImplementation()->GetImplementationType()
```

<a id="sym-890177"></a>

## FPropertyAnimatorCorePresetObjectArchive::Has

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePresetArchive.cpp, строка 46 · function

```
bool FPropertyAnimatorCorePresetObjectArchive::Has(const FString & InKey,TOptional<EPropertyAnimatorCorePresetArchiveType> InType) const
```

AST · строки 46–50

```
48 Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> Value;
49 Возвращает Get(InKey, Value) && (!InType.IsSet() || Value->GetType() == InType.GetValue())
```

<a id="sym-890178"></a>

## FPropertyAnimatorCorePresetObjectArchive::AsObject

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePresetArchive.cpp, строка 52 · function

```
TSharedPtr<const FPropertyAnimatorCorePresetObjectArchive> FPropertyAnimatorCorePresetObjectArchive::AsObject() const
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает SharedThis(this)
```

<a id="sym-890179"></a>

## FPropertyAnimatorCorePresetObjectArchive::AsMutableObject

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePresetArchive.cpp, строка 57 · function

```
TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> FPropertyAnimatorCorePresetObjectArchive::AsMutableObject()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает SharedThis(this)
```

<a id="sym-890180"></a>

## FPropertyAnimatorCorePresetArrayArchive::AsArray

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePresetArchive.cpp, строка 62 · function

```
TSharedPtr<const FPropertyAnimatorCorePresetArrayArchive> FPropertyAnimatorCorePresetArrayArchive::AsArray() const
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает SharedThis(this)
```

<a id="sym-890181"></a>

## FPropertyAnimatorCorePresetArrayArchive::AsMutableArray

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePresetArchive.cpp, строка 67 · function

```
TSharedPtr<FPropertyAnimatorCorePresetArrayArchive> FPropertyAnimatorCorePresetArrayArchive::AsMutableArray()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает SharedThis(this)
```

<a id="sym-890182"></a>

## FPropertyAnimatorCorePresetValueArchive::AsValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePresetArchive.cpp, строка 72 · function

```
TSharedPtr<const FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetValueArchive::AsValue() const
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает SharedThis(this)
```

<a id="sym-890183"></a>

## FPropertyAnimatorCorePresetValueArchive::AsMutableValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePresetArchive.cpp, строка 77 · function

```
TSharedPtr<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetValueArchive::AsMutableValue()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает SharedThis(this)
```

<a id="sym-890184"></a>

## UPropertyAnimatorCorePresetBase::GetPresetDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePresetBase.cpp, строка 13 · function

```
FText UPropertyAnimatorCorePresetBase::GetPresetDisplayName() const
```

AST · строки 13–16

```
15 Возвращает !PresetDisplayName.IsEmpty() ? PresetDisplayName : FText::FromString(FName::NameToDisplayString(PresetName.ToString(), /** IsBool */false))
```

<a id="sym-890185"></a>

## UPropertyAnimatorCorePresetBase::CreatePreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePresetBase.cpp, строка 18 · function

```
void UPropertyAnimatorCorePresetBase::CreatePreset(FName InName,const TArray<IPropertyAnimatorCorePresetable * > & InPresetableItem)
```

Выполняет присваивание PresetName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в PresetName значение InName
```

<a id="sym-890186"></a>

## UPropertyAnimatorCorePresetBase::GetArchiveImplementation

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePresetBase.cpp, строка 23 · function

```
TSharedRef<FPropertyAnimatorCorePresetArchiveImplementation> UPropertyAnimatorCorePresetBase::GetArchiveImplementation() const
```

AST · строки 23–26

```
25 Возвращает FPropertyAnimatorCorePresetJsonArchiveImplementation::Get().ToSharedRef()
```

<a id="sym-890187"></a>

## UPropertyAnimatorCorePropertyPreset::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePropertyPreset.cpp, строка 9 · function

```
void UPropertyAnimatorCorePropertyPreset::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

AST · строки 9–20

```
11 Перебор — for (const TPair<FString, TSharedRef<FPropertyAnimatorCorePresetArchive>>& PropertyPreset : PropertyPresets)
13   Объявляет — FPropertyAnimatorCoreData Property(const_cast<AActor*>(InActor), PropertyPreset.Key);
15   Если (Property.IsResolved())
17     Вызывает OutProperties.Add(Property)
```

<a id="sym-890188"></a>

## UPropertyAnimatorCorePropertyPreset::OnPresetApplied

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePropertyPreset.cpp, строка 22 · function

```
void UPropertyAnimatorCorePropertyPreset::OnPresetApplied(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties)
```

AST с фрагментами · строки 22–69

```
24 Если (PropertyPresets.IsEmpty())
26   Вызывает UE_LOGF(LogPropertyAnimatorCore, Log, "Preset %ls applied on %ls animator with %i properties", *GetPresetName().ToString(), *InAnimator->GetAnimatorMetadata()->Name.ToString(), InProperties.Num())
30 Перебор — for (const TPair<FString, TSharedRef<FPropertyAnimatorCorePresetArchive>>& PropertyPreset : PropertyPresets)
32   Объявляет — FPropertyAnimatorCoreData Property(InAnimator->GetAnimatorActor(), PropertyPreset.Key);
34   Если (!Property.IsResolved())
36     Переходит к следующей итерации — continue;
39   Объявляет — bool bFound = InProperties.Contains(Property);
41   Если (!bFound)
43     Перебор — for (const FPropertyAnimatorCoreData& LinkedProperty : InProperties)
45       Если (LinkedProperty.IsChildOf(Property))
47         Записывает в Property значение LinkedProperty
48         Записывает в bFound значение true
49         Выходит из ближайшего цикла или switch — break;
54   Если (bFound)
56     Если (UPropertyAnimatorCoreContext* Context = InAnimator->GetLinkedPropertyContext(Property))
58       Если (Context->ImportPreset(this, PropertyPreset.Value))
60         Вызывает UE_LOGF(LogPropertyAnimatorCore, Log, "Successfully imported preset %ls on %ls animator for property %ls", *GetPresetName().ToString(), *InAnimator->GetAnimatorMetadata()->Name.ToString(), *Property.GetPropertyDisplayName())
62       Иначе
64         Вызывает UE_LOGF(LogPropertyAnimatorCore, Warning, "Failed to import preset %ls on %ls animator for property %ls", *GetPresetName().ToString(), *InAnimator->GetAnimatorMetadata()->Name.ToString(), *Property.GetPropertyDisplayName())
```

<a id="sym-890189"></a>

## UPropertyAnimatorCorePropertyPreset::GetSupportedPresetProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePropertyPreset.cpp, строка 71 · function

```
void UPropertyAnimatorCorePropertyPreset::GetSupportedPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

AST · строки 71–86

```
73 Объявляет — TSet<FPropertyAnimatorCoreData> PresetProperties;
74 Вызывает GetPresetProperties(InActor, InAnimator, PresetProperties)
75 Вызывает OutProperties.Empty(PresetProperties.Num())
77 Если (PresetProperties.IsEmpty())
79   Завершает вызов без значения
82 Перебор — for (const FPropertyAnimatorCoreData& PresetProperty : PresetProperties)
84   Вызывает InAnimator->GetPropertiesSupported(PresetProperty, OutProperties, /** SearchDepth */3)
```

<a id="sym-890190"></a>

## UPropertyAnimatorCorePropertyPreset::IsPresetSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePropertyPreset.cpp, строка 88 · function

```
bool UPropertyAnimatorCorePropertyPreset::IsPresetSupported(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator) const
```

AST · строки 88–99

```
90 Если (!IsValid(InActor) || !IsValid(InAnimator))
92   Возвращает false
95 Объявляет — TSet<FPropertyAnimatorCoreData> SupportedProperties;
96 Вызывает GetSupportedPresetProperties(InActor, InAnimator, SupportedProperties)
98 Возвращает !SupportedProperties.IsEmpty()
```

<a id="sym-890191"></a>

## UPropertyAnimatorCorePropertyPreset::ApplyPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePropertyPreset.cpp, строка 101 · function

```
bool UPropertyAnimatorCorePropertyPreset::ApplyPreset(UPropertyAnimatorCoreBase * InAnimator)
```

AST · строки 101–129

```
103 Если (!IsValid(InAnimator) || InAnimator->IsTemplate())
105   Возвращает false
108 Объявляет — TSet<FPropertyAnimatorCoreData> SupportedProperties;
109 Вызывает GetSupportedPresetProperties(InAnimator->GetAnimatorActor(), InAnimator, SupportedProperties)
111 Если (SupportedProperties.IsEmpty())
113   Возвращает false
116 Цикл — for (TSet<FPropertyAnimatorCoreData>::TIterator It(SupportedProperties); It; ++It)
118   Если (!InAnimator->LinkProperty(*It))
120     Вызывает It.RemoveCurrent()
124 Вызывает InAnimator->SetAnimatorDisplayName(FName(InAnimator->GetAnimatorMetadata()->DisplayName.ToString() + TEXT("_") + GetPresetDisplayName().ToString()))
126 Вызывает OnPresetApplied(InAnimator, SupportedProperties)
128 Возвращает true
```

<a id="sym-890192"></a>

## UPropertyAnimatorCorePropertyPreset::IsPresetApplied

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePropertyPreset.cpp, строка 131 · function

```
bool UPropertyAnimatorCorePropertyPreset::IsPresetApplied(const UPropertyAnimatorCoreBase * InAnimator) const
```

AST · строки 131–147

```
133 Если (!IsValid(InAnimator) || InAnimator->IsTemplate())
135   Возвращает false
138 Объявляет — TSet<FPropertyAnimatorCoreData> SupportedProperties;
139 Вызывает GetSupportedPresetProperties(InAnimator->GetAnimatorActor(), InAnimator, SupportedProperties)
141 Если (SupportedProperties.IsEmpty())
143   Возвращает false
146 Возвращает InAnimator->IsPropertiesLinked(SupportedProperties)
```

<a id="sym-890193"></a>

## UPropertyAnimatorCorePropertyPreset::UnapplyPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePropertyPreset.cpp, строка 149 · function

```
bool UPropertyAnimatorCorePropertyPreset::UnapplyPreset(UPropertyAnimatorCoreBase * InAnimator)
```

AST · строки 149–172

```
151 Если (!IsValid(InAnimator) || InAnimator->IsTemplate())
153   Возвращает false
156 Объявляет — TSet<FPropertyAnimatorCoreData> SupportedProperties;
157 Вызывает GetSupportedPresetProperties(InAnimator->GetAnimatorActor(), InAnimator, SupportedProperties)
159 Если (SupportedProperties.IsEmpty())
161   Возвращает false
164 Перебор — for (FPropertyAnimatorCoreData& SupportedProperty : SupportedProperties)
166   Вызывает InAnimator->UnlinkProperty(SupportedProperty)
169 Вызывает OnPresetUnapplied(InAnimator, SupportedProperties)
171 Возвращает true
```

<a id="sym-890194"></a>

## UPropertyAnimatorCorePropertyPreset::CreatePreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePropertyPreset.cpp, строка 174 · function

```
void UPropertyAnimatorCorePropertyPreset::CreatePreset(FName InName,const TArray<IPropertyAnimatorCorePresetable * > & InPresetableItems)
```

AST · строки 174–199

```
176 Вызывает Super::CreatePreset(InName, InPresetableItems)
178 Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArrayArchive> PropertiesArchive = GetArchiveImplementation()->CreateArray();
180 Перебор — for (IPropertyAnimatorCorePresetable* InPresetableItem : InPresetableItems)
182   Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> PropertyArchive;
184   Если (InPresetableItem && InPresetableItem->ExportPreset(this, PropertyArchive) && PropertyArchive.IsValid())
188     Вызывает PropertiesArchive->Add(PropertyArchive.ToSharedRef())
192 Объявляет — FString OutputString;
193 Если (PropertiesArchive->ToString(OutputString))
195   Записывает в PresetVersion значение 0
196   Записывает в PresetFormat значение PropertiesArchive->GetImplementationType()
197   Записывает в PresetContent значение OutputString
```

<a id="sym-890195"></a>

## UPropertyAnimatorCorePropertyPreset::LoadPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePropertyPreset.cpp, строка 201 · function

```
bool UPropertyAnimatorCorePropertyPreset::LoadPreset()
```

AST · строки 201–233

```
203 Если (PresetContent.IsEmpty())
205   Возвращает false
208 Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArrayArchive> PropertiesArchive = GetArchiveImplementation()->CreateArray();
210 Если (!PropertiesArchive->FromString(PresetContent) || PropertiesArchive->Num() == 0)
212   Возвращает false
215 Цикл — for (int32 Index = 0; Index < PropertiesArchive->Num(); Index++)
217   Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> PropertyArchive;
218   Если (!PropertiesArchive->Get(Index, PropertyArchive) || !PropertyArchive->IsObject())
220     Переходит к следующей итерации — continue;
223   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> PropertyObject = PropertyArchive->AsMutableObject();
225   Объявляет — FString PropertyPath;
226   Если (PropertyObject->Get(UPropertyAnimatorCoreContext::GetAnimatedPropertyName().ToString(), PropertyPath) && !PropertyPath.IsEmpty())
228     Вызывает PropertyPresets.Add(PropertyPath, PropertyArchive.ToSharedRef())
232 Возвращает !PropertyPresets.IsEmpty()
```

<a id="sym-890196"></a>

## UPropertyAnimatorCorePropertyPreset::GetAppliedPresetProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Presets/PropertyAnimatorCorePropertyPreset.cpp, строка 235 · function

```
void UPropertyAnimatorCorePropertyPreset::GetAppliedPresetProperties(const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutSupportedProperties,TSet<FPropertyAnimatorCoreData> & OutAppliedProperties)
```

AST · строки 235–255

```
237 Вызывает OutSupportedProperties.Empty()
238 Вызывает OutAppliedProperties.Empty()
240 Если (!IsValid(InAnimator) || InAnimator->IsTemplate())
242   Завершает вызов без значения
245 Вызывает GetSupportedPresetProperties(InAnimator->GetAnimatorActor(), InAnimator, OutSupportedProperties)
246 Вызывает OutAppliedProperties.Reserve(OutSupportedProperties.Num())
248 Перебор — for (const FPropertyAnimatorCoreData& Property : OutSupportedProperties)
250   Если (InAnimator->IsPropertyLinked(Property))
252     Вызывает OutAppliedProperties.Add(Property)
```

<a id="sym-890197"></a>

## UPropertyAnimatorCoreFloatToBoolConverter::IsConversionSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToBoolConverter.cpp, строка 7 · function

```
bool UPropertyAnimatorCoreFloatToBoolConverter::IsConversionSupported(const FPropertyBagPropertyDesc & InFromProperty,const FPropertyBagPropertyDesc & InToProperty) const
```

AST · строки 7–16

```
9 Если (InFromProperty.ValueType == EPropertyBagPropertyType::Float && InToProperty.ValueType == EPropertyBagPropertyType::Bool)
12   Возвращает true
15 Возвращает Super::IsConversionSupported(InFromProperty, InToProperty)
```

<a id="sym-890198"></a>

## UPropertyAnimatorCoreFloatToBoolConverter::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToBoolConverter.cpp, строка 18 · function

```
bool UPropertyAnimatorCoreFloatToBoolConverter::Convert(const FPropertyBagPropertyDesc & InFromProperty,const FInstancedPropertyBag & InFromBag,const FPropertyBagPropertyDesc & InToProperty,FInstancedPropertyBag & InToBag,const TInstancedStruct<FPropertyAnimatorCoreConverterRuleBase> & InRule)
```

AST · строки 18–36

```
20 Объявляет — TValueOrError<float, EPropertyBagResult> FromValueResult = InFromBag.GetValueFloat(InFromProperty.Name);
22 Если (!FromValueResult.HasValue())
24   Возвращает false
27 Объявляет — bool bOutValue;
28 Если (TValueConverterTraits<float, bool, FBoolConverterRule>::Convert(FromValueResult.GetValue(), bOutValue, InRule.GetPtr<FBoolConverterRule>()))
30   Вызывает InToBag.AddProperty(InToProperty.Name, EPropertyBagPropertyType::Bool)
31   Вызывает InToBag.SetValueBool(InToProperty.Name, bOutValue)
32   Возвращает true
35 Возвращает Super::Convert(InFromProperty, InFromBag, InToProperty, InToBag, InRule)
```

<a id="sym-890199"></a>

## UPropertyAnimatorCoreFloatToBoolConverter::GetConversionRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToBoolConverter.cpp, строка 38 · function

```
UScriptStruct * UPropertyAnimatorCoreFloatToBoolConverter::GetConversionRuleStruct() const
```

AST · строки 38–41

```
40 Возвращает TValueConverterTraits<float, bool, FBoolConverterRule>::GetRuleStruct()
```

<a id="sym-890200"></a>

## UPropertyAnimatorCoreFloatToBoolConverter::IsConversionSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToBoolConverter.h, строка 15 · prototype

```
bool UPropertyAnimatorCoreFloatToBoolConverter::IsConversionSupported(const FPropertyBagPropertyDesc & InFromProperty,const FPropertyBagPropertyDesc & InToProperty) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890197)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreConverterBase
```

<a id="sym-890201"></a>

## UPropertyAnimatorCoreFloatToBoolConverter::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToBoolConverter.h, строка 16 · prototype

```
bool UPropertyAnimatorCoreFloatToBoolConverter::Convert(const FPropertyBagPropertyDesc & InFromProperty,const FInstancedPropertyBag & InFromBag,const FPropertyBagPropertyDesc & InToProperty,FInstancedPropertyBag & InToBag,const TInstancedStruct<FPropertyAnimatorCoreConverterRuleBase> & InRule)
```

[Разбор связанной реализации](symbols-0891.md#sym-890198)

<a id="sym-890202"></a>

## UPropertyAnimatorCoreFloatToBoolConverter::GetConversionRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToBoolConverter.h, строка 17 · prototype

```
UScriptStruct * UPropertyAnimatorCoreFloatToBoolConverter::GetConversionRuleStruct() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890199)

<a id="sym-890203"></a>

## UPropertyAnimatorCoreFloatToDoubleConverter::IsConversionSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToDoubleConverter.cpp, строка 7 · function

```
bool UPropertyAnimatorCoreFloatToDoubleConverter::IsConversionSupported(const FPropertyBagPropertyDesc & InFromProperty,const FPropertyBagPropertyDesc & InToProperty) const
```

AST · строки 7–16

```
9 Если (InFromProperty.ValueType == EPropertyBagPropertyType::Float && InToProperty.ValueType == EPropertyBagPropertyType::Double)
12   Возвращает true
15 Возвращает Super::IsConversionSupported(InFromProperty, InToProperty)
```

<a id="sym-890204"></a>

## UPropertyAnimatorCoreFloatToDoubleConverter::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToDoubleConverter.cpp, строка 18 · function

```
bool UPropertyAnimatorCoreFloatToDoubleConverter::Convert(const FPropertyBagPropertyDesc & InFromProperty,const FInstancedPropertyBag & InFromBag,const FPropertyBagPropertyDesc & InToProperty,FInstancedPropertyBag & InToBag,const TInstancedStruct<FPropertyAnimatorCoreConverterRuleBase> & InRule)
```

AST · строки 18–36

```
20 Объявляет — TValueOrError<float, EPropertyBagResult> FromValueResult = InFromBag.GetValueFloat(InFromProperty.Name);
22 Если (!FromValueResult.HasValue())
24   Возвращает false
27 Объявляет — double OutValue;
28 Если (TValueConverterTraits<float, double>::Convert(FromValueResult.GetValue(), OutValue, nullptr))
30   Вызывает InToBag.AddProperty(InToProperty.Name, EPropertyBagPropertyType::Double)
31   Вызывает InToBag.SetValueDouble(InToProperty.Name, OutValue)
32   Возвращает true
35 Возвращает Super::Convert(InFromProperty, InFromBag, InToProperty, InToBag, InRule)
```

<a id="sym-890205"></a>

## UPropertyAnimatorCoreFloatToDoubleConverter::GetConversionRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToDoubleConverter.cpp, строка 38 · function

```
UScriptStruct * UPropertyAnimatorCoreFloatToDoubleConverter::GetConversionRuleStruct() const
```

AST · строки 38–41

```
40 Возвращает TValueConverterTraits<float, double>::GetRuleStruct()
```

<a id="sym-890206"></a>

## UPropertyAnimatorCoreFloatToDoubleConverter::IsConversionSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToDoubleConverter.h, строка 15 · prototype

```
bool UPropertyAnimatorCoreFloatToDoubleConverter::IsConversionSupported(const FPropertyBagPropertyDesc & InFromProperty,const FPropertyBagPropertyDesc & InToProperty) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890203)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreConverterBase
```

<a id="sym-890207"></a>

## UPropertyAnimatorCoreFloatToDoubleConverter::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToDoubleConverter.h, строка 16 · prototype

```
bool UPropertyAnimatorCoreFloatToDoubleConverter::Convert(const FPropertyBagPropertyDesc & InFromProperty,const FInstancedPropertyBag & InFromBag,const FPropertyBagPropertyDesc & InToProperty,FInstancedPropertyBag & InToBag,const TInstancedStruct<FPropertyAnimatorCoreConverterRuleBase> & InRule)
```

[Разбор связанной реализации](symbols-0891.md#sym-890204)

<a id="sym-890208"></a>

## UPropertyAnimatorCoreFloatToDoubleConverter::GetConversionRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToDoubleConverter.h, строка 17 · prototype

```
UScriptStruct * UPropertyAnimatorCoreFloatToDoubleConverter::GetConversionRuleStruct() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890205)

<a id="sym-890209"></a>

## UPropertyAnimatorCoreFloatToIntConverter::IsConversionSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToIntConverter.cpp, строка 7 · function

```
bool UPropertyAnimatorCoreFloatToIntConverter::IsConversionSupported(const FPropertyBagPropertyDesc & InFromProperty,const FPropertyBagPropertyDesc & InToProperty) const
```

AST · строки 7–17

```
9 Если (InFromProperty.ValueType == EPropertyBagPropertyType::Float && (InToProperty.ValueType == EPropertyBagPropertyType::Int32 || InToProperty.ValueType == EPropertyBagPropertyType::Byte))
13   Возвращает true
16 Возвращает Super::IsConversionSupported(InFromProperty, InToProperty)
```

<a id="sym-890210"></a>

## UPropertyAnimatorCoreFloatToIntConverter::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToIntConverter.cpp, строка 19 · function

```
bool UPropertyAnimatorCoreFloatToIntConverter::Convert(const FPropertyBagPropertyDesc & InFromProperty,const FInstancedPropertyBag & InFromBag,const FPropertyBagPropertyDesc & InToProperty,FInstancedPropertyBag & InToBag,const TInstancedStruct<FPropertyAnimatorCoreConverterRuleBase> & InRule)
```

AST · строки 19–37

```
21 Объявляет — TValueOrError<float, EPropertyBagResult> FromValueResult = InFromBag.GetValueFloat(InFromProperty.Name);
23 Если (!FromValueResult.HasValue())
25   Возвращает false
28 Объявляет — int32 OutValue;
29 Если (TValueConverterTraits<float, int32, FInt32ConverterRule>::Convert(FromValueResult.GetValue(), OutValue, InRule.GetPtr<FInt32ConverterRule>()))
31   Вызывает InToBag.AddProperty(InToProperty.Name, EPropertyBagPropertyType::Int32)
32   Вызывает InToBag.SetValueDouble(InToProperty.Name, OutValue)
33   Возвращает true
36 Возвращает Super::Convert(InFromProperty, InFromBag, InToProperty, InToBag, InRule)
```

<a id="sym-890211"></a>

## UPropertyAnimatorCoreFloatToIntConverter::GetConversionRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToIntConverter.cpp, строка 39 · function

```
UScriptStruct * UPropertyAnimatorCoreFloatToIntConverter::GetConversionRuleStruct() const
```

AST · строки 39–42

```
41 Возвращает TValueConverterTraits<float, int32, FInt32ConverterRule>::GetRuleStruct()
```

<a id="sym-890212"></a>

## UPropertyAnimatorCoreFloatToIntConverter::IsConversionSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToIntConverter.h, строка 15 · prototype

```
bool UPropertyAnimatorCoreFloatToIntConverter::IsConversionSupported(const FPropertyBagPropertyDesc & InFromProperty,const FPropertyBagPropertyDesc & InToProperty) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890209)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreConverterBase
```

<a id="sym-890213"></a>

## UPropertyAnimatorCoreFloatToIntConverter::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToIntConverter.h, строка 16 · prototype

```
bool UPropertyAnimatorCoreFloatToIntConverter::Convert(const FPropertyBagPropertyDesc & InFromProperty,const FInstancedPropertyBag & InFromBag,const FPropertyBagPropertyDesc & InToProperty,FInstancedPropertyBag & InToBag,const TInstancedStruct<FPropertyAnimatorCoreConverterRuleBase> & InRule)
```

[Разбор связанной реализации](symbols-0891.md#sym-890210)

<a id="sym-890214"></a>

## UPropertyAnimatorCoreFloatToIntConverter::GetConversionRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreFloatToIntConverter.h, строка 17 · prototype

```
UScriptStruct * UPropertyAnimatorCoreFloatToIntConverter::GetConversionRuleStruct() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890211)

<a id="sym-890215"></a>

## UPropertyAnimatorCoreStringToTextConverter::IsConversionSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreStringToTextConverter.cpp, строка 7 · function

```
bool UPropertyAnimatorCoreStringToTextConverter::IsConversionSupported(const FPropertyBagPropertyDesc & InFromProperty,const FPropertyBagPropertyDesc & InToProperty) const
```

AST · строки 7–16

```
9 Если (InFromProperty.ValueType == EPropertyBagPropertyType::String && InToProperty.ValueType == EPropertyBagPropertyType::Text)
12   Возвращает true
15 Возвращает Super::IsConversionSupported(InFromProperty, InToProperty)
```

<a id="sym-890216"></a>

## UPropertyAnimatorCoreStringToTextConverter::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreStringToTextConverter.cpp, строка 18 · function

```
bool UPropertyAnimatorCoreStringToTextConverter::Convert(const FPropertyBagPropertyDesc & InFromProperty,const FInstancedPropertyBag & InFromBag,const FPropertyBagPropertyDesc & InToProperty,FInstancedPropertyBag & InToBag,const TInstancedStruct<FPropertyAnimatorCoreConverterRuleBase> & InRule)
```

AST · строки 18–36

```
20 Объявляет — TValueOrError<FString, EPropertyBagResult> FromValueResult = InFromBag.GetValueString(InFromProperty.Name);
22 Если (!FromValueResult.HasValue())
24   Возвращает false
27 Объявляет — FText OutValue;
28 Если (TValueConverterTraits<FString, FText, void>::Convert(FromValueResult.GetValue(), OutValue, nullptr))
30   Вызывает InToBag.AddProperty(InToProperty.Name, EPropertyBagPropertyType::Text)
31   Вызывает InToBag.SetValueText(InToProperty.Name, OutValue)
32   Возвращает true
35 Возвращает Super::Convert(InFromProperty, InFromBag, InToProperty, InToBag, InRule)
```

<a id="sym-890217"></a>

## UPropertyAnimatorCoreStringToTextConverter::GetConversionRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreStringToTextConverter.cpp, строка 38 · function

```
UScriptStruct * UPropertyAnimatorCoreStringToTextConverter::GetConversionRuleStruct() const
```

AST · строки 38–41

```
40 Возвращает TValueConverterTraits<FString, FText, void>::GetRuleStruct()
```

<a id="sym-890218"></a>

## UPropertyAnimatorCoreStringToTextConverter::IsConversionSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreStringToTextConverter.h, строка 15 · prototype

```
bool UPropertyAnimatorCoreStringToTextConverter::IsConversionSupported(const FPropertyBagPropertyDesc & InFromProperty,const FPropertyBagPropertyDesc & InToProperty) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890215)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreConverterBase
```

<a id="sym-890219"></a>

## UPropertyAnimatorCoreStringToTextConverter::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreStringToTextConverter.h, строка 16 · prototype

```
bool UPropertyAnimatorCoreStringToTextConverter::Convert(const FPropertyBagPropertyDesc & InFromProperty,const FInstancedPropertyBag & InFromBag,const FPropertyBagPropertyDesc & InToProperty,FInstancedPropertyBag & InToBag,const TInstancedStruct<FPropertyAnimatorCoreConverterRuleBase> & InRule)
```

[Разбор связанной реализации](symbols-0891.md#sym-890216)

<a id="sym-890220"></a>

## UPropertyAnimatorCoreStringToTextConverter::GetConversionRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreStringToTextConverter.h, строка 17 · prototype

```
UScriptStruct * UPropertyAnimatorCoreStringToTextConverter::GetConversionRuleStruct() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890217)

<a id="sym-890221"></a>

## UPropertyAnimatorCoreTextToStringConverter::IsConversionSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreTextToStringConverter.cpp, строка 7 · function

```
bool UPropertyAnimatorCoreTextToStringConverter::IsConversionSupported(const FPropertyBagPropertyDesc & InFromProperty,const FPropertyBagPropertyDesc & InToProperty) const
```

AST · строки 7–16

```
9 Если (InFromProperty.ValueType == EPropertyBagPropertyType::Text && InToProperty.ValueType == EPropertyBagPropertyType::String)
12   Возвращает true
15 Возвращает Super::IsConversionSupported(InFromProperty, InToProperty)
```

<a id="sym-890222"></a>

## UPropertyAnimatorCoreTextToStringConverter::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreTextToStringConverter.cpp, строка 18 · function

```
bool UPropertyAnimatorCoreTextToStringConverter::Convert(const FPropertyBagPropertyDesc & InFromProperty,const FInstancedPropertyBag & InFromBag,const FPropertyBagPropertyDesc & InToProperty,FInstancedPropertyBag & InToBag,const TInstancedStruct<FPropertyAnimatorCoreConverterRuleBase> & InRule)
```

AST · строки 18–36

```
20 Объявляет — TValueOrError<FText, EPropertyBagResult> FromValueResult = InFromBag.GetValueText(InFromProperty.Name);
22 Если (!FromValueResult.HasValue())
24   Возвращает false
27 Объявляет — FString OutValue;
28 Если (TValueConverterTraits<FText, FString>::Convert(FromValueResult.GetValue(), OutValue, nullptr))
30   Вызывает InToBag.AddProperty(InToProperty.Name, EPropertyBagPropertyType::String)
31   Вызывает InToBag.SetValueString(InToProperty.Name, OutValue)
32   Возвращает true
35 Возвращает Super::Convert(InFromProperty, InFromBag, InToProperty, InToBag, InRule)
```

<a id="sym-890223"></a>

## UPropertyAnimatorCoreTextToStringConverter::GetConversionRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreTextToStringConverter.cpp, строка 38 · function

```
UScriptStruct * UPropertyAnimatorCoreTextToStringConverter::GetConversionRuleStruct() const
```

AST · строки 38–41

```
40 Возвращает TValueConverterTraits<FText, FString>::GetRuleStruct()
```

<a id="sym-890224"></a>

## UPropertyAnimatorCoreTextToStringConverter::IsConversionSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreTextToStringConverter.h, строка 15 · prototype

```
bool UPropertyAnimatorCoreTextToStringConverter::IsConversionSupported(const FPropertyBagPropertyDesc & InFromProperty,const FPropertyBagPropertyDesc & InToProperty) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890221)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreConverterBase
```

<a id="sym-890225"></a>

## UPropertyAnimatorCoreTextToStringConverter::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreTextToStringConverter.h, строка 16 · prototype

```
bool UPropertyAnimatorCoreTextToStringConverter::Convert(const FPropertyBagPropertyDesc & InFromProperty,const FInstancedPropertyBag & InFromBag,const FPropertyBagPropertyDesc & InToProperty,FInstancedPropertyBag & InToBag,const TInstancedStruct<FPropertyAnimatorCoreConverterRuleBase> & InRule)
```

[Разбор связанной реализации](symbols-0891.md#sym-890222)

<a id="sym-890226"></a>

## UPropertyAnimatorCoreTextToStringConverter::GetConversionRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Converters/PropertyAnimatorCoreTextToStringConverter.h, строка 17 · prototype

```
UScriptStruct * UPropertyAnimatorCoreTextToStringConverter::GetConversionRuleStruct() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890223)

<a id="sym-890227"></a>

## UPropertyAnimatorCoreBoolHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreBoolHandler.cpp, строка 5 · function

```
bool UPropertyAnimatorCoreBoolHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 5–13

```
7 Если (InPropertyData.IsA<FBoolProperty>())
9   Возвращает true
12 Возвращает Super::IsPropertySupported(InPropertyData)
```

<a id="sym-890228"></a>

## UPropertyAnimatorCoreBoolHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreBoolHandler.cpp, строка 15 · function

```
bool UPropertyAnimatorCoreBoolHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 15–26

```
17 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
18 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::Bool)
20 Объявляет — bool bValue;
21 Вызывает InPropertyData.GetPropertyValuePtr(&bValue)
23 Вызывает OutValue.SetValueBool(PropertyHash, bValue)
25 Возвращает true
```

<a id="sym-890229"></a>

## UPropertyAnimatorCoreBoolHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreBoolHandler.cpp, строка 28 · function

```
bool UPropertyAnimatorCoreBoolHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 28–41

```
30 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
31 Объявляет — TValueOrError<bool, EPropertyBagResult> ValueResult = InValue.GetValueBool(PropertyHash);
32 Если (!ValueResult.HasValue())
34   Возвращает false
37 Объявляет — bool& bNewValue = ValueResult.GetValue();
38 Вызывает InPropertyData.SetPropertyValuePtr(&bNewValue)
40 Возвращает true
```

<a id="sym-890230"></a>

## UPropertyAnimatorCoreBoolHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreBoolHandler.cpp, строка 43 · function

```
bool UPropertyAnimatorCoreBoolHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 43–49

```
45 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
46 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::Bool)
47 Вызывает OutValue.SetValueBool(PropertyHash, false)
48 Возвращает true
```

<a id="sym-890231"></a>

## UPropertyAnimatorCoreBoolHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreBoolHandler.h, строка 16 · prototype

```
bool UPropertyAnimatorCoreBoolHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890227)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreHandlerBase
```

<a id="sym-890232"></a>

## UPropertyAnimatorCoreBoolHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreBoolHandler.h, строка 17 · prototype

```
bool UPropertyAnimatorCoreBoolHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890228)

<a id="sym-890233"></a>

## UPropertyAnimatorCoreBoolHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreBoolHandler.h, строка 18 · prototype

```
bool UPropertyAnimatorCoreBoolHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890229)

<a id="sym-890234"></a>

## UPropertyAnimatorCoreBoolHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreBoolHandler.h, строка 19 · prototype

```
bool UPropertyAnimatorCoreBoolHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890230)

<a id="sym-890235"></a>

## UPropertyAnimatorCoreDoubleHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.cpp, строка 5 · function

```
bool UPropertyAnimatorCoreDoubleHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 5–18

```
7 Если (InPropertyData.GetMemberPropertyTypeName() == NAME_Rotator)
9   Возвращает false
12 Если (InPropertyData.IsA<FDoubleProperty>())
14   Возвращает true
17 Возвращает Super::IsPropertySupported(InPropertyData)
```

<a id="sym-890236"></a>

## UPropertyAnimatorCoreDoubleHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.cpp, строка 20 · function

```
bool UPropertyAnimatorCoreDoubleHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 20–31

```
22 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
23 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::Double)
25 Объявляет — double Value;
26 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
28 Вызывает OutValue.SetValueDouble(PropertyHash, Value)
30 Возвращает true
```

<a id="sym-890237"></a>

## UPropertyAnimatorCoreDoubleHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.cpp, строка 33 · function

```
bool UPropertyAnimatorCoreDoubleHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 33–46

```
35 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
36 Объявляет — TValueOrError<double, EPropertyBagResult> ValueResult = InValue.GetValueDouble(PropertyHash);
37 Если (!ValueResult.HasValue())
39   Возвращает false
42 Объявляет — double& NewValue = ValueResult.GetValue();
43 Вызывает InPropertyData.SetPropertyValuePtr(&NewValue)
45 Возвращает true
```

<a id="sym-890238"></a>

## UPropertyAnimatorCoreDoubleHandler::IsAdditiveSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.cpp, строка 48 · function

```
bool UPropertyAnimatorCoreDoubleHandler::IsAdditiveSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–51

```
50 Возвращает true
```

<a id="sym-890239"></a>

## UPropertyAnimatorCoreDoubleHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.cpp, строка 53 · function

```
bool UPropertyAnimatorCoreDoubleHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 53–69

```
55 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
56 Объявляет — const TValueOrError<double, EPropertyBagResult> ValueResult = InValue.GetValueDouble(PropertyHash);
57 Если (!ValueResult.HasValue())
59   Возвращает false
62 Объявляет — double Value;
63 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
65 Объявляет — double NewValue = Value + ValueResult.GetValue();
66 Вызывает InPropertyData.SetPropertyValuePtr(&NewValue)
68 Возвращает true
```

<a id="sym-890240"></a>

## UPropertyAnimatorCoreDoubleHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.cpp, строка 71 · function

```
bool UPropertyAnimatorCoreDoubleHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

AST · строки 71–85

```
73 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
74 Объявляет — const TValueOrError<double, EPropertyBagResult> ValueAResult = InValueA.GetValueDouble(PropertyHash);
75 Объявляет — const TValueOrError<double, EPropertyBagResult> ValueBResult = InValueB.GetValueDouble(PropertyHash);
76 Если (!ValueAResult.HasValue() || !ValueBResult.HasValue())
78   Возвращает false
81 Объявляет — const double NewValue = ValueAResult.GetValue() + ValueBResult.GetValue();
82 Объявляет — const EPropertyBagResult Result = OutValue.SetValueDouble(PropertyHash, NewValue);
84 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890241"></a>

## UPropertyAnimatorCoreDoubleHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.cpp, строка 87 · function

```
bool UPropertyAnimatorCoreDoubleHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

AST · строки 87–103

```
89 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
90 Объявляет — const TValueOrError<double, EPropertyBagResult> ValueResult = InValue.GetValueDouble(PropertyHash);
91 Если (!ValueResult.HasValue())
93   Возвращает false
96 Объявляет — double Value;
97 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
99 Объявляет — double NewValue = Value + ValueResult.GetValue();
100 Объявляет — const EPropertyBagResult Result = OutValue.SetValueDouble(PropertyHash, NewValue);
102 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890242"></a>

## UPropertyAnimatorCoreDoubleHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.cpp, строка 105 · function

```
bool UPropertyAnimatorCoreDoubleHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

AST · строки 105–119

```
107 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
108 Объявляет — const TValueOrError<double, EPropertyBagResult> ValueAResult = InValueA.GetValueDouble(PropertyHash);
109 Объявляет — const TValueOrError<double, EPropertyBagResult> ValueBResult = InValueB.GetValueDouble(PropertyHash);
110 Если (!ValueAResult.HasValue() || !ValueBResult.HasValue())
112   Возвращает false
115 Объявляет — const double NewValue = ValueAResult.GetValue() - ValueBResult.GetValue();
116 Объявляет — const EPropertyBagResult Result = OutValue.SetValueDouble(PropertyHash, NewValue);
118 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890243"></a>

## UPropertyAnimatorCoreDoubleHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.cpp, строка 121 · function

```
bool UPropertyAnimatorCoreDoubleHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 121–137

```
123 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
124 Объявляет — const TValueOrError<double, EPropertyBagResult> ValueResult = InValue.GetValueDouble(PropertyHash);
125 Если (!ValueResult.HasValue())
127   Возвращает false
130 Объявляет — double Value;
131 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
133 Объявляет — double NewValue = Value - ValueResult.GetValue();
134 Вызывает InPropertyData.SetPropertyValuePtr(&NewValue)
136 Возвращает true
```

<a id="sym-890244"></a>

## UPropertyAnimatorCoreDoubleHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.cpp, строка 139 · function

```
bool UPropertyAnimatorCoreDoubleHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

AST · строки 139–155

```
141 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
142 Объявляет — const TValueOrError<double, EPropertyBagResult> ValueResult = InValue.GetValueDouble(PropertyHash);
143 Если (!ValueResult.HasValue())
145   Возвращает false
148 Объявляет — double Value;
149 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
151 Объявляет — const double NewValue = Value - ValueResult.GetValue();
152 Объявляет — const EPropertyBagResult Result = OutValue.SetValueDouble(PropertyHash, NewValue);
154 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890245"></a>

## UPropertyAnimatorCoreDoubleHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.cpp, строка 157 · function

```
bool UPropertyAnimatorCoreDoubleHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 157–163

```
159 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
160 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::Double)
161 Вызывает OutValue.SetValueDouble(PropertyHash, 0.0)
162 Возвращает true
```

<a id="sym-890246"></a>

## UPropertyAnimatorCoreDoubleHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.h, строка 16 · prototype

```
bool UPropertyAnimatorCoreDoubleHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890235)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreHandlerBase
```

<a id="sym-890247"></a>

## UPropertyAnimatorCoreDoubleHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.h, строка 17 · prototype

```
bool UPropertyAnimatorCoreDoubleHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890236)

<a id="sym-890248"></a>

## UPropertyAnimatorCoreDoubleHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.h, строка 18 · prototype

```
bool UPropertyAnimatorCoreDoubleHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890237)

<a id="sym-890249"></a>

## UPropertyAnimatorCoreDoubleHandler::IsAdditiveSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.h, строка 19 · prototype

```
bool UPropertyAnimatorCoreDoubleHandler::IsAdditiveSupported() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890238)

<a id="sym-890250"></a>

## UPropertyAnimatorCoreDoubleHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.h, строка 20 · prototype

```
bool UPropertyAnimatorCoreDoubleHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890239)

<a id="sym-890251"></a>

## UPropertyAnimatorCoreDoubleHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.h, строка 21 · prototype

```
bool UPropertyAnimatorCoreDoubleHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890240)

<a id="sym-890252"></a>

## UPropertyAnimatorCoreDoubleHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.h, строка 22 · prototype

```
bool UPropertyAnimatorCoreDoubleHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890241)

<a id="sym-890253"></a>

## UPropertyAnimatorCoreDoubleHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.h, строка 23 · prototype

```
bool UPropertyAnimatorCoreDoubleHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890242)

<a id="sym-890254"></a>

## UPropertyAnimatorCoreDoubleHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.h, строка 24 · prototype

```
bool UPropertyAnimatorCoreDoubleHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890243)

<a id="sym-890255"></a>

## UPropertyAnimatorCoreDoubleHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.h, строка 25 · prototype

```
bool UPropertyAnimatorCoreDoubleHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890244)

<a id="sym-890256"></a>

## UPropertyAnimatorCoreDoubleHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreDoubleHandler.h, строка 26 · prototype

```
bool UPropertyAnimatorCoreDoubleHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890245)

<a id="sym-890257"></a>

## UPropertyAnimatorCoreFloatHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.cpp, строка 5 · function

```
bool UPropertyAnimatorCoreFloatHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 5–18

```
7 Если (InPropertyData.GetMemberPropertyTypeName() == NAME_Rotator)
9   Возвращает false
12 Если (InPropertyData.IsA<FFloatProperty>())
14   Возвращает true
17 Возвращает Super::IsPropertySupported(InPropertyData)
```

<a id="sym-890258"></a>

## UPropertyAnimatorCoreFloatHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.cpp, строка 20 · function

```
bool UPropertyAnimatorCoreFloatHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 20–31

```
22 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
23 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::Float)
25 Объявляет — float Value;
26 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
28 Вызывает OutValue.SetValueFloat(PropertyHash, Value)
30 Возвращает true
```

<a id="sym-890259"></a>

## UPropertyAnimatorCoreFloatHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.cpp, строка 33 · function

```
bool UPropertyAnimatorCoreFloatHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 33–46

```
35 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
36 Объявляет — TValueOrError<float, EPropertyBagResult> ValueResult = InValue.GetValueFloat(PropertyHash);
37 Если (!ValueResult.HasValue())
39   Возвращает false
42 Объявляет — float& NewValue = ValueResult.GetValue();
43 Вызывает InPropertyData.SetPropertyValuePtr(&NewValue)
45 Возвращает true
```

<a id="sym-890260"></a>

## UPropertyAnimatorCoreFloatHandler::IsAdditiveSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.cpp, строка 48 · function

```
bool UPropertyAnimatorCoreFloatHandler::IsAdditiveSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–51

```
50 Возвращает true
```

<a id="sym-890261"></a>

## UPropertyAnimatorCoreFloatHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.cpp, строка 53 · function

```
bool UPropertyAnimatorCoreFloatHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 53–69

```
55 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
56 Объявляет — const TValueOrError<float, EPropertyBagResult> ValueResult = InValue.GetValueFloat(PropertyHash);
57 Если (!ValueResult.HasValue())
59   Возвращает false
62 Объявляет — float Value;
63 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
65 Объявляет — float NewValue = Value + ValueResult.GetValue();
66 Вызывает InPropertyData.SetPropertyValuePtr(&NewValue)
68 Возвращает true
```

<a id="sym-890262"></a>

## UPropertyAnimatorCoreFloatHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.cpp, строка 71 · function

```
bool UPropertyAnimatorCoreFloatHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

AST · строки 71–85

```
73 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
74 Объявляет — const TValueOrError<float, EPropertyBagResult> ValueAResult = InValueA.GetValueFloat(PropertyHash);
75 Объявляет — const TValueOrError<float, EPropertyBagResult> ValueBResult = InValueB.GetValueFloat(PropertyHash);
76 Если (!ValueAResult.HasValue() || !ValueBResult.HasValue())
78   Возвращает false
81 Объявляет — const float NewValue = ValueAResult.GetValue() + ValueBResult.GetValue();
82 Объявляет — EPropertyBagResult Result = OutValue.SetValueFloat(PropertyHash, NewValue);
84 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890263"></a>

## UPropertyAnimatorCoreFloatHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.cpp, строка 87 · function

```
bool UPropertyAnimatorCoreFloatHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

AST · строки 87–103

```
89 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
90 Объявляет — const TValueOrError<float, EPropertyBagResult> ValueResult = InValue.GetValueFloat(PropertyHash);
91 Если (!ValueResult.HasValue())
93   Возвращает false
96 Объявляет — float Value;
97 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
99 Объявляет — float NewValue = Value + ValueResult.GetValue();
100 Объявляет — const EPropertyBagResult Result = OutValue.SetValueFloat(PropertyHash, NewValue);
102 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890264"></a>

## UPropertyAnimatorCoreFloatHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.cpp, строка 105 · function

```
bool UPropertyAnimatorCoreFloatHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

AST · строки 105–119

```
107 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
108 Объявляет — const TValueOrError<float, EPropertyBagResult> ValueAResult = InValueA.GetValueFloat(PropertyHash);
109 Объявляет — const TValueOrError<float, EPropertyBagResult> ValueBResult = InValueB.GetValueFloat(PropertyHash);
110 Если (!ValueAResult.HasValue() || !ValueBResult.HasValue())
112   Возвращает false
115 Объявляет — const float NewValue = ValueAResult.GetValue() - ValueBResult.GetValue();
116 Объявляет — EPropertyBagResult Result = OutValue.SetValueFloat(PropertyHash, NewValue);
118 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890265"></a>

## UPropertyAnimatorCoreFloatHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.cpp, строка 121 · function

```
bool UPropertyAnimatorCoreFloatHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 121–137

```
123 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
124 Объявляет — const TValueOrError<float, EPropertyBagResult> ValueResult = InValue.GetValueFloat(PropertyHash);
125 Если (!ValueResult.HasValue())
127   Возвращает false
130 Объявляет — float Value;
131 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
133 Объявляет — float NewValue = Value - ValueResult.GetValue();
134 Вызывает InPropertyData.SetPropertyValuePtr(&NewValue)
136 Возвращает true
```

<a id="sym-890266"></a>

## UPropertyAnimatorCoreFloatHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.cpp, строка 139 · function

```
bool UPropertyAnimatorCoreFloatHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

AST · строки 139–155

```
141 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
142 Объявляет — const TValueOrError<float, EPropertyBagResult> ValueResult = InValue.GetValueFloat(PropertyHash);
143 Если (!ValueResult.HasValue())
145   Возвращает false
148 Объявляет — float Value;
149 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
151 Объявляет — const float NewValue = Value - ValueResult.GetValue();
152 Объявляет — const EPropertyBagResult Result = OutValue.SetValueFloat(PropertyHash, NewValue);
154 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890267"></a>

## UPropertyAnimatorCoreFloatHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.cpp, строка 157 · function

```
bool UPropertyAnimatorCoreFloatHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 157–163

```
159 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
160 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::Float)
161 Вызывает OutValue.SetValueFloat(PropertyHash, 0.f)
162 Возвращает true
```

<a id="sym-890268"></a>

## UPropertyAnimatorCoreFloatHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.h, строка 16 · prototype

```
bool UPropertyAnimatorCoreFloatHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890257)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreHandlerBase
```

<a id="sym-890269"></a>

## UPropertyAnimatorCoreFloatHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.h, строка 17 · prototype

```
bool UPropertyAnimatorCoreFloatHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890258)

<a id="sym-890270"></a>

## UPropertyAnimatorCoreFloatHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.h, строка 18 · prototype

```
bool UPropertyAnimatorCoreFloatHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890259)

<a id="sym-890271"></a>

## UPropertyAnimatorCoreFloatHandler::IsAdditiveSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.h, строка 19 · prototype

```
bool UPropertyAnimatorCoreFloatHandler::IsAdditiveSupported() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890260)

<a id="sym-890272"></a>

## UPropertyAnimatorCoreFloatHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.h, строка 20 · prototype

```
bool UPropertyAnimatorCoreFloatHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890261)

<a id="sym-890273"></a>

## UPropertyAnimatorCoreFloatHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.h, строка 21 · prototype

```
bool UPropertyAnimatorCoreFloatHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890262)

<a id="sym-890274"></a>

## UPropertyAnimatorCoreFloatHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.h, строка 22 · prototype

```
bool UPropertyAnimatorCoreFloatHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890263)

<a id="sym-890275"></a>

## UPropertyAnimatorCoreFloatHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.h, строка 23 · prototype

```
bool UPropertyAnimatorCoreFloatHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890264)

<a id="sym-890276"></a>

## UPropertyAnimatorCoreFloatHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.h, строка 24 · prototype

```
bool UPropertyAnimatorCoreFloatHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890265)

<a id="sym-890277"></a>

## UPropertyAnimatorCoreFloatHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.h, строка 25 · prototype

```
bool UPropertyAnimatorCoreFloatHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890266)

<a id="sym-890278"></a>

## UPropertyAnimatorCoreFloatHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreFloatHandler.h, строка 26 · prototype

```
bool UPropertyAnimatorCoreFloatHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890267)

<a id="sym-890279"></a>

## UPropertyAnimatorCoreIntHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.cpp, строка 5 · function

```
bool UPropertyAnimatorCoreIntHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 5–13

```
7 Если (InPropertyData.IsA<FIntProperty>())
9   Возвращает true
12 Возвращает Super::IsPropertySupported(InPropertyData)
```

<a id="sym-890280"></a>

## UPropertyAnimatorCoreIntHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.cpp, строка 15 · function

```
bool UPropertyAnimatorCoreIntHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 15–26

```
17 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
18 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::Int32)
20 Объявляет — int32 Value;
21 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
23 Вызывает OutValue.SetValueInt32(PropertyHash, Value)
25 Возвращает true
```

<a id="sym-890281"></a>

## UPropertyAnimatorCoreIntHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.cpp, строка 28 · function

```
bool UPropertyAnimatorCoreIntHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 28–41

```
30 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
31 Объявляет — TValueOrError<int32, EPropertyBagResult> ValueResult = InValue.GetValueInt32(PropertyHash);
32 Если (!ValueResult.HasValue())
34   Возвращает false
37 Объявляет — int32& NewValue = ValueResult.GetValue();
38 Вызывает InPropertyData.SetPropertyValuePtr(&NewValue)
40 Возвращает true
```

<a id="sym-890282"></a>

## UPropertyAnimatorCoreIntHandler::IsAdditiveSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.cpp, строка 43 · function

```
bool UPropertyAnimatorCoreIntHandler::IsAdditiveSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-890283"></a>

## UPropertyAnimatorCoreIntHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.cpp, строка 48 · function

```
bool UPropertyAnimatorCoreIntHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 48–64

```
50 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
51 Объявляет — const TValueOrError<int32, EPropertyBagResult> ValueResult = InValue.GetValueInt32(PropertyHash);
52 Если (!ValueResult.HasValue())
54   Возвращает false
57 Объявляет — int32 Value;
58 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
60 Объявляет — int32 NewValue = Value + ValueResult.GetValue();
61 Вызывает InPropertyData.SetPropertyValuePtr(&NewValue)
63 Возвращает true
```

<a id="sym-890284"></a>

## UPropertyAnimatorCoreIntHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.cpp, строка 66 · function

```
bool UPropertyAnimatorCoreIntHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

AST · строки 66–80

```
68 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
69 Объявляет — const TValueOrError<int32, EPropertyBagResult> ValueAResult = InValueA.GetValueInt32(PropertyHash);
70 Объявляет — const TValueOrError<int32, EPropertyBagResult> ValueBResult = InValueB.GetValueInt32(PropertyHash);
71 Если (!ValueAResult.HasValue() || !ValueBResult.HasValue())
73   Возвращает false
76 Объявляет — const int32 NewValue = ValueAResult.GetValue() + ValueBResult.GetValue();
77 Объявляет — EPropertyBagResult Result = OutValue.SetValueInt32(PropertyHash, NewValue);
79 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890285"></a>

## UPropertyAnimatorCoreIntHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.cpp, строка 82 · function

```
bool UPropertyAnimatorCoreIntHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

AST · строки 82–98

```
84 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
85 Объявляет — const TValueOrError<int32, EPropertyBagResult> ValueResult = InValue.GetValueInt32(PropertyHash);
86 Если (!ValueResult.HasValue())
88   Возвращает false
91 Объявляет — int32 Value;
92 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
94 Объявляет — int32 NewValue = Value + ValueResult.GetValue();
95 Объявляет — const EPropertyBagResult Result = OutValue.SetValueInt32(PropertyHash, NewValue);
97 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890286"></a>

## UPropertyAnimatorCoreIntHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.cpp, строка 100 · function

```
bool UPropertyAnimatorCoreIntHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

AST · строки 100–114

```
102 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
103 Объявляет — const TValueOrError<int32, EPropertyBagResult> ValueAResult = InValueA.GetValueInt32(PropertyHash);
104 Объявляет — const TValueOrError<int32, EPropertyBagResult> ValueBResult = InValueB.GetValueInt32(PropertyHash);
105 Если (!ValueAResult.HasValue() || !ValueBResult.HasValue())
107   Возвращает false
110 Объявляет — const int32 NewValue = ValueAResult.GetValue() - ValueBResult.GetValue();
111 Объявляет — EPropertyBagResult Result = OutValue.SetValueInt32(PropertyHash, NewValue);
113 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890287"></a>

## UPropertyAnimatorCoreIntHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.cpp, строка 116 · function

```
bool UPropertyAnimatorCoreIntHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 116–132

```
118 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
119 Объявляет — const TValueOrError<int32, EPropertyBagResult> ValueResult = InValue.GetValueInt32(PropertyHash);
120 Если (!ValueResult.HasValue())
122   Возвращает false
125 Объявляет — int32 Value;
126 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
128 Объявляет — int32 NewValue = Value - ValueResult.GetValue();
129 Вызывает InPropertyData.SetPropertyValuePtr(&NewValue)
131 Возвращает true
```

<a id="sym-890288"></a>

## UPropertyAnimatorCoreIntHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.cpp, строка 134 · function

```
bool UPropertyAnimatorCoreIntHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

AST · строки 134–150

```
136 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
137 Объявляет — const TValueOrError<int32, EPropertyBagResult> ValueResult = InValue.GetValueInt32(PropertyHash);
138 Если (!ValueResult.HasValue())
140   Возвращает false
143 Объявляет — int32 Value;
144 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
146 Объявляет — const int32 NewValue = Value - ValueResult.GetValue();
147 Объявляет — const EPropertyBagResult Result = OutValue.SetValueInt32(PropertyHash, NewValue);
149 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890289"></a>

## UPropertyAnimatorCoreIntHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.cpp, строка 152 · function

```
bool UPropertyAnimatorCoreIntHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 152–158

```
154 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
155 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::Int32)
156 Вызывает OutValue.SetValueInt32(PropertyHash, 0)
157 Возвращает true
```

<a id="sym-890290"></a>

## UPropertyAnimatorCoreIntHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.h, строка 16 · prototype

```
bool UPropertyAnimatorCoreIntHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890279)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreHandlerBase
```

<a id="sym-890291"></a>

## UPropertyAnimatorCoreIntHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.h, строка 17 · prototype

```
bool UPropertyAnimatorCoreIntHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890280)

<a id="sym-890292"></a>

## UPropertyAnimatorCoreIntHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.h, строка 18 · prototype

```
bool UPropertyAnimatorCoreIntHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890281)

<a id="sym-890293"></a>

## UPropertyAnimatorCoreIntHandler::IsAdditiveSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.h, строка 19 · prototype

```
bool UPropertyAnimatorCoreIntHandler::IsAdditiveSupported() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890282)

<a id="sym-890294"></a>

## UPropertyAnimatorCoreIntHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.h, строка 20 · prototype

```
bool UPropertyAnimatorCoreIntHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890283)

<a id="sym-890295"></a>

## UPropertyAnimatorCoreIntHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.h, строка 21 · prototype

```
bool UPropertyAnimatorCoreIntHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890284)

<a id="sym-890296"></a>

## UPropertyAnimatorCoreIntHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.h, строка 22 · prototype

```
bool UPropertyAnimatorCoreIntHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890285)

<a id="sym-890297"></a>

## UPropertyAnimatorCoreIntHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.h, строка 23 · prototype

```
bool UPropertyAnimatorCoreIntHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890286)

<a id="sym-890298"></a>

## UPropertyAnimatorCoreIntHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.h, строка 24 · prototype

```
bool UPropertyAnimatorCoreIntHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890287)

<a id="sym-890299"></a>

## UPropertyAnimatorCoreIntHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.h, строка 25 · prototype

```
bool UPropertyAnimatorCoreIntHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890288)

<a id="sym-890300"></a>

## UPropertyAnimatorCoreIntHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreIntHandler.h, строка 26 · prototype

```
bool UPropertyAnimatorCoreIntHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890289)

<a id="sym-890301"></a>

## UPropertyAnimatorCoreRotatorHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.cpp, строка 5 · function

```
bool UPropertyAnimatorCoreRotatorHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 5–13

```
7 Если (InPropertyData.IsA<FStructProperty>() && InPropertyData.GetLeafPropertyTypeName() == NAME_Rotator)
9   Возвращает true
12 Возвращает Super::IsPropertySupported(InPropertyData)
```

<a id="sym-890302"></a>

## UPropertyAnimatorCoreRotatorHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.cpp, строка 15 · function

```
bool UPropertyAnimatorCoreRotatorHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 15–26

```
17 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
18 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::Struct, TBaseStructure<FRotator>::Get())
20 Объявляет — FRotator Value;
21 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
23 Вызывает OutValue.SetValueStruct(PropertyHash, Value)
25 Возвращает true
```

<a id="sym-890303"></a>

## UPropertyAnimatorCoreRotatorHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.cpp, строка 28 · function

```
bool UPropertyAnimatorCoreRotatorHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 28–41

```
30 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
31 Объявляет — TValueOrError<FRotator*, EPropertyBagResult> ValueResult = InValue.GetValueStruct<FRotator>(PropertyHash);
32 Если (!ValueResult.HasValue())
34   Возвращает false
37 Объявляет — FRotator* NewValue = ValueResult.GetValue();
38 Вызывает InPropertyData.SetPropertyValuePtr(NewValue)
40 Возвращает true
```

<a id="sym-890304"></a>

## UPropertyAnimatorCoreRotatorHandler::IsAdditiveSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.cpp, строка 43 · function

```
bool UPropertyAnimatorCoreRotatorHandler::IsAdditiveSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-890305"></a>

## UPropertyAnimatorCoreRotatorHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.cpp, строка 48 · function

```
bool UPropertyAnimatorCoreRotatorHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 48–64

```
50 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
51 Объявляет — const TValueOrError<FRotator*, EPropertyBagResult> ValueResult = InValue.GetValueStruct<FRotator>(PropertyHash);
52 Если (!ValueResult.HasValue())
54   Возвращает false
57 Объявляет — FRotator Value;
58 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
60 Объявляет — FRotator NewValue = FRotator(Value.Quaternion() * ValueResult.GetValue()->Quaternion());
61 Вызывает InPropertyData.SetPropertyValuePtr(&NewValue)
63 Возвращает true
```

<a id="sym-890306"></a>

## UPropertyAnimatorCoreRotatorHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.cpp, строка 66 · function

```
bool UPropertyAnimatorCoreRotatorHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

AST · строки 66–80

```
68 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
69 Объявляет — const TValueOrError<FRotator*, EPropertyBagResult> ValueAResult = InValueA.GetValueStruct<FRotator>(PropertyHash);
70 Объявляет — const TValueOrError<FRotator*, EPropertyBagResult> ValueBResult = InValueB.GetValueStruct<FRotator>(PropertyHash);
71 Если (!ValueAResult.HasValue() || !ValueBResult.HasValue())
73   Возвращает false
76 Объявляет — const FRotator NewValue = FRotator(ValueAResult.GetValue()->Quaternion() * ValueBResult.GetValue()->Quaternion());
77 Объявляет — EPropertyBagResult Result = OutValue.SetValueStruct(PropertyHash, NewValue);
79 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890307"></a>

## UPropertyAnimatorCoreRotatorHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.cpp, строка 82 · function

```
bool UPropertyAnimatorCoreRotatorHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

AST · строки 82–98

```
84 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
85 Объявляет — const TValueOrError<FRotator*, EPropertyBagResult> ValueResult = InValue.GetValueStruct<FRotator>(PropertyHash);
86 Если (!ValueResult.HasValue())
88   Возвращает false
91 Объявляет — FRotator Value;
92 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
94 Объявляет — const FRotator NewValue = FRotator(Value.Quaternion() * ValueResult.GetValue()->Quaternion());
95 Объявляет — EPropertyBagResult Result = OutValue.SetValueStruct(PropertyHash, NewValue);
97 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890308"></a>

## UPropertyAnimatorCoreRotatorHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.cpp, строка 100 · function

```
bool UPropertyAnimatorCoreRotatorHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

AST · строки 100–114

```
102 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
103 Объявляет — const TValueOrError<FRotator*, EPropertyBagResult> ValueAResult = InValueA.GetValueStruct<FRotator>(PropertyHash);
104 Объявляет — const TValueOrError<FRotator*, EPropertyBagResult> ValueBResult = InValueB.GetValueStruct<FRotator>(PropertyHash);
105 Если (!ValueAResult.HasValue() || !ValueBResult.HasValue())
107   Возвращает false
110 Объявляет — const FRotator NewValue = FRotator(ValueAResult.GetValue()->Quaternion() * ValueBResult.GetValue()->Quaternion().Inverse());
111 Объявляет — EPropertyBagResult Result = OutValue.SetValueStruct(PropertyHash, NewValue);
113 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890309"></a>

## UPropertyAnimatorCoreRotatorHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.cpp, строка 116 · function

```
bool UPropertyAnimatorCoreRotatorHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 116–132

```
118 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
119 Объявляет — const TValueOrError<FRotator*, EPropertyBagResult> ValueResult = InValue.GetValueStruct<FRotator>(PropertyHash);
120 Если (!ValueResult.HasValue())
122   Возвращает false
125 Объявляет — FRotator Value;
126 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
128 Объявляет — FRotator NewValue = FRotator(Value.Quaternion() * ValueResult.GetValue()->Quaternion().Inverse());
129 Вызывает InPropertyData.SetPropertyValuePtr(&NewValue)
131 Возвращает true
```

<a id="sym-890310"></a>

## UPropertyAnimatorCoreRotatorHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.cpp, строка 134 · function

```
bool UPropertyAnimatorCoreRotatorHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

AST · строки 134–150

```
136 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
137 Объявляет — const TValueOrError<FRotator*, EPropertyBagResult> ValueResult = InValue.GetValueStruct<FRotator>(PropertyHash);
138 Если (!ValueResult.HasValue())
140   Возвращает false
143 Объявляет — FRotator Value;
144 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
146 Объявляет — const FRotator NewValue = FRotator(Value.Quaternion() * ValueResult.GetValue()->Quaternion().Inverse());
147 Объявляет — const EPropertyBagResult Result = OutValue.SetValueStruct(PropertyHash, NewValue);
149 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890311"></a>

## UPropertyAnimatorCoreRotatorHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.cpp, строка 152 · function

```
bool UPropertyAnimatorCoreRotatorHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 152–158

```
154 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
155 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::Struct, TBaseStructure<FRotator>::Get())
156 Вызывает OutValue.SetValueStruct(PropertyHash, FRotator::ZeroRotator)
157 Возвращает true
```

<a id="sym-890312"></a>

## UPropertyAnimatorCoreRotatorHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.h, строка 16 · prototype

```
bool UPropertyAnimatorCoreRotatorHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890301)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreHandlerBase
```

<a id="sym-890313"></a>

## UPropertyAnimatorCoreRotatorHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.h, строка 17 · prototype

```
bool UPropertyAnimatorCoreRotatorHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890302)

<a id="sym-890314"></a>

## UPropertyAnimatorCoreRotatorHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.h, строка 18 · prototype

```
bool UPropertyAnimatorCoreRotatorHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890303)

<a id="sym-890315"></a>

## UPropertyAnimatorCoreRotatorHandler::IsAdditiveSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.h, строка 19 · prototype

```
bool UPropertyAnimatorCoreRotatorHandler::IsAdditiveSupported() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890304)

<a id="sym-890316"></a>

## UPropertyAnimatorCoreRotatorHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.h, строка 20 · prototype

```
bool UPropertyAnimatorCoreRotatorHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890305)

<a id="sym-890317"></a>

## UPropertyAnimatorCoreRotatorHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.h, строка 21 · prototype

```
bool UPropertyAnimatorCoreRotatorHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890306)

<a id="sym-890318"></a>

## UPropertyAnimatorCoreRotatorHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.h, строка 22 · prototype

```
bool UPropertyAnimatorCoreRotatorHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890307)

<a id="sym-890319"></a>

## UPropertyAnimatorCoreRotatorHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.h, строка 23 · prototype

```
bool UPropertyAnimatorCoreRotatorHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890308)

<a id="sym-890320"></a>

## UPropertyAnimatorCoreRotatorHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.h, строка 24 · prototype

```
bool UPropertyAnimatorCoreRotatorHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890309)

<a id="sym-890321"></a>

## UPropertyAnimatorCoreRotatorHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.h, строка 25 · prototype

```
bool UPropertyAnimatorCoreRotatorHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890310)

<a id="sym-890322"></a>

## UPropertyAnimatorCoreRotatorHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreRotatorHandler.h, строка 26 · prototype

```
bool UPropertyAnimatorCoreRotatorHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890311)

<a id="sym-890323"></a>

## UPropertyAnimatorCoreStringHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreStringHandler.cpp, строка 5 · function

```
bool UPropertyAnimatorCoreStringHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 5–13

```
7 Если (InPropertyData.IsA<FStrProperty>())
9   Возвращает true
12 Возвращает Super::IsPropertySupported(InPropertyData)
```

<a id="sym-890324"></a>

## UPropertyAnimatorCoreStringHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreStringHandler.cpp, строка 15 · function

```
bool UPropertyAnimatorCoreStringHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 15–26

```
17 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
18 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::String)
20 Объявляет — FString Value;
21 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
23 Вызывает OutValue.SetValueString(PropertyHash, Value)
25 Возвращает true
```

<a id="sym-890325"></a>

## UPropertyAnimatorCoreStringHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreStringHandler.cpp, строка 28 · function

```
bool UPropertyAnimatorCoreStringHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 28–41

```
30 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
31 Объявляет — TValueOrError<FString, EPropertyBagResult> ValueResult = InValue.GetValueString(PropertyHash);
32 Если (!ValueResult.HasValue())
34   Возвращает false
37 Объявляет — FString& NewValue = ValueResult.GetValue();
38 Вызывает InPropertyData.SetPropertyValuePtr(&NewValue)
40 Возвращает true
```

<a id="sym-890326"></a>

## UPropertyAnimatorCoreStringHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreStringHandler.cpp, строка 43 · function

```
bool UPropertyAnimatorCoreStringHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 43–49

```
45 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
46 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::String)
47 Вызывает OutValue.SetValueString(PropertyHash, FString())
48 Возвращает true
```

<a id="sym-890327"></a>

## UPropertyAnimatorCoreStringHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreStringHandler.h, строка 16 · prototype

```
bool UPropertyAnimatorCoreStringHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890323)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreHandlerBase
```

<a id="sym-890328"></a>

## UPropertyAnimatorCoreStringHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreStringHandler.h, строка 17 · prototype

```
bool UPropertyAnimatorCoreStringHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890324)

<a id="sym-890329"></a>

## UPropertyAnimatorCoreStringHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreStringHandler.h, строка 18 · prototype

```
bool UPropertyAnimatorCoreStringHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890325)

<a id="sym-890330"></a>

## UPropertyAnimatorCoreStringHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreStringHandler.h, строка 19 · prototype

```
bool UPropertyAnimatorCoreStringHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890326)

<a id="sym-890331"></a>

## UPropertyAnimatorCoreTextHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreTextHandler.cpp, строка 7 · function

```
bool UPropertyAnimatorCoreTextHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 7–15

```
9 Если (InPropertyData.IsA<FTextProperty>())
11   Возвращает true
14 Возвращает Super::IsPropertySupported(InPropertyData)
```

<a id="sym-890332"></a>

## UPropertyAnimatorCoreTextHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreTextHandler.cpp, строка 17 · function

```
bool UPropertyAnimatorCoreTextHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 17–28

```
19 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
20 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::Text)
22 Объявляет — FText Value;
23 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
25 Вызывает OutValue.SetValueText(PropertyHash, Value)
27 Возвращает true
```

<a id="sym-890333"></a>

## UPropertyAnimatorCoreTextHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreTextHandler.cpp, строка 30 · function

```
bool UPropertyAnimatorCoreTextHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 30–43

```
32 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
33 Объявляет — TValueOrError<FText, EPropertyBagResult> ValueResult = InValue.GetValueText(PropertyHash);
34 Если (!ValueResult.HasValue())
36   Возвращает false
39 Объявляет — FText& NewValue = ValueResult.GetValue();
40 Вызывает InPropertyData.SetPropertyValuePtr(&NewValue)
42 Возвращает true
```

<a id="sym-890334"></a>

## UPropertyAnimatorCoreTextHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreTextHandler.cpp, строка 45 · function

```
bool UPropertyAnimatorCoreTextHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 45–51

```
47 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
48 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::Text)
49 Вызывает OutValue.SetValueText(PropertyHash, FText::GetEmpty())
50 Возвращает true
```

<a id="sym-890335"></a>

## UPropertyAnimatorCoreTextHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreTextHandler.h, строка 16 · prototype

```
bool UPropertyAnimatorCoreTextHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890331)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreHandlerBase
```

<a id="sym-890336"></a>

## UPropertyAnimatorCoreTextHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreTextHandler.h, строка 17 · prototype

```
bool UPropertyAnimatorCoreTextHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890332)

<a id="sym-890337"></a>

## UPropertyAnimatorCoreTextHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreTextHandler.h, строка 18 · prototype

```
bool UPropertyAnimatorCoreTextHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890333)

<a id="sym-890338"></a>

## UPropertyAnimatorCoreTextHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreTextHandler.h, строка 19 · prototype

```
bool UPropertyAnimatorCoreTextHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890334)

<a id="sym-890339"></a>

## UPropertyAnimatorCoreVectorHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.cpp, строка 5 · function

```
bool UPropertyAnimatorCoreVectorHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 5–13

```
7 Если (InPropertyData.IsA<FStructProperty>() && InPropertyData.GetLeafPropertyTypeName() == NAME_Vector)
9   Возвращает true
12 Возвращает Super::IsPropertySupported(InPropertyData)
```

<a id="sym-890340"></a>

## UPropertyAnimatorCoreVectorHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.cpp, строка 15 · function

```
bool UPropertyAnimatorCoreVectorHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 15–26

```
17 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
18 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::Struct, TBaseStructure<FVector>::Get())
20 Объявляет — FVector Value;
21 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
23 Вызывает OutValue.SetValueStruct(PropertyHash, Value)
25 Возвращает true
```

<a id="sym-890341"></a>

## UPropertyAnimatorCoreVectorHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.cpp, строка 28 · function

```
bool UPropertyAnimatorCoreVectorHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 28–41

```
30 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
31 Объявляет — TValueOrError<FVector*, EPropertyBagResult> ValueResult = InValue.GetValueStruct<FVector>(PropertyHash);
32 Если (!ValueResult.HasValue())
34   Возвращает false
37 Объявляет — FVector* NewValue = ValueResult.GetValue();
38 Вызывает InPropertyData.SetPropertyValuePtr(NewValue)
40 Возвращает true
```

<a id="sym-890342"></a>

## UPropertyAnimatorCoreVectorHandler::IsAdditiveSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.cpp, строка 43 · function

```
bool UPropertyAnimatorCoreVectorHandler::IsAdditiveSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-890343"></a>

## UPropertyAnimatorCoreVectorHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.cpp, строка 48 · function

```
bool UPropertyAnimatorCoreVectorHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 48–64

```
50 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
51 Объявляет — const TValueOrError<FVector*, EPropertyBagResult> ValueResult = InValue.GetValueStruct<FVector>(PropertyHash);
52 Если (!ValueResult.HasValue())
54   Возвращает false
57 Объявляет — FVector Value;
58 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
60 Объявляет — FVector NewValue = Value + *ValueResult.GetValue();
61 Вызывает InPropertyData.SetPropertyValuePtr(&NewValue)
63 Возвращает true
```

<a id="sym-890344"></a>

## UPropertyAnimatorCoreVectorHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.cpp, строка 66 · function

```
bool UPropertyAnimatorCoreVectorHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

AST · строки 66–80

```
68 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
69 Объявляет — const TValueOrError<FVector*, EPropertyBagResult> ValueAResult = InValueA.GetValueStruct<FVector>(PropertyHash);
70 Объявляет — const TValueOrError<FVector*, EPropertyBagResult> ValueBResult = InValueB.GetValueStruct<FVector>(PropertyHash);
71 Если (!ValueAResult.HasValue() || !ValueBResult.HasValue())
73   Возвращает false
76 Объявляет — const FVector NewValue = *ValueAResult.GetValue() + *ValueBResult.GetValue();
77 Объявляет — const EPropertyBagResult Result = OutValue.SetValueStruct(PropertyHash, NewValue);
79 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890345"></a>

## UPropertyAnimatorCoreVectorHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.cpp, строка 82 · function

```
bool UPropertyAnimatorCoreVectorHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

AST · строки 82–98

```
84 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
85 Объявляет — const TValueOrError<FVector*, EPropertyBagResult> ValueResult = InValue.GetValueStruct<FVector>(PropertyHash);
86 Если (!ValueResult.HasValue())
88   Возвращает false
91 Объявляет — FVector Value;
92 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
94 Объявляет — const FVector NewValue = Value + *ValueResult.GetValue();
95 Объявляет — EPropertyBagResult Result = OutValue.SetValueStruct(PropertyHash, NewValue);
97 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890346"></a>

## UPropertyAnimatorCoreVectorHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.cpp, строка 100 · function

```
bool UPropertyAnimatorCoreVectorHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

AST · строки 100–114

```
102 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
103 Объявляет — const TValueOrError<FVector*, EPropertyBagResult> ValueAResult = InValueA.GetValueStruct<FVector>(PropertyHash);
104 Объявляет — const TValueOrError<FVector*, EPropertyBagResult> ValueBResult = InValueB.GetValueStruct<FVector>(PropertyHash);
105 Если (!ValueAResult.HasValue() || !ValueBResult.HasValue())
107   Возвращает false
110 Объявляет — const FVector NewValue = *ValueAResult.GetValue() - *ValueBResult.GetValue();
111 Объявляет — EPropertyBagResult Result = OutValue.SetValueStruct(PropertyHash, NewValue);
113 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890347"></a>

## UPropertyAnimatorCoreVectorHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.cpp, строка 116 · function

```
bool UPropertyAnimatorCoreVectorHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

AST · строки 116–132

```
118 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
119 Объявляет — const TValueOrError<FVector*, EPropertyBagResult> ValueResult = InValue.GetValueStruct<FVector>(PropertyHash);
120 Если (!ValueResult.HasValue())
122   Возвращает false
125 Объявляет — FVector Value;
126 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
128 Объявляет — FVector NewValue = Value - *ValueResult.GetValue();
129 Вызывает InPropertyData.SetPropertyValuePtr(&NewValue)
131 Возвращает true
```

<a id="sym-890348"></a>

## UPropertyAnimatorCoreVectorHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.cpp, строка 134 · function

```
bool UPropertyAnimatorCoreVectorHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

AST · строки 134–150

```
136 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
137 Объявляет — const TValueOrError<FVector*, EPropertyBagResult> ValueResult = InValue.GetValueStruct<FVector>(PropertyHash);
138 Если (!ValueResult.HasValue())
140   Возвращает false
143 Объявляет — FVector Value;
144 Вызывает InPropertyData.GetPropertyValuePtr(&Value)
146 Объявляет — const FVector NewValue = Value - *ValueResult.GetValue();
147 Объявляет — const EPropertyBagResult Result = OutValue.SetValueStruct(PropertyHash, NewValue);
149 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-890349"></a>

## UPropertyAnimatorCoreVectorHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.cpp, строка 152 · function

```
bool UPropertyAnimatorCoreVectorHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

AST · строки 152–158

```
154 Объявляет — const FName PropertyHash(InPropertyData.GetLocatorPathHash());
155 Вызывает OutValue.AddProperty(PropertyHash, EPropertyBagPropertyType::Struct, TBaseStructure<FVector>::Get())
156 Вызывает OutValue.SetValueStruct(PropertyHash, FVector::ZeroVector)
157 Возвращает true
```

<a id="sym-890350"></a>

## UPropertyAnimatorCoreVectorHandler::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.h, строка 16 · prototype

```
bool UPropertyAnimatorCoreVectorHandler::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890339)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreHandlerBase
```

<a id="sym-890351"></a>

## UPropertyAnimatorCoreVectorHandler::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.h, строка 17 · prototype

```
bool UPropertyAnimatorCoreVectorHandler::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890340)

<a id="sym-890352"></a>

## UPropertyAnimatorCoreVectorHandler::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.h, строка 18 · prototype

```
bool UPropertyAnimatorCoreVectorHandler::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890341)

<a id="sym-890353"></a>

## UPropertyAnimatorCoreVectorHandler::IsAdditiveSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.h, строка 19 · prototype

```
bool UPropertyAnimatorCoreVectorHandler::IsAdditiveSupported() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890342)

<a id="sym-890354"></a>

## UPropertyAnimatorCoreVectorHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.h, строка 20 · prototype

```
bool UPropertyAnimatorCoreVectorHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890343)

<a id="sym-890355"></a>

## UPropertyAnimatorCoreVectorHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.h, строка 21 · prototype

```
bool UPropertyAnimatorCoreVectorHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890344)

<a id="sym-890356"></a>

## UPropertyAnimatorCoreVectorHandler::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.h, строка 22 · prototype

```
bool UPropertyAnimatorCoreVectorHandler::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890345)

<a id="sym-890357"></a>

## UPropertyAnimatorCoreVectorHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.h, строка 23 · prototype

```
bool UPropertyAnimatorCoreVectorHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890346)

<a id="sym-890358"></a>

## UPropertyAnimatorCoreVectorHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.h, строка 24 · prototype

```
bool UPropertyAnimatorCoreVectorHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890347)

<a id="sym-890359"></a>

## UPropertyAnimatorCoreVectorHandler::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.h, строка 25 · prototype

```
bool UPropertyAnimatorCoreVectorHandler::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890348)

<a id="sym-890360"></a>

## UPropertyAnimatorCoreVectorHandler::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/Handlers/PropertyAnimatorCoreVectorHandler.h, строка 26 · prototype

```
bool UPropertyAnimatorCoreVectorHandler::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890349)

<a id="sym-890361"></a>

## UPropertyAnimatorCoreContext::ResolveProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 13 · function

```
TArray<FPropertyAnimatorCoreData> UPropertyAnimatorCoreContext::ResolveProperty(bool bInForEvaluation) const
```

AST · строки 13–27

```
15 Объявляет — TArray<FPropertyAnimatorCoreData> ResolvedProperties;
17 Если (UPropertyAnimatorCoreResolver* PropertyResolver = GetResolver())
19   Вызывает PropertyResolver->ResolveTemplateProperties(AnimatedProperty, ResolvedProperties, bInForEvaluation)
21 Иначе
23   Вызывает ResolvedProperties.Add(AnimatedProperty)
26 Возвращает ResolvedProperties
```

<a id="sym-890362"></a>

## UPropertyAnimatorCoreContext::GetAnimatedPropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 29 · function

```
FName UPropertyAnimatorCoreContext::GetAnimatedPropertyName()
```

Возвращает результат GET_MEMBER_NAME_STRING_CHECKED с аргументами UPropertyAnimatorCoreContext, AnimatedProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreContext, AnimatedProperty)
```

<a id="sym-890363"></a>

## UPropertyAnimatorCoreContext::GetAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 34 · function

```
UPropertyAnimatorCoreBase * UPropertyAnimatorCoreContext::GetAnimator() const
```

AST · строки 34–37

```
36 Возвращает GetTypedOuter<UPropertyAnimatorCoreBase>()
```

<a id="sym-890364"></a>

## UPropertyAnimatorCoreContext::GetHandler

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 39 · function

```
UPropertyAnimatorCoreHandlerBase * UPropertyAnimatorCoreContext::GetHandler() const
```

AST · строки 39–51

```
41 Если (!HandlerWeak.IsValid())
43   Если (const UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
45     Объявляет — UPropertyAnimatorCoreContext* MutableThis = const_cast<UPropertyAnimatorCoreContext*>(this);
46     Записывает в MutableThis->HandlerWeak значение AnimatorSubsystem->GetHandler(AnimatedProperty)
50 Возвращает HandlerWeak.Get()
```

<a id="sym-890365"></a>

## UPropertyAnimatorCoreContext::GetResolver

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 53 · function

```
UPropertyAnimatorCoreResolver * UPropertyAnimatorCoreContext::GetResolver() const
```

AST · строки 53–61

```
55 Если (Resolver)
57   Возвращает Resolver
60 Возвращает AnimatedProperty.GetPropertyResolver()
```

<a id="sym-890366"></a>

## UPropertyAnimatorCoreContext::IsResolvable

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 63 · function

```
bool UPropertyAnimatorCoreContext::IsResolvable() const
```

Возвращает результат AnimatedProperty.IsResolvable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает AnimatedProperty.IsResolvable()
```

<a id="sym-890367"></a>

## UPropertyAnimatorCoreContext::IsConverted

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 68 · function

```
bool UPropertyAnimatorCoreContext::IsConverted() const
```

AST · строки 68–71

```
70 Возвращает !!ConverterClass.Get()
```

<a id="sym-890368"></a>

## UPropertyAnimatorCoreContext::SetAnimated

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 73 · function

```
void UPropertyAnimatorCoreContext::SetAnimated(bool bInAnimated)
```

AST · строки 73–82

```
75 Если (bAnimated == bInAnimated)
77   Завершает вызов без значения
80 Записывает в bAnimated значение bInAnimated
81 Вызывает OnAnimatedChanged()
```

<a id="sym-890369"></a>

## UPropertyAnimatorCoreContext::SetMagnitude

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 84 · function

```
void UPropertyAnimatorCoreContext::SetMagnitude(float InMagnitude)
```

AST · строки 84–87

```
86 Записывает в Magnitude значение FMath::Clamp(InMagnitude, 0.f, 1.f)
```

<a id="sym-890370"></a>

## UPropertyAnimatorCoreContext::SetTimeOffset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 89 · function

```
void UPropertyAnimatorCoreContext::SetTimeOffset(double InOffset)
```

Выполняет присваивание TimeOffset из InOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–92

```
91 Записывает в TimeOffset значение InOffset
```

<a id="sym-890371"></a>

## UPropertyAnimatorCoreContext::SetMode

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 94 · function

```
void UPropertyAnimatorCoreContext::SetMode(EPropertyAnimatorCoreMode InMode)
```

AST · строки 94–104

```
96 Если (InMode == Mode)
98   Завершает вызов без значения
101 Вызывает Restore()
102 Записывает в Mode значение InMode
103 Вызывает OnModeChanged()
```

<a id="sym-890372"></a>

## UPropertyAnimatorCoreContext::SetConverterClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 106 · function

```
void UPropertyAnimatorCoreContext::SetConverterClass(const TSubclassOf<UPropertyAnimatorCoreConverterBase> & InConverterClass)
```

AST · строки 106–118

```
108 Записывает в ConverterClass значение InConverterClass
110 Если (const UPropertyAnimatorCoreConverterBase* Converter = InConverterClass.GetDefaultObject())
112   Если (const UScriptStruct* RuleStruct = Converter->GetConversionRuleStruct())
114     Вызывает ConverterRule.InitializeAsScriptStruct(RuleStruct)
115     Вызывает CheckEditConverterRule()
```

<a id="sym-890373"></a>

## UPropertyAnimatorCoreContext::PostLoad

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 120 · function

```
void UPropertyAnimatorCoreContext::PostLoad()
```

AST с фрагментами · строки 120–161

```
122 Вызывает Super::PostLoad()
124 Вызывает CheckEditConditions()
126 Если (UPropertyAnimatorCoreResolver* PropertyResolver = AnimatedProperty.GetPropertyResolver())
128   Объявляет — TSet<FPropertyAnimatorCoreData> ResolvedProperties;
129   Если (PropertyResolver->FixUpProperty(AnimatedProperty))
131     Вызывает UE_LOGF(LogPropertyAnimatorCore, Log, "Fixed up property %ls using %ls resolver", *AnimatedProperty.GetPropertyDisplayName(), *PropertyResolver->GetResolverName().ToString())
135 Вызывает AnimatedProperty.GeneratePropertyPath()
137 Перебор — for (const FPropertyAnimatorCoreData& Property : ResolveProperty(/** Evaluation */false))
139   Объявляет — const FName OldPropertyPath(Property.GetPathHash());
140   Объявляет — const FName NewPropertyPath(Property.GetLocatorPathHash());
142   Если (DeltaPropertyValues.RenameProperty(OldPropertyPath, NewPropertyPath) == EPropertyBagAlterationResult::Success)
144     Вызывает UE_LOGF(LogPropertyAnimatorCore, Log, "Property %ls in delta property bag migrated successfully %ls to %ls", *Property.GetPropertyDisplayName(), *OldPropertyPath.ToString(), *NewPropertyPath.ToString())
147   Если (OriginalPropertyValues.RenameProperty(OldPropertyPath, NewPropertyPath) == EPropertyBagAlterationResult::Success)
149     Вызывает UE_LOGF(LogPropertyAnimatorCore, Log, "Property %ls in absolute property bag migrated successfully %ls to %ls", *Property.GetPropertyDisplayName(), *OldPropertyPath.ToString(), *NewPropertyPath.ToString())
154 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, [this](float) { Restore(); /** Stop ticker */ return false; }))
```

<a id="sym-890374"></a>

## UPropertyAnimatorCoreContext::PostLoad::__anonc056c9e80102

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 155 · function

```
UPropertyAnimatorCoreContext::PostLoad::__anonc056c9e80102(float)
```

Лямбда AST · строки 155–160

```
154 Захват лямбды — [this]
156 Вызывает Restore()
159 Возвращает false
```

<a id="sym-890375"></a>

## UPropertyAnimatorCoreContext::PreEditChange

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 164 · function

```
void UPropertyAnimatorCoreContext::PreEditChange(FProperty * InPropertyAboutToChange)
```

AST · строки 164–179

```
166 Вызывает Super::PreEditChange(InPropertyAboutToChange)
168 Если (!InPropertyAboutToChange)
170   Завершает вызов без значения
173 Объявляет — const FName MemberName = InPropertyAboutToChange->GetFName();
175 Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreContext, Mode))
177   Вызывает Restore()
```

<a id="sym-890376"></a>

## UPropertyAnimatorCoreContext::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 181 · function

```
void UPropertyAnimatorCoreContext::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 181–195

```
183 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
185 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
187 Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreContext, Mode))
189   Вызывает OnModeChanged()
191 Иначе
191   Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreContext, bAnimated))
193     Вызывает OnAnimatedChanged()
```

<a id="sym-890377"></a>

## UPropertyAnimatorCoreContext::ImportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 198 · function

```
bool UPropertyAnimatorCoreContext::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 198–240

```
200 Объявляет — TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> ObjectArchive = InValue->AsMutableObject();
202 Если (!ObjectArchive)
204   Возвращает false
207 Объявляет — bool bAnimatedArchive = bAnimated;
208 Вызывает ObjectArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreContext, bAnimated), bAnimatedArchive)
209 Вызывает SetAnimated(bAnimatedArchive)
211 Если (bEditMagnitude)
213   Объявляет — double MagnitudeArchive = Magnitude;
214   Вызывает ObjectArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreContext, Magnitude), MagnitudeArchive)
215   Вызывает SetMagnitude(MagnitudeArchive)
217   Объявляет — double TimeOffsetArchive = TimeOffset;
218   Вызывает ObjectArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreContext, TimeOffset), TimeOffsetArchive)
219   Вызывает SetTimeOffset(TimeOffsetArchive)
222 Если (bEditMode)
224   Объявляет — int64 ModeArchive = static_cast<int64>(Mode);
225   Вызывает ObjectArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreContext, Mode), ModeArchive)
226   Вызывает SetMode(static_cast<EPropertyAnimatorCoreMode>(ModeArchive))
229 Если (Resolver)
231   Если (ObjectArchive->Has(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreContext, Resolver), EPropertyAnimatorCorePresetArchiveType::Object))
233     Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> ResolverArchive;
234     Вызывает ObjectArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreContext, Resolver), ResolverArchive)
235     Вызывает Resolver->ImportPreset(InPreset, ResolverArchive.ToSharedRef())
239 Возвращает true
```

<a id="sym-890378"></a>

## UPropertyAnimatorCoreContext::ExportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 242 · function

```
bool UPropertyAnimatorCoreContext::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 242–272

```
244 Объявляет — TSharedRef<FPropertyAnimatorCorePresetObjectArchive> ContextArchive = InPreset->GetArchiveImplementation()->CreateObject();
245 Записывает в OutValue значение ContextArchive
247 Вызывает ContextArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreContext, bAnimated), bAnimated)
249 Если (bEditMagnitude)
251   Вызывает ContextArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreContext, Magnitude), Magnitude)
252   Вызывает ContextArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreContext, TimeOffset), TimeOffset)
255 Если (bEditMode)
257   Вызывает ContextArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreContext, Mode), static_cast<uint64>(Mode))
260 Вызывает ContextArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreContext, AnimatedProperty), AnimatedProperty.GetLocatorPath())
262 Если (Resolver)
264   Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> ResolverArchive;
265   Если (Resolver->ExportPreset(InPreset, ResolverArchive) && ResolverArchive.IsValid())
267     Вызывает ContextArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreContext, Resolver), ResolverArchive.ToSharedRef())
271 Возвращает true
```

<a id="sym-890379"></a>

## UPropertyAnimatorCoreContext::OnAnimatedPropertyLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 274 · function

```
void UPropertyAnimatorCoreContext::OnAnimatedPropertyLinked()
```

AST · строки 274–284

```
276 Если (const UPropertyAnimatorCoreResolver* PropertyResolver = AnimatedProperty.GetPropertyResolver())
278   Если (!PropertyResolver->GetClass()->HasAnyClassFlags(CLASS_Abstract | CLASS_Transient))
280     Записывает в bEditResolver значение true
281     Записывает в Resolver значение NewObject<UPropertyAnimatorCoreResolver>(this, PropertyResolver->GetClass())
```

<a id="sym-890380"></a>

## UPropertyAnimatorCoreContext::OnModeChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 286 · function

```
void UPropertyAnimatorCoreContext::OnModeChanged()
```

AST · строки 286–297

```
288 Если (const UPropertyAnimatorCoreHandlerBase* Handler = GetHandler())
290   Если (Mode == EPropertyAnimatorCoreMode::Additive && !Handler->IsAdditiveSupported())
292     Записывает в Mode значение EPropertyAnimatorCoreMode::Absolute
295   Вызывает Save()
```

<a id="sym-890381"></a>

## UPropertyAnimatorCoreContext::ResolvePropertyOwner

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 299 · function

```
bool UPropertyAnimatorCoreContext::ResolvePropertyOwner(AActor * InNewOwner)
```

AST с фрагментами · строки 299–329

```
301 Объявляет — AActor* NewOwningActor = InNewOwner ? InNewOwner : GetTypedOuter<AActor>();
302 Объявляет — const UObject* CurrentOwningActor = AnimatedProperty.GetOwningActor();
304 Если (CurrentOwningActor == NewOwningActor)
306   Возвращает true
309 Объявляет — const bool bFound = IsValid(NewOwningActor);
312 Объявляет — UObject* NewOwner = FPropertyAnimatorCoreData(NewOwningActor, AnimatedProperty.GetLocatorPath()).GetOwner();
314 Объявляет — const FProperty* MemberProperty = AnimatedProperty.GetMemberProperty();
315 Объявляет — UClass* PropertyOwningClass = MemberProperty->GetOwnerClass();
317 Если (bFound && IsValid(NewOwner) && NewOwner->GetClass()->IsChildOf(PropertyOwningClass) && FindFProperty<FProperty>(NewOwner->GetClass(), AnimatedProperty.GetMemberPropertyName()))
322   Вызывает SetAnimatedPropertyOwner(NewOwner)
323   Возвращает true
326 Вызывает UE_LOGF(LogPropertyAnimatorCore, Warning, "Could not resolve property %ls on actor %ls", *AnimatedProperty.GetLocatorPath(), NewOwningActor ? *NewOwningActor->GetActorNameOrLabel() : TEXT("Invalid"))
328 Возвращает false
```

<a id="sym-890382"></a>

## UPropertyAnimatorCoreContext::ConstructInternal

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 331 · function

```
void UPropertyAnimatorCoreContext::ConstructInternal(const FPropertyAnimatorCoreData & InProperty)
```

AST · строки 331–337

```
333 Записывает в AnimatedProperty значение InProperty
334 Вызывает CheckEditConditions()
335 Вызывает SetMode(EPropertyAnimatorCoreMode::Additive)
336 Вызывает OnAnimatedPropertyLinked()
```

<a id="sym-890383"></a>

## UPropertyAnimatorCoreContext::SetAnimatedPropertyOwner

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 339 · function

```
void UPropertyAnimatorCoreContext::SetAnimatedPropertyOwner(UObject * InNewOwner)
```

AST · строки 339–356

```
341 Если (!IsValid(InNewOwner))
343   Завершает вызов без значения
346 Если (!FindFProperty<FProperty>(InNewOwner->GetClass(), AnimatedProperty.GetMemberPropertyName()))
348   Завершает вызов без значения
351 Объявляет — constexpr bool bEvenIfPendingKill = true;
352 Объявляет — UObject* PreviousOwner = AnimatedProperty.GetOwnerWeak().Get(bEvenIfPendingKill);
353 Записывает в AnimatedProperty значение FPropertyAnimatorCoreData(InNewOwner, AnimatedProperty.GetChainProperties(), AnimatedProperty.GetPropertyResolverClass())
355 Вызывает OnAnimatedPropertyOwnerUpdated(PreviousOwner, InNewOwner)
```

<a id="sym-890384"></a>

## UPropertyAnimatorCoreContext::CheckEditMode

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 358 · function

```
void UPropertyAnimatorCoreContext::CheckEditMode()
```

AST · строки 358–364

```
360 Если (const UPropertyAnimatorCoreHandlerBase* Handler = GetHandler())
362   Записывает в bEditMode значение Handler->IsAdditiveSupported()
```

<a id="sym-890385"></a>

## UPropertyAnimatorCoreContext::CheckEditConverterRule

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 366 · function

```
void UPropertyAnimatorCoreContext::CheckEditConverterRule()
```

AST · строки 366–369

```
368 Записывает в bEditConverterRule значение ConverterRule.IsValid()
```

<a id="sym-890386"></a>

## UPropertyAnimatorCoreContext::CheckEditResolver

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 371 · function

```
void UPropertyAnimatorCoreContext::CheckEditResolver()
```

AST · строки 371–374

```
373 Записывает в bEditResolver значение AnimatedProperty.IsResolvable()
```

<a id="sym-890387"></a>

## UPropertyAnimatorCoreContext::GetConverterRulePtr

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 376 · function

```
void * UPropertyAnimatorCoreContext::GetConverterRulePtr(const UScriptStruct * InStruct)
```

AST · строки 376–384

```
378 Если (ConverterRule.IsValid() && ConverterRule.GetScriptStruct()->IsChildOf(InStruct))
380   Возвращает ConverterRule.GetMutableMemory()
383 Возвращает nullptr
```

<a id="sym-890388"></a>

## UPropertyAnimatorCoreContext::CheckEditConditions

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 386 · function

```
void UPropertyAnimatorCoreContext::CheckEditConditions()
```

AST · строки 386–393

```
388 Вызывает CheckEditMagnitude()
389 Вызывает CheckEditTimeOffset()
390 Вызывает CheckEditMode()
391 Вызывает CheckEditConverterRule()
392 Вызывает CheckEditResolver()
```

<a id="sym-890389"></a>

## UPropertyAnimatorCoreContext::CheckEditMagnitude

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 395 · function

```
void UPropertyAnimatorCoreContext::CheckEditMagnitude()
```

AST · строки 395–400

```
397 Записывает в bEditMagnitude значение AnimatedProperty.IsA<FNumericProperty>() || AnimatedProperty.HasA<FNumericProperty>() || AnimatedProperty.IsA<FBoolProperty>()
```

<a id="sym-890390"></a>

## UPropertyAnimatorCoreContext::CheckEditTimeOffset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 402 · function

```
void UPropertyAnimatorCoreContext::CheckEditTimeOffset()
```

Выполняет присваивание bEditTimeOffset из bEditMagnitude. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 402–405

```
404 Записывает в bEditTimeOffset значение bEditMagnitude
```

<a id="sym-890391"></a>

## UPropertyAnimatorCoreContext::Restore

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 407 · function

```
void UPropertyAnimatorCoreContext::Restore()
```

AST · строки 407–441

```
409 Если (OriginalPropertyValues.GetNumPropertiesInBag() == 0 && DeltaPropertyValues.GetNumPropertiesInBag() == 0)
412   Завершает вызов без значения
415 Объявляет — UPropertyAnimatorCoreHandlerBase* Handler = GetHandler();
417 Если (!Handler)
419   Завершает вызов без значения
422 Если (Mode == EPropertyAnimatorCoreMode::Absolute)
424   Перебор — for (const FPropertyAnimatorCoreData& ResolvedProperty : ResolveProperty(false))
427     Вызывает Handler->SetValue(ResolvedProperty, OriginalPropertyValues)
430 Иначе
432   Перебор — for (const FPropertyAnimatorCoreData& ResolvedProperty : ResolveProperty(false))
435     Вызывает Handler->SubtractValue(ResolvedProperty, DeltaPropertyValues)
439 Вызывает OriginalPropertyValues.Reset()
440 Вызывает DeltaPropertyValues.Reset()
```

<a id="sym-890392"></a>

## UPropertyAnimatorCoreContext::Save

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 443 · function

```
void UPropertyAnimatorCoreContext::Save()
```

AST · строки 443–473

```
445 Объявляет — UPropertyAnimatorCoreHandlerBase* Handler = GetHandler();
447 Если (!Handler)
449   Завершает вызов без значения
452 Перебор — for (const FPropertyAnimatorCoreData& PropertyData : ResolveProperty(false))
454   Объявляет — const FName Name(PropertyData.GetLocatorPathHash());
455   Если (!OriginalPropertyValues.FindPropertyDescByName(Name))
457     Объявляет — const FProperty* Property = PropertyData.GetLeafProperty();
458     Вызывает OriginalPropertyValues.AddProperty(Name, Property)
461     Вызывает Handler->GetValue(PropertyData, OriginalPropertyValues)
464   Если (!DeltaPropertyValues.FindPropertyDescByName(Name))
466     Объявляет — const FProperty* Property = PropertyData.GetLeafProperty();
467     Вызывает DeltaPropertyValues.AddProperty(Name, Property)
470     Вызывает Handler->GetDefaultValue(PropertyData, DeltaPropertyValues)
```

<a id="sym-890393"></a>

## UPropertyAnimatorCoreContext::OnAnimatedChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 475 · function

```
void UPropertyAnimatorCoreContext::OnAnimatedChanged()
```

AST · строки 475–481

```
477 Если (!bAnimated)
479   Вызывает Restore()
```

<a id="sym-890394"></a>

## UPropertyAnimatorCoreContext::CommitEvaluationResult

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreContext.cpp, строка 483 · function

```
void UPropertyAnimatorCoreContext::CommitEvaluationResult(const FPropertyAnimatorCoreData & InResolvedProperty,FInstancedPropertyBag & InEvaluatedValues)
```

AST · строки 483–528

```
485 Если (!IsAnimated())
487   Завершает вызов без значения
490 Объявляет — UPropertyAnimatorCoreHandlerBase* Handler = GetHandler();
492 Если (!Handler)
494   Завершает вызов без значения
497 Объявляет — const FName PropertyName(InResolvedProperty.GetLocatorPathHash());
499 Объявляет — const FPropertyBagPropertyDesc* FromProperty = InEvaluatedValues.FindPropertyDescByName(PropertyName);
500 Объявляет — const FPropertyBagPropertyDesc* ToProperty = DeltaPropertyValues.FindPropertyDescByName(PropertyName);
502 Вызывает checkf(!!FromProperty && !!ToProperty, TEXT("Property bags are missing the evaluated property"))
504 Если (UPropertyAnimatorCoreConverterBase* Converter = ConverterClass.GetDefaultObject())
506   Если (!Converter->Convert(*FromProperty, InEvaluatedValues, *ToProperty, InEvaluatedValues, ConverterRule))
508     Завершает вызов без значения
512 Если (Mode == EPropertyAnimatorCoreMode::Additive)
515   Вызывает Handler->SubtractValue(InResolvedProperty, DeltaPropertyValues, DeltaPropertyValues)
518   Вызывает Handler->AddValue(InResolvedProperty, DeltaPropertyValues, InEvaluatedValues, InEvaluatedValues)
521   Вызывает Handler->SubtractValue(InResolvedProperty, InEvaluatedValues, DeltaPropertyValues, DeltaPropertyValues)
524 Вызывает Handler->SetValue(InResolvedProperty, InEvaluatedValues)
527 Вызывает InEvaluatedValues.RemovePropertyByName(PropertyName)
```

<a id="sym-890395"></a>

## FPropertyAnimatorCoreData::FPropertyAnimatorCoreData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 8 · function

```
FPropertyAnimatorCoreData::FPropertyAnimatorCoreData(UObject * InObject,FProperty * InMemberProperty,FProperty * InProperty,TSubclassOf<UPropertyAnimatorCoreResolver> InResolverClass)
```

AST · строки 8–32

```
9 Инициализирует — : OwnerWeak(InObject) , PropertyResolverClass(InResolverClass)
12 Если (InMemberProperty && InProperty && InMemberProperty == InProperty)
14   Записывает в InProperty значение nullptr
17 Цикл — for (FProperty* CurrentProperty = InProperty; CurrentProperty && CurrentProperty != InMemberProperty;)
19   Вызывает ChainProperties.Add(CurrentProperty)
20   Записывает в CurrentProperty значение CurrentProperty->GetOwner<FProperty>()
23 Если (InMemberProperty)
25   Вызывает ChainProperties.Push(InMemberProperty)
28 Вызывает Algo::Reverse(ChainProperties)
30 Вызывает GeneratePropertyPath()
31 Вызывает FindSetterFunctions()
```

<a id="sym-890396"></a>

## FPropertyAnimatorCoreData::FPropertyAnimatorCoreData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 34 · function

```
FPropertyAnimatorCoreData::FPropertyAnimatorCoreData(UObject * InObject,const TArray<FProperty * > & InChainProperties,TSubclassOf<UPropertyAnimatorCoreResolver> InResolverClass)
```

AST · строки 34–48

```
35 Инициализирует — : OwnerWeak(InObject) , PropertyResolverClass(InResolverClass)
38 Перебор — for (FProperty* ChainProperty : InChainProperties)
40   Если (ChainProperty)
42     Вызывает ChainProperties.Add(ChainProperty)
46 Вызывает GeneratePropertyPath()
47 Вызывает FindSetterFunctions()
```

<a id="sym-890397"></a>

## FPropertyAnimatorCoreData::FPropertyAnimatorCoreData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 50 · function

```
FPropertyAnimatorCoreData::FPropertyAnimatorCoreData(UObject * InObject,const TArray<FProperty * > & InChainProperties,FProperty * InProperty,TSubclassOf<UPropertyAnimatorCoreResolver> InResolverClass)
```

AST · строки 50–69

```
51 Инициализирует — : OwnerWeak(InObject) , PropertyResolverClass(InResolverClass)
54 Перебор — for (FProperty* ChainProperty : InChainProperties)
56   Если (ChainProperty)
58     Вызывает ChainProperties.Add(ChainProperty)
62 Если (InProperty)
64   Вызывает ChainProperties.AddUnique(InProperty)
67 Вызывает GeneratePropertyPath()
68 Вызывает FindSetterFunctions()
```

<a id="sym-890398"></a>

## FPropertyAnimatorCoreData::FPropertyAnimatorCoreData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 71 · function

```
FPropertyAnimatorCoreData::FPropertyAnimatorCoreData(AActor * InActor,const FString & InPropertyLocatorPath)
```

AST · строки 71–221

```
73 Объявляет — UPropertyAnimatorCoreSubsystem* Subsystem = UPropertyAnimatorCoreSubsystem::Get();
75 Если (!InActor || InPropertyLocatorPath.IsEmpty() || !Subsystem)
77   Завершает вызов без значения
80 Объявляет — UPropertyAnimatorCoreResolver* Resolver = nullptr;
82 Объявляет — TArray<FString> Elements;
83 Вызывает InPropertyLocatorPath.ParseIntoArray(Elements, TEXT(";"))
85 Если (Elements.Num() < 2)
87   Завершает вызов без значения
90 Объявляет — int32 ElementIndex = 0;
93 Если (Elements.Num() == 3)
95   Объявляет — FString ResolverClass;
96   Объявляет — FString ResolverName;
97   Вызывает Elements[ElementIndex++].Split(TEXT(":"), &ResolverClass, &ResolverName)
99   Записывает в Resolver значение Subsystem->FindResolverByName(FName(ResolverName))
100   Записывает в Resolver значение Resolver ? Resolver : Subsystem->FindResolverByClass(LoadObject<UClass>(nullptr, *ResolverClass))
102   Если (Resolver)
104     Записывает в PropertyResolverClass значение Resolver->GetClass()
109 Объявляет — TArray<FString> Outers;
110 Вызывает Elements[ElementIndex++].ParseIntoArray(Outers, TEXT(","))
113 Объявляет — TArray<FString> Properties;
114 Вызывает Elements[ElementIndex].ParseIntoArray(Properties, TEXT(","))
116 Перебор — for (const FString& PropertyPath : Properties)
118   Объявляет — FProperty* Property = FindFProperty<FProperty>(*PropertyPath);
120   Если (!Property)
122     Выходит из ближайшего цикла или switch — break;
125   Вызывает ChainProperties.Add(Property)
129 Если (const FProperty* MemberProperty = GetMemberProperty())
131   Объявляет — UClass* MemberOwningClass = MemberProperty->GetOwnerClass();
133   Объявляет — UObject* FoundObject = InActor;
134   Цикл — for (int32 Index = 0; Index < Outers.Num(); Index++)
136     Объявляет — FString OuterClass;
137     Объявляет — FString OuterName;
138     Вызывает Outers[Index].Split(TEXT(":"), &OuterClass, &OuterName)
140     Объявляет — TArray<UObject*> OwnedObjects;
141     Вызывает GetObjectsWithOuter(FoundObject, OwnedObjects, EGetObjectsFlags::None)
143     Объявляет — bool bFound = false;
146     Перебор — for (UObject* OwnedObject : OwnedObjects)
148       Если (OwnedObject->GetName() == OuterName)
150         Записывает в FoundObject значение OwnedObject
151         Записывает в bFound значение true
152         Выходит из ближайшего цикла или switch — break;
157     Если (!bFound)
159       Перебор — for (UObject* OwnedObject : OwnedObjects)
161         Если (OwnedObject->GetClass()->GetClassPathName().ToString() == OuterClass)
163           Записывает в FoundObject значение OwnedObject
164           Записывает в bFound значение true
165           Выходит из ближайшего цикла или switch — break;
171     Если (!bFound && (Outers.Num() - 1) == Index && MemberProperty)
173       Перебор — for (UObject* OwnedObject : OwnedObjects)
175         Если (OwnedObject->GetClass()->IsChildOf(MemberOwningClass))
177           Записывает в FoundObject значение OwnedObject
178           Записывает в bFound значение true
179           Выходит из ближайшего цикла или switch — break;
184     Если (!bFound)
186       Записывает в FoundObject значение nullptr
187       Выходит из ближайшего цикла или switch — break;
191   Записывает в OwnerWeak значение FoundObject
194   Если (!FoundObject && Resolver && MemberProperty)
196     Объявляет — TSet<FPropertyAnimatorCoreData> ResolvableProperties;
197     Вызывает Resolver->GetTemplateProperties(InActor, ResolvableProperties)
199     Перебор — for (const FPropertyAnimatorCoreData& ResolvableProperty : ResolvableProperties)
201       Объявляет — UObject* PropertyOwner = ResolvableProperty.GetOwner();
203       Если (!PropertyOwner)
205         Переходит к следующей итерации — continue;
208       Если (PropertyOwner->IsA(MemberOwningClass))
210         Записывает в FoundObject значение PropertyOwner
211         Выходит из ближайшего цикла или switch — break;
215     Записывает в OwnerWeak значение FoundObject
219 Вызывает GeneratePropertyPath()
220 Вызывает FindSetterFunctions()
```

<a id="sym-890399"></a>

## FPropertyAnimatorCoreData::IsResolvable

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 223 · function

```
bool FPropertyAnimatorCoreData::IsResolvable() const
```

AST · строки 223–226

```
225 Возвращает PropertyResolverClass.Get() != nullptr
```

<a id="sym-890400"></a>

## FPropertyAnimatorCoreData::GetPropertyResolver

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 228 · function

```
UPropertyAnimatorCoreResolver * FPropertyAnimatorCoreData::GetPropertyResolver() const
```

AST · строки 228–236

```
230 Если (IsResolvable())
232   Возвращает PropertyResolverClass.GetDefaultObject()
235 Возвращает nullptr
```

<a id="sym-890401"></a>

## FPropertyAnimatorCoreData::GetPropertyResolverClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 238 · function

```
TSubclassOf<UPropertyAnimatorCoreResolver> FPropertyAnimatorCoreData::GetPropertyResolverClass() const
```

AST · строки 238–241

```
240 Возвращает PropertyResolverClass
```

<a id="sym-890402"></a>

## FPropertyAnimatorCoreData::GetOwningActor

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 243 · function

```
AActor * FPropertyAnimatorCoreData::GetOwningActor() const
```

AST · строки 243–258

```
245 Объявляет — UObject* Owner = GetOwner();
247 Если (!IsValid(Owner))
249   Возвращает nullptr
252 Если (AActor* const OwningActor = Cast<AActor>(Owner))
254   Возвращает OwningActor
257 Возвращает Owner->GetTypedOuter<AActor>()
```

<a id="sym-890403"></a>

## FPropertyAnimatorCoreData::GetOwningComponent

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 260 · function

```
UActorComponent * FPropertyAnimatorCoreData::GetOwningComponent() const
```

AST · строки 260–275

```
262 Объявляет — UObject* Owner = GetOwner();
264 Если (!IsValid(Owner))
266   Возвращает nullptr
269 Если (UActorComponent* const OwningComponent = Cast<UActorComponent>(Owner))
271   Возвращает OwningComponent
274 Возвращает Owner->GetTypedOuter<UActorComponent>()
```

<a id="sym-890404"></a>

## FPropertyAnimatorCoreData::GetOuters

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 277 · function

```
TArray<UObject * > FPropertyAnimatorCoreData::GetOuters(const UObject * InStopOuter) const
```

AST · строки 277–297

```
279 Объявляет — TArray<UObject*> Owners;
281 Объявляет — UObject* Outer = OwnerWeak.Get();
283 Если (!Outer)
285   Возвращает Owners
288 Цикл с условием — while (Outer && Outer != InStopOuter)
290   Вызывает Owners.Add(Outer)
291   Записывает в Outer значение Outer->GetOuter()
294 Вызывает Algo::Reverse(Owners)
296 Возвращает Owners
```

<a id="sym-890405"></a>

## FPropertyAnimatorCoreData::GetPropertyDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 299 · function

```
FString FPropertyAnimatorCoreData::GetPropertyDisplayName() const
```

AST · строки 299–310

```
301 Если (!PropertyDisplayName.IsEmpty())
303   Возвращает PropertyDisplayName
306 Объявляет — FPropertyAnimatorCoreData* MutableThis = const_cast<FPropertyAnimatorCoreData*>(this);
307 Вызывает MutableThis->GeneratePropertyDisplayName()
309 Возвращает PropertyDisplayName
```

<a id="sym-890406"></a>

## FPropertyAnimatorCoreData::GetPathHash

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 312 · function

```
FString FPropertyAnimatorCoreData::GetPathHash() const
```

AST · строки 312–315

```
314 Возвращает PathHash
```

<a id="sym-890407"></a>

## FPropertyAnimatorCoreData::GetLocatorPath

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 317 · function

```
FString FPropertyAnimatorCoreData::GetLocatorPath() const
```

AST · строки 317–328

```
319 Если (!LocatorPath.IsEmpty())
321   Возвращает LocatorPath
324 Объявляет — FPropertyAnimatorCoreData* MutableThis = const_cast<FPropertyAnimatorCoreData*>(this);
325 Вызывает MutableThis->GeneratePropertyLocatorPath()
327 Возвращает LocatorPath
```

<a id="sym-890408"></a>

## FPropertyAnimatorCoreData::GetLocatorPathHash

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 330 · function

```
FName FPropertyAnimatorCoreData::GetLocatorPathHash() const
```

AST · строки 330–333

```
332 Возвращает FName(LexToString(GetTypeHash(GetLocatorPath())))
```

<a id="sym-890409"></a>

## FPropertyAnimatorCoreData::GeneratePropertyLocatorPath

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 335 · function

```
void FPropertyAnimatorCoreData::GeneratePropertyLocatorPath()
```

AST · строки 335–364

```
337 Объявляет — FString NewLocatorPath;
340 Если (const UPropertyAnimatorCoreResolver* Resolver = GetPropertyResolver())
342   Обновляет NewLocatorPath операцией += с Resolver->GetClass()->GetClassPathName().ToString() + TEXT(":") + Resolver->GetResolverName().ToString() + TEXT(";")
346 Объявляет — const AActor* OwningActor = GetOwningActor();
347 Перебор — for (const UObject* Outer : GetOuters(OwningActor))
349   Обновляет NewLocatorPath операцией += с Outer->GetClass()->GetClassPathName().ToString() + TEXT(":") + Outer->GetName() + TEXT(",")
352 Вызывает NewLocatorPath.RemoveFromEnd(TEXT(","))
353 Обновляет NewLocatorPath операцией += с TEXT(";")
356 Перебор — for (const TFieldPath<FProperty>& Property : ChainProperties)
358   Обновляет NewLocatorPath операцией += с Property->GetPathName(OwningActor) + TEXT(",")
361 Вызывает NewLocatorPath.RemoveFromEnd(TEXT(","))
363 Записывает в LocatorPath значение NewLocatorPath
```

<a id="sym-890410"></a>

## FPropertyAnimatorCoreData::GeneratePropertyDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 366 · function

```
void FPropertyAnimatorCoreData::GeneratePropertyDisplayName()
```

AST · строки 366–422

```
368 Объявляет — const FString ResolverName = IsResolvable() ? (GetPropertyResolver()->GetResolverName().ToString() + TEXT(".")) : TEXT("");
372 Объявляет — FString DisplayName;
373 Объявляет — FString PropertyTypePath;
374 Перебор — for (const TFieldPath<FProperty>& ChainProperty : ChainProperties)
376   Объявляет — FString FriendlyName = ChainProperty->GetName();
378   Если (ChainProperty->IsA<FBoolProperty>())
380     Вызывает FriendlyName.RemoveFromStart(TEXT("b"), ESearchCase::Type::CaseSensitive)
383   Обновляет DisplayName операцией += с DisplayName.IsEmpty() ? FriendlyName : (TEXT(".") + FriendlyName)
387   Объявляет — const FString TypeName = GetPropertyTypeName(ChainProperty.Get()).ToString();
389   Обновляет PropertyTypePath операцией += с PropertyTypePath.IsEmpty() ? TypeName : (TEXT(".") + TypeName)
394 Если (!ChainProperties.IsEmpty())
396   Объявляет — const FString LeafPropertyName = ChainProperties.Last()->GetName();
398   Обновляет PropertyTypePath операцией += с PropertyTypePath.IsEmpty() ? LeafPropertyName : (TEXT(".") + LeafPropertyName)
404 Объявляет — FString AliasName;
405 Если (const UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
407   Записывает в AliasName значение AnimatorSubsystem->FindPropertyAlias(PropertyTypePath)
410 Если (!AliasName.IsEmpty())
412   Объявляет — int32 LastPeriodIndex;
413   Если (DisplayName.FindLastChar(TEXT('.'), LastPeriodIndex))
415     Записывает в DisplayName значение DisplayName.Left(LastPeriodIndex + 1)
418   Обновляет DisplayName операцией += с AliasName
421 Записывает в PropertyDisplayName значение ResolverName + DisplayName
```

<a id="sym-890411"></a>

## FPropertyAnimatorCoreData::GetMemberPropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 424 · function

```
FName FPropertyAnimatorCoreData::GetMemberPropertyName() const
```

AST · строки 424–428

```
426 Объявляет — const FProperty* MemberProperty = GetMemberProperty();
427 Возвращает MemberProperty ? MemberProperty->GetFName() : NAME_None
```

<a id="sym-890412"></a>

## FPropertyAnimatorCoreData::GetMemberPropertyTypeName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 430 · function

```
FName FPropertyAnimatorCoreData::GetMemberPropertyTypeName() const
```

AST · строки 430–433

```
432 Возвращает GetPropertyTypeName(GetMemberProperty())
```

<a id="sym-890413"></a>

## FPropertyAnimatorCoreData::GetLeafPropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 435 · function

```
FName FPropertyAnimatorCoreData::GetLeafPropertyName() const
```

AST · строки 435–439

```
437 Объявляет — const FProperty* LeafProperty = GetLeafProperty();
438 Возвращает LeafProperty ? LeafProperty->GetFName() : NAME_None
```

<a id="sym-890414"></a>

## FPropertyAnimatorCoreData::GetLeafPropertyTypeName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 441 · function

```
FName FPropertyAnimatorCoreData::GetLeafPropertyTypeName() const
```

AST · строки 441–444

```
443 Возвращает GetPropertyTypeName(GetLeafProperty())
```

<a id="sym-890415"></a>

## FPropertyAnimatorCoreData::GetChainProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 446 · function

```
TArray<FProperty * > FPropertyAnimatorCoreData::GetChainProperties() const
```

AST · строки 446–460

```
448 Объявляет — TArray<FProperty*> Properties;
450 Вызывает Algo::Transform( ChainProperties , Properties , [](const TFieldPath<FProperty>& InProperty) { return InProperty.Get(); } )
459 Возвращает Properties
```

<a id="sym-890416"></a>

## FPropertyAnimatorCoreData::GetChainProperties::__anone4cc7a1d0102

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 454 · function

```
FPropertyAnimatorCoreData::GetChainProperties::__anone4cc7a1d0102(const TFieldPath<FProperty>& InProperty)
```

Лямбда AST · строки 454–456

```
453 Захват лямбды — []
455 Возвращает InProperty.Get()
```

<a id="sym-890417"></a>

## FPropertyAnimatorCoreData::GetChainPropertyNames

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 462 · function

```
TArray<FName> FPropertyAnimatorCoreData::GetChainPropertyNames() const
```

AST · строки 462–476

```
464 Объявляет — TArray<FName> Properties;
466 Вызывает Algo::Transform( ChainProperties , Properties , [](const TFieldPath<FProperty>& InProperty) { return InProperty->GetFName(); } )
475 Возвращает Properties
```

<a id="sym-890418"></a>

## FPropertyAnimatorCoreData::GetChainPropertyNames::__anone4cc7a1d0202

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 470 · function

```
FPropertyAnimatorCoreData::GetChainPropertyNames::__anone4cc7a1d0202(const TFieldPath<FProperty>& InProperty)
```

Лямбда AST · строки 470–472

```
469 Захват лямбды — []
471 Возвращает InProperty->GetFName()
```

<a id="sym-890419"></a>

## FPropertyAnimatorCoreData::HasSetter

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 478 · function

```
bool FPropertyAnimatorCoreData::HasSetter() const
```

AST · строки 478–482

```
480 Объявляет — FPropertyAnimatorCoreData* This = const_cast<FPropertyAnimatorCoreData*>(this);
481 Возвращает This->FindSetterFunctions()
```

<a id="sym-890420"></a>

## FPropertyAnimatorCoreData::IsParentOf

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 484 · function

```
bool FPropertyAnimatorCoreData::IsParentOf(const FPropertyAnimatorCoreData & InOtherProperty) const
```

AST · строки 484–500

```
486 Объявляет — FProperty* LeafProperty = GetLeafProperty();
487 Объявляет — const UObject* Owner = GetOwner();
489 Если (Owner && Owner == InOtherProperty.GetOwner() && LeafProperty)
491   Объявляет — const TArray<FProperty*> OtherChainProperties = InOtherProperty.GetChainProperties();
493   Объявляет — const int32 LeafIdx = OtherChainProperties.Find(LeafProperty);
496   Возвращает LeafIdx != INDEX_NONE && LeafIdx == OtherChainProperties.Num() - 2
499 Возвращает false
```

<a id="sym-890421"></a>

## FPropertyAnimatorCoreData::IsChildOf

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 502 · function

```
bool FPropertyAnimatorCoreData::IsChildOf(const FPropertyAnimatorCoreData & InOtherProperty) const
```

Возвращает результат InOtherProperty.IsParentOf с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает InOtherProperty.IsParentOf(*this)
```

<a id="sym-890422"></a>

## FPropertyAnimatorCoreData::IsOwning

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 507 · function

```
bool FPropertyAnimatorCoreData::IsOwning(const FPropertyAnimatorCoreData & InOtherProperty) const
```

AST · строки 507–523

```
509 Объявляет — FProperty* LeafProperty = GetLeafProperty();
510 Объявляет — const UObject* Owner = GetOwner();
512 Если (Owner && Owner == InOtherProperty.GetOwner() && LeafProperty)
514   Объявляет — const TArray<FProperty*> OtherChainProperties = InOtherProperty.GetChainProperties();
516   Объявляет — const int32 LeafIdx = OtherChainProperties.Find(LeafProperty);
519   Возвращает LeafIdx != INDEX_NONE && LeafIdx != OtherChainProperties.Num() - 1
522 Возвращает false
```

<a id="sym-890423"></a>

## FPropertyAnimatorCoreData::IsTransient

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 525 · function

```
bool FPropertyAnimatorCoreData::IsTransient() const
```

AST · строки 525–543

```
527 Объявляет — const UObject* Owner = GetOwner();
528 Если (Owner && Owner->HasAnyFlags(RF_Transient))
530   Возвращает true
533 Перебор — for (const TFieldPath<FProperty>& ChainProperty : ChainProperties)
535   Объявляет — const FProperty* Property = ChainProperty.Get();
536   Если (Property && Property->HasAnyPropertyFlags(CPF_Transient))
538     Возвращает true
542 Возвращает false
```

<a id="sym-890424"></a>

## FPropertyAnimatorCoreData::GetChildOf

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 545 · function

```
TOptional<FPropertyAnimatorCoreData> FPropertyAnimatorCoreData::GetChildOf(const FPropertyAnimatorCoreData & InOtherProperty) const
```

AST · строки 545–573

```
547 Если (!InOtherProperty.IsOwning(*this))
549   Возвращает TOptional<FPropertyAnimatorCoreData>()
552 Объявляет — FProperty* LeafProperty = InOtherProperty.GetLeafProperty();
553 Если (!LeafProperty)
555   Возвращает TOptional<FPropertyAnimatorCoreData>()
559 Объявляет — const int32 Idx = ChainProperties.Find(LeafProperty);
560 Если (Idx == INDEX_NONE || Idx == ChainProperties.Num() - 1)
562   Возвращает TOptional<FPropertyAnimatorCoreData>()
566 Объявляет — TArray<FProperty*> ChildChainProperties;
567 Цикл — for (int32 PropIdx = 0; PropIdx <= Idx+1; PropIdx++)
569   Вызывает ChildChainProperties.Add(ChainProperties[PropIdx].Get())
572 Возвращает FPropertyAnimatorCoreData(GetOwner(), ChildChainProperties, GetPropertyResolverClass())
```

<a id="sym-890425"></a>

## FPropertyAnimatorCoreData::GetParent

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 575 · function

```
TOptional<FPropertyAnimatorCoreData> FPropertyAnimatorCoreData::GetParent() const
```

AST · строки 575–590

```
578 Если (ChainProperties.Num() == 1)
580   Возвращает TOptional<FPropertyAnimatorCoreData>()
583 Объявляет — TArray<FProperty*> ParentChainProperties;
584 Цикл — for (int32 PropIdx = 0; PropIdx < ChainProperties.Num() - 1; PropIdx++)
586   Вызывает ParentChainProperties.Add(ChainProperties[PropIdx].Get())
589 Возвращает FPropertyAnimatorCoreData(GetOwner(), ParentChainProperties, GetPropertyResolverClass())
```

<a id="sym-890426"></a>

## FPropertyAnimatorCoreData::GetRootParent

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 592 · function

```
TOptional<FPropertyAnimatorCoreData> FPropertyAnimatorCoreData::GetRootParent() const
```

AST · строки 592–601

```
594 Если (ChainProperties.IsEmpty())
596   Возвращает TOptional<FPropertyAnimatorCoreData>()
599 Объявляет — const TArray<FProperty*> ParentChainProperties { ChainProperties[0].Get() };
600 Возвращает FPropertyAnimatorCoreData(GetOwner(), ParentChainProperties, GetPropertyResolverClass())
```

<a id="sym-890427"></a>

## FPropertyAnimatorCoreData::GetChildrenProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 603 · function

```
TArray<FPropertyAnimatorCoreData> FPropertyAnimatorCoreData::GetChildrenProperties(int32 InDepthSearch) const
```

AST · строки 603–639

```
605 Объявляет — TArray<FPropertyAnimatorCoreData> ChildrenProperties;
606 Объявляет — FProperty* LeafProperty = GetLeafProperty();
608 Если (!LeafProperty || InDepthSearch-- <= 0)
610   Возвращает ChildrenProperties
613 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(LeafProperty))
615   Если (const UScriptStruct* Struct = StructProperty->Struct)
617     Объявляет — TArray<FProperty*> Properties;
618     Вызывает Algo::Transform(ChainProperties, Properties, [](const TFieldPath<FProperty>& InProperty) { return InProperty.Get(); })
623     Перебор — for (FProperty* ChildProperty : TFieldRange<FProperty>(Struct))
625       Если (ChildProperty)
627         Объявляет — FPropertyAnimatorCoreData ChildPropertyData(GetOwner(), Properties, ChildProperty, GetPropertyResolverClass());
629         Вызывает ChildrenProperties.Add(ChildPropertyData)
630         Вызывает ChildrenProperties.Append(ChildPropertyData.GetChildrenProperties(InDepthSearch))
638 Возвращает ChildrenProperties
```

<a id="sym-890428"></a>

## FPropertyAnimatorCoreData::GetChildrenProperties::__anone4cc7a1d0302

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 619 · function

```
FPropertyAnimatorCoreData::GetChildrenProperties::__anone4cc7a1d0302(const TFieldPath<FProperty>& InProperty)
```

Лямбда AST · строки 619–621

```
618 Захват лямбды — []
620 Возвращает InProperty.Get()
```

<a id="sym-890429"></a>

## FPropertyAnimatorCoreData::GetPropertyHandler

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 641 · function

```
UPropertyAnimatorCoreHandlerBase * FPropertyAnimatorCoreData::GetPropertyHandler() const
```

AST · строки 641–653

```
644 Если (!PropertyHandler)
646   Если (const UPropertyAnimatorCoreSubsystem* ControlSubsystem = UPropertyAnimatorCoreSubsystem::Get())
648     Записывает в const_cast<FPropertyAnimatorCoreData*>(this)->PropertyHandler значение ControlSubsystem->GetHandler(*this)
652 Возвращает PropertyHandler
```

<a id="sym-890430"></a>

## FPropertyAnimatorCoreData::GetPropertyValuePtrInternal

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 655 · function

```
void FPropertyAnimatorCoreData::GetPropertyValuePtrInternal(void * OutValue) const
```

AST · строки 655–670

```
657 Объявляет — const FProperty* MemberProperty = GetMemberProperty();
658 Объявляет — UObject* Owner = GetOwner();
660 Если (!Owner || !MemberProperty)
662   Завершает вызов без значения
666 Вызывает MemberProperty->PerformOperationWithGetter(Owner, nullptr, [this, OutValue](const void* InContainer) { GetLeafPropertyValuePtrInternal(InContainer, OutValue); })
```

<a id="sym-890431"></a>

## FPropertyAnimatorCoreData::GetPropertyValuePtrInternal::__anone4cc7a1d0402

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 667 · function

```
FPropertyAnimatorCoreData::GetPropertyValuePtrInternal::__anone4cc7a1d0402(const void* InContainer)
```

Лямбда AST · строки 667–669

```
666 Захват лямбды — [this, OutValue]
668 Вызывает GetLeafPropertyValuePtrInternal(InContainer, OutValue)
```

<a id="sym-890432"></a>

## FPropertyAnimatorCoreData::SetPropertyValuePtrInternal

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 672 · function

```
void FPropertyAnimatorCoreData::SetPropertyValuePtrInternal(const void * InValue) const
```

AST · строки 672–755

```
674 Объявляет — const FProperty* MemberProperty = GetMemberProperty();
675 Объявляет — UObject* Owner = GetOwner();
677 Если (!Owner || !MemberProperty)
679   Завершает вызов без значения
683 Если (HasSetter() && !MemberProperty->HasSetter())
685   Вызывает MemberProperty->PerformOperationWithGetter(Owner, nullptr, [this, MemberProperty, InValue, Owner](const void* InContainer) { // If we don't have a specified setter function then use the setter found UFunction* SetterFunction = SetterFunctionWeak.Get(); // Lets allocate memory for the setter parameters size uint8* NewSetterParamsPtr = static_cast<uint8*>(FMemory::Malloc(SetterFunction->ParmsSize)); // Copy member property value to setter parameters CopyPropertyValue(MemberProperty, InContainer, NewSetterParamsPtr); // Set leaf property within setter parameters SetLeafPropertyValuePtrInternal(NewSetterParamsPtr, InValue); int32 ArgumentCount = 0; uint16 Offset = MemberProperty->GetSize(); for (const FProperty* SetterProperty = SetterFunction->PropertyLink; SetterProperty; SetterProperty = SetterProperty->PropertyLinkNext) { // is it a parameter of the function if (!SetterProperty->IsInContainer(SetterFunction->ParmsSize)) { continue; } // is it a param property if (!SetterProperty->HasAnyPropertyFlags(CPF_Parm)) { continue; } // is the return value property if (SetterProperty->HasAnyPropertyFlags(CPF_ReturnParm)) { continue; } // This is the value we are trying to set, skip it if (ArgumentCount == 0 && SetterProperty->SameType(MemberProperty)) { continue; } // Allocate new initialized default value void* AllocatedDefaultValue = SetterProperty->AllocateAndInitializeValue(); // Copy default value to setter parameters CopyPropertyValue(SetterProperty, AllocatedDefaultValue, NewSetterParamsPtr + Offset); // Destroy default value SetterProperty->DestroyAndFreeValue(AllocatedDefaultValue); ArgumentCount++; Offset += SetterProperty->GetSize(); } // Call the ufunction with arguments Owner->ProcessEvent(SetterFunction, NewSetterParamsPtr); // Free new ufunction setter value FMemory::Free(NewSetterParamsPtr); })
747 Иначе
750   Вызывает MemberProperty->PerformOperationWithSetter(Owner, nullptr, [this, InValue](void* InContainer) { SetLeafPropertyValuePtrInternal(InContainer, InValue); })
```

<a id="sym-890433"></a>

## FPropertyAnimatorCoreData::SetPropertyValuePtrInternal::__anone4cc7a1d0502

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 686 · function

```
FPropertyAnimatorCoreData::SetPropertyValuePtrInternal::__anone4cc7a1d0502(const void* InContainer)
```

Лямбда AST · строки 686–745

```
685 Захват лямбды — [this, MemberProperty, InValue, Owner]
688 Объявляет — UFunction* SetterFunction = SetterFunctionWeak.Get();
691 Объявляет — uint8* NewSetterParamsPtr = static_cast<uint8*>(FMemory::Malloc(SetterFunction->ParmsSize));
694 Вызывает CopyPropertyValue(MemberProperty, InContainer, NewSetterParamsPtr)
697 Вызывает SetLeafPropertyValuePtrInternal(NewSetterParamsPtr, InValue)
699 Объявляет — int32 ArgumentCount = 0;
700 Объявляет — uint16 Offset = MemberProperty->GetSize();
701 Цикл — for (const FProperty* SetterProperty = SetterFunction->PropertyLink; SetterProperty; SetterProperty = SetterProperty->PropertyLinkNext)
704   Если (!SetterProperty->IsInContainer(SetterFunction->ParmsSize))
706     Переходит к следующей итерации — continue;
710   Если (!SetterProperty->HasAnyPropertyFlags(CPF_Parm))
712     Переходит к следующей итерации — continue;
716   Если (SetterProperty->HasAnyPropertyFlags(CPF_ReturnParm))
718     Переходит к следующей итерации — continue;
722   Если (ArgumentCount == 0 && SetterProperty->SameType(MemberProperty))
724     Переходит к следующей итерации — continue;
728   Объявляет — void* AllocatedDefaultValue = SetterProperty->AllocateAndInitializeValue();
731   Вызывает CopyPropertyValue(SetterProperty, AllocatedDefaultValue, NewSetterParamsPtr + Offset)
734   Вызывает SetterProperty->DestroyAndFreeValue(AllocatedDefaultValue)
736   Операция — ArgumentCount++
737   Обновляет Offset операцией += с SetterProperty->GetSize()
741 Вызывает Owner->ProcessEvent(SetterFunction, NewSetterParamsPtr)
744 Вызывает FMemory::Free(NewSetterParamsPtr)
```

<a id="sym-890434"></a>

## FPropertyAnimatorCoreData::SetPropertyValuePtrInternal::__anone4cc7a1d0602

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 751 · function

```
FPropertyAnimatorCoreData::SetPropertyValuePtrInternal::__anone4cc7a1d0602(void* InContainer)
```

Лямбда AST · строки 751–753

```
750 Захват лямбды — [this, InValue]
752 Вызывает SetLeafPropertyValuePtrInternal(InContainer, InValue)
```

<a id="sym-890435"></a>

## FPropertyAnimatorCoreData::ContainerToValuePtr

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 757 · function

```
void * FPropertyAnimatorCoreData::ContainerToValuePtr(const void * InContainer,int32 InStartPropertyIndex) const
```

AST · строки 757–772

```
759 Если (!InContainer)
761   Возвращает nullptr
764 Объявляет — void* ContainerValue = const_cast<void*>(InContainer);
766 Цикл — for (int32 Idx = InStartPropertyIndex; Idx < ChainProperties.Num(); Idx++)
768   Записывает в ContainerValue значение ChainProperties[Idx]->ContainerPtrToValuePtr<uint8>(ContainerValue)
771 Возвращает ContainerValue
```

<a id="sym-890436"></a>

## FPropertyAnimatorCoreData::SetLeafPropertyValuePtrInternal

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 774 · function

```
void FPropertyAnimatorCoreData::SetLeafPropertyValuePtrInternal(void * InContainer,const void * InValue) const
```

AST · строки 774–786

```
776 Если (!InContainer || !InValue)
778   Завершает вызов без значения
782 Записывает в InContainer значение ContainerToValuePtr(InContainer, 1)
785 Вызывает CopyPropertyValue(GetLeafProperty(), InValue, InContainer)
```

<a id="sym-890437"></a>

## FPropertyAnimatorCoreData::GetLeafPropertyValuePtrInternal

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 788 · function

```
void FPropertyAnimatorCoreData::GetLeafPropertyValuePtrInternal(const void * InContainer,void * OutValue) const
```

AST · строки 788–800

```
790 Если (!InContainer || !OutValue)
792   Завершает вызов без значения
796 Записывает в InContainer значение ContainerToValuePtr(InContainer, 1)
799 Вызывает CopyPropertyValue(GetLeafProperty(), InContainer, OutValue)
```

<a id="sym-890438"></a>

## FPropertyAnimatorCoreData::CopyPropertyValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 802 · function

```
void FPropertyAnimatorCoreData::CopyPropertyValue(const FProperty * InProperty,const void * InSrc,void * OutDest)
```

AST · строки 802–819

```
804 Если (!InProperty || !InSrc || !OutDest)
806   Завершает вызов без значения
809 Если (InProperty->IsA<FBoolProperty>() || InProperty->IsA<FNumericProperty>() || InProperty->IsA<FNameProperty>())
813   Вызывает FMemory::Memcpy(OutDest, InSrc, InProperty->GetSize())
815 Иначе
817   Вызывает InProperty->CopyCompleteValue(OutDest, InSrc)
```

<a id="sym-890439"></a>

## FPropertyAnimatorCoreData::GetPropertyTypeName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 821 · function

```
FName FPropertyAnimatorCoreData::GetPropertyTypeName(const FProperty * InProperty)
```

AST · строки 821–834

```
823 Если (InProperty)
825   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
827     Возвращает StructProperty->Struct->GetFName()
830   Возвращает FName(InProperty->GetCPPType())
833 Возвращает NAME_None
```

<a id="sym-890440"></a>

## FPropertyAnimatorCoreData::GeneratePropertyPath

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 836 · function

```
void FPropertyAnimatorCoreData::GeneratePropertyPath()
```

AST · строки 836–853

```
838 Объявляет — const UObject* Owner = GetOwner();
839 Объявляет — const UObject* StopOuter = GetOwningActor();
840 Объявляет — const FString ResolverName = IsResolvable() ? GetPropertyResolver()->GetResolverName().ToString() + TEXT(".") : TEXT("");
842 Записывает в PathHash значение ResolverName
843 Обновляет PathHash операцией += с IsValid(Owner) ? Owner->GetPathName(StopOuter) : TEXT("")
845 Объявляет — FString DisplayName = ResolverName;
846 Перебор — for (const TFieldPath<FProperty>& ChainProperty : ChainProperties)
848   Обновляет PathHash операцией += с TEXT(".") + ChainProperty->GetName()
851 Вызывает GeneratePropertyLocatorPath()
852 Вызывает GeneratePropertyDisplayName()
```

<a id="sym-890441"></a>

## FPropertyAnimatorCoreData::FindSetterFunctions

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreData.cpp, строка 855 · function

```
bool FPropertyAnimatorCoreData::FindSetterFunctions()
```

AST · строки 855–964

```
857 Объявляет — const UObject* Owner = GetOwner();
859 Если (!Owner)
861   Возвращает false
864 Объявляет — const FProperty* MemberProperty = GetMemberProperty();
866 Если (!MemberProperty)
868   Возвращает false
871 Если (MemberProperty->HasSetter())
873   Возвращает true
876 Если (SetterFunctionWeak.IsValid())
878   Возвращает true
881 Если (bSetterFunctionCached)
883   Возвращает false
886 Объявляет — FString PropertyName = MemberProperty->GetName();
889 Если (CastField<FBoolProperty>(MemberProperty))
891   Вызывает PropertyName.RemoveFromStart(TEXT("b"), ESearchCase::CaseSensitive)
894 Объявляет — static const TArray<FString> SetterPrefixes = { FString("Set"), FString("K2_Set"), FString("BP_Set") };
900 Перебор — for (const FString& Prefix : SetterPrefixes)
902   Объявляет — const FName SetterFunctionName = FName(Prefix + PropertyName);
905   Объявляет — UFunction* SetterFunction = Owner->FindFunction(SetterFunctionName);
908   Если (!SetterFunction)
910     Переходит к следующей итерации — continue;
914   Объявляет — bool bValidFunctionSignature = false;
915   Цикл — for (const FProperty* Property = SetterFunction->PropertyLink; Property; Property = Property->PropertyLinkNext)
918     Если (!Property->IsInContainer(SetterFunction->ParmsSize))
920       Переходит к следующей итерации — continue;
924     Если (!Property->HasAnyPropertyFlags(CPF_Parm))
926       Переходит к следующей итерации — continue;
930     Если (Property->HasAnyPropertyFlags(CPF_ReturnParm))
932       Переходит к следующей итерации — continue;
937     Если (!Property->SameType(MemberProperty))
939       Выходит из ближайшего цикла или switch — break;
942     Записывает в bValidFunctionSignature значение true
943     Выходит из ближайшего цикла или switch — break;
946   Если (bValidFunctionSignature)
948     Записывает в SetterFunctionWeak значение SetterFunction
949     Выходит из ближайшего цикла или switch — break;
953 Если (!SetterFunctionWeak.IsValid())
955   Если (UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
957     Записывает в SetterFunctionWeak значение AnimatorSubsystem->ResolveSetter(MemberProperty->GetFName(), Owner)
961 Записывает в bSetterFunctionCached значение true
963 Возвращает SetterFunctionWeak.IsValid()
```

<a id="sym-890442"></a>

## UPropertyAnimatorCoreResolver::ImportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreResolver.cpp, строка 8 · function

```
bool UPropertyAnimatorCoreResolver::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 8–16

```
10 Если (!InValue->IsObject())
12   Возвращает false
15 Возвращает true
```

<a id="sym-890443"></a>

## UPropertyAnimatorCoreResolver::ExportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Properties/PropertyAnimatorCoreResolver.cpp, строка 18 · function

```
bool UPropertyAnimatorCoreResolver::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 18–23

```
20 Объявляет — const TSharedRef<FPropertyAnimatorCorePresetObjectArchive> TimeSourceArchive = InPreset->GetArchiveImplementation()->CreateObject();
21 Записывает в OutValue значение TimeSourceArchive
22 Возвращает true
```

<a id="sym-890444"></a>

## FMovieSceneAnimatorEvalTemplate::FMovieSceneAnimatorEvalTemplate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorEvalTemplate.h, строка 15 · prototype

```
FMovieSceneAnimatorEvalTemplate::FMovieSceneAnimatorEvalTemplate()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-890445"></a>

## FMovieSceneAnimatorEvalTemplate::FMovieSceneAnimatorEvalTemplate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorEvalTemplate.h, строка 17 · function

```
FMovieSceneAnimatorEvalTemplate::FMovieSceneAnimatorEvalTemplate(const FMovieSceneAnimatorSectionData & InSectionData)
```

AST · строки 17–19

```
18 Инициализирует — : SectionData(InSectionData)
19 Пустое тело функции.
```

<a id="sym-890446"></a>

## FMovieSceneAnimatorEvalTemplate::GetScriptStructImpl

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorEvalTemplate.h, строка 22 · function

```
UScriptStruct & FMovieSceneAnimatorEvalTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 22–25

```
24 Возвращает *StaticStruct()
```

<a id="sym-890447"></a>

## FMovieSceneAnimatorEvalTemplate::Evaluate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorEvalTemplate.h, строка 27 · function

```
void FMovieSceneAnimatorEvalTemplate::Evaluate(const FMovieSceneEvaluationOperand & InOperand,const FMovieSceneContext & InContext,const FPersistentEvaluationData & InPersistentData,FMovieSceneExecutionTokens & InExecutionTokens) const
```

AST · строки 27–31

```
29 Объявляет — FMovieSceneAnimatorExecutionToken ExecutionToken(SectionData);
30 Вызывает InExecutionTokens.Add(MoveTemp(ExecutionToken))
```

<a id="sym-890448"></a>

## FMovieSceneAnimatorPreAnimatedTokenProducer::FMovieSceneAnimatorPreAnimatedTokenProducer

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorExecutionToken.h, строка 13 · function

```
FMovieSceneAnimatorPreAnimatedTokenProducer::FMovieSceneAnimatorPreAnimatedTokenProducer()
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-890449"></a>

## FMovieSceneAnimatorPreAnimatedTokenProducer::CacheExistingState

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorExecutionToken.h, строка 17 · function

```
IMovieScenePreAnimatedTokenPtr FMovieSceneAnimatorPreAnimatedTokenProducer::CacheExistingState(UObject & InObject) const
```

AST · строки 17–36

```
19 Операция — struct FMovieSceneAnimatorPreAnimatedToken : IMovieScenePreAnimatedToken { FMovieSceneAnimatorPreAnimatedToken() {} //~ Begin IMovieScenePreAnimatedToken virtual void RestoreState(UObject& InObject, const UE::MovieScene::FRestoreStateParams& InParams) override { if (UPropertyAnimatorCoreSequencerTimeSource* SequencerTimeSource = Cast<UPropertyAnimatorCoreSequencerTimeSource>(&InObject)) { SequencerTimeSource->OnSequencerTimeEvaluated(TOptional<double>(), TOptional<float>()); } } //~ End IMovieScenePreAnimatedToken }
35 Возвращает FMovieSceneAnimatorPreAnimatedToken()
```

<a id="sym-890450"></a>

## FMovieSceneAnimatorPreAnimatedTokenProducer::CacheExistingState::FMovieSceneAnimatorPreAnimatedToken::FMovieSceneAnimatorPreAnimatedToken

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorExecutionToken.h, строка 21 · function

```
FMovieSceneAnimatorPreAnimatedTokenProducer::CacheExistingState::FMovieSceneAnimatorPreAnimatedToken::FMovieSceneAnimatorPreAnimatedToken()
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-890451"></a>

## FMovieSceneAnimatorPreAnimatedTokenProducer::CacheExistingState::FMovieSceneAnimatorPreAnimatedToken::RestoreState

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorExecutionToken.h, строка 25 · function

```
void FMovieSceneAnimatorPreAnimatedTokenProducer::CacheExistingState::FMovieSceneAnimatorPreAnimatedToken::RestoreState(UObject & InObject,const UE::MovieScene::FRestoreStateParams & InParams)
```

AST · строки 25–31

```
27 Если (UPropertyAnimatorCoreSequencerTimeSource* SequencerTimeSource = Cast<UPropertyAnimatorCoreSequencerTimeSource>(&InObject))
29   Вызывает SequencerTimeSource->OnSequencerTimeEvaluated(TOptional<double>(), TOptional<float>())
```

<a id="sym-890452"></a>

## FMovieSceneAnimatorPreAnimatedTokenProducer::GetAnimTypeID

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorExecutionToken.h, строка 39 · function

```
FMovieSceneAnimTypeID FMovieSceneAnimatorPreAnimatedTokenProducer::GetAnimTypeID()
```

AST · строки 39–42

```
41 Возвращает TMovieSceneAnimTypeID<FMovieSceneAnimatorPreAnimatedTokenProducer>()
```

<a id="sym-890453"></a>

## FMovieSceneAnimatorExecutionToken::FMovieSceneAnimatorExecutionToken

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorExecutionToken.h, строка 48 · function

```
FMovieSceneAnimatorExecutionToken::FMovieSceneAnimatorExecutionToken(const FMovieSceneAnimatorSectionData & InSectionData)
```

AST · строки 48–50

```
49 Инициализирует — : SectionData(InSectionData)
50 Пустое тело функции.
```

<a id="sym-890454"></a>

## FMovieSceneAnimatorExecutionToken::Execute

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorExecutionToken.h, строка 53 · function

```
void FMovieSceneAnimatorExecutionToken::Execute(const FMovieSceneContext & InContext,const FMovieSceneEvaluationOperand & InOperand,FPersistentEvaluationData & InPersistentData,IMovieScenePlayer & InPlayer)
```

AST · строки 53–147

```
55 Если (InOperand.ObjectBindingID.IsValid() && SectionData.Section)
57   Объявляет — double EvaluatedTime = 0;
59   Если (InContext.IsPreRoll())
61     Выбор ветви — switch (SectionData.EvalTimeMode)
63       Ветка EMovieSceneAnimatorEvalTimeMode::Sequence
65         Записывает в EvaluatedTime значение (SectionData.Section->GetInclusiveStartFrame().Value * 1.0) / InContext.GetFrameRate().AsDecimal()
67         Выходит из ближайшего цикла или switch — break;
69       Ветка EMovieSceneAnimatorEvalTimeMode::Section
71         Записывает в EvaluatedTime значение 0
73         Выходит из ближайшего цикла или switch — break;
75       Ветка EMovieSceneAnimatorEvalTimeMode::Custom
77         Записывает в EvaluatedTime значение SectionData.CustomStartTime
79         Выходит из ближайшего цикла или switch — break;
82   Иначе
82     Если (InContext.IsPostRoll())
84       Выбор ветви — switch (SectionData.EvalTimeMode)
86         Ветка EMovieSceneAnimatorEvalTimeMode::Sequence
88           Записывает в EvaluatedTime значение (SectionData.Section->GetExclusiveEndFrame().Value * 1.0) / InContext.GetFrameRate().AsDecimal()
90           Выходит из ближайшего цикла или switch — break;
92         Ветка EMovieSceneAnimatorEvalTimeMode::Section
94           Объявляет — const double SectionStartTime = (SectionData.Section->GetInclusiveStartFrame().Value * 1.0) / InContext.GetFrameRate().AsDecimal();
95           Объявляет — const double SectionEndTime = (SectionData.Section->GetExclusiveEndFrame().Value * 1.0) / InContext.GetFrameRate().AsDecimal();
97           Записывает в EvaluatedTime значение SectionEndTime - SectionStartTime
99           Выходит из ближайшего цикла или switch — break;
101         Ветка EMovieSceneAnimatorEvalTimeMode::Custom
103           Записывает в EvaluatedTime значение SectionData.CustomEndTime
105           Выходит из ближайшего цикла или switch — break;
108     Иначе
110       Записывает в EvaluatedTime значение InContext.GetTime().AsDecimal()
112       Если (SectionData.EvalTimeMode == EMovieSceneAnimatorEvalTimeMode::Section)
114         Обновляет EvaluatedTime операцией -= с SectionData.Section->GetInclusiveStartFrame().Value
117       Обновляет EvaluatedTime операцией /= с InContext.GetFrameRate().AsDecimal()
119       Если (SectionData.EvalTimeMode == EMovieSceneAnimatorEvalTimeMode::Custom)
121         Объявляет — const double SectionStartTime = (SectionData.Section->GetInclusiveStartFrame().Value * 1.0) / InContext.GetFrameRate().AsDecimal();
122         Объявляет — const double SectionEndTime = (SectionData.Section->GetExclusiveEndFrame().Value * 1.0) / InContext.GetFrameRate().AsDecimal();
124         Записывает в EvaluatedTime значение FMath::GetMappedRangeValueClamped(FVector2D(SectionStartTime, SectionEndTime), FVector2D(SectionData.CustomStartTime, SectionData.CustomEndTime), EvaluatedTime)
128   Объявляет — const float Magnitude = SectionData.Section->EvaluateEasing(InContext.GetTime());
130   Перебор — for (const TWeakObjectPtr<UObject>& BoundObjectWeak : InPlayer.FindBoundObjects(InOperand))
132     Объявляет — UObject* BoundObject = BoundObjectWeak.Get();
134     Если (!BoundObject)
136       Переходит к следующей итерации — continue;
139     Если (UPropertyAnimatorCoreSequencerTimeSource* SequencerTimeSource = Cast<UPropertyAnimatorCoreSequencerTimeSource>(BoundObject))
141       Вызывает InPlayer.SavePreAnimatedState(*SequencerTimeSource, FMovieSceneAnimatorPreAnimatedTokenProducer::GetAnimTypeID(), FMovieSceneAnimatorPreAnimatedTokenProducer())
143       Вызывает SequencerTimeSource->OnSequencerTimeEvaluated(EvaluatedTime, Magnitude)
```

<a id="sym-890455"></a>

## UMovieSceneAnimatorSection::UMovieSceneAnimatorSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorSection.cpp, строка 5 · function

```
UMovieSceneAnimatorSection::UMovieSceneAnimatorSection()
```

AST · строки 5–10

```
6 Инициализирует — : UMovieSceneSection()
8 Записывает в bSupportsInfiniteRange значение false
9 Записывает в EvalOptions.CompletionMode значение EMovieSceneCompletionMode::RestoreState
```

<a id="sym-890456"></a>

## UMovieSceneAnimatorSection::SetEvalTimeMode

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorSection.cpp, строка 12 · function

```
void UMovieSceneAnimatorSection::SetEvalTimeMode(EMovieSceneAnimatorEvalTimeMode InMode)
```

Выполняет присваивание EvalTimeMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в EvalTimeMode значение InMode
```

<a id="sym-890457"></a>

## UMovieSceneAnimatorSection::SetCustomStartTime

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorSection.cpp, строка 17 · function

```
void UMovieSceneAnimatorSection::SetCustomStartTime(double InTime)
```

Выполняет присваивание CustomStartTime из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в CustomStartTime значение InTime
```

<a id="sym-890458"></a>

## UMovieSceneAnimatorSection::SetCustomEndTime

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorSection.cpp, строка 22 · function

```
void UMovieSceneAnimatorSection::SetCustomEndTime(double InTime)
```

Выполняет присваивание CustomEndTime из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в CustomEndTime значение InTime
```

<a id="sym-890459"></a>

## UMovieSceneAnimatorTrack::UMovieSceneAnimatorTrack

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorTrack.cpp, строка 13 · function

```
UMovieSceneAnimatorTrack::UMovieSceneAnimatorTrack()
```

AST · строки 13–18

```
14 Инициализирует — : UMovieSceneNameableTrack()
17 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
```

<a id="sym-890460"></a>

## UMovieSceneAnimatorTrack::SupportsType

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorTrack.cpp, строка 20 · function

```
bool UMovieSceneAnimatorTrack::SupportsType(TSubclassOf<UMovieSceneSection> InSectionClass) const
```

AST · строки 20–23

```
22 Возвращает InSectionClass == UMovieSceneAnimatorSection::StaticClass()
```

<a id="sym-890461"></a>

## UMovieSceneAnimatorTrack::CreateNewSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorTrack.cpp, строка 25 · function

```
UMovieSceneSection * UMovieSceneAnimatorTrack::CreateNewSection()
```

AST · строки 25–46

```
27 Объявляет — UMovieSceneAnimatorSection* NewSection = NewObject<UMovieSceneAnimatorSection>(this, NAME_None, RF_Transactional);
29 Если (const UMovieScene* MovieScene = GetTypedOuter<UMovieScene>())
32   Вызывает NewSection->SetStartFrame(MovieScene->GetPlaybackRange().GetLowerBound())
33   Вызывает NewSection->SetEndFrame(MovieScene->GetPlaybackRange().GetUpperBound())
36   Вызывает NewSection->SetBlendType(EMovieSceneBlendType::Absolute)
37   Вызывает UpdateEasing()
40   Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
41   Вызывает NewSection->SetPreRollFrames((1.0 * TickResolution).RoundToFrame().Value)
42   Вызывает NewSection->SetPostRollFrames((1.0 * TickResolution).RoundToFrame().Value)
45 Возвращает NewSection
```

<a id="sym-890462"></a>

## UMovieSceneAnimatorTrack::AddSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorTrack.cpp, строка 48 · function

```
void UMovieSceneAnimatorTrack::AddSection(UMovieSceneSection & InSection)
```

Передаёт управление Sections.Add с аргументами &InSection. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает Sections.Add(&InSection)
```

<a id="sym-890463"></a>

## UMovieSceneAnimatorTrack::GetAllSections

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorTrack.cpp, строка 53 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneAnimatorTrack::GetAllSections() const
```

Границы Ctags · строки 53–56

```
55 Возвращает Sections
```

<a id="sym-890464"></a>

## UMovieSceneAnimatorTrack::HasSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorTrack.cpp, строка 58 · function

```
bool UMovieSceneAnimatorTrack::HasSection(const UMovieSceneSection & InSection) const
```

Возвращает результат Sections.Contains с аргументами &InSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает Sections.Contains(&InSection)
```

<a id="sym-890465"></a>

## UMovieSceneAnimatorTrack::IsEmpty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorTrack.cpp, строка 63 · function

```
bool UMovieSceneAnimatorTrack::IsEmpty() const
```

Возвращает результат Sections.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает Sections.IsEmpty()
```

<a id="sym-890466"></a>

## UMovieSceneAnimatorTrack::RemoveAllAnimationData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorTrack.cpp, строка 68 · function

```
void UMovieSceneAnimatorTrack::RemoveAllAnimationData()
```

Передаёт управление Sections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает Sections.Empty()
```

<a id="sym-890467"></a>

## UMovieSceneAnimatorTrack::RemoveSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorTrack.cpp, строка 73 · function

```
void UMovieSceneAnimatorTrack::RemoveSection(UMovieSceneSection & InSection)
```

Передаёт управление Sections.Remove с аргументами &InSection. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает Sections.Remove(&InSection)
```

<a id="sym-890468"></a>

## UMovieSceneAnimatorTrack::RemoveSectionAt

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorTrack.cpp, строка 78 · function

```
void UMovieSceneAnimatorTrack::RemoveSectionAt(int32 InSectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами InSectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает Sections.RemoveAt(InSectionIndex)
```

<a id="sym-890469"></a>

## UMovieSceneAnimatorTrack::GetDefaultDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorTrack.cpp, строка 84 · function

```
FText UMovieSceneAnimatorTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MovieSceneAnimatorTrackDefaultName", "Animator Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает LOCTEXT("MovieSceneAnimatorTrackDefaultName", "Animator Track")
```

<a id="sym-890470"></a>

## UMovieSceneAnimatorTrack::CreateTemplateForSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Sequencer/MovieSceneAnimatorTrack.cpp, строка 90 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneAnimatorTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 90–106

```
92 Объявляет — const UMovieSceneAnimatorSection* AnimatorSection = Cast<UMovieSceneAnimatorSection>(&InSection);
94 Если (!AnimatorSection)
96   Возвращает FMovieSceneEvalTemplatePtr()
99 Объявляет — FMovieSceneAnimatorSectionData SectionData;
100 Записывает в SectionData.EvalTimeMode значение AnimatorSection->GetEvalTimeMode()
101 Записывает в SectionData.CustomStartTime значение AnimatorSection->GetCustomStartTime()
102 Записывает в SectionData.CustomEndTime значение AnimatorSection->GetCustomEndTime()
103 Записывает в SectionData.Section значение AnimatorSection
105 Возвращает FMovieSceneAnimatorEvalTemplate(SectionData)
```

<a id="sym-890471"></a>

## UPropertyAnimatorCoreSettings::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Settings/PropertyAnimatorCoreSettings.cpp, строка 7 · function

```
UPropertyAnimatorCoreSettings * UPropertyAnimatorCoreSettings::Get()
```

AST · строки 7–10

```
9 Возвращает GetMutableDefault<UPropertyAnimatorCoreSettings>()
```

<a id="sym-890472"></a>

## UPropertyAnimatorCoreSettings::UPropertyAnimatorCoreSettings

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Settings/PropertyAnimatorCoreSettings.cpp, строка 12 · function

```
UPropertyAnimatorCoreSettings::UPropertyAnimatorCoreSettings()
```

AST · строки 12–23

```
14 Записывает в CategoryName значение TEXT("Motion Design")
15 Записывает в SectionName значение TEXT("Property Animator Core")
17 Если (const UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
20   Объявляет — const TArray<FName> TimeSourceNames = AnimatorSubsystem->GetTimeSourceNames();
21   Записывает в DefaultTimeSourceName значение !TimeSourceNames.IsEmpty() ? TimeSourceNames[0] : NAME_None
```

<a id="sym-890473"></a>

## UPropertyAnimatorCoreSettings::GetDefaultTimeSourceName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Settings/PropertyAnimatorCoreSettings.cpp, строка 25 · function

```
FName UPropertyAnimatorCoreSettings::GetDefaultTimeSourceName() const
```

AST · строки 25–35

```
27 Объявляет — const TArray<FName> TimeSources = GetTimeSourceNames();
29 Если (TimeSources.Contains(DefaultTimeSourceName))
31   Возвращает DefaultTimeSourceName
34 Возвращает !TimeSources.IsEmpty() ? TimeSources[0] : NAME_None
```

<a id="sym-890474"></a>

## UPropertyAnimatorCoreSettings::GetTimeSourceNames

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Settings/PropertyAnimatorCoreSettings.cpp, строка 37 · function

```
TArray<FName> UPropertyAnimatorCoreSettings::GetTimeSourceNames() const
```

AST · строки 37–47

```
39 Объявляет — TArray<FName> TimeSourceNames;
41 Если (const UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
43   Записывает в TimeSourceNames значение AnimatorSubsystem->GetTimeSourceNames()
46 Возвращает TimeSourceNames
```

<a id="sym-890475"></a>

## UPropertyAnimatorCoreSettings::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Settings/PropertyAnimatorCoreSettings.h, строка 15 · prototype

```
UPropertyAnimatorCoreSettings * UPropertyAnimatorCoreSettings::Get()
```

[Разбор связанной реализации](symbols-0891.md#sym-890471)

<a id="sym-890476"></a>

## UPropertyAnimatorCoreSettings::UPropertyAnimatorCoreSettings

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Settings/PropertyAnimatorCoreSettings.h, строка 17 · prototype

```
UPropertyAnimatorCoreSettings::UPropertyAnimatorCoreSettings()
```

[Разбор связанной реализации](symbols-0891.md#sym-890472)

<a id="sym-890477"></a>

## UPropertyAnimatorCoreSettings::GetDefaultTimeSourceName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Settings/PropertyAnimatorCoreSettings.h, строка 19 · prototype

```
FName UPropertyAnimatorCoreSettings::GetDefaultTimeSourceName() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890473)

<a id="sym-890478"></a>

## UPropertyAnimatorCoreSettings::GetTimeSourceNames

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Settings/PropertyAnimatorCoreSettings.h, строка 23 · prototype

```
TArray<FName> UPropertyAnimatorCoreSettings::GetTimeSourceNames() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890474)

<a id="sym-890479"></a>

## UPropertyAnimatorCoreSubsystem::Initialize

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 29 · function

```
void UPropertyAnimatorCoreSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 29–63

```
31 Вызывает Super::Initialize(Collection)
34 Вызывает RegisterTimeSourceClass(UPropertyAnimatorCoreWorldTimeSource::StaticClass())
36 Вызывает RegisterAnimatorClasses()
39 Вызывает RegisterSetterResolver(TEXT("bVisible"), [](const UObject* InOwner)->UFunction* { return InOwner->FindFunction(TEXT("SetVisibility")); })
44 Вызывает RegisterSetterResolver(TEXT("bHidden"), [](const UObject* InOwner)->UFunction* { return InOwner->FindFunction(TEXT("SetActorHiddenInGame")); })
51 Объявляет — const FString PropertyType = TEXT("Rotator.double.");
52 Вызывает RegisterPropertyAlias(PropertyType + GET_MEMBER_NAME_STRING_CHECKED(FRotator, Roll), TEXT("X"))
53 Вызывает RegisterPropertyAlias(PropertyType + GET_MEMBER_NAME_STRING_CHECKED(FRotator, Pitch), TEXT("Y"))
54 Вызывает RegisterPropertyAlias(PropertyType + GET_MEMBER_NAME_STRING_CHECKED(FRotator, Yaw), TEXT("Z"))
56 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
58 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
59 Вызывает AssetRegistry.OnFilesLoaded().AddUObject(this, &UPropertyAnimatorCoreSubsystem::OnAssetRegistryFilesLoaded)
60 Вызывает AssetRegistry.OnAssetAdded().AddUObject(this, &UPropertyAnimatorCoreSubsystem::OnAssetRegistryAssetAdded)
61 Вызывает AssetRegistry.OnAssetRemoved().AddUObject(this, &UPropertyAnimatorCoreSubsystem::OnAssetRegistryAssetRemoved)
62 Вызывает AssetRegistry.OnAssetUpdated().AddUObject(this, &UPropertyAnimatorCoreSubsystem::OnAssetRegistryAssetUpdated)
```

<a id="sym-890480"></a>

## UPropertyAnimatorCoreSubsystem::Initialize::__anon9a56bd870102

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 40 · function

```
UFunction * UPropertyAnimatorCoreSubsystem::Initialize::__anon9a56bd870102(const UObject* InOwner)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — []
41 Возвращает InOwner->FindFunction(TEXT("SetVisibility"))
```

<a id="sym-890481"></a>

## UPropertyAnimatorCoreSubsystem::Initialize::__anon9a56bd870202

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 45 · function

```
UFunction * UPropertyAnimatorCoreSubsystem::Initialize::__anon9a56bd870202(const UObject* InOwner)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — []
46 Возвращает InOwner->FindFunction(TEXT("SetActorHiddenInGame"))
```

<a id="sym-890482"></a>

## UPropertyAnimatorCoreSubsystem::Deinitialize

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 65 · function

```
void UPropertyAnimatorCoreSubsystem::Deinitialize()
```

AST · строки 65–84

```
67 Вызывает AnimatorsWeak.Empty()
68 Вызывает HandlersWeak.Empty()
69 Вызывает TimeSourcesWeak.Empty()
70 Вызывает ResolversWeak.Empty()
71 Вызывает PresetsWeak.Empty()
72 Вызывает SetterResolvers.Empty()
74 Если (const FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>("AssetRegistry"))
76   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule->Get();
77   Вызывает AssetRegistry.OnFilesLoaded().RemoveAll(this)
78   Вызывает AssetRegistry.OnAssetAdded().RemoveAll(this)
79   Вызывает AssetRegistry.OnAssetRemoved().RemoveAll(this)
80   Вызывает AssetRegistry.OnAssetUpdated().RemoveAll(this)
83 Вызывает Super::Deinitialize()
```

<a id="sym-890483"></a>

## UPropertyAnimatorCoreSubsystem::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 86 · function

```
UPropertyAnimatorCoreSubsystem * UPropertyAnimatorCoreSubsystem::Get()
```

AST · строки 86–94

```
88 Если (GEngine)
90   Возвращает GEngine->GetEngineSubsystem<UPropertyAnimatorCoreSubsystem>()
93 Возвращает nullptr
```

<a id="sym-890484"></a>

## UPropertyAnimatorCoreSubsystem::RegisterAnimatorClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 96 · function

```
bool UPropertyAnimatorCoreSubsystem::RegisterAnimatorClass(const UClass * InAnimatorClass)
```

AST с фрагментами · строки 96–132

```
98 Если (!IsValid(InAnimatorClass))
100   Возвращает false
103 Если (!InAnimatorClass->IsChildOf(UPropertyAnimatorCoreBase::StaticClass()) || InAnimatorClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists) #if WITH_EDITOR || InAnimatorClass->HasMetaData(TEXT("Hidden")) || InAnimatorClass->HasMetaData(TEXT("Deprecated")) #endif )
111   Возвращает false
114 Если (IsAnimatorClassRegistered(InAnimatorClass))
116   Возвращает false
119 Если (UPropertyAnimatorCoreBase* CDO = InAnimatorClass->GetDefaultObject<UPropertyAnimatorCoreBase>())
121   Объявляет — const TSharedPtr<const FPropertyAnimatorCoreMetadata> Metadata = CDO->GetAnimatorMetadata();
123   Если (Metadata.IsValid() && !Metadata->Name.IsNone())
125     Вызывает AnimatorsWeak.Add(CDO)
127     Возвращает true
131 Возвращает false
```

<a id="sym-890485"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterAnimatorClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 134 · function

```
bool UPropertyAnimatorCoreSubsystem::UnregisterAnimatorClass(const UClass * InAnimatorClass)
```

AST · строки 134–151

```
136 Если (!IsValid(InAnimatorClass))
138   Возвращает false
141 Цикл — for (TSet<TWeakObjectPtr<UPropertyAnimatorCoreBase>>::TIterator It(AnimatorsWeak); It; ++It)
143   Если ((*It)->GetClass() == InAnimatorClass)
145     Вызывает It.RemoveCurrent()
146     Возвращает true
150 Возвращает false
```

<a id="sym-890486"></a>

## UPropertyAnimatorCoreSubsystem::IsAnimatorClassRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 153 · function

```
bool UPropertyAnimatorCoreSubsystem::IsAnimatorClassRegistered(const UClass * InAnimatorClass) const
```

AST · строки 153–169

```
155 Если (!IsValid(InAnimatorClass))
157   Возвращает false
160 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreBase>& Animator : AnimatorsWeak)
162   Если (Animator->GetClass() == InAnimatorClass)
164     Возвращает true
168 Возвращает false
```

<a id="sym-890487"></a>

## UPropertyAnimatorCoreSubsystem::GetAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 171 · function

```
UPropertyAnimatorCoreBase * UPropertyAnimatorCoreSubsystem::GetAnimatorRegistered(const UClass * InAnimatorClass) const
```

AST · строки 171–190

```
173 Если (!IsValid(InAnimatorClass))
175   Возвращает nullptr
178 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreBase>& AnimatorWeak : AnimatorsWeak)
180   Если (UPropertyAnimatorCoreBase* Animator = AnimatorWeak.Get())
182     Если (Animator->GetClass() == InAnimatorClass)
184       Возвращает Animator
189 Возвращает nullptr
```

<a id="sym-890488"></a>

## UPropertyAnimatorCoreSubsystem::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 192 · function

```
bool UPropertyAnimatorCoreSubsystem::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData,bool bInCheckNestedProperties) const
```

AST · строки 192–223

```
194 Если (!InPropertyData.IsResolved())
196   Возвращает false
199 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreBase>& AnimatorWeak : AnimatorsWeak)
201   Объявляет — const UPropertyAnimatorCoreBase* Animator = AnimatorWeak.Get();
203   Если (!Animator)
205     Переходит к следующей итерации — continue;
208   Если (bInCheckNestedProperties)
210     Объявляет — TSet<FPropertyAnimatorCoreData> OutProperties;
211     Если (Animator->GetPropertiesSupported(InPropertyData, OutProperties))
213       Возвращает true
216   Иначе
216     Если (Animator->HasPropertySupport(InPropertyData))
218       Возвращает true
222 Возвращает false
```

<a id="sym-890489"></a>

## UPropertyAnimatorCoreSubsystem::GetPropertyLinkedAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 225 · function

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::GetPropertyLinkedAnimators(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 225–238

```
227 Объявляет — TSet<UPropertyAnimatorCoreBase*> ExistingAnimators = GetExistingAnimators(InPropertyData);
229 Цикл — for (TSet<UPropertyAnimatorCoreBase*>::TIterator It(ExistingAnimators); It; ++It)
231   Если (!(*It)->IsPropertyLinked(InPropertyData))
233     Вызывает It.RemoveCurrent()
237 Возвращает ExistingAnimators
```

<a id="sym-890490"></a>

## UPropertyAnimatorCoreSubsystem::GetExistingAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 240 · function

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::GetExistingAnimators(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 240–261

```
242 Объявляет — TSet<UPropertyAnimatorCoreBase*> ExistingAnimators;
244 Если (!InPropertyData.IsResolved())
246   Возвращает ExistingAnimators
249 Объявляет — const AActor* Actor = InPropertyData.GetOwningActor();
251 Перебор — for (UPropertyAnimatorCoreBase* Animator : GetExistingAnimators(Actor))
253   Объявляет — TSet<FPropertyAnimatorCoreData> OutProperties;
254   Если (Animator->GetPropertiesSupported(InPropertyData, OutProperties, /** SearchDepth */3))
256     Вызывает ExistingAnimators.Add(Animator)
260 Возвращает ExistingAnimators
```

<a id="sym-890491"></a>

## UPropertyAnimatorCoreSubsystem::GetExistingAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 263 · function

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::GetExistingAnimators(const AActor * InActor) const
```

AST · строки 263–282

```
265 Объявляет — TSet<UPropertyAnimatorCoreBase*> ExistingAnimators;
267 Если (!IsValid(InActor))
269   Возвращает ExistingAnimators
272 Если (const UPropertyAnimatorCoreComponent* PropertyComponent = InActor->FindComponentByClass<UPropertyAnimatorCoreComponent>())
274   Вызывает PropertyComponent->ForEachAnimator([&ExistingAnimators](UPropertyAnimatorCoreBase* InAnimator)->bool { ExistingAnimators.Add(InAnimator); return true; })
281 Возвращает ExistingAnimators
```

<a id="sym-890492"></a>

## UPropertyAnimatorCoreSubsystem::GetExistingAnimators::__anon9a56bd870302

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 275 · function

```
bool UPropertyAnimatorCoreSubsystem::GetExistingAnimators::__anon9a56bd870302(UPropertyAnimatorCoreBase* InAnimator)
```

Лямбда AST · строки 275–278

```
274 Захват лямбды — [&ExistingAnimators]
276 Вызывает ExistingAnimators.Add(InAnimator)
277 Возвращает true
```

<a id="sym-890493"></a>

## UPropertyAnimatorCoreSubsystem::GetAvailableAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 284 · function

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::GetAvailableAnimators(const FPropertyAnimatorCoreData * InPropertyData) const
```

AST · строки 284–312

```
286 Объявляет — TSet<UPropertyAnimatorCoreBase*> AvailableAnimators;
288 Если (InPropertyData && !InPropertyData->IsResolved())
290   Возвращает AvailableAnimators
293 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreBase>& Animator : AnimatorsWeak)
295   Объявляет — bool bIsPropertySupported = true;
296   Если (InPropertyData)
298     Объявляет — TSet<FPropertyAnimatorCoreData> OutProperties;
299     Если (!Animator->GetPropertiesSupported(*InPropertyData, OutProperties, /** SearchDepth */3))
301       Записывает в bIsPropertySupported значение false
305   Если (bIsPropertySupported)
307     Вызывает AvailableAnimators.Add(Animator.Get())
311 Возвращает AvailableAnimators
```

<a id="sym-890494"></a>

## UPropertyAnimatorCoreSubsystem::GetAvailableAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 314 · function

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::GetAvailableAnimators() const
```

AST · строки 314–324

```
316 Объявляет — TSet<UPropertyAnimatorCoreBase*> AvailableAnimators;
318 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreBase>& Animator : AnimatorsWeak)
320   Вызывает AvailableAnimators.Add(Animator.Get())
323 Возвращает AvailableAnimators
```

<a id="sym-890495"></a>

## UPropertyAnimatorCoreSubsystem::CreateAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 326 · function

```
UPropertyAnimatorCoreBase * UPropertyAnimatorCoreSubsystem::CreateAnimator(AActor * InActor,const UClass * InAnimatorClass,UPropertyAnimatorCorePresetBase * InPreset,bool bInTransact) const
```

AST · строки 326–341

```
328 Если (!IsValid(InActor) || !IsValid(InAnimatorClass))
330   Возвращает nullptr
333 Объявляет — const TSet<UPropertyAnimatorCoreBase*> NewAnimators = CreateAnimators({InActor}, InAnimatorClass, InPreset, bInTransact);
335 Если (NewAnimators.IsEmpty())
337   Возвращает nullptr
340 Возвращает NewAnimators.Array()[0]
```

<a id="sym-890496"></a>

## UPropertyAnimatorCoreSubsystem::CreateAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 343 · function

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::CreateAnimators(const TSet<AActor * > & InActors,const UClass * InAnimatorClass,UPropertyAnimatorCorePresetBase * InPreset,bool bInTransact) const
```

Возвращает результат CreateAnimators с аргументами InActors, InAnimatorClass, TSet<UPropertyAnimatorCorePresetBase*>{InPreset}, bInTransact. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает CreateAnimators(InActors, InAnimatorClass, TSet<UPropertyAnimatorCorePresetBase*>{InPreset}, bInTransact)
```

<a id="sym-890497"></a>

## UPropertyAnimatorCoreSubsystem::CreateAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 348 · function

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::CreateAnimators(const TSet<AActor * > & InActors,const UClass * InAnimatorClass,const TSet<UPropertyAnimatorCorePresetBase * > & InPresets,bool bInTransact) const
```

AST · строки 348–425

```
350 Объявляет — TSet<UPropertyAnimatorCoreBase*> NewAnimators;
352 Если (InActors.IsEmpty() || !IsValid(InAnimatorClass))
354   Возвращает NewAnimators
357 Объявляет — const UPropertyAnimatorCoreBase* AnimatorCDO = GetAnimatorRegistered(InAnimatorClass);
359 Если (!AnimatorCDO)
361   Возвращает NewAnimators
364 Вызывает NewAnimators.Reserve(InActors.Num())
366 Ветка препроцессора — #if WITH_EDITOR
367   Объявляет — const TSharedPtr<const FPropertyAnimatorCoreMetadata> AnimatorMetadata = AnimatorCDO->GetAnimatorMetadata();
368   Объявляет — const FText TransactionText = LOCTEXT("CreateAnimators", "Adding {0} animator to {1} actor(s)");
369   Объявляет — const FText AnimatorName = AnimatorMetadata->DisplayName;
370   Объявляет — const FText ActorCount = FText::FromString(FString::FromInt(InActors.Num()));
372   Объявляет — FScopedTransaction Transaction(FText::Format(TransactionText, AnimatorName, ActorCount), bInTransact && !GIsTransacting);
374   Если (FEngineAnalytics::IsAvailable())
376     Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
377     Вызывает Attributes.Reserve(2)
378     Вызывает Attributes.Emplace(TEXT("Action"), TEXT("Created"))
379     Вызывает Attributes.Emplace(TEXT("Class"), GetNameSafe(InAnimatorClass))
380     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.PropertyAnimator.Animator"), Attributes)
384 Перебор — for (AActor* Actor : InActors)
386   Если (!IsValid(Actor))
388     Переходит к следующей итерации — continue;
391   Объявляет — UPropertyAnimatorCoreComponent* Component = UPropertyAnimatorCoreComponent::FindOrAdd(Actor);
392   Если (!Component)
394     Переходит к следующей итерации — continue;
397   Ветка препроцессора — #if WITH_EDITOR
398     Вызывает Component->Modify()
401   Объявляет — UPropertyAnimatorCoreBase* NewActorAnimator = Component->AddAnimator(InAnimatorClass);
403   Если (!NewActorAnimator)
405     Переходит к следующей итерации — continue;
408   Ветка препроцессора — #if WITH_EDITOR
409     Вызывает NewActorAnimator->Modify()
413   Перебор — for (UPropertyAnimatorCorePresetBase* Preset : InPresets)
415     Если (Preset && Preset->IsPresetSupported(Actor, NewActorAnimator))
417       Вызывает Preset->ApplyPreset(NewActorAnimator)
421   Вызывает NewAnimators.Add(NewActorAnimator)
424 Возвращает NewAnimators
```

<a id="sym-890498"></a>

## UPropertyAnimatorCoreSubsystem::CloneAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 427 · function

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::CloneAnimators(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,AActor * InTargetActor,bool bInTransact) const
```

AST · строки 427–469

```
429 Объявляет — TSet<UPropertyAnimatorCoreBase*> CopyAnimators;
431 Если (!IsValid(InTargetActor))
433   Возвращает CopyAnimators
436 Ветка препроцессора — #if WITH_EDITOR
437   Объявляет — const FText TransactionText = LOCTEXT("CloneAnimators", "Cloning {0} animator(s) on actor %s");
438   Объявляет — const FText AnimatorCount = FText::FromString(FString::FromInt(InAnimators.Num()));
439   Объявляет — const FText ActorName = FText::FromString(InTargetActor->GetActorNameOrLabel());
441   Объявляет — FScopedTransaction Transaction(FText::Format(TransactionText, AnimatorCount, ActorName), bInTransact && !GIsTransacting);
444 Объявляет — UPropertyAnimatorCoreComponent* Component = UPropertyAnimatorCoreComponent::FindOrAdd(InTargetActor);
445 Если (!Component)
447   Возвращает CopyAnimators
450 Ветка препроцессора — #if WITH_EDITOR
451   Вызывает Component->Modify()
454 Вызывает CopyAnimators.Reserve(InAnimators.Num())
456 Перебор — for (UPropertyAnimatorCoreBase* Animator : InAnimators)
458   Если (UPropertyAnimatorCoreBase* CopyAnimator = Component->CloneAnimator(Animator))
460     Ветка препроцессора — #if WITH_EDITOR
461       Вызывает CopyAnimator->Modify()
464     Вызывает CopyAnimators.Add(CopyAnimator)
468 Возвращает CopyAnimators
```

<a id="sym-890499"></a>

## UPropertyAnimatorCoreSubsystem::RemoveAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 471 · function

```
bool UPropertyAnimatorCoreSubsystem::RemoveAnimator(UPropertyAnimatorCoreBase * InAnimator,bool bInTransact) const
```

Возвращает результат RemoveAnimators с аргументами {InAnimator}, bInTransact. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–474

```
473 Возвращает RemoveAnimators({InAnimator}, bInTransact)
```

<a id="sym-890500"></a>

## UPropertyAnimatorCoreSubsystem::RemoveAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 476 · function

```
bool UPropertyAnimatorCoreSubsystem::RemoveAnimators(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,bool bInTransact) const
```

AST · строки 476–518

```
478 Если (InAnimators.IsEmpty())
480   Возвращает false
483 Объявляет — bool bResult = true;
485 Перебор — for (UPropertyAnimatorCoreBase* Animator : InAnimators)
487   Если (!IsValid(Animator))
489     Переходит к следующей итерации — continue;
492   Объявляет — AActor* OwningActor = Animator->GetTypedOuter<AActor>();
493   Если (!OwningActor)
495     Переходит к следующей итерации — continue;
498   Объявляет — UPropertyAnimatorCoreComponent* Component = UPropertyAnimatorCoreComponent::FindOrAdd(OwningActor);
499   Если (!Component)
501     Переходит к следующей итерации — continue;
504   Ветка препроцессора — #if WITH_EDITOR
505     Объявляет — const FText TransactionText = LOCTEXT("RemoveAnimator", "Removing {0} animator(s)");
506     Объявляет — const FText AnimatorCount = FText::FromString(FString::FromInt(InAnimators.Num()));
508     Объявляет — FScopedTransaction Transaction(FText::Format(TransactionText, AnimatorCount), bInTransact && !GIsTransacting);
510     Вызывает Component->Modify()
511     Вызывает Animator->Modify()
514   Обновляет bResult операцией &= с Component->RemoveAnimator(Animator)
517 Возвращает bResult
```

<a id="sym-890501"></a>

## UPropertyAnimatorCoreSubsystem::RemoveAnimatorComponents

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 520 · function

```
bool UPropertyAnimatorCoreSubsystem::RemoveAnimatorComponents(const TSet<UPropertyAnimatorCoreComponent * > & InComponents,bool bInTransact) const
```

AST · строки 520–557

```
522 Если (InComponents.IsEmpty())
524   Возвращает false
527 Ветка препроцессора — #if WITH_EDITOR
528   Объявляет — const FText TransactionText = LOCTEXT("RemoveAnimatorComponent", "Removing {0} animator component(s)");
529   Объявляет — const FText ComponentCount = FText::FromString(FString::FromInt(InComponents.Num()));
531   Объявляет — FScopedTransaction Transaction(FText::Format(TransactionText, ComponentCount), bInTransact && !GIsTransacting);
534 Перебор — for (UPropertyAnimatorCoreComponent* Component : InComponents)
536   Если (!IsValid(Component))
538     Переходит к следующей итерации — continue;
541   Объявляет — AActor* OwningActor = Component->GetOwner();
543   Если (!IsValid(OwningActor))
545     Переходит к следующей итерации — continue;
548   Ветка препроцессора — #if WITH_EDITOR
549     Вызывает OwningActor->Modify()
550     Вызывает Component->Modify()
553   Вызывает Component->DestroyComponent(/** PromoteChildren */false)
556 Возвращает true
```

<a id="sym-890502"></a>

## UPropertyAnimatorCoreSubsystem::ApplyAnimatorPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 559 · function

```
bool UPropertyAnimatorCoreSubsystem::ApplyAnimatorPreset(UPropertyAnimatorCoreBase * InAnimator,UPropertyAnimatorCorePresetBase * InPreset,bool bInTransact)
```

AST · строки 559–582

```
561 Если (!IsValid(InAnimator) || InAnimator->IsTemplate() || !IsValid(InPreset))
563   Возвращает false
566 Если (!InPreset->IsPresetApplied(InAnimator))
568   Ветка препроцессора — #if WITH_EDITOR
569     Объявляет — const FText TransactionText = LOCTEXT("ApplyAnimatorPreset", "Applying {0} preset on {1} animator");
570     Объявляет — const FText PresetName = InPreset->GetPresetDisplayName();
571     Объявляет — const FText AnimatorName = InAnimator->GetAnimatorMetadata()->DisplayName;
573     Объявляет — FScopedTransaction Transaction(FText::Format(TransactionText, PresetName, AnimatorName), bInTransact && !GIsTransacting);
575     Вызывает InAnimator->Modify()
578   Возвращает InPreset->ApplyPreset(InAnimator)
581 Возвращает false
```

<a id="sym-890503"></a>

## UPropertyAnimatorCoreSubsystem::UnapplyAnimatorPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 584 · function

```
bool UPropertyAnimatorCoreSubsystem::UnapplyAnimatorPreset(UPropertyAnimatorCoreBase * InAnimator,UPropertyAnimatorCorePresetBase * InPreset,bool bInTransact)
```

AST · строки 584–607

```
586 Если (!IsValid(InAnimator) || InAnimator->IsTemplate() || !IsValid(InPreset))
588   Возвращает false
591 Если (InPreset->IsPresetApplied(InAnimator))
593   Ветка препроцессора — #if WITH_EDITOR
594     Объявляет — const FText TransactionText = LOCTEXT("UnapplyAnimatorPreset", "Unapplying {0} preset on {1} animator");
595     Объявляет — const FText PresetName = InPreset->GetPresetDisplayName();
596     Объявляет — const FText AnimatorName = InAnimator->GetAnimatorMetadata()->DisplayName;
598     Объявляет — FScopedTransaction Transaction(FText::Format(TransactionText, PresetName, AnimatorName), bInTransact && !GIsTransacting);
600     Вызывает InAnimator->Modify()
603   Возвращает InPreset->UnapplyPreset(InAnimator)
606 Возвращает false
```

<a id="sym-890504"></a>

## UPropertyAnimatorCoreSubsystem::LinkAnimatorProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 609 · function

```
bool UPropertyAnimatorCoreSubsystem::LinkAnimatorProperty(UPropertyAnimatorCoreBase * InAnimator,FPropertyAnimatorCoreData & InProperty,bool bInTransact)
```

Возвращает результат LinkAnimatorProperties с аргументами InAnimator, {InProperty}, bInTransact. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 609–612

```
611 Возвращает LinkAnimatorProperties(InAnimator, {InProperty}, bInTransact)
```

<a id="sym-890505"></a>

## UPropertyAnimatorCoreSubsystem::LinkAnimatorProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 614 · function

```
bool UPropertyAnimatorCoreSubsystem::LinkAnimatorProperties(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties,bool bInTransact)
```

AST · строки 614–665

```
616 Если (!IsValid(InAnimator) || InAnimator->IsTemplate() || InProperties.IsEmpty())
620   Возвращает false
623 Если (!InAnimator->IsPropertiesLinked(InProperties))
625   Ветка препроцессора — #if WITH_EDITOR
626     Объявляет — FText TransactionText;
627     Если (InProperties.Num() == 1)
629       Объявляет — const FText PropertyName = FText::FromName(InProperties.Array()[0].GetLeafPropertyName());
630       Объявляет — const FText AnimatorName = InAnimator->GetAnimatorMetadata()->DisplayName;
632       Записывает в TransactionText значение FText::Format( LOCTEXT("LinkAnimatorProperty", "Linking {0} property to {1} animator") , PropertyName , AnimatorName )
638     Иначе
640       Объявляет — const FText PropertyCount = FText::FromString(FString::FromInt(InProperties.Num()));
641       Объявляет — const FText AnimatorName = InAnimator->GetAnimatorMetadata()->DisplayName;
643       Записывает в TransactionText значение FText::Format( LOCTEXT("LinkAnimatorProperties", "Linking {0} properties to {1} animator") , PropertyCount , AnimatorName )
650     Объявляет — FScopedTransaction Transaction(TransactionText, bInTransact && !GIsTransacting);
652     Вызывает InAnimator->Modify()
655   Объявляет — bool bResult = false;
656   Перебор — for (const FPropertyAnimatorCoreData& PropertyData : InProperties)
658     Обновляет bResult операцией |= с (InAnimator->LinkProperty(PropertyData) != nullptr)
661   Возвращает bResult
664 Возвращает false
```

<a id="sym-890506"></a>

## UPropertyAnimatorCoreSubsystem::UnlinkAnimatorProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 667 · function

```
bool UPropertyAnimatorCoreSubsystem::UnlinkAnimatorProperty(UPropertyAnimatorCoreBase * InAnimator,FPropertyAnimatorCoreData & InProperty,bool bInTransact)
```

Возвращает результат UnlinkAnimatorProperties с аргументами InAnimator, {InProperty}, bInTransact. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–670

```
669 Возвращает UnlinkAnimatorProperties(InAnimator, {InProperty}, bInTransact)
```

<a id="sym-890507"></a>

## UPropertyAnimatorCoreSubsystem::UnlinkAnimatorProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 672 · function

```
bool UPropertyAnimatorCoreSubsystem::UnlinkAnimatorProperties(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties,bool bInTransact)
```

AST · строки 672–723

```
674 Если (!IsValid(InAnimator) || InAnimator->IsTemplate() || InProperties.IsEmpty())
678   Возвращает false
681 Если (InAnimator->IsPropertiesLinked(InProperties))
683   Ветка препроцессора — #if WITH_EDITOR
684     Объявляет — FText TransactionText;
685     Если (InProperties.Num() == 1)
687       Объявляет — const FText PropertyName = FText::FromName(InProperties.Array()[0].GetLeafPropertyName());
688       Объявляет — const FText AnimatorName = InAnimator->GetAnimatorMetadata()->DisplayName;
690       Записывает в TransactionText значение FText::Format( LOCTEXT("UnlinkAnimatorProperty", "Unlinking {0} property from {1} animator") , PropertyName , AnimatorName )
696     Иначе
698       Объявляет — const FText PropertyCount = FText::FromString(FString::FromInt(InProperties.Num()));
699       Объявляет — const FText AnimatorName = InAnimator->GetAnimatorMetadata()->DisplayName;
701       Записывает в TransactionText значение FText::Format( LOCTEXT("UnlinkAnimatorProperties", "Unlinking {0} properties from {1} animator") , PropertyCount , AnimatorName )
708     Объявляет — FScopedTransaction Transaction(TransactionText, bInTransact && !GIsTransacting);
710     Вызывает InAnimator->Modify()
713   Объявляет — bool bResult = false;
714   Перебор — for (const FPropertyAnimatorCoreData& PropertyData : InProperties)
716     Обновляет bResult операцией |= с InAnimator->UnlinkProperty(PropertyData)
719   Возвращает bResult
722 Возвращает false
```

<a id="sym-890508"></a>

## UPropertyAnimatorCoreSubsystem::UnlinkAnimatorProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 725 · function

```
bool UPropertyAnimatorCoreSubsystem::UnlinkAnimatorProperties(const TSet<UPropertyAnimatorCoreContext * > & InPropertyContexts,bool bInTransact)
```

AST · строки 725–762

```
727 Объявляет — bool bResult = false;
728 Если (InPropertyContexts.IsEmpty())
730   Возвращает bResult
733 Ветка препроцессора — #if WITH_EDITOR
734   Объявляет — FScopedTransaction Transaction( FText::Format(LOCTEXT("UnlinkingAnimatorPropertyContexts", "Unlinking {0} properties from their animators"), FText::FromString(FString::FromInt(InPropertyContexts.Num()))) , bInTransact && !GIsTransacting);
740 Перебор — for (const UPropertyAnimatorCoreContext* PropertyContext : InPropertyContexts)
742   Если (PropertyContext)
744     Если (UPropertyAnimatorCoreBase* Animator = PropertyContext->GetAnimator())
746       Ветка препроцессора — #if WITH_EDITOR
747         Вызывает Animator->Modify()
749       Обновляет bResult операцией |= с Animator->UnlinkProperty(PropertyContext->GetAnimatedProperty())
754 Ветка препроцессора — #if WITH_EDITOR
755   Если (!bResult)
757     Вызывает Transaction.Cancel()
761 Возвращает bResult
```

<a id="sym-890509"></a>

## UPropertyAnimatorCoreSubsystem::SetAnimatorPropertiesEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 764 · function

```
void UPropertyAnimatorCoreSubsystem::SetAnimatorPropertiesEnabled(const TSet<UPropertyAnimatorCoreContext * > & InPropertyContexts,bool bInEnabled,bool bInTransact)
```

AST · строки 764–803

```
766 Если (InPropertyContexts.IsEmpty())
768   Завершает вызов без значения
771 Ветка препроцессора — #if WITH_EDITOR
772   Объявляет — const FText TransactionText = bInEnabled ? LOCTEXT("SetAnimatorPropertiesEnabled", "{0} animator properties enabled") : LOCTEXT("SetAnimatorPropertiesDisabled", "{0} animator properties disabled");
776   Объявляет — FScopedTransaction Transaction( FText::Format(TransactionText, FText::FromString(FString::FromInt(InPropertyContexts.Num()))) , bInTransact && !GIsTransacting);
782 Объявляет — bool bResult = false;
783 Перебор — for (UPropertyAnimatorCoreContext* PropertyContext : InPropertyContexts)
785   Если (PropertyContext && PropertyContext->IsAnimated() != bInEnabled)
787     Ветка препроцессора — #if WITH_EDITOR
788       Вызывает PropertyContext->Modify()
791     Вызывает PropertyContext->SetAnimated(bInEnabled)
793     Обновляет bResult операцией |= с true
797 Ветка препроцессора — #if WITH_EDITOR
798   Если (!bResult)
800     Вызывает Transaction.Cancel()
```

<a id="sym-890510"></a>

## UPropertyAnimatorCoreSubsystem::RegisterHandlerClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 805 · function

```
bool UPropertyAnimatorCoreSubsystem::RegisterHandlerClass(const UClass * InHandlerClass)
```

AST · строки 805–831

```
807 Если (!IsValid(InHandlerClass))
809   Возвращает false
812 Если (!InHandlerClass->IsChildOf(UPropertyAnimatorCoreHandlerBase::StaticClass()) || InHandlerClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
815   Возвращает false
818 Если (IsHandlerClassRegistered(InHandlerClass))
820   Возвращает false
823 Если (UPropertyAnimatorCoreHandlerBase* CDO = InHandlerClass->GetDefaultObject<UPropertyAnimatorCoreHandlerBase>())
825   Вызывает HandlersWeak.Add(CDO)
827   Возвращает true
830 Возвращает false
```

<a id="sym-890511"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterHandlerClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 833 · function

```
bool UPropertyAnimatorCoreSubsystem::UnregisterHandlerClass(const UClass * InHandlerClass)
```

AST · строки 833–850

```
835 Если (!IsValid(InHandlerClass))
837   Возвращает false
840 Цикл — for (TSet<TWeakObjectPtr<UPropertyAnimatorCoreHandlerBase>>::TIterator It(HandlersWeak); It; ++It)
842   Если (It->Get()->GetClass() == InHandlerClass)
844     Вызывает It.RemoveCurrent()
845     Возвращает true
849 Возвращает false
```

<a id="sym-890512"></a>

## UPropertyAnimatorCoreSubsystem::IsHandlerClassRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 852 · function

```
bool UPropertyAnimatorCoreSubsystem::IsHandlerClassRegistered(const UClass * InHandlerClass) const
```

AST · строки 852–863

```
854 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreHandlerBase>& HandlerWeakPair : HandlersWeak)
856   Если (HandlerWeakPair->GetClass() == InHandlerClass)
858     Возвращает true
862 Возвращает false
```

<a id="sym-890513"></a>

## UPropertyAnimatorCoreSubsystem::RegisterResolverClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 865 · function

```
bool UPropertyAnimatorCoreSubsystem::RegisterResolverClass(const UClass * InResolverClass)
```

AST · строки 865–891

```
867 Если (!IsValid(InResolverClass))
869   Возвращает false
872 Если (!InResolverClass->IsChildOf(UPropertyAnimatorCoreResolver::StaticClass()) || InResolverClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
875   Возвращает false
878 Если (IsResolverClassRegistered(InResolverClass))
880   Возвращает false
883 Если (UPropertyAnimatorCoreResolver* CDO = InResolverClass->GetDefaultObject<UPropertyAnimatorCoreResolver>())
885   Вызывает ResolversWeak.Add(CDO)
887   Возвращает true
890 Возвращает false
```

<a id="sym-890514"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterResolverClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 893 · function

```
bool UPropertyAnimatorCoreSubsystem::UnregisterResolverClass(const UClass * InResolverClass)
```

AST · строки 893–910

```
895 Если (!IsValid(InResolverClass))
897   Возвращает false
900 Цикл — for (TSet<TWeakObjectPtr<UPropertyAnimatorCoreResolver>>::TIterator It(ResolversWeak); It; ++It)
902   Если (It->Get()->GetClass() == InResolverClass)
904     Вызывает It.RemoveCurrent()
905     Возвращает true
909 Возвращает false
```

<a id="sym-890515"></a>

## UPropertyAnimatorCoreSubsystem::FindResolverByName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 912 · function

```
UPropertyAnimatorCoreResolver * UPropertyAnimatorCoreSubsystem::FindResolverByName(FName InResolverName)
```

AST · строки 912–925

```
914 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreResolver>& ResolverWeakPair : ResolversWeak)
916   Объявляет — UPropertyAnimatorCoreResolver* Resolver = ResolverWeakPair.Get();
918   Если (Resolver && Resolver->GetResolverName().IsEqual(InResolverName))
920     Возвращает Resolver
924 Возвращает nullptr
```

<a id="sym-890516"></a>

## UPropertyAnimatorCoreSubsystem::FindResolverByClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 927 · function

```
UPropertyAnimatorCoreResolver * UPropertyAnimatorCoreSubsystem::FindResolverByClass(const UClass * InResolverClass)
```

AST · строки 927–940

```
929 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreResolver>& ResolverWeakPair : ResolversWeak)
931   Объявляет — UPropertyAnimatorCoreResolver* Resolver = ResolverWeakPair.Get();
933   Если (Resolver && Resolver->GetClass() == InResolverClass)
935     Возвращает Resolver
939 Возвращает nullptr
```

<a id="sym-890517"></a>

## UPropertyAnimatorCoreSubsystem::IsResolverClassRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 942 · function

```
bool UPropertyAnimatorCoreSubsystem::IsResolverClassRegistered(const UClass * InResolverClass) const
```

AST · строки 942–953

```
944 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreResolver>& ResolverWeakPair : ResolversWeak)
946   Если (ResolverWeakPair->GetClass() == InResolverClass)
948     Возвращает true
952 Возвращает false
```

<a id="sym-890518"></a>

## UPropertyAnimatorCoreSubsystem::RegisterTimeSourceClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 955 · function

```
bool UPropertyAnimatorCoreSubsystem::RegisterTimeSourceClass(UClass * InTimeSourceClass)
```

AST · строки 955–989

```
957 Если (!IsValid(InTimeSourceClass))
959   Возвращает false
962 Если (!InTimeSourceClass->IsChildOf(UPropertyAnimatorCoreTimeSourceBase::StaticClass()) || InTimeSourceClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
965   Возвращает false
968 Если (IsTimeSourceClassRegistered(InTimeSourceClass))
970   Возвращает false
973 Объявляет — UPropertyAnimatorCoreTimeSourceBase* TimeSourceCDO = InTimeSourceClass->GetDefaultObject<UPropertyAnimatorCoreTimeSourceBase>();
974 Если (!TimeSourceCDO)
976   Возвращает false
979 Объявляет — const FName TimeSourceName = TimeSourceCDO->GetTimeSourceName();
980 Если (TimeSourceName.IsNone())
982   Возвращает false
985 Вызывает TimeSourcesWeak.Add(TimeSourceCDO)
986 Вызывает TimeSourceCDO->OnTimeSourceRegistered()
988 Возвращает true
```

<a id="sym-890519"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterTimeSourceClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 991 · function

```
bool UPropertyAnimatorCoreSubsystem::UnregisterTimeSourceClass(UClass * InTimeSourceClass)
```

AST · строки 991–1008

```
993 Если (!IsValid(InTimeSourceClass))
995   Возвращает false
998 Цикл — for (TSet<TWeakObjectPtr<UPropertyAnimatorCoreTimeSourceBase>>::TIterator It(TimeSourcesWeak); It; ++It)
1000   Если (It->Get()->GetClass() == InTimeSourceClass)
1002     Вызывает It.RemoveCurrent()
1003     Возвращает true
1007 Возвращает false
```

<a id="sym-890520"></a>

## UPropertyAnimatorCoreSubsystem::IsTimeSourceClassRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1010 · function

```
bool UPropertyAnimatorCoreSubsystem::IsTimeSourceClassRegistered(UClass * InTimeSourceClass) const
```

AST · строки 1010–1029

```
1012 Если (!IsValid(InTimeSourceClass))
1014   Возвращает false
1017 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreTimeSourceBase>& TimeSourceWeak : TimeSourcesWeak)
1019   Если (const UPropertyAnimatorCoreTimeSourceBase* TimeSource = TimeSourceWeak.Get())
1021     Если (TimeSource->GetClass() == InTimeSourceClass)
1023       Возвращает true
1028 Возвращает false
```

<a id="sym-890521"></a>

## UPropertyAnimatorCoreSubsystem::GetTimeSourceNames

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1031 · function

```
TArray<FName> UPropertyAnimatorCoreSubsystem::GetTimeSourceNames() const
```

AST · строки 1031–1045

```
1033 Объявляет — TArray<FName> TimeSourceNames;
1034 Вызывает TimeSourceNames.Reserve(TimeSourcesWeak.Num())
1036 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreTimeSourceBase>& TimeSourceWeak : TimeSourcesWeak)
1038   Если (const UPropertyAnimatorCoreTimeSourceBase* TimeSource = TimeSourceWeak.Get())
1040     Вызывает TimeSourceNames.Add(TimeSource->GetTimeSourceName())
1044 Возвращает TimeSourceNames
```

<a id="sym-890522"></a>

## UPropertyAnimatorCoreSubsystem::GetTimeSources

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1047 · function

```
TArray<UPropertyAnimatorCoreTimeSourceBase * > UPropertyAnimatorCoreSubsystem::GetTimeSources() const
```

AST · строки 1047–1065

```
1049 Объявляет — TArray<UPropertyAnimatorCoreTimeSourceBase*> TimeSources;
1051 Вызывает Algo::TransformIf( TimeSourcesWeak , TimeSources , [](const TWeakObjectPtr<UPropertyAnimatorCoreTimeSourceBase>& InTimeSourceWeak) { return InTimeSourceWeak.IsValid(); } , [](const TWeakObjectPtr<UPropertyAnimatorCoreTimeSourceBase>& InTimeSourceWeak) { return InTimeSourceWeak.Get(); } )
1064 Возвращает TimeSources
```

<a id="sym-890523"></a>

## UPropertyAnimatorCoreSubsystem::GetTimeSources::__anon9a56bd870402

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1055 · function

```
UPropertyAnimatorCoreSubsystem::GetTimeSources::__anon9a56bd870402(const TWeakObjectPtr<UPropertyAnimatorCoreTimeSourceBase>& InTimeSourceWeak)
```

Лямбда AST · строки 1055–1057

```
1054 Захват лямбды — []
1056 Возвращает InTimeSourceWeak.IsValid()
```

<a id="sym-890524"></a>

## UPropertyAnimatorCoreSubsystem::GetTimeSources::__anon9a56bd870502

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1059 · function

```
UPropertyAnimatorCoreSubsystem::GetTimeSources::__anon9a56bd870502(const TWeakObjectPtr<UPropertyAnimatorCoreTimeSourceBase>& InTimeSourceWeak)
```

Лямбда AST · строки 1059–1061

```
1058 Захват лямбды — []
1060 Возвращает InTimeSourceWeak.Get()
```

<a id="sym-890525"></a>

## UPropertyAnimatorCoreSubsystem::GetTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1067 · function

```
UPropertyAnimatorCoreTimeSourceBase * UPropertyAnimatorCoreSubsystem::GetTimeSource(FName InTimeSourceName) const
```

AST · строки 1067–1086

```
1069 Если (InTimeSourceName.IsNone())
1071   Возвращает nullptr
1074 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreTimeSourceBase>& TimeSourceWeak : TimeSourcesWeak)
1076   Если (UPropertyAnimatorCoreTimeSourceBase* TimeSource = TimeSourceWeak.Get())
1078     Если (TimeSource->GetTimeSourceName() == InTimeSourceName)
1080       Возвращает TimeSource
1085 Возвращает nullptr
```

<a id="sym-890526"></a>

## UPropertyAnimatorCoreSubsystem::CreateNewTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1088 · function

```
UPropertyAnimatorCoreTimeSourceBase * UPropertyAnimatorCoreSubsystem::CreateNewTimeSource(FName InTimeSourceName,UObject * InOwner)
```

AST · строки 1088–1106

```
1090 Если (!IsValid(InOwner) || InTimeSourceName.IsNone())
1092   Возвращает nullptr
1095 Объявляет — const UPropertyAnimatorCoreTimeSourceBase* TimeSource = GetTimeSource(InTimeSourceName);
1097 Если (!TimeSource)
1099   Возвращает nullptr
1103 Объявляет — const UClass* TimeSourceClass = TimeSource->GetClass();
1104 Объявляет — const FName UniqueObjectName = MakeUniqueObjectName(InOwner, TimeSourceClass, InTimeSourceName);
1105 Возвращает NewObject<UPropertyAnimatorCoreTimeSourceBase>(InOwner, TimeSourceClass, UniqueObjectName)
```

<a id="sym-890527"></a>

## UPropertyAnimatorCoreSubsystem::RegisterPresetClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1108 · function

```
bool UPropertyAnimatorCoreSubsystem::RegisterPresetClass(const UClass * InPresetClass)
```

AST · строки 1108–1138

```
1110 Если (!IsValid(InPresetClass))
1112   Возвращает false
1115 Если (!InPresetClass->IsChildOf(UPropertyAnimatorCorePresetBase::StaticClass()) || InPresetClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
1118   Возвращает false
1121 Если (IsPresetClassRegistered(InPresetClass))
1123   Возвращает false
1126 Если (UPropertyAnimatorCorePresetBase* CDO = InPresetClass->GetDefaultObject<UPropertyAnimatorCorePresetBase>())
1128   Если (CDO->LoadPreset())
1130     Вызывает PresetsWeak.Add(CDO)
1131     Вызывает CDO->OnPresetRegistered()
1134   Возвращает true
1137 Возвращает false
```

<a id="sym-890528"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterPresetClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1140 · function

```
bool UPropertyAnimatorCoreSubsystem::UnregisterPresetClass(const UClass * InPresetClass)
```

AST · строки 1140–1157

```
1142 Если (!IsValid(InPresetClass))
1144   Возвращает false
1147 Цикл — for (TSet<TWeakObjectPtr<UPropertyAnimatorCorePresetBase>>::TIterator It(PresetsWeak); It; ++It)
1149   Если ((*It)->GetClass() == InPresetClass)
1151     Вызывает It.RemoveCurrent()
1152     Возвращает true
1156 Возвращает false
```

<a id="sym-890529"></a>

## UPropertyAnimatorCoreSubsystem::IsPresetClassRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1159 · function

```
bool UPropertyAnimatorCoreSubsystem::IsPresetClassRegistered(const UClass * InPresetClass) const
```

AST · строки 1159–1175

```
1161 Если (!IsValid(InPresetClass))
1163   Возвращает false
1166 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCorePresetBase>& Preset : PresetsWeak)
1168   Если (Preset->GetClass() == InPresetClass)
1170     Возвращает true
1174 Возвращает false
```

<a id="sym-890530"></a>

## UPropertyAnimatorCoreSubsystem::GetAvailablePresets

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1177 · function

```
TSet<UPropertyAnimatorCorePresetBase * > UPropertyAnimatorCoreSubsystem::GetAvailablePresets(TSubclassOf<UPropertyAnimatorCorePresetBase> InPresetClass) const
```

AST · строки 1177–1196

```
1179 Объявляет — TSet<UPropertyAnimatorCorePresetBase*> AvailablePresets;
1180 Вызывает AvailablePresets.Reserve(PresetsWeak.Num())
1182 Вызывает Algo::TransformIf( PresetsWeak , AvailablePresets , [&InPresetClass](const TWeakObjectPtr<UPropertyAnimatorCorePresetBase>& InPresetWeak) { return InPresetWeak.IsValid() && InPresetWeak->IsA(InPresetClass); } , [](const TWeakObjectPtr<UPropertyAnimatorCorePresetBase>& InPresetWeak) { return InPresetWeak.Get(); } )
1195 Возвращает AvailablePresets
```

<a id="sym-890531"></a>

## UPropertyAnimatorCoreSubsystem::GetAvailablePresets::__anon9a56bd870602

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1186 · function

```
UPropertyAnimatorCoreSubsystem::GetAvailablePresets::__anon9a56bd870602(const TWeakObjectPtr<UPropertyAnimatorCorePresetBase>& InPresetWeak)
```

Лямбда AST · строки 1186–1188

```
1185 Захват лямбды — [&InPresetClass]
1187 Возвращает InPresetWeak.IsValid() && InPresetWeak->IsA(InPresetClass)
```

<a id="sym-890532"></a>

## UPropertyAnimatorCoreSubsystem::GetAvailablePresets::__anon9a56bd870702

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1190 · function

```
UPropertyAnimatorCoreSubsystem::GetAvailablePresets::__anon9a56bd870702(const TWeakObjectPtr<UPropertyAnimatorCorePresetBase>& InPresetWeak)
```

Лямбда AST · строки 1190–1192

```
1189 Захват лямбды — []
1191 Возвращает InPresetWeak.Get()
```

<a id="sym-890533"></a>

## UPropertyAnimatorCoreSubsystem::GetSupportedPresets

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1198 · function

```
TSet<UPropertyAnimatorCorePresetBase * > UPropertyAnimatorCoreSubsystem::GetSupportedPresets(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSubclassOf<UPropertyAnimatorCorePresetBase> InPresetClass) const
```

AST · строки 1198–1220

```
1200 Объявляет — TSet<UPropertyAnimatorCorePresetBase*> SupportedPresets;
1202 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCorePresetBase>& PresetWeak : PresetsWeak)
1204   Объявляет — UPropertyAnimatorCorePresetBase* Preset = PresetWeak.Get();
1206   Если (!Preset || !Preset->IsA(InPresetClass))
1208     Переходит к следующей итерации — continue;
1211   Если (!Preset->IsPresetSupported(InActor, InAnimator))
1213     Переходит к следующей итерации — continue;
1216   Вызывает SupportedPresets.Add(Preset)
1219 Возвращает SupportedPresets
```

<a id="sym-890534"></a>

## UPropertyAnimatorCoreSubsystem::RegisterConverterClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1222 · function

```
bool UPropertyAnimatorCoreSubsystem::RegisterConverterClass(const UClass * InConverterClass)
```

AST · строки 1222–1248

```
1224 Если (!IsValid(InConverterClass))
1226   Возвращает false
1229 Если (!InConverterClass->IsChildOf(UPropertyAnimatorCoreConverterBase::StaticClass()) || InConverterClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
1232   Возвращает false
1235 Если (IsConverterClassRegistered(InConverterClass))
1237   Возвращает false
1240 Если (UPropertyAnimatorCoreConverterBase* CDO = InConverterClass->GetDefaultObject<UPropertyAnimatorCoreConverterBase>())
1242   Вызывает ConvertersWeak.Add(CDO)
1244   Возвращает true
1247 Возвращает false
```

<a id="sym-890535"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterConverterClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1250 · function

```
bool UPropertyAnimatorCoreSubsystem::UnregisterConverterClass(const UClass * InConverterClass)
```

AST · строки 1250–1267

```
1252 Если (!IsValid(InConverterClass))
1254   Возвращает false
1257 Цикл — for (TSet<TWeakObjectPtr<UPropertyAnimatorCoreConverterBase>>::TIterator It(ConvertersWeak); It; ++It)
1259   Если ((*It)->GetClass() == InConverterClass)
1261     Вызывает It.RemoveCurrent()
1262     Возвращает true
1266 Возвращает false
```

<a id="sym-890536"></a>

## UPropertyAnimatorCoreSubsystem::IsConverterClassRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1269 · function

```
bool UPropertyAnimatorCoreSubsystem::IsConverterClassRegistered(const UClass * InConverterClass)
```

AST · строки 1269–1288

```
1271 Если (!IsValid(InConverterClass))
1273   Возвращает false
1276 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreConverterBase>& ConverterWeak : ConvertersWeak)
1278   Если (const UPropertyAnimatorCoreConverterBase* Converter = ConverterWeak.Get())
1280     Если (Converter->GetClass() == InConverterClass)
1282       Возвращает true
1287 Возвращает false
```

<a id="sym-890537"></a>

## UPropertyAnimatorCoreSubsystem::IsConversionSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1290 · function

```
bool UPropertyAnimatorCoreSubsystem::IsConversionSupported(const FPropertyBagPropertyDesc & InFromProperty,const FPropertyBagPropertyDesc & InToProperty)
```

AST · строки 1290–1304

```
1292 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreConverterBase>& ConverterWeak : ConvertersWeak)
1294   Если (const UPropertyAnimatorCoreConverterBase* Converter = ConverterWeak.Get())
1296     Если (Converter->IsConversionSupported(InFromProperty, InToProperty))
1298       Возвращает true
1303 Возвращает false
```

<a id="sym-890538"></a>

## UPropertyAnimatorCoreSubsystem::GetSupportedConverters

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1306 · function

```
TSet<UPropertyAnimatorCoreConverterBase * > UPropertyAnimatorCoreSubsystem::GetSupportedConverters(const FPropertyBagPropertyDesc & InFromProperty,const FPropertyBagPropertyDesc & InToProperty) const
```

AST · строки 1306–1322

```
1308 Объявляет — TSet<UPropertyAnimatorCoreConverterBase*> SupportedConverters;
1310 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreConverterBase>& ConverterWeak : ConvertersWeak)
1312   Если (UPropertyAnimatorCoreConverterBase* Converter = ConverterWeak.Get())
1314     Если (Converter->IsConversionSupported(InFromProperty, InToProperty))
1316       Вызывает SupportedConverters.Add(Converter)
1321 Возвращает SupportedConverters
```

<a id="sym-890539"></a>

## UPropertyAnimatorCoreSubsystem::RegisterPropertyAlias

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1324 · function

```
bool UPropertyAnimatorCoreSubsystem::RegisterPropertyAlias(const FString & InPropertyIdentifier,const FString & InAliasPropertyName)
```

AST · строки 1324–1334

```
1326 Если (InPropertyIdentifier.IsEmpty() || InAliasPropertyName.IsEmpty())
1328   Возвращает false
1331 Вызывает PropertyAliases.Add(InPropertyIdentifier, InAliasPropertyName)
1333 Возвращает true
```

<a id="sym-890540"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterPropertyAlias

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1336 · function

```
bool UPropertyAnimatorCoreSubsystem::UnregisterPropertyAlias(const FString & InPropertyIdentifier)
```

AST · строки 1336–1339

```
1338 Возвращает PropertyAliases.Remove(InPropertyIdentifier) > 0
```

<a id="sym-890541"></a>

## UPropertyAnimatorCoreSubsystem::FindPropertyAlias

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1341 · function

```
FString UPropertyAnimatorCoreSubsystem::FindPropertyAlias(const FString & InPropertyIdentifier) const
```

AST · строки 1341–1354

```
1343 Объявляет — FString Alias;
1345 Если (!InPropertyIdentifier.IsEmpty())
1347   Если (const FString* const AliasPtr = PropertyAliases.Find(InPropertyIdentifier))
1349     Записывает в Alias значение *AliasPtr
1353 Возвращает Alias
```

<a id="sym-890542"></a>

## UPropertyAnimatorCoreSubsystem::SetActorAnimatorsEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1356 · function

```
void UPropertyAnimatorCoreSubsystem::SetActorAnimatorsEnabled(const TSet<AActor * > & InActors,bool bInEnabled,bool bInTransact)
```

AST · строки 1356–1391

```
1358 Если (InActors.IsEmpty())
1360   Завершает вызов без значения
1363 Ветка препроцессора — #if WITH_EDITOR
1364   Объявляет — const FText TransactionText = bInEnabled ? LOCTEXT("SetActorAnimatorsEnabled", "Actors Animators Enabled") : LOCTEXT("SetActorAnimatorsDisabled", "Actors Animators Disabled");
1368   Объявляет — FScopedTransaction Transaction(TransactionText, bInTransact && !GIsTransacting);
1371 Перебор — for (const AActor* Actor : InActors)
1373   Если (!IsValid(Actor))
1375     Переходит к следующей итерации — continue;
1378   Объявляет — UPropertyAnimatorCoreComponent* AnimatorComponent = Actor->FindComponentByClass<UPropertyAnimatorCoreComponent>();
1380   Если (!IsValid(AnimatorComponent))
1382     Переходит к следующей итерации — continue;
1385   Ветка препроцессора — #if WITH_EDITOR
1386     Вызывает AnimatorComponent->Modify()
1389   Вызывает AnimatorComponent->SetAnimatorsEnabled(bInEnabled)
```

<a id="sym-890543"></a>

## UPropertyAnimatorCoreSubsystem::SetLevelAnimatorsEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1393 · function

```
void UPropertyAnimatorCoreSubsystem::SetLevelAnimatorsEnabled(const UWorld * InWorld,bool bInEnabled,bool bInTransact)
```

AST · строки 1393–1409

```
1395 Если (!IsValid(InWorld))
1397   Завершает вызов без значения
1400 Ветка препроцессора — #if WITH_EDITOR
1401   Объявляет — const FText TransactionText = bInEnabled ? LOCTEXT("SetLevelAnimatorsEnabled", "Level Animators Enabled") : LOCTEXT("SetLevelAnimatorsDisabled", "Level Animators Disabled");
1405   Объявляет — FScopedTransaction Transaction(TransactionText, bInTransact && !GIsTransacting);
1408 Вызывает OnAnimatorsSetEnabledDelegate.Broadcast(InWorld, bInEnabled, bInTransact)
```

<a id="sym-890544"></a>

## UPropertyAnimatorCoreSubsystem::SetAnimatorsEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1411 · function

```
void UPropertyAnimatorCoreSubsystem::SetAnimatorsEnabled(const TSet<UPropertyAnimatorCoreBase * > & InAnimators,bool bInEnabled,bool bInTransact)
```

AST · строки 1411–1439

```
1413 Если (InAnimators.IsEmpty())
1415   Завершает вызов без значения
1418 Ветка препроцессора — #if WITH_EDITOR
1419   Объявляет — const FText TransactionText = bInEnabled ? LOCTEXT("SetAnimatorsEnabled", "{0} Animators Enabled") : LOCTEXT("SetAnimatorsDisabled", "{0} Animators Disabled");
1423   Объявляет — FScopedTransaction Transaction(FText::Format(TransactionText, FText::FromString(FString::FromInt(InAnimators.Num()))), bInTransact && !GIsTransacting);
1426 Перебор — for (UPropertyAnimatorCoreBase* Animator : InAnimators)
1428   Если (!IsValid(Animator))
1430     Переходит к следующей итерации — continue;
1433   Ветка препроцессора — #if WITH_EDITOR
1434     Вызывает Animator->Modify()
1437   Вызывает Animator->SetAnimatorEnabled(bInEnabled)
```

<a id="sym-890545"></a>

## UPropertyAnimatorCoreSubsystem::RegisterSetterResolver

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1441 · function

```
bool UPropertyAnimatorCoreSubsystem::RegisterSetterResolver(FName InPropertyName,TFunction<UFunction * (const UObject *)> && InFunction)
```

AST · строки 1441–1451

```
1443 Если (InPropertyName.IsNone())
1445   Возвращает false
1448 Вызывает SetterResolvers.Emplace(InPropertyName, InFunction)
1450 Возвращает true
```

<a id="sym-890546"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterSetterResolver

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1453 · function

```
bool UPropertyAnimatorCoreSubsystem::UnregisterSetterResolver(FName InPropertyName)
```

AST · строки 1453–1456

```
1455 Возвращает SetterResolvers.Remove(InPropertyName) > 0
```

<a id="sym-890547"></a>

## UPropertyAnimatorCoreSubsystem::IsSetterResolverRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1458 · function

```
bool UPropertyAnimatorCoreSubsystem::IsSetterResolverRegistered(FName InPropertyName) const
```

Возвращает результат SetterResolvers.Contains с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1458–1461

```
1460 Возвращает SetterResolvers.Contains(InPropertyName)
```

<a id="sym-890548"></a>

## UPropertyAnimatorCoreSubsystem::ResolveSetter

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1463 · function

```
UFunction * UPropertyAnimatorCoreSubsystem::ResolveSetter(FName InPropertyName,const UObject * InOwner)
```

AST · строки 1463–1476

```
1465 Если (!IsValid(InOwner))
1467   Возвращает nullptr
1470 Если (const TFunction<UFunction*(const UObject*)>* SetterResolver = SetterResolvers.Find(InPropertyName))
1472   Возвращает (*SetterResolver)(InOwner)
1475 Возвращает nullptr
```

<a id="sym-890549"></a>

## UPropertyAnimatorCoreSubsystem::GetHandler

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1478 · function

```
UPropertyAnimatorCoreHandlerBase * UPropertyAnimatorCoreSubsystem::GetHandler(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 1478–1495

```
1480 Если (!InPropertyData.IsResolved())
1482   Возвращает nullptr
1485 Перебор — for (const TWeakObjectPtr<UPropertyAnimatorCoreHandlerBase>& HandlerWeak : HandlersWeak)
1487   Объявляет — UPropertyAnimatorCoreHandlerBase* Handler = HandlerWeak.Get();
1488   Если (Handler && Handler->IsPropertySupported(InPropertyData))
1490     Возвращает Handler
1494 Возвращает nullptr
```

<a id="sym-890550"></a>

## UPropertyAnimatorCoreSubsystem::RegisterAnimatorClasses

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1497 · function

```
void UPropertyAnimatorCoreSubsystem::RegisterAnimatorClasses()
```

AST · строки 1497–1508

```
1499 Перебор — for (UClass* const Class : TObjectRange<UClass>())
1501   Вызывает RegisterAnimatorClass(Class)
1502   Вызывает RegisterHandlerClass(Class)
1503   Вызывает RegisterResolverClass(Class)
1504   Вызывает RegisterTimeSourceClass(Class)
1505   Вызывает RegisterPresetClass(Class)
1506   Вызывает RegisterConverterClass(Class)
```

<a id="sym-890551"></a>

## UPropertyAnimatorCoreSubsystem::OnAssetRegistryFilesLoaded

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1510 · function

```
void UPropertyAnimatorCoreSubsystem::OnAssetRegistryFilesLoaded()
```

AST · строки 1510–1523

```
1512 Записывает в bFilesLoaded значение true
1514 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1516 Объявляет — TArray<FAssetData> Assets;
1517 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UPropertyAnimatorCorePresetBase::StaticClass()->GetClassPathName(), Assets, /** Subclass */true)
1519 Перебор — for (const FAssetData& Asset : Assets)
1521   Вызывает RegisterPresetAsset(Asset)
```

<a id="sym-890552"></a>

## UPropertyAnimatorCoreSubsystem::OnAssetRegistryAssetAdded

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1525 · function

```
void UPropertyAnimatorCoreSubsystem::OnAssetRegistryAssetAdded(const FAssetData & InAssetData)
```

AST · строки 1525–1531

```
1527 Если (bFilesLoaded)
1529   Вызывает RegisterPresetAsset(InAssetData)
```

<a id="sym-890553"></a>

## UPropertyAnimatorCoreSubsystem::OnAssetRegistryAssetRemoved

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1533 · function

```
void UPropertyAnimatorCoreSubsystem::OnAssetRegistryAssetRemoved(const FAssetData & InAssetData)
```

Передаёт управление UnregisterPresetAsset с аргументами InAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 1533–1536

```
1535 Вызывает UnregisterPresetAsset(InAssetData)
```

<a id="sym-890554"></a>

## UPropertyAnimatorCoreSubsystem::OnAssetRegistryAssetUpdated

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1538 · function

```
void UPropertyAnimatorCoreSubsystem::OnAssetRegistryAssetUpdated(const FAssetData & InAssetData)
```

AST · строки 1538–1542

```
1540 Вызывает UnregisterPresetAsset(InAssetData)
1541 Вызывает RegisterPresetAsset(InAssetData)
```

<a id="sym-890555"></a>

## UPropertyAnimatorCoreSubsystem::RegisterPresetAsset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1544 · function

```
void UPropertyAnimatorCoreSubsystem::RegisterPresetAsset(const FAssetData & InAssetData)
```

AST · строки 1544–1562

```
1546 Если (const UClass* Class = InAssetData.GetClass(EResolveClass::Yes))
1548   Если (!Class->IsChildOf<UPropertyAnimatorCorePresetBase>())
1550     Завершает вызов без значения
1553   Если (UPropertyAnimatorCorePresetBase* Preset = Cast<UPropertyAnimatorCorePresetBase>(InAssetData.GetAsset()))
1555     Если (Preset->LoadPreset())
1557       Вызывает PresetsWeak.Add(Preset)
1558       Вызывает Preset->OnPresetRegistered()
```

<a id="sym-890556"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterPresetAsset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Subsystems/PropertyAnimatorCoreSubsystem.cpp, строка 1564 · function

```
void UPropertyAnimatorCoreSubsystem::UnregisterPresetAsset(const FAssetData & InAssetData)
```

AST · строки 1564–1581

```
1566 Если (const UClass* Class = InAssetData.GetClass(EResolveClass::Yes))
1568   Если (!Class->IsChildOf<UPropertyAnimatorCorePresetBase>())
1570     Завершает вызов без значения
1573   Если (UPropertyAnimatorCorePresetBase* Preset = Cast<UPropertyAnimatorCorePresetBase>(InAssetData.GetAsset()))
1575     Если (PresetsWeak.Remove(Preset) > 0)
1577       Вызывает Preset->OnPresetUnregistered()
```

<a id="sym-890557"></a>

## UPropertyAnimatorCoreManualTimeSource::GetCustomTimePropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreManualTimeSource.cpp, строка 8 · function

```
FName UPropertyAnimatorCoreManualTimeSource::GetCustomTimePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UPropertyAnimatorCoreManualTimeSource, CustomTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreManualTimeSource, CustomTime)
```

<a id="sym-890558"></a>

## UPropertyAnimatorCoreManualTimeSource::SetCustomTime

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreManualTimeSource.cpp, строка 13 · function

```
void UPropertyAnimatorCoreManualTimeSource::SetCustomTime(double InTime)
```

AST · строки 13–21

```
15 Если (FMath::IsNearlyEqual(InTime, CustomTime))
17   Завершает вызов без значения
20 Записывает в CustomTime значение InTime
```

<a id="sym-890559"></a>

## UPropertyAnimatorCoreManualTimeSource::SetPlaybackState

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreManualTimeSource.cpp, строка 23 · function

```
void UPropertyAnimatorCoreManualTimeSource::SetPlaybackState(EPropertyAnimatorCoreManualStatus InState)
```

AST · строки 23–32

```
25 Если (PlaybackState == InState)
27   Завершает вызов без значения
30 Записывает в PlaybackState значение InState
31 Вызывает OnStateChanged()
```

<a id="sym-890560"></a>

## UPropertyAnimatorCoreManualTimeSource::UpdateEvaluationData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreManualTimeSource.cpp, строка 34 · function

```
bool UPropertyAnimatorCoreManualTimeSource::UpdateEvaluationData(FPropertyAnimatorCoreTimeSourceEvaluationData & OutData)
```

AST · строки 34–52

```
40 Если (ActiveStatus == EPropertyAnimatorCoreManualStatus::PlayingForward)
42   Обновляет CustomTime операцией += с FApp::GetDeltaTime()
44 Иначе
44   Если (ActiveStatus == EPropertyAnimatorCoreManualStatus::PlayingBackward)
46     Обновляет CustomTime операцией -= с FApp::GetDeltaTime()
49 Записывает в OutData.TimeElapsed значение CustomTime
51 Возвращает ActiveStatus != EPropertyAnimatorCoreManualStatus::Stopped
```

<a id="sym-890561"></a>

## UPropertyAnimatorCoreManualTimeSource::OnTimeSourceActive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreManualTimeSource.cpp, строка 54 · function

```
void UPropertyAnimatorCoreManualTimeSource::OnTimeSourceActive()
```

AST · строки 54–60

```
56 Вызывает Super::OnTimeSourceActive()
58 Записывает в PlaybackState значение EPropertyAnimatorCoreManualStatus::Paused
59 Записывает в ActiveStatus значение PlaybackState
```

<a id="sym-890562"></a>

## UPropertyAnimatorCoreManualTimeSource::OnTimeSourceInactive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreManualTimeSource.cpp, строка 62 · function

```
void UPropertyAnimatorCoreManualTimeSource::OnTimeSourceInactive()
```

AST · строки 62–67

```
64 Вызывает Super::OnTimeSourceInactive()
66 Вызывает Stop()
```

<a id="sym-890563"></a>

## UPropertyAnimatorCoreManualTimeSource::ImportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreManualTimeSource.cpp, строка 69 · function

```
bool UPropertyAnimatorCoreManualTimeSource::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 69–83

```
71 Если (Super::ImportPreset(InPreset, InValue) && InValue->IsObject())
73   Объявляет — TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> ObjectArchive = InValue->AsMutableObject();
75   Объявляет — double CustomTimeValue = CustomTime;
76   Вызывает ObjectArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreManualTimeSource, CustomTime), CustomTimeValue)
77   Вызывает SetCustomTime(CustomTimeValue)
79   Возвращает true
82 Возвращает false
```

<a id="sym-890564"></a>

## UPropertyAnimatorCoreManualTimeSource::ExportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreManualTimeSource.cpp, строка 85 · function

```
bool UPropertyAnimatorCoreManualTimeSource::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 85–97

```
87 Если (Super::ExportPreset(InPreset, OutValue) && OutValue->IsObject())
89   Объявляет — TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> ObjectArchive = OutValue->AsMutableObject();
91   Вызывает ObjectArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreManualTimeSource, CustomTime), CustomTime)
93   Возвращает true
96 Возвращает false
```

<a id="sym-890565"></a>

## UPropertyAnimatorCoreManualTimeSource::Play

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreManualTimeSource.cpp, строка 99 · function

```
void UPropertyAnimatorCoreManualTimeSource::Play(bool bInForward)
```

AST · строки 99–108

```
102 Если (!IsPlaying() || (bInForward && ActiveStatus == EPropertyAnimatorCoreManualStatus::PlayingBackward) || (!bInForward && ActiveStatus == EPropertyAnimatorCoreManualStatus::PlayingForward))
106   Записывает в ActiveStatus значение bInForward ? EPropertyAnimatorCoreManualStatus::PlayingForward : EPropertyAnimatorCoreManualStatus::PlayingBackward
```

<a id="sym-890566"></a>

## UPropertyAnimatorCoreManualTimeSource::Pause

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreManualTimeSource.cpp, строка 110 · function

```
void UPropertyAnimatorCoreManualTimeSource::Pause()
```

AST · строки 110–118

```
112 Если (!IsPlaying())
114   Завершает вызов без значения
117 Записывает в ActiveStatus значение EPropertyAnimatorCoreManualStatus::Paused
```

<a id="sym-890567"></a>

## UPropertyAnimatorCoreManualTimeSource::Stop

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreManualTimeSource.cpp, строка 120 · function

```
void UPropertyAnimatorCoreManualTimeSource::Stop()
```

AST · строки 120–130

```
122 Если (ActiveStatus == EPropertyAnimatorCoreManualStatus::Stopped)
124   Завершает вызов без значения
127 Вызывает Pause()
128 Записывает в CustomTime значение 0
129 Записывает в ActiveStatus значение EPropertyAnimatorCoreManualStatus::Stopped
```

<a id="sym-890568"></a>

## UPropertyAnimatorCoreManualTimeSource::GetPlaybackStatus

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreManualTimeSource.cpp, строка 132 · function

```
EPropertyAnimatorCoreManualStatus UPropertyAnimatorCoreManualTimeSource::GetPlaybackStatus() const
```

AST · строки 132–135

```
134 Возвращает ActiveStatus
```

<a id="sym-890569"></a>

## UPropertyAnimatorCoreManualTimeSource::IsPlaying

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreManualTimeSource.cpp, строка 137 · function

```
bool UPropertyAnimatorCoreManualTimeSource::IsPlaying() const
```

AST · строки 137–140

```
139 Возвращает ActiveStatus == EPropertyAnimatorCoreManualStatus::PlayingBackward || ActiveStatus == EPropertyAnimatorCoreManualStatus::PlayingForward
```

<a id="sym-890570"></a>

## UPropertyAnimatorCoreManualTimeSource::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreManualTimeSource.cpp, строка 143 · function

```
void UPropertyAnimatorCoreManualTimeSource::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 143–153

```
145 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
147 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
149 Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreManualTimeSource, PlaybackState))
151   Вызывает OnStateChanged()
```

<a id="sym-890571"></a>

## UPropertyAnimatorCoreManualTimeSource::OnStateChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreManualTimeSource.cpp, строка 156 · function

```
void UPropertyAnimatorCoreManualTimeSource::OnStateChanged()
```

AST · строки 156–173

```
158 Выбор ветви — switch (PlaybackState)
160   Ветка EPropertyAnimatorCoreManualStatus::Stopped
161     Вызывает Stop()
162     Выходит из ближайшего цикла или switch — break;
163   Ветка EPropertyAnimatorCoreManualStatus::Paused
164     Вызывает Pause()
165     Выходит из ближайшего цикла или switch — break;
166   Ветка EPropertyAnimatorCoreManualStatus::PlayingForward
167     Вызывает Play(/** Forward */true)
168     Выходит из ближайшего цикла или switch — break;
169   Ветка EPropertyAnimatorCoreManualStatus::PlayingBackward
170     Вызывает Play(/** Forward */false)
171     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-890572"></a>

## UPropertyAnimatorCoreSequencerTimeSource::UpdateEvaluationData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreSequencerTimeSource.cpp, строка 5 · function

```
bool UPropertyAnimatorCoreSequencerTimeSource::UpdateEvaluationData(FPropertyAnimatorCoreTimeSourceEvaluationData & OutData)
```

AST · строки 5–16

```
7 Если (!EvalResult.bEvalValid)
9   Возвращает false
12 Записывает в OutData.TimeElapsed значение EvalResult.EvalTime
13 Записывает в OutData.Magnitude значение EvalResult.EvalMagnitude
15 Возвращает true
```

<a id="sym-890573"></a>

## UPropertyAnimatorCoreSequencerTimeSource::OnSequencerTimeEvaluated

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreSequencerTimeSource.cpp, строка 18 · function

```
void UPropertyAnimatorCoreSequencerTimeSource::OnSequencerTimeEvaluated(const TOptional<double> & InTimeEval,const TOptional<float> & InMagnitudeEval)
```

AST · строки 18–27

```
20 Записывает в EvalResult.bEvalValid значение InTimeEval.IsSet() && InMagnitudeEval.IsSet()
22 Если (EvalResult.bEvalValid)
24   Записывает в EvalResult.EvalTime значение InTimeEval.GetValue()
25   Записывает в EvalResult.EvalMagnitude значение InMagnitudeEval.GetValue()
```

<a id="sym-890574"></a>

## UPropertyAnimatorCoreSystemTimeSource::UpdateEvaluationData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreSystemTimeSource.cpp, строка 9 · function

```
bool UPropertyAnimatorCoreSystemTimeSource::UpdateEvaluationData(FPropertyAnimatorCoreTimeSourceEvaluationData & OutData)
```

AST · строки 9–41

```
11 Объявляет — const FDateTime CurrentTime = bUseUtc ? FDateTime::UtcNow() : FDateTime::Now();
13 Выбор ветви — switch(Mode)
15   Ветка EPropertyAnimatorCoreSystemMode::LocalTime
17     Записывает в OutData.TimeElapsed значение (CurrentTime - FDateTime::MinValue()).GetTotalSeconds()
19     Выходит из ближайшего цикла или switch — break;
20   Ветка EPropertyAnimatorCoreSystemMode::Countdown
22     Если (CountdownFormat == EPropertyAnimatorCoreSystemCountdownFormat::Target)
24       Объявляет — const FDateTime TargetTime = CurrentTime.GetDate() + CountdownTimeSpan;
25       Записывает в OutData.TimeElapsed значение (TargetTime - CurrentTime).GetTotalSeconds()
27     Иначе
29       Записывает в OutData.TimeElapsed значение (CountdownTimeSpan - (CurrentTime - ActivationTime)).GetTotalSeconds()
32     Выходит из ближайшего цикла или switch — break;
33   Ветка EPropertyAnimatorCoreSystemMode::Stopwatch
35     Записывает в OutData.TimeElapsed значение (CurrentTime - ActivationTime).GetTotalSeconds()
37     Выходит из ближайшего цикла или switch — break;
40 Возвращает true
```

<a id="sym-890575"></a>

## UPropertyAnimatorCoreSystemTimeSource::OnTimeSourceActive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreSystemTimeSource.cpp, строка 43 · function

```
void UPropertyAnimatorCoreSystemTimeSource::OnTimeSourceActive()
```

AST · строки 43–49

```
45 Вызывает Super::OnTimeSourceActive()
47 Вызывает SetActivationTime()
48 Вызывает OnModeChanged()
```

<a id="sym-890576"></a>

## UPropertyAnimatorCoreSystemTimeSource::ImportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreSystemTimeSource.cpp, строка 51 · function

```
bool UPropertyAnimatorCoreSystemTimeSource::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 51–77

```
53 Если (Super::ImportPreset(InPreset, InValue) && InValue->IsObject())
55   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> ObjectArchive = InValue->AsMutableObject();
57   Объявляет — bool bUseUtcValue = bUseUtc;
58   Вызывает ObjectArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreSystemTimeSource, bUseUtc), bUseUtcValue)
59   Вызывает SetUseUtc(bUseUtcValue)
61   Объявляет — uint64 CountdownFormatValue = static_cast<uint64>(CountdownFormat);
62   Вызывает ObjectArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreSystemTimeSource, CountdownFormat), CountdownFormatValue)
63   Вызывает SetCountdownFormat(static_cast<EPropertyAnimatorCoreSystemCountdownFormat>(CountdownFormatValue))
65   Объявляет — FString CountdownValue = CountdownDuration;
66   Вызывает ObjectArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreSystemTimeSource, CountdownDuration), CountdownValue)
67   Вызывает SetCountdownDuration(CountdownValue)
69   Объявляет — uint64 ModeValue = static_cast<uint64>(Mode);
70   Вызывает ObjectArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreSystemTimeSource, Mode), ModeValue)
71   Вызывает SetMode(static_cast<EPropertyAnimatorCoreSystemMode>(ModeValue))
73   Возвращает true
76 Возвращает false
```

<a id="sym-890577"></a>

## UPropertyAnimatorCoreSystemTimeSource::ExportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreSystemTimeSource.cpp, строка 79 · function

```
bool UPropertyAnimatorCoreSystemTimeSource::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 79–94

```
81 Если (Super::ExportPreset(InPreset, OutValue) && OutValue->IsObject())
83   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> ObjectArchive = OutValue->AsMutableObject();
85   Вызывает ObjectArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreSystemTimeSource, Mode), static_cast<uint64>(Mode))
86   Вызывает ObjectArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreSystemTimeSource, bUseUtc), bUseUtc)
87   Вызывает ObjectArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreSystemTimeSource, CountdownFormat), static_cast<uint64>(CountdownFormat))
88   Вызывает ObjectArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreSystemTimeSource, CountdownDuration), CountdownDuration)
90   Возвращает true
93 Возвращает false
```

<a id="sym-890578"></a>

## UPropertyAnimatorCoreSystemTimeSource::SetMode

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreSystemTimeSource.cpp, строка 96 · function

```
void UPropertyAnimatorCoreSystemTimeSource::SetMode(EPropertyAnimatorCoreSystemMode InMode)
```

AST · строки 96–105

```
98 Если (Mode == InMode)
100   Завершает вызов без значения
103 Записывает в Mode значение InMode
104 Вызывает OnModeChanged()
```

<a id="sym-890579"></a>

## UPropertyAnimatorCoreSystemTimeSource::SetUseUtc

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreSystemTimeSource.cpp, строка 107 · function

```
void UPropertyAnimatorCoreSystemTimeSource::SetUseUtc(bool bInUseUtc)
```

AST · строки 107–116

```
109 Если (bUseUtc == bInUseUtc)
111   Завершает вызов без значения
114 Записывает в bUseUtc значение bInUseUtc
115 Вызывает SetActivationTime()
```

<a id="sym-890580"></a>

## UPropertyAnimatorCoreSystemTimeSource::SetCountdownFormat

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreSystemTimeSource.cpp, строка 118 · function

```
void UPropertyAnimatorCoreSystemTimeSource::SetCountdownFormat(EPropertyAnimatorCoreSystemCountdownFormat InFormat)
```

Выполняет присваивание CountdownFormat из InFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в CountdownFormat значение InFormat
```

<a id="sym-890581"></a>

## UPropertyAnimatorCoreSystemTimeSource::SetCountdownDuration

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreSystemTimeSource.cpp, строка 123 · function

```
void UPropertyAnimatorCoreSystemTimeSource::SetCountdownDuration(const FTimespan & InTimeSpan)
```

AST · строки 123–131

```
125 Если (InTimeSpan == CountdownTimeSpan)
127   Завершает вызов без значения
130 Вызывает SetCountdownDuration(InTimeSpan.ToString(TEXT("%h:%m:%s")))
```

<a id="sym-890582"></a>

## UPropertyAnimatorCoreSystemTimeSource::SetCountdownDuration

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreSystemTimeSource.cpp, строка 133 · function

```
void UPropertyAnimatorCoreSystemTimeSource::SetCountdownDuration(const FString & InDuration)
```

AST · строки 133–142

```
135 Если (CountdownDuration == InDuration)
137   Завершает вызов без значения
140 Записывает в CountdownDuration значение InDuration
141 Вызывает OnModeChanged()
```

<a id="sym-890583"></a>

## UPropertyAnimatorCoreSystemTimeSource::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreSystemTimeSource.cpp, строка 145 · function

```
void UPropertyAnimatorCoreSystemTimeSource::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 145–160

```
147 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
149 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
151 Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreSystemTimeSource, Mode) || MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreSystemTimeSource, CountdownDuration))
154   Вызывает OnModeChanged()
156 Иначе
156   Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreSystemTimeSource, bUseUtc))
158     Вызывает SetActivationTime()
```

<a id="sym-890584"></a>

## UPropertyAnimatorCoreSystemTimeSource::OnModeChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreSystemTimeSource.cpp, строка 163 · function

```
void UPropertyAnimatorCoreSystemTimeSource::OnModeChanged()
```

AST · строки 163–169

```
165 Если (Mode == EPropertyAnimatorCoreSystemMode::Countdown)
167   Записывает в CountdownTimeSpan значение ParseTime(CountdownDuration)
```

<a id="sym-890585"></a>

## UPropertyAnimatorCoreSystemTimeSource::SetActivationTime

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreSystemTimeSource.cpp, строка 171 · function

```
void UPropertyAnimatorCoreSystemTimeSource::SetActivationTime()
```

AST · строки 171–174

```
173 Записывает в ActivationTime значение bUseUtc ? FDateTime::UtcNow() : FDateTime::Now()
```

<a id="sym-890586"></a>

## UPropertyAnimatorCoreSystemTimeSource::ParseTime

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreSystemTimeSource.cpp, строка 176 · function

```
FTimespan UPropertyAnimatorCoreSystemTimeSource::ParseTime(const FString & InFormat)
```

AST · строки 176–208

```
179 Объявляет — static const FRegexPattern HHMMSSPattern(TEXT("^(?:(\\d{2}):)?(\\d{2}):(\\d{2})$"));
180 Объявляет — static const FRegexPattern CombinedPattern(TEXT("(?:(\\d+)h)? ?(?:(\\d+)m)? ?(?:(\\d+)s)?"));
182 Объявляет — FRegexMatcher HHMMSSMatcher(HHMMSSPattern, InFormat);
183 Объявляет — FRegexMatcher CombinedMatcher(CombinedPattern, InFormat);
185 Объявляет — FTimespan ParsedTimeSpan = FTimespan::Zero();
187 Если (InFormat.IsNumeric())
189   Объявляет — const int32 Seconds = FCString::Atoi(*InFormat);
190   Записывает в ParsedTimeSpan значение FTimespan::FromSeconds(Seconds)
192 Иначе
192   Если (HHMMSSMatcher.FindNext())
194     Объявляет — const int32 Hours = HHMMSSMatcher.GetCaptureGroup(1).IsEmpty() ? 0 : FCString::Atoi(*HHMMSSMatcher.GetCaptureGroup(1));
195     Объявляет — const int32 Minutes = FCString::Atoi(*HHMMSSMatcher.GetCaptureGroup(2));
196     Объявляет — const int32 Seconds = FCString::Atoi(*HHMMSSMatcher.GetCaptureGroup(3));
197     Записывает в ParsedTimeSpan значение FTimespan::FromHours(Hours) + FTimespan::FromMinutes(Minutes) + FTimespan::FromSeconds(Seconds)
199   Иначе
199     Если (CombinedMatcher.FindNext())
201       Объявляет — const int32 Hours = CombinedMatcher.GetCaptureGroup(1).IsEmpty() ? 0 : FCString::Atoi(*CombinedMatcher.GetCaptureGroup(1));
202       Объявляет — const int32 Minutes = CombinedMatcher.GetCaptureGroup(2).IsEmpty() ? 0 : FCString::Atoi(*CombinedMatcher.GetCaptureGroup(2));
203       Объявляет — const int32 Seconds = CombinedMatcher.GetCaptureGroup(3).IsEmpty() ? 0 : FCString::Atoi(*CombinedMatcher.GetCaptureGroup(3));
204       Записывает в ParsedTimeSpan значение FTimespan::FromHours(Hours) + FTimespan::FromMinutes(Minutes) + FTimespan::FromSeconds(Seconds)
207 Возвращает ParsedTimeSpan
```

<a id="sym-890587"></a>

## UPropertyAnimatorCoreTimeSourceBase::ActivateTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreTimeSourceBase.cpp, строка 8 · function

```
void UPropertyAnimatorCoreTimeSourceBase::ActivateTimeSource()
```

AST · строки 8–17

```
10 Если (IsTimeSourceActive())
12   Завершает вызов без значения
15 Записывает в bTimeSourceActive значение true
16 Вызывает OnTimeSourceActive()
```

<a id="sym-890588"></a>

## UPropertyAnimatorCoreTimeSourceBase::DeactivateTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreTimeSourceBase.cpp, строка 19 · function

```
void UPropertyAnimatorCoreTimeSourceBase::DeactivateTimeSource()
```

AST · строки 19–28

```
21 Если (!IsTimeSourceActive())
23   Завершает вызов без значения
26 Записывает в bTimeSourceActive значение false
27 Вызывает OnTimeSourceInactive()
```

<a id="sym-890589"></a>

## UPropertyAnimatorCoreTimeSourceBase::FetchEvaluationData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreTimeSourceBase.cpp, строка 30 · function

```
EPropertyAnimatorCoreTimeSourceResult UPropertyAnimatorCoreTimeSourceBase::FetchEvaluationData(FPropertyAnimatorCoreTimeSourceEvaluationData & OutEvaluationData)
```

AST · строки 30–47

```
32 Если (!UpdateEvaluationData(OutEvaluationData))
35   Возвращает EPropertyAnimatorCoreTimeSourceResult::Idle
38 Если (!IsFramerateAllowed(OutEvaluationData.TimeElapsed))
41   Возвращает EPropertyAnimatorCoreTimeSourceResult::Skip
44 Записывает в LastTimeElapsed значение OutEvaluationData.TimeElapsed
46 Возвращает EPropertyAnimatorCoreTimeSourceResult::Evaluate
```

<a id="sym-890590"></a>

## UPropertyAnimatorCoreTimeSourceBase::SetFrameRate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreTimeSourceBase.cpp, строка 49 · function

```
void UPropertyAnimatorCoreTimeSourceBase::SetFrameRate(float InFrameRate)
```

AST · строки 49–52

```
51 Записывает в FrameRate значение FMath::Max(UE_KINDA_SMALL_NUMBER, InFrameRate)
```

<a id="sym-890591"></a>

## UPropertyAnimatorCoreTimeSourceBase::SetUseFrameRate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreTimeSourceBase.cpp, строка 54 · function

```
void UPropertyAnimatorCoreTimeSourceBase::SetUseFrameRate(bool bInUseFrameRate)
```

Выполняет присваивание bUseFrameRate из bInUseFrameRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в bUseFrameRate значение bInUseFrameRate
```

<a id="sym-890592"></a>

## UPropertyAnimatorCoreTimeSourceBase::ImportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreTimeSourceBase.cpp, строка 59 · function

```
bool UPropertyAnimatorCoreTimeSourceBase::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 59–77

```
61 Объявляет — TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> ObjectArchive = InValue->AsMutableObject();
63 Если (!ObjectArchive)
65   Возвращает false
68 Объявляет — bool bUseFrameRateValue = bUseFrameRate;
69 Вызывает ObjectArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreTimeSourceBase, bUseFrameRate), bUseFrameRateValue)
70 Вызывает SetUseFrameRate(bUseFrameRateValue)
72 Объявляет — double FrameRateValue = FrameRate;
73 Вызывает ObjectArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreTimeSourceBase, FrameRate), FrameRateValue)
74 Вызывает SetFrameRate(FrameRateValue)
76 Возвращает true
```

<a id="sym-890593"></a>

## UPropertyAnimatorCoreTimeSourceBase::ExportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreTimeSourceBase.cpp, строка 79 · function

```
bool UPropertyAnimatorCoreTimeSourceBase::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 79–88

```
81 Объявляет — const TSharedRef<FPropertyAnimatorCorePresetObjectArchive> ObjectArchive = InPreset->GetArchiveImplementation()->CreateObject();
82 Записывает в OutValue значение ObjectArchive
84 Вызывает ObjectArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreTimeSourceBase, bUseFrameRate), bUseFrameRate)
85 Вызывает ObjectArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreTimeSourceBase, FrameRate), bUseFrameRate)
87 Возвращает true
```

<a id="sym-890594"></a>

## UPropertyAnimatorCoreTimeSourceBase::UpdateEvaluationData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreTimeSourceBase.cpp, строка 90 · function

```
bool UPropertyAnimatorCoreTimeSourceBase::UpdateEvaluationData(FPropertyAnimatorCoreTimeSourceEvaluationData & OutData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–93

```
92 Возвращает false
```

<a id="sym-890595"></a>

## UPropertyAnimatorCoreTimeSourceBase::IsFramerateAllowed

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreTimeSourceBase.cpp, строка 95 · function

```
bool UPropertyAnimatorCoreTimeSourceBase::IsFramerateAllowed(double InNewTime) const
```

AST · строки 95–98

```
97 Возвращает !bUseFrameRate || FMath::IsNearlyZero(FrameRate) || FMath::Abs(InNewTime - LastTimeElapsed) > FMath::Abs(1.f / FrameRate)
```

<a id="sym-890596"></a>

## UPropertyAnimatorCoreWorldTimeSource::UpdateEvaluationData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/TimeSources/PropertyAnimatorCoreWorldTimeSource.cpp, строка 7 · function

```
bool UPropertyAnimatorCoreWorldTimeSource::UpdateEvaluationData(FPropertyAnimatorCoreTimeSourceEvaluationData & OutData)
```

AST · строки 7–21

```
9 Объявляет — const UWorld* World = GetWorld();
11 Если (!World)
13   Возвращает false
16 Записывает в OutData.TimeElapsed значение World->GetTimeSeconds()
18 Возвращает World->IsEditorWorld() || World->IsPreviewWorld() || (World->IsGameWorld() && World->HasBegunPlay())
```

<a id="sym-890597"></a>

## UPropertyAnimatorCoreBase::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 56 · function

```
UPropertyAnimatorCoreBase::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnAnimatorUpdated,UPropertyAnimatorCoreComponent *,UPropertyAnimatorCoreBase *,EPropertyAnimatorCoreUpdateEvent)
```

Границы Ctags · строки 56–62

```
61 Возвращает OnAnimatorAddedDelegate
```

<a id="sym-890598"></a>

## UPropertyAnimatorCoreBase::OnPropertyAnimatorRemoved

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 64 · function

```
FOnAnimatorUpdated::RegistrationType & UPropertyAnimatorCoreBase::OnPropertyAnimatorRemoved()
```

Границы Ctags · строки 64–67

```
66 Возвращает OnAnimatorRemovedDelegate
```

<a id="sym-890599"></a>

## UPropertyAnimatorCoreBase::OnPropertyAnimatorRenamed

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 69 · function

```
FOnAnimatorUpdated::RegistrationType & UPropertyAnimatorCoreBase::OnPropertyAnimatorRenamed()
```

Границы Ctags · строки 69–72

```
71 Возвращает OnAnimatorRenamedDelegate
```

<a id="sym-890600"></a>

## UPropertyAnimatorCoreBase::OnPropertyAnimatorPropertyLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 74 · function

```
FOnAnimatorPropertyUpdated::RegistrationType & UPropertyAnimatorCoreBase::OnPropertyAnimatorPropertyLinked()
```

Границы Ctags · строки 74–77

```
76 Возвращает OnAnimatorPropertyLinkedDelegate
```

<a id="sym-890601"></a>

## UPropertyAnimatorCoreBase::OnPropertyAnimatorPropertyUnlinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 79 · function

```
FOnAnimatorPropertyUpdated::RegistrationType & UPropertyAnimatorCoreBase::OnPropertyAnimatorPropertyUnlinked()
```

Границы Ctags · строки 79–82

```
81 Возвращает OnAnimatorPropertyUnlinkedDelegate
```

<a id="sym-890602"></a>

## UPropertyAnimatorCoreBase::GetAnimatorEnabledPropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 85 · prototype

```
FName UPropertyAnimatorCoreBase::GetAnimatorEnabledPropertyName()
```

[Разбор связанной реализации](symbols-0890.md#sym-889958)

<a id="sym-890603"></a>

## UPropertyAnimatorCoreBase::GetLinkedPropertiesPropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 86 · prototype

```
FName UPropertyAnimatorCoreBase::GetLinkedPropertiesPropertyName()
```

[Разбор связанной реализации](symbols-0890.md#sym-889959)

<a id="sym-890604"></a>

## UPropertyAnimatorCoreBase::UPropertyAnimatorCoreBase

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 89 · prototype

```
UPropertyAnimatorCoreBase::UPropertyAnimatorCoreBase()
```

[Разбор связанной реализации](symbols-0890.md#sym-889960)

<a id="sym-890605"></a>

## UPropertyAnimatorCoreBase::GetAnimatorActor

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 91 · prototype

```
AActor * UPropertyAnimatorCoreBase::GetAnimatorActor() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889978)

<a id="sym-890606"></a>

## UPropertyAnimatorCoreBase::GetAnimatorComponent

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 93 · prototype

```
UPropertyAnimatorCoreComponent * UPropertyAnimatorCoreBase::GetAnimatorComponent() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889961)

<a id="sym-890607"></a>

## UPropertyAnimatorCoreBase::SetAnimatorEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 96 · prototype

```
void UPropertyAnimatorCoreBase::SetAnimatorEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0890.md#sym-889979)

Комментарий исходника

```
Set the state of this animator
```

<a id="sym-890608"></a>

## UPropertyAnimatorCoreBase::GetAnimatorEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 97 · function

```
bool UPropertyAnimatorCoreBase::GetAnimatorEnabled() const
```

AST · строки 97–100

```
99 Возвращает bAnimatorEnabled
```

<a id="sym-890609"></a>

## UPropertyAnimatorCoreBase::SetOverrideTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 102 · prototype

```
void UPropertyAnimatorCoreBase::SetOverrideTimeSource(bool bInOverride)
```

[Разбор связанной реализации](symbols-0890.md#sym-889980)

<a id="sym-890610"></a>

## UPropertyAnimatorCoreBase::GetOverrideTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 103 · function

```
bool UPropertyAnimatorCoreBase::GetOverrideTimeSource() const
```

AST · строки 103–106

```
105 Возвращает bOverrideTimeSource
```

<a id="sym-890611"></a>

## UPropertyAnimatorCoreBase::SetTimeSourceName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 109 · prototype

```
void UPropertyAnimatorCoreBase::SetTimeSourceName(FName InTimeSourceName)
```

[Разбор связанной реализации](symbols-0890.md#sym-889981)

Комментарий исходника

```
Set the time source name to use
```

<a id="sym-890612"></a>

## UPropertyAnimatorCoreBase::GetTimeSourceName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 110 · function

```
FName UPropertyAnimatorCoreBase::GetTimeSourceName() const
```

AST · строки 110–113

```
112 Возвращает TimeSourceName
```

<a id="sym-890613"></a>

## UPropertyAnimatorCoreBase::GetActiveTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 116 · prototype

```
UPropertyAnimatorCoreTimeSourceBase * UPropertyAnimatorCoreBase::GetActiveTimeSource() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890009)

Комментарий исходника

```
Get the active time source
```

<a id="sym-890614"></a>

## UPropertyAnimatorCoreBase::SetAnimatorDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 119 · prototype

```
void UPropertyAnimatorCoreBase::SetAnimatorDisplayName(FName InName)
```

[Разбор связанной реализации](symbols-0891.md#sym-890010)

Комментарий исходника

```
Set the display name of this animator
```

<a id="sym-890615"></a>

## UPropertyAnimatorCoreBase::GetAnimatorDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 121 · function

```
FName UPropertyAnimatorCoreBase::GetAnimatorDisplayName() const
```

AST · строки 121–124

```
123 Возвращает AnimatorDisplayName
```

<a id="sym-890616"></a>

## UPropertyAnimatorCoreBase::GetAnimatorMetadata

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 127 · prototype

```
TSharedRef<const FPropertyAnimatorCoreMetadata> UPropertyAnimatorCoreBase::GetAnimatorMetadata() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889982)

Комментарий исходника

```
Gets the animator metadata
```

<a id="sym-890617"></a>

## UPropertyAnimatorCoreBase::GetLinkedProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 130 · prototype

```
TSet<FPropertyAnimatorCoreData> UPropertyAnimatorCoreBase::GetLinkedProperties() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890011)

Комментарий исходника

```
Get all linked properties within this animator
```

<a id="sym-890618"></a>

## UPropertyAnimatorCoreBase::GetLinkedPropertiesCount

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 133 · prototype

```
int32 UPropertyAnimatorCoreBase::GetLinkedPropertiesCount() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890012)

Комментарий исходника

```
Get linked properties count within this animator
```

<a id="sym-890619"></a>

## UPropertyAnimatorCoreBase::LinkProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 136 · prototype

```
UPropertyAnimatorCoreContext * UPropertyAnimatorCoreBase::LinkProperty(const FPropertyAnimatorCoreData & InLinkProperty)
```

[Разбор связанной реализации](symbols-0891.md#sym-890013)

Комментарий исходника

```
Link property to this Animator to be able to drive it
```

<a id="sym-890620"></a>

## UPropertyAnimatorCoreBase::UnlinkProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 139 · prototype

```
bool UPropertyAnimatorCoreBase::UnlinkProperty(const FPropertyAnimatorCoreData & InUnlinkProperty)
```

[Разбор связанной реализации](symbols-0891.md#sym-890014)

Комментарий исходника

```
Unlink property from this Animator
```

<a id="sym-890621"></a>

## UPropertyAnimatorCoreBase::IsPropertyLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 142 · prototype

```
bool UPropertyAnimatorCoreBase::IsPropertyLinked(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890015)

Комментарий исходника

```
Checks if this Animator is controlling this property
```

<a id="sym-890622"></a>

## UPropertyAnimatorCoreBase::IsPropertiesLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 145 · prototype

```
bool UPropertyAnimatorCoreBase::IsPropertiesLinked(const TSet<FPropertyAnimatorCoreData> & InProperties) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890017)

Комментарий исходника

```
Checks if this animator is controlling all properties
```

<a id="sym-890623"></a>

## UPropertyAnimatorCoreBase::GetInnerPropertiesLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 148 · prototype

```
TSet<FPropertyAnimatorCoreData> UPropertyAnimatorCoreBase::GetInnerPropertiesLinked(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890018)

Комментарий исходника

```
Returns all inner properties that are controlled by this Animator linked to member property
```

<a id="sym-890624"></a>

## UPropertyAnimatorCoreBase::GetPropertiesSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 154 · prototype

```
bool UPropertyAnimatorCoreBase::GetPropertiesSupported(const FPropertyAnimatorCoreData & InPropertyData,TSet<FPropertyAnimatorCoreData> & OutProperties,uint8 InSearchDepth=1,EPropertyAnimatorPropertySupport InSupportExpected=EPropertyAnimatorPropertySupport::All) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889983)

Комментарий исходника

```
Checks recursively for properties that are supported by this Animator, calls IsPropertySupported to check
Stops when the InSearchDepth has been reached otherwise continues to gather supported properties
```

<a id="sym-890625"></a>

## UPropertyAnimatorCoreBase::GetPropertySupport

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 157 · prototype

```
EPropertyAnimatorPropertySupport UPropertyAnimatorCoreBase::GetPropertySupport(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889985)

Комментарий исходника

```
Retrieves the support level of a property
```

<a id="sym-890626"></a>

## UPropertyAnimatorCoreBase::HasPropertySupport

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 160 · prototype

```
bool UPropertyAnimatorCoreBase::HasPropertySupport(const FPropertyAnimatorCoreData & InPropertyData,EPropertyAnimatorPropertySupport InSupportExpected=EPropertyAnimatorPropertySupport::All) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889986)

Комментарий исходника

```
Checks if a property support is available
```

<a id="sym-890627"></a>

## UPropertyAnimatorCoreBase::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 163 · function

```
EPropertyAnimatorPropertySupport UPropertyAnimatorCoreBase::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 163–166

```
165 Возвращает EPropertyAnimatorPropertySupport::None
```

<a id="sym-890628"></a>

## UPropertyAnimatorCoreBase::IsTimeSourceSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 169 · function

```
bool UPropertyAnimatorCoreBase::IsTimeSourceSupported(UPropertyAnimatorCoreTimeSourceBase * InTimeSource) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–172

```
171 Возвращает true
```

<a id="sym-890629"></a>

## UPropertyAnimatorCoreBase::GetLinkedPropertyContext

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 175 · prototype

```
UPropertyAnimatorCoreContext * UPropertyAnimatorCoreBase::GetLinkedPropertyContext(const FPropertyAnimatorCoreData & InProperty) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889964)

Комментарий исходника

```
Get the context for the linked property
```

<a id="sym-890630"></a>

## UPropertyAnimatorCoreBase::GetLinkedPropertiesContext

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 177 · function

```
TConstArrayView<UPropertyAnimatorCoreContext * > UPropertyAnimatorCoreBase::GetLinkedPropertiesContext() const
```

AST · строки 177–180

```
179 Возвращает LinkedProperties
```

<a id="sym-890631"></a>

## UPropertyAnimatorCoreBase::GetLinkedPropertyContext

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 185 · function

```
InContextClass * UPropertyAnimatorCoreBase::GetLinkedPropertyContext(const FPropertyAnimatorCoreData & InProperty) const
```

AST · строки 185–188

```
187 Возвращает Cast<InContextClass>(GetLinkedPropertyContext(InProperty))
```

<a id="sym-890632"></a>

## UPropertyAnimatorCoreBase::ForEachLinkedProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 193 · function

```
bool UPropertyAnimatorCoreBase::ForEachLinkedProperty(TFunctionRef<bool (InContextClass *,const FPropertyAnimatorCoreData &)> InFunction,bool bInResolve=true) const
```

AST · строки 193–225

```
195 Перебор — for (const TObjectPtr<UPropertyAnimatorCoreContext>& LinkedProperty : LinkedProperties)
197   Если (InContextClass* PropertyContext = Cast<InContextClass>(LinkedProperty.Get()))
199     Если (bInResolve)
201       Перебор — for (const FPropertyAnimatorCoreData& ResolvedPropertyData : PropertyContext->ResolveProperty(false))
203         Если (!ResolvedPropertyData.IsResolved())
205           Переходит к следующей итерации — continue;
208         Если (!InFunction(PropertyContext, ResolvedPropertyData))
210           Возвращает false
214     Иначе
216       Если (!InFunction(PropertyContext, LinkedProperty->GetAnimatedProperty()))
218         Возвращает false
224 Возвращает true
```

<a id="sym-890633"></a>

## UPropertyAnimatorCoreBase::ImportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 228 · prototype

```
bool UPropertyAnimatorCoreBase::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0890.md#sym-889976)

Комментарий исходника

```
~ Begin IPropertyAnimatorCorePresetable
```

<a id="sym-890634"></a>

## UPropertyAnimatorCoreBase::ExportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 229 · prototype

```
bool UPropertyAnimatorCoreBase::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889977)

<a id="sym-890635"></a>

## UPropertyAnimatorCoreBase::PostCDOContruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 234 · prototype

```
void UPropertyAnimatorCoreBase::PostCDOContruct()
```

[Разбор связанной реализации](symbols-0890.md#sym-889966)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-890636"></a>

## UPropertyAnimatorCoreBase::BeginDestroy

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 235 · prototype

```
void UPropertyAnimatorCoreBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-0890.md#sym-889967)

<a id="sym-890637"></a>

## UPropertyAnimatorCoreBase::PostLoad

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 236 · prototype

```
void UPropertyAnimatorCoreBase::PostLoad()
```

[Разбор связанной реализации](symbols-0890.md#sym-889968)

<a id="sym-890638"></a>

## UPropertyAnimatorCoreBase::PostEditImport

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 237 · prototype

```
void UPropertyAnimatorCoreBase::PostEditImport()
```

[Разбор связанной реализации](symbols-0890.md#sym-889969)

<a id="sym-890639"></a>

## UPropertyAnimatorCoreBase::PreDuplicate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 238 · prototype

```
void UPropertyAnimatorCoreBase::PreDuplicate(FObjectDuplicationParameters & InDupParams)
```

[Разбор связанной реализации](symbols-0890.md#sym-889970)

<a id="sym-890640"></a>

## UPropertyAnimatorCoreBase::PostDuplicate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 239 · prototype

```
void UPropertyAnimatorCoreBase::PostDuplicate(EDuplicateMode::Type InDuplicateMode)
```

[Разбор связанной реализации](symbols-0890.md#sym-889971)

<a id="sym-890641"></a>

## UPropertyAnimatorCoreBase::PreEditUndo

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 241 · prototype

```
void UPropertyAnimatorCoreBase::PreEditUndo()
```

[Разбор связанной реализации](symbols-0890.md#sym-889972)

<a id="sym-890642"></a>

## UPropertyAnimatorCoreBase::PostEditUndo

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 242 · prototype

```
void UPropertyAnimatorCoreBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-0890.md#sym-889973)

<a id="sym-890643"></a>

## UPropertyAnimatorCoreBase::PreEditChange

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 243 · prototype

```
void UPropertyAnimatorCoreBase::PreEditChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0890.md#sym-889974)

<a id="sym-890644"></a>

## UPropertyAnimatorCoreBase::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 244 · prototype

```
void UPropertyAnimatorCoreBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889975)

<a id="sym-890645"></a>

## UPropertyAnimatorCoreBase::UpdateAnimatorDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 249 · prototype

```
void UPropertyAnimatorCoreBase::UpdateAnimatorDisplayName()
```

[Разбор связанной реализации](symbols-0890.md#sym-889962)

Комментарий исходника

```
Update display name based on linked properties
```

<a id="sym-890646"></a>

## UPropertyAnimatorCoreBase::EvaluateEachLinkedProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 252 · function

```
void UPropertyAnimatorCoreBase::EvaluateEachLinkedProperty(TFunctionRef<bool (UPropertyAnimatorCoreContext *,const FPropertyAnimatorCoreData &,FInstancedPropertyBag &,int32 InRangeIndex,int32 InRangeMax)> InFunction)
```

AST с фрагментами · строки 252–289

```
261 Вызывает checkf(bEvaluatingProperties, TEXT("EvaluateEachLinkedProperty can only be called in EvaluateProperties"))
263 Перебор — for (const TObjectPtr<UPropertyAnimatorCoreContext>& LinkedProperty : LinkedProperties)
265   Объявляет — UPropertyAnimatorCoreContext* PropertyContext = LinkedProperty.Get();
267   Если (!PropertyContext || !PropertyContext->IsAnimated())
269     Переходит к следующей итерации — continue;
272   Объявляет — const TArray<FPropertyAnimatorCoreData> ResolvedProperties = PropertyContext->ResolveProperty(/** ForEvaluation */true);
274   Цикл — for (int32 Index = 0; Index < ResolvedProperties.Num(); Index++)
276     Объявляет — const FPropertyAnimatorCoreData& ResolvedPropertyData = ResolvedProperties[Index];
278     Если (!ResolvedPropertyData.IsResolved())
280       Переходит к следующей итерации — continue;
283     Если (InFunction(PropertyContext, ResolvedPropertyData, EvaluatedPropertyValues, Index, ResolvedProperties.Num() - 1))
285       Вызывает PropertyContext->CommitEvaluationResult(ResolvedPropertyData, EvaluatedPropertyValues)
```

<a id="sym-890647"></a>

## UPropertyAnimatorCoreBase::OnAnimatorDisplayNameChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 291 · function

```
void UPropertyAnimatorCoreBase::OnAnimatorDisplayNameChanged()
```

AST · строки 291–291

```
291 Пустое тело функции.
```

<a id="sym-890648"></a>

## UPropertyAnimatorCoreBase::OnAnimatorAdded

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 293 · prototype

```
void UPropertyAnimatorCoreBase::OnAnimatorAdded(EPropertyAnimatorCoreUpdateEvent InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889987)

<a id="sym-890649"></a>

## UPropertyAnimatorCoreBase::OnAnimatorRemoved

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 294 · prototype

```
void UPropertyAnimatorCoreBase::OnAnimatorRemoved(EPropertyAnimatorCoreUpdateEvent InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889988)

<a id="sym-890650"></a>

## UPropertyAnimatorCoreBase::OnAnimatorEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 296 · prototype

```
void UPropertyAnimatorCoreBase::OnAnimatorEnabled(EPropertyAnimatorCoreUpdateEvent InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889989)

<a id="sym-890651"></a>

## UPropertyAnimatorCoreBase::OnAnimatorDisabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 297 · prototype

```
void UPropertyAnimatorCoreBase::OnAnimatorDisabled(EPropertyAnimatorCoreUpdateEvent InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889990)

<a id="sym-890652"></a>

## UPropertyAnimatorCoreBase::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 299 · function

```
void UPropertyAnimatorCoreBase::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

AST · строки 299–299

```
299 Пустое тело функции.
```

<a id="sym-890653"></a>

## UPropertyAnimatorCoreBase::OnTimeSourceChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 301 · function

```
void UPropertyAnimatorCoreBase::OnTimeSourceChanged()
```

AST · строки 301–301

```
301 Пустое тело функции.
```

<a id="sym-890654"></a>

## UPropertyAnimatorCoreBase::GetPropertyContextClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 304 · prototype

```
TSubclassOf<UPropertyAnimatorCoreContext> UPropertyAnimatorCoreBase::GetPropertyContextClass(const FPropertyAnimatorCoreData & InProperty)
```

[Разбор связанной реализации](symbols-0890.md#sym-889991)

Комментарий исходника

```
Returns the property context class to use
```

<a id="sym-890655"></a>

## UPropertyAnimatorCoreBase::OnPropertyLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 306 · function

```
void UPropertyAnimatorCoreBase::OnPropertyLinked(UPropertyAnimatorCoreContext * InLinkedProperty,EPropertyAnimatorPropertySupport InSupport)
```

AST · строки 306–306

```
306 Пустое тело функции.
```

<a id="sym-890656"></a>

## UPropertyAnimatorCoreBase::OnPropertyUnlinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 307 · function

```
void UPropertyAnimatorCoreBase::OnPropertyUnlinked(UPropertyAnimatorCoreContext * InUnlinkedProperty)
```

AST · строки 307–307

```
307 Пустое тело функции.
```

<a id="sym-890657"></a>

## UPropertyAnimatorCoreBase::EvaluateProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 310 · function

```
void UPropertyAnimatorCoreBase::EvaluateProperties(FInstancedPropertyBag & InParameters)
```

AST · строки 310–310

```
310 Пустое тело функции.
```

<a id="sym-890658"></a>

## UPropertyAnimatorCoreBase::RestoreProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 329 · prototype

```
void UPropertyAnimatorCoreBase::RestoreProperties()
```

[Разбор связанной реализации](symbols-0891.md#sym-890003)

Комментарий исходника

```
Restore modified properties to original state
```

<a id="sym-890659"></a>

## UPropertyAnimatorCoreBase::SaveProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 332 · prototype

```
void UPropertyAnimatorCoreBase::SaveProperties()
```

[Разбор связанной реализации](symbols-0891.md#sym-890005)

Комментарий исходника

```
Allocate and saves properties in the property bag
```

<a id="sym-890660"></a>

## UPropertyAnimatorCoreBase::EvaluateAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 335 · prototype

```
void UPropertyAnimatorCoreBase::EvaluateAnimator(FInstancedPropertyBag & InParameters)
```

[Разбор связанной реализации](symbols-0890.md#sym-889998)

Комментарий исходника

```
Called by the component to evaluate this animator
```

<a id="sym-890661"></a>

## UPropertyAnimatorCoreBase::OnObjectReplaced

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 337 · prototype

```
void UPropertyAnimatorCoreBase::OnObjectReplaced(const TMap<UObject *,UObject * > & InReplacementMap)
```

[Разбор связанной реализации](symbols-0890.md#sym-889999)

<a id="sym-890662"></a>

## UPropertyAnimatorCoreBase::OnPreSaveWorld

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 341 · prototype

```
void UPropertyAnimatorCoreBase::OnPreSaveWorld(UWorld * InWorld,FObjectPreSaveContext InContext)
```

[Разбор связанной реализации](symbols-0891.md#sym-890001)

Комментарий исходника

```
Needed to restore properties and stop animation before world is saved
```

<a id="sym-890663"></a>

## UPropertyAnimatorCoreBase::OnPreBeginPIE

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 344 · prototype

```
void UPropertyAnimatorCoreBase::OnPreBeginPIE(bool bInSimulating)
```

[Разбор связанной реализации](symbols-0891.md#sym-890002)

Комментарий исходника

```
Needed to restore properties and reset animation before PIE is started
```

<a id="sym-890664"></a>

## UPropertyAnimatorCoreBase::OnAnimatorEnabledChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 347 · prototype

```
void UPropertyAnimatorCoreBase::OnAnimatorEnabledChanged(EPropertyAnimatorCoreUpdateEvent InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889992)

<a id="sym-890665"></a>

## UPropertyAnimatorCoreBase::CleanLinkedProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 349 · prototype

```
void UPropertyAnimatorCoreBase::CleanLinkedProperties()
```

[Разбор связанной реализации](symbols-0890.md#sym-889993)

<a id="sym-890666"></a>

## UPropertyAnimatorCoreBase::OnTimeSourceNameChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 351 · prototype

```
void UPropertyAnimatorCoreBase::OnTimeSourceNameChanged()
```

[Разбор связанной реализации](symbols-0890.md#sym-889994)

<a id="sym-890667"></a>

## UPropertyAnimatorCoreBase::OnTimeSourceEnterIdleState

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 354 · prototype

```
void UPropertyAnimatorCoreBase::OnTimeSourceEnterIdleState()
```

[Разбор связанной реализации](symbols-0890.md#sym-889995)

Комментарий исходника

```
Called when time source enters idle/invalid state
```

<a id="sym-890668"></a>

## UPropertyAnimatorCoreBase::ResolvePropertiesOwner

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 357 · prototype

```
void UPropertyAnimatorCoreBase::ResolvePropertiesOwner(AActor * InNewOwner=nullptr)
```

[Разбор связанной реализации](symbols-0890.md#sym-889996)

Комментарий исходника

```
Called after an action that causes the owner to change
```

<a id="sym-890669"></a>

## UPropertyAnimatorCoreBase::FindOrAddTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 359 · prototype

```
UPropertyAnimatorCoreTimeSourceBase * UPropertyAnimatorCoreBase::FindOrAddTimeSource(FName InTimeSourceName)
```

[Разбор связанной реализации](symbols-0891.md#sym-890008)

<a id="sym-890670"></a>

## UPropertyAnimatorCoreBase::GetTimeSourceNames

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Animators/PropertyAnimatorCoreBase.h, строка 362 · prototype

```
TArray<FName> UPropertyAnimatorCoreBase::GetTimeSourceNames() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890007)

<a id="sym-890671"></a>

## UPropertyAnimatorCoreComponent::FindOrAdd

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 19 · prototype

```
UPropertyAnimatorCoreComponent * UPropertyAnimatorCoreComponent::FindOrAdd(AActor * InActor)
```

[Разбор связанной реализации](symbols-0891.md#sym-890030)

Комментарий исходника

```
Create an instance of this component class and adds it to an actor
```

<a id="sym-890672"></a>

## UPropertyAnimatorCoreComponent::GetAnimatorsEnabledPropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 22 · prototype

```
FName UPropertyAnimatorCoreComponent::GetAnimatorsEnabledPropertyName()
```

[Разбор связанной реализации](symbols-0891.md#sym-890039)

<a id="sym-890673"></a>

## UPropertyAnimatorCoreComponent::GetPropertyAnimatorsPropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 23 · prototype

```
FName UPropertyAnimatorCoreComponent::GetPropertyAnimatorsPropertyName()
```

[Разбор связанной реализации](symbols-0891.md#sym-890040)

<a id="sym-890674"></a>

## UPropertyAnimatorCoreComponent::UPropertyAnimatorCoreComponent

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 26 · prototype

```
UPropertyAnimatorCoreComponent::UPropertyAnimatorCoreComponent()
```

[Разбор связанной реализации](symbols-0891.md#sym-890031)

<a id="sym-890675"></a>

## UPropertyAnimatorCoreComponent::SetAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 28 · prototype

```
void UPropertyAnimatorCoreComponent::SetAnimators(const TArray<TObjectPtr<UPropertyAnimatorCoreBase>> & InAnimators)
```

[Разбор связанной реализации](symbols-0891.md#sym-890045)

<a id="sym-890676"></a>

## UPropertyAnimatorCoreComponent::GetAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 29 · function

```
TConstArrayView<TObjectPtr<UPropertyAnimatorCoreBase>> UPropertyAnimatorCoreComponent::GetAnimators() const
```

AST · строки 29–32

```
31 Возвращает PropertyAnimators
```

<a id="sym-890677"></a>

## UPropertyAnimatorCoreComponent::GetAnimatorsCount

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 34 · function

```
int32 UPropertyAnimatorCoreComponent::GetAnimatorsCount() const
```

Возвращает результат PropertyAnimators.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает PropertyAnimators.Num()
```

<a id="sym-890678"></a>

## UPropertyAnimatorCoreComponent::SetAnimatorsEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 40 · prototype

```
void UPropertyAnimatorCoreComponent::SetAnimatorsEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0891.md#sym-890032)

Комментарий исходника

```
Set the state of all animators in this component
```

<a id="sym-890679"></a>

## UPropertyAnimatorCoreComponent::GetAnimatorsEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 41 · function

```
bool UPropertyAnimatorCoreComponent::GetAnimatorsEnabled() const
```

AST · строки 41–44

```
43 Возвращает bAnimatorsEnabled
```

<a id="sym-890680"></a>

## UPropertyAnimatorCoreComponent::SetAnimatorsMagnitude

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 47 · prototype

```
void UPropertyAnimatorCoreComponent::SetAnimatorsMagnitude(float InMagnitude)
```

[Разбор связанной реализации](symbols-0891.md#sym-890033)

Комментарий исходника

```
Set the magnitude for all animators in this component
```

<a id="sym-890681"></a>

## UPropertyAnimatorCoreComponent::GetAnimatorsMagnitude

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 48 · function

```
float UPropertyAnimatorCoreComponent::GetAnimatorsMagnitude() const
```

AST · строки 48–51

```
50 Возвращает AnimatorsMagnitude
```

<a id="sym-890682"></a>

## UPropertyAnimatorCoreComponent::SetAnimatorsTimeSourceName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 53 · prototype

```
void UPropertyAnimatorCoreComponent::SetAnimatorsTimeSourceName(FName InTimeSourceName)
```

[Разбор связанной реализации](symbols-0891.md#sym-890046)

<a id="sym-890683"></a>

## UPropertyAnimatorCoreComponent::GetAnimatorsTimeSourceName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 54 · function

```
FName UPropertyAnimatorCoreComponent::GetAnimatorsTimeSourceName() const
```

AST · строки 54–57

```
56 Возвращает AnimatorsTimeSourceName
```

<a id="sym-890684"></a>

## UPropertyAnimatorCoreComponent::GetAnimatorsActiveTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 59 · function

```
UPropertyAnimatorCoreTimeSourceBase * UPropertyAnimatorCoreComponent::GetAnimatorsActiveTimeSource() const
```

AST · строки 59–62

```
61 Возвращает ActiveAnimatorsTimeSource
```

<a id="sym-890685"></a>

## UPropertyAnimatorCoreComponent::ForEachAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 65 · prototype

```
void UPropertyAnimatorCoreComponent::ForEachAnimator(TFunctionRef<bool (UPropertyAnimatorCoreBase *)> InFunction) const
```

Комментарий исходника

```
Process a function for each controller, stops when false is returned otherwise continue until the end
```

<a id="sym-890686"></a>

## UPropertyAnimatorCoreComponent::ShouldAnimate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 68 · prototype

```
bool UPropertyAnimatorCoreComponent::ShouldAnimate() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890027)

Комментарий исходника

```
Checks if this component animators should be active
```

<a id="sym-890687"></a>

## UPropertyAnimatorCoreComponent::GetAnimatorName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 71 · prototype

```
FName UPropertyAnimatorCoreComponent::GetAnimatorName(const UPropertyAnimatorCoreBase * InAnimator)
```

[Разбор связанной реализации](symbols-0891.md#sym-890028)

<a id="sym-890688"></a>

## UPropertyAnimatorCoreComponent::OnComponentCreated

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 74 · prototype

```
void UPropertyAnimatorCoreComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0891.md#sym-890029)

Комментарий исходника

```
~ Begin UActorComponent
```

<a id="sym-890689"></a>

## UPropertyAnimatorCoreComponent::OnComponentDestroyed

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 75 · prototype

```
void UPropertyAnimatorCoreComponent::OnComponentDestroyed(bool bInDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0891.md#sym-890034)

<a id="sym-890690"></a>

## UPropertyAnimatorCoreComponent::TickComponent

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 76 · prototype

```
void UPropertyAnimatorCoreComponent::TickComponent(float InDeltaTime,ELevelTick InTickType,FActorComponentTickFunction * InTickFunction)
```

[Разбор связанной реализации](symbols-0891.md#sym-890035)

<a id="sym-890691"></a>

## UPropertyAnimatorCoreComponent::PostLoad

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 80 · prototype

```
void UPropertyAnimatorCoreComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0891.md#sym-890036)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-890692"></a>

## UPropertyAnimatorCoreComponent::PostEditImport

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 81 · prototype

```
void UPropertyAnimatorCoreComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0891.md#sym-890037)

<a id="sym-890693"></a>

## UPropertyAnimatorCoreComponent::PostDuplicate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 82 · prototype

```
void UPropertyAnimatorCoreComponent::PostDuplicate(EDuplicateMode::Type InMode)
```

[Разбор связанной реализации](symbols-0891.md#sym-890038)

<a id="sym-890694"></a>

## UPropertyAnimatorCoreComponent::PreEditUndo

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 84 · prototype

```
void UPropertyAnimatorCoreComponent::PreEditUndo()
```

[Разбор связанной реализации](symbols-0891.md#sym-890041)

<a id="sym-890695"></a>

## UPropertyAnimatorCoreComponent::PostEditUndo

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 85 · prototype

```
void UPropertyAnimatorCoreComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0891.md#sym-890042)

<a id="sym-890696"></a>

## UPropertyAnimatorCoreComponent::PreEditChange

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 86 · prototype

```
void UPropertyAnimatorCoreComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0891.md#sym-890043)

<a id="sym-890697"></a>

## UPropertyAnimatorCoreComponent::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 87 · prototype

```
void UPropertyAnimatorCoreComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0891.md#sym-890044)

<a id="sym-890698"></a>

## UPropertyAnimatorCoreComponent::AddAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 93 · function

```
InAnimatorClass * UPropertyAnimatorCoreComponent::AddAnimator()
```

AST · строки 93–97

```
95 Объявляет — const UClass* AnimatorClass = InAnimatorClass::StaticClass();
96 Возвращает Cast<InAnimatorClass>(AddAnimator(AnimatorClass))
```

<a id="sym-890699"></a>

## UPropertyAnimatorCoreComponent::AddAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 100 · prototype

```
UPropertyAnimatorCoreBase * UPropertyAnimatorCoreComponent::AddAnimator(const UClass * InAnimatorClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890019)

Комментарий исходника

```
Adds a new animator of that class
```

<a id="sym-890700"></a>

## UPropertyAnimatorCoreComponent::CloneAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 103 · prototype

```
UPropertyAnimatorCoreBase * UPropertyAnimatorCoreComponent::CloneAnimator(UPropertyAnimatorCoreBase * InAnimator)
```

[Разбор связанной реализации](symbols-0891.md#sym-890020)

Комментарий исходника

```
Clones an existing animator
```

<a id="sym-890701"></a>

## UPropertyAnimatorCoreComponent::RemoveAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 106 · prototype

```
bool UPropertyAnimatorCoreComponent::RemoveAnimator(UPropertyAnimatorCoreBase * InAnimator)
```

[Разбор связанной реализации](symbols-0891.md#sym-890021)

Комментарий исходника

```
Removes an existing animator
```

<a id="sym-890702"></a>

## UPropertyAnimatorCoreComponent::OnAnimatorsSetEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 109 · prototype

```
void UPropertyAnimatorCoreComponent::OnAnimatorsSetEnabled(const UWorld * InWorld,bool bInEnabled,bool bInTransact)
```

[Разбор связанной реализации](symbols-0891.md#sym-890022)

Комментарий исходника

```
Change global state for animators
```

<a id="sym-890703"></a>

## UPropertyAnimatorCoreComponent::OnAnimatorsChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 112 · prototype

```
void UPropertyAnimatorCoreComponent::OnAnimatorsChanged(EPropertyAnimatorCoreUpdateEvent InType)
```

[Разбор связанной реализации](symbols-0891.md#sym-890023)

Комментарий исходника

```
Callback when PropertyAnimators changed
```

<a id="sym-890704"></a>

## UPropertyAnimatorCoreComponent::OnAnimatorsEnabledChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 115 · prototype

```
void UPropertyAnimatorCoreComponent::OnAnimatorsEnabledChanged(EPropertyAnimatorCoreUpdateEvent InType)
```

[Разбор связанной реализации](symbols-0891.md#sym-890024)

Комментарий исходника

```
Callback when global enabled state is changed
```

<a id="sym-890705"></a>

## UPropertyAnimatorCoreComponent::OnTimeSourceNameChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 118 · prototype

```
void UPropertyAnimatorCoreComponent::OnTimeSourceNameChanged()
```

[Разбор связанной реализации](symbols-0891.md#sym-890025)

Комментарий исходника

```
Callback when global time source name is changed
```

<a id="sym-890706"></a>

## UPropertyAnimatorCoreComponent::EvaluateAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 121 · prototype

```
bool UPropertyAnimatorCoreComponent::EvaluateAnimators()
```

[Разбор связанной реализации](symbols-0891.md#sym-890048)

Комментарий исходника

```
Evaluate only specified animators
```

<a id="sym-890707"></a>

## UPropertyAnimatorCoreComponent::FindOrAddTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 124 · prototype

```
UPropertyAnimatorCoreTimeSourceBase * UPropertyAnimatorCoreComponent::FindOrAddTimeSource(FName InTimeSourceName)
```

[Разбор связанной реализации](symbols-0891.md#sym-890026)

Комментарий исходника

```
Finds a cached time source with this name or creates a new one
```

<a id="sym-890708"></a>

## UPropertyAnimatorCoreComponent::GetTimeSourceNames

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Components/PropertyAnimatorCoreComponent.h, строка 127 · prototype

```
TArray<FName> UPropertyAnimatorCoreComponent::GetTimeSourceNames() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890049)

<a id="sym-890709"></a>

## UPropertyAnimatorCoreAnimatorPreset::IsPresetApplied

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCoreAnimatorPreset.h, строка 22 · prototype

```
bool UPropertyAnimatorCoreAnimatorPreset::IsPresetApplied(const UPropertyAnimatorCoreBase * InAnimator) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890050)

Комментарий исходника

```
~ Begin UPropertyAnimatorCorePresetBase
```

<a id="sym-890710"></a>

## UPropertyAnimatorCoreAnimatorPreset::IsPresetSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCoreAnimatorPreset.h, строка 23 · prototype

```
bool UPropertyAnimatorCoreAnimatorPreset::IsPresetSupported(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890051)

<a id="sym-890711"></a>

## UPropertyAnimatorCoreAnimatorPreset::ApplyPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCoreAnimatorPreset.h, строка 24 · prototype

```
bool UPropertyAnimatorCoreAnimatorPreset::ApplyPreset(UPropertyAnimatorCoreBase * InAnimator)
```

[Разбор связанной реализации](symbols-0891.md#sym-890052)

<a id="sym-890712"></a>

## UPropertyAnimatorCoreAnimatorPreset::UnapplyPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCoreAnimatorPreset.h, строка 25 · prototype

```
bool UPropertyAnimatorCoreAnimatorPreset::UnapplyPreset(UPropertyAnimatorCoreBase * InAnimator)
```

[Разбор связанной реализации](symbols-0891.md#sym-890053)

<a id="sym-890713"></a>

## UPropertyAnimatorCoreAnimatorPreset::CreatePreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCoreAnimatorPreset.h, строка 26 · prototype

```
void UPropertyAnimatorCoreAnimatorPreset::CreatePreset(FName InName,const TArray<IPropertyAnimatorCorePresetable * > & InPresetableItem)
```

[Разбор связанной реализации](symbols-0891.md#sym-890054)

<a id="sym-890714"></a>

## UPropertyAnimatorCoreAnimatorPreset::LoadPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCoreAnimatorPreset.h, строка 27 · prototype

```
bool UPropertyAnimatorCoreAnimatorPreset::LoadPreset()
```

[Разбор связанной реализации](symbols-0891.md#sym-890055)

<a id="sym-890715"></a>

## UPropertyAnimatorCoreAnimatorPreset::GetAnimatorTemplate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCoreAnimatorPreset.h, строка 30 · prototype

```
UPropertyAnimatorCoreBase * UPropertyAnimatorCoreAnimatorPreset::GetAnimatorTemplate() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890056)

<a id="sym-890716"></a>

## FPropertyAnimatorCorePresetArchiveImplementation::~FPropertyAnimatorCorePresetArchiveImplementation

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 28 · prototype

```
FPropertyAnimatorCorePresetArchiveImplementation::~FPropertyAnimatorCorePresetArchiveImplementation()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-890717"></a>

## FPropertyAnimatorCorePresetArchiveImplementation::CreateObject

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 30 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetObjectArchive> FPropertyAnimatorCorePresetArchiveImplementation::CreateObject()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890718"></a>

## FPropertyAnimatorCorePresetArchiveImplementation::CreateArray

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 31 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetArrayArchive> FPropertyAnimatorCorePresetArchiveImplementation::CreateArray()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890719"></a>

## FPropertyAnimatorCorePresetArchiveImplementation::CreateValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 32 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetArchiveImplementation::CreateValue(bool bInValue)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890720"></a>

## FPropertyAnimatorCorePresetArchiveImplementation::CreateValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 33 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetArchiveImplementation::CreateValue(uint64 InValue)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890721"></a>

## FPropertyAnimatorCorePresetArchiveImplementation::CreateValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 34 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetArchiveImplementation::CreateValue(int64 InValue)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890722"></a>

## FPropertyAnimatorCorePresetArchiveImplementation::CreateValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 35 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetArchiveImplementation::CreateValue(double InValue)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890723"></a>

## FPropertyAnimatorCorePresetArchiveImplementation::CreateValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 36 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetArchiveImplementation::CreateValue(const FString & InValue)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890724"></a>

## FPropertyAnimatorCorePresetArchiveImplementation::GetImplementationType

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 37 · prototype

```
FName FPropertyAnimatorCorePresetArchiveImplementation::GetImplementationType() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890725"></a>

## FPropertyAnimatorCorePresetArchive::~FPropertyAnimatorCorePresetArchive

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 43 · prototype

```
FPropertyAnimatorCorePresetArchive::~FPropertyAnimatorCorePresetArchive()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-890726"></a>

## FPropertyAnimatorCorePresetArchive::IsObject

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 45 · prototype

```
bool FPropertyAnimatorCorePresetArchive::IsObject() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890172)

<a id="sym-890727"></a>

## FPropertyAnimatorCorePresetArchive::IsArray

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 46 · prototype

```
bool FPropertyAnimatorCorePresetArchive::IsArray() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890173)

<a id="sym-890728"></a>

## FPropertyAnimatorCorePresetArchive::IsValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 47 · prototype

```
bool FPropertyAnimatorCorePresetArchive::IsValue() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890174)

<a id="sym-890729"></a>

## FPropertyAnimatorCorePresetArchive::GetType

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 48 · prototype

```
EPropertyAnimatorCorePresetArchiveType FPropertyAnimatorCorePresetArchive::GetType() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890175)

<a id="sym-890730"></a>

## FPropertyAnimatorCorePresetArchive::AsObject

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 50 · function

```
TSharedPtr<const FPropertyAnimatorCorePresetObjectArchive> FPropertyAnimatorCorePresetArchive::AsObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 50–50

```
50 Возвращает nullptr
```

<a id="sym-890731"></a>

## FPropertyAnimatorCorePresetArchive::AsArray

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 51 · function

```
TSharedPtr<const FPropertyAnimatorCorePresetArrayArchive> FPropertyAnimatorCorePresetArchive::AsArray() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 51–51

```
51 Возвращает nullptr
```

<a id="sym-890732"></a>

## FPropertyAnimatorCorePresetArchive::AsValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 52 · function

```
TSharedPtr<const FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetArchive::AsValue() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 52–52

```
52 Возвращает nullptr
```

<a id="sym-890733"></a>

## FPropertyAnimatorCorePresetArchive::AsMutableObject

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 54 · function

```
TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> FPropertyAnimatorCorePresetArchive::AsMutableObject()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 54–54

```
54 Возвращает nullptr
```

<a id="sym-890734"></a>

## FPropertyAnimatorCorePresetArchive::AsMutableArray

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 55 · function

```
TSharedPtr<FPropertyAnimatorCorePresetArrayArchive> FPropertyAnimatorCorePresetArchive::AsMutableArray()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 55–55

```
55 Возвращает nullptr
```

<a id="sym-890735"></a>

## FPropertyAnimatorCorePresetArchive::AsMutableValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 56 · function

```
TSharedPtr<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetArchive::AsMutableValue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 56–56

```
56 Возвращает nullptr
```

<a id="sym-890736"></a>

## FPropertyAnimatorCorePresetArchive::FromString

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 58 · prototype

```
bool FPropertyAnimatorCorePresetArchive::FromString(const FString & InString)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890737"></a>

## FPropertyAnimatorCorePresetArchive::ToString

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 59 · prototype

```
bool FPropertyAnimatorCorePresetArchive::ToString(FString & OutString) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890738"></a>

## FPropertyAnimatorCorePresetArchive::GetImplementation

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 61 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetArchiveImplementation> FPropertyAnimatorCorePresetArchive::GetImplementation() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890739"></a>

## FPropertyAnimatorCorePresetArchive::GetImplementationType

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 62 · prototype

```
FName FPropertyAnimatorCorePresetArchive::GetImplementationType() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890176)

<a id="sym-890740"></a>

## FPropertyAnimatorCorePresetObjectArchive::AsObject

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 69 · prototype

```
TSharedPtr<const FPropertyAnimatorCorePresetObjectArchive> FPropertyAnimatorCorePresetObjectArchive::AsObject() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890178)

Комментарий исходника

```
~ Begin FPropertyAnimatorCorePresetArchive
```

<a id="sym-890741"></a>

## FPropertyAnimatorCorePresetObjectArchive::AsMutableObject

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 70 · prototype

```
TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> FPropertyAnimatorCorePresetObjectArchive::AsMutableObject()
```

[Разбор связанной реализации](symbols-0891.md#sym-890179)

<a id="sym-890742"></a>

## FPropertyAnimatorCorePresetObjectArchive::Has

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 73 · prototype

```
bool FPropertyAnimatorCorePresetObjectArchive::Has(const FString & InKey,TOptional<EPropertyAnimatorCorePresetArchiveType> InType={}) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890177)

<a id="sym-890743"></a>

## FPropertyAnimatorCorePresetObjectArchive::Remove

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 74 · prototype

```
bool FPropertyAnimatorCorePresetObjectArchive::Remove(const FString & InKey)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890744"></a>

## FPropertyAnimatorCorePresetObjectArchive::Clear

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 75 · prototype

```
void FPropertyAnimatorCorePresetObjectArchive::Clear()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890745"></a>

## FPropertyAnimatorCorePresetObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 77 · prototype

```
bool FPropertyAnimatorCorePresetObjectArchive::Set(const FString & InKey,TSharedRef<FPropertyAnimatorCorePresetArchive> InValue)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890746"></a>

## FPropertyAnimatorCorePresetObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 78 · prototype

```
bool FPropertyAnimatorCorePresetObjectArchive::Set(const FString & InKey,bool bInValue)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890747"></a>

## FPropertyAnimatorCorePresetObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 79 · prototype

```
bool FPropertyAnimatorCorePresetObjectArchive::Set(const FString & InKey,uint64 InValue)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890748"></a>

## FPropertyAnimatorCorePresetObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 80 · prototype

```
bool FPropertyAnimatorCorePresetObjectArchive::Set(const FString & InKey,int64 InValue)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890749"></a>

## FPropertyAnimatorCorePresetObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 81 · prototype

```
bool FPropertyAnimatorCorePresetObjectArchive::Set(const FString & InKey,double InValue)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890750"></a>

## FPropertyAnimatorCorePresetObjectArchive::Set

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 82 · prototype

```
bool FPropertyAnimatorCorePresetObjectArchive::Set(const FString & InKey,const FString & InValue)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890751"></a>

## FPropertyAnimatorCorePresetObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 84 · prototype

```
bool FPropertyAnimatorCorePresetObjectArchive::Get(const FString & InKey,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890752"></a>

## FPropertyAnimatorCorePresetObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 85 · prototype

```
bool FPropertyAnimatorCorePresetObjectArchive::Get(const FString & InKey,bool & bOutValue) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890753"></a>

## FPropertyAnimatorCorePresetObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 86 · prototype

```
bool FPropertyAnimatorCorePresetObjectArchive::Get(const FString & InKey,uint64 & OutValue) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890754"></a>

## FPropertyAnimatorCorePresetObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 87 · prototype

```
bool FPropertyAnimatorCorePresetObjectArchive::Get(const FString & InKey,int64 & OutValue) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890755"></a>

## FPropertyAnimatorCorePresetObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 88 · prototype

```
bool FPropertyAnimatorCorePresetObjectArchive::Get(const FString & InKey,double & OutValue) const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890756"></a>

## FPropertyAnimatorCorePresetObjectArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 89 · prototype

```
bool FPropertyAnimatorCorePresetObjectArchive::Get(const FString & InKey,FString & OutValue) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890757"></a>

## FPropertyAnimatorCorePresetArrayArchive::AsArray

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 96 · prototype

```
TSharedPtr<const FPropertyAnimatorCorePresetArrayArchive> FPropertyAnimatorCorePresetArrayArchive::AsArray() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890180)

Комментарий исходника

```
~ Begin FPropertyAnimatorCorePresetArchive
```

<a id="sym-890758"></a>

## FPropertyAnimatorCorePresetArrayArchive::AsMutableArray

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 97 · prototype

```
TSharedPtr<FPropertyAnimatorCorePresetArrayArchive> FPropertyAnimatorCorePresetArrayArchive::AsMutableArray()
```

[Разбор связанной реализации](symbols-0891.md#sym-890181)

<a id="sym-890759"></a>

## FPropertyAnimatorCorePresetArrayArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 100 · prototype

```
bool FPropertyAnimatorCorePresetArrayArchive::Get(int32 InIndex,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890760"></a>

## FPropertyAnimatorCorePresetArrayArchive::Num

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 101 · prototype

```
int32 FPropertyAnimatorCorePresetArrayArchive::Num() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890761"></a>

## FPropertyAnimatorCorePresetArrayArchive::Remove

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 102 · prototype

```
bool FPropertyAnimatorCorePresetArrayArchive::Remove(int32 InIndex)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890762"></a>

## FPropertyAnimatorCorePresetArrayArchive::Clear

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 103 · prototype

```
void FPropertyAnimatorCorePresetArrayArchive::Clear()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890763"></a>

## FPropertyAnimatorCorePresetArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 105 · prototype

```
bool FPropertyAnimatorCorePresetArrayArchive::Add(TSharedRef<FPropertyAnimatorCorePresetArchive> InValue)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890764"></a>

## FPropertyAnimatorCorePresetArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 106 · prototype

```
bool FPropertyAnimatorCorePresetArrayArchive::Add(bool bInValue)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890765"></a>

## FPropertyAnimatorCorePresetArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 107 · prototype

```
bool FPropertyAnimatorCorePresetArrayArchive::Add(uint64 InValue)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890766"></a>

## FPropertyAnimatorCorePresetArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 108 · prototype

```
bool FPropertyAnimatorCorePresetArrayArchive::Add(int64 InValue)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890767"></a>

## FPropertyAnimatorCorePresetArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 109 · prototype

```
bool FPropertyAnimatorCorePresetArrayArchive::Add(double InValue)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890768"></a>

## FPropertyAnimatorCorePresetArrayArchive::Add

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 110 · prototype

```
bool FPropertyAnimatorCorePresetArrayArchive::Add(const FString & InValue)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890769"></a>

## FPropertyAnimatorCorePresetValueArchive::AsValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 117 · prototype

```
TSharedPtr<const FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetValueArchive::AsValue() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890182)

Комментарий исходника

```
~ Begin FPropertyAnimatorCorePresetArchive
```

<a id="sym-890770"></a>

## FPropertyAnimatorCorePresetValueArchive::AsMutableValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 118 · prototype

```
TSharedPtr<FPropertyAnimatorCorePresetValueArchive> FPropertyAnimatorCorePresetValueArchive::AsMutableValue()
```

[Разбор связанной реализации](symbols-0891.md#sym-890183)

<a id="sym-890771"></a>

## FPropertyAnimatorCorePresetValueArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 121 · prototype

```
bool FPropertyAnimatorCorePresetValueArchive::Get(bool & bOutValue) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890772"></a>

## FPropertyAnimatorCorePresetValueArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 122 · prototype

```
bool FPropertyAnimatorCorePresetValueArchive::Get(uint64 & OutValue) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890773"></a>

## FPropertyAnimatorCorePresetValueArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 123 · prototype

```
bool FPropertyAnimatorCorePresetValueArchive::Get(int64 & OutValue) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890774"></a>

## FPropertyAnimatorCorePresetValueArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 124 · prototype

```
bool FPropertyAnimatorCorePresetValueArchive::Get(double & OutValue) const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890775"></a>

## FPropertyAnimatorCorePresetValueArchive::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetArchive.h, строка 125 · prototype

```
bool FPropertyAnimatorCorePresetValueArchive::Get(FString & OutValue) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890776"></a>

## UPropertyAnimatorCorePresetBase::UPropertyAnimatorCorePresetBase

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetBase.h, строка 23 · function

```
UPropertyAnimatorCorePresetBase::UPropertyAnimatorCorePresetBase()
```

AST · строки 23–25

```
24 Инициализирует — : UPropertyAnimatorCorePresetBase(NAME_None)
25 Пустое тело функции.
```

<a id="sym-890777"></a>

## UPropertyAnimatorCorePresetBase::UPropertyAnimatorCorePresetBase

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetBase.h, строка 27 · function

```
UPropertyAnimatorCorePresetBase::UPropertyAnimatorCorePresetBase(FName InPresetName)
```

AST · строки 27–29

```
28 Инициализирует — : PresetName(InPresetName)
29 Пустое тело функции.
```

<a id="sym-890778"></a>

## UPropertyAnimatorCorePresetBase::GetPresetName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetBase.h, строка 31 · function

```
FName UPropertyAnimatorCorePresetBase::GetPresetName() const
```

AST · строки 31–34

```
33 Возвращает PresetName
```

<a id="sym-890779"></a>

## UPropertyAnimatorCorePresetBase::GetPresetDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetBase.h, строка 36 · prototype

```
FText UPropertyAnimatorCorePresetBase::GetPresetDisplayName() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890184)

<a id="sym-890780"></a>

## UPropertyAnimatorCorePresetBase::IsPresetSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetBase.h, строка 39 · prototype

```
bool UPropertyAnimatorCorePresetBase::IsPresetSupported(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator) const
```

Явное объявление · строки 39–39

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-890781"></a>

## UPropertyAnimatorCorePresetBase::IsPresetApplied

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetBase.h, строка 42 · prototype

```
bool UPropertyAnimatorCorePresetBase::IsPresetApplied(const UPropertyAnimatorCoreBase * InAnimator) const
```

Явное объявление · строки 42–42

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-890782"></a>

## UPropertyAnimatorCorePresetBase::ApplyPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetBase.h, строка 45 · prototype

```
bool UPropertyAnimatorCorePresetBase::ApplyPreset(UPropertyAnimatorCoreBase * InAnimator)
```

Явное объявление · строки 45–45

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-890783"></a>

## UPropertyAnimatorCorePresetBase::UnapplyPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetBase.h, строка 48 · prototype

```
bool UPropertyAnimatorCorePresetBase::UnapplyPreset(UPropertyAnimatorCoreBase * InAnimator)
```

Явное объявление · строки 48–48

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-890784"></a>

## UPropertyAnimatorCorePresetBase::CreatePreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetBase.h, строка 51 · prototype

```
void UPropertyAnimatorCorePresetBase::CreatePreset(FName InName,const TArray<IPropertyAnimatorCorePresetable * > & InPresetableItem)
```

[Разбор связанной реализации](symbols-0891.md#sym-890185)

Комментарий исходника

```
Called once to create this preset out of supported items
```

<a id="sym-890785"></a>

## UPropertyAnimatorCorePresetBase::LoadPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetBase.h, строка 54 · function

```
bool UPropertyAnimatorCorePresetBase::LoadPreset()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–57

```
56 Возвращает true
```

<a id="sym-890786"></a>

## UPropertyAnimatorCorePresetBase::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetBase.h, строка 60 · function

```
void UPropertyAnimatorCorePresetBase::OnPresetRegistered()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-890787"></a>

## UPropertyAnimatorCorePresetBase::OnPresetUnregistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetBase.h, строка 63 · function

```
void UPropertyAnimatorCorePresetBase::OnPresetUnregistered()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-890788"></a>

## UPropertyAnimatorCorePresetBase::GetArchiveImplementation

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetBase.h, строка 66 · prototype

```
TSharedRef<FPropertyAnimatorCorePresetArchiveImplementation> UPropertyAnimatorCorePresetBase::GetArchiveImplementation() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890186)

Комментарий исходника

```
Which implementation to use for archive
```

<a id="sym-890789"></a>

## IPropertyAnimatorCorePresetable::ImportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetable.h, строка 26 · prototype

```
bool IPropertyAnimatorCorePresetable::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890790"></a>

## IPropertyAnimatorCorePresetable::ExportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePresetable.h, строка 29 · prototype

```
bool IPropertyAnimatorCorePresetable::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-890791"></a>

## UPropertyAnimatorCorePropertyPreset::IsPresetSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePropertyPreset.h, строка 23 · prototype

```
bool UPropertyAnimatorCorePropertyPreset::IsPresetSupported(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890190)

Комментарий исходника

```
~ Begin UPropertyAnimatorCorePresetBase
```

<a id="sym-890792"></a>

## UPropertyAnimatorCorePropertyPreset::IsPresetApplied

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePropertyPreset.h, строка 24 · prototype

```
bool UPropertyAnimatorCorePropertyPreset::IsPresetApplied(const UPropertyAnimatorCoreBase * InAnimator) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890192)

<a id="sym-890793"></a>

## UPropertyAnimatorCorePropertyPreset::ApplyPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePropertyPreset.h, строка 25 · prototype

```
bool UPropertyAnimatorCorePropertyPreset::ApplyPreset(UPropertyAnimatorCoreBase * InAnimator)
```

[Разбор связанной реализации](symbols-0891.md#sym-890191)

<a id="sym-890794"></a>

## UPropertyAnimatorCorePropertyPreset::UnapplyPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePropertyPreset.h, строка 26 · prototype

```
bool UPropertyAnimatorCorePropertyPreset::UnapplyPreset(UPropertyAnimatorCoreBase * InAnimator)
```

[Разбор связанной реализации](symbols-0891.md#sym-890193)

<a id="sym-890795"></a>

## UPropertyAnimatorCorePropertyPreset::CreatePreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePropertyPreset.h, строка 27 · prototype

```
void UPropertyAnimatorCorePropertyPreset::CreatePreset(FName InName,const TArray<IPropertyAnimatorCorePresetable * > & InPresetableItems)
```

[Разбор связанной реализации](symbols-0891.md#sym-890194)

<a id="sym-890796"></a>

## UPropertyAnimatorCorePropertyPreset::LoadPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePropertyPreset.h, строка 28 · prototype

```
bool UPropertyAnimatorCorePropertyPreset::LoadPreset()
```

[Разбор связанной реализации](symbols-0891.md#sym-890195)

<a id="sym-890797"></a>

## UPropertyAnimatorCorePropertyPreset::OnPresetApplied

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePropertyPreset.h, строка 32 · prototype

```
void UPropertyAnimatorCorePropertyPreset::OnPresetApplied(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties)
```

[Разбор связанной реализации](symbols-0891.md#sym-890188)

Комментарий исходника

```
Called when this preset is applied on the animator
```

<a id="sym-890798"></a>

## UPropertyAnimatorCorePropertyPreset::OnPresetUnapplied

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePropertyPreset.h, строка 35 · function

```
void UPropertyAnimatorCorePropertyPreset::OnPresetUnapplied(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-890799"></a>

## UPropertyAnimatorCorePropertyPreset::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePropertyPreset.h, строка 38 · prototype

```
void UPropertyAnimatorCorePropertyPreset::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890187)

Комментарий исходника

```
Get the preset properties for that actor
```

<a id="sym-890800"></a>

## UPropertyAnimatorCorePropertyPreset::GetSupportedPresetProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePropertyPreset.h, строка 41 · prototype

```
void UPropertyAnimatorCorePropertyPreset::GetSupportedPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890189)

Комментарий исходника

```
Get the preset properties for that actor but only supported ones for that animator
```

<a id="sym-890801"></a>

## UPropertyAnimatorCorePropertyPreset::GetAppliedPresetProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Presets/PropertyAnimatorCorePropertyPreset.h, строка 44 · prototype

```
void UPropertyAnimatorCorePropertyPreset::GetAppliedPresetProperties(const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutSupportedProperties,TSet<FPropertyAnimatorCoreData> & OutAppliedProperties)
```

[Разбор связанной реализации](symbols-0891.md#sym-890196)

Комментарий исходника

```
Gets the supported and applied properties for an animator
```

<a id="sym-890802"></a>

## UPropertyAnimatorCoreConverterBase::IsConversionSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterBase.h, строка 25 · function

```
bool UPropertyAnimatorCoreConverterBase::IsConversionSupported(const FPropertyBagPropertyDesc & InFromProperty,const FPropertyBagPropertyDesc & InToProperty) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-890803"></a>

## UPropertyAnimatorCoreConverterBase::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterBase.h, строка 31 · function

```
bool UPropertyAnimatorCoreConverterBase::Convert(const FPropertyBagPropertyDesc & InFromProperty,const FInstancedPropertyBag & InFromBag,const FPropertyBagPropertyDesc & InToProperty,FInstancedPropertyBag & InToBag,const TInstancedStruct<FPropertyAnimatorCoreConverterRuleBase> & InRule)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–34

```
33 Возвращает false
```

<a id="sym-890804"></a>

## UPropertyAnimatorCoreConverterBase::GetConversionRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterBase.h, строка 37 · function

```
UScriptStruct * UPropertyAnimatorCoreConverterBase::GetConversionRuleStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–40

```
39 Возвращает nullptr
```

<a id="sym-890805"></a>

## TValueConverterTraits::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 18 · function

```
bool TValueConverterTraits::Convert(const InFromType & InFrom,InToType & OutTo,const InRuleType * InRule=nullptr)
```

AST · строки 18–23

```
21 Вызывает checkNoEntry()
22 Возвращает false
```

<a id="sym-890806"></a>

## TValueConverterTraits::GetRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 25 · function

```
UScriptStruct * TValueConverterTraits::GetRuleStruct()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 25–28

```
27 Возвращает nullptr
```

<a id="sym-890807"></a>

## FBoolConverterCondition::FBoolConverterCondition

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 47 · function

```
FBoolConverterCondition::FBoolConverterCondition()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-890808"></a>

## FBoolConverterCondition::FBoolConverterCondition

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 48 · function

```
FBoolConverterCondition::FBoolConverterCondition(EBoolConverterComparison InComparison,double InThreshold)
```

AST · строки 48–51

```
49 Инициализирует — : Comparison(InComparison) , Threshold(InThreshold)
51 Пустое тело функции.
```

<a id="sym-890809"></a>

## FBoolConverterRule::FBoolConverterRule

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 66 · function

```
FBoolConverterRule::FBoolConverterRule()
```

AST · строки 66–70

```
69 Вызывает TrueConditions.Add(FBoolConverterCondition())
```

<a id="sym-890810"></a>

## TValueConverterTraits::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 79 · function

```
bool TValueConverterTraits::Convert(const float & InFrom,bool & OutTo,const FBoolConverterRule * InRule=nullptr)
```

AST · строки 79–118

```
81 Если (!InRule)
83   Записывает в OutTo значение !FMath::IsNearlyEqual(InFrom, 0.f)
85 Иначе
87   Записывает в OutTo значение false
88   Перебор — for (const FBoolConverterCondition& Condition : InRule->TrueConditions)
90     Если (Condition.Comparison == EBoolConverterComparison::Equal && FMath::IsNearlyEqual(InFrom, Condition.Threshold))
92       Записывает в OutTo значение true
94     Иначе
94       Если (Condition.Comparison == EBoolConverterComparison::NotEqual && !FMath::IsNearlyEqual(InFrom, Condition.Threshold))
96         Записывает в OutTo значение true
98       Иначе
98         Если (Condition.Comparison == EBoolConverterComparison::Greater && InFrom > Condition.Threshold)
100           Записывает в OutTo значение true
102         Иначе
102           Если (Condition.Comparison == EBoolConverterComparison::Less && InFrom < Condition.Threshold)
104             Записывает в OutTo значение true
106           Иначе
106             Если (Condition.Comparison == EBoolConverterComparison::GreaterEqual && InFrom >= Condition.Threshold)
108               Записывает в OutTo значение true
110             Иначе
110               Если (Condition.Comparison == EBoolConverterComparison::LessEqual && InFrom <= Condition.Threshold)
112                 Записывает в OutTo значение true
117 Возвращает true
```

<a id="sym-890811"></a>

## TValueConverterTraits::GetRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 120 · function

```
UScriptStruct * TValueConverterTraits::GetRuleStruct()
```

Возвращает результат FBoolConverterRule::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает FBoolConverterRule::StaticStruct()
```

<a id="sym-890812"></a>

## TValueConverterTraits::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 129 · function

```
bool TValueConverterTraits::Convert(const bool & InFrom,float & OutTo,const void * InRule=nullptr)
```

AST · строки 129–133

```
131 Записывает в OutTo значение InFrom ? 1.f : 0.f
132 Возвращает true
```

<a id="sym-890813"></a>

## TValueConverterTraits::GetRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 135 · function

```
UScriptStruct * TValueConverterTraits::GetRuleStruct()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 135–138

```
137 Возвращает nullptr
```

<a id="sym-890814"></a>

## TValueConverterTraits::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 144 · function

```
bool TValueConverterTraits::Convert(const double & InFrom,bool & OutTo,const FBoolConverterRule * InRule=nullptr)
```

AST · строки 144–183

```
146 Если (!InRule)
148   Записывает в OutTo значение !FMath::IsNearlyEqual(InFrom, 0)
150 Иначе
152   Записывает в OutTo значение false
153   Перебор — for (const FBoolConverterCondition& Condition : InRule->TrueConditions)
155     Если (Condition.Comparison == EBoolConverterComparison::Equal && FMath::IsNearlyEqual(InFrom, Condition.Threshold))
157       Записывает в OutTo значение true
159     Иначе
159       Если (Condition.Comparison == EBoolConverterComparison::NotEqual && !FMath::IsNearlyEqual(InFrom, Condition.Threshold))
161         Записывает в OutTo значение true
163       Иначе
163         Если (Condition.Comparison == EBoolConverterComparison::Greater && InFrom > Condition.Threshold)
165           Записывает в OutTo значение true
167         Иначе
167           Если (Condition.Comparison == EBoolConverterComparison::Less && InFrom < Condition.Threshold)
169             Записывает в OutTo значение true
171           Иначе
171             Если (Condition.Comparison == EBoolConverterComparison::GreaterEqual && InFrom >= Condition.Threshold)
173               Записывает в OutTo значение true
175             Иначе
175               Если (Condition.Comparison == EBoolConverterComparison::LessEqual && InFrom <= Condition.Threshold)
177                 Записывает в OutTo значение true
182 Возвращает true
```

<a id="sym-890815"></a>

## TValueConverterTraits::GetRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 185 · function

```
UScriptStruct * TValueConverterTraits::GetRuleStruct()
```

Возвращает результат FBoolConverterRule::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает FBoolConverterRule::StaticStruct()
```

<a id="sym-890816"></a>

## TValueConverterTraits::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 194 · function

```
bool TValueConverterTraits::Convert(const bool & InFrom,double & OutTo,const void * InRule=nullptr)
```

AST · строки 194–198

```
196 Записывает в OutTo значение InFrom ? 1.0 : 0.0
197 Возвращает true
```

<a id="sym-890817"></a>

## TValueConverterTraits::GetRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 200 · function

```
UScriptStruct * TValueConverterTraits::GetRuleStruct()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 200–203

```
202 Возвращает nullptr
```

<a id="sym-890818"></a>

## TValueConverterTraits::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 209 · function

```
bool TValueConverterTraits::Convert(const double & InFrom,float & OutTo,const void * InRule=nullptr)
```

AST · строки 209–213

```
211 Записывает в OutTo значение static_cast<float>(InFrom)
212 Возвращает true
```

<a id="sym-890819"></a>

## TValueConverterTraits::GetRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 215 · function

```
UScriptStruct * TValueConverterTraits::GetRuleStruct()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 215–218

```
217 Возвращает nullptr
```

<a id="sym-890820"></a>

## TValueConverterTraits::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 224 · function

```
bool TValueConverterTraits::Convert(const float & InFrom,double & OutTo,const void * InRule=nullptr)
```

AST · строки 224–228

```
226 Записывает в OutTo значение static_cast<double>(InFrom)
227 Возвращает true
```

<a id="sym-890821"></a>

## TValueConverterTraits::GetRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 230 · function

```
UScriptStruct * TValueConverterTraits::GetRuleStruct()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 230–233

```
232 Возвращает nullptr
```

<a id="sym-890822"></a>

## TValueConverterTraits::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 256 · function

```
bool TValueConverterTraits::Convert(const float & InFrom,int32 & OutTo,const FInt32ConverterRule * InRule)
```

AST · строки 256–272

```
258 Если (!InRule || InRule->Method == EInt32ConverterMethod::Round)
260   Записывает в OutTo значение FMath::RoundToInt(InFrom)
262 Иначе
262   Если (InRule->Method == EInt32ConverterMethod::Floor)
264     Записывает в OutTo значение FMath::FloorToInt(InFrom)
266   Иначе
266     Если (InRule->Method == EInt32ConverterMethod::Ceil)
268       Записывает в OutTo значение FMath::CeilToInt(InFrom)
271 Возвращает true
```

<a id="sym-890823"></a>

## TValueConverterTraits::GetRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 274 · function

```
UScriptStruct * TValueConverterTraits::GetRuleStruct()
```

Возвращает результат FInt32ConverterRule::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает FInt32ConverterRule::StaticStruct()
```

<a id="sym-890824"></a>

## TValueConverterTraits::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 283 · function

```
bool TValueConverterTraits::Convert(const int32 & InFrom,float & OutTo,const void * InRule=nullptr)
```

AST · строки 283–287

```
285 Записывает в OutTo значение static_cast<float>(InFrom)
286 Возвращает true
```

<a id="sym-890825"></a>

## TValueConverterTraits::GetRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 289 · function

```
UScriptStruct * TValueConverterTraits::GetRuleStruct()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 289–292

```
291 Возвращает nullptr
```

<a id="sym-890826"></a>

## TValueConverterTraits::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 298 · function

```
bool TValueConverterTraits::Convert(const double & InFrom,int32 & OutTo,const FInt32ConverterRule * InRule)
```

AST · строки 298–318

```
300 Если (!InRule)
302   Записывает в OutTo значение FMath::RoundToInt(InFrom)
304 Иначе
304   Если (InRule->Method == EInt32ConverterMethod::Round)
306     Записывает в OutTo значение FMath::RoundToInt(InFrom)
308   Иначе
308     Если (InRule->Method == EInt32ConverterMethod::Floor)
310       Записывает в OutTo значение FMath::FloorToInt(InFrom)
312     Иначе
312       Если (InRule->Method == EInt32ConverterMethod::Ceil)
314         Записывает в OutTo значение FMath::CeilToInt(InFrom)
317 Возвращает true
```

<a id="sym-890827"></a>

## TValueConverterTraits::GetRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 320 · function

```
UScriptStruct * TValueConverterTraits::GetRuleStruct()
```

Возвращает результат FInt32ConverterRule::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает FInt32ConverterRule::StaticStruct()
```

<a id="sym-890828"></a>

## TValueConverterTraits::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 329 · function

```
bool TValueConverterTraits::Convert(const int32 & InFrom,double & OutTo,const void * InRule=nullptr)
```

AST · строки 329–333

```
331 Записывает в OutTo значение static_cast<double>(InFrom)
332 Возвращает true
```

<a id="sym-890829"></a>

## TValueConverterTraits::GetRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 335 · function

```
UScriptStruct * TValueConverterTraits::GetRuleStruct()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 335–338

```
337 Возвращает nullptr
```

<a id="sym-890830"></a>

## TValueConverterTraits::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 344 · function

```
bool TValueConverterTraits::Convert(const FString & InFrom,FText & OutTo,const void * InRule=nullptr)
```

AST · строки 344–348

```
346 Записывает в OutTo значение FText::FromString(InFrom)
347 Возвращает true
```

<a id="sym-890831"></a>

## TValueConverterTraits::GetRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 350 · function

```
UScriptStruct * TValueConverterTraits::GetRuleStruct()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 350–353

```
352 Возвращает nullptr
```

<a id="sym-890832"></a>

## TValueConverterTraits::Convert

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 359 · function

```
bool TValueConverterTraits::Convert(const FText & InFrom,FString & OutTo,const void * InRule=nullptr)
```

AST · строки 359–363

```
361 Записывает в OutTo значение InFrom.ToString()
362 Возвращает true
```

<a id="sym-890833"></a>

## TValueConverterTraits::GetRuleStruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Converters/PropertyAnimatorCoreConverterTraits.h, строка 365 · function

```
UScriptStruct * TValueConverterTraits::GetRuleStruct()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 365–368

```
367 Возвращает nullptr
```

<a id="sym-890834"></a>

## UPropertyAnimatorCoreHandlerBase::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Handlers/PropertyAnimatorCoreHandlerBase.h, строка 22 · function

```
bool UPropertyAnimatorCoreHandlerBase::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–25

```
24 Возвращает false
```

<a id="sym-890835"></a>

## UPropertyAnimatorCoreHandlerBase::GetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Handlers/PropertyAnimatorCoreHandlerBase.h, строка 28 · function

```
bool UPropertyAnimatorCoreHandlerBase::GetValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–31

```
30 Возвращает false
```

<a id="sym-890836"></a>

## UPropertyAnimatorCoreHandlerBase::SetValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Handlers/PropertyAnimatorCoreHandlerBase.h, строка 34 · function

```
bool UPropertyAnimatorCoreHandlerBase::SetValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–37

```
36 Возвращает false
```

<a id="sym-890837"></a>

## UPropertyAnimatorCoreHandlerBase::IsAdditiveSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Handlers/PropertyAnimatorCoreHandlerBase.h, строка 40 · function

```
bool UPropertyAnimatorCoreHandlerBase::IsAdditiveSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–43

```
42 Возвращает false
```

<a id="sym-890838"></a>

## UPropertyAnimatorCoreHandlerBase::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Handlers/PropertyAnimatorCoreHandlerBase.h, строка 46 · function

```
bool UPropertyAnimatorCoreHandlerBase::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–49

```
48 Возвращает false
```

<a id="sym-890839"></a>

## UPropertyAnimatorCoreHandlerBase::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Handlers/PropertyAnimatorCoreHandlerBase.h, строка 52 · function

```
bool UPropertyAnimatorCoreHandlerBase::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–55

```
54 Возвращает false
```

<a id="sym-890840"></a>

## UPropertyAnimatorCoreHandlerBase::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Handlers/PropertyAnimatorCoreHandlerBase.h, строка 58 · function

```
bool UPropertyAnimatorCoreHandlerBase::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-890841"></a>

## UPropertyAnimatorCoreHandlerBase::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Handlers/PropertyAnimatorCoreHandlerBase.h, строка 64 · function

```
bool UPropertyAnimatorCoreHandlerBase::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValueA,const FInstancedPropertyBag & InValueB,FInstancedPropertyBag & OutValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–67

```
66 Возвращает false
```

<a id="sym-890842"></a>

## UPropertyAnimatorCoreHandlerBase::AddValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Handlers/PropertyAnimatorCoreHandlerBase.h, строка 69 · function

```
bool UPropertyAnimatorCoreHandlerBase::AddValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–72

```
71 Возвращает false
```

<a id="sym-890843"></a>

## UPropertyAnimatorCoreHandlerBase::SubtractValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Handlers/PropertyAnimatorCoreHandlerBase.h, строка 74 · function

```
bool UPropertyAnimatorCoreHandlerBase::SubtractValue(const FPropertyAnimatorCoreData & InPropertyData,const FInstancedPropertyBag & InValue,FInstancedPropertyBag & OutValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–77

```
76 Возвращает false
```

<a id="sym-890844"></a>

## UPropertyAnimatorCoreHandlerBase::GetDefaultValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/Handlers/PropertyAnimatorCoreHandlerBase.h, строка 80 · function

```
bool UPropertyAnimatorCoreHandlerBase::GetDefaultValue(const FPropertyAnimatorCoreData & InPropertyData,FInstancedPropertyBag & OutValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–83

```
82 Возвращает false
```

<a id="sym-890845"></a>

## UPropertyAnimatorCoreContext::GetAnimatedPropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 39 · prototype

```
FName UPropertyAnimatorCoreContext::GetAnimatedPropertyName()
```

[Разбор связанной реализации](symbols-0891.md#sym-890362)

<a id="sym-890846"></a>

## UPropertyAnimatorCoreContext::GetAnimatedProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 41 · function

```
const FPropertyAnimatorCoreData & UPropertyAnimatorCoreContext::GetAnimatedProperty() const
```

Границы Ctags · строки 41–44

```
43 Возвращает AnimatedProperty
```

<a id="sym-890847"></a>

## UPropertyAnimatorCoreContext::GetAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 46 · prototype

```
UPropertyAnimatorCoreBase * UPropertyAnimatorCoreContext::GetAnimator() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890363)

<a id="sym-890848"></a>

## UPropertyAnimatorCoreContext::GetHandler

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 49 · prototype

```
UPropertyAnimatorCoreHandlerBase * UPropertyAnimatorCoreContext::GetHandler() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890364)

Комментарий исходника

```
Get the handler responsible for this property type
```

<a id="sym-890849"></a>

## UPropertyAnimatorCoreContext::GetResolver

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 52 · prototype

```
UPropertyAnimatorCoreResolver * UPropertyAnimatorCoreContext::GetResolver() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890365)

Комментарий исходника

```
Get the active resolver for this property if any
```

<a id="sym-890850"></a>

## UPropertyAnimatorCoreContext::SetAnimated

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 54 · prototype

```
void UPropertyAnimatorCoreContext::SetAnimated(bool bInAnimated)
```

[Разбор связанной реализации](symbols-0891.md#sym-890368)

<a id="sym-890851"></a>

## UPropertyAnimatorCoreContext::IsAnimated

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 55 · function

```
bool UPropertyAnimatorCoreContext::IsAnimated() const
```

AST · строки 55–58

```
57 Возвращает bAnimated
```

<a id="sym-890852"></a>

## UPropertyAnimatorCoreContext::SetMagnitude

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 60 · prototype

```
void UPropertyAnimatorCoreContext::SetMagnitude(float InMagnitude)
```

[Разбор связанной реализации](symbols-0891.md#sym-890369)

<a id="sym-890853"></a>

## UPropertyAnimatorCoreContext::GetMagnitude

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 61 · function

```
float UPropertyAnimatorCoreContext::GetMagnitude() const
```

AST · строки 61–64

```
63 Возвращает Magnitude
```

<a id="sym-890854"></a>

## UPropertyAnimatorCoreContext::SetTimeOffset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 66 · prototype

```
void UPropertyAnimatorCoreContext::SetTimeOffset(double InOffset)
```

[Разбор связанной реализации](symbols-0891.md#sym-890370)

<a id="sym-890855"></a>

## UPropertyAnimatorCoreContext::GetTimeOffset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 67 · function

```
double UPropertyAnimatorCoreContext::GetTimeOffset() const
```

AST · строки 67–70

```
69 Возвращает TimeOffset
```

<a id="sym-890856"></a>

## UPropertyAnimatorCoreContext::SetMode

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 72 · prototype

```
void UPropertyAnimatorCoreContext::SetMode(EPropertyAnimatorCoreMode InMode)
```

[Разбор связанной реализации](symbols-0891.md#sym-890371)

<a id="sym-890857"></a>

## UPropertyAnimatorCoreContext::GetMode

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 73 · function

```
EPropertyAnimatorCoreMode UPropertyAnimatorCoreContext::GetMode() const
```

AST · строки 73–76

```
75 Возвращает Mode
```

<a id="sym-890858"></a>

## UPropertyAnimatorCoreContext::SetConverterClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 78 · prototype

```
void UPropertyAnimatorCoreContext::SetConverterClass(const TSubclassOf<UPropertyAnimatorCoreConverterBase> & InConverterClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890372)

<a id="sym-890859"></a>

## UPropertyAnimatorCoreContext::GetConverterClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 79 · function

```
TSubclassOf<UPropertyAnimatorCoreConverterBase> UPropertyAnimatorCoreContext::GetConverterClass() const
```

AST · строки 79–82

```
81 Возвращает ConverterClass
```

<a id="sym-890860"></a>

## UPropertyAnimatorCoreContext::GetConverterRule

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 87 · function

```
InRuleType * UPropertyAnimatorCoreContext::GetConverterRule()
```

AST · строки 87–90

```
89 Возвращает static_cast<InRuleType*>(GetConverterRulePtr(InRuleType::StaticStruct()))
```

<a id="sym-890861"></a>

## UPropertyAnimatorCoreContext::ResolvePropertyOwner

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 93 · prototype

```
bool UPropertyAnimatorCoreContext::ResolvePropertyOwner(AActor * InNewOwner)
```

[Разбор связанной реализации](symbols-0891.md#sym-890381)

Комментарий исходника

```
Called when the owner has changed and we want to update the animated property
```

<a id="sym-890862"></a>

## UPropertyAnimatorCoreContext::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 96 · function

```
bool UPropertyAnimatorCoreContext::EvaluateProperty(const FPropertyAnimatorCoreData & InProperty,const FInstancedPropertyBag & InAnimatorResult,FInstancedPropertyBag & OutEvaluatedValues)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–99

```
98 Возвращает false
```

<a id="sym-890863"></a>

## UPropertyAnimatorCoreContext::ImportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 102 · prototype

```
bool UPropertyAnimatorCoreContext::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890377)

Комментарий исходника

```
~ Begin IPropertyAnimatorCorePresetable
```

<a id="sym-890864"></a>

## UPropertyAnimatorCoreContext::ExportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 103 · prototype

```
bool UPropertyAnimatorCoreContext::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890378)

<a id="sym-890865"></a>

## UPropertyAnimatorCoreContext::PostLoad

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 108 · prototype

```
void UPropertyAnimatorCoreContext::PostLoad()
```

[Разбор связанной реализации](symbols-0891.md#sym-890373)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-890866"></a>

## UPropertyAnimatorCoreContext::PreEditChange

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 110 · prototype

```
void UPropertyAnimatorCoreContext::PreEditChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0891.md#sym-890375)

<a id="sym-890867"></a>

## UPropertyAnimatorCoreContext::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 111 · prototype

```
void UPropertyAnimatorCoreContext::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0891.md#sym-890376)

<a id="sym-890868"></a>

## UPropertyAnimatorCoreContext::OnAnimatedPropertyLinked

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 116 · prototype

```
void UPropertyAnimatorCoreContext::OnAnimatedPropertyLinked()
```

[Разбор связанной реализации](symbols-0891.md#sym-890379)

Комментарий исходника

```
Called once, when the property is linked to this context
```

<a id="sym-890869"></a>

## UPropertyAnimatorCoreContext::OnAnimatedPropertyOwnerUpdated

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 119 · function

```
void UPropertyAnimatorCoreContext::OnAnimatedPropertyOwnerUpdated(UObject * InPreviousOwner,UObject * InNewOwner)
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-890870"></a>

## UPropertyAnimatorCoreContext::ConstructInternal

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 122 · prototype

```
void UPropertyAnimatorCoreContext::ConstructInternal(const FPropertyAnimatorCoreData & InProperty)
```

[Разбор связанной реализации](symbols-0891.md#sym-890382)

<a id="sym-890871"></a>

## UPropertyAnimatorCoreContext::SetAnimatedPropertyOwner

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 123 · prototype

```
void UPropertyAnimatorCoreContext::SetAnimatedPropertyOwner(UObject * InNewOwner)
```

[Разбор связанной реализации](symbols-0891.md#sym-890383)

<a id="sym-890872"></a>

## UPropertyAnimatorCoreContext::GetConverterRulePtr

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 125 · prototype

```
void * UPropertyAnimatorCoreContext::GetConverterRulePtr(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0891.md#sym-890387)

<a id="sym-890873"></a>

## UPropertyAnimatorCoreContext::CheckEditConditions

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 127 · prototype

```
void UPropertyAnimatorCoreContext::CheckEditConditions()
```

[Разбор связанной реализации](symbols-0891.md#sym-890388)

<a id="sym-890874"></a>

## UPropertyAnimatorCoreContext::CheckEditMagnitude

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 128 · prototype

```
void UPropertyAnimatorCoreContext::CheckEditMagnitude()
```

[Разбор связанной реализации](symbols-0891.md#sym-890389)

<a id="sym-890875"></a>

## UPropertyAnimatorCoreContext::CheckEditTimeOffset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 129 · prototype

```
void UPropertyAnimatorCoreContext::CheckEditTimeOffset()
```

[Разбор связанной реализации](symbols-0891.md#sym-890390)

<a id="sym-890876"></a>

## UPropertyAnimatorCoreContext::CheckEditMode

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 130 · prototype

```
void UPropertyAnimatorCoreContext::CheckEditMode()
```

[Разбор связанной реализации](symbols-0891.md#sym-890384)

<a id="sym-890877"></a>

## UPropertyAnimatorCoreContext::CheckEditConverterRule

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 131 · prototype

```
void UPropertyAnimatorCoreContext::CheckEditConverterRule()
```

[Разбор связанной реализации](symbols-0891.md#sym-890385)

<a id="sym-890878"></a>

## UPropertyAnimatorCoreContext::CheckEditResolver

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 132 · prototype

```
void UPropertyAnimatorCoreContext::CheckEditResolver()
```

[Разбор связанной реализации](symbols-0891.md#sym-890386)

<a id="sym-890879"></a>

## UPropertyAnimatorCoreContext::OnAnimatedChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 134 · prototype

```
void UPropertyAnimatorCoreContext::OnAnimatedChanged()
```

[Разбор связанной реализации](symbols-0891.md#sym-890393)

<a id="sym-890880"></a>

## UPropertyAnimatorCoreContext::OnModeChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 135 · prototype

```
void UPropertyAnimatorCoreContext::OnModeChanged()
```

[Разбор связанной реализации](symbols-0891.md#sym-890380)

<a id="sym-890881"></a>

## UPropertyAnimatorCoreContext::CommitEvaluationResult

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 138 · prototype

```
void UPropertyAnimatorCoreContext::CommitEvaluationResult(const FPropertyAnimatorCoreData & InResolvedProperty,FInstancedPropertyBag & InEvaluatedValues)
```

[Разбор связанной реализации](symbols-0891.md#sym-890394)

Комментарий исходника

```
Sets the evaluation result for the resolved property
```

<a id="sym-890882"></a>

## UPropertyAnimatorCoreContext::ResolveProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 141 · prototype

```
TArray<FPropertyAnimatorCoreData> UPropertyAnimatorCoreContext::ResolveProperty(bool bInForEvaluation) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890361)

Комментарий исходника

```
Use this to resolve virtual linked property
```

<a id="sym-890883"></a>

## UPropertyAnimatorCoreContext::Restore

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 144 · prototype

```
void UPropertyAnimatorCoreContext::Restore()
```

[Разбор связанной реализации](symbols-0891.md#sym-890391)

Комментарий исходника

```
Restore property based on mode
```

<a id="sym-890884"></a>

## UPropertyAnimatorCoreContext::Save

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 147 · prototype

```
void UPropertyAnimatorCoreContext::Save()
```

[Разбор связанной реализации](symbols-0891.md#sym-890392)

Комментарий исходника

```
Allocate and save properties
```

<a id="sym-890885"></a>

## UPropertyAnimatorCoreContext::IsResolvable

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 149 · prototype

```
bool UPropertyAnimatorCoreContext::IsResolvable() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890366)

<a id="sym-890886"></a>

## UPropertyAnimatorCoreContext::IsConverted

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreContext.h, строка 150 · prototype

```
bool UPropertyAnimatorCoreContext::IsConverted() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890367)

<a id="sym-890887"></a>

## FPropertyAnimatorCoreData::FPropertyAnimatorCoreData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 27 · prototype

```
FPropertyAnimatorCoreData::FPropertyAnimatorCoreData()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-890888"></a>

## FPropertyAnimatorCoreData::FPropertyAnimatorCoreData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 30 · prototype

```
FPropertyAnimatorCoreData::FPropertyAnimatorCoreData(UObject * InObject,FProperty * InMemberProperty,FProperty * InProperty,TSubclassOf<UPropertyAnimatorCoreResolver> InResolverClass=nullptr)
```

[Разбор связанной реализации](symbols-0891.md#sym-890395)

Комментарий исходника

```
Takes the owner, the member property and the inner property inside
```

<a id="sym-890889"></a>

## FPropertyAnimatorCoreData::FPropertyAnimatorCoreData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 33 · prototype

```
FPropertyAnimatorCoreData::FPropertyAnimatorCoreData(UObject * InObject,const TArray<FProperty * > & InChainProperties,TSubclassOf<UPropertyAnimatorCoreResolver> InResolverClass=nullptr)
```

[Разбор связанной реализации](symbols-0891.md#sym-890396)

Комментарий исходника

```
Take the owner and the full property chain, from member property to inner property
```

<a id="sym-890890"></a>

## FPropertyAnimatorCoreData::FPropertyAnimatorCoreData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 36 · prototype

```
FPropertyAnimatorCoreData::FPropertyAnimatorCoreData(UObject * InObject,const TArray<FProperty * > & InChainProperties,FProperty * InProperty,TSubclassOf<UPropertyAnimatorCoreResolver> InResolverClass=nullptr)
```

[Разбор связанной реализации](symbols-0891.md#sym-890397)

Комментарий исходника

```
Take the owner, the property chain until the inner property and lastly the inner property
```

<a id="sym-890891"></a>

## FPropertyAnimatorCoreData::FPropertyAnimatorCoreData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 39 · prototype

```
FPropertyAnimatorCoreData::FPropertyAnimatorCoreData(AActor * InActor,const FString & InPropertyLocatorPath)
```

[Разбор связанной реализации](symbols-0891.md#sym-890398)

Комментарий исходника

```
Takes an actor and a locator path, tries to resolve property and owner
```

<a id="sym-890892"></a>

## FPropertyAnimatorCoreData::IsResolvable

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 42 · prototype

```
bool FPropertyAnimatorCoreData::IsResolvable() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890399)

Комментарий исходника

```
Is this a resolvable property that uses a custom resolver
```

<a id="sym-890893"></a>

## FPropertyAnimatorCoreData::GetPropertyResolver

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 45 · prototype

```
UPropertyAnimatorCoreResolver * FPropertyAnimatorCoreData::GetPropertyResolver() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890400)

Комментарий исходника

```
Get the linked property resolver for resolvable properties
```

<a id="sym-890894"></a>

## FPropertyAnimatorCoreData::GetPropertyResolverClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 48 · prototype

```
TSubclassOf<UPropertyAnimatorCoreResolver> FPropertyAnimatorCoreData::GetPropertyResolverClass() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890401)

Комментарий исходника

```
Get the property resolver class
```

<a id="sym-890895"></a>

## FPropertyAnimatorCoreData::IsResolved

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 51 · function

```
bool FPropertyAnimatorCoreData::IsResolved() const
```

AST · строки 51–54

```
53 Возвращает OwnerWeak.IsValid() && GetMemberProperty()
```

<a id="sym-890896"></a>

## GetTypeHash

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 56 · function

```
uint32 GetTypeHash(const FPropertyAnimatorCoreData & InItem)
```

Возвращает результат GetTypeHash с аргументами InItem.LocatorPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает GetTypeHash(InItem.LocatorPath)
```

<a id="sym-890897"></a>

## FPropertyAnimatorCoreData::operator ==

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 61 · function

```
bool FPropertyAnimatorCoreData::operator ==(const FPropertyAnimatorCoreData & InOther) const
```

Результат определяет оператор == для левого операнда LocatorPath и правого операнда InOther.LocatorPath.

AST · строки 61–64

```
63 Возвращает LocatorPath == InOther.LocatorPath
```

<a id="sym-890898"></a>

## FPropertyAnimatorCoreData::GetOwningActor

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 67 · prototype

```
AActor * FPropertyAnimatorCoreData::GetOwningActor() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890402)

Комментарий исходника

```
Returns the owning actor from this owner object
```

<a id="sym-890899"></a>

## FPropertyAnimatorCoreData::GetOwningComponent

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 70 · prototype

```
UActorComponent * FPropertyAnimatorCoreData::GetOwningComponent() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890403)

Комментарий исходника

```
Returns the owning component from this owner object if any
```

<a id="sym-890900"></a>

## FPropertyAnimatorCoreData::GetOwner

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 73 · function

```
UObject * FPropertyAnimatorCoreData::GetOwner() const
```

Возвращает результат OwnerWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает OwnerWeak.Get()
```

<a id="sym-890901"></a>

## FPropertyAnimatorCoreData::GetOwnerWeak

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 78 · function

```
TWeakObjectPtr<UObject> FPropertyAnimatorCoreData::GetOwnerWeak() const
```

AST · строки 78–81

```
80 Возвращает OwnerWeak
```

<a id="sym-890902"></a>

## FPropertyAnimatorCoreData::GetOuters

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 84 · prototype

```
TArray<UObject * > FPropertyAnimatorCoreData::GetOuters(const UObject * InStopOuter) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890404)

Комментарий исходника

```
Returns chain of owner until it reaches StopOuter
```

<a id="sym-890903"></a>

## FPropertyAnimatorCoreData::GetMemberProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 87 · function

```
FProperty * FPropertyAnimatorCoreData::GetMemberProperty() const
```

AST · строки 87–90

```
89 Возвращает !ChainProperties.IsEmpty() ? ChainProperties[0].Get() : nullptr
```

<a id="sym-890904"></a>

## FPropertyAnimatorCoreData::GetLeafProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 93 · function

```
FProperty * FPropertyAnimatorCoreData::GetLeafProperty() const
```

AST · строки 93–96

```
95 Возвращает !ChainProperties.IsEmpty() ? ChainProperties.Last().Get() : nullptr
```

<a id="sym-890905"></a>

## FPropertyAnimatorCoreData::GetPropertyDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 99 · prototype

```
FString FPropertyAnimatorCoreData::GetPropertyDisplayName() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890405)

Комментарий исходника

```
The friendly display name from the member property to the inner property
```

<a id="sym-890906"></a>

## FPropertyAnimatorCoreData::GetPathHash

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 105 · prototype

```
FString FPropertyAnimatorCoreData::GetPathHash() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890406)

Комментарий исходника

```
DEPRECATED, use GetLocatorPath instead
The full path of a property with its owner
```

<a id="sym-890907"></a>

## FPropertyAnimatorCoreData::GetLocatorPath

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 108 · prototype

```
FString FPropertyAnimatorCoreData::GetLocatorPath() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890407)

Комментарий исходника

```
The path to retrieve owner and property on any actor
```

<a id="sym-890908"></a>

## FPropertyAnimatorCoreData::GetLocatorPathHash

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 111 · prototype

```
FName FPropertyAnimatorCoreData::GetLocatorPathHash() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890408)

Комментарий исходника

```
Hash used to store property, based on the locator path
```

<a id="sym-890909"></a>

## FPropertyAnimatorCoreData::GetMemberPropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 114 · prototype

```
FName FPropertyAnimatorCoreData::GetMemberPropertyName() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890411)

Комментарий исходника

```
The member property name
```

<a id="sym-890910"></a>

## FPropertyAnimatorCoreData::GetMemberPropertyTypeName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 116 · prototype

```
FName FPropertyAnimatorCoreData::GetMemberPropertyTypeName() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890412)

<a id="sym-890911"></a>

## FPropertyAnimatorCoreData::GetLeafPropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 119 · prototype

```
FName FPropertyAnimatorCoreData::GetLeafPropertyName() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890413)

Комментарий исходника

```
The leaf property name
```

<a id="sym-890912"></a>

## FPropertyAnimatorCoreData::GetLeafPropertyTypeName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 121 · prototype

```
FName FPropertyAnimatorCoreData::GetLeafPropertyTypeName() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890414)

<a id="sym-890913"></a>

## FPropertyAnimatorCoreData::GetChainProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 124 · prototype

```
TArray<FProperty * > FPropertyAnimatorCoreData::GetChainProperties() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890415)

Комментарий исходника

```
The chain properties from member to inner property
```

<a id="sym-890914"></a>

## FPropertyAnimatorCoreData::GetChainPropertyNames

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 127 · prototype

```
TArray<FName> FPropertyAnimatorCoreData::GetChainPropertyNames() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890417)

Комментарий исходника

```
The chain property names from member to inner property
```

<a id="sym-890915"></a>

## FPropertyAnimatorCoreData::HasSetter

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 130 · prototype

```
bool FPropertyAnimatorCoreData::HasSetter() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890419)

Комментарий исходника

```
Checks if the property is settable via setter
```

<a id="sym-890916"></a>

## FPropertyAnimatorCoreData::IsParentOf

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 133 · prototype

```
bool FPropertyAnimatorCoreData::IsParentOf(const FPropertyAnimatorCoreData & InOtherProperty) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890420)

Комментарий исходника

```
Checks if we contain this other property directly
```

<a id="sym-890917"></a>

## FPropertyAnimatorCoreData::IsChildOf

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 136 · prototype

```
bool FPropertyAnimatorCoreData::IsChildOf(const FPropertyAnimatorCoreData & InOtherProperty) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890421)

Комментарий исходника

```
Checks if we are contained inside this other property directly
```

<a id="sym-890918"></a>

## FPropertyAnimatorCoreData::IsOwning

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 139 · prototype

```
bool FPropertyAnimatorCoreData::IsOwning(const FPropertyAnimatorCoreData & InOtherProperty) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890422)

Комментарий исходника

```
Checks if we own this other nested property
```

<a id="sym-890919"></a>

## FPropertyAnimatorCoreData::IsTransient

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 142 · prototype

```
bool FPropertyAnimatorCoreData::IsTransient() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890423)

Комментарий исходника

```
Returns true if the owner or the property is transient
```

<a id="sym-890920"></a>

## FPropertyAnimatorCoreData::GetChildOf

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 145 · prototype

```
TOptional<FPropertyAnimatorCoreData> FPropertyAnimatorCoreData::GetChildOf(const FPropertyAnimatorCoreData & InOtherProperty) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890424)

Комментарий исходника

```
Tries to find, based on this property, the direct child of other property
```

<a id="sym-890921"></a>

## FPropertyAnimatorCoreData::GetParent

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 148 · prototype

```
TOptional<FPropertyAnimatorCoreData> FPropertyAnimatorCoreData::GetParent() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890425)

Комментарий исходника

```
Returns the parent of this property if there is one
```

<a id="sym-890922"></a>

## FPropertyAnimatorCoreData::GetRootParent

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 151 · prototype

```
TOptional<FPropertyAnimatorCoreData> FPropertyAnimatorCoreData::GetRootParent() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890426)

Комментарий исходника

```
Returns the top most parent / member property if there is one
```

<a id="sym-890923"></a>

## FPropertyAnimatorCoreData::IsA

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 156 · function

```
bool FPropertyAnimatorCoreData::IsA() const
```

AST · строки 156–164

```
158 Если (const FProperty* LeafProperty = GetLeafProperty())
160   Возвращает LeafProperty->IsA(InPropertyClass::StaticClass())
163 Возвращает false
```

<a id="sym-890924"></a>

## FPropertyAnimatorCoreData::GetChildrenProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 167 · prototype

```
TArray<FPropertyAnimatorCoreData> FPropertyAnimatorCoreData::GetChildrenProperties(int32 InDepthSearch=3) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890427)

Комментарий исходника

```
Gets the children of this property
```

<a id="sym-890925"></a>

## FPropertyAnimatorCoreData::HasA

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 172 · function

```
bool FPropertyAnimatorCoreData::HasA() const
```

AST · строки 172–183

```
174 Перебор — for (const FPropertyAnimatorCoreData& ChildProperty : GetChildrenProperties())
176   Если (ChildProperty.IsA<InPropertyClass>())
178     Возвращает true
182 Возвращает false
```

<a id="sym-890926"></a>

## FPropertyAnimatorCoreData::GetPropertyValuePtr

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 190 · function

```
void FPropertyAnimatorCoreData::GetPropertyValuePtr(OutValueType * OutValue) const
```

Передаёт управление GetPropertyValuePtrInternal с аргументами OutValue. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает GetPropertyValuePtrInternal(OutValue)
```

<a id="sym-890927"></a>

## FPropertyAnimatorCoreData::SetPropertyValuePtr

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 200 · function

```
void FPropertyAnimatorCoreData::SetPropertyValuePtr(InValueType * InValue) const
```

Передаёт управление SetPropertyValuePtrInternal с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает SetPropertyValuePtrInternal(InValue)
```

<a id="sym-890928"></a>

## FPropertyAnimatorCoreData::GetPropertyHandler

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 206 · prototype

```
UPropertyAnimatorCoreHandlerBase * FPropertyAnimatorCoreData::GetPropertyHandler() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890429)

Комментарий исходника

```
Gets the property handler to perform operation on property without knowing the type
```

<a id="sym-890929"></a>

## FPropertyAnimatorCoreData::GeneratePropertyPath

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 209 · prototype

```
void FPropertyAnimatorCoreData::GeneratePropertyPath()
```

[Разбор связанной реализации](symbols-0891.md#sym-890440)

Комментарий исходника

```
Internal use only, (re)creates the property path, locator path, display name
```

<a id="sym-890930"></a>

## FPropertyAnimatorCoreData::CopyPropertyValue

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 212 · prototype

```
void FPropertyAnimatorCoreData::CopyPropertyValue(const FProperty * InProperty,const void * InSrc,void * OutDest)
```

[Разбор связанной реализации](symbols-0891.md#sym-890438)

<a id="sym-890931"></a>

## FPropertyAnimatorCoreData::GetPropertyTypeName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 214 · prototype

```
FName FPropertyAnimatorCoreData::GetPropertyTypeName(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0891.md#sym-890439)

<a id="sym-890932"></a>

## FPropertyAnimatorCoreData::GetPropertyValuePtrInternal

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 217 · prototype

```
void FPropertyAnimatorCoreData::GetPropertyValuePtrInternal(void * OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890430)

Комментарий исходника

```
Internal use only, get property value
```

<a id="sym-890933"></a>

## FPropertyAnimatorCoreData::SetPropertyValuePtrInternal

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 220 · prototype

```
void FPropertyAnimatorCoreData::SetPropertyValuePtrInternal(const void * InValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890432)

Комментарий исходника

```
Internal use only, set property value
```

<a id="sym-890934"></a>

## FPropertyAnimatorCoreData::SetLeafPropertyValuePtrInternal

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 223 · prototype

```
void FPropertyAnimatorCoreData::SetLeafPropertyValuePtrInternal(void * InContainer,const void * InValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890436)

Комментарий исходника

```
Internal use only, set leaf property value
```

<a id="sym-890935"></a>

## FPropertyAnimatorCoreData::GetLeafPropertyValuePtrInternal

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 226 · prototype

```
void FPropertyAnimatorCoreData::GetLeafPropertyValuePtrInternal(const void * InContainer,void * OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890437)

Комментарий исходника

```
Internal use only, get leaf property value
```

<a id="sym-890936"></a>

## FPropertyAnimatorCoreData::ContainerToValuePtr

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 229 · prototype

```
void * FPropertyAnimatorCoreData::ContainerToValuePtr(const void * InContainer,int32 InStartPropertyIndex) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890435)

Комментарий исходника

```
Uses chained properties to resolve from container to
```

<a id="sym-890937"></a>

## FPropertyAnimatorCoreData::FindSetterFunctions

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 232 · prototype

```
bool FPropertyAnimatorCoreData::FindSetterFunctions()
```

[Разбор связанной реализации](symbols-0891.md#sym-890441)

Комментарий исходника

```
Tries to find setter function for this property
```

<a id="sym-890938"></a>

## FPropertyAnimatorCoreData::GeneratePropertyLocatorPath

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 235 · prototype

```
void FPropertyAnimatorCoreData::GeneratePropertyLocatorPath()
```

[Разбор связанной реализации](symbols-0891.md#sym-890409)

Комментарий исходника

```
Creates a single path that contains resolver, owner and properties for (de)serialization
```

<a id="sym-890939"></a>

## FPropertyAnimatorCoreData::GeneratePropertyDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreData.h, строка 238 · prototype

```
void FPropertyAnimatorCoreData::GeneratePropertyDisplayName()
```

[Разбор связанной реализации](symbols-0891.md#sym-890410)

Комментарий исходника

```
Creates the display name for the underlying property
```

<a id="sym-890940"></a>

## UPropertyAnimatorCoreResolver::UPropertyAnimatorCoreResolver

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreResolver.h, строка 22 · function

```
UPropertyAnimatorCoreResolver::UPropertyAnimatorCoreResolver()
```

AST · строки 22–24

```
23 Инициализирует — : UPropertyAnimatorCoreResolver(NAME_None)
24 Пустое тело функции.
```

<a id="sym-890941"></a>

## UPropertyAnimatorCoreResolver::UPropertyAnimatorCoreResolver

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreResolver.h, строка 26 · function

```
UPropertyAnimatorCoreResolver::UPropertyAnimatorCoreResolver(FName InResolverName)
```

AST · строки 26–28

```
27 Инициализирует — : ResolverName(InResolverName)
28 Пустое тело функции.
```

<a id="sym-890942"></a>

## UPropertyAnimatorCoreResolver::FixUpProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreResolver.h, строка 31 · function

```
bool UPropertyAnimatorCoreResolver::FixUpProperty(FPropertyAnimatorCoreData & InOldProperty)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–34

```
33 Возвращает false
```

<a id="sym-890943"></a>

## UPropertyAnimatorCoreResolver::GetTemplateProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreResolver.h, строка 37 · function

```
void UPropertyAnimatorCoreResolver::GetTemplateProperties(UObject * InContext,TSet<FPropertyAnimatorCoreData> & OutProperties,const TArray<FName> * InSearchPath=nullptr)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-890944"></a>

## UPropertyAnimatorCoreResolver::ResolveTemplateProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreResolver.h, строка 40 · function

```
void UPropertyAnimatorCoreResolver::ResolveTemplateProperties(const FPropertyAnimatorCoreData & InTemplateProperty,TArray<FPropertyAnimatorCoreData> & OutProperties,bool bInForEvaluation)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-890945"></a>

## UPropertyAnimatorCoreResolver::GetResolverName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreResolver.h, строка 42 · function

```
FName UPropertyAnimatorCoreResolver::GetResolverName() const
```

AST · строки 42–45

```
44 Возвращает ResolverName
```

<a id="sym-890946"></a>

## UPropertyAnimatorCoreResolver::ImportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreResolver.h, строка 48 · prototype

```
bool UPropertyAnimatorCoreResolver::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0891.md#sym-890442)

Комментарий исходника

```
~ Begin IPropertyAnimatorCorePresetable
```

<a id="sym-890947"></a>

## UPropertyAnimatorCoreResolver::ExportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Properties/PropertyAnimatorCoreResolver.h, строка 49 · prototype

```
bool UPropertyAnimatorCoreResolver::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890443)

<a id="sym-890948"></a>

## UMovieSceneAnimatorSection::UMovieSceneAnimatorSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorSection.h, строка 16 · prototype

```
UMovieSceneAnimatorSection::UMovieSceneAnimatorSection()
```

[Разбор связанной реализации](symbols-0891.md#sym-890455)

<a id="sym-890949"></a>

## UMovieSceneAnimatorSection::SetEvalTimeMode

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorSection.h, строка 18 · prototype

```
void UMovieSceneAnimatorSection::SetEvalTimeMode(EMovieSceneAnimatorEvalTimeMode InMode)
```

[Разбор связанной реализации](symbols-0891.md#sym-890456)

<a id="sym-890950"></a>

## UMovieSceneAnimatorSection::GetEvalTimeMode

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorSection.h, строка 20 · function

```
EMovieSceneAnimatorEvalTimeMode UMovieSceneAnimatorSection::GetEvalTimeMode() const
```

AST · строки 20–23

```
22 Возвращает EvalTimeMode
```

<a id="sym-890951"></a>

## UMovieSceneAnimatorSection::SetCustomStartTime

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorSection.h, строка 25 · prototype

```
void UMovieSceneAnimatorSection::SetCustomStartTime(double InTime)
```

[Разбор связанной реализации](symbols-0891.md#sym-890457)

<a id="sym-890952"></a>

## UMovieSceneAnimatorSection::GetCustomStartTime

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorSection.h, строка 27 · function

```
double UMovieSceneAnimatorSection::GetCustomStartTime() const
```

AST · строки 27–30

```
29 Возвращает CustomStartTime
```

<a id="sym-890953"></a>

## UMovieSceneAnimatorSection::SetCustomEndTime

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorSection.h, строка 32 · prototype

```
void UMovieSceneAnimatorSection::SetCustomEndTime(double InTime)
```

[Разбор связанной реализации](symbols-0891.md#sym-890458)

<a id="sym-890954"></a>

## UMovieSceneAnimatorSection::GetCustomEndTime

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorSection.h, строка 34 · function

```
double UMovieSceneAnimatorSection::GetCustomEndTime() const
```

AST · строки 34–37

```
36 Возвращает CustomEndTime
```

<a id="sym-890955"></a>

## UMovieSceneAnimatorTrack::UMovieSceneAnimatorTrack

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorTrack.h, строка 16 · prototype

```
UMovieSceneAnimatorTrack::UMovieSceneAnimatorTrack()
```

[Разбор связанной реализации](symbols-0891.md#sym-890459)

<a id="sym-890956"></a>

## UMovieSceneAnimatorTrack::SupportsType

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorTrack.h, строка 19 · prototype

```
bool UMovieSceneAnimatorTrack::SupportsType(TSubclassOf<UMovieSceneSection> InSectionClass) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890460)

Комментарий исходника

```
~ Begin UMovieSceneTrack
```

<a id="sym-890957"></a>

## UMovieSceneAnimatorTrack::CreateNewSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorTrack.h, строка 20 · prototype

```
UMovieSceneSection * UMovieSceneAnimatorTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0891.md#sym-890461)

<a id="sym-890958"></a>

## UMovieSceneAnimatorTrack::AddSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorTrack.h, строка 21 · prototype

```
void UMovieSceneAnimatorTrack::AddSection(UMovieSceneSection & InSection)
```

[Разбор связанной реализации](symbols-0891.md#sym-890462)

<a id="sym-890959"></a>

## UMovieSceneAnimatorTrack::GetAllSections

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorTrack.h, строка 22 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneAnimatorTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890463)

<a id="sym-890960"></a>

## UMovieSceneAnimatorTrack::HasSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorTrack.h, строка 23 · prototype

```
bool UMovieSceneAnimatorTrack::HasSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890464)

<a id="sym-890961"></a>

## UMovieSceneAnimatorTrack::IsEmpty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorTrack.h, строка 24 · prototype

```
bool UMovieSceneAnimatorTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890465)

<a id="sym-890962"></a>

## UMovieSceneAnimatorTrack::RemoveAllAnimationData

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorTrack.h, строка 25 · prototype

```
void UMovieSceneAnimatorTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0891.md#sym-890466)

<a id="sym-890963"></a>

## UMovieSceneAnimatorTrack::RemoveSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorTrack.h, строка 26 · prototype

```
void UMovieSceneAnimatorTrack::RemoveSection(UMovieSceneSection & InSection)
```

[Разбор связанной реализации](symbols-0891.md#sym-890467)

<a id="sym-890964"></a>

## UMovieSceneAnimatorTrack::RemoveSectionAt

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorTrack.h, строка 27 · prototype

```
void UMovieSceneAnimatorTrack::RemoveSectionAt(int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-0891.md#sym-890468)

<a id="sym-890965"></a>

## UMovieSceneAnimatorTrack::GetDefaultDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorTrack.h, строка 29 · prototype

```
FText UMovieSceneAnimatorTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890469)

<a id="sym-890966"></a>

## UMovieSceneAnimatorTrack::CreateTemplateForSection

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Sequencer/MovieSceneAnimatorTrack.h, строка 34 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneAnimatorTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890470)

Комментарий исходника

```
~ Begin IMovieSceneTrackTemplateProducer
```

<a id="sym-890967"></a>

## UPropertyAnimatorCoreSubsystem::Get

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 30 · prototype

```
UPropertyAnimatorCoreSubsystem * UPropertyAnimatorCoreSubsystem::Get()
```

[Разбор связанной реализации](symbols-0891.md#sym-890483)

Комментарий исходника

```
Get this subsystem instance
```

<a id="sym-890968"></a>

## UPropertyAnimatorCoreSubsystem::Initialize

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 33 · prototype

```
void UPropertyAnimatorCoreSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0891.md#sym-890479)

Комментарий исходника

```
~ Begin USubsystem
```

<a id="sym-890969"></a>

## UPropertyAnimatorCoreSubsystem::Deinitialize

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 34 · prototype

```
void UPropertyAnimatorCoreSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0891.md#sym-890482)

<a id="sym-890970"></a>

## UPropertyAnimatorCoreSubsystem::RegisterAnimatorClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 38 · prototype

```
bool UPropertyAnimatorCoreSubsystem::RegisterAnimatorClass(const UClass * InAnimatorClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890484)

Комментарий исходника

```
Register the property animator class to allow its usage
```

<a id="sym-890971"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterAnimatorClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 41 · prototype

```
bool UPropertyAnimatorCoreSubsystem::UnregisterAnimatorClass(const UClass * InAnimatorClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890485)

Комментарий исходника

```
Unregister the property animator class to disallow its usage
```

<a id="sym-890972"></a>

## UPropertyAnimatorCoreSubsystem::IsAnimatorClassRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 44 · prototype

```
bool UPropertyAnimatorCoreSubsystem::IsAnimatorClassRegistered(const UClass * InAnimatorClass) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890486)

Комментарий исходника

```
Checks if the property animator class is already registered
```

<a id="sym-890973"></a>

## UPropertyAnimatorCoreSubsystem::GetAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 47 · prototype

```
UPropertyAnimatorCoreBase * UPropertyAnimatorCoreSubsystem::GetAnimatorRegistered(const UClass * InAnimatorClass) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890487)

Комментарий исходника

```
Gets the animator CDO registered from the class
```

<a id="sym-890974"></a>

## UPropertyAnimatorCoreSubsystem::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 50 · prototype

```
bool UPropertyAnimatorCoreSubsystem::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData,bool bInCheckNestedProperties=true) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890488)

Комментарий исходника

```
Returns true if any animator is able to control that property or nested otherwise false
```

<a id="sym-890975"></a>

## UPropertyAnimatorCoreSubsystem::GetPropertyLinkedAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 53 · prototype

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::GetPropertyLinkedAnimators(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890489)

Комментарий исходника

```
Find all animators linked to the property
```

<a id="sym-890976"></a>

## UPropertyAnimatorCoreSubsystem::GetExistingAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 56 · prototype

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::GetExistingAnimators(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890490)

Комментарий исходника

```
Returns a set of existing property animator objects in owner that supports that property
```

<a id="sym-890977"></a>

## UPropertyAnimatorCoreSubsystem::GetExistingAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 57 · prototype

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::GetExistingAnimators(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890491)

<a id="sym-890978"></a>

## UPropertyAnimatorCoreSubsystem::GetAvailableAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 60 · prototype

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::GetAvailableAnimators(const FPropertyAnimatorCoreData * InPropertyData) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890493)

Комментарий исходника

```
Returns a set of property animator CDO that supports that property
```

<a id="sym-890979"></a>

## UPropertyAnimatorCoreSubsystem::GetAvailableAnimators

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 61 · prototype

```
TSet<UPropertyAnimatorCoreBase * > UPropertyAnimatorCoreSubsystem::GetAvailableAnimators() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890494)

<a id="sym-890980"></a>

## UPropertyAnimatorCoreSubsystem::RegisterHandlerClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 64 · prototype

```
bool UPropertyAnimatorCoreSubsystem::RegisterHandlerClass(const UClass * InHandlerClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890510)

Комментарий исходника

```
Register the property handler class to allow its usage
```

<a id="sym-890981"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterHandlerClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 67 · prototype

```
bool UPropertyAnimatorCoreSubsystem::UnregisterHandlerClass(const UClass * InHandlerClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890511)

Комментарий исходника

```
Unregister the property handler class to disallow its usage
```

<a id="sym-890982"></a>

## UPropertyAnimatorCoreSubsystem::IsHandlerClassRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 70 · prototype

```
bool UPropertyAnimatorCoreSubsystem::IsHandlerClassRegistered(const UClass * InHandlerClass) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890512)

Комментарий исходника

```
Checks if the property handler class is already registered
```

<a id="sym-890983"></a>

## UPropertyAnimatorCoreSubsystem::GetHandler

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 73 · prototype

```
UPropertyAnimatorCoreHandlerBase * UPropertyAnimatorCoreSubsystem::GetHandler(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890549)

Комментарий исходника

```
Gets a property handler for this property
```

<a id="sym-890984"></a>

## UPropertyAnimatorCoreSubsystem::RegisterResolverClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 76 · prototype

```
bool UPropertyAnimatorCoreSubsystem::RegisterResolverClass(const UClass * InResolverClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890513)

Комментарий исходника

```
Register a resolver for custom properties
```

<a id="sym-890985"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterResolverClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 79 · prototype

```
bool UPropertyAnimatorCoreSubsystem::UnregisterResolverClass(const UClass * InResolverClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890514)

Комментарий исходника

```
Unregister a resolver
```

<a id="sym-890986"></a>

## UPropertyAnimatorCoreSubsystem::FindResolverByName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 81 · prototype

```
UPropertyAnimatorCoreResolver * UPropertyAnimatorCoreSubsystem::FindResolverByName(FName InResolverName)
```

[Разбор связанной реализации](symbols-0891.md#sym-890515)

<a id="sym-890987"></a>

## UPropertyAnimatorCoreSubsystem::FindResolverByClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 83 · prototype

```
UPropertyAnimatorCoreResolver * UPropertyAnimatorCoreSubsystem::FindResolverByClass(const UClass * InResolverClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890516)

<a id="sym-890988"></a>

## UPropertyAnimatorCoreSubsystem::IsResolverClassRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 86 · prototype

```
bool UPropertyAnimatorCoreSubsystem::IsResolverClassRegistered(const UClass * InResolverClass) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890517)

Комментарий исходника

```
Is this resolver registered
```

<a id="sym-890989"></a>

## UPropertyAnimatorCoreSubsystem::RegisterTimeSourceClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 89 · prototype

```
bool UPropertyAnimatorCoreSubsystem::RegisterTimeSourceClass(UClass * InTimeSourceClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890518)

Комментарий исходника

```
Register a time source class to control clock for animators
```

<a id="sym-890990"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterTimeSourceClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 92 · prototype

```
bool UPropertyAnimatorCoreSubsystem::UnregisterTimeSourceClass(UClass * InTimeSourceClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890519)

Комментарий исходника

```
Unregister a time source class
```

<a id="sym-890991"></a>

## UPropertyAnimatorCoreSubsystem::IsTimeSourceClassRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 95 · prototype

```
bool UPropertyAnimatorCoreSubsystem::IsTimeSourceClassRegistered(UClass * InTimeSourceClass) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890520)

Комментарий исходника

```
Check time source class is registered
```

<a id="sym-890992"></a>

## UPropertyAnimatorCoreSubsystem::GetTimeSourceNames

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 98 · prototype

```
TArray<FName> UPropertyAnimatorCoreSubsystem::GetTimeSourceNames() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890521)

Комментарий исходника

```
Get all time source names available
```

<a id="sym-890993"></a>

## UPropertyAnimatorCoreSubsystem::GetTimeSources

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 101 · prototype

```
TArray<UPropertyAnimatorCoreTimeSourceBase * > UPropertyAnimatorCoreSubsystem::GetTimeSources() const
```

[Разбор связанной реализации](symbols-0891.md#sym-890522)

Комментарий исходника

```
Get all time sources available
```

<a id="sym-890994"></a>

## UPropertyAnimatorCoreSubsystem::GetTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 104 · prototype

```
UPropertyAnimatorCoreTimeSourceBase * UPropertyAnimatorCoreSubsystem::GetTimeSource(FName InTimeSourceName) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890525)

Комментарий исходника

```
Get a registered time source using its name
```

<a id="sym-890995"></a>

## UPropertyAnimatorCoreSubsystem::CreateNewTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 107 · prototype

```
UPropertyAnimatorCoreTimeSourceBase * UPropertyAnimatorCoreSubsystem::CreateNewTimeSource(FName InTimeSourceName,UObject * InOwner)
```

[Разбор связанной реализации](symbols-0891.md#sym-890526)

Комментарий исходника

```
Create a new time source for an animator
```

<a id="sym-890996"></a>

## UPropertyAnimatorCoreSubsystem::RegisterPresetClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 110 · prototype

```
bool UPropertyAnimatorCoreSubsystem::RegisterPresetClass(const UClass * InPresetClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890527)

Комментарий исходника

```
Register a preset class
```

<a id="sym-890997"></a>

## UPropertyAnimatorCoreSubsystem::UnregisterPresetClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 113 · prototype

```
bool UPropertyAnimatorCoreSubsystem::UnregisterPresetClass(const UClass * InPresetClass)
```

[Разбор связанной реализации](symbols-0891.md#sym-890528)

Комментарий исходника

```
Unregister a preset class
```

<a id="sym-890998"></a>

## UPropertyAnimatorCoreSubsystem::IsPresetClassRegistered

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 116 · prototype

```
bool UPropertyAnimatorCoreSubsystem::IsPresetClassRegistered(const UClass * InPresetClass) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890529)

Комментарий исходника

```
Is this preset class registered
```

<a id="sym-890999"></a>

## UPropertyAnimatorCoreSubsystem::GetAvailablePresets

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 119 · prototype

```
TSet<UPropertyAnimatorCorePresetBase * > UPropertyAnimatorCoreSubsystem::GetAvailablePresets(TSubclassOf<UPropertyAnimatorCorePresetBase> InPresetClass) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890530)

Комментарий исходника

```
Get all registered preset available
```

<a id="sym-891000"></a>

## UPropertyAnimatorCoreSubsystem::GetSupportedPresets

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Public/Subsystems/PropertyAnimatorCoreSubsystem.h, строка 122 · prototype

```
TSet<UPropertyAnimatorCorePresetBase * > UPropertyAnimatorCoreSubsystem::GetSupportedPresets(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSubclassOf<UPropertyAnimatorCorePresetBase> InPresetClass) const
```

[Разбор связанной реализации](symbols-0891.md#sym-890533)

Комментарий исходника

```
Gets all supported presets for a specific animator and actor
```

