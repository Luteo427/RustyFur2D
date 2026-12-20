# Записи 746001–747000

[По модулям](README.md) · [Предыдущий том](symbols-0746.md) · [Следующий том](symbols-0748.md)

<a id="sym-746001"></a>

## FSmartObjectsModule::StartupModule

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectsModule.cpp, строка 23 · prototype

```
void FSmartObjectsModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-746002"></a>

## FSmartObjectsModule::ShutdownModule

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectsModule.cpp, строка 24 · prototype

```
void FSmartObjectsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0747.md#sym-746004)

<a id="sym-746003"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectsModule.cpp, строка 27 · function

```
IMPLEMENT_MODULE(FSmartObjectsModule,SmartObjectsModule)
```

Границы Ctags · строки 27–55

```
31 Объявляет — TArray<FCoreRedirect> Redirects;
32 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Class, TEXT("/Script/SmartObjectsModule.SmartObjectBehaviorConfigBase"), TEXT("/Script/SmartObjectsModule.SmartObjectBehaviorDefinition"))
34 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Struct, TEXT("/Script/SmartObjectsModule.SmartObjectSlot"), TEXT("/Script/SmartObjectsModule.SmartObjectSlotDefinition"))
35 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Struct, TEXT("SmartObjectSlot"), TEXT("/Script/SmartObjectsModule.SmartObjectSlotDefinition"))
36 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Struct, TEXT("/Script/SmartObjectsModule.SmartObjectID"), TEXT("/Script/SmartObjectsModule.SmartObjectHandle"))
37 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Struct, TEXT("SmartObjectID"), TEXT("/Script/SmartObjectsModule.SmartObjectHandle"))
39 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Property, TEXT("/Script/SmartObjectsModule.SmartObjectDefinition.DefaultBehaviorConfigurations"), TEXT("/Script/SmartObjectsModule.SmartObjectDefinition.DefaultBehaviorDefinitions"))
40 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Property, TEXT("/Script/SmartObjectsModule.SmartObjectRequestFilter.BehaviorConfigurationClass"), TEXT("/Script/SmartObjectsModule.SmartObjectRequestFilter.BehaviorDefinitionClass_DEPRECATED"))
41 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Property, TEXT("/Script/SmartObjectsModule.SmartObjectRequestFilter.BehaviorDefinitionClass"), TEXT("/Script/SmartObjectsModule.SmartObjectRequestFilter.BehaviorDefinitionClass_DEPRECATED"))
42 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Property, TEXT("/Script/SmartObjectsModule.SmartObjectSlot.BehaviorConfigurations"), TEXT("/Script/SmartObjectsModule.SmartObjectSlot.BehaviorDefinitions"))
43 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Property, TEXT("/Script/SmartObjectsModule.SmartObjectComponent.RegisteredID"), TEXT("/Script/SmartObjectsModule.SmartObjectComponent.RegisteredHandle"))
44 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Property, TEXT("/Script/SmartObjectsModule.SmartObjectCollectionEntry.ID"), TEXT("/Script/SmartObjectsModule.SmartObjectCollectionEntry.Handle"))
46 Вызывает FCoreRedirects::AddRedirectList(Redirects, TEXT("SmartObjectsModule"))
48 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER_MENU && WITH_SMARTOBJECT_DEBUG
49   Объявляет — IGameplayDebugger& GameplayDebuggerModule = IGameplayDebugger::Get();
50   Вызывает GameplayDebuggerModule.RegisterCategory("SmartObject", IGameplayDebugger::FOnGetCategory::CreateStatic(&FGameplayDebuggerCategory_SmartObject::MakeInstance), EGameplayDebuggerCategoryState::EnabledInGameAndSimulate)
53   Вызывает GameplayDebuggerModule.NotifyCategoriesChanged()
```

<a id="sym-746004"></a>

## FSmartObjectsModule::ShutdownModule

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/SmartObjectsModule.cpp, строка 57 · function

```
void FSmartObjectsModule::ShutdownModule()
```

AST · строки 57–67

```
59 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER_MENU && WITH_SMARTOBJECT_DEBUG
60   Если (IGameplayDebugger::IsAvailable())
62     Объявляет — IGameplayDebugger& GameplayDebuggerModule = IGameplayDebugger::Get();
63     Вызывает GameplayDebuggerModule.UnregisterCategory("SmartObject")
64     Вызывает GameplayDebuggerModule.NotifyCategoriesChanged()
```

<a id="sym-746005"></a>

## FSmartObjectWorldConditionObjectTagQuery::GetDescription

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/SmartObjectWorldConditionObjectTagQuery.cpp, строка 11 · function

```
FText FSmartObjectWorldConditionObjectTagQuery::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ObjectTagQueryDesc", "Match Runtime Object Tags". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("ObjectTagQueryDesc", "Match Runtime Object Tags")
```

<a id="sym-746006"></a>

## FSmartObjectWorldConditionObjectTagQuery::Initialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/SmartObjectWorldConditionObjectTagQuery.cpp, строка 16 · function

```
bool FSmartObjectWorldConditionObjectTagQuery::Initialize(const UWorldConditionSchema & Schema)
```

AST · строки 16–30

```
18 Объявляет — const USmartObjectWorldConditionSchema* SmartObjectSchema = Cast<USmartObjectWorldConditionSchema>(&Schema);
19 Если (!SmartObjectSchema)
21   Вызывает UE_LOGF(LogSmartObject, Error, "SmartObjectWorldConditionObjectTagQuery: Expecting schema based on SmartObjectWorldConditionSchema.")
22   Возвращает false
25 Записывает в SubsystemRef значение SmartObjectSchema->GetSubsystemRef()
26 Записывает в ObjectHandleRef значение SmartObjectSchema->GetSmartObjectHandleRef()
27 Записывает в bCanCacheResult значение Schema.GetContextDataTypeByRef(ObjectHandleRef) == EWorldConditionContextDataType::Persistent
29 Возвращает true
```

<a id="sym-746007"></a>

## FSmartObjectWorldConditionObjectTagQuery::Activate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/SmartObjectWorldConditionObjectTagQuery.cpp, строка 32 · function

```
bool FSmartObjectWorldConditionObjectTagQuery::Activate(const FWorldConditionContext & Context) const
```

AST · строки 32–64

```
34 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = Context.GetContextDataPtr<USmartObjectSubsystem>(SubsystemRef);
35 Вызывает check(SmartObjectSubsystem)
38 Если (Context.GetContextDataType(ObjectHandleRef) == EWorldConditionContextDataType::Persistent)
40   Если (const FSmartObjectHandle* ObjectHandle = Context.GetContextDataPtr<FSmartObjectHandle>(ObjectHandleRef))
42     Если (FOnSmartObjectEvent* Delegate = SmartObjectSubsystem->GetEventDelegate(*ObjectHandle))
44       Объявляет — FStateType& State = Context.GetState(*this);
45       Записывает в State.DelegateHandle значение Delegate->AddLambda([InvalidationHandle = Context.GetInvalidationHandle(*this)](const FSmartObjectEventData& Event) { if (Event.SlotHandle.IsValid() == false && (Event.Reason == ESmartObjectChangeReason::OnTagAdded || Event.Reason == ESmartObjectChangeReason::OnTagRemoved)) { InvalidationHandle.InvalidateResult(); } })
55       Возвращает true
59   Возвращает false
63 Возвращает true
```

<a id="sym-746008"></a>

## FSmartObjectWorldConditionObjectTagQuery::Activate::__anon5a718c110102

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/SmartObjectWorldConditionObjectTagQuery.cpp, строка 46 · function

```
FSmartObjectWorldConditionObjectTagQuery::Activate::__anon5a718c110102(const FSmartObjectEventData& Event)
```

Лямбда AST · строки 46–53

```
45 Захват лямбды — [InvalidationHandle = Context.GetInvalidationHandle(*this)]
47 Если (Event.SlotHandle.IsValid() == false && (Event.Reason == ESmartObjectChangeReason::OnTagAdded || Event.Reason == ESmartObjectChangeReason::OnTagRemoved))
51   Вызывает InvalidationHandle.InvalidateResult()
```

<a id="sym-746009"></a>

## FSmartObjectWorldConditionObjectTagQuery::IsTrue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/SmartObjectWorldConditionObjectTagQuery.cpp, строка 66 · function

```
FWorldConditionResult FSmartObjectWorldConditionObjectTagQuery::IsTrue(const FWorldConditionContext & Context) const
```

AST · строки 66–82

```
68 Объявляет — const USmartObjectSubsystem* SmartObjectSubsystem = Context.GetContextDataPtr<USmartObjectSubsystem>(SubsystemRef);
69 Вызывает check(SmartObjectSubsystem)
71 Объявляет — FWorldConditionResult Result(EWorldConditionResultValue::IsFalse, bCanCacheResult);
72 Если (const FSmartObjectHandle* ObjectHandle = Context.GetContextDataPtr<FSmartObjectHandle>(ObjectHandleRef))
74   Объявляет — const FGameplayTagContainer& ObjectTags = SmartObjectSubsystem->GetInstanceTags(*ObjectHandle);
75   Если (TagQuery.Matches(ObjectTags))
77     Записывает в Result.Value значение EWorldConditionResultValue::IsTrue
81 Возвращает Result
```

<a id="sym-746010"></a>

## FSmartObjectWorldConditionObjectTagQuery::Deactivate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/SmartObjectWorldConditionObjectTagQuery.cpp, строка 84 · function

```
void FSmartObjectWorldConditionObjectTagQuery::Deactivate(const FWorldConditionContext & Context) const
```

AST · строки 84–102

```
86 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = Context.GetContextDataPtr<USmartObjectSubsystem>(SubsystemRef);
87 Вызывает check(SmartObjectSubsystem)
89 Объявляет — FStateType& State = Context.GetState(*this);
91 Если (State.DelegateHandle.IsValid())
93   Если (const FSmartObjectHandle* ObjectHandle = Context.GetContextDataPtr<FSmartObjectHandle>(ObjectHandleRef))
95     Если (FOnSmartObjectEvent* Delegate = SmartObjectSubsystem->GetEventDelegate(*ObjectHandle))
97       Вызывает Delegate->Remove(State.DelegateHandle)
100   Вызывает State.DelegateHandle.Reset()
```

<a id="sym-746011"></a>

## USmartObjectWorldConditionSchema::USmartObjectWorldConditionSchema

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/SmartObjectWorldConditionSchema.cpp, строка 9 · function

```
USmartObjectWorldConditionSchema::USmartObjectWorldConditionSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–17

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в UserActorRef значение AddContextDataDesc(TEXT("UserActor"), AActor::StaticClass(), EWorldConditionContextDataType::Dynamic)
13 Записывает в SmartObjectActorRef значение AddContextDataDesc(TEXT("SmartObjectActor"), AActor::StaticClass(), EWorldConditionContextDataType::Persistent)
14 Записывает в SmartObjectHandleRef значение AddContextDataDesc(TEXT("SmartObjectHandle"), FSmartObjectHandle::StaticStruct(), EWorldConditionContextDataType::Persistent)
15 Записывает в SlotHandleRef значение AddContextDataDesc(TEXT("SlotHandle"), FSmartObjectSlotHandle::StaticStruct(), EWorldConditionContextDataType::Persistent)
16 Записывает в SubsystemRef значение AddContextDataDesc(TEXT("Subsystem"), USmartObjectSubsystem::StaticClass(), EWorldConditionContextDataType::Persistent)
```

<a id="sym-746012"></a>

## USmartObjectWorldConditionSchema::IsStructAllowed

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/SmartObjectWorldConditionSchema.cpp, строка 19 · function

```
bool USmartObjectWorldConditionSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

AST · строки 19–26

```
21 Вызывает check(InScriptStruct)
22 Возвращает Super::IsStructAllowed(InScriptStruct) || InScriptStruct->IsChildOf(TBaseStructure<FWorldConditionCommonBase>::Get()) || InScriptStruct->IsChildOf(TBaseStructure<FWorldConditionCommonActorBase>::Get()) || InScriptStruct->IsChildOf(TBaseStructure<FSmartObjectWorldConditionBase>::Get())
```

<a id="sym-746013"></a>

## FSmartObjectWorldConditionSlotTagQuery::GetDescription

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/SmartObjectWorldConditionSlotTagQuery.cpp, строка 11 · function

```
FText FSmartObjectWorldConditionSlotTagQuery::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "SlotTagQueryDesc", "Match Runtime Slot Tags". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("SlotTagQueryDesc", "Match Runtime Slot Tags")
```

<a id="sym-746014"></a>

## FSmartObjectWorldConditionSlotTagQuery::Initialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/SmartObjectWorldConditionSlotTagQuery.cpp, строка 16 · function

```
bool FSmartObjectWorldConditionSlotTagQuery::Initialize(const UWorldConditionSchema & Schema)
```

AST · строки 16–30

```
18 Объявляет — const USmartObjectWorldConditionSchema* SmartObjectSchema = Cast<USmartObjectWorldConditionSchema>(&Schema);
19 Если (!SmartObjectSchema)
21   Вызывает UE_LOGF(LogSmartObject, Error, "SmartObjectWorldConditionSlotTagQuery: Expecting schema based on SmartObjectWorldConditionSchema.")
22   Возвращает false
25 Записывает в SubsystemRef значение SmartObjectSchema->GetSubsystemRef()
26 Записывает в SlotHandleRef значение SmartObjectSchema->GetSlotHandleRef()
27 Записывает в bCanCacheResult значение Schema.GetContextDataTypeByRef(SlotHandleRef) == EWorldConditionContextDataType::Persistent
29 Возвращает true
```

<a id="sym-746015"></a>

## FSmartObjectWorldConditionSlotTagQuery::Activate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/SmartObjectWorldConditionSlotTagQuery.cpp, строка 32 · function

```
bool FSmartObjectWorldConditionSlotTagQuery::Activate(const FWorldConditionContext & Context) const
```

AST · строки 32–65

```
34 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = Context.GetContextDataPtr<USmartObjectSubsystem>(SubsystemRef);
35 Вызывает check(SmartObjectSubsystem)
38 Если (Context.GetContextDataType(SlotHandleRef) == EWorldConditionContextDataType::Persistent)
40   Если (const FSmartObjectSlotHandle* SlotHandle = Context.GetContextDataPtr<FSmartObjectSlotHandle>(SlotHandleRef))
42     Если (FOnSmartObjectEvent* SlotDelegate = SmartObjectSubsystem->GetSlotEventDelegate(*SlotHandle))
44       Объявляет — FStateType& State = Context.GetState(*this);
45       Записывает в State.SlotHandle значение *SlotHandle
46       Записывает в State.DelegateHandle значение SlotDelegate->AddLambda([InvalidationHandle = Context.GetInvalidationHandle(*this), TargetSlot = *SlotHandle](const FSmartObjectEventData& Event) { if (TargetSlot == Event.SlotHandle && (Event.Reason == ESmartObjectChangeReason::OnTagAdded || Event.Reason == ESmartObjectChangeReason::OnTagRemoved)) { InvalidationHandle.InvalidateResult(); } })
56       Возвращает true
60   Возвращает false
64 Возвращает true
```

<a id="sym-746016"></a>

## FSmartObjectWorldConditionSlotTagQuery::Activate::__anon33990a5c0102

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/SmartObjectWorldConditionSlotTagQuery.cpp, строка 47 · function

```
FSmartObjectWorldConditionSlotTagQuery::Activate::__anon33990a5c0102(const FSmartObjectEventData& Event)
```

Лямбда AST · строки 47–54

```
46 Захват лямбды — [InvalidationHandle = Context.GetInvalidationHandle(*this), TargetSlot = *SlotHandle]
48 Если (TargetSlot == Event.SlotHandle && (Event.Reason == ESmartObjectChangeReason::OnTagAdded || Event.Reason == ESmartObjectChangeReason::OnTagRemoved))
52   Вызывает InvalidationHandle.InvalidateResult()
```

<a id="sym-746017"></a>

## FSmartObjectWorldConditionSlotTagQuery::IsTrue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/SmartObjectWorldConditionSlotTagQuery.cpp, строка 67 · function

```
FWorldConditionResult FSmartObjectWorldConditionSlotTagQuery::IsTrue(const FWorldConditionContext & Context) const
```

AST · строки 67–83

```
69 Объявляет — const USmartObjectSubsystem* SmartObjectSubsystem = Context.GetContextDataPtr<USmartObjectSubsystem>(SubsystemRef);
70 Вызывает check(SmartObjectSubsystem)
72 Объявляет — FWorldConditionResult Result(EWorldConditionResultValue::IsFalse, bCanCacheResult);
73 Если (const FSmartObjectSlotHandle* SlotHandle = Context.GetContextDataPtr<FSmartObjectSlotHandle>(SlotHandleRef))
75   Объявляет — const FGameplayTagContainer& SlotTags = SmartObjectSubsystem->GetSlotTags(*SlotHandle);
76   Если (TagQuery.Matches(SlotTags))
78     Записывает в Result.Value значение EWorldConditionResultValue::IsTrue
82 Возвращает Result
```

<a id="sym-746018"></a>

## FSmartObjectWorldConditionSlotTagQuery::Deactivate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/SmartObjectWorldConditionSlotTagQuery.cpp, строка 85 · function

```
void FSmartObjectWorldConditionSlotTagQuery::Deactivate(const FWorldConditionContext & Context) const
```

AST · строки 85–101

```
87 Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = Context.GetContextDataPtr<USmartObjectSubsystem>(SubsystemRef);
88 Вызывает check(SmartObjectSubsystem)
90 Объявляет — FStateType& State = Context.GetState(*this);
92 Если (State.DelegateHandle.IsValid() && State.SlotHandle.IsValid())
94   Если (FOnSmartObjectEvent* SlotDelegate = SmartObjectSubsystem->GetSlotEventDelegate(State.SlotHandle))
96     Вызывает SlotDelegate->Remove(State.DelegateHandle)
98   Вызывает State.DelegateHandle.Reset()
99   Записывает в State.SlotHandle значение FSmartObjectSlotHandle()
```

<a id="sym-746019"></a>

## FWorldCondition_SmartObjectActorTagQuery::GetDescription

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/WorldCondition_SmartObjectActorTagQuery.cpp, строка 16 · function

```
FText FWorldCondition_SmartObjectActorTagQuery::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ActorTagQueryDesc", "Match SmartObject Actor Tags". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("ActorTagQueryDesc", "Match SmartObject Actor Tags")
```

<a id="sym-746020"></a>

## FWorldCondition_SmartObjectActorTagQuery::Initialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/WorldCondition_SmartObjectActorTagQuery.cpp, строка 21 · function

```
bool FWorldCondition_SmartObjectActorTagQuery::Initialize(const UWorldConditionSchema & Schema)
```

AST · строки 21–35

```
23 Объявляет — const USmartObjectWorldConditionSchema* SmartObjectSchema = Cast<USmartObjectWorldConditionSchema>(&Schema);
24 Если (SmartObjectSchema == nullptr)
26   Вызывает UE_LOGF(LogSmartObject, Error, "[%s] Expecting schema based on %ls.", __FUNCTION__, *USmartObjectWorldConditionSchema::StaticClass()->GetName())
27   Возвращает false
30 Записывает в SmartObjectActorRef значение SmartObjectSchema->GetSmartObjectActorRef()
32 Записывает в bCanCacheResult значение Schema.GetContextDataTypeByRef(SmartObjectActorRef) == EWorldConditionContextDataType::Persistent
34 Возвращает true
```

<a id="sym-746021"></a>

## FWorldCondition_SmartObjectActorTagQuery::Activate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/WorldCondition_SmartObjectActorTagQuery.cpp, строка 37 · function

```
bool FWorldCondition_SmartObjectActorTagQuery::Activate(const FWorldConditionContext & Context) const
```

AST · строки 37–86

```
39 Если (!SmartObjectActorRef.IsValid())
41   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogWorldCondition, Error, TEXT("[%s] The provided 'SmartObjectActorRef' is not set! Owner: %s ; SmartObjectActorRef: %s"), ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(Context.GetOwner()), *SmartObjectActorRef.GetName().ToString())
44   Возвращает false
47 Объявляет — const AActor* const SmartObjectActor = Context.GetContextDataPtr<AActor>(SmartObjectActorRef);
49 Если (TagQuery.IsEmpty())
51   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogWorldCondition, Error, TEXT("[%s] The provided 'TagQuery' is empty! Owner: %s ; SmartObjectActor: %s"), ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(Context.GetOwner()), *GetNameSafe(SmartObjectActor))
54   Возвращает false
57 Если (bCanCacheResult)
59   Если (UAbilitySystemComponent* const AbilitySystemComponent = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(SmartObjectActor))
61     Объявляет — FStateType& State = Context.GetState(*this);
62     Вызывает ensure(!State.DelegateHandle.IsValid())
64     Записывает в State.DelegateHandle значение AbilitySystemComponent->RegisterGenericGameplayTagEvent().AddLambda([this, InvalidationHandle = Context.GetInvalidationHandle(*this)](const FGameplayTag InTag, int32) { // Get the list of all unique gameplay tags referenced by the query so we can invalidate our result if the added/removed tag is one of them. TArray<FGameplayTag> QueryTags; TagQuery.GetGameplayTagArray(QueryTags); if (QueryTags.Contains(InTag)) { InvalidationHandle.InvalidateResult(); } })
75   Иначе
75     Если (Cast<IGameplayTagAssetInterface>(SmartObjectActor) == nullptr)
77       Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogWorldCondition, Error, TEXT("[%s] The provided 'SmartObjectActor' does not implement IGameplayTagAssetInterface or does not have an AbilitySystemComponent. Owner: %s ; SmartObjectActor: %s"), ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(Context.GetOwner()), *GetNameSafe(SmartObjectActor))
81       Возвращает false
85 Возвращает true
```

<a id="sym-746022"></a>

## FWorldCondition_SmartObjectActorTagQuery::Activate::__anona451d8b20102

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/WorldCondition_SmartObjectActorTagQuery.cpp, строка 65 · function

```
FWorldCondition_SmartObjectActorTagQuery::Activate::__anona451d8b20102(const FGameplayTag InTag, int32)
```

Лямбда AST · строки 65–73

```
64 Захват лямбды — [this, InvalidationHandle = Context.GetInvalidationHandle(*this)]
67 Объявляет — TArray<FGameplayTag> QueryTags;
68 Вызывает TagQuery.GetGameplayTagArray(QueryTags)
69 Если (QueryTags.Contains(InTag))
71   Вызывает InvalidationHandle.InvalidateResult()
```

<a id="sym-746023"></a>

## FWorldCondition_SmartObjectActorTagQuery::IsTrue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/WorldCondition_SmartObjectActorTagQuery.cpp, строка 88 · function

```
FWorldConditionResult FWorldCondition_SmartObjectActorTagQuery::IsTrue(const FWorldConditionContext & Context) const
```

AST · строки 88–114

```
90 Объявляет — const AActor* const SmartObjectActor = Context.GetContextDataPtr<AActor>(SmartObjectActorRef);
91 Объявляет — const IGameplayTagAssetInterface* GameplayTagAssetInterface = Cast<IGameplayTagAssetInterface>(SmartObjectActor);
92 Если (GameplayTagAssetInterface == nullptr)
94   Если (const UAbilitySystemComponent* const AbilitySystemComponent = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(SmartObjectActor))
96     Записывает в GameplayTagAssetInterface значение AbilitySystemComponent
100 Объявляет — FStateType& State = Context.GetState(*this);
101 Объявляет — const bool bResultCanBeCached = State.DelegateHandle.IsValid();
102 Объявляет — FWorldConditionResult Result(EWorldConditionResultValue::IsFalse, bResultCanBeCached);
103 Если (GameplayTagAssetInterface != nullptr)
105   Объявляет — FGameplayTagContainer Tags;
106   Вызывает GameplayTagAssetInterface->GetOwnedGameplayTags(Tags)
107   Если (TagQuery.Matches(Tags))
109     Записывает в Result.Value значение EWorldConditionResultValue::IsTrue
113 Возвращает Result
```

<a id="sym-746024"></a>

## FWorldCondition_SmartObjectActorTagQuery::Deactivate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Private/WorldConditions/WorldCondition_SmartObjectActorTagQuery.cpp, строка 116 · function

```
void FWorldCondition_SmartObjectActorTagQuery::Deactivate(const FWorldConditionContext & Context) const
```

AST · строки 116–130

```
118 Объявляет — FStateType& State = Context.GetState(*this);
120 Если (State.DelegateHandle.IsValid())
122   Объявляет — const AActor* const SmartObjectActor = Context.GetContextDataPtr<AActor>(SmartObjectActorRef);
123   Если (UAbilitySystemComponent* const AbilitySystemComponent = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(SmartObjectActor))
125     Вызывает AbilitySystemComponent->RegisterGenericGameplayTagEvent().Remove(State.DelegateHandle)
128   Вызывает State.DelegateHandle.Reset()
```

<a id="sym-746025"></a>

## FSmartObjectAnnotation_SlotUserCollision::DrawVisualization

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectAnnotation_SlotUserCollision.h, строка 20 · prototype

```
UE_API void FSmartObjectAnnotation_SlotUserCollision::DrawVisualization(FSmartObjectVisualizationContext & VisContext) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745415)

<a id="sym-746026"></a>

## FSmartObjectAnnotation_SlotUserCollision::DrawVisualizationHUD

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectAnnotation_SlotUserCollision.h, строка 21 · prototype

```
UE_API void FSmartObjectAnnotation_SlotUserCollision::DrawVisualizationHUD(FSmartObjectVisualizationContext & VisContext) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745416)

<a id="sym-746027"></a>

## FSmartObjectAnnotation_SlotUserCollision::GetColliders

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectAnnotation_SlotUserCollision.h, строка 24 · prototype

```
UE_API void FSmartObjectAnnotation_SlotUserCollision::GetColliders(const FSmartObjectUserCapsuleParams & UserCapsule,const FTransform & SlotTransform,TArray<FSmartObjectAnnotationCollider> & OutColliders) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745418)

<a id="sym-746028"></a>

## FSmartObjectAnnotation_SlotUserCollision::CollectDataForGameplayDebugger

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectAnnotation_SlotUserCollision.h, строка 27 · prototype

```
UE_API void FSmartObjectAnnotation_SlotUserCollision::CollectDataForGameplayDebugger(FSmartObjectAnnotationGameplayDebugContext & DebugContext) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745417)

<a id="sym-746029"></a>

## FSmartObjectSlotEntranceAnnotation::FSmartObjectSlotEntranceAnnotation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 51 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSmartObjectSlotEntranceAnnotation::FSmartObjectSlotEntranceAnnotation()
```

AST · строки 51–57

```
52 Инициализирует — : bIsEntry(true) , bIsExit(true) , bTraceGroundLocation(true) , bCheckTransitionTrajectory(false)
56 Пустое тело функции.
```

<a id="sym-746030"></a>

## FSmartObjectSlotEntranceAnnotation::FSmartObjectSlotEntranceAnnotation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 58 · prototype

```
FSmartObjectSlotEntranceAnnotation::FSmartObjectSlotEntranceAnnotation(const FSmartObjectSlotEntranceAnnotation &)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746031"></a>

## FSmartObjectSlotEntranceAnnotation::FSmartObjectSlotEntranceAnnotation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 59 · prototype

```
FSmartObjectSlotEntranceAnnotation::FSmartObjectSlotEntranceAnnotation(FSmartObjectSlotEntranceAnnotation &&)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746032"></a>

## FSmartObjectSlotEntranceAnnotation::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 60 · prototype

```
FSmartObjectSlotEntranceAnnotation & FSmartObjectSlotEntranceAnnotation::operator =(const FSmartObjectSlotEntranceAnnotation &)
```

Явное объявление · строки 60–60

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-746033"></a>

## FSmartObjectSlotEntranceAnnotation::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 61 · prototype

```
FSmartObjectSlotEntranceAnnotation & FSmartObjectSlotEntranceAnnotation::operator =(FSmartObjectSlotEntranceAnnotation &&)
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-746034"></a>

## FSmartObjectSlotEntranceAnnotation::DrawVisualization

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 65 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS void FSmartObjectSlotEntranceAnnotation::DrawVisualization(FSmartObjectVisualizationContext & VisContext) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745425)

<a id="sym-746035"></a>

## FSmartObjectSlotEntranceAnnotation::DrawVisualizationHUD

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 66 · prototype

```
UE_API void FSmartObjectSlotEntranceAnnotation::DrawVisualizationHUD(FSmartObjectVisualizationContext & VisContext) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745426)

<a id="sym-746036"></a>

## FSmartObjectSlotEntranceAnnotation::AdjustWorldTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 67 · prototype

```
UE_API void FSmartObjectSlotEntranceAnnotation::AdjustWorldTransform(const FTransform & SlotTransform,const FVector & DeltaTranslation,const FRotator & DeltaRotation)
```

[Разбор связанной реализации](symbols-0746.md#sym-745427)

<a id="sym-746037"></a>

## FSmartObjectSlotEntranceAnnotation::HasTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 70 · function

```
bool FSmartObjectSlotEntranceAnnotation::HasTransform() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-746038"></a>

## FSmartObjectSlotEntranceAnnotation::GetAnnotationWorldTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 71 · prototype

```
UE_API FTransform FSmartObjectSlotEntranceAnnotation::GetAnnotationWorldTransform(const FTransform & SlotTransform) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745429)

<a id="sym-746039"></a>

## FSmartObjectSlotEntranceAnnotation::GetWorldLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 72 · prototype

```
UE_API FVector FSmartObjectSlotEntranceAnnotation::GetWorldLocation(const FTransform & SlotTransform) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745430)

<a id="sym-746040"></a>

## FSmartObjectSlotEntranceAnnotation::GetWorldRotation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 73 · prototype

```
UE_API FRotator FSmartObjectSlotEntranceAnnotation::GetWorldRotation(const FTransform & SlotTransform) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745431)

<a id="sym-746041"></a>

## FSmartObjectSlotEntranceAnnotation::GetTrajectoryColliders

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 76 · prototype

```
UE_API void FSmartObjectSlotEntranceAnnotation::GetTrajectoryColliders(const FTransform & SlotTransform,TArray<FSmartObjectAnnotationCollider> & OutColliders) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745428)

Комментарий исходника

```
@returns array of colliders that should free of collisions with world for this entrance to be used.
```

<a id="sym-746042"></a>

## FSmartObjectSlotEntranceAnnotation::PostSerialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 79 · prototype

```
UE_API void FSmartObjectSlotEntranceAnnotation::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0746.md#sym-745432)

<a id="sym-746043"></a>

## FSmartObjectSlotEntranceAnnotation::CollectDataForGameplayDebugger

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 83 · prototype

```
UE_API void FSmartObjectSlotEntranceAnnotation::CollectDataForGameplayDebugger(FSmartObjectAnnotationGameplayDebugContext & DebugContext) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745433)

<a id="sym-746044"></a>

## UE::SmartObject::Annotations::GetNavDataForActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 156 · prototype

```
const ANavigationData * UE::SmartObject::Annotations::GetNavDataForActor(const UWorld & World,const AActor * UserActor)
```

[Разбор связанной реализации](symbols-0746.md#sym-745420)

Комментарий исходника

```
@returns navigation data for a specific actor. Similar to FNavigationSystem::GetNavDataForActor() but allows to pass custom world.
```

<a id="sym-746045"></a>

## UE::SmartObject::Annotations::ProjectNavigationLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 168 · prototype

```
bool UE::SmartObject::Annotations::ProjectNavigationLocation(const ANavigationData & NavData,const FVector Location,const FBox & SearchBounds,const FSharedConstNavQueryFilter & NavigationFilter,const AActor * InstigatorActor,FNavLocation & OutNavLocation)
```

[Разбор связанной реализации](symbols-0746.md#sym-745421)

Комментарий исходника

```
Projects given location on nearest navigable surface.
@param NavData navigation data to use for projection.
@param Location location to project
@param SearchBounds the bounds where the result must be contained
@param NavigationFilter navigation filter to use to projection test
@param InstigatorActor actor requesting the projection (optional)
@param OutNavLocation resulting nav location
@return true if a navigable location is found within SearchBounds.
```

<a id="sym-746046"></a>

## UE::SmartObject::Annotations::TraceGroundLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 180 · prototype

```
bool UE::SmartObject::Annotations::TraceGroundLocation(const UWorld & World,const FVector Location,const FBox & SearchBounds,const FSmartObjectTraceParams & TraceParameters,const FCollisionQueryParams & CollisionQueryParams,FVector & OutGroundLocation)
```

[Разбор связанной реализации](symbols-0746.md#sym-745422)

Комментарий исходника

```
Traces location down to find ground within SearchBounds.
@param World world to use for the trace
@param Location location to trace down
@param SearchBounds the bounds where the result must be contained
@param TraceParameters Smart Object trace parameters for the trace, defines if the trace is done by channel, profile or object type
@param CollisionQueryParams Collision Query Params for the trace
@param OutGroundLocation resulting ground location
@return true if valid ground location found within SearchBounds.
```

<a id="sym-746047"></a>

## UE::SmartObject::Annotations::TestCollidersOverlap

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotEntranceAnnotation.h, строка 190 · prototype

```
bool UE::SmartObject::Annotations::TestCollidersOverlap(const UWorld & World,TConstArrayView<FSmartObjectAnnotationCollider> Colliders,const FSmartObjectTraceParams & TraceParameters,const FCollisionQueryParams & CollisionQueryParams)
```

[Разбор связанной реализации](symbols-0746.md#sym-745423)

Комментарий исходника

```
Checks for overlap of given colliders.
@param World world used for the overlap test
@param Colliders array of colliders to test
@param TraceParameters Smart Object trace parameters for the overlap test, defines if the trace is done by channel, profile or object type
@param CollisionQueryParams Collision Query Params for the overlap test
@return true if any of the colliders overlap.
```

<a id="sym-746048"></a>

## FSmartObjectSlotLinkAnnotation::~FSmartObjectSlotLinkAnnotation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotLinkAnnotation.h, строка 18 · prototype

```
FSmartObjectSlotLinkAnnotation::~FSmartObjectSlotLinkAnnotation()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746049"></a>

## FSmartObjectSlotLinkAnnotation::DrawVisualization

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotLinkAnnotation.h, строка 21 · prototype

```
UE_API void FSmartObjectSlotLinkAnnotation::DrawVisualization(FSmartObjectVisualizationContext & VisContext) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745434)

<a id="sym-746050"></a>

## FSmartObjectSlotLinkAnnotation::DrawVisualizationHUD

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/Annotations/SmartObjectSlotLinkAnnotation.h, строка 22 · prototype

```
UE_API void FSmartObjectSlotLinkAnnotation::DrawVisualizationHUD(FSmartObjectVisualizationContext & VisContext) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745435)

<a id="sym-746051"></a>

## UBlackboardKeyType_SOClaimHandle::UBlackboardKeyType_SOClaimHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/BlackboardKeyType_SOClaimHandle.h, строка 22 · prototype

```
UE_API UBlackboardKeyType_SOClaimHandle::UBlackboardKeyType_SOClaimHandle(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0746.md#sym-745436)

<a id="sym-746052"></a>

## UBlackboardKeyType_SOClaimHandle::GetValue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/BlackboardKeyType_SOClaimHandle.h, строка 30 · prototype

```
UE_API FSmartObjectClaimHandle UBlackboardKeyType_SOClaimHandle::GetValue(const UBlackboardKeyType_SOClaimHandle * KeyOb,const uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-0746.md#sym-745437)

<a id="sym-746053"></a>

## UBlackboardKeyType_SOClaimHandle::SetValue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/BlackboardKeyType_SOClaimHandle.h, строка 31 · prototype

```
UE_API bool UBlackboardKeyType_SOClaimHandle::SetValue(UBlackboardKeyType_SOClaimHandle * KeyOb,uint8 * MemoryBlock,const FSmartObjectClaimHandle & Value)
```

[Разбор связанной реализации](symbols-0746.md#sym-745438)

<a id="sym-746054"></a>

## UBlackboardKeyType_SOClaimHandle::CompareValues

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/BlackboardKeyType_SOClaimHandle.h, строка 34 · prototype

```
UE_API EBlackboardCompare::Type UBlackboardKeyType_SOClaimHandle::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745439)

<a id="sym-746055"></a>

## UBlackboardKeyType_SOClaimHandle::InitializeMemory

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/BlackboardKeyType_SOClaimHandle.h, строка 39 · prototype

```
UE_API void UBlackboardKeyType_SOClaimHandle::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-0746.md#sym-745440)

<a id="sym-746056"></a>

## UBlackboardKeyType_SOClaimHandle::Clear

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/BlackboardKeyType_SOClaimHandle.h, строка 40 · prototype

```
UE_API void UBlackboardKeyType_SOClaimHandle::Clear(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-0746.md#sym-745441)

<a id="sym-746057"></a>

## UBlackboardKeyType_SOClaimHandle::DescribeValue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/BlackboardKeyType_SOClaimHandle.h, строка 41 · prototype

```
UE_API FString UBlackboardKeyType_SOClaimHandle::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745442)

<a id="sym-746058"></a>

## UBlackboardKeyType_SOClaimHandle::TestBasicOperation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/BlackboardKeyType_SOClaimHandle.h, строка 42 · prototype

```
UE_API bool UBlackboardKeyType_SOClaimHandle::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745443)

<a id="sym-746059"></a>

## UEnvQueryGenerator_SmartObjects::UEnvQueryGenerator_SmartObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/EnvQueryGenerator_SmartObjects.h, строка 17 · prototype

```
UEnvQueryGenerator_SmartObjects::UEnvQueryGenerator_SmartObjects()
```

[Разбор связанной реализации](symbols-0746.md#sym-745444)

<a id="sym-746060"></a>

## UEnvQueryGenerator_SmartObjects::GenerateItems

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/EnvQueryGenerator_SmartObjects.h, строка 20 · prototype

```
void UEnvQueryGenerator_SmartObjects::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745445)

<a id="sym-746061"></a>

## UEnvQueryGenerator_SmartObjects::GetDescriptionTitle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/EnvQueryGenerator_SmartObjects.h, строка 22 · prototype

```
FText UEnvQueryGenerator_SmartObjects::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745447)

<a id="sym-746062"></a>

## UEnvQueryGenerator_SmartObjects::GetDescriptionDetails

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/EnvQueryGenerator_SmartObjects.h, строка 23 · prototype

```
FText UEnvQueryGenerator_SmartObjects::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745448)

<a id="sym-746063"></a>

## FSmartObjectSlotEQSItem::FSmartObjectSlotEQSItem

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/EnvQueryItemType_SmartObject.h, строка 17 · function

```
FSmartObjectSlotEQSItem::FSmartObjectSlotEQSItem(const FVector InLocation,const FSmartObjectHandle InSmartObjectHandle,const FSmartObjectSlotHandle InSlotHandle)
```

AST · строки 17–19

```
18 Инициализирует — : Location(InLocation), SmartObjectHandle(InSmartObjectHandle), SlotHandle(InSlotHandle)
19 Пустое тело функции.
```

<a id="sym-746064"></a>

## FSmartObjectSlotEQSItem::operator FVector

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/EnvQueryItemType_SmartObject.h, строка 21 · function

```
FSmartObjectSlotEQSItem::operator FVector() const
```

Границы Ctags · строки 21–21

```
21 Возвращает Location
```

<a id="sym-746065"></a>

## FSmartObjectSlotEQSItem::operator ==

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/EnvQueryItemType_SmartObject.h, строка 23 · function

```
bool FSmartObjectSlotEQSItem::operator ==(const FSmartObjectSlotEQSItem & Other) const
```

AST · строки 23–26

```
25 Возвращает SmartObjectHandle == Other.SmartObjectHandle && SlotHandle == Other.SlotHandle
```

<a id="sym-746066"></a>

## UEnvQueryItemType_SmartObject::UEnvQueryItemType_SmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/EnvQueryItemType_SmartObject.h, строка 37 · prototype

```
UEnvQueryItemType_SmartObject::UEnvQueryItemType_SmartObject()
```

[Разбор связанной реализации](symbols-0746.md#sym-745449)

<a id="sym-746067"></a>

## UEnvQueryItemType_SmartObject::GetValue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/EnvQueryItemType_SmartObject.h, строка 39 · prototype

```
const FSmartObjectSlotEQSItem & UEnvQueryItemType_SmartObject::GetValue(const uint8 * RawData)
```

[Разбор связанной реализации](symbols-0746.md#sym-745450)

<a id="sym-746068"></a>

## UEnvQueryItemType_SmartObject::SetValue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/EnvQueryItemType_SmartObject.h, строка 40 · prototype

```
void UEnvQueryItemType_SmartObject::SetValue(uint8 * RawData,const FSmartObjectSlotEQSItem & Value)
```

[Разбор связанной реализации](symbols-0746.md#sym-745451)

<a id="sym-746069"></a>

## UEnvQueryItemType_SmartObject::GetItemLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/EnvQueryItemType_SmartObject.h, строка 42 · prototype

```
FVector UEnvQueryItemType_SmartObject::GetItemLocation(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745452)

<a id="sym-746070"></a>

## FGameplayDebuggerCategory_SmartObject::FGameplayDebuggerCategory_SmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/GameplayDebuggerCategory_SmartObject.h, строка 17 · prototype

```
FGameplayDebuggerCategory_SmartObject::FGameplayDebuggerCategory_SmartObject()
```

[Разбор связанной реализации](symbols-0746.md#sym-745453)

<a id="sym-746071"></a>

## FGameplayDebuggerCategory_SmartObject::MakeInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/GameplayDebuggerCategory_SmartObject.h, строка 19 · prototype

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_SmartObject::MakeInstance()
```

[Разбор связанной реализации](symbols-0746.md#sym-745454)

<a id="sym-746072"></a>

## FGameplayDebuggerCategory_SmartObject::CollectData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/GameplayDebuggerCategory_SmartObject.h, строка 22 · prototype

```
void FGameplayDebuggerCategory_SmartObject::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

[Разбор связанной реализации](symbols-0746.md#sym-745458)

<a id="sym-746073"></a>

## FGameplayDebuggerCategory_SmartObject::DrawData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/GameplayDebuggerCategory_SmartObject.h, строка 23 · prototype

```
void FGameplayDebuggerCategory_SmartObject::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

[Разбор связанной реализации](symbols-0746.md#sym-745459)

<a id="sym-746074"></a>

## FGameplayDebuggerCategory_SmartObject::ToggleInstanceTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/GameplayDebuggerCategory_SmartObject.h, строка 26 · prototype

```
void FGameplayDebuggerCategory_SmartObject::ToggleInstanceTags()
```

[Разбор связанной реализации](symbols-0746.md#sym-745455)

<a id="sym-746075"></a>

## FGameplayDebuggerCategory_SmartObject::ToggleSlotDetails

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/GameplayDebuggerCategory_SmartObject.h, строка 27 · prototype

```
void FGameplayDebuggerCategory_SmartObject::ToggleSlotDetails()
```

[Разбор связанной реализации](symbols-0746.md#sym-745456)

<a id="sym-746076"></a>

## FGameplayDebuggerCategory_SmartObject::ToggleAnnotations

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/GameplayDebuggerCategory_SmartObject.h, строка 28 · prototype

```
void FGameplayDebuggerCategory_SmartObject::ToggleAnnotations()
```

[Разбор связанной реализации](symbols-0746.md#sym-745457)

<a id="sym-746077"></a>

## FGameplayDebuggerCategory_SmartObject::FReplicationData::Serialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/GameplayDebuggerCategory_SmartObject.h, строка 32 · prototype

```
void FGameplayDebuggerCategory_SmartObject::FReplicationData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0746.md#sym-745460)

<a id="sym-746078"></a>

## AGenericSmartObject::AGenericSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/GenericSmartObject.h, строка 19 · prototype

```
UE_API AGenericSmartObject::AGenericSmartObject(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0746.md#sym-745461)

<a id="sym-746079"></a>

## AGenericSmartObject::PostEditChangeProperty

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/GenericSmartObject.h, строка 22 · prototype

```
UE_API void AGenericSmartObject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0746.md#sym-745463)

<a id="sym-746080"></a>

## FSmartObjectSlotAnnotation::~FSmartObjectSlotAnnotation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectAnnotation.h, строка 21 · prototype

```
FSmartObjectSlotAnnotation::~FSmartObjectSlotAnnotation()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746081"></a>

## FSmartObjectSlotAnnotation::DrawVisualization

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectAnnotation.h, строка 27 · function

```
void FSmartObjectSlotAnnotation::DrawVisualization(FSmartObjectVisualizationContext & VisContext) const
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-746082"></a>

## FSmartObjectSlotAnnotation::DrawVisualizationHUD

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectAnnotation.h, строка 30 · function

```
void FSmartObjectSlotAnnotation::DrawVisualizationHUD(FSmartObjectVisualizationContext & VisContext) const
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-746083"></a>

## FSmartObjectSlotAnnotation::AdjustWorldTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectAnnotation.h, строка 38 · function

```
void FSmartObjectSlotAnnotation::AdjustWorldTransform(const FTransform & SlotTransform,const FVector & DeltaTranslation,const FRotator & DeltaRotation)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-746084"></a>

## FSmartObjectSlotAnnotation::HasTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectAnnotation.h, строка 42 · function

```
bool FSmartObjectSlotAnnotation::HasTransform() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-746085"></a>

## FSmartObjectSlotAnnotation::GetAnnotationWorldTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectAnnotation.h, строка 49 · function

```
FTransform FSmartObjectSlotAnnotation::GetAnnotationWorldTransform(const FTransform & SlotTransform) const
```

Возвращает результат FTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает FTransform()
```

<a id="sym-746086"></a>

## FSmartObjectSlotAnnotation::CollectDataForGameplayDebugger

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectAnnotation.h, строка 52 · function

```
void FSmartObjectSlotAnnotation::CollectDataForGameplayDebugger(FSmartObjectAnnotationGameplayDebugContext & DebugContext) const
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-746087"></a>

## FSmartObjectAnnotationGameplayDebugContext::FSmartObjectAnnotationGameplayDebugContext

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectAnnotation.h, строка 61 · function

```
FSmartObjectAnnotationGameplayDebugContext::FSmartObjectAnnotationGameplayDebugContext(FGameplayDebuggerCategory & InCategory,const USmartObjectDefinition & InDefinition)
```

AST · строки 61–65

```
62 Инициализирует — : Category(InCategory) , Definition(InDefinition)
64 Пустое тело функции.
```

<a id="sym-746088"></a>

## FSmartObjectBindingCollection::AddBindableStruct

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 23 · function

```
FSmartObjectDefinitionBindableStructDescriptor & FSmartObjectBindingCollection::AddBindableStruct(const FSmartObjectDefinitionBindableStructDescriptor & Descriptor)
```

Возвращает результат BindableStructs.Add_GetRef с аргументами Descriptor. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23–26

```
25 Возвращает BindableStructs.Add_GetRef(Descriptor)
```

<a id="sym-746089"></a>

## FSmartObjectBindingCollection::ExtractBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 29 · prototype

```
UE_API TArray<FSmartObjectDefinitionPropertyBinding> && FSmartObjectBindingCollection::ExtractBindings()
```

[Разбор связанной реализации](symbols-0746.md#sym-745466)

Комментарий исходника

```
Moves all bindings outside the collection
```

<a id="sym-746090"></a>

## FSmartObjectBindingCollection::GetMutableBindableStructDescriptorFromHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 31 · prototype

```
UE_API FPropertyBindingBindableStructDescriptor * FSmartObjectBindingCollection::GetMutableBindableStructDescriptorFromHandle(const FSmartObjectDefinitionDataHandle InSourceHandle)
```

[Разбор связанной реализации](symbols-0746.md#sym-745467)

<a id="sym-746091"></a>

## FSmartObjectBindingCollection::GetNumBindableStructDescriptors

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 34 · prototype

```
UE_API int32 FSmartObjectBindingCollection::GetNumBindableStructDescriptors() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745469)

Комментарий исходника

```
~ Begin FPropertyBindingBindingCollection overrides
```

<a id="sym-746092"></a>

## FSmartObjectBindingCollection::GetBindableStructDescriptorFromHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 35 · prototype

```
UE_API const FPropertyBindingBindableStructDescriptor * FSmartObjectBindingCollection::GetBindableStructDescriptorFromHandle(FConstStructView InSourceHandleView) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745464)

<a id="sym-746093"></a>

## FSmartObjectBindingCollection::GetNumBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 37 · prototype

```
UE_API int32 FSmartObjectBindingCollection::GetNumBindings() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745470)

<a id="sym-746094"></a>

## FSmartObjectBindingCollection::ForEachBinding

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 38 · prototype

```
UE_API void FSmartObjectBindingCollection::ForEachBinding(TFunctionRef<void (const FPropertyBindingBinding & Binding)> InFunction) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745473)

<a id="sym-746095"></a>

## FSmartObjectBindingCollection::ForEachBinding

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 39 · prototype

```
UE_API void FSmartObjectBindingCollection::ForEachBinding(FPropertyBindingIndex16 InBegin,FPropertyBindingIndex16 InEnd,TFunctionRef<void (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-746096"></a>

## FSmartObjectBindingCollection::ForEachMutableBinding

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 40 · prototype

```
UE_API void FSmartObjectBindingCollection::ForEachMutableBinding(TFunctionRef<void (FPropertyBindingBinding & Binding)> InFunction)
```

[Разбор связанной реализации](symbols-0746.md#sym-745475)

<a id="sym-746097"></a>

## FSmartObjectBindingCollection::VisitBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 41 · prototype

```
UE_API void FSmartObjectBindingCollection::VisitBindings(TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding)> InFunction) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745476)

<a id="sym-746098"></a>

## FSmartObjectBindingCollection::VisitBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 42 · prototype

```
UE_API void FSmartObjectBindingCollection::VisitBindings(FPropertyBindingIndex16 InBegin,FPropertyBindingIndex16 InEnd,TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745477)

<a id="sym-746099"></a>

## FSmartObjectBindingCollection::VisitMutableBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 43 · prototype

```
UE_API void FSmartObjectBindingCollection::VisitMutableBindings(TFunctionRef<EVisitResult (FPropertyBindingBinding & Binding)> InFunction)
```

[Разбор связанной реализации](symbols-0746.md#sym-745478)

<a id="sym-746100"></a>

## FSmartObjectBindingCollection::VisitSourceStructDescriptorInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 46 · prototype

```
UE_API void FSmartObjectBindingCollection::VisitSourceStructDescriptorInternal(TFunctionRef<EVisitResult (const FPropertyBindingBindableStructDescriptor & Descriptor)> InFunction) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745472)

<a id="sym-746101"></a>

## FSmartObjectBindingCollection::OnReset

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 47 · prototype

```
UE_API void FSmartObjectBindingCollection::OnReset()
```

[Разбор связанной реализации](symbols-0746.md#sym-745471)

<a id="sym-746102"></a>

## FSmartObjectBindingCollection::AddSmartObjectBinding

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 51 · prototype

```
UE_API void FSmartObjectBindingCollection::AddSmartObjectBinding(FSmartObjectDefinitionPropertyBinding && InBinding)
```

[Разбор связанной реализации](symbols-0746.md#sym-745479)

<a id="sym-746103"></a>

## FSmartObjectBindingCollection::AddBindingInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 54 · prototype

```
UE_API FPropertyBindingBinding * FSmartObjectBindingCollection::AddBindingInternal(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

[Разбор связанной реализации](symbols-0746.md#sym-745480)

<a id="sym-746104"></a>

## FSmartObjectBindingCollection::RemoveBindingsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 55 · prototype

```
UE_API void FSmartObjectBindingCollection::RemoveBindingsInternal(TFunctionRef<bool (FPropertyBindingBinding &)> InPredicate)
```

[Разбор связанной реализации](symbols-0746.md#sym-745481)

<a id="sym-746105"></a>

## FSmartObjectBindingCollection::HasBindingInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 56 · prototype

```
UE_API bool FSmartObjectBindingCollection::HasBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745482)

<a id="sym-746106"></a>

## FSmartObjectBindingCollection::FindBindingInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBindingCollection.h, строка 57 · prototype

```
UE_API const FPropertyBindingBinding * FSmartObjectBindingCollection::FindBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745483)

<a id="sym-746107"></a>

## USmartObjectBlueprintFunctionLibrary::GetValueAsSOClaimHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 24 · prototype

```
UE_API FSmartObjectClaimHandle USmartObjectBlueprintFunctionLibrary::GetValueAsSOClaimHandle(UBlackboardComponent * BlackboardComponent,const FName & KeyName)
```

[Разбор связанной реализации](symbols-0746.md#sym-745485)

<a id="sym-746108"></a>

## USmartObjectBlueprintFunctionLibrary::SetValueAsSOClaimHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 27 · prototype

```
UE_API void USmartObjectBlueprintFunctionLibrary::SetValueAsSOClaimHandle(UBlackboardComponent * BlackboardComponent,const FName & KeyName,FSmartObjectClaimHandle Value)
```

[Разбор связанной реализации](symbols-0746.md#sym-745486)

<a id="sym-746109"></a>

## USmartObjectBlueprintFunctionLibrary::IsValidSmartObjectClaimHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 30 · function

```
bool USmartObjectBlueprintFunctionLibrary::IsValidSmartObjectClaimHandle(const FSmartObjectClaimHandle Handle)
```

Возвращает результат Handle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает Handle.IsValid()
```

<a id="sym-746110"></a>

## USmartObjectBlueprintFunctionLibrary::SmartObjectClaimHandle_Invalid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 34 · prototype

```
UE_API FSmartObjectClaimHandle USmartObjectBlueprintFunctionLibrary::SmartObjectClaimHandle_Invalid()
```

[Разбор связанной реализации](symbols-0746.md#sym-745487)

Комментарий исходника

```
Returns the invalid smart object claim handle.
```

<a id="sym-746111"></a>

## USmartObjectBlueprintFunctionLibrary::AddOrRemoveSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 47 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::AddOrRemoveSmartObject(AActor * SmartObject,const bool bEnabled)
```

[Разбор связанной реализации](symbols-0746.md#sym-745488)

Комментарий исходника

```
Adds to the simulation all smart objects for an actor or removes them according to 'bAdd'.
@param SmartObjectActor The actor containing the smart objects to add or remove from the simulation
@param bAdd Whether the smart objects should be added or removed from the simulation
@return True if the requested operation succeeded; false otherwise
@note Removing a smart object from the simulation will interrupt all active interactions. If you simply need
to make the object unavailable for queries consider using one of the SetSmartObjectEnabled functions so active
interactions can be gracefully completed.
@see SetSmartObjectEnabled, SetMultipleSmartObjectsEnabled
```

<a id="sym-746112"></a>

## USmartObjectBlueprintFunctionLibrary::AddOrRemoveMultipleSmartObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 60 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::AddOrRemoveMultipleSmartObjects(const TArray<AActor * > & SmartObjectActors,const bool bAdd)
```

[Разбор связанной реализации](symbols-0746.md#sym-745493)

Комментарий исходника

```
Adds to the simulation all smart objects for multiple actors or removes them according to 'bAdd'.
@param SmartObjectActors The actors containing the smart objects to add or remove from the simulation
@param bAdd Whether the smart objects should be added or removed from the simulation
@return True if all actors were valid and the requested operation succeeded; false otherwise
@note Removing a smart object from the simulation will interrupt all active interactions. If you simply need
to make the object unavailable for queries consider using one of the SetSmartObjectEnabled functions so active
interactions can be gracefully completed.
@see SetSmartObjectEnabled, SetMultipleSmartObjectsEnabled
```

<a id="sym-746113"></a>

## USmartObjectBlueprintFunctionLibrary::AddSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 68 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::AddSmartObject(AActor * SmartObjectActor)
```

[Разбор связанной реализации](symbols-0746.md#sym-745489)

Комментарий исходника

```
Adds to the simulation all smart objects for an actor.
@param SmartObjectActor The actor containing the smart objects to add to the simulation
@return True if the requested operation succeeded; false otherwise
```

<a id="sym-746114"></a>

## USmartObjectBlueprintFunctionLibrary::AddMultipleSmartObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 76 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::AddMultipleSmartObjects(const TArray<AActor * > & SmartObjectActors)
```

[Разбор связанной реализации](symbols-0746.md#sym-745490)

Комментарий исходника

```
Adds to the simulation all smart objects for multiple actors.
@param SmartObjectActors The actors containing the smart objects to add to the simulation
@return True if the requested operation succeeded; false otherwise
```

<a id="sym-746115"></a>

## USmartObjectBlueprintFunctionLibrary::RemoveSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 88 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::RemoveSmartObject(AActor * SmartObjectActor)
```

[Разбор связанной реализации](symbols-0746.md#sym-745491)

Комментарий исходника

```
Removes from the simulation all smart objects for an actor.
@param SmartObjectActor The actor containing the smart objects to add or remove from the simulation
@return True if the requested operation succeeded; false otherwise
@note Removing a smart object from the simulation will interrupt all active interactions. If you simply need
to make the object unavailable for queries consider using one of the SetSmartObjectEnabled functions so active
interactions can be gracefully completed.
@see SetSmartObjectEnabled, SetMultipleSmartObjectsEnabled
```

<a id="sym-746116"></a>

## USmartObjectBlueprintFunctionLibrary::RemoveMultipleSmartObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 100 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::RemoveMultipleSmartObjects(const TArray<AActor * > & SmartObjectActors)
```

[Разбор связанной реализации](symbols-0746.md#sym-745492)

Комментарий исходника

```
Removes from the simulation all smart objects for multiple actors.
@param SmartObjectActors The actors containing the smart objects to remove from the simulation
@return True if the requested operation succeeded; false otherwise
@note Removing a smart object from the simulation will interrupt all active interactions. If you simply need
to make the object unavailable for queries consider using one of the SetSmartObjectEnabled functions so active
interactions can be gracefully completed.
@see SetSmartObjectEnabled, SetMultipleSmartObjectsEnabled
```

<a id="sym-746117"></a>

## USmartObjectBlueprintFunctionLibrary::SetSmartObjectEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 114 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::SetSmartObjectEnabled(AActor * SmartObjectActor,const bool bEnabled)
```

[Разбор связанной реализации](symbols-0746.md#sym-745494)

Комментарий исходника

```
Marks all smart objects for an actor as enabled or not according to 'bEnabled'. A smart object marked as Enabled is available for queries.
@param SmartObjectActor The actor containing the smart objects to enable/disable
@param bEnabled Whether the smart objects should be enabled or not
@return True if the requested operation succeeded; false otherwise
@note Disabling a smart object will not interrupt active interactions, it will simply
mark the object unavailable for new queries and broadcast an event that can be handled
by the interacting agent to complete earlier. If the object should not be consider usable anymore
and the interactions aborted then consider using one of the Add/RemoveSmartObject functions.
@see AddOrRemoveSmartObject, AddOrRemoveMultipleSmartObjects, AddSmartObject, AddMultipleSmartObjects, RemoveSmartObject, RemoveMultipleSmartObjects
```

<a id="sym-746118"></a>

## USmartObjectBlueprintFunctionLibrary::MarkSmartObjectSlotAsClaimed

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 125 · prototype

```
UE_API FSmartObjectClaimHandle USmartObjectBlueprintFunctionLibrary::MarkSmartObjectSlotAsClaimed(UObject * WorldContextObject,const FSmartObjectSlotHandle SlotHandle,const AActor * UserActor=nullptr,ESmartObjectClaimPriority ClaimPriority=ESmartObjectClaimPriority::Normal)
```

[Разбор связанной реализации](symbols-0746.md#sym-745495)

Комментарий исходника

```
Marks a smart object slot from a request result as claimed.
@param WorldContextObject Object used to fetch the SmartObjectSubsystem of its associated world.
@param SlotHandle Handle to a smart object slot.
@param UserActor Actor claiming the smart object
@param ClaimPriority Claim priority, a slot claimed at lower priority can be claimed by higher priority (unless already in use).
@return A handle binding the claimed smart object, its slot and a user id.
```

<a id="sym-746119"></a>

## USmartObjectBlueprintFunctionLibrary::MarkSmartObjectSlotAsOccupied

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 135 · prototype

```
UE_API const USmartObjectBehaviorDefinition * USmartObjectBlueprintFunctionLibrary::MarkSmartObjectSlotAsOccupied(UObject * WorldContextObject,const FSmartObjectClaimHandle ClaimHandle,TSubclassOf<USmartObjectBehaviorDefinition> DefinitionClass)
```

[Разбор связанной реализации](symbols-0746.md#sym-745496)

Комментарий исходника

```
Marks a previously claimed smart object slot as occupied.
@param WorldContextObject Object used to fetch the SmartObjectSubsystem of its associated world.
@param ClaimHandle Handle to a claimed slot returned by any of the Claim methods.
@param DefinitionClass The type of behavior definition the user wants to use.
@return The base class pointer of the requested behavior definition class associated to the slot
```

<a id="sym-746120"></a>

## USmartObjectBlueprintFunctionLibrary::MarkSmartObjectSlotAsFree

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 144 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::MarkSmartObjectSlotAsFree(UObject * WorldContextObject,const FSmartObjectClaimHandle ClaimHandle)
```

[Разбор связанной реализации](symbols-0746.md#sym-745497)

Комментарий исходника

```
Marks a claimed or occupied smart object as free.
@param WorldContextObject Object used to fetch the SmartObjectSubsystem of its associated world.
@param ClaimHandle Handle to a claimed slot returned by any of the Claim methods.
@return Whether the claim was successfully released or not
```

<a id="sym-746121"></a>

## USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 157 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInComponent(const FSmartObjectRequestFilter & Filter,USmartObjectComponent * SmartObjectComponent,TArray<FSmartObjectRequestResult> & OutResults,const AActor * UserActor=nullptr)
```

[Разбор связанной реализации](symbols-0746.md#sym-745498)

Комментарий исходника

```
Search a given Smart Object Component for slot candidates respecting the request criteria and selection conditions.

@param Filter Parameters defining the search area and criteria
@param SmartObjectComponent The component to search
@param OutResults List of smart object slot candidates found in range
@param UserActor  Used to create additional data that could be provided to bind values in the conditions evaluation context

@return True if at least one candidate was found.
```

<a id="sym-746122"></a>

## USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 170 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInActor(const FSmartObjectRequestFilter & Filter,AActor * SearchActor,TArray<FSmartObjectRequestResult> & OutResults,const AActor * UserActor=nullptr)
```

[Разбор связанной реализации](symbols-0746.md#sym-745499)

Комментарий исходника

```
Search a given Actor for slot candidates respecting the request criteria and selection conditions.

@param Filter Parameters defining the search area and criteria
@param SearchActor The actor to search
@param OutResults List of smart object slot candidates found in range
@param UserActor  Used to create additional data that could be provided to bind values in the conditions evaluation context

@return True if at least one candidate was found.
```

<a id="sym-746123"></a>

## USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInTargetingRequest

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 184 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInTargetingRequest(UObject * WorldContextObject,const FSmartObjectRequestFilter & Filter,const FTargetingRequestHandle TargetingHandle,TArray<FSmartObjectRequestResult> & OutResults,const AActor * UserActor=nullptr)
```

[Разбор связанной реализации](symbols-0746.md#sym-745500)

Комментарий исходника

```
Search the results of the given targeting handle request for smart objects that match the request criteria

@param WorldContextObject Object used to fetch the SmartObjectSubsystem of its associated world.
@param Filter Parameters defining the search area and criteria
@param TargetingHandle The targeting handle of the request that will have its results searched for smart objects
@param OutResults List of smart object slot candidates found in range
@param UserActor Used to create additional data that could be provided to bind values in the conditions evaluation context

@return True if at least one candidate was found.
```

<a id="sym-746124"></a>

## USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInList

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 198 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::FindSmartObjectsInList(UObject * WorldContextObject,const FSmartObjectRequestFilter & Filter,const TArray<AActor * > & ActorList,TArray<FSmartObjectRequestResult> & OutResults,const AActor * UserActor=nullptr)
```

[Разбор связанной реализации](symbols-0746.md#sym-745501)

Комментарий исходника

```
Search list of specific actors (often from a physics query) for slot candidates respecting request criteria and selection conditions.

@param WorldContextObject Object used to fetch the SmartObjectSubsystem of its associated world.
@param Filter Parameters defining the search area and criteria
@param ActorList Ordered list of actors to search
@param OutResults List of smart object slot candidates found in range
@param UserData Additional data that could be provided to bind values in the conditions evaluation context

@return True if at least one candidate was found.
```

<a id="sym-746125"></a>

## USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectClaimHandleToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 202 · prototype

```
UE_API FString USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectClaimHandleToString(const FSmartObjectClaimHandle & Result)
```

[Разбор связанной реализации](symbols-0746.md#sym-745502)

Комментарий исходника

```
Converts a SmartObjectClaimHandle value to a string
```

<a id="sym-746126"></a>

## USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectRequestResultToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 206 · prototype

```
UE_API FString USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectRequestResultToString(const FSmartObjectRequestResult & Result)
```

[Разбор связанной реализации](symbols-0746.md#sym-745503)

Комментарий исходника

```
Converts a SmartObjectRequestResult value to a string
```

<a id="sym-746127"></a>

## USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectDefinitionToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 210 · prototype

```
UE_API FString USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectDefinitionToString(const USmartObjectDefinition * Definition)
```

[Разбор связанной реализации](symbols-0746.md#sym-745504)

Комментарий исходника

```
Converts a SmartObjectDefinition value to a string
```

<a id="sym-746128"></a>

## USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectHandleToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 218 · prototype

```
UE_API FString USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectHandleToString(const FSmartObjectHandle & Handle)
```

[Разбор связанной реализации](symbols-0746.md#sym-745505)

Комментарий исходника

```
Converts a SmartObjectHandle value to a string
```

<a id="sym-746129"></a>

## USmartObjectBlueprintFunctionLibrary::NotEqual_SmartObjectHandleSmartObjectHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 222 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::NotEqual_SmartObjectHandleSmartObjectHandle(const FSmartObjectHandle & A,const FSmartObjectHandle & B)
```

[Разбор связанной реализации](symbols-0746.md#sym-745506)

Комментарий исходника

```
Returns true if SmartObjectHandle A is NOT equal to SmartObjectHandle B (A != B)
```

<a id="sym-746130"></a>

## USmartObjectBlueprintFunctionLibrary::Equal_SmartObjectHandleSmartObjectHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 226 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::Equal_SmartObjectHandleSmartObjectHandle(const FSmartObjectHandle & A,const FSmartObjectHandle & B)
```

[Разбор связанной реализации](symbols-0746.md#sym-745507)

Комментарий исходника

```
Returns true if SmartObjectHandle A is equal to SmartObjectHandle B (A == B)
```

<a id="sym-746131"></a>

## USmartObjectBlueprintFunctionLibrary::IsValidSmartObjectHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 230 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::IsValidSmartObjectHandle(const FSmartObjectHandle & Handle)
```

[Разбор связанной реализации](symbols-0746.md#sym-745508)

Комментарий исходника

```
Returns true if the given handle is valid
```

<a id="sym-746132"></a>

## USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectSlotHandleToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 238 · prototype

```
UE_API FString USmartObjectBlueprintFunctionLibrary::Conv_SmartObjectSlotHandleToString(const FSmartObjectSlotHandle & Handle)
```

[Разбор связанной реализации](symbols-0746.md#sym-745509)

Комментарий исходника

```
Converts a SmartObjectSlotHandle value to a string
```

<a id="sym-746133"></a>

## USmartObjectBlueprintFunctionLibrary::Equal_SmartObjectSlotHandleSmartObjectSlotHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 242 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::Equal_SmartObjectSlotHandleSmartObjectSlotHandle(const FSmartObjectSlotHandle & A,const FSmartObjectSlotHandle & B)
```

[Разбор связанной реализации](symbols-0746.md#sym-745510)

Комментарий исходника

```
Returns true if SmartObjectSlotHandle A is equal to SmartObjectSlotHandle B (A == B)
```

<a id="sym-746134"></a>

## USmartObjectBlueprintFunctionLibrary::NotEqual_SmartObjectSlotHandleSmartObjectSlotHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 246 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::NotEqual_SmartObjectSlotHandleSmartObjectSlotHandle(const FSmartObjectSlotHandle & A,const FSmartObjectSlotHandle & B)
```

[Разбор связанной реализации](symbols-0746.md#sym-745511)

Комментарий исходника

```
Returns true if SmartObjectSlotHandle A is NOT equal to SmartObjectSlotHandle B (A != B)
```

<a id="sym-746135"></a>

## USmartObjectBlueprintFunctionLibrary::IsValidSmartObjectSlotHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 250 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::IsValidSmartObjectSlotHandle(const FSmartObjectSlotHandle & Handle)
```

[Разбор связанной реализации](symbols-0746.md#sym-745512)

Комментарий исходника

```
Returns true if the given Smart Object Slot Handle is valid.
```

<a id="sym-746136"></a>

## USmartObjectBlueprintFunctionLibrary::SetMultipleSmartObjectsEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 264 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::SetMultipleSmartObjectsEnabled(const TArray<AActor * > & SmartObjectActors,const bool bEnabled)
```

[Разбор связанной реализации](symbols-0746.md#sym-745513)

Комментарий исходника

```
Marks all smart objects for a list of actors as enabled or not according to 'bEnabled'. A smart object marked as Enabled is available for queries.
@param SmartObjectActors The actors containing the smart objects to enable/disable
@param bEnabled Whether the smart objects should be in the simulation (added) or not (removed) 
@return True if all actors were valid and the requested operation succeeded; false otherwise
@note Disabling a smart object will not interrupt active interactions, it will simply
mark the object unavailable for new queries and broadcast an event that can be handled
by the interacting agent to complete earlier. If the object should not be consider usable anymore
and the interactions aborted then consider using one of the Add/RemoveSmartObject functions.
@see AddOrRemoveSmartObject, AddOrRemoveMultipleSmartObjects, AddSmartObject, AddMultipleSmartObjects, RemoveSmartObject, RemoveMultipleSmartObjects
```

<a id="sym-746137"></a>

## USmartObjectBlueprintFunctionLibrary::GetNumSlotEntrances

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 274 · prototype

```
UE_API int32 USmartObjectBlueprintFunctionLibrary::GetNumSlotEntrances(const USmartObjectDefinition * Definition,int32 SlotIndex)
```

[Разбор связанной реализации](symbols-0746.md#sym-745516)

Комментарий исходника

```
Returns the number of entrance annotations on a slot.
Use this to iterate entrances with GetSlotEntranceOffsetAndRotation.
@param Definition The smart object definition to query
@param SlotIndex Index of the slot to query
@return The number of entrance annotations on the slot, or 0 if the definition or slot is invalid
```

<a id="sym-746138"></a>

## USmartObjectBlueprintFunctionLibrary::GetSlotEntranceOffsetAndRotation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 286 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::GetSlotEntranceOffsetAndRotation(const USmartObjectDefinition * Definition,int32 SlotIndex,int32 EntranceIndex,FVector & OutOffset,FRotator & OutRotation)
```

[Разбор связанной реализации](symbols-0746.md#sym-745517)

Комментарий исходника

```
Returns the entrance offset and rotation for a specific entrance annotation on a slot.
@param Definition The smart object definition to query
@param SlotIndex Index of the slot to query
@param EntranceIndex Index of the entrance annotation within the slot (0 for first entrance)
@param OutOffset The local space offset of the entrance
@param OutRotation The local space rotation of the entrance
@return True if the entrance annotation was found at the given indices
```

<a id="sym-746139"></a>

## USmartObjectBlueprintFunctionLibrary::GetSlotEntranceTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 298 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::GetSlotEntranceTransform(const USmartObjectDefinition * Definition,int32 SlotIndex,int32 EntranceIndex,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-0746.md#sym-745518)

Комментарий исходника

```
Returns the entrance transform (offset and rotation combined) for a specific entrance annotation on a slot.
This is equivalent to GetSlotEntranceOffsetAndRotation but returns the result as a single FTransform.
@param Definition The smart object definition to query
@param SlotIndex Index of the slot to query
@param EntranceIndex Index of the entrance annotation within the slot (0 for first entrance)
@param OutTransform The local space transform of the entrance (translation from Offset, rotation from Rotation, unit scale)
@return True if the entrance annotation was found at the given indices
```

<a id="sym-746140"></a>

## USmartObjectBlueprintFunctionLibrary::GetSlotDefinitionDataByType

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 312 · prototype

```
UE_API bool USmartObjectBlueprintFunctionLibrary::GetSlotDefinitionDataByType(const USmartObjectDefinition * Definition,int32 SlotIndex,TArray<int32> & OutDefinitionData)
```

[Разбор связанной реализации](symbols-0746.md#sym-745519)

Комментарий исходника

```
Returns all definition data entries of a specific struct type from a slot's DefinitionData.
Set the output pin to the desired struct type (must inherit from FSmartObjectDefinitionData) to filter results.
The returned array contains copies of all matching entries, safe for Blueprint read access.
@note If the output type is a base class and the actual data is a derived type, only the base class fields
      will be copied (struct slicing). Use the most specific type you need for complete data.
@param Definition The smart object definition to query
@param SlotIndex Index of the slot to query
@param OutDefinitionData Output array of matching definition data structs (type determined by pin connection)
@return True if at least one matching entry was found
```

<a id="sym-746141"></a>

## USmartObjectBlueprintFunctionLibrary::DECLARE_FUNCTION

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 314 · prototype

```
USmartObjectBlueprintFunctionLibrary::DECLARE_FUNCTION(execGetSlotDefinitionDataByType)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-746142"></a>

## USmartObjectBlueprintFunctionLibrary::SetBlackboardValueAsSOClaimHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 317 · prototype

```
UE_API void USmartObjectBlueprintFunctionLibrary::SetBlackboardValueAsSOClaimHandle(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,const FSmartObjectClaimHandle & Value)
```

[Разбор связанной реализации](symbols-0746.md#sym-745514)

<a id="sym-746143"></a>

## USmartObjectBlueprintFunctionLibrary::GetBlackboardValueAsSOClaimHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectBlueprintFunctionLibrary.h, строка 320 · prototype

```
UE_API FSmartObjectClaimHandle USmartObjectBlueprintFunctionLibrary::GetBlackboardValueAsSOClaimHandle(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

[Разбор связанной реализации](symbols-0746.md#sym-745515)

<a id="sym-746144"></a>

## ADEPRECATED_SmartObjectCollection::ADEPRECATED_SmartObjectCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectCollection.h, строка 23 · prototype

```
ADEPRECATED_SmartObjectCollection::ADEPRECATED_SmartObjectCollection(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0746.md#sym-745521)

<a id="sym-746145"></a>

## ADEPRECATED_SmartObjectCollection::PostLoad

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectCollection.h, строка 25 · prototype

```
void ADEPRECATED_SmartObjectCollection::PostLoad()
```

[Разбор связанной реализации](symbols-0746.md#sym-745522)

<a id="sym-746146"></a>

## ADEPRECATED_SmartObjectCollection::ClearCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectCollection.h, строка 28 · prototype

```
void ADEPRECATED_SmartObjectCollection::ClearCollection()
```

[Разбор связанной реализации](symbols-0746.md#sym-745523)

Комментарий исходника

```
Removes all entries from the collection.
```

<a id="sym-746147"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 20 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FSmartObjectComponentEventSignature,const FSmartObjectEventData &,EventData,const AActor *,Interactor)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FSmartObjectComponentEventSignature,const FSmartObjectEventData &,EventData,const AActor *,Interactor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-746148"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FSmartObjectComponentEventNativeSignature,const FSmartObjectEventData & EventData,const AActor * Interactor)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FSmartObjectComponentEventNativeSignature,const FSmartObjectEventData & EventData,const AActor * Interactor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-746149"></a>

## USmartObjectComponent::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 59 · prototype

```
USmartObjectComponent::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSmartObjectComponentChanged,TNotNull<const USmartObjectComponent * >)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSmartObjectComponentChanged,TNotNull<const USmartObjectComponent * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-746150"></a>

## USmartObjectComponent::USmartObjectComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 61 · prototype

```
UE_API USmartObjectComponent::USmartObjectComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0746.md#sym-745524)

<a id="sym-746151"></a>

## USmartObjectComponent::GetSmartObjectBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 63 · prototype

```
UE_API FBox USmartObjectComponent::GetSmartObjectBounds() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745540)

<a id="sym-746152"></a>

## USmartObjectComponent::GetDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 67 · prototype

```
UE_API const USmartObjectDefinition * USmartObjectComponent::GetDefinition() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745541)

Комментарий исходника

```
@return Smart Object Definition with parameters applied.
```

<a id="sym-746153"></a>

## USmartObjectComponent::GetBaseDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 70 · prototype

```
UE_API const USmartObjectDefinition * USmartObjectComponent::GetBaseDefinition() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745542)

Комментарий исходника

```
@return Smart Object Definition without applied parameters.
```

<a id="sym-746154"></a>

## USmartObjectComponent::SetDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 74 · prototype

```
UE_API void USmartObjectComponent::SetDefinition(USmartObjectDefinition * DefinitionAsset)
```

[Разбор связанной реализации](symbols-0746.md#sym-745543)

Комментарий исходника

```
Sets the Smart Object Definition.
```

<a id="sym-746155"></a>

## USmartObjectComponent::GetCanBePartOfCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 76 · function

```
bool USmartObjectComponent::GetCanBePartOfCollection() const
```

AST · строки 76–79

```
78 Возвращает bCanBePartOfCollection
```

<a id="sym-746156"></a>

## USmartObjectComponent::GetRegistrationType

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 81 · function

```
ESmartObjectRegistrationType USmartObjectComponent::GetRegistrationType() const
```

AST · строки 81–84

```
83 Возвращает RegistrationType
```

<a id="sym-746157"></a>

## USmartObjectComponent::GetRegisteredHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 86 · function

```
FSmartObjectHandle USmartObjectComponent::GetRegisteredHandle() const
```

AST · строки 86–89

```
88 Возвращает RegisteredHandle
```

<a id="sym-746158"></a>

## USmartObjectComponent::SetRegisteredHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 91 · prototype

```
UE_API void USmartObjectComponent::SetRegisteredHandle(const FSmartObjectHandle Value,const ESmartObjectRegistrationType InRegistrationType)
```

[Разбор связанной реализации](symbols-0746.md#sym-745544)

<a id="sym-746159"></a>

## USmartObjectComponent::InvalidateRegisteredHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 92 · prototype

```
UE_API void USmartObjectComponent::InvalidateRegisteredHandle()
```

[Разбор связанной реализации](symbols-0746.md#sym-745545)

<a id="sym-746160"></a>

## USmartObjectComponent::OnRuntimeInstanceBound

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 94 · prototype

```
UE_API void USmartObjectComponent::OnRuntimeInstanceBound(FSmartObjectRuntime & RuntimeInstance)
```

[Разбор связанной реализации](symbols-0746.md#sym-745546)

<a id="sym-746161"></a>

## USmartObjectComponent::OnRuntimeInstanceUnbound

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 95 · prototype

```
UE_API void USmartObjectComponent::OnRuntimeInstanceUnbound(FSmartObjectRuntime & RuntimeInstance)
```

[Разбор связанной реализации](symbols-0746.md#sym-745547)

<a id="sym-746162"></a>

## USmartObjectComponent::SetSmartObjectEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 103 · prototype

```
UE_API bool USmartObjectComponent::SetSmartObjectEnabled(const bool bEnable) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745548)

Комментарий исходника

```
Enables or disables the smart object using the default reason (i.e. Gameplay).
@return false if it was not possible to change the enabled state (i.e. if it's not registered or there is no smart object subsystem).
```

<a id="sym-746163"></a>

## USmartObjectComponent::K2_SetSmartObjectEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 110 · prototype

```
UE_API bool USmartObjectComponent::K2_SetSmartObjectEnabled(const bool bEnable) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745549)

Комментарий исходника

```
Enables or disables the smart object using the default reason (i.e. Gameplay).
@return false if it was not possible to change the enabled state (i.e. if it's not registered or there is no smart object subsystem).
```

<a id="sym-746164"></a>

## USmartObjectComponent::SetSmartObjectEnabledForReason

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 120 · prototype

```
UE_API bool USmartObjectComponent::SetSmartObjectEnabledForReason(FGameplayTag ReasonTag,const bool bEnabled) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745550)

Комментарий исходника

```
Enables or disables the smart object for the specified reason.
@param ReasonTag Valid Tag to specify the reason for changing the enabled state of the object. Method will ensure if not valid (i.e. None).
@param bEnabled If true enables the smart object, disables otherwise.
@return false if it was not possible to change the enabled state (i.e. if it's not registered or there is no smart object subsystem).
```

<a id="sym-746165"></a>

## USmartObjectComponent::K2_SetSmartObjectEnabledForReason

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 129 · prototype

```
UE_API bool USmartObjectComponent::K2_SetSmartObjectEnabledForReason(FGameplayTag ReasonTag,const bool bEnabled) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745551)

Комментарий исходника

```
Enables or disables the smart object for the specified reason.
@param ReasonTag Valid Tag to specify the reason for changing the enabled state of the object. Method will ensure if not valid (i.e. None).
@param bEnabled If true enables the smart object, disables otherwise.
@return false if it was not possible to change the enabled state (i.e. if it's not registered or there is no smart object subsystem).
```

<a id="sym-746166"></a>

## USmartObjectComponent::IsSmartObjectEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 136 · prototype

```
UE_API bool USmartObjectComponent::IsSmartObjectEnabled() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745552)

Комментарий исходника

```
Returns the enabled state of the smart object regardless of the disabled reason.
@return True when associated smart object is set to be enabled. False otherwise.
```

<a id="sym-746167"></a>

## USmartObjectComponent::IsSmartObjectEnabledForReason

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 144 · prototype

```
UE_API bool USmartObjectComponent::IsSmartObjectEnabledForReason(FGameplayTag ReasonTag) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745553)

Комментарий исходника

```
Returns the enabled state of the smart object based on a specific reason.
@param ReasonTag Valid Tag to test if enabled for a specific reason. Method will ensure if not valid (i.e. None).
@return True when associated smart object is set to be enabled. False otherwise.
```

<a id="sym-746168"></a>

## USmartObjectComponent::GetOnSmartObjectEventNative

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 146 · function

```
FSmartObjectComponentEventNativeSignature & USmartObjectComponent::GetOnSmartObjectEventNative()
```

Границы Ctags · строки 146–149

```
148 Возвращает OnSmartObjectEventNative
```

<a id="sym-746169"></a>

## USmartObjectComponent::IsBoundToSimulation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 153 · function

```
bool USmartObjectComponent::IsBoundToSimulation() const
```

Возвращает результат EventDelegateHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает EventDelegateHandle.IsValid()
```

<a id="sym-746170"></a>

## USmartObjectComponent::ValidateGUIDForDeprecation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 160 · function

```
void USmartObjectComponent::ValidateGUIDForDeprecation()
```

Передаёт управление ValidateGUID без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает ValidateGUID()
```

<a id="sym-746171"></a>

## USmartObjectComponent::GetOnSmartObjectComponentChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 165 · function

```
FOnSmartObjectComponentChanged & USmartObjectComponent::GetOnSmartObjectComponentChanged()
```

Границы Ctags · строки 165–168

```
167 Возвращает OnSmartObjectComponentChanged
```

<a id="sym-746172"></a>

## USmartObjectComponent::GetDefinitionReference

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 171 · function

```
const FSmartObjectDefinitionReference & USmartObjectComponent::GetDefinitionReference() const
```

Границы Ctags · строки 171–174

```
173 Возвращает DefinitionRef
```

<a id="sym-746173"></a>

## USmartObjectComponent::GetMutableDefinitionReference

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 177 · function

```
FSmartObjectDefinitionReference & USmartObjectComponent::GetMutableDefinitionReference()
```

Границы Ctags · строки 177–180

```
179 Возвращает DefinitionRef
```

<a id="sym-746174"></a>

## USmartObjectComponent::GetActorDescProperties

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 182 · prototype

```
UE_API void USmartObjectComponent::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745555)

<a id="sym-746175"></a>

## USmartObjectComponent::GetComponentGuid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 186 · function

```
FGuid USmartObjectComponent::GetComponentGuid() const
```

AST · строки 186–189

```
188 Возвращает ComponentGuid
```

<a id="sym-746176"></a>

## USmartObjectComponent::GetComponentInstanceData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 193 · prototype

```
UE_API TStructOnScope<FActorComponentInstanceData> USmartObjectComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745554)

<a id="sym-746177"></a>

## USmartObjectComponent::GetLifetimeReplicatedProps

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 195 · prototype

```
UE_API void USmartObjectComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745525)

<a id="sym-746178"></a>

## USmartObjectComponent::OnRuntimeEventReceived

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 197 · prototype

```
UE_API void USmartObjectComponent::OnRuntimeEventReceived(const FSmartObjectEventData & Event)
```

[Разбор связанной реализации](symbols-0746.md#sym-745561)

<a id="sym-746179"></a>

## USmartObjectComponent::ReceiveOnEvent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 206 · prototype

```
UE_API void USmartObjectComponent::ReceiveOnEvent(const FSmartObjectEventData & EventData,const AActor * Interactor)
```

Явное объявление · строки 206–206

```
206 Объявляет событие USmartObjectComponent::ReceiveOnEvent для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-746180"></a>

## USmartObjectComponent::PostDuplicate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 208 · prototype

```
UE_API void USmartObjectComponent::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0746.md#sym-745531)

<a id="sym-746181"></a>

## USmartObjectComponent::Serialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 209 · prototype

```
UE_API void USmartObjectComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0746.md#sym-745530)

<a id="sym-746182"></a>

## USmartObjectComponent::OnRegister

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 211 · prototype

```
UE_API void USmartObjectComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0746.md#sym-745532)

<a id="sym-746183"></a>

## USmartObjectComponent::BeginPlay

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 213 · prototype

```
UE_API void USmartObjectComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0746.md#sym-745538)

<a id="sym-746184"></a>

## USmartObjectComponent::EndPlay

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 214 · prototype

```
UE_API void USmartObjectComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0746.md#sym-745539)

<a id="sym-746185"></a>

## USmartObjectComponent::OnUnregister

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 217 · prototype

```
UE_API void USmartObjectComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0746.md#sym-745534)

<a id="sym-746186"></a>

## USmartObjectComponent::PostEditImport

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 219 · prototype

```
UE_API void USmartObjectComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0746.md#sym-745535)

<a id="sym-746187"></a>

## USmartObjectComponent::PostEditUndo

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 220 · prototype

```
UE_API void USmartObjectComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0746.md#sym-745556)

<a id="sym-746188"></a>

## USmartObjectComponent::PostEditChangeProperty

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 221 · prototype

```
UE_API void USmartObjectComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0746.md#sym-745557)

<a id="sym-746189"></a>

## USmartObjectComponent::PreSave

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 222 · prototype

```
UE_API void USmartObjectComponent::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0746.md#sym-745558)

<a id="sym-746190"></a>

## USmartObjectComponent::RegisterToSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 225 · prototype

```
UE_API void USmartObjectComponent::RegisterToSubsystem()
```

[Разбор связанной реализации](symbols-0746.md#sym-745536)

<a id="sym-746191"></a>

## USmartObjectComponent::UnregisterFromSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 226 · prototype

```
UE_API void USmartObjectComponent::UnregisterFromSubsystem(const ESmartObjectUnregistrationType UnregistrationType)
```

[Разбор связанной реализации](symbols-0746.md#sym-745537)

<a id="sym-746192"></a>

## USmartObjectComponent::ValidateGUID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 259 · prototype

```
void USmartObjectComponent::ValidateGUID()
```

[Разбор связанной реализации](symbols-0746.md#sym-745526)

Комментарий исходника

```
Conditionally updates the GUID if it was never set
```

<a id="sym-746193"></a>

## USmartObjectComponent::UpdateGUID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 262 · prototype

```
UE_API void USmartObjectComponent::UpdateGUID()
```

[Разбор связанной реализации](symbols-0746.md#sym-745527)

Комментарий исходника

```
Assigns a new GUID to the component
```

<a id="sym-746194"></a>

## USmartObjectComponent::ApplyDeprecation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 273 · prototype

```
UE_API bool USmartObjectComponent::ApplyDeprecation()
```

[Разбор связанной реализации](symbols-0746.md#sym-745528)

Комментарий исходника

```
return true if applied or false if already applied
```

<a id="sym-746195"></a>

## USmartObjectComponent::ApplyParentDeprecation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 276 · prototype

```
UE_API bool USmartObjectComponent::ApplyParentDeprecation()
```

[Разбор связанной реализации](symbols-0746.md#sym-745529)

Комментарий исходника

```
return true if applied or  false if already applied
```

<a id="sym-746196"></a>

## FSmartObjectComponentInstanceData::FSmartObjectComponentInstanceData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 295 · prototype

```
FSmartObjectComponentInstanceData::FSmartObjectComponentInstanceData()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746197"></a>

## FSmartObjectComponentInstanceData::FSmartObjectComponentInstanceData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 297 · function

```
FSmartObjectComponentInstanceData::FSmartObjectComponentInstanceData(const TNotNull<const USmartObjectComponent * > SourceComponent)
```

AST · строки 297–302

```
298 Инициализирует — : FActorComponentInstanceData(SourceComponent) , SmartObjectDefinitionRef(SourceComponent->DefinitionRef) , OriginalGuid(SourceComponent->ComponentGuid)
301 Пустое тело функции.
```

<a id="sym-746198"></a>

## FSmartObjectComponentInstanceData::GetSmartObjectDefinitionReference

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 304 · function

```
const FSmartObjectDefinitionReference & FSmartObjectComponentInstanceData::GetSmartObjectDefinitionReference() const
```

Границы Ctags · строки 304–307

```
306 Возвращает SmartObjectDefinitionRef
```

<a id="sym-746199"></a>

## FSmartObjectComponentInstanceData::ContainsData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 310 · prototype

```
bool FSmartObjectComponentInstanceData::ContainsData() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745559)

<a id="sym-746200"></a>

## FSmartObjectComponentInstanceData::ApplyToComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectComponent.h, строка 311 · prototype

```
void FSmartObjectComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

[Разбор связанной реализации](symbols-0746.md#sym-745560)

<a id="sym-746201"></a>

## USmartObjectContainerRenderingComponent::USmartObjectContainerRenderingComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectContainerRenderingComponent.h, строка 19 · prototype

```
UE_API USmartObjectContainerRenderingComponent::USmartObjectContainerRenderingComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0746.md#sym-745565)

<a id="sym-746202"></a>

## USmartObjectContainerRenderingComponent::CreateSceneProxy

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectContainerRenderingComponent.h, строка 22 · prototype

```
UE_API FPrimitiveSceneProxy * USmartObjectContainerRenderingComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0746.md#sym-745566)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-746203"></a>

## USmartObjectContainerRenderingComponent::ShouldRecreateProxyOnUpdateTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectContainerRenderingComponent.h, строка 23 · function

```
bool USmartObjectContainerRenderingComponent::ShouldRecreateProxyOnUpdateTransform() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-746204"></a>

## USmartObjectContainerRenderingComponent::CalcBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectContainerRenderingComponent.h, строка 27 · prototype

```
UE_API FBoxSphereBounds USmartObjectContainerRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745567)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-746205"></a>

## USmartObjectDebugRenderingComponent::USmartObjectDebugRenderingComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDebugRenderingComponent.h, строка 21 · prototype

```
UE_API USmartObjectDebugRenderingComponent::USmartObjectDebugRenderingComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0746.md#sym-745568)

<a id="sym-746206"></a>

## USmartObjectDebugRenderingComponent::OnRegister

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDebugRenderingComponent.h, строка 25 · prototype

```
UE_API void USmartObjectDebugRenderingComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0746.md#sym-745569)

<a id="sym-746207"></a>

## USmartObjectDebugRenderingComponent::OnUnregister

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDebugRenderingComponent.h, строка 26 · prototype

```
UE_API void USmartObjectDebugRenderingComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0746.md#sym-745570)

<a id="sym-746208"></a>

## USmartObjectDebugRenderingComponent::CreateDebugSceneProxy

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDebugRenderingComponent.h, строка 28 · prototype

```
UE_API FDebugRenderSceneProxy * USmartObjectDebugRenderingComponent::CreateDebugSceneProxy()
```

[Разбор связанной реализации](symbols-0746.md#sym-745571)

<a id="sym-746209"></a>

## USmartObjectDebugRenderingComponent::DebugDraw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDebugRenderingComponent.h, строка 29 · function

```
void USmartObjectDebugRenderingComponent::DebugDraw(FDebugRenderSceneProxy * DebugProxy)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-746210"></a>

## USmartObjectDebugRenderingComponent::DebugDrawCanvas

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDebugRenderingComponent.h, строка 30 · function

```
void USmartObjectDebugRenderingComponent::DebugDrawCanvas(UCanvas * Canvas,APlayerController *)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-746211"></a>

## FSmartObjectDebugSceneProxy::FSmartObjectDebugSceneProxy

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDebugSceneProxy.h, строка 16 · prototype

```
UE_API FSmartObjectDebugSceneProxy::FSmartObjectDebugSceneProxy(const UPrimitiveComponent & InComponent,const EDrawType InDrawType=EDrawType::WireMesh,const TCHAR * InViewFlagName=nullptr)
```

[Разбор связанной реализации](symbols-0746.md#sym-745572)

<a id="sym-746212"></a>

## FSmartObjectDebugSceneProxy::GetViewRelevance

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDebugSceneProxy.h, строка 18 · prototype

```
UE_API FPrimitiveViewRelevance FSmartObjectDebugSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745573)

<a id="sym-746213"></a>

## FSmartObjectDebugSceneProxy::GetMemoryFootprint

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDebugSceneProxy.h, строка 19 · prototype

```
UE_API uint32 FSmartObjectDebugSceneProxy::GetMemoryFootprint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-746214"></a>

## UE::SmartObject::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 35 · prototype

```
UE::SmartObject::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnParametersChanged,const USmartObjectDefinition &)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnParametersChanged,const USmartObjectDefinition &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-746215"></a>

## UE::SmartObject::Delegates::DECLARE_DELEGATE_TwoParams

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 39 · prototype

```
UE::SmartObject::Delegates::DECLARE_DELEGATE_TwoParams(FOnGetAssetRegistryTags,const USmartObjectDefinition &,FAssetRegistryTagsContext)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetAssetRegistryTags,const USmartObjectDefinition &,FAssetRegistryTagsContext). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-746216"></a>

## UE::SmartObject::Delegates::DECLARE_DELEGATE_TwoParams

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 43 · prototype

```
UE::SmartObject::Delegates::DECLARE_DELEGATE_TwoParams(FOnSlotDefinitionCreated,USmartObjectDefinition &,FSmartObjectSlotDefinition &)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSlotDefinitionCreated,USmartObjectDefinition &,FSmartObjectSlotDefinition &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-746217"></a>

## UE::SmartObject::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 47 · prototype

```
UE::SmartObject::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSavingDefinition,const USmartObjectDefinition &)
```

Явное объявление · строки 47–47

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSavingDefinition,const USmartObjectDefinition &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-746218"></a>

## FSmartObjectDefinitionDataProxy::FSmartObjectDefinitionDataProxy

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 77 · prototype

```
FSmartObjectDefinitionDataProxy::FSmartObjectDefinitionDataProxy()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746219"></a>

## FSmartObjectDefinitionDataProxy::Make

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 80 · function

```
FSmartObjectDefinitionDataProxy FSmartObjectDefinitionDataProxy::Make(const T & Struct)
```

AST · строки 80–88

```
82 Объявляет — FSmartObjectDefinitionDataProxy NewProxy;
83 Вызывает NewProxy.Data.InitializeAsScriptStruct(TBaseStructure<T>::Get(), reinterpret_cast<const uint8*>(&Struct))
84 Ветка препроцессора — #if WITH_EDITORONLY_DATA
85   Записывает в NewProxy.ID значение FGuid::NewGuid()
87 Возвращает NewProxy
```

<a id="sym-746220"></a>

## FSmartObjectSlotDefinition::FSmartObjectSlotDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 109 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSmartObjectSlotDefinition::FSmartObjectSlotDefinition()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746221"></a>

## FSmartObjectSlotDefinition::FSmartObjectSlotDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 110 · prototype

```
FSmartObjectSlotDefinition::FSmartObjectSlotDefinition(const FSmartObjectSlotDefinition &)
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746222"></a>

## FSmartObjectSlotDefinition::FSmartObjectSlotDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 111 · prototype

```
FSmartObjectSlotDefinition::FSmartObjectSlotDefinition(FSmartObjectSlotDefinition &&)
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746223"></a>

## FSmartObjectSlotDefinition::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 112 · prototype

```
FSmartObjectSlotDefinition & FSmartObjectSlotDefinition::operator =(const FSmartObjectSlotDefinition &)
```

Явное объявление · строки 112–112

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-746224"></a>

## FSmartObjectSlotDefinition::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 113 · prototype

```
FSmartObjectSlotDefinition & FSmartObjectSlotDefinition::operator =(FSmartObjectSlotDefinition &&)
```

Явное объявление · строки 113–113

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-746225"></a>

## FSmartObjectSlotDefinition::GetDefinitionData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 121 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const T & FSmartObjectSlotDefinition::GetDefinitionData() const
```

Границы Ctags · строки 121–136

```
123 Операция — static_assert(TIsDerivedFrom<T, FSmartObjectDefinitionData>::IsDerived, "Given struct doesn't represent a valid definition data type. Make sure to inherit from FSmartObjectDefinitionData or one of its child-types.");
126 Перебор — for (const FSmartObjectDefinitionDataProxy& DataProxy : DefinitionData)
128   Если (DataProxy.Data.GetScriptStruct() && DataProxy.Data.GetScriptStruct()->IsChildOf(T::StaticStruct()))
131     Возвращает DataProxy.Data.Get<T>()
134 Вызывает checkf(false, TEXT("Failed to find slot definition data"))
135 Возвращает nullptr
```

<a id="sym-746226"></a>

## FSmartObjectSlotDefinition::GetDefinitionDataPtr

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 143 · function

```
const T * FSmartObjectSlotDefinition::GetDefinitionDataPtr() const
```

AST · строки 143–158

```
145 Операция — static_assert(TIsDerivedFrom<T, FSmartObjectDefinitionData>::IsDerived, "Given struct doesn't represent a valid definition data type. Make sure to inherit from FSmartObjectDefinitionData or one of its child-types.");
148 Перебор — for (const FSmartObjectDefinitionDataProxy& DataProxy : DefinitionData)
150   Если (DataProxy.Data.GetScriptStruct() && DataProxy.Data.GetScriptStruct()->IsChildOf(T::StaticStruct()))
153     Возвращает DataProxy.Data.GetPtr<T>()
157 Возвращает nullptr
```

<a id="sym-746227"></a>

## USmartObjectDefinition::USmartObjectDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 263 · prototype

```
UE_API USmartObjectDefinition::USmartObjectDefinition(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0746.md#sym-745578)

<a id="sym-746228"></a>

## USmartObjectDefinition::GetBehaviorDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 274 · prototype

```
UE_API const USmartObjectBehaviorDefinition * USmartObjectDefinition::GetBehaviorDefinition(const int32 SlotIndex,const TSubclassOf<USmartObjectBehaviorDefinition> & DefinitionClass) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745588)

Комментарий исходника

```
Retrieves a specific type of behavior definition for a given slot.
When the slot doesn't provide one or if the provided index is not valid
the search will look in the object default definitions.

@param SlotIndex			Index of the slot for which the definition is requested
@param DefinitionClass	Type of the requested behavior definition
@return The behavior definition found or null if none are available for the requested type.
```

<a id="sym-746229"></a>

## USmartObjectDefinition::GetPreconditions

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 277 · function

```
const FWorldConditionQueryDefinition & USmartObjectDefinition::GetPreconditions() const
```

Границы Ctags · строки 277–277

```
277 Возвращает Preconditions
```

<a id="sym-746230"></a>

## USmartObjectDefinition::GetMutablePreconditions

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 280 · function

```
FWorldConditionQueryDefinition & USmartObjectDefinition::GetMutablePreconditions()
```

Границы Ctags · строки 280–280

```
280 Возвращает Preconditions
```

<a id="sym-746231"></a>

## USmartObjectDefinition::GetSlots

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 283 · function

```
TConstArrayView<FSmartObjectSlotDefinition> USmartObjectDefinition::GetSlots() const
```

AST · строки 283–283

```
283 Возвращает Slots
```

<a id="sym-746232"></a>

## USmartObjectDefinition::GetSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 286 · function

```
const FSmartObjectSlotDefinition & USmartObjectDefinition::GetSlot(const int32 Index) const
```

Возвращает результат индексирования Slots значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Slots.

Границы Ctags · строки 286–286

```
286 Возвращает Slots[Index]
```

<a id="sym-746233"></a>

## USmartObjectDefinition::GetMutableSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 290 · function

```
FSmartObjectSlotDefinition & USmartObjectDefinition::GetMutableSlot(const int32 Index)
```

Возвращает результат индексирования Slots значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Slots.

Границы Ctags · строки 290–290

```
290 Возвращает Slots[Index]
```

<a id="sym-746234"></a>

## USmartObjectDefinition::IsValidSlotIndex

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 294 · function

```
bool USmartObjectDefinition::IsValidSlotIndex(const int32 SlotIndex) const
```

Возвращает результат Slots.IsValidIndex с аргументами SlotIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–294

```
294 Возвращает Slots.IsValidIndex(SlotIndex)
```

<a id="sym-746235"></a>

## USmartObjectDefinition::K2_GetSlots

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 297 · function

```
const TArray<FSmartObjectSlotDefinition> & USmartObjectDefinition::K2_GetSlots() const
```

Границы Ctags · строки 297–297

```
297 Возвращает Slots
```

<a id="sym-746236"></a>

## USmartObjectDefinition::GetMutableSlots

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 301 · function

```
TArrayView<FSmartObjectSlotDefinition> USmartObjectDefinition::GetMutableSlots()
```

AST · строки 301–301

```
301 Возвращает Slots
```

<a id="sym-746237"></a>

## USmartObjectDefinition::GetPreviewValidationFilterClass

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 304 · prototype

```
UE_API TSubclassOf<USmartObjectSlotValidationFilter> USmartObjectDefinition::GetPreviewValidationFilterClass() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745581)

Комментарий исходника

```
@return validation filter class for preview.
```

<a id="sym-746238"></a>

## USmartObjectDefinition::FindSlotByID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 307 · prototype

```
UE_API int32 USmartObjectDefinition::FindSlotByID(const FGuid ID) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745591)

Комментарий исходника

```
@return Index of the slot that has the specified ID, or INDEX_NONE if not found.
```

<a id="sym-746239"></a>

## USmartObjectDefinition::FindSlotAndDefinitionDataIndexByID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 315 · prototype

```
UE_API bool USmartObjectDefinition::FindSlotAndDefinitionDataIndexByID(const FGuid ID,int32 & OutSlotIndex,int32 & OutDefinitionDataIndex) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745593)

Комментарий исходника

```
Returns slot and definition data indices the ID represents.
@param ID ID of the slots or definition data to find
@param OutSlotIndex Index of the slot the ID points to
@param OutDefinitionDataIndex Index of the definition data the ID points to, or INDEX_NONE, if ID points directly to a slot.
@return true if ID matches data in the definition.
```

<a id="sym-746240"></a>

## USmartObjectDefinition::GetAssetRegistryTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 317 · prototype

```
UE_API void USmartObjectDefinition::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745595)

<a id="sym-746241"></a>

## USmartObjectDefinition::PostDuplicate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 320 · prototype

```
UE_API void USmartObjectDefinition::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0746.md#sym-745579)

<a id="sym-746242"></a>

## USmartObjectDefinition::GetBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 324 · prototype

```
UE_API FBox USmartObjectDefinition::GetBounds() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745584)

Комментарий исходника

```
Return bounds encapsulating all slots
```

<a id="sym-746243"></a>

## USmartObjectDefinition::DebugAddSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 327 · function

```
FSmartObjectSlotDefinition & USmartObjectDefinition::DebugAddSlot()
```

Возвращает результат Slots.AddDefaulted_GetRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 327–327

```
327 Возвращает Slots.AddDefaulted_GetRef()
```

<a id="sym-746244"></a>

## USmartObjectDefinition::GetSlotWorldTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 337 · prototype

```
UE_API FTransform USmartObjectDefinition::GetSlotWorldTransform(const int32 SlotIndex,const FTransform & OwnerTransform) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745587)

Комментарий исходника

```
Returns the transform (in world space) of the given slot index.
@param OwnerTransform Transform (in world space) of the slot owner.
@param SlotIndex Index within the list of slots.
@return Transform (in world space) of the slot associated to SlotIndex, or OwnerTransform if index is invalid.
@note Method will ensure on invalid slot index.
```

<a id="sym-746245"></a>

## USmartObjectDefinition::GetSlotActivityTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 345 · prototype

```
UE_API void USmartObjectDefinition::GetSlotActivityTags(const int32 SlotIndex,FGameplayTagContainer & OutActivityTags) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745585)

Комментарий исходника

```
Fills the provided GameplayTagContainer with the activity tags associated to the slot according to the tag merging policy.
@param SlotIndex	Index of the slot for which the tags are requested
@param OutActivityTags Tag container to fill with the activity tags associated to the slot
```

<a id="sym-746246"></a>

## USmartObjectDefinition::GetSlotActivityTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 352 · prototype

```
UE_API void USmartObjectDefinition::GetSlotActivityTags(const FSmartObjectSlotDefinition & SlotDefinition,FGameplayTagContainer & OutActivityTags) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745586)

Комментарий исходника

```
Fills the provided GameplayTagContainer with the activity tags associated to the slot according to the tag merging policy.
@param SlotDefinition Definition of the slot for which the tags are requested
@param OutActivityTags Tag container to fill with the activity tags associated to the slot
```

<a id="sym-746247"></a>

## USmartObjectDefinition::GetUserTagFilter

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 356 · function

```
const FGameplayTagQuery & USmartObjectDefinition::GetUserTagFilter() const
```

Границы Ctags · строки 356–356

```
356 Возвращает UserTagFilter
```

<a id="sym-746248"></a>

## USmartObjectDefinition::SetUserTagFilter

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 360 · function

```
void USmartObjectDefinition::SetUserTagFilter(const FGameplayTagQuery & InUserTagFilter)
```

Выполняет присваивание UserTagFilter из InUserTagFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 360–360

```
360 Записывает в UserTagFilter значение InUserTagFilter
```

<a id="sym-746249"></a>

## USmartObjectDefinition::GetActivityTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 364 · function

```
const FGameplayTagContainer & USmartObjectDefinition::GetActivityTags() const
```

Границы Ctags · строки 364–364

```
364 Возвращает ActivityTags
```

<a id="sym-746250"></a>

## USmartObjectDefinition::SetActivityTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 367 · function

```
void USmartObjectDefinition::SetActivityTags(const FGameplayTagContainer & InActivityTags)
```

Выполняет присваивание ActivityTags из InActivityTags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 367–367

```
367 Записывает в ActivityTags значение InActivityTags
```

<a id="sym-746251"></a>

## USmartObjectDefinition::GetUserTagsFilteringPolicy

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 371 · function

```
ESmartObjectTagFilteringPolicy USmartObjectDefinition::GetUserTagsFilteringPolicy() const
```

AST · строки 371–371

```
371 Возвращает UserTagsFilteringPolicy
```

<a id="sym-746252"></a>

## USmartObjectDefinition::SetUserTagsFilteringPolicy

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 374 · function

```
void USmartObjectDefinition::SetUserTagsFilteringPolicy(const ESmartObjectTagFilteringPolicy InUserTagsFilteringPolicy)
```

Выполняет присваивание UserTagsFilteringPolicy из InUserTagsFilteringPolicy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 374–374

```
374 Записывает в UserTagsFilteringPolicy значение InUserTagsFilteringPolicy
```

<a id="sym-746253"></a>

## USmartObjectDefinition::GetActivityTagsMergingPolicy

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 377 · function

```
ESmartObjectTagMergingPolicy USmartObjectDefinition::GetActivityTagsMergingPolicy() const
```

AST · строки 377–377

```
377 Возвращает ActivityTagsMergingPolicy
```

<a id="sym-746254"></a>

## USmartObjectDefinition::SetActivityTagsMergingPolicy

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 380 · function

```
void USmartObjectDefinition::SetActivityTagsMergingPolicy(const ESmartObjectTagMergingPolicy InActivityTagsMergingPolicy)
```

Выполняет присваивание ActivityTagsMergingPolicy из InActivityTagsMergingPolicy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 380–380

```
380 Записывает в ActivityTagsMergingPolicy значение InActivityTagsMergingPolicy
```

<a id="sym-746255"></a>

## USmartObjectDefinition::Validate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 390 · prototype

```
UE_API bool USmartObjectDefinition::Validate(TArray<TPair<EMessageSeverity::Type,FText>> * ErrorsToReport=nullptr) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745582)

Комментарий исходника

```
Performs validation for the current definition. The method will return on the first error encountered by default
but could go through all validations and report all errors (e.g. when saving the asset errors are reported to the user).
An object using an invalid definition will not be registered in the simulation.
The result of the validation is stored until next validation and can be retrieved using `IsDefinitionValid`.
@param ErrorsToReport Optional list of error messages that could be provided to report them
@return true if the definition is valid
```

<a id="sym-746256"></a>

## LexToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 393 · function

```
FString LexToString(const USmartObjectDefinition & Definition)
```

AST · строки 393–400

```
395 Возвращает FString::Printf(TEXT("NumSlots=%d NumDefs=%d HasUserFilter=%s HasPreConditions=%s"), Definition.Slots.Num(), Definition.DefaultBehaviorDefinitions.Num(), *LexToString(!Definition.UserTagFilter.IsEmpty()), *LexToString(Definition.Preconditions.IsValid()))
```

<a id="sym-746257"></a>

## USmartObjectDefinition::HasBeenValidated

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 410 · function

```
bool USmartObjectDefinition::HasBeenValidated() const
```

Возвращает результат bValid.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–410

```
410 Возвращает bValid.IsSet()
```

<a id="sym-746258"></a>

## USmartObjectDefinition::IsDefinitionValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 420 · function

```
bool USmartObjectDefinition::IsDefinitionValid() const
```

Возвращает результат bValid.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–420

```
420 Возвращает bValid.Get(false)
```

<a id="sym-746259"></a>

## USmartObjectDefinition::GetWorldConditionSchema

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 438 · function

```
const USmartObjectWorldConditionSchema * USmartObjectDefinition::GetWorldConditionSchema() const
```

Возвращает результат WorldConditionSchemaClass.GetDefaultObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–438

```
438 Возвращает WorldConditionSchemaClass.GetDefaultObject()
```

<a id="sym-746260"></a>

## USmartObjectDefinition::GetWorldConditionSchemaClass

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 439 · function

```
const TSubclassOf<USmartObjectWorldConditionSchema> & USmartObjectDefinition::GetWorldConditionSchemaClass() const
```

Границы Ctags · строки 439–439

```
439 Возвращает WorldConditionSchemaClass
```

<a id="sym-746261"></a>

## USmartObjectDefinition::GetDefinitionData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 446 · function

```
const T & USmartObjectDefinition::GetDefinitionData() const
```

Границы Ctags · строки 446–462

```
448 Операция — static_assert(TIsDerivedFrom<T, FSmartObjectDefinitionData>::IsDerived, "Given struct doesn't represent a valid definition data type. Make sure to inherit from FSmartObjectDefinitionData or one of its child-types.");
451 Перебор — for (const FSmartObjectDefinitionDataProxy& DataProxy : DefinitionData)
453   Если (DataProxy.Data.GetScriptStruct() && DataProxy.Data.GetScriptStruct()->IsChildOf(T::StaticStruct()))
456     Возвращает DataProxy.Data.Get<T>()
460 Вызывает checkf(false, TEXT("Failed to find definition data"))
461 Возвращает nullptr
```

<a id="sym-746262"></a>

## USmartObjectDefinition::GetDefinitionDataPtr

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 469 · function

```
const T * USmartObjectDefinition::GetDefinitionDataPtr() const
```

AST · строки 469–484

```
471 Операция — static_assert(TIsDerivedFrom<T, FSmartObjectDefinitionData>::IsDerived, "Given struct doesn't represent a valid definition data type. Make sure to inherit from FSmartObjectDefinitionData or one of its child-types.");
474 Перебор — for (const FSmartObjectDefinitionDataProxy& DataProxy : DefinitionData)
476   Если (DataProxy.Data.GetScriptStruct() && DataProxy.Data.GetScriptStruct()->IsChildOf(T::StaticStruct()))
479     Возвращает DataProxy.Data.GetPtr<T>()
483 Возвращает nullptr
```

<a id="sym-746263"></a>

## USmartObjectDefinition::GetDefaultParameters

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 487 · function

```
const FInstancedPropertyBag & USmartObjectDefinition::GetDefaultParameters() const
```

Границы Ctags · строки 487–490

```
489 Возвращает Parameters
```

<a id="sym-746264"></a>

## USmartObjectDefinition::GetAssetVariation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 497 · prototype

```
USmartObjectDefinition * USmartObjectDefinition::GetAssetVariation(const FInstancedPropertyBag & Parameters,UWorld * World)
```

[Разбор связанной реализации](symbols-0746.md#sym-745609)

Комментарий исходника

```
Returns a variation of this asset with specified parameters applied.
The variations are cached, and if a variation with same parameters is already in use, the existing asset is returned.
@return Pointer to an asset variation.
```

<a id="sym-746265"></a>

## USmartObjectDefinition::GetVariationParametersHash

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 503 · prototype

```
UE_API uint64 USmartObjectDefinition::GetVariationParametersHash(const FInstancedPropertyBag & Parameters)
```

[Разбор связанной реализации](symbols-0746.md#sym-745608)

Комментарий исходника

```
Calculates hash of the parameters.
@return hash calculated for the provided bag of parameters.
```

<a id="sym-746266"></a>

## USmartObjectDefinition::GetBindingDataView

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 508 · prototype

```
UE_API bool USmartObjectDefinition::GetBindingDataView(const FPropertyBindingBinding & InBinding,EBindingSide InSide,FPropertyBindingDataView & OutDataView)
```

[Разбор связанной реализации](symbols-0746.md#sym-745626)

Комментарий исходника

```
~ Begin IPropertyBindingBindingCollectionOwner interface
```

<a id="sym-746267"></a>

## USmartObjectDefinition::GetBindingDataViewByID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 511 · prototype

```
UE_API bool USmartObjectDefinition::GetBindingDataViewByID(const FGuid InStructID,FPropertyBindingDataView & OutDataView) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745621)

<a id="sym-746268"></a>

## USmartObjectDefinition::GetBindableStructByID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 512 · prototype

```
UE_API bool USmartObjectDefinition::GetBindableStructByID(const FGuid InStructID,TInstancedStruct<FPropertyBindingBindableStructDescriptor> & OutDesc) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745622)

<a id="sym-746269"></a>

## USmartObjectDefinition::GetBindableStructs

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 513 · prototype

```
UE_API void USmartObjectDefinition::GetBindableStructs(const FGuid InTargetStructID,TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & OutStructDescs) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745617)

<a id="sym-746270"></a>

## USmartObjectDefinition::CreateParametersForStruct

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 514 · prototype

```
UE_API void USmartObjectDefinition::CreateParametersForStruct(const FGuid InStructID,TArrayView<UE::PropertyBinding::FPropertyCreationDescriptor> InOutCreationDescs)
```

[Разбор связанной реализации](symbols-0746.md#sym-745625)

<a id="sym-746271"></a>

## USmartObjectDefinition::OnPropertyBindingChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 515 · prototype

```
UE_API void USmartObjectDefinition::OnPropertyBindingChanged(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

[Разбор связанной реализации](symbols-0746.md#sym-745620)

<a id="sym-746272"></a>

## USmartObjectDefinition::GetEditorPropertyBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 516 · prototype

```
UE_API FPropertyBindingBindingCollection * USmartObjectDefinition::GetEditorPropertyBindings()
```

[Разбор связанной реализации](symbols-0746.md#sym-745618)

<a id="sym-746273"></a>

## USmartObjectDefinition::GetEditorPropertyBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 517 · prototype

```
UE_API const FPropertyBindingBindingCollection * USmartObjectDefinition::GetEditorPropertyBindings() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745619)

<a id="sym-746274"></a>

## USmartObjectDefinition::GetFallbackStructID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 518 · prototype

```
UE_API FGuid USmartObjectDefinition::GetFallbackStructID() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745624)

<a id="sym-746275"></a>

## USmartObjectDefinition::UpdateSlotReferences

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 521 · prototype

```
UE_API void USmartObjectDefinition::UpdateSlotReferences()
```

[Разбор связанной реализации](symbols-0746.md#sym-745600)

<a id="sym-746276"></a>

## USmartObjectDefinition::UpdateBindingPaths

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 524 · prototype

```
UE_API void USmartObjectDefinition::UpdateBindingPaths()
```

[Разбор связанной реализации](symbols-0746.md#sym-745601)

Комментарий исходника

```
Updates the path for all bindings from the associated value and remove invalid ones.
```

<a id="sym-746277"></a>

## USmartObjectDefinition::UpdateAndValidatePath

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 531 · prototype

```
UE_API bool USmartObjectDefinition::UpdateAndValidatePath(FPropertyBindingPath & Path) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745603)

Комментарий исходника

```
Updates a single path and returns whether it is still valid.
@param Path The path to update and validate
@return Whether the path has been updated successfully and still valid
```

<a id="sym-746278"></a>

## USmartObjectDefinition::GetDataHandleByID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 533 · prototype

```
UE_API FSmartObjectDefinitionDataHandle USmartObjectDefinition::GetDataHandleByID(const FGuid StructID)
```

[Разбор связанной реализации](symbols-0746.md#sym-745623)

<a id="sym-746279"></a>

## USmartObjectDefinition::GetPreloadDependencies

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 535 · prototype

```
UE_API void USmartObjectDefinition::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-0746.md#sym-745597)

<a id="sym-746280"></a>

## USmartObjectDefinition::PostEditChangeChainProperty

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 536 · prototype

```
UE_API void USmartObjectDefinition::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0746.md#sym-745596)

<a id="sym-746281"></a>

## USmartObjectDefinition::PreSave

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 537 · prototype

```
UE_API void USmartObjectDefinition::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0746.md#sym-745598)

<a id="sym-746282"></a>

## USmartObjectDefinition::CollectSaveOverrides

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 538 · prototype

```
UE_API void USmartObjectDefinition::CollectSaveOverrides(FObjectCollectSaveOverridesContext SaveContext)
```

[Разбор связанной реализации](symbols-0746.md#sym-745599)

<a id="sym-746283"></a>

## USmartObjectDefinition::IsDataValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 539 · prototype

```
UE_API EDataValidationResult USmartObjectDefinition::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745580)

<a id="sym-746284"></a>

## USmartObjectDefinition::PostInitProperties

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 542 · prototype

```
UE_API void USmartObjectDefinition::PostInitProperties()
```

[Разбор связанной реализации](symbols-0746.md#sym-745604)

<a id="sym-746285"></a>

## USmartObjectDefinition::Serialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 543 · prototype

```
UE_API void USmartObjectDefinition::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0746.md#sym-745605)

<a id="sym-746286"></a>

## USmartObjectDefinition::PostLoad

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 544 · prototype

```
UE_API void USmartObjectDefinition::PostLoad()
```

[Разбор связанной реализации](symbols-0746.md#sym-745607)

<a id="sym-746287"></a>

## USmartObjectDefinition::GetBehaviorDefinitionByType

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 550 · prototype

```
const USmartObjectBehaviorDefinition * USmartObjectDefinition::GetBehaviorDefinitionByType(const TArray<USmartObjectBehaviorDefinition * > & BehaviorDefinitions,const TSubclassOf<USmartObjectBehaviorDefinition> & DefinitionClass)
```

[Разбор связанной реализации](symbols-0746.md#sym-745589)

Комментарий исходника

```
Finds first behavior definition of a given class in the provided list of definitions.
```

<a id="sym-746288"></a>

## USmartObjectDefinition::ApplyParameters

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 552 · prototype

```
void USmartObjectDefinition::ApplyParameters()
```

[Разбор связанной реализации](symbols-0746.md#sym-745611)

<a id="sym-746289"></a>

## USmartObjectDefinition::GetDataView

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 553 · prototype

```
bool USmartObjectDefinition::GetDataView(const FSmartObjectDefinitionDataHandle DataHandle,FPropertyBindingDataView & OutDataView)
```

[Разбор связанной реализации](symbols-0746.md#sym-745627)

<a id="sym-746290"></a>

## USmartObjectDefinition::EnsureValidGuids

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 556 · prototype

```
void USmartObjectDefinition::EnsureValidGuids()
```

[Разбор связанной реализации](symbols-0746.md#sym-745613)

<a id="sym-746291"></a>

## USmartObjectDefinition::UpdatePropertyBindings

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 557 · prototype

```
void USmartObjectDefinition::UpdatePropertyBindings()
```

[Разбор связанной реализации](symbols-0746.md#sym-745614)

<a id="sym-746292"></a>

## USmartObjectDefinition::FSmartObjectDefinitionAssetVariation::FSmartObjectDefinitionAssetVariation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 563 · prototype

```
USmartObjectDefinition::FSmartObjectDefinitionAssetVariation::FSmartObjectDefinitionAssetVariation()
```

Явное объявление · строки 563–563

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746293"></a>

## USmartObjectDefinition::FSmartObjectDefinitionAssetVariation::FSmartObjectDefinitionAssetVariation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinition.h, строка 565 · function

```
USmartObjectDefinition::FSmartObjectDefinitionAssetVariation::FSmartObjectDefinitionAssetVariation(USmartObjectDefinition * InDefinitionAsset,uint64 InParametersHash)
```

AST · строки 565–569

```
566 Инициализирует — : DefinitionAsset(InDefinitionAsset) , ParametersHash(InParametersHash)
568 Пустое тело функции.
```

<a id="sym-746294"></a>

## FSmartObjectDefinitionBindableStructDescriptor::FSmartObjectDefinitionBindableStructDescriptor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionBindableStructDescriptor.h, строка 18 · prototype

```
FSmartObjectDefinitionBindableStructDescriptor::FSmartObjectDefinitionBindableStructDescriptor()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746295"></a>

## FSmartObjectDefinitionBindableStructDescriptor::FSmartObjectDefinitionBindableStructDescriptor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionBindableStructDescriptor.h, строка 21 · function

```
FSmartObjectDefinitionBindableStructDescriptor::FSmartObjectDefinitionBindableStructDescriptor(const FName & InName,const UStruct * InStruct,const FGuid & InGuid,const FSmartObjectDefinitionDataHandle & DataHandle)
```

AST · строки 21–25

```
22 Инициализирует — : FPropertyBindingBindableStructDescriptor(InName, InStruct, InGuid) , DataHandle(DataHandle)
24 Пустое тело функции.
```

<a id="sym-746296"></a>

## FSmartObjectDefinitionPropertyBinding::GetSourceDataHandleStruct

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionPropertyBinding.h, строка 38 · function

```
FConstStructView FSmartObjectDefinitionPropertyBinding::GetSourceDataHandleStruct() const
```

Возвращает результат FConstStructView::Make с аргументами SourceDataHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FConstStructView::Make(SourceDataHandle)
```

<a id="sym-746297"></a>

## FSmartObjectDefinitionPropertyBinding::FSmartObjectDefinitionPropertyBinding

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionPropertyBinding.h, строка 60 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSmartObjectDefinitionPropertyBinding::FSmartObjectDefinitionPropertyBinding(const FSmartObjectDefinitionPropertyBinding & Other)
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746298"></a>

## FSmartObjectDefinitionPropertyBinding::FSmartObjectDefinitionPropertyBinding

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionPropertyBinding.h, строка 61 · prototype

```
FSmartObjectDefinitionPropertyBinding::FSmartObjectDefinitionPropertyBinding(FSmartObjectDefinitionPropertyBinding && Other)
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746299"></a>

## FSmartObjectDefinitionPropertyBinding::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionPropertyBinding.h, строка 62 · prototype

```
FSmartObjectDefinitionPropertyBinding & FSmartObjectDefinitionPropertyBinding::operator =(const FSmartObjectDefinitionPropertyBinding & Other)
```

Явное объявление · строки 62–62

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-746300"></a>

## FSmartObjectDefinitionPropertyBinding::PostSerialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionPropertyBinding.h, строка 64 · prototype

```
UE_API void FSmartObjectDefinitionPropertyBinding::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0746.md#sym-745484)

<a id="sym-746301"></a>

## FSmartObjectDefinitionReference::FSmartObjectDefinitionReference

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 20 · prototype

```
FSmartObjectDefinitionReference::FSmartObjectDefinitionReference()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746302"></a>

## FSmartObjectDefinitionReference::FSmartObjectDefinitionReference

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 21 · function

```
FSmartObjectDefinitionReference::FSmartObjectDefinitionReference(const USmartObjectDefinition * Definition)
```

AST · строки 21–24

```
22 Инициализирует — : SmartObjectDefinition(Definition)
23 Пустое тело функции.
```

<a id="sym-746303"></a>

## FSmartObjectDefinitionReference::operator ==

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 26 · function

```
bool FSmartObjectDefinitionReference::operator ==(const FSmartObjectDefinitionReference & RHS) const
```

AST · строки 26–31

```
28 Возвращает SmartObjectDefinition == RHS.SmartObjectDefinition && Parameters.Identical(&RHS.Parameters, 0) && PropertyOverrides == RHS.PropertyOverrides
```

<a id="sym-746304"></a>

## FSmartObjectDefinitionReference::operator !=

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 33 · function

```
bool FSmartObjectDefinitionReference::operator !=(const FSmartObjectDefinitionReference & RHS) const
```

AST · строки 33–36

```
35 Возвращает !(*this == RHS)
```

<a id="sym-746305"></a>

## FSmartObjectDefinitionReference::IsValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 39 · function

```
bool FSmartObjectDefinitionReference::IsValid() const
```

Результат определяет оператор != для левого операнда SmartObjectDefinition и правого операнда nullptr.

AST · строки 39–42

```
41 Возвращает SmartObjectDefinition != nullptr
```

<a id="sym-746306"></a>

## FSmartObjectDefinitionReference::GetAssetVariation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 48 · prototype

```
UE_API USmartObjectDefinition * FSmartObjectDefinitionReference::GetAssetVariation(UWorld * World) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745628)

Комментарий исходника

```
Returns a variation of the USmartObjectDefinition based on the parameters defined in the reference.
@return Pointer to an asset variation.
```

<a id="sym-746307"></a>

## FSmartObjectDefinitionReference::SetSmartObjectDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 51 · function

```
void FSmartObjectDefinitionReference::SetSmartObjectDefinition(USmartObjectDefinition * NewSmartObjectDefinition)
```

AST · строки 51–55

```
53 Записывает в SmartObjectDefinition значение NewSmartObjectDefinition
54 Вызывает SyncParameters()
```

<a id="sym-746308"></a>

## FSmartObjectDefinitionReference::GetSmartObjectDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 58 · function

```
const USmartObjectDefinition * FSmartObjectDefinitionReference::GetSmartObjectDefinition() const
```

AST · строки 58–61

```
60 Возвращает SmartObjectDefinition
```

<a id="sym-746309"></a>

## FSmartObjectDefinitionReference::GetParameters

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 64 · function

```
const FInstancedPropertyBag & FSmartObjectDefinitionReference::GetParameters() const
```

Границы Ctags · строки 64–68

```
66 Вызывает ConditionallySyncParameters()
67 Возвращает Parameters
```

<a id="sym-746310"></a>

## FSmartObjectDefinitionReference::GetMutableParameters

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 71 · function

```
FInstancedPropertyBag & FSmartObjectDefinitionReference::GetMutableParameters()
```

Границы Ctags · строки 71–75

```
73 Вызывает ConditionallySyncParameters()
74 Возвращает Parameters
```

<a id="sym-746311"></a>

## FSmartObjectDefinitionReference::SyncParameters

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 80 · prototype

```
UE_API void FSmartObjectDefinitionReference::SyncParameters()
```

[Разбор связанной реализации](symbols-0746.md#sym-745629)

Комментарий исходника

```
Enforce self parameters to be compatible with those exposed by the selected SmartObject Definition asset.
```

<a id="sym-746312"></a>

## FSmartObjectDefinitionReference::RequiresParametersSync

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 86 · prototype

```
UE_API bool FSmartObjectDefinitionReference::RequiresParametersSync() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745630)

Комментарий исходника

```
Indicates if current parameters are compatible with those available in the selected SmartObject Definition asset.
@return true when parameters requires to be synced to be compatible with those available in the selected SmartObject Definition asset, false otherwise.
```

<a id="sym-746313"></a>

## FSmartObjectDefinitionReference::ConditionallySyncParameters

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 89 · prototype

```
UE_API void FSmartObjectDefinitionReference::ConditionallySyncParameters() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745631)

Комментарий исходника

```
Sync parameters to match the asset if required.
```

<a id="sym-746314"></a>

## FSmartObjectDefinitionReference::IsPropertyOverridden

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 92 · function

```
bool FSmartObjectDefinitionReference::IsPropertyOverridden(const FGuid PropertyID) const
```

Возвращает результат PropertyOverrides.Contains с аргументами PropertyID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает PropertyOverrides.Contains(PropertyID)
```

<a id="sym-746315"></a>

## FSmartObjectDefinitionReference::SetPropertyOverridden

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 98 · prototype

```
UE_API void FSmartObjectDefinitionReference::SetPropertyOverridden(const FGuid PropertyID,const bool bIsOverridden)
```

[Разбор связанной реализации](symbols-0746.md#sym-745632)

Комментарий исходника

```
Sets the override status of specified property by ID.
```

<a id="sym-746316"></a>

## FSmartObjectDefinitionReference::SerializeFromMismatchedTag

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectDefinitionReference.h, строка 100 · prototype

```
UE_API bool FSmartObjectDefinitionReference::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0746.md#sym-745633)

<a id="sym-746317"></a>

## USmartObjectHashGrid::Add

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectHashGrid.h, строка 32 · prototype

```
UE_API void USmartObjectHashGrid::Add(const FSmartObjectHandle Handle,const FBox & Bounds,FInstancedStruct & OutHandle)
```

[Разбор связанной реализации](symbols-0746.md#sym-745635)

<a id="sym-746318"></a>

## USmartObjectHashGrid::Remove

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectHashGrid.h, строка 33 · prototype

```
UE_API void USmartObjectHashGrid::Remove(const FSmartObjectHandle Handle,FStructView EntryData)
```

[Разбор связанной реализации](symbols-0746.md#sym-745636)

<a id="sym-746319"></a>

## USmartObjectHashGrid::Find

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectHashGrid.h, строка 34 · prototype

```
UE_API void USmartObjectHashGrid::Find(const FBox & QueryBox,TArray<FSmartObjectHandle> & OutResults)
```

[Разбор связанной реализации](symbols-0746.md#sym-745637)

<a id="sym-746320"></a>

## USmartObjectHashGrid::Draw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectHashGrid.h, строка 37 · prototype

```
UE_API void USmartObjectHashGrid::Draw(FDebugRenderSceneProxy * DebugProxy)
```

[Разбор связанной реализации](symbols-0746.md#sym-745638)

<a id="sym-746321"></a>

## FSmartObjectOctreeElement::FSmartObjectOctreeElement

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectOctree.h, строка 28 · prototype

```
UE_API FSmartObjectOctreeElement::FSmartObjectOctreeElement(const FBoxCenterAndExtent & Bounds,const FSmartObjectHandle SmartObjectHandle,const FSmartObjectOctreeIDSharedRef & SharedOctreeID)
```

[Разбор связанной реализации](symbols-0746.md#sym-745639)

<a id="sym-746322"></a>

## FSmartObjectOctreeSemantics::GetBoundingBox

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectOctree.h, строка 39 · function

```
const FBoxCenterAndExtent & FSmartObjectOctreeSemantics::GetBoundingBox(const FSmartObjectOctreeElement & Element)
```

Границы Ctags · строки 39–42

```
41 Возвращает Element.Bounds
```

<a id="sym-746323"></a>

## FSmartObjectOctreeSemantics::AreElementsEqual

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectOctree.h, строка 44 · function

```
bool FSmartObjectOctreeSemantics::AreElementsEqual(const FSmartObjectOctreeElement & A,const FSmartObjectOctreeElement & B)
```

Результат определяет оператор == для левого операнда A.SmartObjectHandle и правого операнда B.SmartObjectHandle.

AST · строки 44–47

```
46 Возвращает A.SmartObjectHandle == B.SmartObjectHandle
```

<a id="sym-746324"></a>

## FSmartObjectOctreeSemantics::SetElementId

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectOctree.h, строка 49 · prototype

```
void FSmartObjectOctreeSemantics::SetElementId(const FSmartObjectOctreeElement & Element,FOctreeElementId2 Id)
```

[Разбор связанной реализации](symbols-0746.md#sym-745646)

<a id="sym-746325"></a>

## FSmartObjectOctree::FSmartObjectOctree

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectOctree.h, строка 55 · prototype

```
FSmartObjectOctree::FSmartObjectOctree()
```

[Разбор связанной реализации](symbols-0746.md#sym-745640)

<a id="sym-746326"></a>

## FSmartObjectOctree::FSmartObjectOctree

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectOctree.h, строка 56 · prototype

```
FSmartObjectOctree::FSmartObjectOctree(const FVector & Origin,FVector::FReal Radius)
```

[Разбор связанной реализации](symbols-0746.md#sym-745641)

<a id="sym-746327"></a>

## FSmartObjectOctree::~FSmartObjectOctree

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectOctree.h, строка 57 · prototype

```
FSmartObjectOctree::~FSmartObjectOctree()
```

[Разбор связанной реализации](symbols-0746.md#sym-745642)

<a id="sym-746328"></a>

## FSmartObjectOctree::AddNode

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectOctree.h, строка 60 · prototype

```
void FSmartObjectOctree::AddNode(const FBoxCenterAndExtent & Bounds,const FSmartObjectHandle SmartObjectHandle,const FSmartObjectOctreeIDSharedRef & SharedOctreeID)
```

[Разбор связанной реализации](symbols-0746.md#sym-745643)

Комментарий исходника

```
Add new node and initialize using SmartObject runtime data
```

<a id="sym-746329"></a>

## FSmartObjectOctree::UpdateNode

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectOctree.h, строка 63 · prototype

```
void FSmartObjectOctree::UpdateNode(const FOctreeElementId2 & Id,const FBox & NewBounds)
```

[Разбор связанной реализации](symbols-0746.md#sym-745644)

Комментарий исходника

```
Updates element bounds remove/add operation
```

<a id="sym-746330"></a>

## FSmartObjectOctree::RemoveNode

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectOctree.h, строка 66 · prototype

```
void FSmartObjectOctree::RemoveNode(const FOctreeElementId2 & Id)
```

[Разбор связанной реализации](symbols-0746.md#sym-745645)

Комментарий исходника

```
Remove node
```

<a id="sym-746331"></a>

## FSmartObjectOctreeEntryData::FSmartObjectOctreeEntryData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectOctree.h, строка 74 · function

```
FSmartObjectOctreeEntryData::FSmartObjectOctreeEntryData()
```

AST · строки 74–74

```
74 Инициализирует — : SharedOctreeID(MakeShareable(new FSmartObjectOctreeID()))
74 Пустое тело функции.
```

<a id="sym-746332"></a>

## USmartObjectOctree::Add

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectOctree.h, строка 85 · prototype

```
UE_API void USmartObjectOctree::Add(const FSmartObjectHandle Handle,const FBox & Bounds,FInstancedStruct & OutHandle)
```

[Разбор связанной реализации](symbols-0746.md#sym-745648)

<a id="sym-746333"></a>

## USmartObjectOctree::Remove

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectOctree.h, строка 86 · prototype

```
UE_API void USmartObjectOctree::Remove(const FSmartObjectHandle Handle,FStructView EntryData)
```

[Разбор связанной реализации](symbols-0746.md#sym-745649)

<a id="sym-746334"></a>

## USmartObjectOctree::Find

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectOctree.h, строка 87 · prototype

```
UE_API void USmartObjectOctree::Find(const FBox & QueryBox,TArray<FSmartObjectHandle> & OutResults)
```

[Разбор связанной реализации](symbols-0746.md#sym-745650)

<a id="sym-746335"></a>

## USmartObjectOctree::SetBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectOctree.h, строка 88 · prototype

```
UE_API void USmartObjectOctree::SetBounds(const FBox & Bounds)
```

[Разбор связанной реализации](symbols-0746.md#sym-745647)

<a id="sym-746336"></a>

## FSmartObjectCollectionEntry::FSmartObjectCollectionEntry

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 29 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSmartObjectCollectionEntry::FSmartObjectCollectionEntry()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746337"></a>

## FSmartObjectCollectionEntry::FSmartObjectCollectionEntry

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 30 · prototype

```
FSmartObjectCollectionEntry::FSmartObjectCollectionEntry(const FSmartObjectCollectionEntry & Other)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746338"></a>

## FSmartObjectCollectionEntry::FSmartObjectCollectionEntry

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 31 · prototype

```
FSmartObjectCollectionEntry::FSmartObjectCollectionEntry(FSmartObjectCollectionEntry && Other)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746339"></a>

## FSmartObjectCollectionEntry::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 32 · prototype

```
FSmartObjectCollectionEntry & FSmartObjectCollectionEntry::operator =(const FSmartObjectCollectionEntry & Other)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-746340"></a>

## FSmartObjectCollectionEntry::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 33 · prototype

```
FSmartObjectCollectionEntry & FSmartObjectCollectionEntry::operator =(FSmartObjectCollectionEntry && Other)
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-746341"></a>

## FSmartObjectCollectionEntry::FSmartObjectCollectionEntry

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 34 · prototype

```
UE_API FSmartObjectCollectionEntry::FSmartObjectCollectionEntry(const FSmartObjectHandle SmartObjectHandle,TNotNull<USmartObjectComponent * > SmartObjectComponent,const uint32 DefinitionIndex)
```

[Разбор связанной реализации](symbols-0746.md#sym-745654)

<a id="sym-746342"></a>

## FSmartObjectCollectionEntry::GetHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 37 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FSmartObjectHandle & FSmartObjectCollectionEntry::GetHandle() const
```

Границы Ctags · строки 37–40

```
39 Возвращает Handle
```

<a id="sym-746343"></a>

## FSmartObjectCollectionEntry::GetComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 42 · prototype

```
USmartObjectComponent * FSmartObjectCollectionEntry::GetComponent() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745655)

<a id="sym-746344"></a>

## FSmartObjectCollectionEntry::GetTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 44 · function

```
FTransform FSmartObjectCollectionEntry::GetTransform() const
```

AST · строки 44–47

```
46 Возвращает Transform
```

<a id="sym-746345"></a>

## FSmartObjectCollectionEntry::GetBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 49 · function

```
const FBox & FSmartObjectCollectionEntry::GetBounds() const
```

Границы Ctags · строки 49–52

```
51 Возвращает Bounds
```

<a id="sym-746346"></a>

## FSmartObjectCollectionEntry::GetWorldBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 54 · function

```
FBox FSmartObjectCollectionEntry::GetWorldBounds() const
```

AST · строки 54–57

```
56 Возвращает Bounds.MoveTo(Transform.GetLocation())
```

<a id="sym-746347"></a>

## FSmartObjectCollectionEntry::GetDefinitionIndex

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 59 · function

```
uint32 FSmartObjectCollectionEntry::GetDefinitionIndex() const
```

AST · строки 59–62

```
61 Возвращает DefinitionIdx
```

<a id="sym-746348"></a>

## FSmartObjectCollectionEntry::GetTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 64 · function

```
const FGameplayTagContainer & FSmartObjectCollectionEntry::GetTags() const
```

Границы Ctags · строки 64–67

```
66 Возвращает Tags
```

<a id="sym-746349"></a>

## FSmartObjectCollectionEntry::SetDefinitionIndex

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 77 · function

```
void FSmartObjectCollectionEntry::SetDefinitionIndex(const uint32 InDefinitionIndex)
```

Выполняет присваивание DefinitionIdx из InDefinitionIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в DefinitionIdx значение InDefinitionIndex
```

<a id="sym-746350"></a>

## FSmartObjectContainer::FSmartObjectContainer

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 111 · prototype

```
UE_API FSmartObjectContainer::FSmartObjectContainer(UObject * InOwner=nullptr)
```

[Разбор связанной реализации](symbols-0746.md#sym-745656)

<a id="sym-746351"></a>

## FSmartObjectContainer::~FSmartObjectContainer

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 112 · prototype

```
UE_API FSmartObjectContainer::~FSmartObjectContainer()
```

[Разбор связанной реализации](symbols-0746.md#sym-745657)

<a id="sym-746352"></a>

## FSmartObjectContainer::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 114 · prototype

```
UE_API FSmartObjectContainer & FSmartObjectContainer::operator =(const FSmartObjectContainer & Other)
```

[Разбор связанной реализации](symbols-0746.md#sym-745658)

<a id="sym-746353"></a>

## FSmartObjectContainer::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 115 · prototype

```
UE_API FSmartObjectContainer & FSmartObjectContainer::operator =(FSmartObjectContainer && Other)
```

[Разбор связанной реализации](symbols-0746.md#sym-745659)

<a id="sym-746354"></a>

## FSmartObjectContainer::AddSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 123 · prototype

```
UE_API FSmartObjectCollectionEntry * FSmartObjectContainer::AddSmartObject(TNotNull<USmartObjectComponent * > SOComponent,bool & bOutAlreadyInCollection)
```

[Разбор связанной реализации](symbols-0746.md#sym-745665)

Комментарий исходника

```
Creates a new entry for a given component.
@param SOComponent SmartObject Component for which a new entry must be created
@param bOutAlreadyInCollection Output parameter to indicate if an existing entry was returned instead of a newly created one.
@return Pointer to the created or existing entry. A nullptr value indicates a registration error.
```

<a id="sym-746355"></a>

## FSmartObjectContainer::RemoveSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 125 · prototype

```
UE_API bool FSmartObjectContainer::RemoveSmartObject(TNotNull<USmartObjectComponent * > SOComponent)
```

[Разбор связанной реализации](symbols-0746.md#sym-745667)

<a id="sym-746356"></a>

## FSmartObjectContainer::UpdateSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 132 · prototype

```
UE_API bool FSmartObjectContainer::UpdateSmartObject(TNotNull<const USmartObjectComponent * > SOComponent)
```

[Разбор связанной реализации](symbols-0746.md#sym-745669)

Комментарий исходника

```
If SOComponent is already contained by this FSmartObjectContainer instance then data relating to it will get updated 
@return whether this container instance contains SOComponent
```

<a id="sym-746357"></a>

## FSmartObjectContainer::GetSmartObjectComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 135 · prototype

```
UE_API USmartObjectComponent * FSmartObjectContainer::GetSmartObjectComponent(const FSmartObjectHandle SmartObjectHandle) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745673)

<a id="sym-746358"></a>

## FSmartObjectContainer::GetDefinitionForEntry

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 137 · prototype

```
UE_API const USmartObjectDefinition * FSmartObjectContainer::GetDefinitionForEntry(const FSmartObjectCollectionEntry & Entry,TNotNull<UWorld * > World) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745674)

<a id="sym-746359"></a>

## FSmartObjectContainer::GetEntries

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 139 · function

```
TConstArrayView<FSmartObjectCollectionEntry> FSmartObjectContainer::GetEntries() const
```

AST · строки 139–142

```
141 Возвращает CollectionEntries
```

<a id="sym-746360"></a>

## FSmartObjectContainer::SetBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 144 · function

```
void FSmartObjectContainer::SetBounds(const FBox & InBounds)
```

Выполняет присваивание Bounds из InBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–147

```
146 Записывает в Bounds значение InBounds
```

<a id="sym-746361"></a>

## FSmartObjectContainer::GetBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 149 · function

```
const FBox & FSmartObjectContainer::GetBounds() const
```

Границы Ctags · строки 149–152

```
151 Возвращает Bounds
```

<a id="sym-746362"></a>

## FSmartObjectContainer::IsEmpty

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 154 · function

```
bool FSmartObjectContainer::IsEmpty() const
```

AST · строки 154–157

```
156 Возвращает CollectionEntries.Num() == 0
```

<a id="sym-746363"></a>

## FSmartObjectContainer::Append

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 159 · prototype

```
UE_API void FSmartObjectContainer::Append(const FSmartObjectContainer & Other)
```

[Разбор связанной реализации](symbols-0746.md#sym-745660)

<a id="sym-746364"></a>

## FSmartObjectContainer::Remove

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 160 · prototype

```
UE_API int32 FSmartObjectContainer::Remove(const FSmartObjectContainer & Other)
```

[Разбор связанной реализации](symbols-0746.md#sym-745661)

<a id="sym-746365"></a>

## FSmartObjectContainer::ValidateDefinitions

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 162 · prototype

```
UE_API void FSmartObjectContainer::ValidateDefinitions()
```

[Разбор связанной реализации](symbols-0746.md#sym-745675)

<a id="sym-746366"></a>

## FSmartObjectContainer::AddSmartObjectInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 172 · prototype

```
UE_API FSmartObjectCollectionEntry * FSmartObjectContainer::AddSmartObjectInternal(const FSmartObjectHandle Handle,TNotNull<USmartObjectComponent * > SOComponent)
```

[Разбор связанной реализации](symbols-0746.md#sym-745666)

Комментарий исходника

```
assumes SOComponent to not be part of the collection yet
```

<a id="sym-746367"></a>

## FSmartObjectContainer::GetFullName

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 195 · function

```
FString FSmartObjectContainer::GetFullName() const
```

AST · строки 195–198

```
197 Возвращает Owner ? Owner->GetFullName() : TEXT("None")
```

<a id="sym-746368"></a>

## FSmartObjectContainer::ConvertDeprecatedDefinitionsToReferences

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 200 · prototype

```
UE_API void FSmartObjectContainer::ConvertDeprecatedDefinitionsToReferences()
```

[Разбор связанной реализации](symbols-0746.md#sym-745670)

<a id="sym-746369"></a>

## FSmartObjectContainer::ConvertDeprecatedEntries

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 201 · prototype

```
UE_API void FSmartObjectContainer::ConvertDeprecatedEntries()
```

[Разбор связанной реализации](symbols-0746.md#sym-745672)

<a id="sym-746370"></a>

## ASmartObjectPersistentCollection::GetEntries

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 217 · function

```
const TArray<FSmartObjectCollectionEntry> & ASmartObjectPersistentCollection::GetEntries() const
```

Границы Ctags · строки 217–220

```
219 Возвращает SmartObjectContainer.CollectionEntries
```

<a id="sym-746371"></a>

## ASmartObjectPersistentCollection::SetBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 222 · function

```
void ASmartObjectPersistentCollection::SetBounds(const FBox & InBounds)
```

Выполняет присваивание SmartObjectContainer.Bounds из InBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–225

```
224 Записывает в SmartObjectContainer.Bounds значение InBounds
```

<a id="sym-746372"></a>

## ASmartObjectPersistentCollection::GetBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 227 · function

```
const FBox & ASmartObjectPersistentCollection::GetBounds() const
```

Границы Ctags · строки 227–230

```
229 Возвращает SmartObjectContainer.Bounds
```

<a id="sym-746373"></a>

## ASmartObjectPersistentCollection::GetSmartObjectContainer

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 232 · function

```
const FSmartObjectContainer & ASmartObjectPersistentCollection::GetSmartObjectContainer() const
```

Границы Ctags · строки 232–235

```
234 Возвращает SmartObjectContainer
```

<a id="sym-746374"></a>

## ASmartObjectPersistentCollection::GetMutableSmartObjectContainer

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 237 · function

```
FSmartObjectContainer & ASmartObjectPersistentCollection::GetMutableSmartObjectContainer()
```

Границы Ctags · строки 237–240

```
239 Возвращает SmartObjectContainer
```

<a id="sym-746375"></a>

## ASmartObjectPersistentCollection::IsEmpty

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 242 · function

```
bool ASmartObjectPersistentCollection::IsEmpty() const
```

Возвращает результат SmartObjectContainer.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает SmartObjectContainer.IsEmpty()
```

<a id="sym-746376"></a>

## ASmartObjectPersistentCollection::ResetCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 248 · prototype

```
UE_API void ASmartObjectPersistentCollection::ResetCollection(const int32 ExpectedNumElements=0)
```

[Разбор связанной реализации](symbols-0746.md#sym-745692)

<a id="sym-746377"></a>

## ASmartObjectPersistentCollection::ShouldDebugDraw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 249 · function

```
bool ASmartObjectPersistentCollection::ShouldDebugDraw() const
```

AST · строки 249–252

```
251 Возвращает bEnableDebugDrawing
```

<a id="sym-746378"></a>

## ASmartObjectPersistentCollection::ASmartObjectPersistentCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 258 · prototype

```
UE_API ASmartObjectPersistentCollection::ASmartObjectPersistentCollection(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0746.md#sym-745676)

<a id="sym-746379"></a>

## ASmartObjectPersistentCollection::PostLoad

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 260 · prototype

```
UE_API void ASmartObjectPersistentCollection::PostLoad()
```

[Разбор связанной реализации](symbols-0746.md#sym-745678)

<a id="sym-746380"></a>

## ASmartObjectPersistentCollection::PostActorCreated

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 261 · prototype

```
UE_API void ASmartObjectPersistentCollection::PostActorCreated()
```

[Разбор связанной реализации](symbols-0746.md#sym-745681)

<a id="sym-746381"></a>

## ASmartObjectPersistentCollection::Destroyed

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 262 · prototype

```
UE_API void ASmartObjectPersistentCollection::Destroyed()
```

[Разбор связанной реализации](symbols-0746.md#sym-745679)

<a id="sym-746382"></a>

## ASmartObjectPersistentCollection::EndPlay

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 263 · prototype

```
UE_API void ASmartObjectPersistentCollection::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0746.md#sym-745680)

<a id="sym-746383"></a>

## ASmartObjectPersistentCollection::PreRegisterAllComponents

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 264 · prototype

```
UE_API void ASmartObjectPersistentCollection::PreRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0746.md#sym-745682)

<a id="sym-746384"></a>

## ASmartObjectPersistentCollection::PostUnregisterAllComponents

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 265 · prototype

```
UE_API void ASmartObjectPersistentCollection::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-0746.md#sym-745683)

<a id="sym-746385"></a>

## ASmartObjectPersistentCollection::PostEditUndo

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 268 · prototype

```
UE_API void ASmartObjectPersistentCollection::PostEditUndo()
```

[Разбор связанной реализации](symbols-0746.md#sym-745688)

<a id="sym-746386"></a>

## ASmartObjectPersistentCollection::ClearCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 272 · prototype

```
UE_API void ASmartObjectPersistentCollection::ClearCollection()
```

[Разбор связанной реализации](symbols-0746.md#sym-745689)

Комментарий исходника

```
Removes all entries from the collection.
```

<a id="sym-746387"></a>

## ASmartObjectPersistentCollection::RebuildCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 276 · prototype

```
UE_API void ASmartObjectPersistentCollection::RebuildCollection()
```

[Разбор связанной реализации](symbols-0746.md#sym-745690)

Комментарий исходника

```
Rebuild entries in the collection using all the SmartObjectComponents currently loaded in the level.
```

<a id="sym-746388"></a>

## ASmartObjectPersistentCollection::AppendToCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 280 · prototype

```
UE_API void ASmartObjectPersistentCollection::AppendToCollection(const TConstArrayView<USmartObjectComponent * > InComponents)
```

[Разбор связанной реализации](symbols-0746.md#sym-745691)

Комментарий исходника

```
Adds contents of InComponents to the stored SmartObjectContainer. Note that function does not clear out 
the existing contents of SmartObjectContainer. Call ClearCollection or RebuildCollection if that is required.
```

<a id="sym-746389"></a>

## ASmartObjectPersistentCollection::OnSmartObjectComponentChanged

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 282 · prototype

```
UE_API void ASmartObjectPersistentCollection::OnSmartObjectComponentChanged(TNotNull<const USmartObjectComponent * > Instance)
```

[Разбор связанной реализации](symbols-0746.md#sym-745693)

<a id="sym-746390"></a>

## ASmartObjectPersistentCollection::RegisterWithSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 285 · prototype

```
UE_API bool ASmartObjectPersistentCollection::RegisterWithSubsystem(const FString & Context)
```

[Разбор связанной реализации](symbols-0746.md#sym-745684)

<a id="sym-746391"></a>

## ASmartObjectPersistentCollection::UnregisterWithSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 286 · prototype

```
UE_API bool ASmartObjectPersistentCollection::UnregisterWithSubsystem(const FString & Context)
```

[Разбор связанной реализации](symbols-0746.md#sym-745685)

<a id="sym-746392"></a>

## ASmartObjectPersistentCollection::OnRegistered

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 288 · prototype

```
UE_API void ASmartObjectPersistentCollection::OnRegistered()
```

[Разбор связанной реализации](symbols-0746.md#sym-745686)

<a id="sym-746393"></a>

## ASmartObjectPersistentCollection::IsRegistered

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 289 · function

```
bool ASmartObjectPersistentCollection::IsRegistered() const
```

AST · строки 289–292

```
291 Возвращает bRegistered
```

<a id="sym-746394"></a>

## ASmartObjectPersistentCollection::OnUnregistered

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectPersistentCollection.h, строка 294 · prototype

```
UE_API void ASmartObjectPersistentCollection::OnUnregistered()
```

[Разбор связанной реализации](symbols-0746.md#sym-745687)

<a id="sym-746395"></a>

## USmartObjectRenderingComponent::USmartObjectRenderingComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRenderingComponent.h, строка 18 · prototype

```
UE_API USmartObjectRenderingComponent::USmartObjectRenderingComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0746.md#sym-745705)

<a id="sym-746396"></a>

## USmartObjectRenderingComponent::CreateSceneProxy

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRenderingComponent.h, строка 21 · prototype

```
UE_API FPrimitiveSceneProxy * USmartObjectRenderingComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0746.md#sym-745706)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-746397"></a>

## USmartObjectRenderingComponent::ShouldRecreateProxyOnUpdateTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRenderingComponent.h, строка 22 · function

```
bool USmartObjectRenderingComponent::ShouldRecreateProxyOnUpdateTransform() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-746398"></a>

## USmartObjectRenderingComponent::CalcBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRenderingComponent.h, строка 26 · prototype

```
UE_API FBoxSphereBounds USmartObjectRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745707)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-746399"></a>

## USmartObjectRenderingComponent::PostEditChangeProperty

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRenderingComponent.h, строка 30 · prototype

```
UE_API void USmartObjectRenderingComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0746.md#sym-745708)

<a id="sym-746400"></a>

## FSmartObjectRequest::FSmartObjectRequest

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRequestTypes.h, строка 135 · prototype

```
FSmartObjectRequest::FSmartObjectRequest()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746401"></a>

## FSmartObjectRequest::FSmartObjectRequest

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRequestTypes.h, строка 136 · function

```
FSmartObjectRequest::FSmartObjectRequest(const FBox & InQueryBox,const FSmartObjectRequestFilter & InFilter)
```

AST · строки 136–139

```
137 Инициализирует — : QueryBox(InQueryBox) , Filter(InFilter)
139 Пустое тело функции.
```

<a id="sym-746402"></a>

## FSmartObjectRequestResult::FSmartObjectRequestResult

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRequestTypes.h, строка 158 · function

```
FSmartObjectRequestResult::FSmartObjectRequestResult(const FSmartObjectHandle InSmartObjectHandle,const FSmartObjectSlotHandle InSlotHandle={})
```

AST · строки 158–161

```
159 Инициализирует — : SmartObjectHandle(InSmartObjectHandle) , SlotHandle(InSlotHandle)
161 Пустое тело функции.
```

<a id="sym-746403"></a>

## FSmartObjectRequestResult::FSmartObjectRequestResult

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRequestTypes.h, строка 163 · prototype

```
FSmartObjectRequestResult::FSmartObjectRequestResult()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746404"></a>

## FSmartObjectRequestResult::IsValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRequestTypes.h, строка 165 · function

```
bool FSmartObjectRequestResult::IsValid() const
```

AST · строки 165–165

```
165 Возвращает SmartObjectHandle.IsValid() && SlotHandle.IsValid()
```

<a id="sym-746405"></a>

## FSmartObjectRequestResult::operator ==

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRequestTypes.h, строка 167 · function

```
bool FSmartObjectRequestResult::operator ==(const FSmartObjectRequestResult & Other) const
```

AST · строки 167–171

```
169 Возвращает SmartObjectHandle == Other.SmartObjectHandle && SlotHandle == Other.SlotHandle
```

<a id="sym-746406"></a>

## FSmartObjectRequestResult::operator !=

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRequestTypes.h, строка 173 · function

```
bool FSmartObjectRequestResult::operator !=(const FSmartObjectRequestResult & Other) const
```

AST · строки 173–176

```
175 Возвращает !(*this == Other)
```

<a id="sym-746407"></a>

## LexToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRequestTypes.h, строка 178 · function

```
FString LexToString(const FSmartObjectRequestResult & Result)
```

AST · строки 178–181

```
180 Возвращает FString::Printf(TEXT("Object:%s Slot:%s"), *LexToString(Result.SmartObjectHandle), *LexToString(Result.SlotHandle))
```

<a id="sym-746408"></a>

## UE::SmartObject::GetMaskForEnabledReasonTag

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 15 · prototype

```
uint16 UE::SmartObject::GetMaskForEnabledReasonTag(const FGameplayTag Tag)
```

[Разбор связанной реализации](symbols-0746.md#sym-745709)

<a id="sym-746409"></a>

## FSmartObjectClaimHandle::FSmartObjectClaimHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 53 · function

```
FSmartObjectClaimHandle::FSmartObjectClaimHandle(const FSmartObjectHandle InSmartObjectHandle,const FSmartObjectSlotHandle InSlotHandle,const FSmartObjectUserHandle & InUser)
```

AST · строки 53–55

```
54 Инициализирует — : SmartObjectHandle(InSmartObjectHandle), SlotHandle(InSlotHandle), UserHandle(InUser)
55 Пустое тело функции.
```

<a id="sym-746410"></a>

## FSmartObjectClaimHandle::FSmartObjectClaimHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 57 · function

```
FSmartObjectClaimHandle::FSmartObjectClaimHandle()
```

AST · строки 57–58

```
58 Пустое тело функции.
```

<a id="sym-746411"></a>

## FSmartObjectClaimHandle::operator ==

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 60 · function

```
bool FSmartObjectClaimHandle::operator ==(const FSmartObjectClaimHandle & Other) const
```

AST · строки 60–65

```
62 Возвращает SmartObjectHandle == Other.SmartObjectHandle && SlotHandle == Other.SlotHandle && UserHandle == Other.UserHandle
```

<a id="sym-746412"></a>

## FSmartObjectClaimHandle::operator !=

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 67 · function

```
bool FSmartObjectClaimHandle::operator !=(const FSmartObjectClaimHandle & Other) const
```

AST · строки 67–70

```
69 Возвращает !(*this == Other)
```

<a id="sym-746413"></a>

## LexToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 72 · function

```
FString LexToString(const FSmartObjectClaimHandle & Handle)
```

AST · строки 72–75

```
74 Возвращает FString::Printf(TEXT("Object:%s Slot:%s User:%s"), *LexToString(Handle.SmartObjectHandle), *LexToString(Handle.SlotHandle), *LexToString(Handle.UserHandle))
```

<a id="sym-746414"></a>

## FSmartObjectClaimHandle::Invalidate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 77 · function

```
void FSmartObjectClaimHandle::Invalidate()
```

AST · строки 77–77

```
77 Записывает в *this значение InvalidHandle
```

<a id="sym-746415"></a>

## FSmartObjectClaimHandle::IsValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 84 · function

```
bool FSmartObjectClaimHandle::IsValid() const
```

AST · строки 84–89

```
86 Возвращает SmartObjectHandle.IsValid() && SlotHandle.IsValid() && UserHandle.IsValid()
```

<a id="sym-746416"></a>

## FSmartObjectSlotTransform::GetTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 111 · function

```
const FTransform & FSmartObjectSlotTransform::GetTransform() const
```

Границы Ctags · строки 111–111

```
111 Возвращает Transform
```

<a id="sym-746417"></a>

## FSmartObjectSlotTransform::GetMutableTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 112 · function

```
FTransform & FSmartObjectSlotTransform::GetMutableTransform()
```

Границы Ctags · строки 112–112

```
112 Возвращает Transform
```

<a id="sym-746418"></a>

## FSmartObjectSlotTransform::SetTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 114 · function

```
void FSmartObjectSlotTransform::SetTransform(const FTransform & InTransform)
```

Выполняет присваивание Transform из InTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–114

```
114 Записывает в Transform значение InTransform
```

<a id="sym-746419"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 123 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSlotInvalidated,const FSmartObjectClaimHandle &,ESmartObjectSlotState)
```

Явное объявление · строки 123–123

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSlotInvalidated,const FSmartObjectClaimHandle &,ESmartObjectSlotState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-746420"></a>

## FSmartObjectRuntimeSlot::FSmartObjectRuntimeSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 137 · function

```
FSmartObjectRuntimeSlot::FSmartObjectRuntimeSlot()
```

AST · строки 137–137

```
137 Инициализирует — : bSlotEnabled(true), bObjectEnabled(true)
137 Пустое тело функции.
```

<a id="sym-746421"></a>

## FSmartObjectRuntimeSlot::GetSlotOffset

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 139 · function

```
FVector3f FSmartObjectRuntimeSlot::GetSlotOffset() const
```

AST · строки 139–139

```
139 Возвращает Offset
```

<a id="sym-746422"></a>

## FSmartObjectRuntimeSlot::GetSlotRotation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 141 · function

```
FRotator3f FSmartObjectRuntimeSlot::GetSlotRotation() const
```

AST · строки 141–141

```
141 Возвращает Rotation
```

<a id="sym-746423"></a>

## FSmartObjectRuntimeSlot::GetSlotLocalTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 143 · function

```
FTransform FSmartObjectRuntimeSlot::GetSlotLocalTransform() const
```

AST · строки 143–146

```
145 Возвращает FTransform(FRotator(Rotation), FVector(Offset))
```

<a id="sym-746424"></a>

## FSmartObjectRuntimeSlot::GetSlotWorldTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 148 · function

```
FTransform FSmartObjectRuntimeSlot::GetSlotWorldTransform(const FTransform & OwnerTransform) const
```

AST · строки 148–151

```
150 Возвращает FTransform(FRotator(Rotation), FVector(Offset)) * OwnerTransform
```

<a id="sym-746425"></a>

## FSmartObjectRuntimeSlot::GetState

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 154 · function

```
ESmartObjectSlotState FSmartObjectRuntimeSlot::GetState() const
```

AST · строки 154–154

```
154 Возвращает State
```

<a id="sym-746426"></a>

## FSmartObjectRuntimeSlot::CanBeClaimed

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 160 · function

```
bool FSmartObjectRuntimeSlot::CanBeClaimed(ESmartObjectClaimPriority ClaimPriority) const
```

AST · строки 160–166

```
162 Возвращает IsEnabled() && (State == ESmartObjectSlotState::Free || (State == ESmartObjectSlotState::Claimed && ClaimedPriority < ClaimPriority))
```

<a id="sym-746427"></a>

## FSmartObjectRuntimeSlot::GetTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 169 · function

```
const FGameplayTagContainer & FSmartObjectRuntimeSlot::GetTags() const
```

Границы Ctags · строки 169–169

```
169 Возвращает Tags
```

<a id="sym-746428"></a>

## FSmartObjectRuntimeSlot::IsEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 172 · function

```
bool FSmartObjectRuntimeSlot::IsEnabled() const
```

AST · строки 172–172

```
172 Возвращает bSlotEnabled && bObjectEnabled
```

<a id="sym-746429"></a>

## FSmartObjectRuntimeSlot::GetUserData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 175 · function

```
FConstStructView FSmartObjectRuntimeSlot::GetUserData() const
```

AST · строки 175–175

```
175 Возвращает UserData
```

<a id="sym-746430"></a>

## FSmartObjectRuntimeSlot::GetMutableStateData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 177 · function

```
FInstancedStructContainer & FSmartObjectRuntimeSlot::GetMutableStateData()
```

Границы Ctags · строки 177–177

```
177 Возвращает StateData
```

<a id="sym-746431"></a>

## FSmartObjectRuntimeSlot::GetStateData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 178 · function

```
const FInstancedStructContainer & FSmartObjectRuntimeSlot::GetStateData() const
```

Границы Ctags · строки 178–178

```
178 Возвращает StateData
```

<a id="sym-746432"></a>

## FSmartObjectRuntimeSlot::ArePreconditionsInitialized

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 181 · function

```
bool FSmartObjectRuntimeSlot::ArePreconditionsInitialized() const
```

Возвращает результат PreconditionState.IsInitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает PreconditionState.IsInitialized()
```

<a id="sym-746433"></a>

## FSmartObjectRuntimeSlot::Claim

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 191 · prototype

```
UE_API bool FSmartObjectRuntimeSlot::Claim(const FSmartObjectUserHandle & InUser,ESmartObjectClaimPriority ClaimPriority)
```

[Разбор связанной реализации](symbols-0746.md#sym-745718)

<a id="sym-746434"></a>

## FSmartObjectRuntimeSlot::Release

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 192 · prototype

```
UE_API bool FSmartObjectRuntimeSlot::Release(const FSmartObjectClaimHandle & ClaimHandle,const bool bAborted)
```

[Разбор связанной реализации](symbols-0746.md#sym-745719)

<a id="sym-746435"></a>

## LexToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 194 · function

```
FString LexToString(const FSmartObjectRuntimeSlot & Slot)
```

AST · строки 194–197

```
196 Возвращает FString::Printf(TEXT("User:%s State:%s"), *LexToString(Slot.User), *UEnum::GetValueAsString(Slot.State))
```

<a id="sym-746436"></a>

## FSmartObjectRuntime::FSmartObjectRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 255 · function

```
FSmartObjectRuntime::FSmartObjectRuntime()
```

AST · строки 255–257

```
256 Пустое тело функции.
```

<a id="sym-746437"></a>

## FSmartObjectRuntime::FSmartObjectRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 259 · prototype

```
FSmartObjectRuntime::FSmartObjectRuntime(const FSmartObjectRuntime & Other)
```

Явное объявление · строки 259–259

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746438"></a>

## FSmartObjectRuntime::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 260 · prototype

```
FSmartObjectRuntime & FSmartObjectRuntime::operator =(const FSmartObjectRuntime & Other)
```

Явное объявление · строки 260–260

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-746439"></a>

## FSmartObjectRuntime::FSmartObjectRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 262 · function

```
FSmartObjectRuntime::FSmartObjectRuntime(FSmartObjectRuntime && Other)
```

AST · строки 262–278

```
263 Инициализирует — : PreconditionState(MoveTemp(Other.PreconditionState)) , Slots(MoveTemp(Other.Slots)) , Definition(MoveTemp(Other.Definition)) , OwnerComponent(MoveTemp(Other.OwnerComponent)) , OwnerData(MoveTemp(Other.OwnerData)) , Transform(MoveTemp(Other.Transform)) , Tags(MoveTemp(Other.Tags)) , OnEvent(MoveTemp(Other.OnEvent)) , RegisteredHandle(MoveTemp(Other.RegisteredHandle)) , SpatialEntryData(MoveTemp(Other.SpatialEntryData)) #if UE_ENABLE_DEBUG_DRAWING , Bounds(MoveTemp(Other.Bounds)) #endif // UE_ENABLE_DEBUG_DRAWING , DisableFlags(Other.DisableFlags)
277 Пустое тело функции.
```

<a id="sym-746440"></a>

## FSmartObjectRuntime::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 280 · function

```
FSmartObjectRuntime & FSmartObjectRuntime::operator =(FSmartObjectRuntime && Other)
```

Границы Ctags · строки 280–301

```
282 Если (this == &Other)
284   Возвращает *this
286 Записывает в PreconditionState значение MoveTemp(Other.PreconditionState)
287 Записывает в Slots значение MoveTemp(Other.Slots)
288 Записывает в Definition значение MoveTemp(Other.Definition)
289 Записывает в OwnerComponent значение MoveTemp(Other.OwnerComponent)
290 Записывает в OwnerData значение MoveTemp(Other.OwnerData)
291 Записывает в Transform значение MoveTemp(Other.Transform)
292 Записывает в Tags значение MoveTemp(Other.Tags)
293 Записывает в OnEvent значение MoveTemp(Other.OnEvent)
294 Записывает в RegisteredHandle значение MoveTemp(Other.RegisteredHandle)
295 Записывает в SpatialEntryData значение MoveTemp(Other.SpatialEntryData)
296 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
297   Записывает в Bounds значение MoveTemp(Other.Bounds)
299 Записывает в DisableFlags значение Other.DisableFlags
300 Возвращает *this
```

<a id="sym-746441"></a>

## FSmartObjectRuntime::GetRegisteredHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 303 · function

```
FSmartObjectHandle FSmartObjectRuntime::GetRegisteredHandle() const
```

AST · строки 303–306

```
305 Возвращает RegisteredHandle
```

<a id="sym-746442"></a>

## FSmartObjectRuntime::GetTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 308 · function

```
const FTransform & FSmartObjectRuntime::GetTransform() const
```

Границы Ctags · строки 308–311

```
310 Возвращает Transform
```

<a id="sym-746443"></a>

## FSmartObjectRuntime::GetDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 313 · function

```
const USmartObjectDefinition & FSmartObjectRuntime::GetDefinition() const
```

Границы Ctags · строки 313–317

```
315 Вызывает checkf(Definition != nullptr, TEXT("Initialized from a valid reference from the constructor"))
316 Возвращает *Definition
```

<a id="sym-746444"></a>

## FSmartObjectRuntime::GetTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 320 · function

```
const FGameplayTagContainer & FSmartObjectRuntime::GetTags() const
```

Границы Ctags · строки 320–323

```
322 Возвращает Tags
```

<a id="sym-746445"></a>

## FSmartObjectRuntime::GetEventDelegate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 326 · function

```
const FOnSmartObjectEvent & FSmartObjectRuntime::GetEventDelegate() const
```

Границы Ctags · строки 326–329

```
328 Возвращает OnEvent
```

<a id="sym-746446"></a>

## FSmartObjectRuntime::GetMutableEventDelegate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 332 · function

```
FOnSmartObjectEvent & FSmartObjectRuntime::GetMutableEventDelegate()
```

Границы Ctags · строки 332–335

```
334 Возвращает OnEvent
```

<a id="sym-746447"></a>

## FSmartObjectRuntime::IsEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 341 · function

```
bool FSmartObjectRuntime::IsEnabled() const
```

Результат определяет оператор == для левого операнда DisableFlags и правого операнда 0.

AST · строки 341–344

```
343 Возвращает DisableFlags == 0
```

<a id="sym-746448"></a>

## FSmartObjectRuntime::IsEnabledForReason

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 351 · prototype

```
UE_API bool FSmartObjectRuntime::IsEnabledForReason(FGameplayTag ReasonTag) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745711)

Комментарий исходника

```
Indicates if the Smart Object is enabled based on a specific reason.
@param ReasonTag Valid Tag to specify the reason for changing the enabled state of the object. Method will ensure if not valid (i.e. None).
@return True of the Smart Object is enabled.
```

<a id="sym-746449"></a>

## FSmartObjectRuntime::SetEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 358 · prototype

```
UE_API void FSmartObjectRuntime::SetEnabled(FGameplayTag ReasonTag,bool bEnabled)
```

[Разбор связанной реализации](symbols-0746.md#sym-745713)

Комментарий исходника

```
Enables or disables the entire smart object.
@param ReasonTag Valid Tag to specify the reason for changing the enabled state of the object. Method will ensure if not valid (i.e. None).
@param bEnabled Flag indicating if the object should be enabled or not.
```

<a id="sym-746450"></a>

## FSmartObjectRuntime::GetOwnerActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 366 · prototype

```
UE_API AActor * FSmartObjectRuntime::GetOwnerActor(ETrySpawnActorIfDehydrated TrySpawnActorIfDehydrated=ETrySpawnActorIfDehydrated::No) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745715)

Комментарий исходника

```
Returns the actor associated to the smart object instance.
@param TrySpawnActorIfDehydrated Indicates if the instance should try to spawn the actor/component
       associated to the smartobject if it is currently owned by an instanced actor.
@return Pointer to owner actor if present.
```

<a id="sym-746451"></a>

## FSmartObjectRuntime::GetOwnerComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 374 · prototype

```
UE_API USmartObjectComponent * FSmartObjectRuntime::GetOwnerComponent(ETrySpawnActorIfDehydrated TrySpawnActorIfDehydrated=ETrySpawnActorIfDehydrated::No) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745716)

Комментарий исходника

```
Returns the actor associated to the smart object instance.
@param TrySpawnActorIfDehydrated Indicates if the instance should try to spawn the actor/component
       associated to the smartobject if it is currently owned by an instanced actor.
@return Pointer to owning component if present.
```

<a id="sym-746452"></a>

## FSmartObjectRuntime::GetSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 377 · function

```
const FSmartObjectRuntimeSlot & FSmartObjectRuntime::GetSlot(const int32 Index) const
```

Возвращает результат индексирования Slots значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Slots.

Границы Ctags · строки 377–380

```
379 Возвращает Slots[Index]
```

<a id="sym-746453"></a>

## FSmartObjectRuntime::GetMutableSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 382 · function

```
FSmartObjectRuntimeSlot & FSmartObjectRuntime::GetMutableSlot(const int32 Index)
```

Возвращает результат индексирования Slots значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Slots.

Границы Ctags · строки 382–385

```
384 Возвращает Slots[Index]
```

<a id="sym-746454"></a>

## FSmartObjectRuntime::GetSlots

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 387 · function

```
TConstArrayView<FSmartObjectRuntimeSlot> FSmartObjectRuntime::GetSlots() const
```

AST · строки 387–390

```
389 Возвращает Slots
```

<a id="sym-746455"></a>

## FSmartObjectRuntime::ArePreconditionsInitialized

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 393 · function

```
bool FSmartObjectRuntime::ArePreconditionsInitialized() const
```

Возвращает результат PreconditionState.IsInitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает PreconditionState.IsInitialized()
```

<a id="sym-746456"></a>

## FSmartObjectRuntime::DebugGetDisableFlagsString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 399 · prototype

```
UE_API FString FSmartObjectRuntime::DebugGetDisableFlagsString() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745717)

<a id="sym-746457"></a>

## FSmartObjectRuntime::FSmartObjectRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 406 · prototype

```
UE_API FSmartObjectRuntime::FSmartObjectRuntime(const USmartObjectDefinition & Definition)
```

[Разбор связанной реализации](symbols-0746.md#sym-745710)

<a id="sym-746458"></a>

## FSmartObjectRuntime::SetTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 408 · function

```
void FSmartObjectRuntime::SetTransform(const FTransform & Value)
```

Выполняет присваивание Transform из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 408–411

```
410 Записывает в Transform значение Value
```

<a id="sym-746459"></a>

## FSmartObjectRuntime::SetRegisteredHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 413 · function

```
void FSmartObjectRuntime::SetRegisteredHandle(const FSmartObjectHandle Value)
```

Выполняет присваивание RegisteredHandle из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 413–416

```
415 Записывает в RegisteredHandle значение Value
```

<a id="sym-746460"></a>

## FSmartObjectRuntime::SetEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 423 · prototype

```
UE_API void FSmartObjectRuntime::SetEnabled(bool bEnabled,uint16 ReasonMask)
```

[Разбор связанной реализации](symbols-0746.md#sym-745712)

Комментарий исходника

```
Enables or disables the entire smart object using the bit mask from a reason tag.
@param bEnabled Flag indicating if the object should be enabled or not.
@param ReasonMask Bit mask associated to the reason for disabling the object.
```

<a id="sym-746461"></a>

## FSmartObjectRuntime::ResolveOwnerActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 429 · prototype

```
UE_API bool FSmartObjectRuntime::ResolveOwnerActor() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745714)

Комментарий исходника

```
Creates full actor from instanced actor owner, if any.
That actor will register its SmartObjectComponents that will then update OwnerComponent.
```

<a id="sym-746462"></a>

## FConstSmartObjectView::FConstSmartObjectView

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 490 · prototype

```
FConstSmartObjectView::FConstSmartObjectView()
```

Явное объявление · строки 490–490

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746463"></a>

## FConstSmartObjectView::IsValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 492 · function

```
bool FConstSmartObjectView::IsValid() const
```

AST · строки 492–495

```
494 Возвращает Handle.IsValid() && Runtime
```

<a id="sym-746464"></a>

## FConstSmartObjectView::GetSmartObjectDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 503 · function

```
const USmartObjectDefinition & FConstSmartObjectView::GetSmartObjectDefinition() const
```

Границы Ctags · строки 503–507

```
505 Вызывает checkf(IsValid(), TEXT("Definition can only be accessed through a valid SmartObjectView"))
506 Возвращает Runtime->GetDefinition()
```

<a id="sym-746465"></a>

## FConstSmartObjectView::IsEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 513 · function

```
bool FConstSmartObjectView::IsEnabled() const
```

AST · строки 513–517

```
515 Вызывает checkf(IsValid(), TEXT("Enabled can only be accessed through a valid SmartObjectView"))
516 Возвращает Runtime->IsEnabled()
```

<a id="sym-746466"></a>

## FConstSmartObjectView::GetTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 523 · function

```
const FGameplayTagContainer & FConstSmartObjectView::GetTags() const
```

Границы Ctags · строки 523–527

```
525 Вызывает checkf(IsValid(), TEXT("Tags can only be accessed through a valid SmartObjectView"))
526 Возвращает Runtime->GetTags()
```

<a id="sym-746467"></a>

## FConstSmartObjectView::GetWorldTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 533 · function

```
FTransform FConstSmartObjectView::GetWorldTransform() const
```

AST · строки 533–537

```
535 Вызывает checkf(IsValid(), TEXT("WorldTransform can only be accessed through a valid SmartObjectView"))
536 Возвращает Runtime->GetTransform()
```

<a id="sym-746468"></a>

## FConstSmartObjectView::FConstSmartObjectView

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 542 · function

```
FConstSmartObjectView::FConstSmartObjectView(const FSmartObjectHandle & InHandle,const FSmartObjectRuntime & InRuntime)
```

AST · строки 542–545

```
543 Инициализирует — : Handle(InHandle) , Runtime(&InRuntime)
545 Пустое тело функции.
```

<a id="sym-746469"></a>

## FConstSmartObjectSlotView::FConstSmartObjectSlotView

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 557 · prototype

```
FConstSmartObjectSlotView::FConstSmartObjectSlotView()
```

Явное объявление · строки 557–557

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746470"></a>

## FConstSmartObjectSlotView::IsValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 559 · function

```
bool FConstSmartObjectSlotView::IsValid() const
```

AST · строки 559–562

```
561 Возвращает SlotHandle.IsValid() && Runtime && Slot
```

<a id="sym-746471"></a>

## FConstSmartObjectSlotView::GetSlotHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 564 · function

```
FSmartObjectSlotHandle FConstSmartObjectSlotView::GetSlotHandle() const
```

AST · строки 564–567

```
566 Возвращает SlotHandle
```

<a id="sym-746472"></a>

## FConstSmartObjectSlotView::GetStateData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 574 · function

```
const T & FConstSmartObjectSlotView::GetStateData() const
```

Границы Ctags · строки 574–592

```
576 Операция — static_assert(TIsDerivedFrom<T, FSmartObjectSlotStateData>::IsDerived, "Given struct doesn't represent a valid runtime data type. Make sure to inherit from FSmartObjectSlotStateData or one of its child-types.");
579 Вызывает checkf(IsValid(), TEXT("StateData can only be accessed through a valid SlotView"))
581 Объявляет — const T* Item = nullptr;
582 Перебор — for (FConstStructView Data : Slot->GetStateData())
584   Записывает в Item значение Data.GetPtr<const T>()
585   Если (Item != nullptr)
587     Выходит из ближайшего цикла или switch — break;
590 Вызывает check(Item)
591 Возвращает *Item
```

<a id="sym-746473"></a>

## FConstSmartObjectSlotView::GetStateDataPtr

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 599 · function

```
const T * FConstSmartObjectSlotView::GetStateDataPtr() const
```

AST · строки 599–615

```
601 Операция — static_assert(TIsDerivedFrom<T, FSmartObjectSlotStateData>::IsDerived, "Given struct doesn't represent a valid runtime data type. Make sure to inherit from FSmartObjectSlotStateData or one of its child-types.");
604 Вызывает checkf(IsValid(), TEXT("StateData can only be accessed through a valid SlotView"))
606 Перебор — for (FConstStructView Data : Slot->GetStateData())
608   Если (const T* Item = Data.GetPtr<const T>())
610     Возвращает Item
614 Возвращает nullptr
```

<a id="sym-746474"></a>

## FConstSmartObjectSlotView::GetSmartObjectDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 623 · function

```
const USmartObjectDefinition & FConstSmartObjectSlotView::GetSmartObjectDefinition() const
```

Границы Ctags · строки 623–627

```
625 Вызывает checkf(IsValid(), TEXT("Definition can only be accessed through a valid SlotView"))
626 Возвращает Runtime->GetDefinition()
```

<a id="sym-746475"></a>

## FConstSmartObjectSlotView::GetDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 633 · function

```
const FSmartObjectSlotDefinition & FConstSmartObjectSlotView::GetDefinition() const
```

Границы Ctags · строки 633–637

```
635 Вызывает checkf(IsValid(), TEXT("Definition can only be accessed through a valid SlotView"))
636 Возвращает Runtime->GetDefinition().GetSlot(SlotHandle.GetSlotIndex())
```

<a id="sym-746476"></a>

## FConstSmartObjectSlotView::GetActivityTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 643 · function

```
void FConstSmartObjectSlotView::GetActivityTags(FGameplayTagContainer & OutActivityTags) const
```

AST · строки 643–646

```
645 Вызывает GetSmartObjectDefinition().GetSlotActivityTags(GetDefinition(), OutActivityTags)
```

<a id="sym-746477"></a>

## FConstSmartObjectSlotView::GetDefinitionData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 653 · function

```
const T & FConstSmartObjectSlotView::GetDefinitionData() const
```

Границы Ctags · строки 653–657

```
655 Объявляет — const FSmartObjectSlotDefinition& SlotDefinition = GetDefinition();
656 Возвращает SlotDefinition.GetDefinitionData<T>()
```

<a id="sym-746478"></a>

## FConstSmartObjectSlotView::GetDefinitionDataPtr

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 664 · function

```
const T * FConstSmartObjectSlotView::GetDefinitionDataPtr() const
```

AST · строки 664–668

```
666 Объявляет — const FSmartObjectSlotDefinition& SlotDefinition = GetDefinition();
667 Возвращает SlotDefinition.GetDefinitionDataPtr<T>()
```

<a id="sym-746479"></a>

## FConstSmartObjectSlotView::GetState

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 671 · function

```
ESmartObjectSlotState FConstSmartObjectSlotView::GetState() const
```

AST · строки 671–675

```
673 Вызывает checkf(IsValid(), TEXT("State can only be accessed through a valid SlotView"))
674 Возвращает Slot->GetState()
```

<a id="sym-746480"></a>

## FConstSmartObjectSlotView::CanBeClaimed

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 678 · function

```
bool FConstSmartObjectSlotView::CanBeClaimed(ESmartObjectClaimPriority ClaimPriority) const
```

AST · строки 678–682

```
680 Вызывает checkf(IsValid(), TEXT("Claim can only be accessed through a valid SlotView"))
681 Возвращает Slot->CanBeClaimed(ClaimPriority)
```

<a id="sym-746481"></a>

## FConstSmartObjectSlotView::IsEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 685 · function

```
bool FConstSmartObjectSlotView::IsEnabled() const
```

AST · строки 685–689

```
687 Вызывает checkf(IsValid(), TEXT("Enabled can only be accessed through a valid SlotView"))
688 Возвращает Slot->IsEnabled()
```

<a id="sym-746482"></a>

## FConstSmartObjectSlotView::GetTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 692 · function

```
const FGameplayTagContainer & FConstSmartObjectSlotView::GetTags() const
```

Границы Ctags · строки 692–696

```
694 Вызывает checkf(IsValid(), TEXT("Tags can only be accessed through a valid SlotView"))
695 Возвращает Slot->GetTags()
```

<a id="sym-746483"></a>

## FConstSmartObjectSlotView::GetOwnerRuntimeObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 699 · function

```
FSmartObjectHandle FConstSmartObjectSlotView::GetOwnerRuntimeObject() const
```

Возвращает результат SlotHandle.GetSmartObjectHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 699–702

```
701 Возвращает SlotHandle.GetSmartObjectHandle()
```

<a id="sym-746484"></a>

## FConstSmartObjectSlotView::GetUserData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 708 · function

```
FConstStructView FConstSmartObjectSlotView::GetUserData() const
```

AST · строки 708–712

```
710 Вызывает checkf(IsValid(), TEXT("UserData can only be accessed through a valid SlotView"))
711 Возвращает Slot->GetUserData()
```

<a id="sym-746485"></a>

## FConstSmartObjectSlotView::GetWorldTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 718 · function

```
FTransform FConstSmartObjectSlotView::GetWorldTransform() const
```

AST · строки 718–722

```
720 Вызывает checkf(IsValid(), TEXT("WorldTransform can only be accessed through a valid SlotView"))
721 Возвращает Slot->GetSlotWorldTransform(Runtime->GetTransform())
```

<a id="sym-746486"></a>

## FConstSmartObjectSlotView::FConstSmartObjectSlotView

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 727 · function

```
FConstSmartObjectSlotView::FConstSmartObjectSlotView(const FSmartObjectSlotHandle & InSlotHandle,const FSmartObjectRuntime & InRuntime,const FSmartObjectRuntimeSlot & InSlot)
```

AST · строки 727–731

```
728 Инициализирует — : SlotHandle(InSlotHandle) , Runtime(&InRuntime) , Slot(&InSlot)
731 Пустое тело функции.
```

<a id="sym-746487"></a>

## FSmartObjectSlotView::GetMutableStateData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 750 · function

```
T & FSmartObjectSlotView::GetMutableStateData() const
```

Границы Ctags · строки 750–768

```
752 Операция — static_assert(TIsDerivedFrom<T, FSmartObjectSlotStateData>::IsDerived, "Given struct doesn't represent a valid runtime data type. Make sure to inherit from FSmartObjectSlotStateData or one of its child-types.");
755 Вызывает checkf(Slot, TEXT("StateData can only be accessed through a valid SlotView"))
757 Объявляет — T* Item = nullptr;
758 Перебор — for (FStructView Data : const_cast<FSmartObjectRuntimeSlot*>(Slot)->GetMutableStateData())
760   Записывает в Item значение Data.GetPtr<T>()
761   Если (Item != nullptr)
763     Выходит из ближайшего цикла или switch — break;
766 Вызывает check(Item)
767 Возвращает *Item
```

<a id="sym-746488"></a>

## FSmartObjectSlotView::GetMutableStateDataPtr

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectRuntime.h, строка 775 · function

```
T * FSmartObjectSlotView::GetMutableStateDataPtr() const
```

AST · строки 775–790

```
777 Операция — static_assert(TIsDerivedFrom<T, FSmartObjectSlotStateData>::IsDerived, "Given struct doesn't represent a valid runtime data type. Make sure to inherit from FSmartObjectSlotStateData or one of its child-types.");
780 Вызывает checkf(Slot, TEXT("StateData can only be accessed through a valid SlotView"))
782 Перебор — for (FStructView Data : const_cast<FSmartObjectRuntimeSlot*>(Slot)->GetMutableStateData())
784   Если (T* Item = Data.GetPtr<T>())
786     Возвращает Item
789 Возвращает nullptr
```

<a id="sym-746489"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 51 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnMainCollectionEvent)
```

Явное объявление · строки 51–51

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMainCollectionEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-746490"></a>

## FSmartObjectSlotEntranceHandle::FSmartObjectSlotEntranceHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 75 · prototype

```
FSmartObjectSlotEntranceHandle::FSmartObjectSlotEntranceHandle()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746491"></a>

## FSmartObjectSlotEntranceHandle::GetSlotHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 77 · function

```
FSmartObjectSlotHandle FSmartObjectSlotEntranceHandle::GetSlotHandle() const
```

AST · строки 77–80

```
79 Возвращает SlotHandle
```

<a id="sym-746492"></a>

## FSmartObjectSlotEntranceHandle::IsValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 82 · function

```
bool FSmartObjectSlotEntranceHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Type и правого операнда EType::Invalid.

AST · строки 82–85

```
84 Возвращает Type != EType::Invalid
```

<a id="sym-746493"></a>

## FSmartObjectSlotEntranceHandle::operator ==

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 87 · function

```
bool FSmartObjectSlotEntranceHandle::operator ==(const FSmartObjectSlotEntranceHandle & Other) const
```

AST · строки 87–90

```
89 Возвращает SlotHandle == Other.SlotHandle && Type == Other.Type && Index == Other.Index
```

<a id="sym-746494"></a>

## FSmartObjectSlotEntranceHandle::operator !=

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 92 · function

```
bool FSmartObjectSlotEntranceHandle::operator !=(const FSmartObjectSlotEntranceHandle & Other) const
```

AST · строки 92–95

```
94 Возвращает !(*this == Other)
```

<a id="sym-746495"></a>

## FSmartObjectSlotEntranceHandle::FSmartObjectSlotEntranceHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 106 · function

```
FSmartObjectSlotEntranceHandle::FSmartObjectSlotEntranceHandle(const FSmartObjectSlotHandle InSlotHandle,const EType InType,const int32 InIndex=0)
```

AST · строки 106–113

```
107 Инициализирует — : SlotHandle(InSlotHandle) , Type(InType)
110 Операция — using IndexType = decltype(Index);
111 Вызывает check(InIndex >= std::numeric_limits<IndexType>::min() && InIndex <= std::numeric_limits<IndexType>::max())
112 Записывает в Index значение static_cast<IndexType>(InIndex)
```

<a id="sym-746496"></a>

## FSmartObjectSlotEntranceLocationResult::FSmartObjectSlotEntranceLocationResult

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 209 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSmartObjectSlotEntranceLocationResult::FSmartObjectSlotEntranceLocationResult()
```

Явное объявление · строки 209–209

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746497"></a>

## FSmartObjectSlotEntranceLocationResult::FSmartObjectSlotEntranceLocationResult

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 210 · prototype

```
FSmartObjectSlotEntranceLocationResult::FSmartObjectSlotEntranceLocationResult(const FSmartObjectSlotEntranceLocationResult &)
```

Явное объявление · строки 210–210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746498"></a>

## FSmartObjectSlotEntranceLocationResult::FSmartObjectSlotEntranceLocationResult

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 211 · prototype

```
FSmartObjectSlotEntranceLocationResult::FSmartObjectSlotEntranceLocationResult(FSmartObjectSlotEntranceLocationResult &&)
```

Явное объявление · строки 211–211

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746499"></a>

## FSmartObjectSlotEntranceLocationResult::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 212 · prototype

```
FSmartObjectSlotEntranceLocationResult & FSmartObjectSlotEntranceLocationResult::operator =(const FSmartObjectSlotEntranceLocationResult &)
```

Явное объявление · строки 212–212

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-746500"></a>

## FSmartObjectSlotEntranceLocationResult::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 213 · prototype

```
FSmartObjectSlotEntranceLocationResult & FSmartObjectSlotEntranceLocationResult::operator =(FSmartObjectSlotEntranceLocationResult &&)
```

Явное объявление · строки 213–213

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-746501"></a>

## FSmartObjectSlotEntranceLocationResult::GetNavLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 217 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FNavLocation FSmartObjectSlotEntranceLocationResult::GetNavLocation() const
```

Возвращает результат FNavLocation с аргументами Location, NodeRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает FNavLocation(Location, NodeRef)
```

<a id="sym-746502"></a>

## FSmartObjectSlotEntranceLocationResult::HasNodeRef

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 223 · function

```
bool FSmartObjectSlotEntranceLocationResult::HasNodeRef() const
```

Результат определяет оператор != для левого операнда NodeRef и правого операнда INVALID_NAVNODEREF.

AST · строки 223–226

```
225 Возвращает NodeRef != INVALID_NAVNODEREF
```

<a id="sym-746503"></a>

## USmartObjectSubsystem::USmartObjectSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 299 · prototype

```
USmartObjectSubsystem::USmartObjectSubsystem()
```

[Разбор связанной реализации](symbols-0746.md#sym-745725)

<a id="sym-746504"></a>

## USmartObjectSubsystem::GetCurrent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 301 · prototype

```
USmartObjectSubsystem * USmartObjectSubsystem::GetCurrent(const UWorld * World)
```

[Разбор связанной реализации](symbols-0746.md#sym-745728)

<a id="sym-746505"></a>

## USmartObjectSubsystem::RegisterCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 303 · prototype

```
ESmartObjectCollectionRegistrationResult USmartObjectSubsystem::RegisterCollection(ASmartObjectPersistentCollection & InCollection)
```

[Разбор связанной реализации](symbols-0746.md#sym-745881)

<a id="sym-746506"></a>

## USmartObjectSubsystem::UnregisterCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 304 · prototype

```
void USmartObjectSubsystem::UnregisterCollection(ASmartObjectPersistentCollection & InCollection)
```

[Разбор связанной реализации](symbols-0746.md#sym-745882)

<a id="sym-746507"></a>

## USmartObjectSubsystem::GetSmartObjectContainer

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 306 · function

```
const FSmartObjectContainer & USmartObjectSubsystem::GetSmartObjectContainer() const
```

Границы Ctags · строки 306–309

```
308 Возвращает SmartObjectContainer
```

<a id="sym-746508"></a>

## USmartObjectSubsystem::GetMutableSmartObjectContainer

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 311 · function

```
FSmartObjectContainer & USmartObjectSubsystem::GetMutableSmartObjectContainer()
```

Границы Ctags · строки 311–314

```
313 Возвращает SmartObjectContainer
```

<a id="sym-746509"></a>

## USmartObjectSubsystem::SetEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 324 · prototype

```
bool USmartObjectSubsystem::SetEnabled(const FSmartObjectHandle Handle,const bool bEnabled)
```

[Разбор связанной реализации](symbols-0746.md#sym-745753)

Комментарий исходника

```
Enables or disables the entire smart object represented by the provided handle using the default reason (i.e. Gameplay)..
Delegate 'OnEvent' is broadcasted with ESmartObjectChangeReason::OnEnabled/ESmartObjectChangeReason::OnDisabled if state changed.
@param Handle Handle to the smart object.
@param bEnabled If true enables the smart object, disables otherwise.
@return True when associated smart object is found and set (or already set) to desired state; false otherwise.
```

<a id="sym-746510"></a>

## USmartObjectSubsystem::SetEnabledForReason

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 335 · prototype

```
bool USmartObjectSubsystem::SetEnabledForReason(const FSmartObjectHandle Handle,FGameplayTag ReasonTag,const bool bEnabled)
```

[Разбор связанной реализации](symbols-0746.md#sym-745754)

Комментарий исходника

```
Enables or disables the entire smart object represented by the provided handle using the specified reason.
Delegate 'OnEvent' is broadcasted with ESmartObjectChangeReason::OnEnabled/ESmartObjectChangeReason::OnDisabled if state changed.
@param Handle Handle to the smart object.
@param ReasonTag Valid Tag to specify the reason for changing the enabled state of the object. Method will ensure if not valid (i.e. None).
@param bEnabled If true enables the smart object, disables otherwise.
@return True when associated smart object is found and set (or already set) to desired state; false otherwise.
```

<a id="sym-746511"></a>

## USmartObjectSubsystem::IsEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 343 · prototype

```
bool USmartObjectSubsystem::IsEnabled(const FSmartObjectHandle Handle) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745756)

Комментарий исходника

```
Returns the enabled state of the smart object represented by the provided handle regardless of the disabled reason.
@param Handle Handle to the smart object.
@return True when associated smart object is found and set to be enabled. False otherwise.
```

<a id="sym-746512"></a>

## USmartObjectSubsystem::IsEnabledForReason

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 352 · prototype

```
bool USmartObjectSubsystem::IsEnabledForReason(const FSmartObjectHandle Handle,FGameplayTag ReasonTag) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745758)

Комментарий исходника

```
Returns the enabled state of the smart object represented by the provided handle based on a specific reason.
@param Handle Handle to the smart object.
@param ReasonTag Valid Tag to test if enabled for a specific reason. Method will ensure if not valid (i.e. None).
@return True when associated smart object is found and set to be enabled. False otherwise.
```

<a id="sym-746513"></a>

## USmartObjectSubsystem::SetSmartObjectActorEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 361 · prototype

```
bool USmartObjectSubsystem::SetSmartObjectActorEnabled(const AActor & SmartObjectActor,bool bEnabled)
```

[Разбор связанной реализации](symbols-0746.md#sym-745752)

Комментарий исходника

```
Enables or disables all smart objects associated to the provided actor (multiple components).
@param SmartObjectActor Smart object(s) parent actor.
@param bEnabled If true enables, disables otherwise.
@return True if all (at least one) smart object components are found with their associated
runtime and values set (or already set) to desired state; false otherwise.
```

<a id="sym-746514"></a>

## USmartObjectSubsystem::RegisterSmartObjectActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 368 · prototype

```
bool USmartObjectSubsystem::RegisterSmartObjectActor(const AActor & SmartObjectActor)
```

[Разбор связанной реализации](symbols-0746.md#sym-745749)

Комментарий исходника

```
Registers to the runtime simulation all smart object components for a given actor.
@param SmartObjectActor Actor owning the components to register
@return true when components are found and all successfully registered, false otherwise
```

<a id="sym-746515"></a>

## USmartObjectSubsystem::UnregisterSmartObjectActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 375 · prototype

```
bool USmartObjectSubsystem::UnregisterSmartObjectActor(const AActor & SmartObjectActor)
```

[Разбор связанной реализации](symbols-0746.md#sym-745750)

Комментарий исходника

```
Unregisters from the simulation all smart object components for a given actor.
@param SmartObjectActor Actor owning the components to unregister
@return true when components are found and all successfully unregistered, false otherwise
```

<a id="sym-746516"></a>

## USmartObjectSubsystem::RemoveSmartObjectActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 382 · prototype

```
bool USmartObjectSubsystem::RemoveSmartObjectActor(const AActor & SmartObjectActor)
```

[Разбор связанной реализации](symbols-0746.md#sym-745751)

Комментарий исходника

```
Removes all data associated to smart object components of a given actor from the simulation.
@param SmartObjectActor Actor owning the components to delete
@return whether components are found and all successfully deleted
```

<a id="sym-746517"></a>

## USmartObjectSubsystem::RegisterSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 389 · prototype

```
bool USmartObjectSubsystem::RegisterSmartObject(TNotNull<USmartObjectComponent * > SmartObjectComponent)
```

Комментарий исходника

```
Registers a smart object components to the runtime simulation.
@param SmartObjectComponent Smart object component to register
@return true when component is successfully registered, false otherwise
```

<a id="sym-746518"></a>

## USmartObjectSubsystem::CreateSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 398 · prototype

```
FSmartObjectHandle USmartObjectSubsystem::CreateSmartObject(const USmartObjectDefinition & Definition,const FTransform & Transform,const FConstStructView OwnerData)
```

[Разбор связанной реализации](symbols-0746.md#sym-745744)

Комментарий исходника

```
Creates a new smart object runtime instance from an external system.
@param Definition Smart object definition that the entry will use
@param Transform World position where the entry will be initially located
@param OwnerData Payload stored in the created runtime instance to identify the owner of the smart object
@return Handle to the newly created smart object if the operation was successful.
```

<a id="sym-746519"></a>

## USmartObjectSubsystem::UnregisterSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 407 · prototype

```
bool USmartObjectSubsystem::UnregisterSmartObject(TNotNull<USmartObjectComponent * > SmartObjectComponent)
```

Комментарий исходника

```
Unregisters the component from the subsystem, unbinds it from the runtime simulation and handles the associated runtime data
according to the component registration type (i.e. runtime data associated to components from persistent collections
will remain in the simulation).
@param SmartObjectComponent Smart object component to unregister
@return true when component is successfully unregistered, false otherwise
```

<a id="sym-746520"></a>

## USmartObjectSubsystem::RemoveSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 414 · prototype

```
bool USmartObjectSubsystem::RemoveSmartObject(TNotNull<USmartObjectComponent * > SmartObjectComponent)
```

Комментарий исходника

```
Unregisters the component from the subsystem, unbinds it from the runtime simulation and removes its runtime data.
@param SmartObjectComponent Smart object component to remove
@return whether smart object data has been successfully found and removed
```

<a id="sym-746521"></a>

## USmartObjectSubsystem::DestroySmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 421 · prototype

```
bool USmartObjectSubsystem::DestroySmartObject(FSmartObjectHandle Handle)
```

[Разбор связанной реализации](symbols-0746.md#sym-745745)

Комментарий исходника

```
Removes the smart object runtime data from the simulation, destroys it and unbinds and unregister associated component if any.
@param Handle Handle to the smart object to destroy
@return True if the smart object data has been successfully found and destroyed, false otherwise.
```

<a id="sym-746522"></a>

## USmartObjectSubsystem::UpdateSmartObjectTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 429 · prototype

```
bool USmartObjectSubsystem::UpdateSmartObjectTransform(const FSmartObjectHandle Handle,const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-0746.md#sym-745730)

Комментарий исходника

```
Updates the smart object transform.
@param Handle Handle to the smart object to update.
@param NewTransform New transform of the runtime smart object
@return is transform was updated.
```

<a id="sym-746523"></a>

## USmartObjectSubsystem::GetSmartObjectComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 441 · prototype

```
USmartObjectComponent * USmartObjectSubsystem::GetSmartObjectComponent(const FSmartObjectClaimHandle & ClaimHandle,ETrySpawnActorIfDehydrated TrySpawnActorIfDehydrated=ETrySpawnActorIfDehydrated::No) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745884)

Комментарий исходника

```
Returns the component associated to the claim handle if still
accessible. In some scenarios the component may no longer exist
but its smart object data could (e.g. streaming)
@param ClaimHandle Handle to a claimed slot returned by any of the Claim methods.
@param TrySpawnActorIfDehydrated Indicates if the subsystem should try to spawn the actor/component
       associated to the smart object if it is currently owned by an instanced actor.
@return A pointer to the USmartObjectComponent* associated to the handle.
```

<a id="sym-746524"></a>

## USmartObjectSubsystem::GetSmartObjectComponentByRequestResult

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 454 · prototype

```
USmartObjectComponent * USmartObjectSubsystem::GetSmartObjectComponentByRequestResult(const FSmartObjectRequestResult & Result,ETrySpawnActorIfDehydrated TrySpawnActorIfDehydrated=ETrySpawnActorIfDehydrated::No) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745886)

Комментарий исходника

```
Returns the component associated to the  given request result
In some scenarios the component may no longer exist
but its smart object data could (e.g. streaming)
@param Result A request result returned by any of the Find methods .
@param TrySpawnActorIfDehydrated Indicates if the subsystem should try to spawn the actor/component
       associated to the smart object if it is currently owned by an instanced actor.
@return A pointer to the USmartObjectComponent* associated to the handle.
```

<a id="sym-746525"></a>

## USmartObjectSubsystem::FindSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 464 · prototype

```
FSmartObjectRequestResult USmartObjectSubsystem::FindSmartObject(const FSmartObjectRequest & Request,const FConstStructView UserData) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745875)

Комментарий исходника

```
Spatial lookup for first slot in range respecting request criteria and selection conditions.
@param Request Parameters defining the search area and criteria
@param UserData Additional data that could be provided to bind values in the conditions evaluation context
@return First valid smart object in range. Not the closest one, just the one
	that happens to be retrieved first from space partition
```

<a id="sym-746526"></a>

## USmartObjectSubsystem::FindSmartObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 473 · prototype

```
bool USmartObjectSubsystem::FindSmartObjects(const FSmartObjectRequest & Request,TArray<FSmartObjectRequestResult> & OutResults,const FConstStructView UserData) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745877)

Комментарий исходника

```
Spatial lookup for slot candidates respecting request criteria and selection conditions.
@param Request Parameters defining the search area and criteria
@param OutResults List of smart object slot candidates found in range
@param UserData Additional data that could be provided to bind values in the conditions evaluation context
@return True if at least one candidate was found.
```

<a id="sym-746527"></a>

## USmartObjectSubsystem::FindSmartObjectsInList

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 484 · prototype

```
bool USmartObjectSubsystem::FindSmartObjectsInList(const FSmartObjectRequestFilter & Filter,const TConstArrayView<AActor * > ActorList,TArray<FSmartObjectRequestResult> & OutResults,const FConstStructView UserData) const
```

Комментарий исходника

```
Search list of specific actors (often from a physics query) for slot candidates respecting request criteria and selection conditions.

@param Filter Parameters defining the search area and criteria
@param ActorList Ordered list of actors to search
@param OutResults List of smart object slot candidates found in range
@param UserData Additional data that could be provided to bind values in the conditions evaluation context
@return True if at least one candidate was found.
```

<a id="sym-746528"></a>

## USmartObjectSubsystem::FindSmartObjectsInTargetingRequest

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 496 · prototype

```
bool USmartObjectSubsystem::FindSmartObjectsInTargetingRequest(const FSmartObjectRequestFilter & Filter,const FTargetingRequestHandle TargetingHandle,TArray<FSmartObjectRequestResult> & OutResults,const FConstStructView UserData) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745879)

Комментарий исходника

```
Search the results of the given targeting request handle for smart objects that match the request criteria

@param Filter Parameters defining the search area and criteria
@param TargetingHandle The targeting handle of the request that will have its resulted searched for smart objects
@param OutResults List of smart object slot candidates found in range
@param UserData Additional data that could be provided to bind values in the conditions evaluation context

@return True if at least one candidate was found.
```

<a id="sym-746529"></a>

## USmartObjectSubsystem::FindSmartObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 506 · prototype

```
FSmartObjectRequestResult USmartObjectSubsystem::FindSmartObject(const FSmartObjectRequest & Request,const AActor * UserActor=nullptr) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745876)

Комментарий исходника

```
Spatial lookup for first slot in range respecting request criteria and selection conditions.
@param Request Parameters defining the search area and criteria
@param UserActor Actor claiming the smart object used to evaluate selection conditions
@return First valid smart object in range. Not the closest one, just the one
	that happens to be retrieved first from space partition
```

<a id="sym-746530"></a>

## USmartObjectSubsystem::FindSmartObjects_BP

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 516 · function

```
bool USmartObjectSubsystem::FindSmartObjects_BP(const FSmartObjectRequest & Request,TArray<FSmartObjectRequestResult> & OutResults,const AActor * UserActor=nullptr) const
```

AST · строки 516–519

```
518 Возвращает FindSmartObjects(Request, OutResults, FConstStructView::Make(FSmartObjectActorUserData(UserActor)))
```

<a id="sym-746531"></a>

## USmartObjectSubsystem::FindSlots

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 528 · prototype

```
void USmartObjectSubsystem::FindSlots(const FSmartObjectHandle Handle,const FSmartObjectRequestFilter & Filter,TArray<FSmartObjectSlotHandle> & OutSlots,const FConstStructView UserData={}) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745846)

Комментарий исходника

```
Returns slots of a given smart object matching the filter.
@param Handle Handle to the smart object.
@param Filter Filter to apply on object and slots.
@param OutSlots Available slots found that match the filter
@param UserData Optional additional data that could be provided to bind values in the conditions evaluation context
```

<a id="sym-746532"></a>

## USmartObjectSubsystem::GetAllSlots

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 536 · prototype

```
void USmartObjectSubsystem::GetAllSlots(const FSmartObjectHandle Handle,TArray<FSmartObjectSlotHandle> & OutSlots) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745848)

Комментарий исходника

```
Return all slots of a given smart object.
@param Handle Handle to the smart object.
@param OutSlots All slots of the smart object
```

<a id="sym-746533"></a>

## USmartObjectSubsystem::FilterSlotsBySelectionConditions

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 546 · prototype

```
TArray<FSmartObjectSlotHandle> USmartObjectSubsystem::FilterSlotsBySelectionConditions(const TConstArrayView<FSmartObjectSlotHandle> & SlotsToFilter,const FConstStructView UserData) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745852)

Комментарий исходника

```
Evaluates conditions of each slot and add to the result array on success.
Optional user data can be provided to bind parameters in evaluation context based
on the schema used by the object definition.
@param SlotsToFilter List of slot handles to apply selection conditions on
@param UserData Additional data that could be provided to bind values in the conditions evaluation context
@return List of slot handles that pass all their selection conditions
```

<a id="sym-746534"></a>

## USmartObjectSubsystem::FilterResultsBySelectionConditions

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 559 · prototype

```
TArray<FSmartObjectRequestResult> USmartObjectSubsystem::FilterResultsBySelectionConditions(const TConstArrayView<FSmartObjectRequestResult> & ResultsToFilter,const FConstStructView UserData) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745854)

Комментарий исходника

```
Evaluates conditions of the slot specified by each request result and add to the result array on success.
Optional user data can be provided to bind parameters in evaluation context based
on the schema used by the object definition.
@param ResultsToFilter List of request results to apply selection conditions on
@param UserData The additional data that could be bound in the conditions evaluation context
@return List of request results that pass all their selection conditions
```

<a id="sym-746535"></a>

## USmartObjectSubsystem::EvaluateSelectionConditions

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 572 · prototype

```
bool USmartObjectSubsystem::EvaluateSelectionConditions(const FSmartObjectSlotHandle & SlotHandle,const FConstStructView UserData) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745856)

Комментарий исходника

```
Evaluates conditions of the specified slot and its parent smart object.
Optional user data can be provided to bind parameters in evaluation context based
on the schema used by the object definition.
@param SlotHandle Handle to the smart object slot
@param UserData Additional data that could be provided to bind values in the conditions evaluation context
@return True if all conditions are met; false otherwise
```

<a id="sym-746536"></a>

## USmartObjectSubsystem::FindEntranceLocationForSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 582 · prototype

```
bool USmartObjectSubsystem::FindEntranceLocationForSlot(const FSmartObjectSlotHandle & SlotHandle,const FSmartObjectSlotEntranceLocationRequest & Request,FSmartObjectSlotEntranceLocationResult & Result) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745858)

Комментарий исходника

```
Finds entrance location for a specific slot. Each slot can be annotated with multiple entrance locations, and the request can be configured to also consider the slot location as one entry.
Additionally, the entrance locations can be checked to be on navigable surface (does not check that the point is reachable, though), traced on ground, and without of collisions.
@param SlotHandle Handle to the smart object slot.
@param Request Request describing how to select the entry.
@param Result Entry location result (in world space).
@return True if valid entry found.
```

<a id="sym-746537"></a>

## USmartObjectSubsystem::UpdateEntranceLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 591 · prototype

```
bool USmartObjectSubsystem::UpdateEntranceLocation(const FSmartObjectSlotEntranceHandle & EntranceHandle,const FSmartObjectSlotEntranceLocationRequest & Request,FSmartObjectSlotEntranceLocationResult & Result) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745859)

Комментарий исходника

```
Runs the same logic as FindEntranceLocationForSlot() but for a specific entrance location. The entrance handle can be get from entrance location result.
@param EntranceHandle Handle to a specific smart object slot entrance.
@param Request Request describing how to select the entry.
@param Result Entry location result (in world space).
@return True if result is valid.
```

<a id="sym-746538"></a>

## USmartObjectSubsystem::QueryAllValidatedEntranceLocations

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 605 · prototype

```
bool USmartObjectSubsystem::QueryAllValidatedEntranceLocations(const UWorld * World,const USmartObjectDefinition & SmartObjectDefinition,const FTransform & SmartObjectTransform,const AActor * SkipActor,const FSmartObjectSlotEntranceLocationRequest & Request,TArray<FSmartObjectSlotEntranceLocationResult> & Results)
```

[Разбор связанной реализации](symbols-0746.md#sym-745863)

Комментарий исходника

```
Runs the entrance validation logic for all the slots in the smart object definition and returns all validated locations.
This method can be used to a smart object definition before it is added to the simulation, for example to show some UI visualization while placing an actor with smart object.
The method is static so it can be used even if the smart object subsystem is not present. 
@param World World to use for validation tracing.
@param SmartObjectDefinition Smart object definition to validate.
@param SmartObjectTransform World transform of the smart object definition (e.g. smart object Component transform). 
@param SkipActor An actor to skip during validation (this could be an actor representing the smart object during placement).
@param Request Request describing how to validate the entries.
@param Results All entrance locations, FSmartObjectSlotEntranceLocationResult::bIsValid can be used to check if a specific result is valid.
@return True if any entrances were found.
```

<a id="sym-746539"></a>

## USmartObjectSubsystem::CanBeClaimed

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 622 · prototype

```
bool USmartObjectSubsystem::CanBeClaimed(const FSmartObjectSlotHandle & SlotHandle,ESmartObjectClaimPriority ClaimPriority=ESmartObjectClaimPriority::Normal) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745769)

Комментарий исходника

```
Checks whether given slot is free and can be claimed (i.e. slot and its parent are both enabled)
@note This methods doesn't evaluate the selection conditions. EvaluateSelectionConditions must be called separately.
@param SlotHandle Handle to a smart object slot.
@param ClaimPriority Claim priority, a slot claimed at lower priority can be claimed by higher priority (unless already in use).
@return true if the indicated slot can be claimed, false otherwise
@see EvaluateSelectionConditions
```

<a id="sym-746540"></a>

## USmartObjectSubsystem::MarkSlotAsClaimed

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 631 · prototype

```
FSmartObjectClaimHandle USmartObjectSubsystem::MarkSlotAsClaimed(const FSmartObjectSlotHandle & SlotHandle,ESmartObjectClaimPriority ClaimPriority,const FConstStructView UserData={})
```

[Разбор связанной реализации](symbols-0746.md#sym-745767)

Комментарий исходника

```
Marks a smart object slot as claimed.
@param SlotHandle Handle to a smart object slot.
@param ClaimPriority Claim priority, a slot claimed at lower priority can be claimed by higher priority (unless already in use).
@param UserData Instanced struct that represents the interacting agent.
@return A handle binding the claimed smart object, its slot and a user id.
```

<a id="sym-746541"></a>

## USmartObjectSubsystem::IsSmartObjectValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 639 · prototype

```
bool USmartObjectSubsystem::IsSmartObjectValid(const FSmartObjectHandle Handle) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745771)

Комментарий исходника

```
Indicates if the object referred to by the given handle is still accessible in the simulation.
This should only be required when a handle is stored and used later.
@param Handle Handle to the smart object.
@return True if the handle is valid and its associated object is accessible; false otherwise.
```

<a id="sym-746542"></a>

## USmartObjectSubsystem::IsClaimedSmartObjectValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 648 · prototype

```
bool USmartObjectSubsystem::IsClaimedSmartObjectValid(const FSmartObjectClaimHandle & ClaimHandle) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745773)

Комментарий исходника

```
Indicates if the object/slot referred to by the given handle are still accessible in the simulation.
This should only be required when a handle is stored and later needed to access slot or object information (e.g. SlotView)
Otherwise a valid ClaimHandle can be use directly after calling 'Claim'.
@param ClaimHandle Handle to a claimed slot returned by any of the Claim methods.
@return True if the claim handle is valid and its associated object is accessible; false otherwise.
```

<a id="sym-746543"></a>

## USmartObjectSubsystem::IsSmartObjectSlotValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 657 · prototype

```
bool USmartObjectSubsystem::IsSmartObjectSlotValid(const FSmartObjectSlotHandle & SlotHandle) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745775)

Комментарий исходника

```
Indicates if the slot referred to by the given handle is still accessible in the simulation.
This should only be required when a handle is stored and later needed to access slot information (e.g. SlotView)
Otherwise a valid SlotHandle can be use directly after calling any of the 'Find' or 'Claim' methods.
@param SlotHandle Handle to a smart object slot.
@return True if the handle is valid and its associated slot is accessible; false otherwise.
```

<a id="sym-746544"></a>

## USmartObjectSubsystem::MarkSlotAsOccupied

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 665 · prototype

```
const USmartObjectBehaviorDefinition * USmartObjectSubsystem::MarkSlotAsOccupied(const FSmartObjectClaimHandle & ClaimHandle,TSubclassOf<USmartObjectBehaviorDefinition> DefinitionClass)
```

[Разбор связанной реализации](symbols-0746.md#sym-745782)

Комментарий исходника

```
Marks a previously claimed smart object slot as occupied.
@param ClaimHandle Handle to a claimed slot returned by any of the Claim methods.
@param DefinitionClass The type of behavior definition the user wants to use.
@return The base class pointer of the requested behavior definition class associated to the slot
```

<a id="sym-746545"></a>

## USmartObjectSubsystem::MarkSlotAsOccupied

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 673 · function

```
const DefinitionType * USmartObjectSubsystem::MarkSlotAsOccupied(const FSmartObjectClaimHandle & ClaimHandle)
```

AST · строки 673–677

```
675 Операция — static_assert(TIsDerivedFrom<DefinitionType, USmartObjectBehaviorDefinition>::IsDerived, "DefinitionType must derive from USmartObjectBehaviorDefinition");
676 Возвращает Cast<const DefinitionType>(MarkSlotAsOccupied(ClaimHandle, DefinitionType::StaticClass()))
```

<a id="sym-746546"></a>

## USmartObjectSubsystem::MarkSlotAsFree

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 684 · prototype

```
bool USmartObjectSubsystem::MarkSlotAsFree(const FSmartObjectClaimHandle & ClaimHandle)
```

[Разбор связанной реализации](symbols-0746.md#sym-745785)

Комментарий исходника

```
Marks a claimed or occupied smart object as free.
@param ClaimHandle Handle to a claimed slot returned by any of the Claim methods.
@return Whether the claim was successfully released or not
```

<a id="sym-746547"></a>

## USmartObjectSubsystem::GetBehaviorDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 693 · prototype

```
const USmartObjectBehaviorDefinition * USmartObjectSubsystem::GetBehaviorDefinition(const FSmartObjectClaimHandle & ClaimHandle,TSubclassOf<USmartObjectBehaviorDefinition> DefinitionClass)
```

[Разбор связанной реализации](symbols-0746.md#sym-745777)

Комментарий исходника

```
Return the behavior definition of a given type from a claimed object.
@param ClaimHandle Handle to a claimed slot returned by any of the Claim methods.
@param DefinitionClass The type of behavior definition.
@return The base class pointer of the requested behavior definition class associated to the slotClaim handle
```

<a id="sym-746548"></a>

## USmartObjectSubsystem::GetBehaviorDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 704 · function

```
const DefinitionType * USmartObjectSubsystem::GetBehaviorDefinition(const FSmartObjectClaimHandle & ClaimHandle)
```

AST · строки 704–708

```
706 Операция — static_assert(TIsDerivedFrom<DefinitionType, USmartObjectBehaviorDefinition>::IsDerived, "DefinitionType must derive from USmartObjectBehaviorDefinition");
707 Возвращает Cast<const DefinitionType>(GetBehaviorDefinition(ClaimHandle, DefinitionType::StaticClass()))
```

<a id="sym-746549"></a>

## USmartObjectSubsystem::GetBehaviorDefinitionByRequestResult

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 717 · prototype

```
const USmartObjectBehaviorDefinition * USmartObjectSubsystem::GetBehaviorDefinitionByRequestResult(const FSmartObjectRequestResult & RequestResult,TSubclassOf<USmartObjectBehaviorDefinition> DefinitionClass)
```

[Разбор связанной реализации](symbols-0746.md#sym-745779)

Комментарий исходника

```
Return the behavior definition of a given type from a request result.
@param RequestResult A request result returned by any of the Find methods.
@param DefinitionClass The type of behavior definition.
@return The base class pointer of the requested behavior definition class associated to the request result
```

<a id="sym-746550"></a>

## USmartObjectSubsystem::GetBehaviorDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 728 · function

```
const DefinitionType * USmartObjectSubsystem::GetBehaviorDefinition(const FSmartObjectRequestResult & RequestResult)
```

AST · строки 728–732

```
730 Операция — static_assert(TIsDerivedFrom<DefinitionType, USmartObjectBehaviorDefinition>::IsDerived, "DefinitionType must derive from USmartObjectBehaviorDefinition");
731 Возвращает Cast<const DefinitionType>(GetBehaviorDefinitionByRequestResult(RequestResult, DefinitionType::StaticClass()))
```

<a id="sym-746551"></a>

## USmartObjectSubsystem::ReadInstanceData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 742 · prototype

```
bool USmartObjectSubsystem::ReadInstanceData(const FSmartObjectHandle & Handle,TFunctionRef<void (FConstSmartObjectView)> Function) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745787)

Комментарий исходника

```
Executes the provided function if a valid const view can be created for the provided handle.
In a multithreaded scenario, the method will prevent the instance from being modified
during the execution of the function.
@param Handle Handle to a smart object.
@param Function Function to execute if a valid view can be created
@return Whether the instance was found, was valid, and the function was called
```

<a id="sym-746552"></a>

## USmartObjectSubsystem::GetSlotState

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 748 · prototype

```
ESmartObjectSlotState USmartObjectSubsystem::GetSlotState(const FSmartObjectSlotHandle SlotHandle) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745789)

Комментарий исходника

```
Returns the state of the given smart object Slot handle.
```

<a id="sym-746553"></a>

## USmartObjectSubsystem::AddSlotData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 756 · prototype

```
void USmartObjectSubsystem::AddSlotData(const FSmartObjectClaimHandle & ClaimHandle,FConstStructView InData)
```

[Разбор связанной реализации](symbols-0746.md#sym-745840)

Комментарий исходника

```
Adds state data to a slot instance. Data must be a struct that inherits
from FSmartObjectSlotStateData and passed as a struct view (e.g. FConstStructView::Make(FSomeStruct))
@param ClaimHandle Handle to a claimed slot returned by any of the Claim methods.
@param InData A view on the struct to add.
```

<a id="sym-746554"></a>

## USmartObjectSubsystem::ReadSlotData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 767 · prototype

```
bool USmartObjectSubsystem::ReadSlotData(const FSmartObjectSlotHandle & SlotHandle,TFunctionRef<void (FConstSmartObjectSlotView)> Function) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745842)

Комментарий исходника

```
Executes the provided function if a valid const view can be created for the provided slot handle.
In a multithreaded scenario, the method will prevent the slot from being modified
during the execution of the function.
@param SlotHandle Handle to a smart object slot.
@param Function Function to execute if a valid view can be created
@return Whether the slot was found, was valid, and the function was called
@see MutateSlotData
```

<a id="sym-746555"></a>

## USmartObjectSubsystem::MutateSlotData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 778 · prototype

```
bool USmartObjectSubsystem::MutateSlotData(const FSmartObjectSlotHandle & SlotHandle,TFunctionRef<void (const FSmartObjectSlotView &)> Function) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745844)

Комментарий исходника

```
Executes the provided function if a valid mutable view can be created for the provided slot handle.
In a multithreaded scenario, the method will prevent the slot from being modified
during the execution of the function.
@param SlotHandle Handle to a smart object slot.
@param Function Function to execute if a valid view can be created
@return Whether the slot was found, was valid, and the function was called
@see ReadSlotData
```

<a id="sym-746556"></a>

## USmartObjectSubsystem::GetSlotLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 785 · function

```
TOptional<FVector> USmartObjectSubsystem::GetSlotLocation(const FSmartObjectClaimHandle & ClaimHandle) const
```

Возвращает результат GetSlotLocation с аргументами ClaimHandle.SlotHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 785–788

```
787 Возвращает GetSlotLocation(ClaimHandle.SlotHandle)
```

<a id="sym-746557"></a>

## USmartObjectSubsystem::GetSlotLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 797 · prototype

```
bool USmartObjectSubsystem::GetSlotLocation(const FSmartObjectClaimHandle & ClaimHandle,FVector & OutSlotLocation) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745791)

Комментарий исходника

```
Returns the position (in world space) of the slot associated to the given claim handle.
@param ClaimHandle Handle to a claimed slot returned by any of the Claim methods.
@param OutSlotLocation Position (in world space) of the slot associated to ClaimHandle.
@return Whether the location was found and assigned to 'OutSlotLocation'
```

<a id="sym-746558"></a>

## USmartObjectSubsystem::GetSlotLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 804 · prototype

```
TOptional<FVector> USmartObjectSubsystem::GetSlotLocation(const FSmartObjectRequestResult & Result) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745792)

Комментарий исходника

```
Returns the position (in world space) of the slot associated to the given request result.
@param Result A request result returned by any of the Find methods.
@return Position (in world space) of the slot associated to Result.
```

<a id="sym-746559"></a>

## USmartObjectSubsystem::GetSlotLocation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 811 · prototype

```
TOptional<FVector> USmartObjectSubsystem::GetSlotLocation(const FSmartObjectSlotHandle & SlotHandle) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745793)

Комментарий исходника

```
Returns the position (in world space) of the slot represented by the provided slot handle.
@param SlotHandle Handle to a smart object slot.
@return Position (in world space) of the slot associated to SlotHandle.
```

<a id="sym-746560"></a>

## USmartObjectSubsystem::GetSlotTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 818 · function

```
TOptional<FTransform> USmartObjectSubsystem::GetSlotTransform(const FSmartObjectClaimHandle & ClaimHandle) const
```

Возвращает результат GetSlotTransform с аргументами ClaimHandle.SlotHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–821

```
820 Возвращает GetSlotTransform(ClaimHandle.SlotHandle)
```

<a id="sym-746561"></a>

## USmartObjectSubsystem::GetSlotTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 830 · prototype

```
bool USmartObjectSubsystem::GetSlotTransform(const FSmartObjectClaimHandle & ClaimHandle,FTransform & OutSlotTransform) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745795)

Комментарий исходника

```
Returns the transform (in world space) of the slot associated to the given claim handle.
@param ClaimHandle Handle to a claimed slot returned by any of the Claim methods.
@param OutSlotTransform Transform (in world space) of the slot associated to ClaimHandle.
@return Whether the transform was found and assigned to 'OutSlotTransform'
```

<a id="sym-746562"></a>

## USmartObjectSubsystem::GetSlotTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 837 · prototype

```
TOptional<FTransform> USmartObjectSubsystem::GetSlotTransform(const FSmartObjectRequestResult & Result) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745796)

Комментарий исходника

```
Returns the transform (in world space) of the slot associated to the given request result.
@param Result A request result returned by any of the Find methods.
@return Transform (in world space) of the slot associated to Result.
```

<a id="sym-746563"></a>

## USmartObjectSubsystem::GetSlotTransformFromRequestResult

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 846 · prototype

```
bool USmartObjectSubsystem::GetSlotTransformFromRequestResult(const FSmartObjectRequestResult & RequestResult,FTransform & OutSlotTransform) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745797)

Комментарий исходника

```
Returns the transform (in world space) of the slot associated to the given RequestResult.
@param RequestResult Result returned by any of the FindSmartObject(s) methods.
@param OutSlotTransform Transform (in world space) of the slot associated to the RequestResult.
@return Whether the transform was found and assigned to 'OutSlotTransform'
```

<a id="sym-746564"></a>

## USmartObjectSubsystem::GetSlotTransform

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 853 · prototype

```
TOptional<FTransform> USmartObjectSubsystem::GetSlotTransform(const FSmartObjectSlotHandle & SlotHandle) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745798)

Комментарий исходника

```
Returns the transform (in world space) of the slot represented by the provided slot handle.
@param SlotHandle Handle to a smart object slot.
@return Transform (in world space) of the slot associated to SlotHandle.
```

<a id="sym-746565"></a>

## USmartObjectSubsystem::GetSlotTransformChecked

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 861 · prototype

```
FTransform USmartObjectSubsystem::GetSlotTransformChecked(const FSmartObjectSlotHandle & SlotHandle) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745800)

Комментарий исходника

```
Similarly to GetSlotTransform fetches the transform (in world space) of the indicated slot, but assumes the slot 
handle is valid and that the EntityManager is known. The burden of ensuring that's the case is on the caller. 
@param SlotHandle Handle to a smart object slot.
@return Transform (in world space) of the slot associated to SlotHandle.
```

<a id="sym-746566"></a>

## USmartObjectSubsystem::GetOwnerData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 870 · prototype

```
FConstStructView USmartObjectSubsystem::GetOwnerData(const FSmartObjectHandle Handle) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745802)

Комментарий исходника

```
Returns a view on the owner data for the smart object instance represented by the provided handle.
@param Handle Handle to the smart object.
@return Unvalidated view of the smart object instance owner data.
@note The returned view points to data that is only valid as long as the object is registered
so it should be read immediately after calling this method or stored in an instances struct.
```

<a id="sym-746567"></a>

## USmartObjectSubsystem::GetInstanceTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 878 · prototype

```
const FGameplayTagContainer & USmartObjectSubsystem::GetInstanceTags(const FSmartObjectHandle Handle) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745814)

Комментарий исходника

```
Returns the list of tags associated to the smart object instance represented by the provided handle.
@param Handle Handle to the smart object.
@return Container of tags associated to the smart object instance.
```

<a id="sym-746568"></a>

## USmartObjectSubsystem::AddTagToInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 886 · prototype

```
void USmartObjectSubsystem::AddTagToInstance(const FSmartObjectHandle Handle,const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-0746.md#sym-745816)

Комментарий исходника

```
Adds a single tag to the smart object instance represented by the provided handle.
@param Handle Handle to the smart object.
@param Tag Tag to add to the smart object instance.
```

<a id="sym-746569"></a>

## USmartObjectSubsystem::RemoveTagFromInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 894 · prototype

```
void USmartObjectSubsystem::RemoveTagFromInstance(const FSmartObjectHandle Handle,const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-0746.md#sym-745818)

Комментарий исходника

```
Removes a single tag from the smart object instance represented by the provided handle.
@param Handle Handle to the smart object.
@param Tag Tag to remove from the smart object instance.
```

<a id="sym-746570"></a>

## USmartObjectSubsystem::GetEventDelegate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 903 · prototype

```
FOnSmartObjectEvent * USmartObjectSubsystem::GetEventDelegate(const FSmartObjectHandle SmartObjectHandle)
```

[Разбор связанной реализации](symbols-0746.md#sym-745812)

Комментарий исходника

```
Returns pointer to the smart object instance event delegate.
@param SmartObjectHandle Handle to the smart object.
@return Pointer to object's delegate, or nullptr if instance doesn't exists.
@note The delegate can be broadcast from any thread so it is the responsibility of the caller
to make sure that the operations executed are safe.
```

<a id="sym-746571"></a>

## USmartObjectSubsystem::GetSlotTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 911 · prototype

```
const FGameplayTagContainer & USmartObjectSubsystem::GetSlotTags(const FSmartObjectSlotHandle SlotHandle) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745820)

Комментарий исходника

```
Returns the list of tags associated to the smart object slot represented by the provided handle.
@param SlotHandle Handle to the smart object slot.
@return Container of tags associated to the smart object instance, or empty container if slot was not valid.
```

<a id="sym-746572"></a>

## USmartObjectSubsystem::AddTagToSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 919 · prototype

```
void USmartObjectSubsystem::AddTagToSlot(const FSmartObjectSlotHandle SlotHandle,const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-0746.md#sym-745822)

Комментарий исходника

```
Adds a single tag to the smart object slot represented by the provided handle.
@param SlotHandle Handle to the smart object slot.
@param Tag Tag to add to the smart object slot.
```

<a id="sym-746573"></a>

## USmartObjectSubsystem::RemoveTagFromSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 928 · prototype

```
bool USmartObjectSubsystem::RemoveTagFromSlot(const FSmartObjectSlotHandle SlotHandle,const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-0746.md#sym-745824)

Комментарий исходника

```
Removes a single tag from the smart object slot represented by the provided handle.
@param SlotHandle Handle to the smart object slot.
@param Tag Tag to remove from the smart object slot.
@return True if the tag was removed.
```

<a id="sym-746574"></a>

## USmartObjectSubsystem::SetSlotEnabled

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 937 · prototype

```
bool USmartObjectSubsystem::SetSlotEnabled(const FSmartObjectSlotHandle SlotHandle,const bool bEnabled)
```

[Разбор связанной реализации](symbols-0746.md#sym-745826)

Комментарий исходника

```
Enables or disables the smart object slot represented by the provided handle.
@param SlotHandle Handle to the smart object slot.
@param bEnabled If true enables the slot, if false, disables the slot.
@return Previous enabled state.
```

<a id="sym-746575"></a>

## USmartObjectSubsystem::SendSlotEvent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 946 · prototype

```
bool USmartObjectSubsystem::SendSlotEvent(const FSmartObjectSlotHandle & SlotHandle,const FGameplayTag EventTag,const FConstStructView Payload=FConstStructView ())
```

[Разбор связанной реализации](symbols-0746.md#sym-745828)

Комментарий исходника

```
Sends event to a smart object slot.
@param SlotHandle Handle to the smart object slot.
@param EventTag Gameplay Tag describing the event type.
@param Payload Struct payload for the event.
@return True if the event was successfully sent.
```

<a id="sym-746576"></a>

## USmartObjectSubsystem::GetSlotEventDelegate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 956 · prototype

```
FOnSmartObjectEvent * USmartObjectSubsystem::GetSlotEventDelegate(const FSmartObjectSlotHandle & SlotHandle)
```

[Разбор связанной реализации](symbols-0746.md#sym-745837)

Комментарий исходника

```
Returns pointer to the smart object changed delegate associated to the provided handle.
The delegate is shared for all slots so listeners must filter using 'Event.SlotHandle'.
@param SlotHandle Handle to the smart object slot.
@return Pointer to slot's delegate, or nullptr if slot does not exists.
@note The delegate can be broadcast from any thread so it is the responsibility of the caller
to make sure that the operations executed are safe.
```

<a id="sym-746577"></a>

## USmartObjectSubsystem::RegisterSlotInvalidationCallback

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 963 · prototype

```
void USmartObjectSubsystem::RegisterSlotInvalidationCallback(const FSmartObjectClaimHandle & ClaimHandle,const FOnSlotInvalidated & Callback)
```

[Разбор связанной реализации](symbols-0746.md#sym-745833)

Комментарий исходника

```
Register a callback to be notified if the claimed slot is no longer available and user need to perform cleanup.
@param ClaimHandle Handle to a claimed slot returned by any of the Claim methods.
@param Callback Delegate that will be called to notify that a slot gets invalidated and can no longer be used.
```

<a id="sym-746578"></a>

## USmartObjectSubsystem::UnregisterSlotInvalidationCallback

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 969 · prototype

```
void USmartObjectSubsystem::UnregisterSlotInvalidationCallback(const FSmartObjectClaimHandle & ClaimHandle)
```

[Разбор связанной реализации](symbols-0746.md#sym-745835)

Комментарий исходника

```
Unregisters a callback to be notified if the claimed slot is no longer available and user need to perform cleanup.
@param ClaimHandle Handle to a claimed slot returned by any of the Claim methods.
```

<a id="sym-746579"></a>

## USmartObjectSubsystem::DebugDraw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 972 · prototype

```
void USmartObjectSubsystem::DebugDraw(FDebugRenderSceneProxy * DebugProxy) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745839)

<a id="sym-746580"></a>

## USmartObjectSubsystem::DebugDrawCanvas

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 973 · function

```
void USmartObjectSubsystem::DebugDrawCanvas(UCanvas * Canvas,APlayerController * PlayerController) const
```

AST · строки 973–976

```
974 Пустое тело функции.
```

<a id="sym-746581"></a>

## USmartObjectSubsystem::CreatePersistentCollectionFromDeprecatedData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 984 · prototype

```
void USmartObjectSubsystem::CreatePersistentCollectionFromDeprecatedData(UWorld & World,const ADEPRECATED_SmartObjectCollection & DeprecatedCollection)
```

[Разбор связанной реализации](symbols-0746.md#sym-745898)

Комментарий исходника

```
Special-purpose function used to set up an instance of ASmartObjectPersistentCollection with data from a given
instance of ADEPRECATED_SmartObjectCollection
```

<a id="sym-746582"></a>

## USmartObjectSubsystem::GetRegisteredCollections

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 986 · function

```
TConstArrayView<TWeakObjectPtr<ASmartObjectPersistentCollection>> USmartObjectSubsystem::GetRegisteredCollections() const
```

AST · строки 986–989

```
988 Возвращает RegisteredCollections
```

<a id="sym-746583"></a>

## USmartObjectSubsystem::GetMutableRegisteredCollections

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 991 · function

```
TArrayView<TWeakObjectPtr<ASmartObjectPersistentCollection>> USmartObjectSubsystem::GetMutableRegisteredCollections()
```

AST · строки 991–994

```
993 Возвращает RegisteredCollections
```

<a id="sym-746584"></a>

## USmartObjectSubsystem::UnregisterSmartObjectInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1005 · prototype

```
bool USmartObjectSubsystem::UnregisterSmartObjectInternal(TNotNull<USmartObjectComponent * > SmartObjectComponent,const bool bDestroyRuntimeState)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 907](symbols-0746.md#sym-745746) · [строка 922](symbols-0746.md#sym-745747)

<a id="sym-746585"></a>

## USmartObjectSubsystem::OnWorldComponentsUpdated

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1011 · prototype

```
void USmartObjectSubsystem::OnWorldComponentsUpdated(UWorld & World)
```

[Разбор связанной реализации](symbols-0746.md#sym-745727)

Комментарий исходника

```
Callback overridden to gather loaded collections, spawn missing one and set the main collection.
@note we use this method instead of `Initialize` or `PostInitialize` so active level is set and actors registered.
```

<a id="sym-746586"></a>

## USmartObjectSubsystem::OnWorldBeginPlay

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1017 · prototype

```
void USmartObjectSubsystem::OnWorldBeginPlay(UWorld & World)
```

[Разбор связанной реализации](symbols-0746.md#sym-745890)

Комментарий исходника

```
BeginPlay will push all objects stored in the collection to the runtime simulation
and initialize octree using collection bounds.
```

<a id="sym-746587"></a>

## USmartObjectSubsystem::Initialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1020 · prototype

```
void USmartObjectSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0746.md#sym-745726)

Комментарий исходника

```
USubsystem BEGIN
```

<a id="sym-746588"></a>

## USmartObjectSubsystem::Deinitialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1021 · prototype

```
void USmartObjectSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0746.md#sym-745891)

<a id="sym-746589"></a>

## USmartObjectSubsystem::ShouldCreateSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1022 · prototype

```
bool USmartObjectSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745892)

<a id="sym-746590"></a>

## USmartObjectSubsystem::InitializeRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1026 · prototype

```
void USmartObjectSubsystem::InitializeRuntime()
```

[Разбор связанной реализации](symbols-0746.md#sym-745888)

Комментарий исходника

```
Creates all runtime data using main collection
```

<a id="sym-746591"></a>

## USmartObjectSubsystem::CleanupRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1029 · prototype

```
void USmartObjectSubsystem::CleanupRuntime()
```

[Разбор связанной реализации](symbols-0746.md#sym-745889)

Комментарий исходника

```
Removes all runtime data
```

<a id="sym-746592"></a>

## USmartObjectSubsystem::GetRuntimeInstanceInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1034 · function

```
FSmartObjectRuntime * USmartObjectSubsystem::GetRuntimeInstanceInternal(const FSmartObjectHandle SmartObjectHandle)
```

Возвращает результат RuntimeSmartObjects.Find с аргументами SmartObjectHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1034–1037

```
1036 Возвращает RuntimeSmartObjects.Find(SmartObjectHandle)
```

<a id="sym-746593"></a>

## USmartObjectSubsystem::GetRuntimeInstanceInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1042 · function

```
const FSmartObjectRuntime * USmartObjectSubsystem::GetRuntimeInstanceInternal(const FSmartObjectHandle SmartObjectHandle) const
```

Возвращает результат RuntimeSmartObjects.Find с аргументами SmartObjectHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1042–1045

```
1044 Возвращает RuntimeSmartObjects.Find(SmartObjectHandle)
```

<a id="sym-746594"></a>

## USmartObjectSubsystem::IsSlotValidVerbose

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1054 · prototype

```
bool USmartObjectSubsystem::IsSlotValidVerbose(const FSmartObjectSlotHandle & SlotHandle,const ANSICHAR * CallingFunctionName) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745774)

Комментарий исходника

```
Indicates if the handle is set and the slot referred to is still accessible in the simulation.
Log is produced for any failing condition using provided LogContext.
@param SlotHandle Handle to a smart object slot.
@param CallingFunctionName String describing the context in which the method is called (e.g. caller function name).
@return True if the handle is valid and its associated slot is accessible; false otherwise.
```

<a id="sym-746595"></a>

## USmartObjectSubsystem::GetValidatedRuntimeAndSlotInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1066 · prototype

```
bool USmartObjectSubsystem::GetValidatedRuntimeAndSlotInternal(const FSmartObjectSlotHandle & SlotHandle,const FSmartObjectRuntime * & OutSmartObjectRuntime,const FSmartObjectRuntimeSlot * & OutSlot,const ANSICHAR * CallingFunctionName) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745806)

Комментарий исходника

```
Returns the const runtime instance associated to the provided handle.
Method produces log messages with provided context if provided handle is not set or associated instance can't be found.
@param SlotHandle Handle to a smart object slot.
@param OutSmartObjectRuntime Runtime instance matching the slot handle.
@param OutSlot Slot runtime matching the slot handle.
@param CallingFunctionName String describing the context in which the method is called (e.g. caller function name).
@return true if a valid matching runtime instance and slot were found.
@see ExecuteOnValidatedRuntimeAndSlot
```

<a id="sym-746596"></a>

## USmartObjectSubsystem::ExecuteOnValidatedRuntimeAndSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1077 · prototype

```
bool USmartObjectSubsystem::ExecuteOnValidatedRuntimeAndSlot(const FSmartObjectSlotHandle & SlotHandle,TFunctionRef<void (const FSmartObjectRuntime &,const FSmartObjectRuntimeSlot &)> Function,const ANSICHAR * CallingFunctionName) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745807)

Комментарий исходника

```
Executes the provided function using the runtime instance associated to the provided handle.
Method produces log messages with provided context if provided handle is not set or associated instance can't be found.
Method provides a thread safe way to read information from a runtime instance or from its slots.
@param SlotHandle Handle to a smart object slot.
@param Function Function to execute if a valid view can be created.
@param CallingFunctionName String describing the context in which the method is called (e.g. caller function name).
@return Whether the runtime instance and slot were found, were valid, and the function was called
```

<a id="sym-746597"></a>

## USmartObjectSubsystem::GetValidatedMutableRuntimeAndSlotInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1084 · prototype

```
bool USmartObjectSubsystem::GetValidatedMutableRuntimeAndSlotInternal(const FSmartObjectSlotHandle & SlotHandle,FSmartObjectRuntime * & OutSmartObjectRuntime,FSmartObjectRuntimeSlot * & OutSlot,const ANSICHAR * CallingFunctionName) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745804)

Комментарий исходника

```
Returns the mutable runtime instance associated to the provided handle
Method produces log messages with provided context if provided handle is not set or associated instance can't be found.
@see ExecuteOnValidatedMutableRuntimeAndSlot
```

<a id="sym-746598"></a>

## USmartObjectSubsystem::ExecuteOnValidatedMutableRuntimeAndSlot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1095 · prototype

```
bool USmartObjectSubsystem::ExecuteOnValidatedMutableRuntimeAndSlot(const FSmartObjectSlotHandle & SlotHandle,TFunctionRef<void (FSmartObjectRuntime &,FSmartObjectRuntimeSlot &)> Function,const ANSICHAR * CallingFunctionName) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745805)

Комментарий исходника

```
Executes the provided function using the runtime instance associated to the provided handle.
Method produces log messages with provided context if provided handle is not set or associated instance can't be found.
Method provides a thread safe way to modify a runtime instance or its slots.
@param SlotHandle Handle to a smart object slot.
@param Function Function to execute if a valid view can be created.
@param CallingFunctionName String describing the context in which the method is called (e.g. caller function name).
@return Whether the runtime instance and slot were found, were valid, and the function was called
```

<a id="sym-746599"></a>

## USmartObjectSubsystem::GetValidatedRuntimeInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1102 · prototype

```
const FSmartObjectRuntime * USmartObjectSubsystem::GetValidatedRuntimeInternal(const FSmartObjectHandle Handle,const ANSICHAR * CallingFunctionName) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745810)

Комментарий исходника

```
Returns the const runtime instance associated to the provided handle.
Method produces log messages with provided context if provided handle is not set or associated instance can't be found.
@see ExecuteOnValidatedRuntime
```

<a id="sym-746600"></a>

## USmartObjectSubsystem::ExecuteOnValidatedRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1113 · prototype

```
bool USmartObjectSubsystem::ExecuteOnValidatedRuntime(const FSmartObjectHandle SlotHandle,TFunctionRef<void (const FSmartObjectRuntime &)> Function,const ANSICHAR * CallingFunctionName) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745811)

Комментарий исходника

```
Executes the provided function using the runtime instance associated to the provided handle.
Method produces log messages with provided context if provided handle is not set or associated instance can't be found.
Method provides a thread safe way to read information from a runtime instance.
@param SlotHandle Handle to a smart object slot.
@param Function Function to execute if a valid view can be created.
@param CallingFunctionName String describing the context in which the method is called (e.g. caller function name).
@return Whether the runtime instance was found, was valid, and the function was called
```

<a id="sym-746601"></a>

## USmartObjectSubsystem::GetValidatedMutableRuntimeInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1120 · prototype

```
FSmartObjectRuntime * USmartObjectSubsystem::GetValidatedMutableRuntimeInternal(const FSmartObjectHandle Handle,const ANSICHAR * CallingFunctionName) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745808)

Комментарий исходника

```
Returns the mutable runtime instance associated to the provided handle
Method produces log messages with provided context if provided handle is not set or associated instance can't be found.
@see ExecuteOnValidatedMutableRuntime
```

<a id="sym-746602"></a>

## USmartObjectSubsystem::ExecuteOnValidatedMutableRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1131 · prototype

```
bool USmartObjectSubsystem::ExecuteOnValidatedMutableRuntime(const FSmartObjectHandle SlotHandle,TFunctionRef<void (FSmartObjectRuntime &)> Function,const ANSICHAR * CallingFunctionName) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745809)

Комментарий исходника

```
Executes the provided function using the runtime instance associated to the provided handle.
Method produces log messages with provided context if provided handle is not set or associated instance can't be found.
Method provides a thread safe way to modify a runtime instance.
@param SlotHandle Handle to a smart object slot.
@param Function Function to execute if a valid view can be created.
@param CallingFunctionName String describing the context in which the method is called (e.g. caller function name).
@return Whether the runtime instance was found, was valid, and the function was called
```

<a id="sym-746603"></a>

## USmartObjectSubsystem::AddTagToInstanceInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1133 · prototype

```
void USmartObjectSubsystem::AddTagToInstanceInternal(FSmartObjectRuntime & SmartObjectRuntime,const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-0746.md#sym-745830)

<a id="sym-746604"></a>

## USmartObjectSubsystem::RemoveTagFromInstanceInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1135 · prototype

```
void USmartObjectSubsystem::RemoveTagFromInstanceInternal(FSmartObjectRuntime & SmartObjectRuntime,const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-0746.md#sym-745831)

<a id="sym-746605"></a>

## USmartObjectSubsystem::OnSlotChangedInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1137 · prototype

```
void USmartObjectSubsystem::OnSlotChangedInternal(const FSmartObjectRuntime & SmartObjectRuntime,const FSmartObjectRuntimeSlot & Slot,const FSmartObjectSlotHandle & SlotHandle,const ESmartObjectChangeReason Reason,const FConstStructView Payload={},const FGameplayTag ChangedTag=FGameplayTag ())
```

[Разбор связанной реализации](symbols-0746.md#sym-745832)

<a id="sym-746606"></a>

## USmartObjectSubsystem::FindSlotsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1150 · prototype

```
void USmartObjectSubsystem::FindSlotsInternal(const FSmartObjectHandle Handle,const FSmartObjectRuntime & SmartObjectRuntime,const FSmartObjectRequestFilter & Filter,TArray<FSmartObjectSlotHandle> & OutResults,const FConstStructView UserData,UE::SmartObject::FDefinitionFilterCache * DefinitionFilterCache=nullptr,UE::SmartObject::FPropertyBindingCache * PropertyCache=nullptr) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745868)

Комментарий исходника

```
Goes through all defined slots of smart object represented by SmartObjectRuntime and finds the ones matching the filter. 
@param DefinitionFilterCache (optional) cache for definition filter results, keyed by Definition pointer. Avoids redundant FindMatchingSlotDefinitionIndicesInternal calls when multiple objects share the same definition.
@param PropertyCache (optional) cache for property binding layouts, keyed by (UserData type, Schema). Avoids TFieldIterator reflection overhead when multiple objects use the same UserData struct.
```

<a id="sym-746607"></a>

## USmartObjectSubsystem::FindMatchingSlotDefinitionIndicesInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1163 · prototype

```
void USmartObjectSubsystem::FindMatchingSlotDefinitionIndicesInternal(const USmartObjectDefinition & Definition,const FSmartObjectRequestFilter & Filter,UE::SmartObject::FSlotIndicesArray & OutValidIndices)
```

[Разбор связанной реализации](symbols-0746.md#sym-745871)

Комментарий исходника

```
Applies filter on provided definition and fills OutValidIndices with indices of all valid slots.
Per-slot rejection reasons are recorded to Filter.DebugRejections->DefinitionRejections if set (WITH_SMARTOBJECT_DEBUG only).
```

<a id="sym-746608"></a>

## USmartObjectSubsystem::FindMatchingSlotDefinitionIndicesInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1166 · prototype

```
void USmartObjectSubsystem::FindMatchingSlotDefinitionIndicesInternal(const USmartObjectDefinition & Definition,const FSmartObjectRequestFilter & Filter,TArray<int32> & OutValidIndices)
```

[Разбор связанной реализации](symbols-0746.md#sym-745874)

<a id="sym-746609"></a>

## USmartObjectSubsystem::ExecuteOnSlotFilteredBySelectionConditions

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1168 · prototype

```
void USmartObjectSubsystem::ExecuteOnSlotFilteredBySelectionConditions(const TConstStridedView<FSmartObjectSlotHandle> SlotsToFilter,const FConstStructView UserData,TFunctionRef<void (const int32)> Function) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2245](symbols-0746.md#sym-745852) · [строка 2263](symbols-0746.md#sym-745854)

<a id="sym-746610"></a>

## USmartObjectSubsystem::GetBehaviorDefinitionInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1173 · prototype

```
const USmartObjectBehaviorDefinition * USmartObjectSubsystem::GetBehaviorDefinitionInternal(const FSmartObjectRuntime & SmartObjectRuntime,const FSmartObjectSlotHandle & SlotHandle,TSubclassOf<USmartObjectBehaviorDefinition> DefinitionClass)
```

[Разбор связанной реализации](symbols-0746.md#sym-745781)

<a id="sym-746611"></a>

## USmartObjectSubsystem::MarkSlotAsOccupiedInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1178 · prototype

```
const USmartObjectBehaviorDefinition * USmartObjectSubsystem::MarkSlotAsOccupiedInternal(FSmartObjectRuntime & SmartObjectRuntime,const FSmartObjectClaimHandle & ClaimHandle,TSubclassOf<USmartObjectBehaviorDefinition> DefinitionClass)
```

[Разбор связанной реализации](symbols-0746.md#sym-745784)

<a id="sym-746612"></a>

## USmartObjectSubsystem::AbortAllInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1183 · prototype

```
void USmartObjectSubsystem::AbortAllInternal(const FSmartObjectHandle Handle,FSmartObjectRuntime & SmartObjectRuntime) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745740)

<a id="sym-746613"></a>

## USmartObjectSubsystem::RegisterCollectionInstances

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1186 · prototype

```
void USmartObjectSubsystem::RegisterCollectionInstances()
```

[Разбор связанной реализации](symbols-0746.md#sym-745880)

Комментарий исходника

```
Make sure that all SmartObjectCollection actors from our associated world are registered.
```

<a id="sym-746614"></a>

## USmartObjectSubsystem::AddContainerToSimulation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1188 · prototype

```
void USmartObjectSubsystem::AddContainerToSimulation(const FSmartObjectContainer & InSmartObjectContainer)
```

[Разбор связанной реализации](symbols-0746.md#sym-745883)

<a id="sym-746615"></a>

## USmartObjectSubsystem::AddCollectionEntryToSimulationInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1193 · prototype

```
FSmartObjectRuntime * USmartObjectSubsystem::AddCollectionEntryToSimulationInternal(const FSmartObjectCollectionEntry & Entry,const USmartObjectDefinition & Definition,USmartObjectComponent * OwnerComponent)
```

[Разбор связанной реализации](symbols-0746.md#sym-745734)

Комментарий исходника

```
Registers a collection entry to the simulation and creates its associated runtime instance.
```

<a id="sym-746616"></a>

## USmartObjectSubsystem::CreateRuntimeInstance

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1204 · prototype

```
FSmartObjectRuntime * USmartObjectSubsystem::CreateRuntimeInstance(const FSmartObjectHandle Handle,const USmartObjectDefinition & Definition,const FBox & Bounds,USmartObjectComponent * OwnerComponent=nullptr)
```

[Разбор связанной реализации](symbols-0746.md#sym-745735)

Комментарий исходника

```
Initializes preconditions, adds to the space partition structure using the specified bounds and broadcasts event.
@param SmartObjectRuntime The runtime instance of the smart object to initialize
@param Bounds Bounds used to register the object in the space partition structure
@return Pointer to the created runtime or nullptr if an error occurs.
```

<a id="sym-746617"></a>

## USmartObjectSubsystem::AddComponentToSimulationInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1211 · prototype

```
FSmartObjectRuntime * USmartObjectSubsystem::AddComponentToSimulationInternal(TNotNull<USmartObjectComponent * > SmartObjectComponent,const FSmartObjectCollectionEntry & CollectionEntry)
```

[Разбор связанной реализации](symbols-0746.md#sym-745729)

Комментарий исходника

```
Registers a collection entry to the simulation and creates its associated runtime instance.
@param SmartObjectComponent The component to add to the simulation and for which a runtime entry might be created or an existing one found
@param CollectionEntry The associated collection entry that got created to add the component to the simulation.
```

<a id="sym-746618"></a>

## USmartObjectSubsystem::BindComponentToSimulationInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1219 · prototype

```
void USmartObjectSubsystem::BindComponentToSimulationInternal(TNotNull<USmartObjectComponent * > SmartObjectComponent,FSmartObjectRuntime & SmartObjectRuntime) const
```

Комментарий исходника

```
Binds a smart object component to an existing instance in the simulation and notifies that it has been bound.
If a given SmartObjectComponent has not been registered yet an ensure will trigger.
@param SmartObjectComponent The component to add to the simulation and for which a runtime instance must exist
@param SmartObjectRuntime Associated runtime structure
```

<a id="sym-746619"></a>

## USmartObjectSubsystem::UnbindComponentFromSimulationInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1227 · prototype

```
void USmartObjectSubsystem::UnbindComponentFromSimulationInternal(TNotNull<USmartObjectComponent * > SmartObjectComponent,FSmartObjectRuntime & SmartObjectRuntime) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745733)

Комментарий исходника

```
Unbinds a smart object component from the given FSmartObjectRuntime instance.
Note that the component is still registered to the subsystem.
@param SmartObjectComponent The component to remove from the simulation
@param SmartObjectRuntime runtime data representing the component being removed
```

<a id="sym-746620"></a>

## USmartObjectSubsystem::RemoveRuntimeInstanceFromSimulationInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1234 · prototype

```
bool USmartObjectSubsystem::RemoveRuntimeInstanceFromSimulationInternal(FSmartObjectRuntime & SmartObjectRuntime,USmartObjectComponent * SmartObjectComponent=nullptr)
```

[Разбор связанной реализации](symbols-0746.md#sym-745736)

Комментарий исходника

```
Removes a runtime instance from the simulation.
Note that the component is still registered to the subsystem.
@return whether the removal was successful
```

<a id="sym-746621"></a>

## USmartObjectSubsystem::RemoveCollectionEntryFromSimulation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1241 · prototype

```
bool USmartObjectSubsystem::RemoveCollectionEntryFromSimulation(const FSmartObjectCollectionEntry & Entry)
```

[Разбор связанной реализации](symbols-0746.md#sym-745738)

Комментарий исходника

```
Finds the runtime instance associated to the collection entry and removes it from the simulation.
Note that if there is an associated component it is still registered to the subsystem.
@return whether the removal was successful
```

<a id="sym-746622"></a>

## USmartObjectSubsystem::RemoveComponentFromSimulation

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1247 · prototype

```
void USmartObjectSubsystem::RemoveComponentFromSimulation(TNotNull<USmartObjectComponent * > SmartObjectComponent)
```

[Разбор связанной реализации](symbols-0746.md#sym-745739)

Комментарий исходника

```
Finds the runtime instance associated to the component and removes it from the simulation.
Note that the component is still registered to the subsystem.
```

<a id="sym-746623"></a>

## USmartObjectSubsystem::DestroyRuntimeInstanceInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1250 · prototype

```
void USmartObjectSubsystem::DestroyRuntimeInstanceInternal(const FSmartObjectHandle Handle,FSmartObjectRuntime & SmartObjectRuntime)
```

[Разбор связанной реализации](symbols-0746.md#sym-745737)

Комментарий исходника

```
Destroy SmartObjectRuntime contents as Handle's representation.
```

<a id="sym-746624"></a>

## USmartObjectSubsystem::ActivateObjectPreconditionsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1258 · prototype

```
bool USmartObjectSubsystem::ActivateObjectPreconditionsInternal(const FWorldConditionContextData & ContextData,const FSmartObjectRuntime & SmartObjectRuntime) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745762)

Комментарий исходника

```
Activate preconditions on the main object.
@param ContextData The context data to use for conditions evaluation
@param SmartObjectRuntime Runtime struct associated to the smart object
@return True if conditions are successfully activated; false otherwise
```

<a id="sym-746625"></a>

## USmartObjectSubsystem::ActivateSlotPreconditionsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1267 · prototype

```
bool USmartObjectSubsystem::ActivateSlotPreconditionsInternal(FWorldConditionContextData & ContextData,const FSmartObjectRuntimeSlot & Slot,const FSmartObjectSlotHandle & SlotHandle) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745763)

Комментарий исходника

```
Activate preconditions on the specified slot.
@param ContextData The context data to fill and use for conditions evaluation
@param Slot Runtime struct associated to the smart object slot
@param SlotHandle Handle to the smart object slot
@return True if all conditions are successfully activated; false otherwise
```

<a id="sym-746626"></a>

## USmartObjectSubsystem::TryActivatePreconditionsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1275 · prototype

```
bool USmartObjectSubsystem::TryActivatePreconditionsInternal(const FSmartObjectRuntime & SmartObjectRuntime) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745764)

Комментарий исходника

```
Activate preconditions on the main object and all its slots.
Currently the conditions require an actor so this method will try to fetch it if it is currently dehydrated.
@param SmartObjectRuntime Runtime struct associated to the smart object
@return True if all conditions are successfully activated; false otherwise
```

<a id="sym-746627"></a>

## USmartObjectSubsystem::SetupConditionContextCommonDataInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1282 · prototype

```
void USmartObjectSubsystem::SetupConditionContextCommonDataInternal(FWorldConditionContextData & ContextData,const FSmartObjectRuntime & SmartObjectRuntime) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745760)

Комментарий исходника

```
Fills the provided context data with the smart object actor and handle associated to 'SmartObjectRuntime' and the subsystem. 
@param ContextData The context data to fill
@param SmartObjectRuntime The runtime instance of the smart object for which the context must be filled
```

<a id="sym-746628"></a>

## USmartObjectSubsystem::BindPropertiesFromStructInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1289 · prototype

```
void USmartObjectSubsystem::BindPropertiesFromStructInternal(FWorldConditionContextData & ContextData,const FConstStructView & UserData,UE::SmartObject::FPropertyBindingCache * PropertyCache=nullptr) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745761)

Комментарий исходника

```
Binds properties of the context data to property values of the user data struct when they match type and name.
@param ContextData The context data to fill
@param UserData Additional data that could be provided to bind values in the conditions evaluation context
```

<a id="sym-746629"></a>

## USmartObjectSubsystem::EvaluateSlotConditionsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1300 · prototype

```
bool USmartObjectSubsystem::EvaluateSlotConditionsInternal(FWorldConditionContextData & ConditionContextData,const FSmartObjectRuntime & SmartObjectRuntime,const FSmartObjectSlotHandle & SlotHandle) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745766)

Комментарий исходника

```
Use the provided context data that is expected to be already filled by calling 'SetupConditionContextCommonData'
and adds the slot related part. It then evaluates all conditions associated to the specified slot.  
@param ConditionContextData The context data to fill and use for conditions evaluation
@param SmartObjectRuntime Runtime struct associated to the smart object slot
@param SlotHandle Handle to the smart object slot
@return True if all conditions are met; false otherwise
@see SetupDefaultConditionsContext
```

<a id="sym-746630"></a>

## USmartObjectSubsystem::EvaluateObjectConditionsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1312 · prototype

```
bool USmartObjectSubsystem::EvaluateObjectConditionsInternal(const FWorldConditionContextData & ConditionContextData,const FSmartObjectRuntime & SmartObjectRuntime) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745765)

Комментарий исходника

```
Use the provided context data that is expected to be already filled by calling 'SetupConditionContextCommonData'
and evaluates all conditions associated to the specified object.
@param ConditionContextData The context data to use for conditions evaluation
@param SmartObjectRuntime Runtime data representing the smart object for which the conditions must be evaluated
@return True if all conditions are met; false otherwise
```

<a id="sym-746631"></a>

## USmartObjectSubsystem::EvaluateConditionsForFilteringInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1318 · prototype

```
bool USmartObjectSubsystem::EvaluateConditionsForFilteringInternal(const FSmartObjectRuntime & SmartObjectRuntime,const FSmartObjectSlotHandle & SlotHandle,FWorldConditionContextData & ContextData,const FConstStructView UserData,TPair<const FSmartObjectRuntime *,bool> & LastEvaluatedRuntime) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745850)

Комментарий исходника

```
Internal helper for filter methods to build the list of accepted slots
by reusing context data and schema as much as possible.
```

<a id="sym-746632"></a>

## USmartObjectSubsystem::FindEntranceLocationInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1334 · prototype

```
bool USmartObjectSubsystem::FindEntranceLocationInternal(const FSmartObjectSlotHandle & SlotHandle,const FSmartObjectSlotEntranceHandle & SlotEntranceHandle,const FSmartObjectSlotEntranceLocationRequest & Request,FSmartObjectSlotEntranceLocationResult & OutResult) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745860)

Комментарий исходника

```
Finds entrance location for a specific slot. Each slot can be annotated with multiple entrance locations, and the request can be configured to also consider the slot location as one entry.
Additionally the entrance locations can be checked to be on navigable surface (does not check that the point is reachable, though), traced on ground, and without of collisions.
@param SlotHandle Handle to the smart object slot.
@param SlotEntranceHandle Handle to specific entrance if just one entrance should be checked. (Optional)
@param Request Request describing how to select the entry.
@param OutResult Entry location result (in world space).
@return True if valid entry found.
```

<a id="sym-746633"></a>

## USmartObjectSubsystem::QueryValidatedSlotEntranceLocationsInternal

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1352 · prototype

```
void USmartObjectSubsystem::QueryValidatedSlotEntranceLocationsInternal(const UWorld * World,FSmartObjectValidationContext & ValidationContext,const FSmartObjectSlotEntranceLocationRequest & Request,const FSmartObjectSlotHandle & SlotHandle,const FSmartObjectSlotDefinition & SlotDefinition,const FTransform & SlotTransform,const FSmartObjectSlotEntranceHandle & SlotEntranceHandle,TFunctionRef<bool (const FSmartObjectSlotEntranceLocationResult &)> ResultFunc)
```

[Разбор связанной реализации](symbols-0746.md#sym-745865)

Комментарий исходника

```
Validates entrance locations for a specific slot. Each slot can be annotated with multiple entrance locations, and the request can be configured to also consider the slot location as one entry.
Additionally the entrance locations can be checked to be on navigable surface (does not check that the point is reachable, though), traced on ground, and without of collisions.
@param World World to use for validation tracing. 
@param ValidationContext Valid validation context.
@param Request Request describing how to validate the entries.
@param SlotHandle Handle to the smart object slot (will be passed into the result).
@param SlotDefinition Smart object slot definition to use for validation.
@param SlotTransform Transform of the slot.
@param SlotEntranceHandle Handle to specific entrance if just one entrance should be checked. (Optional)
@param ResultFunc Callback called on each result
```

<a id="sym-746634"></a>

## USmartObjectSubsystem::UE_MT_DECLARE_RW_FULLY_RECURSIVE_ACCESS_DETECTOR

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1403 · prototype

```
USmartObjectSubsystem::UE_MT_DECLARE_RW_FULLY_RECURSIVE_ACCESS_DETECTOR(RuntimeInstanceListAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1950)

Комментарий исходника

```
Multithreading access detector to validate accesses to the list of runtime smart object instances
```

<a id="sym-746635"></a>

## USmartObjectSubsystem::UE_MT_DECLARE_RW_FULLY_RECURSIVE_ACCESS_DETECTOR

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1406 · prototype

```
USmartObjectSubsystem::UE_MT_DECLARE_RW_FULLY_RECURSIVE_ACCESS_DETECTOR(SingleRuntimeInstanceAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1950)

Комментарий исходника

```
Multithreading access detector to validate accesses to single smart object instance
```

<a id="sym-746636"></a>

## USmartObjectSubsystem::IsRunningOnServer

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1418 · prototype

```
bool USmartObjectSubsystem::IsRunningOnServer() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745893)

Комментарий исходника

```
Returns true if this subsystem is running on the server.
```

<a id="sym-746637"></a>

## USmartObjectSubsystem::PopulateCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1430 · prototype

```
void USmartObjectSubsystem::PopulateCollection(ASmartObjectPersistentCollection & InCollection) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745895)

<a id="sym-746638"></a>

## USmartObjectSubsystem::IterativelyBuildCollections

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1433 · prototype

```
void USmartObjectSubsystem::IterativelyBuildCollections()
```

[Разбор связанной реализации](symbols-0746.md#sym-745897)

Комментарий исходника

```
Iteratively adds items to registered collections. Expected to be called in World Partitined worlds.
```

<a id="sym-746639"></a>

## USmartObjectSubsystem::GetRegisteredSmartObjectsCompatibleWithCollection

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1435 · prototype

```
int32 USmartObjectSubsystem::GetRegisteredSmartObjectsCompatibleWithCollection(const ASmartObjectPersistentCollection & InCollection,TArray<USmartObjectComponent * > & OutRelevantComponents) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745896)

<a id="sym-746640"></a>

## USmartObjectSubsystem::ComputeBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1441 · prototype

```
FBox USmartObjectSubsystem::ComputeBounds(const UWorld & World) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745894)

Комментарий исходника

```
Compute bounds from the given world 
@param World World from which the bounds must be computed
```

<a id="sym-746641"></a>

## USmartObjectSubsystem::DebugGetNumRuntimeObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1446 · function

```
uint32 USmartObjectSubsystem::DebugGetNumRuntimeObjects() const
```

Возвращает результат RuntimeSmartObjects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1446–1449

```
1448 Возвращает RuntimeSmartObjects.Num()
```

<a id="sym-746642"></a>

## USmartObjectSubsystem::DebugGetRuntimeObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1451 · function

```
const TMap<FSmartObjectHandle,FSmartObjectRuntime> & USmartObjectSubsystem::DebugGetRuntimeObjects() const
```

Границы Ctags · строки 1451–1454

```
1453 Возвращает RuntimeSmartObjects
```

<a id="sym-746643"></a>

## USmartObjectSubsystem::DebugGetNumRegisteredComponents

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1456 · function

```
uint32 USmartObjectSubsystem::DebugGetNumRegisteredComponents() const
```

Возвращает результат RegisteredSOComponents.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1456–1459

```
1458 Возвращает RegisteredSOComponents.Num()
```

<a id="sym-746644"></a>

## USmartObjectSubsystem::DebugUnregisterAllSmartObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1462 · prototype

```
void USmartObjectSubsystem::DebugUnregisterAllSmartObjects()
```

[Разбор связанной реализации](symbols-0746.md#sym-745899)

Комментарий исходника

```
Debugging helper to remove all registered smart objects from the simulation
```

<a id="sym-746645"></a>

## USmartObjectSubsystem::DebugRegisterAllSmartObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1465 · prototype

```
void USmartObjectSubsystem::DebugRegisterAllSmartObjects()
```

[Разбор связанной реализации](symbols-0746.md#sym-745900)

Комментарий исходника

```
Debugging helpers to add all registered smart objects to the simulation
```

<a id="sym-746646"></a>

## USmartObjectSubsystem::DebugInitializeRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1468 · prototype

```
void USmartObjectSubsystem::DebugInitializeRuntime()
```

[Разбор связанной реализации](symbols-0746.md#sym-745902)

Комментарий исходника

```
Debugging helper to emulate the start of the simulation to create all runtime data
```

<a id="sym-746647"></a>

## USmartObjectSubsystem::DebugCleanupRuntime

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1471 · prototype

```
void USmartObjectSubsystem::DebugCleanupRuntime()
```

[Разбор связанной реализации](symbols-0746.md#sym-745903)

Комментарий исходника

```
Debugging helper to emulate the stop of the simulation to destroy all runtime data
```

<a id="sym-746648"></a>

## USmartObjectSubsystem::FindSmartObjects

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1478 · function

```
bool USmartObjectSubsystem::FindSmartObjects(const FSmartObjectRequest & Request,TArray<FSmartObjectRequestResult> & OutResults,const AActor * UserActor=nullptr) const
```

AST · строки 1478–1481

```
1480 Возвращает FindSmartObjects(Request, OutResults, FConstStructView::Make(FSmartObjectActorUserData(UserActor)))
```

<a id="sym-746649"></a>

## USmartObjectSubsystem::Release

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectSubsystem.h, строка 1484 · function

```
bool USmartObjectSubsystem::Release(const FSmartObjectClaimHandle & ClaimHandle)
```

Возвращает результат MarkSlotAsFree с аргументами ClaimHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1484–1487

```
1486 Возвращает MarkSlotAsFree(ClaimHandle)
```

<a id="sym-746650"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSmartObject,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-746651"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 27 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnSmartObjectEvent,const FSmartObjectEventData &)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSmartObjectEvent,const FSmartObjectEventData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-746652"></a>

## FSmartObjectUserHandle::FSmartObjectUserHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 103 · prototype

```
FSmartObjectUserHandle::FSmartObjectUserHandle()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746653"></a>

## FSmartObjectUserHandle::IsValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 105 · function

```
bool FSmartObjectUserHandle::IsValid() const
```

AST · строки 105–108

```
107 Возвращает *this != Invalid
```

<a id="sym-746654"></a>

## FSmartObjectUserHandle::Invalidate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 110 · function

```
void FSmartObjectUserHandle::Invalidate()
```

AST · строки 110–113

```
112 Записывает в *this значение Invalid
```

<a id="sym-746655"></a>

## FSmartObjectUserHandle::operator ==

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 115 · function

```
bool FSmartObjectUserHandle::operator ==(const FSmartObjectUserHandle & Other) const
```

Результат определяет оператор == для левого операнда ID и правого операнда Other.ID.

AST · строки 115–118

```
117 Возвращает ID == Other.ID
```

<a id="sym-746656"></a>

## FSmartObjectUserHandle::operator !=

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 120 · function

```
bool FSmartObjectUserHandle::operator !=(const FSmartObjectUserHandle & Other) const
```

AST · строки 120–123

```
122 Возвращает !(*this == Other)
```

<a id="sym-746657"></a>

## LexToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 125 · function

```
FString LexToString(const FSmartObjectUserHandle & UserHandle)
```

Возвращает результат LexToString с аргументами UserHandle.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает LexToString(UserHandle.ID)
```

<a id="sym-746658"></a>

## FSmartObjectUserHandle::FSmartObjectUserHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 134 · function

```
FSmartObjectUserHandle::FSmartObjectUserHandle(const uint32 InID)
```

AST · строки 134–136

```
134 Инициализирует — : ID(InID)
135 Пустое тело функции.
```

<a id="sym-746659"></a>

## FSmartObjectHandle::FSmartObjectHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 155 · prototype

```
FSmartObjectHandle::FSmartObjectHandle()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746660"></a>

## FSmartObjectHandle::IsValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 161 · function

```
bool FSmartObjectHandle::IsValid() const
```

AST · строки 161–164

```
163 Возвращает *this != Invalid
```

<a id="sym-746661"></a>

## FSmartObjectHandle::Invalidate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 166 · function

```
void FSmartObjectHandle::Invalidate()
```

AST · строки 166–169

```
168 Записывает в *this значение Invalid
```

<a id="sym-746662"></a>

## LexToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 171 · function

```
FString LexToString(const FSmartObjectHandle Handle)
```

AST · строки 171–174

```
173 Возвращает *Handle.Guid.ToString(EGuidFormats::DigitsWithHyphensInBraces)
```

<a id="sym-746663"></a>

## FSmartObjectHandle::operator ==

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 176 · prototype

```
bool FSmartObjectHandle::operator ==(const FSmartObjectHandle & Other) const
```

Явное объявление · строки 176–176

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-746664"></a>

## FSmartObjectHandle::operator !=

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 177 · prototype

```
bool FSmartObjectHandle::operator !=(const FSmartObjectHandle & Other) const
```

Явное объявление · строки 177–177

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-746665"></a>

## FSmartObjectHandle::operator <

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 180 · function

```
bool FSmartObjectHandle::operator <(const FSmartObjectHandle & Other) const
```

Результат определяет оператор < для левого операнда Guid и правого операнда Other.Guid.

AST · строки 180–183

```
182 Возвращает Guid < Other.Guid
```

<a id="sym-746666"></a>

## GetTypeHash

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 185 · function

```
uint32 GetTypeHash(const FSmartObjectHandle Handle)
```

AST · строки 185–188

```
187 Возвращает CityHash32(reinterpret_cast<const char*>(&Handle.Guid), sizeof Handle.Guid)
```

<a id="sym-746667"></a>

## FSmartObjectHandle::FSmartObjectHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 194 · function

```
FSmartObjectHandle::FSmartObjectHandle(const FGuid InID)
```

AST · строки 194–196

```
194 Инициализирует — : Guid(InID)
195 Пустое тело функции.
```

<a id="sym-746668"></a>

## FSmartObjectSlotHandle::FSmartObjectSlotHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 217 · prototype

```
FSmartObjectSlotHandle::FSmartObjectSlotHandle()
```

Явное объявление · строки 217–217

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746669"></a>

## FSmartObjectSlotHandle::IsValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 223 · function

```
bool FSmartObjectSlotHandle::IsValid() const
```

Возвращает результат SmartObjectHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает SmartObjectHandle.IsValid()
```

<a id="sym-746670"></a>

## FSmartObjectSlotHandle::Invalidate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 228 · function

```
void FSmartObjectSlotHandle::Invalidate()
```

AST · строки 228–232

```
230 Записывает в SmartObjectHandle значение {}
231 Записывает в SlotIndex значение INDEX_NONE
```

<a id="sym-746671"></a>

## FSmartObjectSlotHandle::operator ==

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 234 · function

```
bool FSmartObjectSlotHandle::operator ==(const FSmartObjectSlotHandle Other) const
```

AST · строки 234–237

```
236 Возвращает SmartObjectHandle == Other.SmartObjectHandle && SlotIndex == Other.SlotIndex
```

<a id="sym-746672"></a>

## FSmartObjectSlotHandle::operator !=

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 239 · function

```
bool FSmartObjectSlotHandle::operator !=(const FSmartObjectSlotHandle Other) const
```

AST · строки 239–242

```
241 Возвращает !(*this == Other)
```

<a id="sym-746673"></a>

## FSmartObjectSlotHandle::operator <

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 245 · function

```
bool FSmartObjectSlotHandle::operator <(const FSmartObjectSlotHandle Other) const
```

AST · строки 245–252

```
247 Если (SmartObjectHandle == Other.SmartObjectHandle)
249   Возвращает SlotIndex < Other.SlotIndex
251 Возвращает SmartObjectHandle < Other.SmartObjectHandle
```

<a id="sym-746674"></a>

## GetTypeHash

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 254 · function

```
uint32 GetTypeHash(const FSmartObjectSlotHandle SlotHandle)
```

AST · строки 254–257

```
256 Возвращает HashCombineFast(GetTypeHash(SlotHandle.SmartObjectHandle), GetTypeHash(SlotHandle.SlotIndex))
```

<a id="sym-746675"></a>

## LexToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 259 · function

```
FString LexToString(const FSmartObjectSlotHandle SlotHandle)
```

AST · строки 259–262

```
261 Возвращает LexToString(SlotHandle.SmartObjectHandle) + TEXT(":") + LexToString(SlotHandle.SlotIndex)
```

<a id="sym-746676"></a>

## FSmartObjectSlotHandle::GetSmartObjectHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 264 · function

```
FSmartObjectHandle FSmartObjectSlotHandle::GetSmartObjectHandle() const
```

AST · строки 264–267

```
266 Возвращает SmartObjectHandle
```

<a id="sym-746677"></a>

## FSmartObjectSlotHandle::GetSlotIndex

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 269 · function

```
int32 FSmartObjectSlotHandle::GetSlotIndex() const
```

AST · строки 269–272

```
271 Возвращает SlotIndex
```

<a id="sym-746678"></a>

## FSmartObjectSlotHandle::FSmartObjectSlotHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 279 · function

```
FSmartObjectSlotHandle::FSmartObjectSlotHandle(const FSmartObjectHandle InSmartObjectHandle,const int32 SlotIndex)
```

AST · строки 279–283

```
280 Инициализирует — : SmartObjectHandle(InSmartObjectHandle) , SlotIndex(SlotIndex)
282 Пустое тело функции.
```

<a id="sym-746679"></a>

## FSmartObjectDefinitionData::~FSmartObjectDefinitionData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 300 · prototype

```
FSmartObjectDefinitionData::~FSmartObjectDefinitionData()
```

Явное объявление · строки 300–300

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746680"></a>

## USmartObjectSpacePartition::SetBounds

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 330 · function

```
void USmartObjectSpacePartition::SetBounds(const FBox & Bounds)
```

AST · строки 330–332

```
331 Пустое тело функции.
```

<a id="sym-746681"></a>

## USmartObjectSpacePartition::Add

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 334 · function

```
void USmartObjectSpacePartition::Add(const FSmartObjectHandle Handle,const FBox & Bounds,FInstancedStruct & OutHandle)
```

AST · строки 334–336

```
335 Пустое тело функции.
```

<a id="sym-746682"></a>

## USmartObjectSpacePartition::Remove

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 338 · function

```
void USmartObjectSpacePartition::Remove(const FSmartObjectHandle Handle,FStructView EntryData)
```

AST · строки 338–340

```
339 Пустое тело функции.
```

<a id="sym-746683"></a>

## USmartObjectSpacePartition::Find

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 342 · function

```
void USmartObjectSpacePartition::Find(const FBox & QueryBox,TArray<FSmartObjectHandle> & OutResults)
```

AST · строки 342–344

```
343 Пустое тело функции.
```

<a id="sym-746684"></a>

## USmartObjectSpacePartition::Draw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 347 · function

```
void USmartObjectSpacePartition::Draw(FDebugRenderSceneProxy * DebugProxy)
```

AST · строки 347–349

```
348 Пустое тело функции.
```

<a id="sym-746685"></a>

## FSmartObjectSlotIndex::FSmartObjectSlotIndex

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 362 · function

```
FSmartObjectSlotIndex::FSmartObjectSlotIndex(const int32 InSlotIndex=INDEX_NONE)
```

AST · строки 362–364

```
362 Инициализирует — : Index(InSlotIndex)
363 Пустое тело функции.
```

<a id="sym-746686"></a>

## FSmartObjectSlotIndex::IsValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 366 · function

```
bool FSmartObjectSlotIndex::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 366–369

```
368 Возвращает Index != INDEX_NONE
```

<a id="sym-746687"></a>

## FSmartObjectSlotIndex::Invalidate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 371 · function

```
void FSmartObjectSlotIndex::Invalidate()
```

Выполняет присваивание Index из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 371–374

```
373 Записывает в Index значение INDEX_NONE
```

<a id="sym-746688"></a>

## FSmartObjectSlotIndex::operator int32

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 376 · function

```
FSmartObjectSlotIndex::operator int32() const
```

Границы Ctags · строки 376–379

```
378 Возвращает Index
```

<a id="sym-746689"></a>

## FSmartObjectSlotIndex::operator ==

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 381 · function

```
bool FSmartObjectSlotIndex::operator ==(const FSmartObjectSlotIndex & Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 381–384

```
383 Возвращает Index == Other.Index
```

<a id="sym-746690"></a>

## LexToString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 386 · function

```
FString LexToString(const FSmartObjectSlotIndex & SlotIndex)
```

AST · строки 386–389

```
388 Возвращает FString::Printf(TEXT("[Slot:%d]"), SlotIndex.Index)
```

<a id="sym-746691"></a>

## FSmartObjectSlotReference::IsValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 407 · function

```
bool FSmartObjectSlotReference::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда InvalidValue.

AST · строки 407–410

```
409 Возвращает Index != InvalidValue
```

<a id="sym-746692"></a>

## FSmartObjectSlotReference::GetIndex

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 412 · function

```
int32 FSmartObjectSlotReference::GetIndex() const
```

AST · строки 412–415

```
414 Возвращает Index == InvalidValue ? INDEX_NONE : Index
```

<a id="sym-746693"></a>

## FSmartObjectSlotReference::SetIndex

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 417 · function

```
void FSmartObjectSlotReference::SetIndex(const int32 InIndex)
```

AST · строки 417–427

```
419 Если (InIndex >= 0 && InIndex < InvalidValue)
421   Записывает в Index значение (uint8)InIndex
423 Иначе
425   Записывает в Index значение InvalidValue
```

<a id="sym-746694"></a>

## FSmartObjectSlotReference::GetSlotID

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 430 · function

```
const FGuid & FSmartObjectSlotReference::GetSlotID() const
```

Границы Ctags · строки 430–433

```
432 Возвращает SlotID
```

<a id="sym-746695"></a>

## FSmartObjectTraceParams::FSmartObjectTraceParams

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 465 · prototype

```
FSmartObjectTraceParams::FSmartObjectTraceParams()
```

Явное объявление · строки 465–465

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746696"></a>

## FSmartObjectTraceParams::FSmartObjectTraceParams

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 467 · function

```
FSmartObjectTraceParams::FSmartObjectTraceParams(const ETraceTypeQuery InTraceChanel)
```

AST · строки 467–471

```
468 Инициализирует — : Type(ESmartObjectTraceType::ByChannel) , TraceChannel(InTraceChanel)
470 Пустое тело функции.
```

<a id="sym-746697"></a>

## FSmartObjectTraceParams::FSmartObjectTraceParams

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 473 · function

```
FSmartObjectTraceParams::FSmartObjectTraceParams(TConstArrayView<EObjectTypeQuery> InObjectTypes)
```

AST · строки 473–480

```
474 Инициализирует — : Type(ESmartObjectTraceType::ByObjectTypes)
476 Перебор — for (const EObjectTypeQuery ObjectType : InObjectTypes)
478   Вызывает ObjectTypes.Add(ObjectType)
```

<a id="sym-746698"></a>

## FSmartObjectTraceParams::FSmartObjectTraceParams

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 482 · function

```
FSmartObjectTraceParams::FSmartObjectTraceParams(const FCollisionProfileName InCollisionProfileName)
```

AST · строки 482–486

```
483 Инициализирует — : Type(ESmartObjectTraceType::ByProfile) , CollisionProfile(InCollisionProfileName)
485 Пустое тело функции.
```

<a id="sym-746699"></a>

## FSmartObjectUserCapsuleParams::FSmartObjectUserCapsuleParams

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 528 · prototype

```
FSmartObjectUserCapsuleParams::FSmartObjectUserCapsuleParams()
```

Явное объявление · строки 528–528

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746700"></a>

## FSmartObjectUserCapsuleParams::FSmartObjectUserCapsuleParams

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 529 · function

```
FSmartObjectUserCapsuleParams::FSmartObjectUserCapsuleParams(const float InRadius,const float InHeight,const float InStepHeight)
```

AST · строки 529–534

```
530 Инициализирует — : Radius(InRadius) , Height(InHeight) , StepHeight(InStepHeight)
533 Пустое тело функции.
```

<a id="sym-746701"></a>

## FSmartObjectUserCapsuleParams::IsValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 539 · function

```
bool FSmartObjectUserCapsuleParams::IsValid() const
```

AST · строки 539–542

```
541 Возвращает Radius > 0.f && Height > 0.f && StepHeight > 0.f
```

<a id="sym-746702"></a>

## FSmartObjectUserCapsuleParams::GetAsCollider

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 551 · prototype

```
FSmartObjectAnnotationCollider FSmartObjectUserCapsuleParams::GetAsCollider(const FVector & Location,const FQuat & Rotation) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745985)

Комментарий исходника

```
Returns the capsule as an annotation collider at specified world location and rotation.
The capsule is placed so that Z-axis of the rotation is considered up.
The values specified in the struct will be constrained to create valid collider (and thus can differ from the set values).
@param Location Location of the collider.
@param Rotation Rotation of the collider.
@return annotation collider representing the capsule.
```

<a id="sym-746703"></a>

## FSmartObjectSlotValidationParams::GetNavigationFilter

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 576 · function

```
TSubclassOf<UNavigationQueryFilter> FSmartObjectSlotValidationParams::GetNavigationFilter() const
```

AST · строки 576–579

```
578 Возвращает NavigationFilter
```

<a id="sym-746704"></a>

## FSmartObjectSlotValidationParams::GetSearchExtents

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 582 · function

```
FVector FSmartObjectSlotValidationParams::GetSearchExtents() const
```

AST · строки 582–585

```
584 Возвращает SearchExtents
```

<a id="sym-746705"></a>

## FSmartObjectSlotValidationParams::GetGroundTraceParameters

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 588 · function

```
const FSmartObjectTraceParams & FSmartObjectSlotValidationParams::GetGroundTraceParameters() const
```

Границы Ctags · строки 588–591

```
590 Возвращает GroundTraceParameters
```

<a id="sym-746706"></a>

## FSmartObjectSlotValidationParams::GetTransitionTraceParameters

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 594 · function

```
const FSmartObjectTraceParams & FSmartObjectSlotValidationParams::GetTransitionTraceParameters() const
```

Границы Ctags · строки 594–597

```
596 Возвращает TransitionTraceParameters
```

<a id="sym-746707"></a>

## FSmartObjectSlotValidationParams::GetUserCapsule

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 600 · function

```
const FSmartObjectUserCapsuleParams & FSmartObjectSlotValidationParams::GetUserCapsule() const
```

Границы Ctags · строки 600–603

```
602 Возвращает UserCapsule
```

<a id="sym-746708"></a>

## FSmartObjectSlotValidationParams::GetUserCapsule

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 609 · prototype

```
const FSmartObjectUserCapsuleParams & FSmartObjectSlotValidationParams::GetUserCapsule(const FSmartObjectUserCapsuleParams & NavigationCapsule) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745986)

Комментарий исходника

```
Selects between specified NavigationCapsule size and capsule size defined in the params based on bUseNavigationCapsuleSize.
@param NavigationCapsule Size of the navigation capsule.
@return reference to selected capsule.
```

<a id="sym-746709"></a>

## FSmartObjectSlotValidationParams::GetUserCapsuleForActor

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 617 · prototype

```
bool FSmartObjectSlotValidationParams::GetUserCapsuleForActor(const AActor & UserActor,FSmartObjectUserCapsuleParams & OutCapsule) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745987)

Комментарий исходника

```
Gets user capsule for a specified actor, if bUseNavigationCapsuleSize is specified uses INavAgentInterface to forward the values from navigation system.
The method can fail if the navigation capsule is requested, but we fail to get the navigation properties from the actor. 
@param UserActor Actor used to look up navigation settings from.
@param OutCapsule Dimensions of the user capsule.
@return true operation succeeds.
```

<a id="sym-746710"></a>

## FSmartObjectSlotValidationParams::GetPreviewUserCapsule

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 625 · prototype

```
bool FSmartObjectSlotValidationParams::GetPreviewUserCapsule(const UWorld & World,FSmartObjectUserCapsuleParams & OutCapsule) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745988)

Комментарий исходника

```
Gets default user capsule size used for preview when the user actor is now known.
The method can fail if the navigation capsule is requested, but we fail to get the navigation properties from the world.
@param World where to look for default navigation settings.
@param OutCapsule Dimensions of the user capsule.
@return true if operation succeeds.
```

<a id="sym-746711"></a>

## USmartObjectSlotValidationFilter::GetValidationParams

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 672 · function

```
const FSmartObjectSlotValidationParams & USmartObjectSlotValidationFilter::GetValidationParams(const ESmartObjectSlotNavigationLocationType LocationType) const
```

Границы Ctags · строки 672–675

```
674 Возвращает LocationType == ESmartObjectSlotNavigationLocationType::Entry ? GetEntryValidationParams() : GetExitValidationParams()
```

<a id="sym-746712"></a>

## USmartObjectSlotValidationFilter::GetEntryValidationParams

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 678 · function

```
const FSmartObjectSlotValidationParams & USmartObjectSlotValidationFilter::GetEntryValidationParams() const
```

Границы Ctags · строки 678–681

```
680 Возвращает EntryParameters
```

<a id="sym-746713"></a>

## USmartObjectSlotValidationFilter::GetExitValidationParams

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 684 · function

```
const FSmartObjectSlotValidationParams & USmartObjectSlotValidationFilter::GetExitValidationParams() const
```

Выбирает возвращаемое выражение по условию bUseEntryParametersForExit. При истинном условии вычисляется EntryParameters, при ложном — ExitParameters.

Границы Ctags · строки 684–687

```
686 Возвращает bUseEntryParametersForExit ? EntryParameters : ExitParameters
```

<a id="sym-746714"></a>

## FSmartObjectActorUserData::FSmartObjectActorUserData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 806 · prototype

```
FSmartObjectActorUserData::FSmartObjectActorUserData()
```

Явное объявление · строки 806–806

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746715"></a>

## FSmartObjectActorUserData::FSmartObjectActorUserData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 807 · prototype

```
FSmartObjectActorUserData::FSmartObjectActorUserData(const AActor * InUserActor)
```

[Разбор связанной реализации](symbols-0746.md#sym-745989)

<a id="sym-746716"></a>

## FSmartObjectActorOwnerData::FSmartObjectActorOwnerData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 822 · prototype

```
FSmartObjectActorOwnerData::FSmartObjectActorOwnerData()
```

Явное объявление · строки 822–822

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746717"></a>

## FSmartObjectActorOwnerData::FSmartObjectActorOwnerData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 823 · function

```
FSmartObjectActorOwnerData::FSmartObjectActorOwnerData(AActor * Actor)
```

AST · строки 823–825

```
823 Инициализирует — : Handle(Actor)
824 Пустое тело функции.
```

<a id="sym-746718"></a>

## FSmartObjectActorOwnerData::FSmartObjectActorOwnerData

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 826 · function

```
FSmartObjectActorOwnerData::FSmartObjectActorOwnerData(const FActorInstanceHandle & Handle)
```

AST · строки 826–828

```
826 Инициализирует — : Handle(Handle)
827 Пустое тело функции.
```

<a id="sym-746719"></a>

## FSmartObjectHandleFactory::CreateHandleFromGuid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 839 · function

```
FSmartObjectHandle FSmartObjectHandleFactory::CreateHandleFromGuid(const FGuid Guid)
```

Возвращает результат FSmartObjectHandle с аргументами Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–842

```
841 Возвращает FSmartObjectHandle(Guid)
```

<a id="sym-746720"></a>

## FSmartObjectHandleFactory::CreateHandleForDynamicObject

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 844 · function

```
FSmartObjectHandle FSmartObjectHandleFactory::CreateHandleForDynamicObject()
```

AST · строки 844–847

```
846 Возвращает FSmartObjectHandle(FGuid::NewGuid())
```

<a id="sym-746721"></a>

## FSmartObjectHandleFactory::CreateHandleFromComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 849 · function

```
FSmartObjectHandle FSmartObjectHandleFactory::CreateHandleFromComponent(const TNotNull<const USmartObjectComponent * > Component)
```

AST · строки 849–852

```
851 Возвращает FSmartObjectHandle(CreateHandleGuidFromComponent(Component))
```

<a id="sym-746722"></a>

## FSmartObjectHandleFactory::CreateHandleGuidFromComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 854 · prototype

```
FGuid FSmartObjectHandleFactory::CreateHandleGuidFromComponent(TNotNull<const USmartObjectComponent * > Component)
```

[Разбор связанной реализации](symbols-0746.md#sym-745990)

<a id="sym-746723"></a>

## FSmartObjectDefinitionDataHandle::FSmartObjectDefinitionDataHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 870 · prototype

```
FSmartObjectDefinitionDataHandle::FSmartObjectDefinitionDataHandle()
```

Явное объявление · строки 870–870

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-746724"></a>

## FSmartObjectDefinitionDataHandle::FSmartObjectDefinitionDataHandle

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 872 · function

```
FSmartObjectDefinitionDataHandle::FSmartObjectDefinitionDataHandle(const int32 InSlotIndex,const int32 InDataIndex=INDEX_NONE)
```

AST · строки 872–878

```
874 Вызывает check(InSlotIndex < InvalidIndex || InSlotIndex == INDEX_NONE)
875 Вызывает check(InDataIndex < InvalidIndex || InDataIndex == INDEX_NONE)
876 Записывает в SlotIndex значение InSlotIndex == INDEX_NONE ? InvalidIndex : (uint16)InSlotIndex
877 Записывает в DataIndex значение InDataIndex == INDEX_NONE ? InvalidIndex : (uint16)InDataIndex
```

<a id="sym-746725"></a>

## FSmartObjectDefinitionDataHandle::operator =

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 880 · function

```
FSmartObjectDefinitionDataHandle & FSmartObjectDefinitionDataHandle::operator =(const FSmartObjectDefinitionDataHandle & Other)
```

Границы Ctags · строки 880–885

```
882 Записывает в SlotIndex значение Other.SlotIndex
883 Записывает в DataIndex значение Other.DataIndex
884 Возвращает *this
```

<a id="sym-746726"></a>

## FSmartObjectDefinitionDataHandle::operator ==

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 887 · function

```
bool FSmartObjectDefinitionDataHandle::operator ==(const FSmartObjectDefinitionDataHandle & Other) const
```

AST · строки 887–890

```
889 Возвращает SlotIndex == Other.SlotIndex && DataIndex == Other.DataIndex
```

<a id="sym-746727"></a>

## FSmartObjectDefinitionDataHandle::operator !=

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 892 · function

```
bool FSmartObjectDefinitionDataHandle::operator !=(const FSmartObjectDefinitionDataHandle & Other) const
```

AST · строки 892–895

```
894 Возвращает !(*this == Other)
```

<a id="sym-746728"></a>

## FSmartObjectDefinitionDataHandle::IsSlotValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 897 · function

```
bool FSmartObjectDefinitionDataHandle::IsSlotValid() const
```

Результат определяет оператор != для левого операнда SlotIndex и правого операнда InvalidIndex.

AST · строки 897–900

```
899 Возвращает SlotIndex != InvalidIndex
```

<a id="sym-746729"></a>

## FSmartObjectDefinitionDataHandle::IsDataValid

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 902 · function

```
bool FSmartObjectDefinitionDataHandle::IsDataValid() const
```

Результат определяет оператор != для левого операнда DataIndex и правого операнда InvalidIndex.

AST · строки 902–905

```
904 Возвращает DataIndex != InvalidIndex
```

<a id="sym-746730"></a>

## FSmartObjectDefinitionDataHandle::IsRoot

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 907 · function

```
bool FSmartObjectDefinitionDataHandle::IsRoot() const
```

Результат определяет оператор == для левого операнда SlotIndex и правого операнда RootIndex.

AST · строки 907–910

```
909 Возвращает SlotIndex == RootIndex
```

<a id="sym-746731"></a>

## FSmartObjectDefinitionDataHandle::IsParameters

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 912 · function

```
bool FSmartObjectDefinitionDataHandle::IsParameters() const
```

Результат определяет оператор == для левого операнда SlotIndex и правого операнда ParametersIndex.

AST · строки 912–915

```
914 Возвращает SlotIndex == ParametersIndex
```

<a id="sym-746732"></a>

## FSmartObjectDefinitionDataHandle::GetSlotIndex

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 917 · function

```
int32 FSmartObjectDefinitionDataHandle::GetSlotIndex() const
```

AST · строки 917–920

```
919 Возвращает SlotIndex == InvalidIndex ? INDEX_NONE : SlotIndex
```

<a id="sym-746733"></a>

## FSmartObjectDefinitionDataHandle::GetDataIndex

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 922 · function

```
int32 FSmartObjectDefinitionDataHandle::GetDataIndex() const
```

AST · строки 922–925

```
924 Возвращает DataIndex == InvalidIndex ? INDEX_NONE : DataIndex
```

<a id="sym-746734"></a>

## FSmartObjectDefinitionDataHandle::GetIndex

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectTypes.h, строка 927 · function

```
int32 FSmartObjectDefinitionDataHandle::GetIndex() const
```

AST · строки 927–930

```
929 Возвращает (static_cast<uint32>(SlotIndex) << 16 | static_cast<uint32>(DataIndex))
```

<a id="sym-746735"></a>

## USmartObjectUserComponent::USmartObjectUserComponent

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectUserComponent.h, строка 23 · prototype

```
UE_API USmartObjectUserComponent::USmartObjectUserComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0746.md#sym-745991)

<a id="sym-746736"></a>

## USmartObjectUserComponent::GetValidationFilter

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectUserComponent.h, строка 26 · function

```
TSubclassOf<USmartObjectSlotValidationFilter> USmartObjectUserComponent::GetValidationFilter() const
```

AST · строки 26–29

```
28 Возвращает ValidationFilter
```

<a id="sym-746737"></a>

## FSmartObjectVisualizationContext::FSmartObjectVisualizationContext

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectVisualizationContext.h, строка 27 · prototype

```
UE_API FSmartObjectVisualizationContext::FSmartObjectVisualizationContext(const USmartObjectDefinition & InDefinition,const UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0746.md#sym-745992)

<a id="sym-746738"></a>

## FSmartObjectVisualizationContext::IsValidForDraw

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectVisualizationContext.h, строка 30 · prototype

```
UE_API bool FSmartObjectVisualizationContext::IsValidForDraw() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745993)

Комментарий исходника

```
@return true of the context is property set up for 2D drawing.
```

<a id="sym-746739"></a>

## FSmartObjectVisualizationContext::IsValidForDrawHUD

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectVisualizationContext.h, строка 33 · prototype

```
UE_API bool FSmartObjectVisualizationContext::IsValidForDrawHUD() const
```

[Разбор связанной реализации](symbols-0746.md#sym-745994)

Комментарий исходника

```
@return true of the context is property set up for HUD (2D) drawing.
```

<a id="sym-746740"></a>

## FSmartObjectVisualizationContext::DrawString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectVisualizationContext.h, строка 36 · prototype

```
UE_API void FSmartObjectVisualizationContext::DrawString(const float StartX,const float StartY,const TCHAR * Text,const FLinearColor & Color,const FLinearColor & ShadowColor=FLinearColor::Black) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745998)

Комментарий исходника

```
Draws string on canvas at specified canvas location.
```

<a id="sym-746741"></a>

## FSmartObjectVisualizationContext::DrawString

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectVisualizationContext.h, строка 39 · prototype

```
UE_API void FSmartObjectVisualizationContext::DrawString(const FVector & Location,const TCHAR * Text,const FLinearColor & Color,const FLinearColor & ShadowColor=FLinearColor::Black) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745999)

Комментарий исходника

```
Draws string on canvas centered at specified world location.
```

<a id="sym-746742"></a>

## FSmartObjectVisualizationContext::DrawArrow

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectVisualizationContext.h, строка 49 · prototype

```
UE_API void FSmartObjectVisualizationContext::DrawArrow(const FVector & Start,const FVector & End,const FLinearColor & Color,const float ArrowHeadLength=15.0f,const float EndLocationInset=0.0f,const uint8 DepthPriorityGroup=0,const float Thickness=1.0f,const float DepthBias=0.0f,bool bScreenSpace=false) const
```

[Разбор связанной реализации](symbols-0746.md#sym-746000)

Комментарий исходника

```
Draws arrow from Start to End.
@param Start arrow start location
@param End arrow end location
@param Color color of the arrow
@param ArrowHeadLength length of the arrow head
@param EndLocationInset how much the ends of the line are inset
```

<a id="sym-746743"></a>

## FSmartObjectVisualizationContext::Project

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectVisualizationContext.h, строка 52 · prototype

```
UE_API FVector2D FSmartObjectVisualizationContext::Project(const FVector & Location) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745995)

Комментарий исходника

```
Projects world location into canvas screen space.
```

<a id="sym-746744"></a>

## FSmartObjectVisualizationContext::IsLocationVisible

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectVisualizationContext.h, строка 55 · prototype

```
UE_API bool FSmartObjectVisualizationContext::IsLocationVisible(const FVector & Location) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745996)

Комментарий исходника

```
@return true of the location is in view frustum.
```

<a id="sym-746745"></a>

## FSmartObjectVisualizationContext::GetDistanceToCamera

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectVisualizationContext.h, строка 58 · prototype

```
UE_API FVector::FReal FSmartObjectVisualizationContext::GetDistanceToCamera(const FVector & Location) const
```

[Разбор связанной реализации](symbols-0746.md#sym-745997)

Комментарий исходника

```
@return distance from location in world space, to the camera.
```

<a id="sym-746746"></a>

## ISmartObjectsModule::Get

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectsModule.h, строка 21 · function

```
ISmartObjectsModule & ISmartObjectsModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<ISmartObjectsModule>("SmartObjectsModule")
```

<a id="sym-746747"></a>

## ISmartObjectsModule::IsAvailable

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/SmartObjectsModule.h, строка 31 · function

```
bool ISmartObjectsModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("SmartObjectsModule")
```

<a id="sym-746748"></a>

## FSmartObjectWorldConditionObjectTagQuery::GetDescription

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionObjectTagQuery.h, строка 31 · prototype

```
UE_API FText FSmartObjectWorldConditionObjectTagQuery::GetDescription() const
```

[Разбор связанной реализации](symbols-0747.md#sym-746005)

<a id="sym-746749"></a>

## FSmartObjectWorldConditionObjectTagQuery::GetRuntimeStateType

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionObjectTagQuery.h, строка 32 · function

```
TObjectPtr<const UStruct> * FSmartObjectWorldConditionObjectTagQuery::GetRuntimeStateType() const
```

AST · строки 32–36

```
34 Объявляет — static TObjectPtr<const UStruct> Ptr{FStateType::StaticStruct()};
35 Возвращает &Ptr
```

<a id="sym-746750"></a>

## FSmartObjectWorldConditionObjectTagQuery::Initialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionObjectTagQuery.h, строка 37 · prototype

```
UE_API bool FSmartObjectWorldConditionObjectTagQuery::Initialize(const UWorldConditionSchema & Schema)
```

[Разбор связанной реализации](symbols-0747.md#sym-746006)

<a id="sym-746751"></a>

## FSmartObjectWorldConditionObjectTagQuery::Activate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionObjectTagQuery.h, строка 38 · prototype

```
UE_API bool FSmartObjectWorldConditionObjectTagQuery::Activate(const FWorldConditionContext & Context) const
```

[Разбор связанной реализации](symbols-0747.md#sym-746007)

<a id="sym-746752"></a>

## FSmartObjectWorldConditionObjectTagQuery::IsTrue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionObjectTagQuery.h, строка 39 · prototype

```
UE_API FWorldConditionResult FSmartObjectWorldConditionObjectTagQuery::IsTrue(const FWorldConditionContext & Context) const
```

[Разбор связанной реализации](symbols-0747.md#sym-746009)

<a id="sym-746753"></a>

## FSmartObjectWorldConditionObjectTagQuery::Deactivate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionObjectTagQuery.h, строка 40 · prototype

```
UE_API void FSmartObjectWorldConditionObjectTagQuery::Deactivate(const FWorldConditionContext & Context) const
```

[Разбор связанной реализации](symbols-0747.md#sym-746010)

<a id="sym-746754"></a>

## USmartObjectWorldConditionSchema::USmartObjectWorldConditionSchema

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionSchema.h, строка 18 · prototype

```
UE_API USmartObjectWorldConditionSchema::USmartObjectWorldConditionSchema(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0747.md#sym-746011)

<a id="sym-746755"></a>

## USmartObjectWorldConditionSchema::GetUserActorRef

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionSchema.h, строка 21 · function

```
FWorldConditionContextDataRef USmartObjectWorldConditionSchema::GetUserActorRef() const
```

AST · строки 21–21

```
21 Возвращает UserActorRef
```

<a id="sym-746756"></a>

## USmartObjectWorldConditionSchema::GetSmartObjectActorRef

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionSchema.h, строка 24 · function

```
FWorldConditionContextDataRef USmartObjectWorldConditionSchema::GetSmartObjectActorRef() const
```

AST · строки 24–24

```
24 Возвращает SmartObjectActorRef
```

<a id="sym-746757"></a>

## USmartObjectWorldConditionSchema::GetSmartObjectHandleRef

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionSchema.h, строка 27 · function

```
FWorldConditionContextDataRef USmartObjectWorldConditionSchema::GetSmartObjectHandleRef() const
```

AST · строки 27–27

```
27 Возвращает SmartObjectHandleRef
```

<a id="sym-746758"></a>

## USmartObjectWorldConditionSchema::GetSlotHandleRef

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionSchema.h, строка 30 · function

```
FWorldConditionContextDataRef USmartObjectWorldConditionSchema::GetSlotHandleRef() const
```

AST · строки 30–30

```
30 Возвращает SlotHandleRef
```

<a id="sym-746759"></a>

## USmartObjectWorldConditionSchema::GetSubsystemRef

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionSchema.h, строка 33 · function

```
FWorldConditionContextDataRef USmartObjectWorldConditionSchema::GetSubsystemRef() const
```

AST · строки 33–33

```
33 Возвращает SubsystemRef
```

<a id="sym-746760"></a>

## USmartObjectWorldConditionSchema::IsStructAllowed

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionSchema.h, строка 37 · prototype

```
UE_API bool USmartObjectWorldConditionSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

[Разбор связанной реализации](symbols-0747.md#sym-746012)

<a id="sym-746761"></a>

## FSmartObjectWorldConditionSlotTagQuery::GetDescription

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionSlotTagQuery.h, строка 33 · prototype

```
UE_API FText FSmartObjectWorldConditionSlotTagQuery::GetDescription() const
```

[Разбор связанной реализации](symbols-0747.md#sym-746013)

<a id="sym-746762"></a>

## FSmartObjectWorldConditionSlotTagQuery::GetRuntimeStateType

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionSlotTagQuery.h, строка 34 · function

```
TObjectPtr<const UStruct> * FSmartObjectWorldConditionSlotTagQuery::GetRuntimeStateType() const
```

AST · строки 34–38

```
36 Объявляет — static TObjectPtr<const UStruct> Ptr{FStateType::StaticStruct()};
37 Возвращает &Ptr
```

<a id="sym-746763"></a>

## FSmartObjectWorldConditionSlotTagQuery::Initialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionSlotTagQuery.h, строка 39 · prototype

```
UE_API bool FSmartObjectWorldConditionSlotTagQuery::Initialize(const UWorldConditionSchema & Schema)
```

[Разбор связанной реализации](symbols-0747.md#sym-746014)

<a id="sym-746764"></a>

## FSmartObjectWorldConditionSlotTagQuery::Activate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionSlotTagQuery.h, строка 40 · prototype

```
UE_API bool FSmartObjectWorldConditionSlotTagQuery::Activate(const FWorldConditionContext & Context) const
```

[Разбор связанной реализации](symbols-0747.md#sym-746015)

<a id="sym-746765"></a>

## FSmartObjectWorldConditionSlotTagQuery::IsTrue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionSlotTagQuery.h, строка 41 · prototype

```
UE_API FWorldConditionResult FSmartObjectWorldConditionSlotTagQuery::IsTrue(const FWorldConditionContext & Context) const
```

[Разбор связанной реализации](symbols-0747.md#sym-746017)

<a id="sym-746766"></a>

## FSmartObjectWorldConditionSlotTagQuery::Deactivate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/SmartObjectWorldConditionSlotTagQuery.h, строка 42 · prototype

```
UE_API void FSmartObjectWorldConditionSlotTagQuery::Deactivate(const FWorldConditionContext & Context) const
```

[Разбор связанной реализации](symbols-0747.md#sym-746018)

<a id="sym-746767"></a>

## FWorldCondition_SmartObjectActorTagQuery::GetDescription

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/WorldCondition_SmartObjectActorTagQuery.h, строка 30 · prototype

```
UE_API FText FWorldCondition_SmartObjectActorTagQuery::GetDescription() const
```

[Разбор связанной реализации](symbols-0747.md#sym-746019)

<a id="sym-746768"></a>

## FWorldCondition_SmartObjectActorTagQuery::GetRuntimeStateType

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/WorldCondition_SmartObjectActorTagQuery.h, строка 32 · function

```
TObjectPtr<const UStruct> * FWorldCondition_SmartObjectActorTagQuery::GetRuntimeStateType() const
```

AST · строки 32–36

```
34 Объявляет — static TObjectPtr<const UStruct> Ptr{FStateType::StaticStruct()};
35 Возвращает &Ptr
```

<a id="sym-746769"></a>

## FWorldCondition_SmartObjectActorTagQuery::Initialize

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/WorldCondition_SmartObjectActorTagQuery.h, строка 37 · prototype

```
UE_API bool FWorldCondition_SmartObjectActorTagQuery::Initialize(const UWorldConditionSchema & Schema)
```

[Разбор связанной реализации](symbols-0747.md#sym-746020)

<a id="sym-746770"></a>

## FWorldCondition_SmartObjectActorTagQuery::Activate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/WorldCondition_SmartObjectActorTagQuery.h, строка 38 · prototype

```
UE_API bool FWorldCondition_SmartObjectActorTagQuery::Activate(const FWorldConditionContext & Context) const
```

[Разбор связанной реализации](symbols-0747.md#sym-746021)

<a id="sym-746771"></a>

## FWorldCondition_SmartObjectActorTagQuery::IsTrue

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/WorldCondition_SmartObjectActorTagQuery.h, строка 39 · prototype

```
UE_API FWorldConditionResult FWorldCondition_SmartObjectActorTagQuery::IsTrue(const FWorldConditionContext & Context) const
```

[Разбор связанной реализации](symbols-0747.md#sym-746023)

<a id="sym-746772"></a>

## FWorldCondition_SmartObjectActorTagQuery::Deactivate

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/Public/WorldConditions/WorldCondition_SmartObjectActorTagQuery.h, строка 40 · prototype

```
UE_API void FWorldCondition_SmartObjectActorTagQuery::Deactivate(const FWorldConditionContext & Context) const
```

[Разбор связанной реализации](symbols-0747.md#sym-746024)

<a id="sym-746773"></a>

## USmartObjectTestSubsystem::USmartObjectTestSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectTestTypes.cpp, строка 11 · function

```
USmartObjectTestSubsystem::USmartObjectTestSubsystem(const FObjectInitializer & ObjectInitializer)
```

Выполняет присваивание bAutoInitializeEditorInstances из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–15

```
14 Записывает в bAutoInitializeEditorInstances значение false
```

<a id="sym-746774"></a>

## USmartObjectTestSubsystem::RebuildAndInitializeForTesting

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectTestTypes.cpp, строка 17 · function

```
void USmartObjectTestSubsystem::RebuildAndInitializeForTesting()
```

AST · строки 17–24

```
19 Объявляет — UWorld& World = GetWorldRef();
21 Вызывает OnWorldComponentsUpdated(World)
23 Вызывает InitializeRuntime()
```

<a id="sym-746775"></a>

## ASmartObjectTestCollection::RegisterWithSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectTestTypes.cpp, строка 29 · function

```
bool ASmartObjectTestCollection::RegisterWithSubsystem(const FString & Context)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–32

```
31 Возвращает false
```

<a id="sym-746776"></a>

## ASmartObjectTestCollection::UnregisterWithSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectTestTypes.cpp, строка 34 · function

```
bool ASmartObjectTestCollection::UnregisterWithSubsystem(const FString & Context)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–37

```
36 Возвращает false
```

<a id="sym-746777"></a>

## FSmartObjectTest::FNativeGameplayTags::AddTags

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 25 · function

```
void FSmartObjectTest::FNativeGameplayTags::AddTags()
```

AST · строки 25–31

```
27 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
28 Записывает в TestTag1 значение Manager.AddNativeGameplayTag(TEXT("Test.SmartObject.Tag1"))
29 Записывает в TestTag2 значение Manager.AddNativeGameplayTag(TEXT("Test.SmartObject.Tag2"))
30 Записывает в TestTag3 значение Manager.AddNativeGameplayTag(TEXT("Test.SmartObject.Tag3"))
```

<a id="sym-746778"></a>

## FSmartObjectTest::FNativeGameplayTags::Get

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 33 · function

```
const FNativeGameplayTags & FSmartObjectTest::FNativeGameplayTags::Get()
```

Границы Ctags · строки 33–36

```
35 Возвращает StaticInstance
```

<a id="sym-746779"></a>

## FSmartObjectTest::FSmartObjectTestBase::SetupDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 52 · function

```
bool FSmartObjectTest::FSmartObjectTestBase::SetupDefinition()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-746780"></a>

## FSmartObjectTest::FSmartObjectTestBase::SetUp

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 54 · function

```
bool FSmartObjectTest::FSmartObjectTestBase::SetUp()
```

AST · строки 54–118

```
56 Объявляет — UWorld* World = FAITestHelpers::GetWorld();
58 Записывает в Subsystem значение NewAutoDestroyObject<USmartObjectTestSubsystem>(World)
59 Если (Subsystem == nullptr)
61   Возвращает false
65 Записывает в Definition значение NewAutoDestroyObject<USmartObjectDefinition>()
68 Вызывает Definition->SetActivityTags(FGameplayTagContainer(FNativeGameplayTags::Get().TestTag1))
70 Объявляет — FSmartObjectSlotDefinition& FirstSlot = Definition->DebugAddSlot();
71 Объявляет — FSmartObjectSlotDefinition& SecondSlot = Definition->DebugAddSlot();
72 Объявляет — FSmartObjectSlotDefinition& ThirdSlot = Definition->DebugAddSlot();
75 Вызывает FirstSlot.BehaviorDefinitions.Add(NewAutoDestroyObject<USmartObjectTestBehaviorDefinition>())
76 Вызывает SecondSlot.BehaviorDefinitions.Add(NewAutoDestroyObject<USmartObjectTestBehaviorDefinition>())
77 Вызывает ThirdSlot.BehaviorDefinitions.Add(NewAutoDestroyObject<USmartObjectTestBehaviorDefinition>())
80 Объявляет — FSmartObjectSlotTestDefinitionData DefinitionData;
81 Записывает в DefinitionData.SomeSharedFloat значение 123.456f
83 Вызывает FirstSlot.DefinitionData.Add(FSmartObjectDefinitionDataProxy::Make(DefinitionData))
84 Вызывает SecondSlot.DefinitionData.Add(FSmartObjectDefinitionDataProxy::Make(DefinitionData))
85 Вызывает ThirdSlot.DefinitionData.Add(FSmartObjectDefinitionDataProxy::Make(DefinitionData))
88 Записывает в TestFilter.BehaviorDefinitionClasses значение { USmartObjectTestBehaviorDefinition::StaticClass() }
91 Объявляет — const bool DefinitionSetUp = SetupDefinition();
92 Если (!DefinitionSetUp)
94   Возвращает false
98 Записывает в SOList значение { NewAutoDestroyObject<USmartObjectComponent>(World), NewAutoDestroyObject<USmartObjectComponent>(World) }
105 Перебор — for (USmartObjectComponent* SO : SOList)
107   Если (SO != nullptr)
109     Вызывает SO->SetDefinition(Definition)
110     Вызывает Subsystem->RegisterSmartObject(SO)
111     Обновляет NumCreatedSlots операцией += с Definition->GetSlots().Num()
115 Вызывает Subsystem->RebuildAndInitializeForTesting()
117 Возвращает true
```

<a id="sym-746781"></a>

## FSmartObjectTest::FSmartObjectTestBase::TearDown

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 120 · function

```
void FSmartObjectTest::FSmartObjectTestBase::TearDown()
```

AST · строки 120–140

```
122 Если (Subsystem != nullptr)
124   Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
126     Вызывает Subsystem->DebugCleanupRuntime()
130   Перебор — for (USmartObjectComponent* SO : SOList)
132     Если (SO != nullptr)
134       Вызывает Subsystem->UnregisterSmartObject(SO)
139 Вызывает FAITestBase::TearDown()
```

<a id="sym-746782"></a>

## FSmartObjectTest::FFindSmartObject::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 145 · function

```
bool FSmartObjectTest::FFindSmartObject::InstantTest()
```

AST · строки 145–154

```
147 Объявляет — const FSmartObjectRequest Request(FSmartObjectTest::QueryBounds, TestFilter);
150 Объявляет — const FSmartObjectRequestResult FindResult = Subsystem->FindSmartObject(Request);
151 Вызывает AITEST_TRUE("Result.IsValid()", FindResult.IsValid())
152 Вызывает AITEST_TRUE("Result.SmartObjectHandle.IsValid()", FindResult.SmartObjectHandle.IsValid())
153 Возвращает true
```

<a id="sym-746783"></a>

## FSmartObjectTest::FFindMultipleSmartObjects::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 160 · function

```
bool FSmartObjectTest::FFindMultipleSmartObjects::InstantTest()
```

AST · строки 160–169

```
162 Объявляет — const FSmartObjectRequest Request(FSmartObjectTest::QueryBounds, TestFilter);
165 Объявляет — TArray<FSmartObjectRequestResult> Results;
166 Вызывает Subsystem->FindSmartObjects(Request, Results)
167 Вызывает AITEST_EQUAL("Results.Num()", Results.Num(), NumCreatedSlots)
168 Возвращает true
```

<a id="sym-746784"></a>

## FSmartObjectTest::FClaimAndReleaseSmartObject::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 175 · function

```
bool FSmartObjectTest::FClaimAndReleaseSmartObject::InstantTest()
```

AST · строки 175–207

```
177 Объявляет — const FSmartObjectRequest Request(FSmartObjectTest::QueryBounds, TestFilter);
180 Объявляет — const FSmartObjectRequestResult FirstFindResult = Subsystem->FindSmartObject(Request);
181 Вызывает AITEST_TRUE("Result.IsValid()", FirstFindResult.IsValid())
182 Вызывает AITEST_TRUE("Result.SmartObjectHandle.IsValid()", FirstFindResult.SmartObjectHandle.IsValid())
185 Объявляет — TArray<FSmartObjectSlotHandle> ResultsBeforeClaim;
186 Вызывает Subsystem->FindSlots(FirstFindResult.SmartObjectHandle, TestFilter, ResultsBeforeClaim)
189 Объявляет — const FSmartObjectClaimHandle ClaimHandle = Subsystem->MarkSlotAsClaimed(FirstFindResult.SlotHandle, ESmartObjectClaimPriority::Normal);
190 Вызывает AITEST_TRUE("ClaimHandle.IsValid()", ClaimHandle.IsValid())
193 Объявляет — TArray<FSmartObjectSlotHandle> ResultsAfterClaim;
194 Вызывает Subsystem->FindSlots(FirstFindResult.SmartObjectHandle, TestFilter, ResultsAfterClaim)
195 Вызывает AITEST_NOT_EQUAL("Number of available slots before and after a claim", ResultsBeforeClaim.Num(), ResultsAfterClaim.Num())
198 Объявляет — const bool bSuccess = Subsystem->MarkSlotAsFree(ClaimHandle);
199 Вызывает AITEST_TRUE("Release() return status", bSuccess)
202 Объявляет — TArray<FSmartObjectSlotHandle> ResultsAfterRelease;
203 Вызывает Subsystem->FindSlots(FirstFindResult.SmartObjectHandle, TestFilter, ResultsAfterRelease)
204 Вызывает AITEST_EQUAL("Number of available slots before claiming and after releasing", ResultsBeforeClaim.Num(), ResultsAfterRelease.Num())
206 Возвращает true
```

<a id="sym-746785"></a>

## FSmartObjectTest::FFindAfterClaimSmartObject::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 213 · function

```
bool FSmartObjectTest::FFindAfterClaimSmartObject::InstantTest()
```

AST · строки 213–234

```
215 Объявляет — const FSmartObjectRequest Request(FSmartObjectTest::QueryBounds, TestFilter);
218 Объявляет — const FSmartObjectRequestResult FirstFindResult = Subsystem->FindSmartObject(Request);
219 Вызывает AITEST_TRUE("Result.IsValid()", FirstFindResult.IsValid())
220 Вызывает AITEST_TRUE("Result.SmartObjectHandle.IsValid()", FirstFindResult.SmartObjectHandle.IsValid())
223 Объявляет — const FSmartObjectClaimHandle FirstClaimHandle = Subsystem->MarkSlotAsClaimed(FirstFindResult.SlotHandle, ESmartObjectClaimPriority::Normal);
224 Вызывает AITEST_TRUE("ClaimHandle.IsValid() after first find result", FirstClaimHandle.IsValid())
227 Объявляет — const FSmartObjectRequestResult SecondFindResult = Subsystem->FindSmartObject(Request);
228 Вызывает AITEST_TRUE("Result.IsValid()", SecondFindResult.IsValid())
229 Вызывает AITEST_TRUE("Result.SmartObjectHandle.IsValid()", SecondFindResult.SmartObjectHandle.IsValid())
230 Вызывает AITEST_TRUE("Result.SlotHandle.IsValid()", SecondFindResult.SlotHandle.IsValid())
231 Вызывает AITEST_NOT_EQUAL("Result is expected to point to a different slot since first slot was claimed", FirstFindResult.SlotHandle, SecondFindResult.SlotHandle)
233 Возвращает true
```

<a id="sym-746786"></a>

## FSmartObjectTest::FDoubleClaimSmartObject::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 240 · function

```
bool FSmartObjectTest::FDoubleClaimSmartObject::InstantTest()
```

AST · строки 240–258

```
242 Объявляет — const FSmartObjectRequest Request(FSmartObjectTest::QueryBounds, TestFilter);
245 Объявляет — const FSmartObjectRequestResult PreClaimResult = Subsystem->FindSmartObject(Request);
246 Вызывает AITEST_TRUE("Result.IsValid()", PreClaimResult.IsValid())
247 Вызывает AITEST_TRUE("Result.SmartObjectHandle.IsValid()", PreClaimResult.SmartObjectHandle.IsValid())
250 Объявляет — const FSmartObjectClaimHandle FirstHdl = Subsystem->MarkSlotAsClaimed(PreClaimResult.SlotHandle, ESmartObjectClaimPriority::Normal);
251 Вызывает AITEST_TRUE("ClaimHandle.IsValid() after first claim", FirstHdl.IsValid())
254 Объявляет — const FSmartObjectClaimHandle SecondHdl = Subsystem->MarkSlotAsClaimed(PreClaimResult.SlotHandle, ESmartObjectClaimPriority::Normal);
255 Вызывает AITEST_FALSE("ClaimHandle.IsValid() after second claim", SecondHdl.IsValid())
257 Возвращает true
```

<a id="sym-746787"></a>

## FSmartObjectTest::FOverrideClaimSmartObject::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 264 · function

```
bool FSmartObjectTest::FOverrideClaimSmartObject::InstantTest()
```

AST · строки 264–287

```
266 Объявляет — FSmartObjectRequest Request(FSmartObjectTest::QueryBounds, TestFilter);
267 Объявляет — TArray<FSmartObjectRequestResult> PostClaimResults;
270 Объявляет — const FSmartObjectRequestResult PreClaimResult = Subsystem->FindSmartObject(Request);
271 Вызывает AITEST_TRUE("Result.IsValid()", PreClaimResult.IsValid())
272 Вызывает AITEST_TRUE("Result.SmartObjectHandle.IsValid()", PreClaimResult.SmartObjectHandle.IsValid())
275 Объявляет — const FSmartObjectClaimHandle FirstHandle = Subsystem->MarkSlotAsClaimed(PreClaimResult.SlotHandle, ESmartObjectClaimPriority::Normal);
276 Вызывает AITEST_TRUE("FirstHandle.IsValid() after first claim", FirstHandle.IsValid())
279 Объявляет — const FSmartObjectClaimHandle SecondHandle = Subsystem->MarkSlotAsClaimed(PreClaimResult.SlotHandle, ESmartObjectClaimPriority::Low);
280 Вызывает AITEST_FALSE("SecondHandle.IsValid() after second claim", SecondHandle.IsValid())
283 Объявляет — const FSmartObjectClaimHandle ThirdHandle = Subsystem->MarkSlotAsClaimed(PreClaimResult.SlotHandle, ESmartObjectClaimPriority::High);
284 Вызывает AITEST_TRUE("ThirdHandle.IsValid() after third claim", ThirdHandle.IsValid())
286 Возвращает true
```

<a id="sym-746788"></a>

## FSmartObjectTest::FFindClaimPrioritySmartObject::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 294 · function

```
bool FSmartObjectTest::FFindClaimPrioritySmartObject::InstantTest()
```

AST · строки 294–323

```
296 Объявляет — FSmartObjectRequest Request(FSmartObjectTest::QueryBounds, TestFilter);
297 Объявляет — TArray<FSmartObjectRequestResult> PostClaimResults;
300 Объявляет — const FSmartObjectRequestResult PreClaimResult = Subsystem->FindSmartObject(Request);
301 Вызывает AITEST_TRUE("Result.IsValid()", PreClaimResult.IsValid())
302 Вызывает AITEST_TRUE("Result.SmartObjectHandle.IsValid()", PreClaimResult.SmartObjectHandle.IsValid())
305 Объявляет — const FSmartObjectClaimHandle FirstHdl = Subsystem->MarkSlotAsClaimed(PreClaimResult.SlotHandle, ESmartObjectClaimPriority::Normal);
306 Вызывает AITEST_TRUE("ClaimHandle.IsValid() after first claim", FirstHdl.IsValid())
309 Записывает в Request.Filter.ClaimPriority значение ESmartObjectClaimPriority::Normal
310 Вызывает PostClaimResults.Reset()
311 Вызывает Subsystem->FindSmartObjects(Request, PostClaimResults)
312 Объявляет — const bool bContainsClaimedNormal = PostClaimResults.Contains(PreClaimResult);
313 Вызывает AITEST_FALSE("bContainsClaimed", bContainsClaimedNormal)
316 Записывает в Request.Filter.ClaimPriority значение ESmartObjectClaimPriority::High
317 Вызывает PostClaimResults.Reset()
318 Вызывает Subsystem->FindSmartObjects(Request, PostClaimResults)
319 Объявляет — const bool bContainsClaimedHigh = PostClaimResults.Contains(PreClaimResult);
320 Вызывает AITEST_TRUE("bContainsClaimed", bContainsClaimedHigh)
322 Возвращает true
```

<a id="sym-746789"></a>

## FSmartObjectTest::FUseAndReleaseSmartObject::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 329 · function

```
bool FSmartObjectTest::FUseAndReleaseSmartObject::InstantTest()
```

AST · строки 329–351

```
331 Объявляет — const FSmartObjectRequest Request(FSmartObjectTest::QueryBounds, TestFilter);
334 Объявляет — const FSmartObjectRequestResult PreClaimResult = Subsystem->FindSmartObject(Request);
335 Вызывает AITEST_TRUE("Result.IsValid()", PreClaimResult.IsValid())
336 Вызывает AITEST_TRUE("Result.SmartObjectHandle.IsValid()", PreClaimResult.SmartObjectHandle.IsValid())
339 Объявляет — const FSmartObjectClaimHandle Hdl = Subsystem->MarkSlotAsClaimed(PreClaimResult.SlotHandle, ESmartObjectClaimPriority::Normal);
340 Вызывает AITEST_TRUE("ClaimHandle.IsValid()", Hdl.IsValid())
343 Объявляет — const USmartObjectBehaviorDefinition* BehaviorDefinition = Subsystem->MarkSlotAsOccupied<USmartObjectBehaviorDefinition>(Hdl);
344 Вызывает AITEST_NOT_NULL("Behavior definition pointer", BehaviorDefinition)
347 Объявляет — const bool bSuccess = Subsystem->MarkSlotAsFree(Hdl);
348 Вызывает AITEST_TRUE("Release() return status", bSuccess)
350 Возвращает true
```

<a id="sym-746790"></a>

## FSmartObjectTest::FFindAfterUseSmartObject::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 357 · function

```
bool FSmartObjectTest::FFindAfterUseSmartObject::InstantTest()
```

AST · строки 357–389

```
359 Объявляет — const FSmartObjectRequest Request(FSmartObjectTest::QueryBounds, TestFilter);
361 Объявляет — constexpr uint32 ExpectedNumRegisteredObjects = 2;
362 Вызывает AITEST_EQUAL("Number of registered smart objects", SOList.Num(), ExpectedNumRegisteredObjects)
365 Объявляет — const FSmartObjectRequestResult FirstFindResult = Subsystem->FindSmartObject(Request);
366 Вызывает AITEST_TRUE("Result.IsValid()", FirstFindResult.IsValid())
367 Вызывает AITEST_TRUE("Result.SmartObjectHandle.IsValid()", FirstFindResult.SmartObjectHandle.IsValid())
370 Объявляет — const FSmartObjectClaimHandle FirstClaimHandle = Subsystem->MarkSlotAsClaimed(FirstFindResult.SlotHandle, ESmartObjectClaimPriority::Normal);
371 Вызывает AITEST_TRUE("ClaimHandle.IsValid() after first claim", FirstClaimHandle.IsValid())
372 Объявляет — const USmartObjectBehaviorDefinition* FirstDefinition = Subsystem->MarkSlotAsOccupied<USmartObjectBehaviorDefinition>(FirstClaimHandle);
373 Вызывает AITEST_NOT_NULL("Behavior definition pointer", FirstDefinition)
376 Объявляет — const FSmartObjectRequestResult SecondFindResult = Subsystem->FindSmartObject(Request);
377 Вызывает AITEST_TRUE("Result.IsValid()", SecondFindResult.IsValid())
378 Вызывает AITEST_TRUE("Result.SmartObjectHandle.IsValid()", SecondFindResult.SmartObjectHandle.IsValid())
379 Вызывает AITEST_TRUE("Result.SlotHandle.IsValid()", SecondFindResult.SlotHandle.IsValid())
380 Вызывает AITEST_NOT_EQUAL("Result is expected to point to a different slot since first slot was claimed", FirstFindResult.SlotHandle, SecondFindResult.SlotHandle)
383 Объявляет — const FSmartObjectClaimHandle SecondClaimHandle = Subsystem->MarkSlotAsClaimed(SecondFindResult.SlotHandle, ESmartObjectClaimPriority::Normal);
384 Вызывает AITEST_TRUE("ClaimHandle.IsValid() after second claim", SecondClaimHandle.IsValid())
385 Объявляет — const USmartObjectBehaviorDefinition* SecondDefinition = Subsystem->MarkSlotAsOccupied<USmartObjectBehaviorDefinition>(SecondClaimHandle);
386 Вызывает AITEST_NOT_NULL("Behavior definition pointer", SecondDefinition)
388 Возвращает true
```

<a id="sym-746791"></a>

## FSmartObjectTest::FSlotCustomData::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 395 · function

```
bool FSmartObjectTest::FSlotCustomData::InstantTest()
```

AST · строки 395–448

```
397 Объявляет — const FSmartObjectRequest Request(FSmartObjectTest::QueryBounds, TestFilter);
400 Объявляет — const FSmartObjectRequestResult FindResult = Subsystem->FindSmartObject(Request);
401 Вызывает AITEST_TRUE("Result.IsValid()", FindResult.IsValid())
402 Вызывает AITEST_TRUE("Result.SmartObjectHandle.IsValid()", FindResult.SmartObjectHandle.IsValid())
403 Вызывает AITEST_TRUE("Result.SlotHandle.IsValid()", FindResult.SlotHandle.IsValid())
405 Объявляет — FSmartObjectSlotHandle SlotHandleInView;
406 Объявляет — const FSmartObjectSlotTestDefinitionData* DefinitionData = nullptr;
407 Объявляет — const FSmartObjectSlotTestRuntimeData* RuntimeData = nullptr;
409 Объявляет — const bool bSlotViewValid = Subsystem->ReadSlotData(FindResult.SlotHandle , [&SlotHandleInView, &DefinitionData, &RuntimeData](FConstSmartObjectSlotView SlotView) { SlotHandleInView = SlotView.GetSlotHandle(); DefinitionData = SlotView.GetDefinitionDataPtr<FSmartObjectSlotTestDefinitionData>(); RuntimeData = SlotView.GetStateDataPtr<FSmartObjectSlotTestRuntimeData>(); });
416 Вызывает AITEST_TRUE("SlotView.IsValid()", bSlotViewValid)
417 Вызывает AITEST_TRUE("SlotView.SlotHandle.IsValid()", SlotHandleInView.IsValid())
418 Вызывает AITEST_NOT_NULL("Data definition pointer (for cooldown)", DefinitionData)
419 Вызывает AITEST_NULL("Runtime data pointer", RuntimeData)
422 Объявляет — const FSmartObjectClaimHandle ClaimHandle = Subsystem->MarkSlotAsClaimed(FindResult.SlotHandle, ESmartObjectClaimPriority::Normal);
423 Вызывает AITEST_TRUE("ClaimHandle.IsValid() after first claim", ClaimHandle.IsValid())
426 Объявляет — FSmartObjectSlotTestRuntimeData NewRuntimeData;
427 Объявляет — constexpr float SomeFloatConstant = 654.321f;
428 Записывает в NewRuntimeData.SomePerInstanceSharedFloat значение SomeFloatConstant
429 Вызывает Subsystem->AddSlotData(ClaimHandle, FConstStructView::Make(NewRuntimeData))
432 Объявляет — bool bDataFound = false;
433 Объявляет — FSmartObjectSlotTestRuntimeData OutRuntimeDataAfter;
434 Вызывает Subsystem->ReadSlotData(ClaimHandle.SlotHandle , [&OutRuntimeDataAfter, &bDataFound](const FConstSmartObjectSlotView SlotView) { if (const FSmartObjectSlotTestRuntimeData* Data = SlotView.GetStateDataPtr<FSmartObjectSlotTestRuntimeData>()) { OutRuntimeDataAfter = *Data; bDataFound = true; } })
444 Вызывает AITEST_TRUE("Runtime data found", bDataFound)
445 Вызывает AITEST_EQUAL("Runtime data float from SlotView", OutRuntimeDataAfter.SomePerInstanceSharedFloat, SomeFloatConstant)
447 Возвращает true
```

<a id="sym-746792"></a>

## FSmartObjectTest::FSlotCustomData::InstantTest::__anonadca11bf0102

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 411 · function

```
FSmartObjectTest::FSlotCustomData::InstantTest::__anonadca11bf0102(FConstSmartObjectSlotView SlotView)
```

Лямбда AST · строки 411–415

```
410 Захват лямбды — [&SlotHandleInView, &DefinitionData, &RuntimeData]
412 Записывает в SlotHandleInView значение SlotView.GetSlotHandle()
413 Записывает в DefinitionData значение SlotView.GetDefinitionDataPtr<FSmartObjectSlotTestDefinitionData>()
414 Записывает в RuntimeData значение SlotView.GetStateDataPtr<FSmartObjectSlotTestRuntimeData>()
```

<a id="sym-746793"></a>

## FSmartObjectTest::FSlotCustomData::InstantTest::__anonadca11bf0202

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 436 · function

```
FSmartObjectTest::FSlotCustomData::InstantTest::__anonadca11bf0202(const FConstSmartObjectSlotView SlotView)
```

Лямбда AST · строки 436–442

```
435 Захват лямбды — [&OutRuntimeDataAfter, &bDataFound]
437 Если (const FSmartObjectSlotTestRuntimeData* Data = SlotView.GetStateDataPtr<FSmartObjectSlotTestRuntimeData>())
439   Записывает в OutRuntimeDataAfter значение *Data
440   Записывает в bDataFound значение true
```

<a id="sym-746794"></a>

## FSmartObjectTest::FDebugUnregister::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 454 · function

```
bool FSmartObjectTest::FDebugUnregister::InstantTest()
```

AST · строки 454–477

```
456 Перебор — for (const USmartObjectComponent* SmartObjectComponent : SOList)
458   Вызывает AITEST_TRUE("SmartObjectComponent is initially bound to simulation", SmartObjectComponent->IsBoundToSimulation())
461 Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
462   Вызывает Subsystem->DebugUnregisterAllSmartObjects()
463   Перебор — for (const USmartObjectComponent* SmartObjectComponent : SOList)
465     Вызывает AITEST_FALSE("SmartObjectComponent is not bound to simulation after calling RemoveComponentFromSimulation", SmartObjectComponent->IsBoundToSimulation())
470 Перебор — for (USmartObjectComponent* SmartObjectComponent : SOList)
472   Вызывает Subsystem->UnregisterSmartObject(SmartObjectComponent)
473   Вызывает AITEST_FALSE("SmartObjectComponent is not bound to simulation after calling UnregisterSmartObject", SmartObjectComponent->IsBoundToSimulation())
476 Возвращает true
```

<a id="sym-746795"></a>

## FSmartObjectTest::FBoundToSimulation::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 483 · function

```
bool FSmartObjectTest::FBoundToSimulation::InstantTest()
```

AST · строки 483–505

```
485 Перебор — for (const USmartObjectComponent* SmartObjectComponent : SOList)
487   Вызывает AITEST_TRUE("SmartObjectComponent is initially bound to simulation", SmartObjectComponent->IsBoundToSimulation())
490 Ветка препроцессора — #if WITH_SMARTOBJECT_DEBUG
491   Вызывает Subsystem->DebugUnregisterAllSmartObjects()
492   Перебор — for (const USmartObjectComponent* SmartObjectComponent : SOList)
494     Вызывает AITEST_FALSE("SmartObjectComponent is not bound to simulation after calling RemoveComponentFromSimulation", SmartObjectComponent->IsBoundToSimulation())
497   Вызывает Subsystem->DebugRegisterAllSmartObjects()
498   Перебор — for (const USmartObjectComponent* SmartObjectComponent : SOList)
500     Вызывает AITEST_TRUE("SmartObjectComponent is bound to simulation after calling AddComponentToSimulation", SmartObjectComponent->IsBoundToSimulation())
504 Возвращает true
```

<a id="sym-746796"></a>

## FSmartObjectTest::FEnabledReasons::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 511 · function

```
bool FSmartObjectTest::FEnabledReasons::InstantTest()
```

AST · строки 511–555

```
513 Объявляет — const USmartObjectComponent* SmartObjectComponent = SOList[0];
514 Объявляет — const FSmartObjectHandle Handle = SmartObjectComponent->GetRegisteredHandle();
516 Вызывает AITEST_TRUE("SmartObjectComponent is enabled", Subsystem->IsEnabled(Handle))
518 Вызывает Subsystem->SetEnabled(Handle, false)
519 Вызывает AITEST_FALSE("SmartObjectComponent is enabled", Subsystem->IsEnabled(Handle))
520 Вызывает AITEST_FALSE("SmartObjectComponent is enabled", Subsystem->IsEnabledForReason(Handle, UE::SmartObject::EnabledReason::Gameplay))
522 Вызывает AITEST_TRUE("SmartObjectComponent is enabled", Subsystem->IsEnabledForReason(Handle, FNativeGameplayTags::Get().TestTag1))
523 Вызывает AITEST_TRUE("SmartObjectComponent is enabled", Subsystem->IsEnabledForReason(Handle, FNativeGameplayTags::Get().TestTag2))
524 Вызывает AITEST_TRUE("SmartObjectComponent is enabled", Subsystem->IsEnabledForReason(Handle, FNativeGameplayTags::Get().TestTag3))
526 Вызывает Subsystem->SetEnabledForReason(Handle, FNativeGameplayTags::Get().TestTag1, false)
527 Вызывает AITEST_FALSE("SmartObjectComponent is enabled", Subsystem->IsEnabledForReason(Handle, FNativeGameplayTags::Get().TestTag1))
528 Вызывает AITEST_FALSE("SmartObjectComponent is enabled", Subsystem->IsEnabled(Handle))
530 Вызывает Subsystem->SetEnabledForReason(Handle, FNativeGameplayTags::Get().TestTag2, false)
531 Вызывает AITEST_FALSE("SmartObjectComponent is enabled", Subsystem->IsEnabledForReason(Handle, FNativeGameplayTags::Get().TestTag2))
532 Вызывает AITEST_FALSE("SmartObjectComponent is enabled", Subsystem->IsEnabled(Handle))
534 Вызывает Subsystem->SetEnabledForReason(Handle, FNativeGameplayTags::Get().TestTag3, false)
535 Вызывает AITEST_FALSE("SmartObjectComponent is enabled", Subsystem->IsEnabledForReason(Handle, FNativeGameplayTags::Get().TestTag3))
536 Вызывает AITEST_FALSE("SmartObjectComponent is enabled", Subsystem->IsEnabled(Handle))
538 Вызывает Subsystem->SetEnabled(Handle, true)
539 Вызывает AITEST_FALSE("SmartObjectComponent is enabled", Subsystem->IsEnabled(Handle))
541 Вызывает Subsystem->SetEnabledForReason(Handle, FNativeGameplayTags::Get().TestTag1, true)
542 Вызывает AITEST_TRUE("SmartObjectComponent is enabled", Subsystem->IsEnabledForReason(Handle, FNativeGameplayTags::Get().TestTag1))
543 Вызывает AITEST_FALSE("SmartObjectComponent is enabled", Subsystem->IsEnabled(Handle))
545 Вызывает Subsystem->SetEnabledForReason(Handle, FNativeGameplayTags::Get().TestTag2, true)
546 Вызывает AITEST_TRUE("SmartObjectComponent is enabled", Subsystem->IsEnabledForReason(Handle, FNativeGameplayTags::Get().TestTag2))
547 Вызывает AITEST_FALSE("SmartObjectComponent is enabled", Subsystem->IsEnabled(Handle))
549 Вызывает Subsystem->SetEnabledForReason(Handle, FNativeGameplayTags::Get().TestTag3, true)
550 Вызывает AITEST_TRUE("SmartObjectComponent is enabled", Subsystem->IsEnabledForReason(Handle, FNativeGameplayTags::Get().TestTag3))
552 Вызывает AITEST_TRUE("SmartObjectComponent is enabled", Subsystem->IsEnabled(Handle))
554 Возвращает true
```

<a id="sym-746797"></a>

## FSmartObjectTest::FActivityTagsMergingPolicy::SetupDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 561 · function

```
bool FSmartObjectTest::FActivityTagsMergingPolicy::SetupDefinition()
```

AST · строки 561–582

```
563 Объявляет — const TArrayView<FSmartObjectSlotDefinition> Slots = Definition->GetMutableSlots();
564 Объявляет — constexpr int32 NumRequiredSlots = 2;
565 Если (!ensureMsgf(Slots.Num() >= NumRequiredSlots, TEXT("Expecting at least %d slots"), NumRequiredSlots))
567   Возвращает false
576 Объявляет — FSmartObjectSlotDefinition& FirstSlot = Slots[0];
577 Объявляет — FSmartObjectSlotDefinition& SecondSlot = Slots[1];
578 Вызывает FirstSlot.ActivityTags.AddTag(FNativeGameplayTags::Get().TestTag2)
579 Вызывает SecondSlot.ActivityTags.AddTag(FNativeGameplayTags::Get().TestTag1)
580 Вызывает SecondSlot.ActivityTags.AddTag(FNativeGameplayTags::Get().TestTag2)
581 Возвращает true
```

<a id="sym-746798"></a>

## FSmartObjectTest::FActivityTagsMergingPolicyCombine::SetupDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 587 · function

```
bool FSmartObjectTest::FActivityTagsMergingPolicyCombine::SetupDefinition()
```

AST · строки 587–596

```
589 Если (!FActivityTagsMergingPolicy::SetupDefinition())
591   Возвращает false
594 Вызывает Definition->SetActivityTagsMergingPolicy(ESmartObjectTagMergingPolicy::Combine)
595 Возвращает true
```

<a id="sym-746799"></a>

## FSmartObjectTest::FActivityTagsMergingPolicyCombine::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 598 · function

```
bool FSmartObjectTest::FActivityTagsMergingPolicyCombine::InstantTest()
```

AST · строки 598–651

```
600 Объявляет — FSmartObjectRequest DefaultRequest(FSmartObjectTest::QueryBounds, TestFilter);
604 Объявляет — TArray<FSmartObjectRequestResult> Results;
605 Вызывает Subsystem->FindSmartObjects(DefaultRequest, Results)
606 Вызывает AITEST_EQUAL("Results.Num() using 'Combine' policy with an empty query", Results.Num(), NumCreatedSlots)
610 Объявляет — FSmartObjectRequest ModifiedRequest = DefaultRequest;
611 Записывает в ModifiedRequest.Filter.ActivityRequirements значение FGameplayTagQuery::BuildQuery( FGameplayTagQueryExpression() .NoTagsMatch() .AddTag(FNativeGameplayTags::Get().TestTag1) )
616 Объявляет — TArray<FSmartObjectRequestResult> Results;
617 Вызывает Subsystem->FindSmartObjects(ModifiedRequest, Results)
619 Вызывает AITEST_EQUAL("Results.Num() using 'Combine' policy with NoMatch(TestTag1)", Results.Num(), 0)
623 Объявляет — FSmartObjectRequest ModifiedRequest = DefaultRequest;
624 Записывает в ModifiedRequest.Filter.ActivityRequirements значение FGameplayTagQuery::BuildQuery( FGameplayTagQueryExpression() .AnyTagsMatch() .AddTag(FNativeGameplayTags::Get().TestTag1) .AddTag(FNativeGameplayTags::Get().TestTag2) )
630 Объявляет — TArray<FSmartObjectRequestResult> Results;
631 Вызывает Subsystem->FindSmartObjects(ModifiedRequest, Results)
633 Вызывает AITEST_EQUAL("Results.Num() using 'Combine' policy with AnyMatch(TestTag1, TestTag2)", Results.Num(), SOList.Num() * 3)
637 Объявляет — FSmartObjectRequest ModifiedRequest = DefaultRequest;
638 Записывает в ModifiedRequest.Filter.ActivityRequirements значение FGameplayTagQuery::BuildQuery( FGameplayTagQueryExpression() .AllTagsMatch() .AddTag(FNativeGameplayTags::Get().TestTag1) .AddTag(FNativeGameplayTags::Get().TestTag2) )
644 Объявляет — TArray<FSmartObjectRequestResult> Results;
645 Вызывает Subsystem->FindSmartObjects(ModifiedRequest, Results)
647 Вызывает AITEST_EQUAL("Results.Num() using 'Combine' policy with AllMatch(TestTag1, TestTag2)", Results.Num(), SOList.Num() * 2)
650 Возвращает true
```

<a id="sym-746800"></a>

## FSmartObjectTest::FActivityTagsMergingPolicyOverride::SetupDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 657 · function

```
bool FSmartObjectTest::FActivityTagsMergingPolicyOverride::SetupDefinition()
```

AST · строки 657–666

```
659 Если (!FActivityTagsMergingPolicy::SetupDefinition())
661   Возвращает false
664 Вызывает Definition->SetActivityTagsMergingPolicy(ESmartObjectTagMergingPolicy::Override)
665 Возвращает true
```

<a id="sym-746801"></a>

## FSmartObjectTest::FActivityTagsMergingPolicyOverride::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 668 · function

```
bool FSmartObjectTest::FActivityTagsMergingPolicyOverride::InstantTest()
```

AST · строки 668–707

```
670 Объявляет — FSmartObjectRequest DefaultRequest(FSmartObjectTest::QueryBounds, TestFilter);
674 Объявляет — TArray<FSmartObjectRequestResult> Results;
675 Вызывает Subsystem->FindSmartObjects(DefaultRequest, Results)
676 Вызывает AITEST_EQUAL("Results.Num() using 'Override' policy with an empty query", Results.Num(), NumCreatedSlots)
680 Объявляет — FSmartObjectRequest ModifiedRequest = DefaultRequest;
681 Записывает в ModifiedRequest.Filter.ActivityRequirements значение FGameplayTagQuery::BuildQuery( FGameplayTagQueryExpression() .NoTagsMatch() .AddTag(FNativeGameplayTags::Get().TestTag1) )
686 Объявляет — TArray<FSmartObjectRequestResult> Results;
687 Вызывает Subsystem->FindSmartObjects(ModifiedRequest, Results)
689 Вызывает AITEST_EQUAL("Results.Num() using 'Override' policy with NoMatch(TestTag1)", Results.Num(), SOList.Num() * 1)
693 Объявляет — FSmartObjectRequest ModifiedRequest = DefaultRequest;
694 Записывает в ModifiedRequest.Filter.ActivityRequirements значение FGameplayTagQuery::BuildQuery( FGameplayTagQueryExpression() .AllTagsMatch() .AddTag(FNativeGameplayTags::Get().TestTag1) .AddTag(FNativeGameplayTags::Get().TestTag2) )
700 Объявляет — TArray<FSmartObjectRequestResult> Results;
701 Вызывает Subsystem->FindSmartObjects(ModifiedRequest, Results)
703 Вызывает AITEST_EQUAL("Results.Num() using 'Override' policy with AllMatch(TestTag1, TestTag2)", Results.Num(), SOList.Num() * 1)
706 Возвращает true
```

<a id="sym-746802"></a>

## FSmartObjectTest::FUserTagsFilterPolicy::SetupDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 713 · function

```
bool FSmartObjectTest::FUserTagsFilterPolicy::SetupDefinition()
```

AST · строки 713–753

```
715 Объявляет — const TArrayView<FSmartObjectSlotDefinition> Slots = Definition->GetMutableSlots();
716 Объявляет — constexpr int32 NumRequiredSlots = 2;
717 Если (!ensureMsgf(Slots.Num() >= NumRequiredSlots, TEXT("Expecting at least %d slots"), NumRequiredSlots))
719   Возвращает false
727 Объявляет — FSmartObjectSlotDefinition& FirstSlot = Slots[0];
728 Объявляет — FSmartObjectSlotDefinition& SecondSlot = Slots[1];
731 Записывает в FirstSlot.UserTagFilter значение FGameplayTagQuery::BuildQuery( FGameplayTagQueryExpression() .NoTagsMatch() .AddTag(FNativeGameplayTags::Get().TestTag2) )
738 Записывает в SecondSlot.UserTagFilter значение FGameplayTagQuery::BuildQuery( FGameplayTagQueryExpression() .AnyTagsMatch() .AddTag(FNativeGameplayTags::Get().TestTag1) .AddTag(FNativeGameplayTags::Get().TestTag3) )
747 Вызывает Definition->SetUserTagFilter(FGameplayTagQuery::BuildQuery( FGameplayTagQueryExpression() .AllTagsMatch() .AddTag(FNativeGameplayTags::Get().TestTag1) ))
752 Возвращает true
```

<a id="sym-746803"></a>

## FSmartObjectTest::FUserTagsFilterPolicyNoFilter::SetupDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 758 · function

```
bool FSmartObjectTest::FUserTagsFilterPolicyNoFilter::SetupDefinition()
```

AST · строки 758–767

```
760 Если (!FUserTagsFilterPolicy::SetupDefinition())
762   Возвращает false
765 Вызывает Definition->SetUserTagsFilteringPolicy(ESmartObjectTagFilteringPolicy::NoFilter)
766 Возвращает true
```

<a id="sym-746804"></a>

## FSmartObjectTest::FUserTagsFilterPolicyNoFilter::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 769 · function

```
bool FSmartObjectTest::FUserTagsFilterPolicyNoFilter::InstantTest()
```

AST · строки 769–781

```
771 Объявляет — FSmartObjectRequest DefaultRequest(FSmartObjectTest::QueryBounds, TestFilter);
774 Объявляет — FSmartObjectRequest ModifiedRequest = DefaultRequest;
775 Вызывает ModifiedRequest.Filter.UserTags.AddTag(FNativeGameplayTags::Get().TestTag2)
776 Объявляет — TArray<FSmartObjectRequestResult> Results;
777 Вызывает Subsystem->FindSmartObjects(ModifiedRequest, Results)
778 Вызывает AITEST_EQUAL("Results.Num() using 'NoFilter' policy with user tags = TestTag2", Results.Num(), NumCreatedSlots)
780 Возвращает true
```

<a id="sym-746805"></a>

## FSmartObjectTest::FUserTagsFilterPolicyCombine::SetupDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 787 · function

```
bool FSmartObjectTest::FUserTagsFilterPolicyCombine::SetupDefinition()
```

AST · строки 787–796

```
789 Если (!FUserTagsFilterPolicy::SetupDefinition())
791   Возвращает false
794 Вызывает Definition->SetUserTagsFilteringPolicy(ESmartObjectTagFilteringPolicy::Combine)
795 Возвращает true
```

<a id="sym-746806"></a>

## FSmartObjectTest::FUserTagsFilterPolicyCombine::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 798 · function

```
bool FSmartObjectTest::FUserTagsFilterPolicyCombine::InstantTest()
```

AST · строки 798–834

```
800 Объявляет — FSmartObjectRequest DefaultRequest(FSmartObjectTest::QueryBounds, TestFilter);
804 Объявляет — TArray<FSmartObjectRequestResult> Results;
805 Вызывает Subsystem->FindSmartObjects(DefaultRequest, Results)
806 Вызывает AITEST_EQUAL("Results.Num() using 'Combine' policy with an empty query", Results.Num(), 0)
810 Объявляет — FSmartObjectRequest ModifiedRequest = DefaultRequest;
811 Вызывает ModifiedRequest.Filter.UserTags.AddTag(FNativeGameplayTags::Get().TestTag1)
812 Объявляет — TArray<FSmartObjectRequestResult> Results;
813 Вызывает Subsystem->FindSmartObjects(ModifiedRequest, Results)
815 Вызывает AITEST_EQUAL("Results.Num() using 'Combine' policy with user tags = TestTag1", Results.Num(), SOList.Num() * 3)
818 Вызывает ModifiedRequest.Filter.UserTags.AddTag(FNativeGameplayTags::Get().TestTag2)
819 Вызывает Results.Reset()
820 Вызывает Subsystem->FindSmartObjects(ModifiedRequest, Results)
822 Вызывает AITEST_EQUAL("Results.Num() using 'Combine' policy with user tags = TestTag1, TestTag2", Results.Num(), SOList.Num() * 2)
826 Объявляет — FSmartObjectRequest ModifiedRequest = DefaultRequest;
827 Вызывает ModifiedRequest.Filter.UserTags.AddTag(FNativeGameplayTags::Get().TestTag3)
828 Объявляет — TArray<FSmartObjectRequestResult> Results;
829 Вызывает Subsystem->FindSmartObjects(ModifiedRequest, Results)
830 Вызывает AITEST_EQUAL("Results.Num() using 'Combine' policy with user tags = TestTag3", Results.Num(), 0)
833 Возвращает true
```

<a id="sym-746807"></a>

## FSmartObjectTest::FUserTagsFilterPolicyOverride::SetupDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 840 · function

```
bool FSmartObjectTest::FUserTagsFilterPolicyOverride::SetupDefinition()
```

AST · строки 840–849

```
842 Если (!FUserTagsFilterPolicy::SetupDefinition())
844   Возвращает false
847 Вызывает Definition->SetUserTagsFilteringPolicy(ESmartObjectTagFilteringPolicy::Override)
848 Возвращает true
```

<a id="sym-746808"></a>

## FSmartObjectTest::FUserTagsFilterPolicyOverride::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 851 · function

```
bool FSmartObjectTest::FUserTagsFilterPolicyOverride::InstantTest()
```

AST · строки 851–889

```
853 Объявляет — FSmartObjectRequest DefaultRequest(FSmartObjectTest::QueryBounds, TestFilter);
857 Объявляет — TArray<FSmartObjectRequestResult> Results;
858 Вызывает Subsystem->FindSmartObjects(DefaultRequest, Results)
860 Вызывает AITEST_EQUAL("Results.Num() using 'Override' policy with an empty query", Results.Num(), SOList.Num() * 1)
864 Объявляет — FSmartObjectRequest ModifiedRequest = DefaultRequest;
865 Вызывает ModifiedRequest.Filter.UserTags.AddTag(FNativeGameplayTags::Get().TestTag1)
866 Объявляет — TArray<FSmartObjectRequestResult> Results;
867 Вызывает Subsystem->FindSmartObjects(ModifiedRequest, Results)
869 Вызывает AITEST_EQUAL("Results.Num() using 'Override' policy with user tags = TestTag1", Results.Num(), SOList.Num() * 3)
872 Вызывает ModifiedRequest.Filter.UserTags.AddTag(FNativeGameplayTags::Get().TestTag2)
873 Вызывает Results.Reset()
874 Вызывает Subsystem->FindSmartObjects(ModifiedRequest, Results)
876 Вызывает AITEST_EQUAL("Results.Num() using 'Override' policy with user tags = TestTag1, TestTag2", Results.Num(), SOList.Num() * 2)
880 Объявляет — FSmartObjectRequest ModifiedRequest = DefaultRequest;
881 Вызывает ModifiedRequest.Filter.UserTags.AddTag(FNativeGameplayTags::Get().TestTag3)
882 Объявляет — TArray<FSmartObjectRequestResult> Results;
883 Вызывает Subsystem->FindSmartObjects(ModifiedRequest, Results)
885 Вызывает AITEST_EQUAL("Results.Num() using 'Override' policy with user tags = TestTag3", Results.Num(), SOList.Num() * 2)
888 Возвращает true
```

<a id="sym-746809"></a>

## FSmartObjectTest::FInstanceTagsFilter::SetupDefinition

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 895 · function

```
bool FSmartObjectTest::FInstanceTagsFilter::SetupDefinition()
```

AST · строки 895–917

```
897 Если (!FSmartObjectTestBase::SetupDefinition())
899   Возвращает false
905 Объявляет — FWorldConditionQueryDefinition& ConditionQueryDefinition = Definition->GetMutablePreconditions();
906 Объявляет — FSmartObjectWorldConditionObjectTagQuery NewCondition;
907 Записывает в NewCondition.TagQuery значение FGameplayTagQuery::BuildQuery( FGameplayTagQueryExpression() .NoTagsMatch() .AddTag(FNativeGameplayTags::Get().TestTag1))
911 Вызывает ConditionQueryDefinition.Initialize(Definition, Definition->GetWorldConditionSchemaClass(), { FWorldConditionEditable(0, EWorldConditionOperator::And, FConstStructView::Make(NewCondition)) })
916 Возвращает true
```

<a id="sym-746810"></a>

## FSmartObjectTest::FInstanceTagsFilter::InstantTest

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Private/SmartObjectsTest.cpp, строка 919 · function

```
bool FSmartObjectTest::FInstanceTagsFilter::InstantTest()
```

AST · строки 919–976

```
921 Объявляет — const FConstStructView ConditionsUserData = FConstStructView::Make(TestContextData);
923 Объявляет — const FSmartObjectRequest DefaultRequest(FSmartObjectTest::QueryBounds, TestFilter);
925 Объявляет — FSmartObjectRequestResult SingleResult = Subsystem->FindSmartObject(DefaultRequest);
926 Вызывает AITEST_TRUE("SingleResult.IsValid()", SingleResult.IsValid())
928 Объявляет — TArray<FSmartObjectRequestResult> Results;
929 Вызывает Subsystem->FindSmartObjects(DefaultRequest, Results)
930 Вызывает AITEST_EQUAL("Results.Num() for objects without instance tags", Results.Num(), NumCreatedSlots)
932 Вызывает AITEST_NOT_EQUAL("Num results", Results.Num(), 0)
933 Объявляет — const FSmartObjectHandle ObjectToDisableByTag = Results.Top().SmartObjectHandle;
936 Объявляет — TArray<FSmartObjectSlotHandle> SlotHandles;
937 Вызывает Subsystem->FindSlots(ObjectToDisableByTag, TestFilter, SlotHandles, ConditionsUserData)
938 Вызывает AITEST_TRUE("Num slot handles", SlotHandles.Num() >= 3)
941 Объявляет — const FSmartObjectClaimHandle FirstClaimHandle = Subsystem->MarkSlotAsClaimed(SlotHandles[0], ESmartObjectClaimPriority::Normal);
942 Вызывает AITEST_TRUE("FirstClaimHandle.IsValid()", FirstClaimHandle.IsValid())
945 Объявляет — const USmartObjectBehaviorDefinition* BehaviorDefinition = Subsystem->MarkSlotAsOccupied<USmartObjectBehaviorDefinition>(FirstClaimHandle);
946 Вызывает AITEST_NOT_NULL("Behavior definition pointer for first slot before activation", BehaviorDefinition)
949 Вызывает AITEST_TRUE("Result should pass selection conditions", Subsystem->EvaluateSelectionConditions(SingleResult.SlotHandle, ConditionsUserData))
950 Вызывает Subsystem->AddTagToInstance(ObjectToDisableByTag, FNativeGameplayTags::Get().TestTag1)
951 Вызывает AITEST_FALSE("Result should fail selection conditions", Subsystem->EvaluateSelectionConditions(SingleResult.SlotHandle, ConditionsUserData))
954 Объявляет — TArray<FSmartObjectRequestResult> ResultsAfter;
955 Вызывает Subsystem->FindSmartObjects(DefaultRequest, ResultsAfter)
957 Вызывает AITEST_EQUAL("Results.Num() for 1 object with instance tags (InstanceTags=TestTag1)", ResultsAfter.Num(), (SOList.Num()-1) * 3)
960 Объявляет — TArray<FSmartObjectSlotHandle> SlotHandlesAfter;
961 Вызывает Subsystem->FindSlots(ObjectToDisableByTag, TestFilter, SlotHandlesAfter, ConditionsUserData)
962 Вызывает AITEST_EQUAL("Num slot handles from deactivated object", SlotHandlesAfter.Num(), 0)
965 Объявляет — const bool bThirdClaimPossible = Subsystem->EvaluateSelectionConditions(SlotHandles[2], ConditionsUserData);
966 Вызывает AITEST_FALSE("bThirdClaimPossible", bThirdClaimPossible)
969 Объявляет — const bool bFirstSlotReleaseSuccess = Subsystem->MarkSlotAsFree(FirstClaimHandle);
970 Вызывает AITEST_TRUE("bFirstSlotReleaseSuccess", bFirstSlotReleaseSuccess)
973 Вызывает Subsystem->RemoveTagFromInstance(ObjectToDisableByTag, FNativeGameplayTags::Get().TestTag1)
975 Возвращает true
```

<a id="sym-746811"></a>

## USmartObjectTestSubsystem::USmartObjectTestSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Public/SmartObjectTestTypes.h, строка 26 · prototype

```
USmartObjectTestSubsystem::USmartObjectTestSubsystem(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0747.md#sym-746773)

<a id="sym-746812"></a>

## USmartObjectTestSubsystem::RebuildAndInitializeForTesting

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Public/SmartObjectTestTypes.h, строка 28 · prototype

```
void USmartObjectTestSubsystem::RebuildAndInitializeForTesting()
```

[Разбор связанной реализации](symbols-0747.md#sym-746774)

<a id="sym-746813"></a>

## USmartObjectTestSubsystem::ShouldCreateSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Public/SmartObjectTestTypes.h, строка 33 · function

```
bool USmartObjectTestSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-746814"></a>

## ASmartObjectTestCollection::RegisterWithSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Public/SmartObjectTestTypes.h, строка 45 · prototype

```
bool ASmartObjectTestCollection::RegisterWithSubsystem(const FString & Context)
```

[Разбор связанной реализации](symbols-0747.md#sym-746775)

<a id="sym-746815"></a>

## ASmartObjectTestCollection::UnregisterWithSubsystem

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Public/SmartObjectTestTypes.h, строка 46 · prototype

```
bool ASmartObjectTestCollection::UnregisterWithSubsystem(const FString & Context)
```

[Разбор связанной реализации](symbols-0747.md#sym-746776)

<a id="sym-746816"></a>

## ISmartObjectsTestSuiteModule::Get

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Public/SmartObjectsTestSuiteModule.h, строка 21 · function

```
ISmartObjectsTestSuiteModule & ISmartObjectsTestSuiteModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<ISmartObjectsTestSuiteModule>("SmartObjectsTestSuiteModule")
```

<a id="sym-746817"></a>

## ISmartObjectsTestSuiteModule::IsAvailable

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/Public/SmartObjectsTestSuiteModule.h, строка 31 · function

```
bool ISmartObjectsTestSuiteModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("SmartObjectsTestSuiteModule")
```

<a id="sym-746818"></a>

## USoundCueContainer::USoundCueContainer

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueContainer.cpp, строка 22 · function

```
USoundCueContainer::USoundCueContainer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–37

```
23 Инициализирует — : Super(ObjectInitializer)
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Записывает в bLooping значение false
28   Записывает в ContainerType значение ESoundContainerType::Randomize
30   Записывает в PitchModulation.X значение 0.95
31   Записывает в PitchModulation.Y значение 1.05
34   Записывает в VolumeModulation.X значение 0.70f
35   Записывает в VolumeModulation.Y значение 1.00f
```

<a id="sym-746819"></a>

## USoundCueContainer::OnRebuildGraph

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueContainer.cpp, строка 40 · function

```
void USoundCueContainer::OnRebuildGraph(USoundCue & SoundCue) const
```

AST с фрагментами · строки 40–190

```
42 Объявляет — const USoundCueTemplateSettings* TemplateSettings = GetDefault<USoundCueTemplateSettings>();
43 Если (!TemplateSettings)
45   Завершает вызов без значения
48 Объявляет — const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>();
49 Если (!AudioSettings)
51   Завершает вызов без значения
54 Если (TemplateSettings->GetQualityLevelSettingsNum() != AudioSettings->GetQualityLevelSettingsNum())
56   Вызывает UE_LOGF(SoundCueTemplates, Warning, "Rebuild SoundCueTemplate 'SoundCueContainer' failed: " "Quality settings mismatch between Audio Settings & SoundCueTemplate settings.")
61 Если (!Variations.Num())
63   Завершает вызов без значения
66 Объявляет — USoundNodeModulator& ModulatorNode = ConstructSoundNodeRoot<USoundNodeModulator>(SoundCue);
67 Записывает в ModulatorNode.PitchMin значение PitchModulation.X
68 Записывает в ModulatorNode.PitchMax значение PitchModulation.Y
69 Записывает в ModulatorNode.VolumeMin значение VolumeModulation.X
70 Записывает в ModulatorNode.VolumeMax значение VolumeModulation.Y
72 Объявляет — int32 Column = 1;
73 Объявляет — int32 Row = 0;
74 Объявляет — const int32 InputPinIndex = 0;
75 Объявляет — USoundNodeQualityLevel& QualityNode = USoundCueTemplate::ConstructSoundNodeChild<USoundNodeQualityLevel>(SoundCue, &ModulatorNode, Column, Row, InputPinIndex);
76 Операция — Column++
79 Объявляет — USoundNodeWavePlayer* WavePlayerNode = nullptr;
81 Объявляет — int32 NumQualitySettings = AudioSettings->GetQualityLevelSettingsNum();
84 Объявляет — int32 TotalWavePlayers = 0;
85 Цикл — for (int32 i = 0; i < NumQualitySettings; ++i)
87   Объявляет — const FSoundCueTemplateQualitySettings& QualitySettings = TemplateSettings->GetQualityLevelSettings(i);
88   Объявляет — const int32 MaxVariations = GetMaxVariations(QualitySettings);
89   Записывает в TotalWavePlayers значение FMath::Max(TotalWavePlayers, MaxVariations)
93 Объявляет — TArray<USoundWave*> VariationArray = Variations.Array();
94 Цикл — for (int32 i = Variations.Num() -1 ; i >= 0; --i)
96   Если (!VariationArray[i])
98     Вызывает VariationArray.RemoveAtSwap(i, EAllowShrinking::No)
103 Записывает в TotalWavePlayers значение FMath::Min(TotalWavePlayers, VariationArray.Num())
104 Объявляет — TArray<USoundNodeWavePlayer*> WavePlayers;
105 Объявляет — const int32 WavePlayerColumn = 4;
106 Цикл — for (int32 i = 0; i < TotalWavePlayers; ++i)
108   Объявляет — const int32 WavePlayerRow = i;
109   Объявляет — USoundNodeWavePlayer* WavePlayer = &USoundCueTemplate::ConstructSoundNodeChild<USoundNodeWavePlayer>(SoundCue, nullptr, WavePlayerColumn, WavePlayerRow);
110   Вызывает WavePlayers.Add(WavePlayer)
111   Вызывает WavePlayer->SetSoundWave(VariationArray[i])
112   Записывает в WavePlayer->bLooping значение bLooping
116 Объявляет — TMap<int32, USoundNode*> ContainerMap;
118 Объявляет — int32 ContainerRow = 0;
119 Цикл — for (int32 i = 0; i < NumQualitySettings; ++i)
121   Объявляет — const int32 PinIndex = i;
122   Объявляет — const FAudioQualitySettings& AudioQualitySettings = AudioSettings->GetQualityLevelSettings(i);
123   Объявляет — const FSoundCueTemplateQualitySettings& QualitySettings = TemplateSettings->GetQualityLevelSettings(i);
124   Объявляет — const int32 MaxVariations = GetMaxVariations(QualitySettings);
125   Если (WavePlayers.Num() == 1)
127     Вызывает USoundCueTemplate::AddSoundNodeChild(QualityNode, *WavePlayers[0], PinIndex, &QualitySettings.DisplayName)
129   Иначе
131     Объявляет — USoundNode* ContainerNode = ContainerMap.FindRef(MaxVariations);
132     Если (ContainerNode)
134       Вызывает USoundCueTemplate::AddSoundNodeChild(QualityNode, *ContainerNode, PinIndex, &QualitySettings.DisplayName)
136     Иначе
138       Выбор ветви — switch (ContainerType)
140         Ветка ESoundContainerType::Concatenate
142           Записывает в ContainerNode значение &USoundCueTemplate::ConstructSoundNodeChild<USoundNodeConcatenator>( SoundCue, &QualityNode, Column, ContainerRow, i, &QualitySettings.DisplayName)
150           Выходит из ближайшего цикла или switch — break;
152         Ветка ESoundContainerType::Mix
154           Записывает в ContainerNode значение &USoundCueTemplate::ConstructSoundNodeChild<USoundNodeMixer>( SoundCue, &QualityNode, Column, ContainerRow, i, &QualitySettings.DisplayName)
162           Выходит из ближайшего цикла или switch — break;
164         Ветка ESoundContainerType::Randomize
165         Ветка default
167           Записывает в ContainerNode значение &USoundCueTemplate::ConstructSoundNodeChild<USoundNodeRandom>( SoundCue, &QualityNode, Column, ContainerRow, i, &QualitySettings.DisplayName)
175           Выходит из ближайшего цикла или switch — break;
177       Вызывает check(ContainerNode)
180       Цикл — for (int32 j = 0; j < MaxVariations && j < WavePlayers.Num(); ++j)
182         Вызывает USoundCueTemplate::AddSoundNodeChild(*ContainerNode, *WavePlayers[j], j)
185       Вызывает ContainerMap.Add(MaxVariations, ContainerNode)
186       Операция — ContainerRow++
```

<a id="sym-746820"></a>

## USoundCueContainer::GetMaxVariations

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueContainer.cpp, строка 192 · function

```
int32 USoundCueContainer::GetMaxVariations(const FSoundCueTemplateQualitySettings & QualitySettings) const
```

AST · строки 192–212

```
194 Выбор ветви — switch (ContainerType)
196   Ветка ESoundContainerType::Concatenate
198     Возвращает QualitySettings.MaxConcatenatedVariations
201   Ветка ESoundContainerType::Mix
203     Возвращает QualitySettings.MaxMixVariations
206   Ветка ESoundContainerType::Randomize
207   Ветка default
209     Возвращает QualitySettings.MaxRandomizedVariations
```

<a id="sym-746821"></a>

## USoundCueContainer::GetCategoryAllowList

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueContainer.cpp, строка 214 · function

```
TSet<FName> & USoundCueContainer::GetCategoryAllowList()
```

Границы Ctags · строки 214–224

```
216 Объявляет — static TSet<FName> Categories;
217 Если (Categories.Num() == 0)
219   Вызывает Categories.Add(FName(TEXT("Modulation")))
220   Вызывает Categories.Add(FName(TEXT("Variation")))
223 Возвращает Categories
```

<a id="sym-746822"></a>

## FSoundCueContainerDetailCustomization::MakeInstance

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueContainer.cpp, строка 226 · function

```
TSharedRef<IDetailCustomization> FSoundCueContainerDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSoundCueContainerDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает MakeShareable(new FSoundCueContainerDetailCustomization)
```

<a id="sym-746823"></a>

## FSoundCueContainerDetailCustomization::CustomizeDetails

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueContainer.cpp, строка 231 · function

```
void FSoundCueContainerDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 231–244

```
233 Объявляет — TArray<FName> CategoryNames;
234 Вызывает DetailLayout.GetCategoryNames(CategoryNames)
236 Объявляет — const TSet<FName>& AllowList = USoundCueContainer::GetCategoryAllowList();
237 Перебор — for (FName CategoryName : CategoryNames)
239   Если (!AllowList.Contains(CategoryName))
241     Вызывает DetailLayout.HideCategory(CategoryName)
```

<a id="sym-746824"></a>

## FSoundCueContainerDetailCustomization::Register

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueContainer.cpp, строка 246 · function

```
void FSoundCueContainerDetailCustomization::Register(FPropertyEditorModule & PropertyModule)
```

AST · строки 246–249

```
248 Вызывает PropertyModule.RegisterCustomClassLayout("SoundCueContainer", FOnGetDetailCustomizationInstance::CreateStatic(&FSoundCueContainerDetailCustomization::MakeInstance))
```

<a id="sym-746825"></a>

## FSoundCueContainerDetailCustomization::Unregister

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueContainer.cpp, строка 251 · function

```
void FSoundCueContainerDetailCustomization::Unregister(FPropertyEditorModule & PropertyModule)
```

Передаёт управление PropertyModule.UnregisterCustomClassLayout с аргументами "SoundCueContainer". Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает PropertyModule.UnregisterCustomClassLayout("SoundCueContainer")
```

<a id="sym-746826"></a>

## USoundCueDistanceCrossfade::USoundCueDistanceCrossfade

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueDistanceCrossfade.cpp, строка 18 · function

```
USoundCueDistanceCrossfade::USoundCueDistanceCrossfade(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–25

```
19 Инициализирует — : Super(ObjectInitializer)
21 Ветка препроцессора — #if WITH_EDITORONLY_DATA
23   Записывает в bLooping значение true
```

<a id="sym-746827"></a>

## USoundCueDistanceCrossfade::OnRebuildGraph

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueDistanceCrossfade.cpp, строка 30 · function

```
void USoundCueDistanceCrossfade::OnRebuildGraph(USoundCue & SoundCue) const
```

AST · строки 30–83

```
32 Объявляет — const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>();
33 Если (!AudioSettings)
35   Завершает вызов без значения
38 Объявляет — USoundNodeModulator& ModulatorNode = USoundCueTemplate::ConstructSoundNodeRoot<USoundNodeModulator>(SoundCue);
39 Записывает в ModulatorNode.PitchMin значение 0.95f
40 Записывает в ModulatorNode.PitchMax значение 1.05f
43 Записывает в ModulatorNode.VolumeMin значение 0.75f
44 Записывает в ModulatorNode.VolumeMax значение 1.00f
46 Объявляет — int32 Column = 1;
47 Объявляет — int32 LeafIndex = 0;
51 Объявляет — int32 WavePlayerRow = 0;
53 Объявляет — const int32 Row = 0;
54 Объявляет — const int32 InputPinIndex = 0;
55 Объявляет — USoundNodeDistanceCrossFade& CrossfadeNode = USoundCueTemplate::ConstructSoundNodeChild<USoundNodeDistanceCrossFade>( SoundCue, &ModulatorNode, Column, Row, InputPinIndex);
63 Объявляет — int i = 0;
64 Перебор — for (const FSoundCueCrossfadeInfo& CrossfadeInfo : Variations)
66   Если (CrossfadeInfo.Sound)
68     Объявляет — const int32 NewIndex = CrossfadeNode.ChildNodes.Num();
70     Объявляет — USoundNodeWavePlayer* WavePlayerNode = &USoundCueTemplate::ConstructSoundNodeChild<USoundNodeWavePlayer>( SoundCue, &CrossfadeNode, Column + 1, WavePlayerRow, i++);
77     Вызывает WavePlayerNode->SetSoundWave(CrossfadeInfo.Sound)
78     Записывает в WavePlayerNode->bLooping значение bLooping
79     Записывает в CrossfadeNode.CrossFadeInput[NewIndex] значение CrossfadeInfo.DistanceInfo
80     Операция — WavePlayerRow++
```

<a id="sym-746828"></a>

## USoundCueDistanceCrossfade::GetCategoryAllowList

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueDistanceCrossfade.cpp, строка 85 · function

```
TSet<FName> & USoundCueDistanceCrossfade::GetCategoryAllowList()
```

Границы Ctags · строки 85–100

```
87 Объявляет — static TSet<FName> Categories;
88 Если (Categories.Num() == 0)
96   Вызывает Categories.Add(FName(TEXT("Wave Parameters")))
99 Возвращает Categories
```

<a id="sym-746829"></a>

## FSoundCueDistanceCrossfadeDetailCustomization::MakeInstance

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueDistanceCrossfade.cpp, строка 102 · function

```
TSharedRef<IDetailCustomization> FSoundCueDistanceCrossfadeDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSoundCueDistanceCrossfadeDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает MakeShareable(new FSoundCueDistanceCrossfadeDetailCustomization)
```

<a id="sym-746830"></a>

## FSoundCueDistanceCrossfadeDetailCustomization::CustomizeDetails

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueDistanceCrossfade.cpp, строка 107 · function

```
void FSoundCueDistanceCrossfadeDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 107–120

```
109 Объявляет — TArray<FName> CategoryNames;
110 Вызывает DetailLayout.GetCategoryNames(CategoryNames)
112 Объявляет — const TSet<FName>& AllowList = USoundCueDistanceCrossfade::GetCategoryAllowList();
113 Перебор — for (FName CategoryName : CategoryNames)
115   Если (!AllowList.Contains(CategoryName))
117     Вызывает DetailLayout.HideCategory(CategoryName)
```

<a id="sym-746831"></a>

## FSoundCueDistanceCrossfadeDetailCustomization::Register

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueDistanceCrossfade.cpp, строка 122 · function

```
void FSoundCueDistanceCrossfadeDetailCustomization::Register(FPropertyEditorModule & PropertyModule)
```

AST · строки 122–125

```
124 Вызывает PropertyModule.RegisterCustomClassLayout("SoundCueDistanceCrossfade", FOnGetDetailCustomizationInstance::CreateStatic(&FSoundCueDistanceCrossfadeDetailCustomization::MakeInstance))
```

<a id="sym-746832"></a>

## USoundCueTemplate::USoundCueTemplate

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplate.cpp, строка 40 · function

```
USoundCueTemplate::USoundCueTemplate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 40–43

```
41 Инициализирует — : Super(ObjectInitializer)
42 Пустое тело функции.
```

<a id="sym-746833"></a>

## USoundCueTemplate::PostEditChangeProperty

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplate.cpp, строка 46 · function

```
void USoundCueTemplate::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 46–54

```
48 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
50 Если (PropertyChangedEvent.Property)
52   Вызывает RebuildGraph(*this)
```

<a id="sym-746834"></a>

## USoundCueTemplate::RebuildGraph

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplate.cpp, строка 56 · function

```
void USoundCueTemplate::RebuildGraph(USoundCue & SoundCue) const
```

AST · строки 56–65

```
58 Вызывает SoundCue.ResetGraph()
60 Вызывает OnRebuildGraph(SoundCue)
62 Вызывает SoundCue.LinkGraphNodesFromSoundNodes()
63 Вызывает SoundCue.PostEditChange()
64 Вызывает SoundCue.MarkPackageDirty()
```

<a id="sym-746835"></a>

## USoundCueTemplate::AddSoundWavesToTemplate

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplate.cpp, строка 67 · function

```
void USoundCueTemplate::AddSoundWavesToTemplate(const TArray<UObject * > & SelectedObjects)
```

AST · строки 67–71

```
69 Объявляет — TArray<TWeakObjectPtr<USoundWave>> Waves(FObjectEditorUtils::GetTypedWeakObjectPtrs<USoundWave>(SelectedObjects));
70 Вызывает AddSoundWaves(Waves)
```

<a id="sym-746836"></a>

## USoundCueTemplate::GetNodeWidthOffset

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplate.cpp, строка 73 · function

```
float USoundCueTemplate::GetNodeWidthOffset()
```

AST · строки 73–76

```
75 Возвращает SoundCueTemplateConsoleVariables::NodeWidthOffset
```

<a id="sym-746837"></a>

## USoundCueTemplate::GetInitialWidthOffset

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplate.cpp, строка 78 · function

```
float USoundCueTemplate::GetInitialWidthOffset()
```

AST · строки 78–81

```
80 Возвращает SoundCueTemplateConsoleVariables::InitialWidthOffset
```

<a id="sym-746838"></a>

## USoundCueTemplate::GetNodeHeightOffset

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplate.cpp, строка 83 · function

```
float USoundCueTemplate::GetNodeHeightOffset()
```

AST · строки 83–86

```
85 Возвращает SoundCueTemplateConsoleVariables::NodeHeightOffset
```

<a id="sym-746839"></a>

## USoundCueTemplate::GetInitialHeightOffset

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplate.cpp, строка 88 · function

```
float USoundCueTemplate::GetInitialHeightOffset()
```

AST · строки 88–91

```
90 Возвращает SoundCueTemplateConsoleVariables::InitialHeightOffset
```

<a id="sym-746840"></a>

## __anon0759867f0111::PostNotification

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplateSettings.cpp, строка 21 · function

```
void __anon0759867f0111::PostNotification(const FText & NotificationText)
```

AST · строки 21–31

```
23 Объявляет — const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>();
24 Вызывает check(AudioSettings)
26 Объявляет — FNotificationInfo Info(NotificationText);
27 Записывает в Info.bFireAndForget значение true
28 Записывает в Info.ExpireDuration значение 2.0f
29 Записывает в Info.bUseThrobber значение true
30 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-746841"></a>

## __anon0759867f0111::RebuildNodeGraphs

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplateSettings.cpp, строка 33 · function

```
void __anon0759867f0111::RebuildNodeGraphs(const ESoundContainerType * ContainerType)
```

AST · строки 33–45

```
35 Цикл — for (TObjectIterator<USoundCueContainer> It; It; ++It)
37   Если (USoundCueContainer* Container = *It)
39     Если (!ContainerType || *ContainerType == Container->ContainerType)
41       Вызывает Container->RebuildGraph(*Container)
```

<a id="sym-746842"></a>

## FSoundCueTemplateQualitySettingsNotifier::PostQualitySettingsUpdated

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplateSettings.cpp, строка 49 · function

```
void FSoundCueTemplateQualitySettingsNotifier::PostQualitySettingsUpdated() const
```

AST · строки 49–53

```
51 Объявляет — const FText Text = LOCTEXT("NewSoundCueTemplateQualityLevel", "Main Audio Settings Quality Settings level has been added. SoundCueTemplate Quality Settings may need updates.");
52 Вызывает PostNotification(Text)
```

<a id="sym-746843"></a>

## FSoundCueTemplateQualitySettingsNotifier::OnAudioSettingsChanged

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplateSettings.cpp, строка 55 · function

```
void FSoundCueTemplateQualitySettingsNotifier::OnAudioSettingsChanged() const
```

AST · строки 55–63

```
57 Объявляет — USoundCueTemplateSettings* TemplateSettings = GetMutableDefault<USoundCueTemplateSettings>();
58 Вызывает check(TemplateSettings)
59 Если (TemplateSettings->RebuildQualityLevels())
61   Вызывает PostQualitySettingsUpdated()
```

<a id="sym-746844"></a>

## FSoundCueTemplateQualitySettings::FSoundCueTemplateQualitySettings

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplateSettings.cpp, строка 66 · function

```
FSoundCueTemplateQualitySettings::FSoundCueTemplateQualitySettings()
```

AST · строки 66–71

```
67 Инициализирует — : MaxConcatenatedVariations(8) , MaxRandomizedVariations(8) , MaxMixVariations(8)
70 Пустое тело функции.
```

<a id="sym-746845"></a>

## USoundCueTemplateSettings::USoundCueTemplateSettings

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplateSettings.cpp, строка 73 · function

```
USoundCueTemplateSettings::USoundCueTemplateSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 73–76

```
74 Инициализирует — : Super(ObjectInitializer)
75 Пустое тело функции.
```

<a id="sym-746846"></a>

## USoundCueTemplateSettings::GetQualityLevelSettingsNum

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplateSettings.cpp, строка 79 · function

```
int32 USoundCueTemplateSettings::GetQualityLevelSettingsNum() const
```

Возвращает результат QualityLevels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает QualityLevels.Num()
```

<a id="sym-746847"></a>

## USoundCueTemplateSettings::GetQualityLevelSettings

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplateSettings.cpp, строка 84 · function

```
const FSoundCueTemplateQualitySettings & USoundCueTemplateSettings::GetQualityLevelSettings(int32 Index) const
```

Возвращает результат индексирования QualityLevels значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа QualityLevels.

Границы Ctags · строки 84–87

```
86 Возвращает QualityLevels[Index]
```

<a id="sym-746848"></a>

## USoundCueTemplateSettings::PostInitProperties

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplateSettings.cpp, строка 89 · function

```
void USoundCueTemplateSettings::PostInitProperties()
```

AST · строки 89–97

```
91 Вызывает Super::PostInitProperties()
93 Объявляет — UAudioSettings* AudioSettings = GetMutableDefault<UAudioSettings>();
94 Вызывает check(AudioSettings)
96 Вызывает AudioSettings->OnAudioSettingsChanged().AddRaw(&SettingsNotifier, &FSoundCueTemplateQualitySettingsNotifier::OnAudioSettingsChanged)
```

<a id="sym-746849"></a>

## USoundCueTemplateSettings::PostEditChangeChainProperty

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplateSettings.cpp, строка 99 · function

```
void USoundCueTemplateSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 99–144

```
101 Если (!PropertyChangedEvent.Property)
103   Завершает вызов без значения
106 Если (!RebuildQualityLevels())
108   Завершает вызов без значения
111 Вызывает MarkPackageDirty()
113 Объявляет — bool bUpdateTemplates = false;
114 Объявляет — bool bFilterByContainerType = false;
115 Объявляет — ESoundContainerType ContainerType = ESoundContainerType::Randomize;
117 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FSoundCueTemplateQualitySettings, MaxConcatenatedVariations))
119   Записывает в bUpdateTemplates значение true
120   Записывает в bFilterByContainerType значение true
121   Записывает в ContainerType значение ESoundContainerType::Concatenate
123 Иначе
123   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FSoundCueTemplateQualitySettings, MaxRandomizedVariations))
125     Записывает в bUpdateTemplates значение true
126     Записывает в bFilterByContainerType значение true
127     Записывает в ContainerType значение ESoundContainerType::Randomize
129   Иначе
129     Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FSoundCueTemplateQualitySettings, MaxMixVariations))
131       Записывает в bUpdateTemplates значение true
132       Записывает в bFilterByContainerType значение true
133       Записывает в ContainerType значение ESoundContainerType::Mix
135     Иначе
135       Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FSoundCueTemplateQualitySettings, DisplayName))
137         Записывает в bUpdateTemplates значение true
140 Если (bUpdateTemplates)
142   Вызывает RebuildNodeGraphs(bFilterByContainerType ? &ContainerType : nullptr)
```

<a id="sym-746850"></a>

## USoundCueTemplateSettings::RebuildQualityLevels

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplateSettings.cpp, строка 146 · function

```
bool USoundCueTemplateSettings::RebuildQualityLevels()
```

AST · строки 146–173

```
148 Объявляет — const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>();
149 Вызывает check(AudioSettings)
151 Объявляет — bool bHasChanged = false;
153 Цикл с условием — while (QualityLevels.Num() > AudioSettings->GetQualityLevelSettingsNum())
155   Записывает в bHasChanged значение true
156   Вызывает QualityLevels.RemoveAt(QualityLevels.Num() - 1)
159 Цикл с условием — while (QualityLevels.Num() < AudioSettings->GetQualityLevelSettingsNum())
161   Записывает в bHasChanged значение true
162   Вызывает QualityLevels.Add(FSoundCueTemplateQualitySettings())
165 Цикл — for (int i = 0; i < AudioSettings->GetQualityLevelSettingsNum(); ++i)
167   Объявляет — FText& QualityName = QualityLevels[i].DisplayName;
168   Объявляет — const FText& AudioSettingsQualityName = AudioSettings->GetQualityLevelSettings(i).DisplayName;
169   Записывает в QualityName значение AudioSettingsQualityName
172 Возвращает bHasChanged
```

<a id="sym-746851"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplatesModule.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(SoundCueTemplates)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-746852"></a>

## FSoundCueTemplatesModule::StartupModule

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplatesModule.cpp, строка 17 · function

```
void FSoundCueTemplatesModule::StartupModule()
```

AST · строки 17–25

```
19 Ветка препроцессора — #if WITH_EDITOR
20   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
22   Вызывает FSoundCueContainerDetailCustomization::Register(PropertyModule)
23   Вызывает FSoundCueDistanceCrossfadeDetailCustomization::Register(PropertyModule)
```

<a id="sym-746853"></a>

## FSoundCueTemplatesModule::ShutdownModule

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Private/SoundCueTemplatesModule.cpp, строка 27 · function

```
void FSoundCueTemplatesModule::ShutdownModule()
```

AST · строки 27–35

```
29 Ветка препроцессора — #if WITH_EDITOR
30   Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
32     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "SoundCueTemplates")
```

<a id="sym-746854"></a>

## USoundCueContainer::GetCategoryAllowList

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueContainer.h, строка 67 · prototype

```
TSet<FName> & USoundCueContainer::GetCategoryAllowList()
```

[Разбор связанной реализации](symbols-0747.md#sym-746821)

Комментарий исходника

```
List of categories to allow showing on the inherited SoundCue.
```

<a id="sym-746855"></a>

## USoundCueContainer::OnRebuildGraph

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueContainer.h, строка 68 · prototype

```
void USoundCueContainer::OnRebuildGraph(USoundCue & SoundCue) const
```

[Разбор связанной реализации](symbols-0747.md#sym-746819)

<a id="sym-746856"></a>

## USoundCueContainer::GetMaxVariations

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueContainer.h, строка 71 · prototype

```
int32 USoundCueContainer::GetMaxVariations(const FSoundCueTemplateQualitySettings & QualitySettings) const
```

[Разбор связанной реализации](symbols-0747.md#sym-746820)

<a id="sym-746857"></a>

## FSoundCueContainerDetailCustomization::MakeInstance

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueContainer.h, строка 79 · prototype

```
TSharedRef<IDetailCustomization> FSoundCueContainerDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0747.md#sym-746822)

<a id="sym-746858"></a>

## FSoundCueContainerDetailCustomization::Register

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueContainer.h, строка 80 · prototype

```
void FSoundCueContainerDetailCustomization::Register(FPropertyEditorModule & PropertyModule)
```

[Разбор связанной реализации](symbols-0747.md#sym-746824)

<a id="sym-746859"></a>

## FSoundCueContainerDetailCustomization::Unregister

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueContainer.h, строка 81 · prototype

```
void FSoundCueContainerDetailCustomization::Unregister(FPropertyEditorModule & PropertyModule)
```

[Разбор связанной реализации](symbols-0747.md#sym-746825)

<a id="sym-746860"></a>

## FSoundCueContainerDetailCustomization::CustomizeDetails

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueContainer.h, строка 82 · prototype

```
void FSoundCueContainerDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0747.md#sym-746823)

<a id="sym-746861"></a>

## FSoundCueCrossfadeInfo::GENERATED_USTRUCT_BODY

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueDistanceCrossfade.h, строка 27 · prototype

```
FSoundCueCrossfadeInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-746862"></a>

## USoundCueDistanceCrossfade::GetCategoryAllowList

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueDistanceCrossfade.h, строка 52 · prototype

```
TSet<FName> & USoundCueDistanceCrossfade::GetCategoryAllowList()
```

[Разбор связанной реализации](symbols-0747.md#sym-746828)

Комментарий исходника

```
List of categories to allow showing on the inherited SoundCue.
```

<a id="sym-746863"></a>

## USoundCueDistanceCrossfade::OnRebuildGraph

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueDistanceCrossfade.h, строка 57 · prototype

```
void USoundCueDistanceCrossfade::OnRebuildGraph(USoundCue & SoundCue) const
```

[Разбор связанной реализации](symbols-0747.md#sym-746827)

Комментарий исходника

```
Overload with logic to rebuild the node graph when
user-facing properties are changed
```

<a id="sym-746864"></a>

## FSoundCueDistanceCrossfadeDetailCustomization::MakeInstance

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueDistanceCrossfade.h, строка 65 · prototype

```
TSharedRef<IDetailCustomization> FSoundCueDistanceCrossfadeDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0747.md#sym-746829)

<a id="sym-746865"></a>

## FSoundCueDistanceCrossfadeDetailCustomization::Register

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueDistanceCrossfade.h, строка 66 · prototype

```
void FSoundCueDistanceCrossfadeDetailCustomization::Register(FPropertyEditorModule & PropertyModule)
```

[Разбор связанной реализации](symbols-0747.md#sym-746831)

<a id="sym-746866"></a>

## FSoundCueDistanceCrossfadeDetailCustomization::CustomizeDetails

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueDistanceCrossfade.h, строка 67 · prototype

```
void FSoundCueDistanceCrossfadeDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0747.md#sym-746830)

<a id="sym-746867"></a>

## USoundCueTemplate::PostEditChangeProperty

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplate.h, строка 23 · prototype

```
void USoundCueTemplate::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0747.md#sym-746833)

<a id="sym-746868"></a>

## USoundCueTemplate::RebuildGraph

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplate.h, строка 27 · prototype

```
void USoundCueTemplate::RebuildGraph(USoundCue & SoundCue) const
```

[Разбор связанной реализации](symbols-0747.md#sym-746834)

Комментарий исходника

```
Rebuilds the graph when user-facing properties are changed
```

<a id="sym-746869"></a>

## USoundCueTemplate::AddSoundWaves

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplate.h, строка 30 · function

```
void USoundCueTemplate::AddSoundWaves(TArray<TWeakObjectPtr<USoundWave>> & Waves)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-746870"></a>

## USoundCueTemplate::LoadTemplateDefaultSettings

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplate.h, строка 33 · function

```
void USoundCueTemplate::LoadTemplateDefaultSettings()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-746871"></a>

## USoundCueTemplate::GenerateDefaultNewAssetName

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplate.h, строка 36 · function

```
FString USoundCueTemplate::GenerateDefaultNewAssetName(const TArray<TWeakObjectPtr<USoundWave>> & Waves) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает FString()
```

<a id="sym-746872"></a>

## USoundCueTemplate::AddSoundWavesToTemplate

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplate.h, строка 39 · prototype

```
void USoundCueTemplate::AddSoundWavesToTemplate(const TArray<UObject * > & SelectedObjects)
```

[Разбор связанной реализации](symbols-0747.md#sym-746835)

<a id="sym-746873"></a>

## USoundCueTemplate::OnRebuildGraph

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplate.h, строка 47 · prototype

```
void USoundCueTemplate::OnRebuildGraph(USoundCue & SoundCue) const
```

Явное объявление · строки 47–47

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-746874"></a>

## USoundCueTemplate::GetNodeWidthOffset

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplate.h, строка 52 · prototype

```
float USoundCueTemplate::GetNodeWidthOffset()
```

[Разбор связанной реализации](symbols-0747.md#sym-746836)

Комментарий исходника

```
Node width offset between nodes in the SoundCueEditor.
```

<a id="sym-746875"></a>

## USoundCueTemplate::GetInitialWidthOffset

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplate.h, строка 57 · prototype

```
float USoundCueTemplate::GetInitialWidthOffset()
```

[Разбор связанной реализации](symbols-0747.md#sym-746837)

Комментарий исходника

```
Initial width offset of first node in the SoundCueEditor.
```

<a id="sym-746876"></a>

## USoundCueTemplate::GetNodeHeightOffset

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplate.h, строка 62 · prototype

```
float USoundCueTemplate::GetNodeHeightOffset()
```

[Разбор связанной реализации](symbols-0747.md#sym-746838)

Комментарий исходника

```
Node height offset between nodes in the SoundCueEditor.
```

<a id="sym-746877"></a>

## USoundCueTemplate::GetInitialHeightOffset

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplate.h, строка 67 · prototype

```
float USoundCueTemplate::GetInitialHeightOffset()
```

[Разбор связанной реализации](symbols-0747.md#sym-746839)

Комментарий исходника

```
Initial height offset of first node in the SoundCueEditor.
```

<a id="sym-746878"></a>

## USoundCueTemplate::SetSoundNodePosition

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplate.h, строка 72 · function

```
void USoundCueTemplate::SetSoundNodePosition(USoundNode & InNode,int32 Column,int32 Row)
```

AST · строки 72–76

```
74 Обновляет InNode.GraphNode->NodePosX операцией -= с Column * GetNodeWidthOffset() + GetInitialWidthOffset()
75 Обновляет InNode.GraphNode->NodePosY операцией += с Row * GetNodeHeightOffset() + GetInitialHeightOffset()
```

<a id="sym-746879"></a>

## USoundCueTemplate::ConstructSoundNodeChild

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplate.h, строка 90 · function

```
T & USoundCueTemplate::ConstructSoundNodeChild(USoundCue & SoundCue,USoundNode * InParentNode,int32 Column,int32 Row,int32 InputPinIndex=-1,const FText * InputPinDisplayName=nullptr)
```

Границы Ctags · строки 90–103

```
92 Объявляет — T* ChildNode = SoundCue.ConstructSoundNode<T>();
93 Вызывает check(ChildNode)
95 Вызывает SetSoundNodePosition(*ChildNode, Column, Row)
97 Если (InParentNode)
99   Вызывает AddSoundNodeChild(*InParentNode, *ChildNode, InputPinIndex, InputPinDisplayName)
102 Возвращает *ChildNode
```

<a id="sym-746880"></a>

## USoundCueTemplate::ConstructSoundNodeRoot

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplate.h, строка 110 · function

```
T & USoundCueTemplate::ConstructSoundNodeRoot(USoundCue & SoundCue)
```

Границы Ctags · строки 110–121

```
112 Объявляет — T* RootNode = SoundCue.ConstructSoundNode<T>();
113 Вызывает check(RootNode)
114 Вызывает check(!SoundCue.FirstNode)
116 Записывает в SoundCue.FirstNode значение RootNode
117 Записывает в RootNode->GraphNode->NodePosX значение -1 * GetInitialWidthOffset()
118 Записывает в RootNode->GraphNode->NodePosY значение GetInitialHeightOffset()
120 Возвращает *RootNode
```

<a id="sym-746881"></a>

## USoundCueTemplate::AddSoundNodeChild

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplate.h, строка 130 · function

```
void USoundCueTemplate::AddSoundNodeChild(USoundNode & InParentNode,USoundNode & InChildNode,int32 InputPinIndex,const FText * InputPinDisplayName=nullptr)
```

AST · строки 130–174

```
132 Вызывает check(InputPinIndex >= 0 && InputPinIndex <= InParentNode.GetMaxChildNodes())
134 Объявляет — const int32 NewChildNodeIndex = InParentNode.ChildNodes.Num();
135 Вызывает InParentNode.InsertChildNode(NewChildNodeIndex)
136 Записывает в InParentNode.ChildNodes[NewChildNodeIndex] значение &InChildNode
138 Объявляет — UEdGraphNode* OutNodeGraph = InParentNode.GetGraphNode();
139 Вызывает check(OutNodeGraph)
140 Объявляет — UEdGraphPin* OutputPin = nullptr;
141 Перебор — for (UEdGraphPin* ActivePin : InChildNode.GetGraphNode()->Pins)
143   Если (ActivePin->Direction == EGPD_Output)
145     Записывает в OutputPin значение ActivePin
146     Выходит из ближайшего цикла или switch — break;
149 Вызывает check(OutputPin)
151 Объявляет — UEdGraphPin* InputPin = nullptr;
152 Объявляет — int32 Inputs = 0;
153 Перебор — for (UEdGraphPin* ActivePin : OutNodeGraph->Pins)
155   Если (ActivePin && ActivePin->Direction == EGPD_Input)
157     Если (Inputs == InputPinIndex)
159       Записывает в InputPin значение ActivePin
160       Выходит из ближайшего цикла или switch — break;
162     Операция — Inputs++
166 Если (InputPin)
168   Если (InputPinDisplayName)
170     Записывает в InputPin->PinFriendlyName значение *InputPinDisplayName
172   Вызывает InputPin->MakeLinkTo(OutputPin)
```

<a id="sym-746882"></a>

## FSoundCueTemplateQualitySettingsNotifier::PostQualitySettingsUpdated

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplateSettings.h, строка 13 · prototype

```
void FSoundCueTemplateQualitySettingsNotifier::PostQualitySettingsUpdated() const
```

[Разбор связанной реализации](symbols-0747.md#sym-746842)

<a id="sym-746883"></a>

## FSoundCueTemplateQualitySettingsNotifier::OnAudioSettingsChanged

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplateSettings.h, строка 14 · prototype

```
void FSoundCueTemplateQualitySettingsNotifier::OnAudioSettingsChanged() const
```

[Разбор связанной реализации](symbols-0747.md#sym-746843)

<a id="sym-746884"></a>

## FSoundCueTemplateQualitySettings::FSoundCueTemplateQualitySettings

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplateSettings.h, строка 37 · prototype

```
FSoundCueTemplateQualitySettings::FSoundCueTemplateQualitySettings()
```

[Разбор связанной реализации](symbols-0747.md#sym-746844)

<a id="sym-746885"></a>

## USoundCueTemplateSettings::PostEditChangeChainProperty

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplateSettings.h, строка 51 · prototype

```
UE_API void USoundCueTemplateSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0747.md#sym-746849)

<a id="sym-746886"></a>

## USoundCueTemplateSettings::PostInitProperties

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplateSettings.h, строка 52 · prototype

```
UE_API void USoundCueTemplateSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0747.md#sym-746848)

<a id="sym-746887"></a>

## USoundCueTemplateSettings::RebuildQualityLevels

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplateSettings.h, строка 56 · prototype

```
UE_API bool USoundCueTemplateSettings::RebuildQualityLevels()
```

[Разбор связанной реализации](symbols-0747.md#sym-746850)

<a id="sym-746888"></a>

## USoundCueTemplateSettings::GetQualityLevelSettings

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplateSettings.h, строка 59 · prototype

```
UE_API const FSoundCueTemplateQualitySettings & USoundCueTemplateSettings::GetQualityLevelSettings(int32 Index) const
```

[Разбор связанной реализации](symbols-0747.md#sym-746847)

Комментарий исходника

```
Get the quality level settings at the provided level index
```

<a id="sym-746889"></a>

## USoundCueTemplateSettings::GetQualityLevelSettingsNum

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplateSettings.h, строка 60 · prototype

```
UE_API int32 USoundCueTemplateSettings::GetQualityLevelSettingsNum() const
```

[Разбор связанной реализации](symbols-0747.md#sym-746846)

<a id="sym-746890"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplatesModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(SoundCueTemplates,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-746891"></a>

## FSoundCueTemplatesModule::StartupModule

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplatesModule.h, строка 15 · prototype

```
void FSoundCueTemplatesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0747.md#sym-746852)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-746892"></a>

## FSoundCueTemplatesModule::ShutdownModule

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/Public/SoundCueTemplatesModule.h, строка 16 · prototype

```
void FSoundCueTemplatesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0747.md#sym-746853)

<a id="sym-746893"></a>

## UAssetDefinition_SoundCueTemplate::GetAssetCategories

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/AssetDefinition_SoundCueTemplate.cpp, строка 25 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundCueTemplate::GetAssetCategories() const
```

AST · строки 25–36

```
27 Объявляет — static const auto Pinned_Categories = { EAssetCategoryPaths::Audio };
28 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, LOCTEXT("AssetSoundCue_SubMenu", "Legacy")) };
30 Если (GetDefault<UAudioEditorSettings>()->bPinSoundCueTemplateInAssetMenu)
32   Возвращает Pinned_Categories
35 Возвращает Categories
```

<a id="sym-746894"></a>

## MenuExtension_SoundCueTemplate::ExecuteCopyToSoundCue

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/AssetDefinition_SoundCueTemplate.cpp, строка 43 · function

```
void MenuExtension_SoundCueTemplate::ExecuteCopyToSoundCue(const FToolMenuContext & MenuContext)
```

AST · строки 43–63

```
45 Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
47 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
49   Перебор — for (USoundCueTemplate* Object : Context->LoadSelectedObjects<USoundCueTemplate>())
51     Объявляет — FString Name;
52     Объявляет — FString PackagePath;
53     Вызывает AssetToolsModule.Get().CreateUniqueAssetName(Object->GetOutermost()->GetName(), TEXT(""), PackagePath, Name)
55     Если (USoundCueTemplateCopyFactory* Factory = NewObject<USoundCueTemplateCopyFactory>())
57       Записывает в Factory->SoundCueTemplate значение TWeakObjectPtr<USoundCueTemplate>(Object)
58       Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
59       Вызывает ContentBrowserModule.Get().CreateNewAsset(Name, FPackageName::GetLongPackagePath(PackagePath), USoundCue::StaticClass(), Factory)
```

<a id="sym-746895"></a>

## MenuExtension_SoundCueTemplate::ExecuteCreateSoundCueTemplate

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/AssetDefinition_SoundCueTemplate.cpp, строка 65 · function

```
void MenuExtension_SoundCueTemplate::ExecuteCreateSoundCueTemplate(const struct FToolMenuContext & MenuContext)
```

AST · строки 65–88

```
67 Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
69 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
71   Объявляет — TArray<USoundWave*> SoundWaves = Context->LoadSelectedObjectsIf<USoundWave>([](const FAssetData& AssetData) { return !AssetData.IsInstanceOf<USoundWaveProcedural>(); });
72   Если (!SoundWaves.IsEmpty())
74     Объявляет — FString PackagePath;
75     Объявляет — FString Name;
77     Вызывает AssetToolsModule.Get().CreateUniqueAssetName(SoundWaves[0]->GetOutermost()->GetName(), TEXT(""), PackagePath, Name)
79     Объявляет — USoundCueTemplateFactory* Factory = NewObject<USoundCueTemplateFactory>();
80     Записывает в Factory->SoundWaves значение TArray<TWeakObjectPtr<USoundWave>>(SoundWaves)
81     Вызывает Factory->ConfigureProperties()
82     Записывает в Name значение Factory->GetDefaultNewAssetName()
84     Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
85     Вызывает ContentBrowserModule.Get().CreateNewAsset(Name, FPackageName::GetLongPackagePath(PackagePath), USoundCueTemplate::StaticClass(), Factory)
```

<a id="sym-746896"></a>

## MenuExtension_SoundCueTemplate::ExecuteCreateSoundCueTemplate::__anon52e8829d0102

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/AssetDefinition_SoundCueTemplate.cpp, строка 71 · function

```
MenuExtension_SoundCueTemplate::ExecuteCreateSoundCueTemplate::__anon52e8829d0102(const FAssetData& AssetData)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — []
71 Возвращает !AssetData.IsInstanceOf<USoundWaveProcedural>()
```

<a id="sym-746897"></a>

## MenuExtension_SoundCueTemplate::CanCreateSoundCueTemplate

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/AssetDefinition_SoundCueTemplate.cpp, строка 90 · function

```
bool MenuExtension_SoundCueTemplate::CanCreateSoundCueTemplate(const FToolMenuContext & MenuContext)
```

AST · строки 90–103

```
92 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
94   Объявляет — const TArray<TSoftObjectPtr<USoundWaveProcedural>> SoundWaveProcedurals = Context->GetSelectedAssetSoftObjects<USoundWaveProcedural>();
96   Если (SoundWaveProcedurals.IsEmpty())
98     Возвращает true
102 Возвращает false
```

<a id="sym-746898"></a>

## MenuExtension_SoundCueTemplate::__anon52e8829d0202

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/AssetDefinition_SoundCueTemplate.cpp, строка 105 · function

```
MenuExtension_SoundCueTemplate::__anon52e8829d0202
```

Лямбда AST · строки 105–148

```
105 Захват лямбды — []
106 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); { const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(USoundWave::StaticClass()); FToolMenuSection* Section = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Sound"); check(Section); Section->AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const TAttribute<FText> Label = LOCTEXT("SoundWave_CreateSoundCueTemplate", "Create SoundCueTemplate"); const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_CreateSoundCueTemplateToolTip", "Creates a SoundCueTemplate from the selected sound waves."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCueTemplate); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&CanCreateSoundCueTemplate); InSection.AddMenuEntry("SoundWave_CreateSoundCueTemplate", Label, ToolTip, Icon, UIAction); })); } { const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(USoundCueTemplate::StaticClass()); FToolMenuSection* Section = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Sound"); Section->AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { { const TAttribute<FText> Label = LOCTEXT("SoundCueTemplate_CopyToSoundCue", "Copy To Sound Cue"); const TAttribute<FText> ToolTip = LOCTEXT("SoundCueTemplate_CopyToSoundCueTooltip", "Exports a Sound Cue Template to a Sound Cue."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCopyToSoundCue); InSection.AddMenuEntry("SoundCueTemplate_CopyToSoundCue", Label, ToolTip, Icon, UIAction); } } })); } }))
```

<a id="sym-746899"></a>

## MenuExtension_SoundCueTemplate::__anon52e8829d0202::__anon52e8829d0302

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/AssetDefinition_SoundCueTemplate.cpp, строка 107 · function

```
MenuExtension_SoundCueTemplate::__anon52e8829d0202::__anon52e8829d0302()
```

Лямбда AST · строки 107–147

```
106 Захват лямбды — []
108 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
111 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(USoundWave::StaticClass());
112 Объявляет — FToolMenuSection* Section = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Sound");
113 Вызывает check(Section)
114 Вызывает Section->AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const TAttribute<FText> Label = LOCTEXT("SoundWave_CreateSoundCueTemplate", "Create SoundCueTemplate"); const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_CreateSoundCueTemplateToolTip", "Creates a SoundCueTemplate from the selected sound waves."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCueTemplate); UIAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateStatic(&CanCreateSoundCueTemplate); InSection.AddMenuEntry("SoundWave_CreateSoundCueTemplate", Label, ToolTip, Icon, UIAction); }))
129 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(USoundCueTemplate::StaticClass());
130 Объявляет — FToolMenuSection* Section = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Sound");
131 Вызывает Section->AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { { const TAttribute<FText> Label = LOCTEXT("SoundCueTemplate_CopyToSoundCue", "Copy To Sound Cue"); const TAttribute<FText> ToolTip = LOCTEXT("SoundCueTemplate_CopyToSoundCueTooltip", "Exports a Sound Cue Template to a Sound Cue."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteCopyToSoundCue); InSection.AddMenuEntry("SoundCueTemplate_CopyToSoundCue", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-746900"></a>

## MenuExtension_SoundCueTemplate::__anon52e8829d0202::__anon52e8829d0302::__anon52e8829d0402

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/AssetDefinition_SoundCueTemplate.cpp, строка 115 · function

```
MenuExtension_SoundCueTemplate::__anon52e8829d0202::__anon52e8829d0302::__anon52e8829d0402(FToolMenuSection& InSection)
```

Лямбда AST · строки 115–124

```
114 Захват лямбды — []
116 Объявляет — const TAttribute<FText> Label = LOCTEXT("SoundWave_CreateSoundCueTemplate", "Create SoundCueTemplate");
117 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_CreateSoundCueTemplateToolTip", "Creates a SoundCueTemplate from the selected sound waves.");
118 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue");
120 Объявляет — FToolUIAction UIAction;
121 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCreateSoundCueTemplate)
122 Записывает в UIAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateStatic(&CanCreateSoundCueTemplate)
123 Вызывает InSection.AddMenuEntry("SoundWave_CreateSoundCueTemplate", Label, ToolTip, Icon, UIAction)
```

<a id="sym-746901"></a>

## MenuExtension_SoundCueTemplate::__anon52e8829d0202::__anon52e8829d0302::__anon52e8829d0502

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/AssetDefinition_SoundCueTemplate.cpp, строка 132 · function

```
MenuExtension_SoundCueTemplate::__anon52e8829d0202::__anon52e8829d0302::__anon52e8829d0502(FToolMenuSection& InSection)
```

Лямбда AST · строки 132–145

```
131 Захват лямбды — []
133 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
136   Объявляет — const TAttribute<FText> Label = LOCTEXT("SoundCueTemplate_CopyToSoundCue", "Copy To Sound Cue");
137   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SoundCueTemplate_CopyToSoundCueTooltip", "Exports a Sound Cue Template to a Sound Cue.");
138   Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue");
140   Объявляет — FToolUIAction UIAction;
141   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteCopyToSoundCue)
142   Вызывает InSection.AddMenuEntry("SoundCueTemplate_CopyToSoundCue", Label, ToolTip, Icon, UIAction)
```

<a id="sym-746902"></a>

## UAssetDefinition_SoundCueTemplate::GetAssetDisplayName

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/AssetDefinition_SoundCueTemplate.h, строка 22 · function

```
FText UAssetDefinition_SoundCueTemplate::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SoundCueTemplate", "Sound Cue Template". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SoundCueTemplate", "Sound Cue Template")
```

<a id="sym-746903"></a>

## UAssetDefinition_SoundCueTemplate::GetAssetColor

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/AssetDefinition_SoundCueTemplate.h, строка 23 · function

```
FLinearColor UAssetDefinition_SoundCueTemplate::GetAssetColor() const
```

AST · строки 23–23

```
23 Возвращает FLinearColor(FColor(255, 0, 0))
```

<a id="sym-746904"></a>

## UAssetDefinition_SoundCueTemplate::GetAssetClass

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/AssetDefinition_SoundCueTemplate.h, строка 24 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SoundCueTemplate::GetAssetClass() const
```

Возвращает результат USoundCueTemplate::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает USoundCueTemplate::StaticClass()
```

<a id="sym-746905"></a>

## UAssetDefinition_SoundCueTemplate::GetAssetCategories

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/AssetDefinition_SoundCueTemplate.h, строка 25 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundCueTemplate::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0747.md#sym-746893)

<a id="sym-746906"></a>

## FSoundCueTemplateAssetParentFilter::IsClassAllowed

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/SoundCueTemplateClassFilter.h, строка 17 · function

```
bool FSoundCueTemplateAssetParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 17–20

```
19 Возвращает !InClass->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-746907"></a>

## FSoundCueTemplateAssetParentFilter::IsUnloadedClassAllowed

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/SoundCueTemplateClassFilter.h, строка 22 · function

```
bool FSoundCueTemplateAssetParentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 22–25

```
24 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-746908"></a>

## USoundCueTemplateCopyFactory::USoundCueTemplateCopyFactory

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/SoundCueTemplateFactory.cpp, строка 14 · function

```
USoundCueTemplateCopyFactory::USoundCueTemplateCopyFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–22

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в SupportedClass значение USoundCue::StaticClass()
19 Записывает в bCreateNew значение false
20 Записывает в bEditorImport значение false
21 Записывает в bEditAfterNew значение true
```

<a id="sym-746909"></a>

## USoundCueTemplateCopyFactory::FactoryCreateNew

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/SoundCueTemplateFactory.cpp, строка 24 · function

```
UObject * USoundCueTemplateCopyFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 24–36

```
26 Если (SoundCueTemplate.IsValid())
28   Если (USoundCue* NewCue = NewObject<USoundCue>(InParent, Name, Flags))
30     Вызывает SoundCueTemplate.Get()->RebuildGraph(*NewCue)
31     Возвращает NewCue
35 Возвращает nullptr
```

<a id="sym-746910"></a>

## USoundCueTemplateFactory::USoundCueTemplateFactory

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/SoundCueTemplateFactory.cpp, строка 38 · function

```
USoundCueTemplateFactory::USoundCueTemplateFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 38–47

```
39 Инициализирует — : Super(ObjectInitializer)
41 Записывает в SupportedClass значение USoundCueTemplate::StaticClass()
43 Записывает в bCreateNew значение true
44 Записывает в bEditorImport значение false
45 Записывает в bEditAfterNew значение true
46 Записывает в SoundCueTemplateClass значение nullptr
```

<a id="sym-746911"></a>

## USoundCueTemplateFactory::ConfigureProperties

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/SoundCueTemplateFactory.cpp, строка 49 · function

```
bool USoundCueTemplateFactory::ConfigureProperties()
```

AST · строки 49–74

```
51 Записывает в SoundCueTemplateClass значение nullptr
54 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
56 Объявляет — TSharedPtr<FSoundCueTemplateAssetParentFilter> Filter = MakeShared<FSoundCueTemplateAssetParentFilter>();
57 Записывает в Filter->DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_HideDropDown
58 Вызывает Filter->AllowedChildrenOfClasses.Add(USoundCueTemplate::StaticClass())
60 Объявляет — FClassViewerInitializationOptions Options;
61 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
62 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
64 Объявляет — const FText TitleText = LOCTEXT("CreateSoundCueTemplateOfType", "Pick Type of SoundCueTemplate");
65 Объявляет — UClass* ChosenClass = nullptr;
67 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, USoundCueTemplate::StaticClass());
69 Если (bPressedOk)
71   Записывает в SoundCueTemplateClass значение ChosenClass
73 Возвращает bPressedOk
```

<a id="sym-746912"></a>

## USoundCueTemplateFactory::FactoryCreateNew

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/SoundCueTemplateFactory.cpp, строка 76 · function

```
UObject * USoundCueTemplateFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 76–98

```
78 Если (SoundCueTemplateClass != nullptr)
80   Если (USoundCueTemplate* NewSoundCueTemplate = NewObject<USoundCueTemplate>(InParent, SoundCueTemplateClass, Name, Flags))
82     Вызывает NewSoundCueTemplate->LoadTemplateDefaultSettings()
84     Если (SoundWaves.Num())
86       Вызывает NewSoundCueTemplate->AddSoundWaves(SoundWaves)
89     Вызывает NewSoundCueTemplate->RebuildGraph(*NewSoundCueTemplate)
91     Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("SoundCueTemplates.TemplateCreated"))
93     Возвращает NewSoundCueTemplate
97 Возвращает nullptr
```

<a id="sym-746913"></a>

## USoundCueTemplateFactory::GetDefaultNewAssetName

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/SoundCueTemplateFactory.cpp, строка 100 · function

```
FString USoundCueTemplateFactory::GetDefaultNewAssetName() const
```

AST · строки 100–119

```
102 Если (SoundCueTemplateClass)
104   Объявляет — FString TemplatePrefix;
105   Если (const USoundCueTemplate* TemplateCDO = SoundCueTemplateClass.GetDefaultObject())
107     Записывает в TemplatePrefix значение TemplateCDO->GenerateDefaultNewAssetName(SoundWaves)
110   Если (TemplatePrefix.IsEmpty())
112     Вызывает SoundCueTemplateClass->GetName(TemplatePrefix)
115   Возвращает TemplatePrefix + FString(TEXT("_"))
118 Возвращает Super::GetDefaultNewAssetName()
```

<a id="sym-746914"></a>

## USoundCueTemplateClassTemplate::USoundCueTemplateClassTemplate

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/SoundCueTemplateFactory.cpp, строка 121 · function

```
USoundCueTemplateClassTemplate::USoundCueTemplateClassTemplate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 121–126

```
122 Инициализирует — : UPluginClassTemplate(ObjectInitializer)
124 Записывает в PluginName значение TEXT("SoundCueTemplates")
125 Вызывает SetGeneratedBaseClass(USoundCueTemplate::StaticClass())
```

<a id="sym-746915"></a>

## FSoundCueTemplatesEditorModule::StartupModule

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/SoundCueTemplatesEditorModule.cpp, строка 7 · function

```
void FSoundCueTemplatesEditorModule::StartupModule()
```

Передаёт управление LLM_SCOPE с аргументами ELLMTag::AudioMisc. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
```

<a id="sym-746916"></a>

## FSoundCueTemplatesEditorModule::ShutdownModule

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/SoundCueTemplatesEditorModule.cpp, строка 12 · function

```
void FSoundCueTemplatesEditorModule::ShutdownModule()
```

AST · строки 12–16

```
14 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
15 Вызывает UToolMenus::UnregisterOwner(UE_MODULE_NAME)
```

<a id="sym-746917"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Private/SoundCueTemplatesEditorModule.cpp, строка 18 · prototype

```
IMPLEMENT_MODULE(FSoundCueTemplatesEditorModule,SoundCueTemplatesEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-746918"></a>

## USoundCueTemplateCopyFactory::FactoryCreateNew

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Public/SoundCueTemplateFactory.h, строка 19 · prototype

```
UObject * USoundCueTemplateCopyFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0747.md#sym-746909)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-746919"></a>

## USoundCueTemplateFactory::ConfigureProperties

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Public/SoundCueTemplateFactory.h, строка 39 · prototype

```
bool USoundCueTemplateFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0747.md#sym-746911)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-746920"></a>

## USoundCueTemplateFactory::FactoryCreateNew

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Public/SoundCueTemplateFactory.h, строка 40 · prototype

```
UObject * USoundCueTemplateFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0747.md#sym-746912)

<a id="sym-746921"></a>

## USoundCueTemplateFactory::GetDefaultNewAssetName

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Public/SoundCueTemplateFactory.h, строка 41 · prototype

```
FString USoundCueTemplateFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0747.md#sym-746913)

<a id="sym-746922"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Public/SoundCueTemplatesEditorModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(SoundCueTemplatesEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-746923"></a>

## FSoundCueTemplatesEditorModule::StartupModule

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Public/SoundCueTemplatesEditorModule.h, строка 14 · prototype

```
void FSoundCueTemplatesEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0747.md#sym-746915)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-746924"></a>

## FSoundCueTemplatesEditorModule::ShutdownModule

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/Public/SoundCueTemplatesEditorModule.h, строка 15 · prototype

```
void FSoundCueTemplatesEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0747.md#sym-746916)

<a id="sym-746925"></a>

## FAmbisonicsSoundfieldEncoder::~FAmbisonicsSoundfieldEncoder

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 25 · function

```
FAmbisonicsSoundfieldEncoder::~FAmbisonicsSoundfieldEncoder()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-746926"></a>

## FAmbisonicsSoundfieldEncoder::Encode

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 28 · function

```
void FAmbisonicsSoundfieldEncoder::Encode(const FSoundfieldEncoderInputData & InputData,ISoundfieldAudioPacket & OutputData)
```

AST · строки 28–32

```
30 Вызывает OutputData.Reset()
31 Вызывает EncodeAndMixIn(InputData, OutputData)
```

<a id="sym-746927"></a>

## FAmbisonicsSoundfieldEncoder::EncodeAndMixIn

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 35 · function

```
void FAmbisonicsSoundfieldEncoder::EncodeAndMixIn(const FSoundfieldEncoderInputData & InputData,ISoundfieldAudioPacket & OutputData)
```

AST · строки 35–43

```
37 Объявляет — const Audio::AlignedFloatBuffer& InputAudio = InputData.AudioBuffer;
38 Объявляет — const FSoundfieldSpeakerPositionalData& PositionalData = InputData.PositionalData;
39 Объявляет — const FAmbisonicsSoundfieldSettings& Settings = DowncastSoundfieldRef<const FAmbisonicsSoundfieldSettings>(InputData.InputSettings);
40 Объявляет — FAmbisonicsSoundfieldBuffer& Output = DowncastSoundfieldRef<FAmbisonicsSoundfieldBuffer>(OutputData);
42 Вызывает Encoder.EncodeAudioDirectlyFromOutputPositions(InputAudio, PositionalData, Settings, Output)
```

<a id="sym-746928"></a>

## FAmbisonicsSoundfieldDecoder::~FAmbisonicsSoundfieldDecoder

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 56 · function

```
FAmbisonicsSoundfieldDecoder::~FAmbisonicsSoundfieldDecoder()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-746929"></a>

## FAmbisonicsSoundfieldDecoder::Decode

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 58 · function

```
void FAmbisonicsSoundfieldDecoder::Decode(const FSoundfieldDecoderInputData & InputData,FSoundfieldDecoderOutputData & OutputData)
```

AST · строки 58–74

```
60 Объявляет — const FAmbisonicsSoundfieldBuffer& InputAudio = DowncastSoundfieldRef<const FAmbisonicsSoundfieldBuffer>(InputData.SoundfieldBuffer);
61 Объявляет — const FSoundfieldSpeakerPositionalData& OutputPositions = InputData.PositionalData;
62 Объявляет — Audio::AlignedFloatBuffer& OutputAudio = OutputData.AudioBuffer;
64 Объявляет — const FAmbisonicsSoundfieldBuffer* AudioToDecode = &InputAudio;
66 Если (VirtualIntermediateChannelsCvar)
68   Вызывает Decoder.DecodeAudioToSevenOneAndDownmixToDevice(*AudioToDecode, OutputPositions, OutputAudio)
70 Иначе
72   Вызывает Decoder.DecodeAudioDirectlyToDeviceOutputPositions(*AudioToDecode, OutputPositions, OutputAudio)
```

<a id="sym-746930"></a>

## FAmbisonicsSoundfieldDecoder::DecodeAndMixIn

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 77 · function

```
void FAmbisonicsSoundfieldDecoder::DecodeAndMixIn(const FSoundfieldDecoderInputData & InputData,FSoundfieldDecoderOutputData & OutputData)
```

AST · строки 77–98

```
79 Объявляет — const FAmbisonicsSoundfieldBuffer& InputAudio = DowncastSoundfieldRef<const FAmbisonicsSoundfieldBuffer>(InputData.SoundfieldBuffer);
80 Объявляет — const FSoundfieldSpeakerPositionalData& OutputPositions = InputData.PositionalData;
81 Объявляет — Audio::AlignedFloatBuffer& OutputAudio = OutputData.AudioBuffer;
83 Объявляет — const FAmbisonicsSoundfieldBuffer* AudioToDecode = &InputAudio;
85 Вызывает DecoderOutputBuffer.Reset()
86 Вызывает DecoderOutputBuffer.AddUninitialized(OutputData.AudioBuffer.Num())
88 Если (VirtualIntermediateChannelsCvar)
90   Вызывает Decoder.DecodeAudioToSevenOneAndDownmixToDevice(*AudioToDecode, OutputPositions, DecoderOutputBuffer)
92 Иначе
94   Вызывает Decoder.DecodeAudioDirectlyToDeviceOutputPositions(*AudioToDecode, OutputPositions, DecoderOutputBuffer)
97 Вызывает Audio::ArrayMixIn(DecoderOutputBuffer, OutputAudio)
```

<a id="sym-746931"></a>

## FAmbisonicsOrderConverter::Transcode

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 110 · function

```
void FAmbisonicsOrderConverter::Transcode(const ISoundfieldAudioPacket & InputData,const ISoundfieldEncodingSettingsProxy & InputSettings,ISoundfieldAudioPacket & OutputData,const ISoundfieldEncodingSettingsProxy & OutputSettings)
```

AST · строки 110–140

```
112 Объявляет — const FAmbisonicsSoundfieldBuffer& InputAudio = DowncastSoundfieldRef<const FAmbisonicsSoundfieldBuffer>(InputData);
113 Объявляет — const FAmbisonicsSoundfieldSettings& InAudioSettings = DowncastSoundfieldRef<const FAmbisonicsSoundfieldSettings>(InputSettings);
115 Объявляет — FAmbisonicsSoundfieldBuffer& OutputAudio = DowncastSoundfieldRef<FAmbisonicsSoundfieldBuffer>(OutputData);
116 Объявляет — const FAmbisonicsSoundfieldSettings& OutAudioSettings = DowncastSoundfieldRef<const FAmbisonicsSoundfieldSettings>(OutputSettings);
119 Объявляет — const int32 InNumChannels = (InAudioSettings.Order + 1) * (InAudioSettings.Order + 1);
120 Объявляет — const int32 OutNumChannels = (OutAudioSettings.Order + 1) * (OutAudioSettings.Order + 1);
121 Вызывает check(InputAudio.NumChannels == InNumChannels)
123 Объявляет — const int32 InNumFrames = InputAudio.AudioBuffer.Num() / InputAudio.NumChannels;
124 Вызывает OutputAudio.Reset()
125 Записывает в OutputAudio.NumChannels значение OutNumChannels
126 Вызывает OutputAudio.AudioBuffer.Reset()
127 Вызывает OutputAudio.AudioBuffer.AddZeroed(InNumFrames * OutNumChannels)
129 Объявляет — const int32 NumChannelsToCopy = FMath::Min(InNumChannels, OutNumChannels);
131 Цикл — for (int32 FrameIndex = 0; FrameIndex < InNumFrames; FrameIndex++)
133   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannelsToCopy; ChannelIndex++)
135     Объявляет — const int32 InputIndex = FrameIndex * InNumChannels + ChannelIndex;
136     Объявляет — const int32 OutputIndex = FrameIndex * OutNumChannels + ChannelIndex;
137     Записывает в OutputAudio.AudioBuffer[OutputIndex] значение InputAudio.AudioBuffer[InputIndex]
```

<a id="sym-746932"></a>

## FAmbisonicsOrderConverter::TranscodeAndMixIn

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 143 · function

```
void FAmbisonicsOrderConverter::TranscodeAndMixIn(const ISoundfieldAudioPacket & InputData,const ISoundfieldEncodingSettingsProxy & InputSettings,ISoundfieldAudioPacket & PacketToSumTo,const ISoundfieldEncodingSettingsProxy & OutputSettings)
```

AST · строки 143–174

```
145 Объявляет — const FAmbisonicsSoundfieldBuffer& InputAudio = DowncastSoundfieldRef<const FAmbisonicsSoundfieldBuffer>(InputData);
146 Объявляет — const FAmbisonicsSoundfieldSettings& InAudioSettings = DowncastSoundfieldRef<const FAmbisonicsSoundfieldSettings>(InputSettings);
148 Объявляет — FAmbisonicsSoundfieldBuffer& OutputAudio = DowncastSoundfieldRef<FAmbisonicsSoundfieldBuffer>(PacketToSumTo);
149 Объявляет — const FAmbisonicsSoundfieldSettings& OutAudioSettings = DowncastSoundfieldRef<const FAmbisonicsSoundfieldSettings>(OutputSettings);
152 Объявляет — const int32 InNumChannels = (InAudioSettings.Order + 1) * (InAudioSettings.Order + 1);
153 Объявляет — const int32 OutNumChannels = (OutAudioSettings.Order + 1) * (OutAudioSettings.Order + 1);
154 Вызывает check(InputAudio.NumChannels == InNumChannels)
155 Вызывает check(OutputAudio.NumChannels == OutNumChannels)
158 Объявляет — const int32 InNumFrames = InputAudio.AudioBuffer.Num() / InputAudio.NumChannels;
159 Объявляет — const int32 OutNumFrames = OutputAudio.AudioBuffer.Num() / OutputAudio.NumChannels;
160 Вызывает check(InNumFrames == OutNumFrames)
162 Объявляет — const int32 NumChannelsToCopy = FMath::Min(InNumChannels, OutNumChannels);
165 Цикл — for (int32 FrameIndex = 0; FrameIndex < InNumFrames; FrameIndex++)
167   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannelsToCopy; ChannelIndex++)
169     Объявляет — const int32 InputIndex = FrameIndex * InNumChannels + ChannelIndex;
170     Объявляет — const int32 OutputIndex = FrameIndex * OutNumChannels + ChannelIndex;
171     Обновляет OutputAudio.AudioBuffer[OutputIndex] операцией += с InputAudio.AudioBuffer[InputIndex]
```

<a id="sym-746933"></a>

## FAmbisonicsMixer::FAmbisonicsMixer

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 187 · function

```
FAmbisonicsMixer::FAmbisonicsMixer()
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-746934"></a>

## FAmbisonicsMixer::MixTogether

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 189 · function

```
void FAmbisonicsMixer::MixTogether(const FSoundfieldMixerInputData & InputData,ISoundfieldAudioPacket & PacketToSumTo)
```

AST · строки 189–216

```
191 Объявляет — const FAmbisonicsSoundfieldBuffer& InAudio = DowncastSoundfieldRef<const FAmbisonicsSoundfieldBuffer>(InputData.InputPacket);
192 Объявляет — FAmbisonicsSoundfieldBuffer& OutAudio = DowncastSoundfieldRef<FAmbisonicsSoundfieldBuffer>(PacketToSumTo);
195 Если (OutAudio.NumChannels == 0)
197   Записывает в OutAudio.NumChannels значение InAudio.NumChannels
198   Вызывает OutAudio.AudioBuffer.Reset()
199   Вызывает OutAudio.AudioBuffer.AddZeroed(InAudio.AudioBuffer.Num())
202 Если (RotatedAudio.NumChannels == 0)
204   Записывает в RotatedAudio.NumChannels значение InAudio.NumChannels
205   Вызывает RotatedAudio.AudioBuffer.Reset()
206   Вызывает RotatedAudio.AudioBuffer.AddZeroed(InAudio.AudioBuffer.Num())
209 Вызывает check(OutAudio.NumChannels == InAudio.NumChannels)
210 Вызывает check(InAudio.AudioBuffer.Num() == OutAudio.AudioBuffer.Num())
212 Объявляет — const FQuat AmountToRotateBy = InAudio.Rotation.Inverse();
213 Объявляет — const FQuat PreviousAmountRotatedBy = InAudio.PreviousRotation.Inverse();
214 Вызывает FSoundFieldDecoder::RotateFirstOrderAmbisonicsBed(InAudio, RotatedAudio, AmountToRotateBy, PreviousAmountRotatedBy)
215 Вызывает Audio::ArrayMixIn(RotatedAudio.AudioBuffer, OutAudio.AudioBuffer, InputData.SendLevel)
```

<a id="sym-746935"></a>

## FAmbisonicsSoundfieldFormat::FAmbisonicsSoundfieldFormat

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 219 · function

```
FAmbisonicsSoundfieldFormat::FAmbisonicsSoundfieldFormat()
```

Передаёт управление ISoundfieldFactory::RegisterSoundfieldFormat с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает ISoundfieldFactory::RegisterSoundfieldFormat(this)
```

<a id="sym-746936"></a>

## FAmbisonicsSoundfieldFormat::~FAmbisonicsSoundfieldFormat

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 224 · function

```
FAmbisonicsSoundfieldFormat::~FAmbisonicsSoundfieldFormat()
```

Передаёт управление ISoundfieldFactory::UnregisterSoundfieldFormat с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает ISoundfieldFactory::UnregisterSoundfieldFormat(this)
```

<a id="sym-746937"></a>

## FAmbisonicsSoundfieldFormat::GetSoundfieldFormatName

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 229 · function

```
FName FAmbisonicsSoundfieldFormat::GetSoundfieldFormatName()
```

Возвращает результат GetUnrealAmbisonicsFormatName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает GetUnrealAmbisonicsFormatName()
```

<a id="sym-746938"></a>

## FAmbisonicsSoundfieldFormat::CreateEncoderStream

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 234 · function

```
TUniquePtr<ISoundfieldEncoderStream> FAmbisonicsSoundfieldFormat::CreateEncoderStream(const FAudioPluginInitializationParams & InitInfo,const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

AST · строки 234–237

```
236 Возвращает TUniquePtr<ISoundfieldEncoderStream>(new FAmbisonicsSoundfieldEncoder())
```

<a id="sym-746939"></a>

## FAmbisonicsSoundfieldFormat::CreateDecoderStream

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 239 · function

```
TUniquePtr<ISoundfieldDecoderStream> FAmbisonicsSoundfieldFormat::CreateDecoderStream(const FAudioPluginInitializationParams & InitInfo,const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

AST · строки 239–242

```
241 Возвращает TUniquePtr<ISoundfieldDecoderStream>(new FAmbisonicsSoundfieldDecoder())
```

<a id="sym-746940"></a>

## FAmbisonicsSoundfieldFormat::CreateTranscoderStream

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 244 · function

```
TUniquePtr<ISoundfieldTranscodeStream> FAmbisonicsSoundfieldFormat::CreateTranscoderStream(const FName SourceFormat,const ISoundfieldEncodingSettingsProxy & InitialSourceSettings,const FName DestinationFormat,const ISoundfieldEncodingSettingsProxy & InitialDestinationSettings,const FAudioPluginInitializationParams & InitInfo)
```

AST · строки 244–250

```
247 Вызывает check(SourceFormat == GetSoundfieldFormatName())
248 Вызывает check(DestinationFormat == GetSoundfieldFormatName())
249 Возвращает TUniquePtr<ISoundfieldTranscodeStream>(new FAmbisonicsOrderConverter())
```

<a id="sym-746941"></a>

## FAmbisonicsSoundfieldFormat::CreateMixerStream

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 252 · function

```
TUniquePtr<ISoundfieldMixerStream> FAmbisonicsSoundfieldFormat::CreateMixerStream(const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

AST · строки 252–256

```
254 Вызывает Audio::Analytics::RecordEvent_Usage("SoundFields.MixerStreamCreated")
255 Возвращает TUniquePtr<ISoundfieldMixerStream>(new FAmbisonicsMixer())
```

<a id="sym-746942"></a>

## FAmbisonicsSoundfieldFormat::CreateEmptyPacket

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 258 · function

```
TUniquePtr<ISoundfieldAudioPacket> FAmbisonicsSoundfieldFormat::CreateEmptyPacket()
```

AST · строки 258–261

```
260 Возвращает TUniquePtr<ISoundfieldAudioPacket>(new FAmbisonicsSoundfieldBuffer())
```

<a id="sym-746943"></a>

## FAmbisonicsSoundfieldFormat::IsTranscodeRequiredBetweenSettings

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 263 · function

```
bool FAmbisonicsSoundfieldFormat::IsTranscodeRequiredBetweenSettings(const ISoundfieldEncodingSettingsProxy & SourceSettings,const ISoundfieldEncodingSettingsProxy & DestinationSettings)
```

AST · строки 263–270

```
265 Объявляет — const FAmbisonicsSoundfieldSettings& SourceAmbiSettings = DowncastSoundfieldRef<const FAmbisonicsSoundfieldSettings>(SourceSettings);
266 Объявляет — const FAmbisonicsSoundfieldSettings& DestAmbiSettings = DowncastSoundfieldRef<const FAmbisonicsSoundfieldSettings>(DestinationSettings);
269 Возвращает SourceAmbiSettings.Order != DestAmbiSettings.Order
```

<a id="sym-746944"></a>

## FAmbisonicsSoundfieldFormat::CanTranscodeFromSoundfieldFormat

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 272 · function

```
bool FAmbisonicsSoundfieldFormat::CanTranscodeFromSoundfieldFormat(FName InputFormat,const ISoundfieldEncodingSettingsProxy & InputEncodingSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 272–275

```
274 Возвращает false
```

<a id="sym-746945"></a>

## FAmbisonicsSoundfieldFormat::GetCustomEncodingSettingsClass

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 277 · function

```
UClass * FAmbisonicsSoundfieldFormat::GetCustomEncodingSettingsClass() const
```

Возвращает результат UAmbisonicsEncodingSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает UAmbisonicsEncodingSettings::StaticClass()
```

<a id="sym-746946"></a>

## FAmbisonicsSoundfieldFormat::GetDefaultEncodingSettings

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 282 · function

```
USoundfieldEncodingSettingsBase * FAmbisonicsSoundfieldFormat::GetDefaultEncodingSettings()
```

AST · строки 282–286

```
284 Вызывает check(IsInGameThread() || IsInAudioThread())
285 Возвращает GetMutableDefault<UAmbisonicsEncodingSettings>()
```

<a id="sym-746947"></a>

## FAmbisonicsSoundfieldFormat::CanTranscodeToSoundfieldFormat

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 288 · function

```
bool FAmbisonicsSoundfieldFormat::CanTranscodeToSoundfieldFormat(FName DestinationFormat,const ISoundfieldEncodingSettingsProxy & DestinationEncodingSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 288–291

```
290 Возвращает false
```

<a id="sym-746948"></a>

## UAmbisonicsEncodingSettings::GetProxy

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFields.cpp, строка 294 · function

```
TUniquePtr<ISoundfieldEncodingSettingsProxy> UAmbisonicsEncodingSettings::GetProxy() const
```

AST · строки 294–299

```
296 Объявляет — FAmbisonicsSoundfieldSettings* Proxy = new FAmbisonicsSoundfieldSettings();
297 Записывает в Proxy->Order значение FMath::Clamp(AmbisonicsOrder, 1, 5)
298 Возвращает TUniquePtr<ISoundfieldEncodingSettingsProxy>(Proxy)
```

<a id="sym-746949"></a>

## FSoundFieldsModule::StartupModule

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFieldsModule.cpp, строка 7 · function

```
void FSoundFieldsModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-746950"></a>

## FSoundFieldsModule::ShutdownModule

Plugins/Runtime/SoundFields/Source/SoundFields/Private/SoundFieldsModule.cpp, строка 11 · function

```
void FSoundFieldsModule::ShutdownModule()
```

AST · строки 11–14

```
12 Пустое тело функции.
```

<a id="sym-746951"></a>

## UAmbisonicsEncodingSettings::GetProxy

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFields.h, строка 21 · prototype

```
UE_API TUniquePtr<ISoundfieldEncodingSettingsProxy> UAmbisonicsEncodingSettings::GetProxy() const
```

[Разбор связанной реализации](symbols-0747.md#sym-746948)

<a id="sym-746952"></a>

## FAmbisonicsSoundfieldFormat::FAmbisonicsSoundfieldFormat

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFields.h, строка 30 · prototype

```
FAmbisonicsSoundfieldFormat::FAmbisonicsSoundfieldFormat()
```

[Разбор связанной реализации](symbols-0747.md#sym-746935)

<a id="sym-746953"></a>

## FAmbisonicsSoundfieldFormat::~FAmbisonicsSoundfieldFormat

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFields.h, строка 33 · prototype

```
FAmbisonicsSoundfieldFormat::~FAmbisonicsSoundfieldFormat()
```

[Разбор связанной реализации](symbols-0747.md#sym-746936)

Комментарий исходника

```
dtor
```

<a id="sym-746954"></a>

## FAmbisonicsSoundfieldFormat::GetSoundfieldFormatName

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFields.h, строка 36 · prototype

```
FName FAmbisonicsSoundfieldFormat::GetSoundfieldFormatName()
```

[Разбор связанной реализации](symbols-0747.md#sym-746937)

Комментарий исходника

```
Begin ISoundfieldFactory
```

<a id="sym-746955"></a>

## FAmbisonicsSoundfieldFormat::CreateEncoderStream

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFields.h, строка 37 · prototype

```
TUniquePtr<ISoundfieldEncoderStream> FAmbisonicsSoundfieldFormat::CreateEncoderStream(const FAudioPluginInitializationParams & InitInfo,const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

[Разбор связанной реализации](symbols-0747.md#sym-746938)

<a id="sym-746956"></a>

## FAmbisonicsSoundfieldFormat::CreateDecoderStream

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFields.h, строка 38 · prototype

```
TUniquePtr<ISoundfieldDecoderStream> FAmbisonicsSoundfieldFormat::CreateDecoderStream(const FAudioPluginInitializationParams & InitInfo,const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

[Разбор связанной реализации](symbols-0747.md#sym-746939)

<a id="sym-746957"></a>

## FAmbisonicsSoundfieldFormat::CreateTranscoderStream

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFields.h, строка 39 · prototype

```
TUniquePtr<ISoundfieldTranscodeStream> FAmbisonicsSoundfieldFormat::CreateTranscoderStream(const FName SourceFormat,const ISoundfieldEncodingSettingsProxy & InitialSourceSettings,const FName DestinationFormat,const ISoundfieldEncodingSettingsProxy & InitialDestinationSettings,const FAudioPluginInitializationParams & InitInfo)
```

[Разбор связанной реализации](symbols-0747.md#sym-746940)

<a id="sym-746958"></a>

## FAmbisonicsSoundfieldFormat::CreateMixerStream

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFields.h, строка 40 · prototype

```
TUniquePtr<ISoundfieldMixerStream> FAmbisonicsSoundfieldFormat::CreateMixerStream(const ISoundfieldEncodingSettingsProxy & InitialSettings)
```

[Разбор связанной реализации](symbols-0747.md#sym-746941)

<a id="sym-746959"></a>

## FAmbisonicsSoundfieldFormat::CreateEmptyPacket

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFields.h, строка 41 · prototype

```
TUniquePtr<ISoundfieldAudioPacket> FAmbisonicsSoundfieldFormat::CreateEmptyPacket()
```

[Разбор связанной реализации](symbols-0747.md#sym-746942)

<a id="sym-746960"></a>

## FAmbisonicsSoundfieldFormat::IsTranscodeRequiredBetweenSettings

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFields.h, строка 42 · prototype

```
bool FAmbisonicsSoundfieldFormat::IsTranscodeRequiredBetweenSettings(const ISoundfieldEncodingSettingsProxy & SourceSettings,const ISoundfieldEncodingSettingsProxy & DestinationSettings)
```

[Разбор связанной реализации](symbols-0747.md#sym-746943)

<a id="sym-746961"></a>

## FAmbisonicsSoundfieldFormat::CanTranscodeFromSoundfieldFormat

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFields.h, строка 43 · prototype

```
bool FAmbisonicsSoundfieldFormat::CanTranscodeFromSoundfieldFormat(FName InputFormat,const ISoundfieldEncodingSettingsProxy & InputEncodingSettings)
```

[Разбор связанной реализации](symbols-0747.md#sym-746944)

<a id="sym-746962"></a>

## FAmbisonicsSoundfieldFormat::GetCustomEncodingSettingsClass

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFields.h, строка 44 · prototype

```
UClass * FAmbisonicsSoundfieldFormat::GetCustomEncodingSettingsClass() const
```

[Разбор связанной реализации](symbols-0747.md#sym-746945)

<a id="sym-746963"></a>

## FAmbisonicsSoundfieldFormat::GetDefaultEncodingSettings

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFields.h, строка 45 · prototype

```
USoundfieldEncodingSettingsBase * FAmbisonicsSoundfieldFormat::GetDefaultEncodingSettings()
```

[Разбор связанной реализации](symbols-0747.md#sym-746946)

<a id="sym-746964"></a>

## FAmbisonicsSoundfieldFormat::CanTranscodeToSoundfieldFormat

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFields.h, строка 46 · prototype

```
bool FAmbisonicsSoundfieldFormat::CanTranscodeToSoundfieldFormat(FName DestinationFormat,const ISoundfieldEncodingSettingsProxy & DestinationEncodingSettings)
```

[Разбор связанной реализации](symbols-0747.md#sym-746947)

<a id="sym-746965"></a>

## FSoundFieldsModule::StartupModule

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFieldsModule.h, строка 11 · prototype

```
void FSoundFieldsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0747.md#sym-746949)

<a id="sym-746966"></a>

## FSoundFieldsModule::ShutdownModule

Plugins/Runtime/SoundFields/Source/SoundFields/Public/SoundFieldsModule.h, строка 13 · prototype

```
void FSoundFieldsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0747.md#sym-746950)

<a id="sym-746967"></a>

## USoundMod::Serialize

Plugins/Runtime/SoundMod/Source/SoundMod/Classes/SoundMod.h, строка 37 · prototype

```
void USoundMod::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0747.md#sym-746972)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-746968"></a>

## USoundMod::IsPlayable

Plugins/Runtime/SoundMod/Source/SoundMod/Classes/SoundMod.h, строка 41 · prototype

```
bool USoundMod::IsPlayable() const
```

[Разбор связанной реализации](symbols-0747.md#sym-746974)

Комментарий исходника

```
~ Begin USoundBase Interface.
```

<a id="sym-746969"></a>

## USoundMod::Parse

Plugins/Runtime/SoundMod/Source/SoundMod/Classes/SoundMod.h, строка 42 · prototype

```
void USoundMod::Parse(class FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-0747.md#sym-746973)

<a id="sym-746970"></a>

## USoundModWave::GeneratePCMData

Plugins/Runtime/SoundMod/Source/SoundMod/Classes/SoundModWave.h, строка 26 · prototype

```
int32 USoundModWave::GeneratePCMData(uint8 * PCMData,const int32 SamplesNeeded)
```

[Разбор связанной реализации](symbols-0747.md#sym-746980)

Комментарий исходника

```
~ Begin USoundWave Interface.
```

<a id="sym-746971"></a>

## USoundMod::USoundMod

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundMod.cpp, строка 7 · function

```
USoundMod::USoundMod(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-746972"></a>

## USoundMod::Serialize

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundMod.cpp, строка 12 · function

```
void USoundMod::Serialize(FArchive & Ar)
```

AST · строки 12–17

```
14 Вызывает Super::Serialize(Ar)
16 Вызывает RawData.Serialize(Ar, this)
```

<a id="sym-746973"></a>

## USoundMod::Parse

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundMod.cpp, строка 19 · function

```
void USoundMod::Parse(class FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 19–51

```
21 Объявляет — FWaveInstance* WaveInstance = ActiveSound.FindWaveInstance(NodeWaveInstanceHash);
24 Если (!WaveInstance)
26   Объявляет — const int32 SampleRate = 44100;
29   Записывает в WaveInstance значение &ActiveSound.AddWaveInstance(NodeWaveInstanceHash)
32   Объявляет — USoundModWave* ModWave = NewObject<USoundModWave>();
33   Вызывает ModWave->SetSampleRate(SampleRate)
34   Записывает в ModWave->NumChannels значение 2
35   Записывает в ModWave->Duration значение INDEFINITELY_LOOPING_DURATION
36   Записывает в ModWave->bLooping значение bLooping
38   Если (!ResourceData)
40     Вызывает RawData.GetCopy((void**)&ResourceData, true)
43   Записывает в ModWave->xmpContext значение xmp_create_context()
44   Вызывает xmp_load_module_from_memory(ModWave->xmpContext, ResourceData, RawData.GetBulkDataSize())
45   Вызывает xmp_start_player(ModWave->xmpContext, SampleRate, 0)
47   Записывает в WaveInstance->WaveData значение ModWave
50 Вызывает WaveInstance->WaveData->Parse(AudioDevice, NodeWaveInstanceHash, ActiveSound, ParseParams, WaveInstances)
```

<a id="sym-746974"></a>

## USoundMod::IsPlayable

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundMod.cpp, строка 53 · function

```
bool USoundMod::IsPlayable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–56

```
55 Возвращает true
```

<a id="sym-746975"></a>

## FSoundModPlugin::StartupModule

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundModPlugin.cpp, строка 9 · prototype

```
void FSoundModPlugin::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-746976"></a>

## FSoundModPlugin::ShutdownModule

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundModPlugin.cpp, строка 10 · prototype

```
void FSoundModPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0747.md#sym-746978)

<a id="sym-746977"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundModPlugin.cpp, строка 14 · function

```
IMPLEMENT_MODULE(FSoundModPlugin,SoundMod)
```

Границы Ctags · строки 14–21

```
19 Пустое тело функции.
```

<a id="sym-746978"></a>

## FSoundModPlugin::ShutdownModule

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundModPlugin.cpp, строка 24 · function

```
void FSoundModPlugin::ShutdownModule()
```

AST · строки 24–28

```
25 Пустое тело функции.
```

<a id="sym-746979"></a>

## USoundModWave::USoundModWave

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundModWave.cpp, строка 5 · function

```
USoundModWave::USoundModWave(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5–10

```
6 Инициализирует — : Super(ObjectInitializer) , xmpContext(NULL)
9 Записывает в bCanProcessAsync значение true
```

<a id="sym-746980"></a>

## USoundModWave::GeneratePCMData

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundModWave.cpp, строка 14 · function

```
int32 USoundModWave::GeneratePCMData(uint8 * PCMData,const int32 SamplesNeeded)
```

AST · строки 14–50

```
16 Вызывает SCOPE_CYCLE_COUNTER(STAT_SoundModGeneratePCMData)
18 Объявляет — int32 BytesGenerated = Super::GeneratePCMData(PCMData, SamplesNeeded);
19 Объявляет — int32 BytesDesired = (SamplesNeeded * sizeof(int16)) - BytesGenerated;
21 Если (BytesDesired > 0)
23   Цикл с условием — while (xmp_play_frame(xmpContext) == 0)
25     Объявляет — xmp_frame_info xmpFrameInfo;
26     Вызывает xmp_get_frame_info(xmpContext, &xmpFrameInfo)
28     Объявляет — const int32 BytesToCopy = FMath::Min<int32>(xmpFrameInfo.buffer_size, BytesDesired);
30     Если (BytesToCopy > 0)
32       Вызывает FMemory::Memcpy((void*)(PCMData + BytesGenerated), xmpFrameInfo.buffer, BytesToCopy)
34       Обновляет BytesDesired операцией -= с BytesToCopy
35       Обновляет BytesGenerated операцией += с BytesToCopy
37       Если (BytesDesired == 0)
39         Если (BytesToCopy != xmpFrameInfo.buffer_size)
41           Вызывает QueueAudio((uint8*)xmpFrameInfo.buffer + BytesToCopy, xmpFrameInfo.buffer_size - BytesToCopy)
43         Выходит из ближайшего цикла или switch — break;
49 Возвращает BytesGenerated
```

<a id="sym-746981"></a>

## USoundNodeModPlayer::Serialize

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundNodeModPlayer.cpp, строка 10 · function

```
void USoundNodeModPlayer::Serialize(FArchive & Ar)
```

AST · строки 10–28

```
12 Вызывает Super::Serialize(Ar)
14 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
16 Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) >= FFrameworkObjectVersion::HardSoundReferences)
18   Если (Ar.IsLoading())
20     Операция — Ar << SoundMod
22   Иначе
22     Если (Ar.IsSaving())
24       Объявляет — USoundMod* HardReference = (ShouldHardReferenceAsset(Ar.CookingTarget()) ? SoundMod.Get() : nullptr);
25       Операция — Ar << HardReference
```

<a id="sym-746982"></a>

## USoundNodeModPlayer::LoadAsset

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundNodeModPlayer.cpp, строка 30 · function

```
void USoundNodeModPlayer::LoadAsset(bool bAddToRoot)
```

AST · строки 30–57

```
32 Если (IsAsyncLoading())
34   Записывает в SoundMod значение SoundModAssetPtr.Get()
35   Если (SoundMod == nullptr)
37     Объявляет — const FString LongPackageName = SoundModAssetPtr.GetLongPackageName();
38     Если (!LongPackageName.IsEmpty())
40       Записывает в bAsyncLoading значение true
41       Вызывает LoadPackageAsync(LongPackageName, FLoadPackageAsyncDelegate::CreateUObject(this, &USoundNodeModPlayer::OnSoundModLoaded, bAddToRoot))
44   Иначе
44     Если (bAddToRoot)
46       Вызывает SoundMod->AddToRoot()
49 Иначе
51   Записывает в SoundMod значение SoundModAssetPtr.LoadSynchronous()
52   Если (bAddToRoot && SoundMod)
54     Вызывает SoundMod->AddToRoot()
```

<a id="sym-746983"></a>

## USoundNodeModPlayer::ClearAssetReferences

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundNodeModPlayer.cpp, строка 59 · function

```
void USoundNodeModPlayer::ClearAssetReferences()
```

Выполняет присваивание SoundMod из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в SoundMod значение nullptr
```

<a id="sym-746984"></a>

## USoundNodeModPlayer::OnSoundModLoaded

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundNodeModPlayer.cpp, строка 64 · function

```
void USoundNodeModPlayer::OnSoundModLoaded(const FName & PackageName,UPackage * Package,EAsyncLoadingResult::Type Result,bool bAddToRoot)
```

AST · строки 64–75

```
66 Если (Result == EAsyncLoadingResult::Succeeded)
68   Записывает в SoundMod значение SoundModAssetPtr.Get()
69   Если (bAddToRoot && SoundMod)
71     Вызывает SoundMod->AddToRoot()
74 Записывает в bAsyncLoading значение false
```

<a id="sym-746985"></a>

## USoundNodeModPlayer::SetSoundMod

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundNodeModPlayer.cpp, строка 77 · function

```
void USoundNodeModPlayer::SetSoundMod(USoundMod * InSoundMod)
```

AST · строки 77–81

```
79 Записывает в SoundMod значение InSoundMod
80 Записывает в SoundModAssetPtr значение InSoundMod
```

<a id="sym-746986"></a>

## USoundNodeModPlayer::PostEditChangeProperty

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundNodeModPlayer.cpp, строка 84 · function

```
void USoundNodeModPlayer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 84–90

```
86 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(USoundNodeModPlayer, SoundModAssetPtr))
88   Вызывает LoadAsset()
```

<a id="sym-746987"></a>

## USoundNodeModPlayer::ParseNodes

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundNodeModPlayer.cpp, строка 93 · function

```
void USoundNodeModPlayer::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 93–120

```
95 Если (bAsyncLoading)
97   Записывает в SoundMod значение SoundModAssetPtr.LoadSynchronous()
98   Записывает в bAsyncLoading значение false
100 Если (SoundMod)
104   Объявляет — bool bModIsLooping = SoundMod->bLooping;
105   Записывает в SoundMod->bLooping значение false
107   Если (bLooping)
109     Объявляет — FSoundParseParameters UpdatedParams = ParseParams;
110     Записывает в UpdatedParams.bLooping значение true
111     Вызывает SoundMod->Parse(AudioDevice, NodeWaveInstanceHash, ActiveSound, UpdatedParams, WaveInstances)
113   Иначе
115     Вызывает SoundMod->Parse(AudioDevice, NodeWaveInstanceHash, ActiveSound, ParseParams, WaveInstances)
118   Записывает в SoundMod->bLooping значение bModIsLooping
```

<a id="sym-746988"></a>

## USoundNodeModPlayer::GetDuration

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundNodeModPlayer.cpp, строка 122 · function

```
float USoundNodeModPlayer::GetDuration()
```

AST · строки 122–137

```
124 Объявляет — float Duration = 0.f;
125 Если (SoundMod)
127   Если (bLooping)
129     Записывает в Duration значение INDEFINITELY_LOOPING_DURATION
131   Иначе
133     Записывает в Duration значение SoundMod->Duration
136 Возвращает Duration
```

<a id="sym-746989"></a>

## USoundNodeModPlayer::GetTitle

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundNodeModPlayer.cpp, строка 140 · function

```
FText USoundNodeModPlayer::GetTitle() const
```

AST · строки 140–168

```
142 Объявляет — FText SoundModName;
143 Если (SoundMod)
145   Записывает в SoundModName значение FText::FromString(SoundMod->GetFName().ToString())
147 Иначе
149   Записывает в SoundModName значение LOCTEXT("NoSoundMod", "NONE")
152 Объявляет — FText Title;
154 Объявляет — FFormatNamedArguments Arguments;
155 Вызывает Arguments.Add(TEXT("Description"), Super::GetTitle())
156 Вызывает Arguments.Add(TEXT("SoundModName"), SoundModName)
158 Если (bLooping)
160   Записывает в Title значение FText::Format(LOCTEXT("LoopingSoundModDescription", "Looping {Description} : {SoundModName}"), Arguments)
162 Иначе
164   Записывает в Title значение FText::Format(LOCTEXT("NonLoopingSoundModDescription", "{Description} : {SoundModName}"), Arguments)
167 Возвращает Title
```

<a id="sym-746990"></a>

## USoundNodeModPlayer::GetMaxChildNodes

Plugins/Runtime/SoundMod/Source/SoundMod/Private/SoundNodeModPlayer.cpp, строка 172 · function

```
int32 USoundNodeModPlayer::GetMaxChildNodes() const
```

AST · строки 172–175

```
174 Возвращает 0
```

<a id="sym-746991"></a>

## ISoundModPlugin::Get

Plugins/Runtime/SoundMod/Source/SoundMod/Public/SoundModPlugin.h, строка 24 · function

```
ISoundModPlugin & ISoundModPlugin::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked<ISoundModPlugin>("SoundMod")
```

<a id="sym-746992"></a>

## ISoundModPlugin::IsAvailable

Plugins/Runtime/SoundMod/Source/SoundMod/Public/SoundModPlugin.h, строка 34 · function

```
bool ISoundModPlugin::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "SoundMod" )
```

<a id="sym-746993"></a>

## USoundNodeModPlayer::OnSoundModLoaded

Plugins/Runtime/SoundMod/Source/SoundMod/Public/SoundNodeModPlayer.h, строка 39 · prototype

```
void USoundNodeModPlayer::OnSoundModLoaded(const FName & PackageName,UPackage * Package,EAsyncLoadingResult::Type Result,bool bAddToRoot)
```

[Разбор связанной реализации](symbols-0747.md#sym-746984)

<a id="sym-746994"></a>

## USoundNodeModPlayer::GetSoundMod

Plugins/Runtime/SoundMod/Source/SoundMod/Public/SoundNodeModPlayer.h, строка 43 · function

```
USoundMod * USoundNodeModPlayer::GetSoundMod() const
```

AST · строки 43–43

```
43 Возвращает SoundMod
```

<a id="sym-746995"></a>

## USoundNodeModPlayer::SetSoundMod

Plugins/Runtime/SoundMod/Source/SoundMod/Public/SoundNodeModPlayer.h, строка 44 · prototype

```
void USoundNodeModPlayer::SetSoundMod(USoundMod * SoundMod)
```

[Разбор связанной реализации](symbols-0747.md#sym-746985)

<a id="sym-746996"></a>

## USoundNodeModPlayer::Serialize

Plugins/Runtime/SoundMod/Source/SoundMod/Public/SoundNodeModPlayer.h, строка 47 · prototype

```
void USoundNodeModPlayer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0747.md#sym-746981)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-746997"></a>

## USoundNodeModPlayer::PostEditChangeProperty

Plugins/Runtime/SoundMod/Source/SoundMod/Public/SoundNodeModPlayer.h, строка 49 · prototype

```
void USoundNodeModPlayer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0747.md#sym-746986)

<a id="sym-746998"></a>

## USoundNodeModPlayer::GetMaxChildNodes

Plugins/Runtime/SoundMod/Source/SoundMod/Public/SoundNodeModPlayer.h, строка 54 · prototype

```
int32 USoundNodeModPlayer::GetMaxChildNodes() const
```

[Разбор связанной реализации](symbols-0747.md#sym-746990)

Комментарий исходника

```
~ Begin USoundNode Interface
```

<a id="sym-746999"></a>

## USoundNodeModPlayer::GetDuration

Plugins/Runtime/SoundMod/Source/SoundMod/Public/SoundNodeModPlayer.h, строка 55 · prototype

```
float USoundNodeModPlayer::GetDuration()
```

[Разбор связанной реализации](symbols-0747.md#sym-746988)

<a id="sym-747000"></a>

## USoundNodeModPlayer::ParseNodes

Plugins/Runtime/SoundMod/Source/SoundMod/Public/SoundNodeModPlayer.h, строка 56 · prototype

```
void USoundNodeModPlayer::ParseNodes(FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

[Разбор связанной реализации](symbols-0747.md#sym-746987)

