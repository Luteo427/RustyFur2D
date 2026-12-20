# Записи 1312001–1313000

[По модулям](README.md) · [Предыдущий том](symbols-1312.md) · [Следующий том](symbols-1314.md)

<a id="sym-1312001"></a>

## AActor::FindComponentByClass

Source/Runtime/Engine/Private/Actor.cpp, строка 4018 · function

```
UActorComponent * AActor::FindComponentByClass(const TSubclassOf<UActorComponent> ComponentClass) const
```

AST · строки 4018–4035

```
4020 Объявляет — UActorComponent* FoundComponent = nullptr;
4022 Если (UClass* TargetClass = ComponentClass.Get())
4024   Перебор — for (UActorComponent* Component : OwnedComponents)
4026     Если (Component && Component->IsA(TargetClass))
4028       Записывает в FoundComponent значение Component
4029       Выходит из ближайшего цикла или switch — break;
4034 Возвращает FoundComponent
```

<a id="sym-1312002"></a>

## AActor::GetComponentByClass

Source/Runtime/Engine/Private/Actor.cpp, строка 4037 · function

```
UActorComponent * AActor::GetComponentByClass(TSubclassOf<UActorComponent> ComponentClass) const
```

Возвращает результат FindComponentByClass с аргументами ComponentClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4037–4040

```
4039 Возвращает FindComponentByClass(ComponentClass)
```

<a id="sym-1312003"></a>

## AActor::K2_GetComponentsByClass

Source/Runtime/Engine/Private/Actor.cpp, строка 4042 · function

```
TArray<UActorComponent * > AActor::K2_GetComponentsByClass(TSubclassOf<UActorComponent> ComponentClass) const
```

AST · строки 4042–4047

```
4044 Объявляет — TArray<UActorComponent*> Components;
4045 Вызывает GetComponents(ComponentClass, Components)
4046 Возвращает MoveTemp(Components)
```

<a id="sym-1312004"></a>

## AActor::FindComponentByTag

Source/Runtime/Engine/Private/Actor.cpp, строка 4049 · function

```
UActorComponent * AActor::FindComponentByTag(TSubclassOf<UActorComponent> ComponentClass,FName Tag) const
```

AST · строки 4049–4060

```
4051 Перебор — for (UActorComponent* Component : GetComponents())
4053   Если (Component && Component->IsA(ComponentClass) && Component->ComponentHasTag(Tag))
4055     Возвращает Component
4059 Возвращает nullptr
```

<a id="sym-1312005"></a>

## AActor::GetComponentsByTag

Source/Runtime/Engine/Private/Actor.cpp, строка 4062 · function

```
TArray<UActorComponent * > AActor::GetComponentsByTag(TSubclassOf<UActorComponent> ComponentClass,FName Tag) const
```

AST · строки 4062–4078

```
4064 Объявляет — TInlineComponentArray<UActorComponent*> ComponentsByClass;
4065 Вызывает GetComponents(ComponentClass, ComponentsByClass)
4067 Объявляет — TArray<UActorComponent*> ComponentsByTag;
4068 Вызывает ComponentsByTag.Reserve(ComponentsByClass.Num())
4069 Перебор — for (UActorComponent* Component : ComponentsByClass)
4071   Если (Component->ComponentHasTag(Tag))
4073     Вызывает ComponentsByTag.Push(Component)
4077 Возвращает MoveTemp(ComponentsByTag)
```

<a id="sym-1312006"></a>

## AActor::FindComponentByInterface

Source/Runtime/Engine/Private/Actor.cpp, строка 4080 · function

```
UActorComponent * AActor::FindComponentByInterface(const TSubclassOf<UInterface> Interface) const
```

AST · строки 4080–4097

```
4082 Объявляет — UActorComponent* FoundComponent = nullptr;
4084 Если (Interface)
4086   Перебор — for (UActorComponent* Component : GetComponents())
4088     Если (Component && Component->GetClass()->ImplementsInterface(Interface))
4090       Записывает в FoundComponent значение Component
4091       Выходит из ближайшего цикла или switch — break;
4096 Возвращает FoundComponent
```

<a id="sym-1312007"></a>

## AActor::GetComponentsByInterface

Source/Runtime/Engine/Private/Actor.cpp, строка 4099 · function

```
TArray<UActorComponent * > AActor::GetComponentsByInterface(TSubclassOf<UInterface> Interface) const
```

AST · строки 4099–4115

```
4101 Объявляет — TArray<UActorComponent*> Components;
4103 Если (Interface)
4105   Перебор — for (UActorComponent* Component : GetComponents())
4107     Если (Component && Component->GetClass()->ImplementsInterface(Interface))
4109       Вызывает Components.Add(Component)
4114 Возвращает Components
```

<a id="sym-1312008"></a>

## AActor::DisableComponentsSimulatePhysics

Source/Runtime/Engine/Private/Actor.cpp, строка 4117 · function

```
void AActor::DisableComponentsSimulatePhysics()
```

AST · строки 4117–4126

```
4119 Перебор — for (UActorComponent* Component : GetComponents())
4121   Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Component))
4123     Вызывает PrimComp->SetSimulatePhysics(false)
```

<a id="sym-1312009"></a>

## AActor::PreRegisterAllComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 4128 · function

```
void AActor::PreRegisterAllComponents()
```

Выполняет присваивание bHasPreRegisteredAllComponents из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4128–4132

```
4131 Записывает в bHasPreRegisteredAllComponents значение true
```

<a id="sym-1312010"></a>

## AActor::PostRegisterAllComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 4134 · function

```
void AActor::PostRegisterAllComponents()
```

AST · строки 4134–4141

```
4136 Вызывает ensureMsgf(bHasRegisteredAllComponents == true, TEXT("bHasRegisteredAllComponents must be set to true prior to calling PostRegisterAllComponents()"))
4138 Вызывает FNavigationSystem::OnActorRegistered(*this)
4140 Вызывает FActorInstanceGuid::ReleaseActorInstanceGuid(*this)
```

<a id="sym-1312011"></a>

## DispatchOnComponentsCreated

Source/Runtime/Engine/Private/Actor.cpp, строка 4144 · function

```
void DispatchOnComponentsCreated(AActor * NewActor)
```

AST · строки 4144–4159

```
4146 Объявляет — TInlineComponentArray<UActorComponent*> Components;
4147 Вызывает NewActor->GetComponents(Components)
4149 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(NewActor->GetPackage(), ELLMTagSet::Assets)
4150 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(NewActor->GetClass(), ELLMTagSet::AssetClasses)
4151 Вызывает UE_TRACE_METADATA_SCOPE_ASSET(NewActor, NewActor->GetClass())
4152 Перебор — for (UActorComponent* ActorComp : Components)
4154   Если (!ActorComp->HasBeenCreated())
4156     Вызывает ActorComp->OnComponentCreated()
```

<a id="sym-1312012"></a>

## AActor::CanDeleteSelectedActor

Source/Runtime/Engine/Private/Actor.cpp, строка 4163 · function

```
bool AActor::CanDeleteSelectedActor(FText & OutReason) const
```

Возвращает результат ActorUtils::CanDeleteOrReplaceCommon с аргументами this, OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4163–4166

```
4165 Возвращает ActorUtils::CanDeleteOrReplaceCommon(this, OutReason)
```

<a id="sym-1312013"></a>

## AActor::CanReplaceSelectedActor

Source/Runtime/Engine/Private/Actor.cpp, строка 4168 · function

```
bool AActor::CanReplaceSelectedActor(FText & OutReason) const
```

Возвращает результат ActorUtils::CanDeleteOrReplaceCommon с аргументами this, OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4168–4171

```
4170 Возвращает ActorUtils::CanDeleteOrReplaceCommon(this, OutReason)
```

<a id="sym-1312014"></a>

## AActor::PostEditImport

Source/Runtime/Engine/Private/Actor.cpp, строка 4173 · function

```
void AActor::PostEditImport()
```

AST · строки 4173–4189

```
4175 Вызывает Super::PostEditImport()
4177 Вызывает FixupDataLayers()
4179 Вызывает DispatchOnComponentsCreated(this)
4181 Объявляет — ULevel* Level = GetLevel();
4182 Если (Level && Level->IsUsingActorFolders())
4184   Если ((GetFolderPath().IsNone() || !FolderGuid.IsValid()) && !FolderPath.IsNone())
4186     Вызывает SetFolderPath(FolderPath)
```

<a id="sym-1312015"></a>

## AActor::IsSelectedInEditor

Source/Runtime/Engine/Private/Actor.cpp, строка 4191 · function

```
bool AActor::IsSelectedInEditor() const
```

AST · строки 4191–4194

```
4193 Возвращает IsValidChecked(this) && GIsActorSelectedInEditor && GIsActorSelectedInEditor(this)
```

<a id="sym-1312016"></a>

## AActor::SupportsExternalPackaging

Source/Runtime/Engine/Private/Actor.cpp, строка 4196 · function

```
bool AActor::SupportsExternalPackaging() const
```

AST · строки 4196–4222

```
4198 Если (HasAllFlags(RF_Transient) || GetClass()->HasAllClassFlags(CLASS_Transient))
4200   Возвращает false
4203 Если (!IsValidChecked(this))
4205   Возвращает false
4208 Если (!IsTemplate())
4210   Если (IsChildActor())
4212     Возвращает false
4215   Если (FFoliageHelper::IsOwnedByFoliage(this))
4217     Возвращает false
4221 Возвращает true
```

<a id="sym-1312017"></a>

## FixupNativeActorComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 4226 · function

```
USceneComponent * FixupNativeActorComponents(AActor * Actor)
```

AST · строки 4226–4257

```
4228 Объявляет — USceneComponent* SceneRootComponent = Actor->GetRootComponent();
4229 Если (SceneRootComponent == nullptr)
4231   Объявляет — TInlineComponentArray<USceneComponent*> SceneComponents;
4232   Вызывает Actor->GetComponents(SceneComponents)
4233   Если (SceneComponents.Num() > 0)
4235     Вызывает UE_LOGF(LogActor, Warning, "%ls has natively added scene component(s), but none of them were set as the actor's RootComponent - picking one arbitrarily", *Actor->GetFullName())
4240     Перебор — for (USceneComponent* Component : SceneComponents)
4242       Если ((Component == nullptr) || (Component->GetAttachParent() != nullptr) || (Component->CreationMethod != EComponentCreationMethod::Native))
4246         Переходит к следующей итерации — continue;
4249       Записывает в SceneRootComponent значение Component
4250       Вызывает Actor->SetRootComponent(Component)
4251       Выходит из ближайшего цикла или switch — break;
4256 Возвращает SceneRootComponent
```

<a id="sym-1312018"></a>

## ValidateDeferredTransformCache

Source/Runtime/Engine/Private/Actor.cpp, строка 4262 · function

```
void ValidateDeferredTransformCache()
```

AST · строки 4262–4274

```
4266 Цикл — for (auto It = GSpawnActorDeferredTransformCache.CreateIterator(); It; ++It)
4268   Объявляет — const TWeakObjectPtr<AActor>& ActorRef = It.Key();
4269   Если (ActorRef.IsValid() == false)
4271     Вызывает It.RemoveCurrent()
```

<a id="sym-1312019"></a>

## AActor::PostSpawnInitialize

Source/Runtime/Engine/Private/Actor.cpp, строка 4276 · function

```
void AActor::PostSpawnInitialize(FTransform const & UserSpawnTransform,AActor * InOwner,APawn * InInstigator,bool bRemoteOwned,bool bNoFail,bool bDeferConstruction,ESpawnActorScaleMethod TransformScaleMethod)
```

AST · строки 4276–4368

```
4289 Объявляет — UWorld* const World = GetWorld();
4290 Объявляет — bool const bActorsInitialized = World && World->AreActorsInitialized();
4292 Записывает в CreationTime значение (World ? World->GetTimeSeconds() : 0.f)
4295 Вызывает ensureMsgf(GetLocalRole() == ROLE_Authority, TEXT("Actor %s has an invalid Role and may be a corrupt asset!"), *GetFullName())
4296 Вызывает ExchangeNetRoles(bRemoteOwned)
4299 Вызывает SetOwner(InOwner)
4302 Вызывает SetInstigator(InInstigator)
4305 Объявляет — USceneComponent* const SceneRootComponent = FixupNativeActorComponents(this);
4306 Если (SceneRootComponent != nullptr)
4308   Вызывает check(SceneRootComponent->GetOwner() == this)
4312   Объявляет — const FTransform RootTransform(SceneRootComponent->GetRelativeRotation(), SceneRootComponent->GetRelativeLocation(), SceneRootComponent->GetRelativeScale3D());
4313   Объявляет — FTransform FinalRootComponentTransform = RootTransform;
4314   Выбор ветви — switch(TransformScaleMethod)
4316     Ветка ESpawnActorScaleMethod::OverrideRootScale
4317       Записывает в FinalRootComponentTransform значение UserSpawnTransform
4318       Выходит из ближайшего цикла или switch — break;
4319     Ветка ESpawnActorScaleMethod::MultiplyWithRoot
4320     Ветка ESpawnActorScaleMethod::SelectDefaultAtRuntime
4321       Записывает в FinalRootComponentTransform значение RootTransform * UserSpawnTransform
4322       Выходит из ближайшего цикла или switch — break;
4324   Вызывает SceneRootComponent->SetWorldTransform(FinalRootComponentTransform, false, nullptr, ETeleportType::ResetPhysics)
4328 Вызывает DispatchOnComponentsCreated(this)
4333 Записывает в bHasDeferredComponentRegistration значение (SceneRootComponent == nullptr && Cast<UBlueprintGeneratedClass>(GetClass()) != nullptr)
4334 Если (!bHasDeferredComponentRegistration && GetWorld())
4336   Вызывает RegisterAllComponents()
4339 Ветка препроцессора — #if WITH_EDITOR
4341   Если (!bActorsInitialized)
4343     Вызывает SeedAllRandomStreams()
4348 Если ( !IsValidChecked(this) && !bNoFail )
4350   Завершает вызов без значения
4354 Вызывает PostActorCreated()
4358 Если (!bDeferConstruction)
4360   Вызывает FinishSpawning(UserSpawnTransform, true)
4362 Иначе
4362   Если (SceneRootComponent != nullptr)
4366     Вызывает GSpawnActorDeferredTransformCache.Emplace(this, UserSpawnTransform)
```

<a id="sym-1312020"></a>

## AActor::FinishSpawning

Source/Runtime/Engine/Private/Actor.cpp, строка 4374 · function

```
void AActor::FinishSpawning(const FTransform & UserTransform,bool bIsDefaultTransform,const FComponentInstanceDataCache * InstanceDataCache,ESpawnActorScaleMethod TransformScaleMethod)
```

AST · строки 4374–4428

```
4376 Ветка препроцессора — #if ENABLE_SPAWNACTORTIMER
4377   Объявляет — FScopedSpawnActorTimer SpawnTimer(GetClass()->GetFName(), ESpawnActorTimingType::FinishSpawning);
4378   Вызывает SpawnTimer.SetActorName(GetFName())
4381 Если (ensure(!bHasFinishedSpawning))
4383   Записывает в bHasFinishedSpawning значение true
4385   Объявляет — FTransform FinalRootComponentTransform = (RootComponent ? RootComponent->GetComponentTransform() : UserTransform);
4389   Если (RootComponent && !bIsDefaultTransform)
4391     Объявляет — FTransform OriginalSpawnTransform(NoInit);
4392     Объявляет — const bool bFound = GSpawnActorDeferredTransformCache.RemoveAndCopyValue(this, OriginalSpawnTransform);
4394     Если (bFound && !OriginalSpawnTransform.Equals(UserTransform))
4396       Вызывает UserTransform.GetLocation().DiagnosticCheckNaN(TEXT("AActor::FinishSpawning: UserTransform.GetLocation()"))
4397       Вызывает UserTransform.GetRotation().DiagnosticCheckNaN(TEXT("AActor::FinishSpawning: UserTransform.GetRotation()"))
4402       Объявляет — FTransform const TemplateTransform = RootComponent->GetComponentTransform() * OriginalSpawnTransform.Inverse();
4403       Записывает в FinalRootComponentTransform значение TemplateTransform * UserTransform
4407     Вызывает ValidateDeferredTransformCache()
4410   Вызывает FinalRootComponentTransform.GetLocation().DiagnosticCheckNaN(TEXT("AActor::FinishSpawning: FinalRootComponentTransform.GetLocation()"))
4411   Вызывает FinalRootComponentTransform.GetRotation().DiagnosticCheckNaN(TEXT("AActor::FinishSpawning: FinalRootComponentTransform.GetRotation()"))
4414   Объявляет — FEditorScriptExecutionGuard ScriptGuard;
4415   Вызывает ExecuteConstruction(FinalRootComponentTransform, nullptr, InstanceDataCache, bIsDefaultTransform, TransformScaleMethod)
4419   Вызывает SCOPE_CYCLE_COUNTER(STAT_PostActorConstruction)
4420   Вызывает PostActorConstruction()
4423   Если (UWorld* World = GetWorld())
4425     Вызывает World->OnActorFinishedSpawning(this)
```

<a id="sym-1312021"></a>

## AActor::PostActorConstruction

Source/Runtime/Engine/Private/Actor.cpp, строка 4430 · function

```
void AActor::PostActorConstruction()
```

AST · строки 4430–4543

```
4432 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetPackage(), ELLMTagSet::Assets)
4433 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetClass(), ELLMTagSet::AssetClasses)
4434 Вызывает UE_TRACE_METADATA_SCOPE_ASSET(this, GetClass())
4435 Объявляет — UWorld* const World = GetWorld();
4436 Объявляет — bool const bActorsInitialized = World && World->AreActorsInitialized();
4438 Если (bActorsInitialized)
4440   Вызывает PreInitializeComponents()
4444 Объявляет — const bool bDeferBeginPlayAndUpdateOverlaps = (bExchangedRoles && RemoteRole == ROLE_Authority) && !GIsReinstancing;
4446 Если (bActorsInitialized)
4449   Вызывает InitializeComponents()
4452   Если (World)
4454     Выбор ветви — switch (SpawnCollisionHandlingMethod)
4456       Ветка ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButAlwaysSpawn
4459         Объявляет — FVector AdjustedLocation = GetActorLocation();
4460         Объявляет — FRotator AdjustedRotation = GetActorRotation();
4461         Если (World->FindTeleportSpot(this, AdjustedLocation, AdjustedRotation))
4463           Вызывает SetActorLocationAndRotation(AdjustedLocation, AdjustedRotation, false, nullptr, ETeleportType::TeleportPhysics)
4466         Выходит из ближайшего цикла или switch — break;
4467       Ветка ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButDontSpawnIfColliding
4470         Объявляет — FVector AdjustedLocation = GetActorLocation();
4471         Объявляет — FRotator AdjustedRotation = GetActorRotation();
4472         Если (World->FindTeleportSpot(this, AdjustedLocation, AdjustedRotation))
4474           Вызывает SetActorLocationAndRotation(AdjustedLocation, AdjustedRotation, false, nullptr, ETeleportType::TeleportPhysics)
4476         Иначе
4478           Вызывает UE_LOGF(LogSpawn, Warning, "SpawnActor failed because of collision at the spawn location [%ls] for [%ls]", *AdjustedLocation.ToString(), *GetClass()->GetName())
4479           Вызывает Destroy()
4482         Выходит из ближайшего цикла или switch — break;
4483       Ветка ESpawnActorCollisionHandlingMethod::DontSpawnIfColliding
4484         Если (World->EncroachingBlockingGeometry(this, GetActorLocation(), GetActorRotation()))
4486           Вызывает UE_LOGF(LogSpawn, Warning, "SpawnActor failed because of collision at the spawn location [%ls] for [%ls]", *GetActorLocation().ToString(), *GetClass()->GetName())
4487           Вызывает Destroy()
4489         Выходит из ближайшего цикла или switch — break;
4490       Ветка ESpawnActorCollisionHandlingMethod::Undefined
4491       Ветка ESpawnActorCollisionHandlingMethod::AlwaysSpawn
4492       Ветка default
4495         Выходит из ближайшего цикла или switch — break;
4499   Если (IsValidChecked(this))
4501     Вызывает PostInitializeComponents()
4502     Если (IsValidChecked(this))
4504       Если (!bActorInitialized)
4506         Вызывает UE_LOGF(LogActor, Fatal, "%ls failed to route PostInitializeComponents.  Please call Super::PostInitializeComponents() in your <className>::PostInitializeComponents() function. ", *GetFullName())
4509       Объявляет — bool bRunBeginPlay = !bDeferBeginPlayAndUpdateOverlaps && (BeginPlayCallDepth > 0 || World->HasBegunPlay());
4510       Если (bRunBeginPlay)
4512         Если (AActor* ParentActor = GetParentActor())
4515           Записывает в bRunBeginPlay значение (ParentActor->HasActorBegunPlay() || ParentActor->IsActorBeginningPlay())
4519       Ветка препроцессора — #if WITH_EDITOR
4520         Если (bRunBeginPlay && bIsEditorPreviewActor)
4522           Записывает в bRunBeginPlay значение false
4526       Если (bRunBeginPlay)
4528         Вызывает SCOPE_CYCLE_COUNTER(STAT_ActorBeginPlay)
4529         Вызывает DispatchBeginPlay()
4534 Иначе
4539   Вызывает MarkAsGarbage()
4540   Вызывает Modify(false)
4541   Вызывает ClearGarbage()
```

<a id="sym-1312022"></a>

## AActor::SetReplicates

Source/Runtime/Engine/Private/Actor.cpp, строка 4545 · function

```
void AActor::SetReplicates(bool bInReplicates)
```

AST · строки 4545–4601

```
4549 Объявляет — const ENetRole ExpectedRemoteRole = bInReplicates ? ROLE_SimulatedProxy : ROLE_None;
4551 Если (GetLocalRole() != ROLE_Authority)
4553   Вызывает UE_LOGF(LogActor, Warning, "SetReplicates called on actor '%ls' that is not valid for having its role modified.", *GetName())
4555 Иначе
4555   Если (bReplicates != bInReplicates || RemoteRole != ExpectedRemoteRole)
4557     Объявляет — const bool bNewlyReplicates = (bReplicates == false && bInReplicates == true);
4559     Записывает в RemoteRole значение ExpectedRemoteRole
4560     Записывает в bReplicates значение bInReplicates
4564     Если (bActorInitialized)
4566       Если (bReplicates)
4569         Если (UWorld* MyWorld = GetWorld())
4573           Если (bNewlyReplicates)
4575             Вызывает MyWorld->AddNetworkActor(this)
4578           Если (HasActorBegunPlay())
4580             Если (bNewlyReplicates)
4582               Вызывает UE::Net::FReplicationSystemUtil::StartReplicatingActor(this)
4584             Иначе
4586               Вызывает UpdateOwningNetConnection()
4590           Вызывает ForcePropertyCompare()
4593       Иначе
4593         Если (HasActorBegunPlay())
4595           Вызывает UE::Net::FReplicationSystemUtil::StopReplicatingActor(this, FStopReplicatingActorParams(EEndPlayReason::RemovedFromWorld))
4598       Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AActor, RemoteRole, this)
```

<a id="sym-1312023"></a>

## AActor::SetReplicateMovement

Source/Runtime/Engine/Private/Actor.cpp, строка 4603 · function

```
void AActor::SetReplicateMovement(bool bInReplicateMovement)
```

AST · строки 4603–4629

```
4605 Объявляет — const bool bWasReplicatingMovement = IsReplicatingMovement();
4606 Вызывает SetReplicatingMovement(bInReplicateMovement)
4609 Если (bWasReplicatingMovement != bInReplicateMovement)
4611   Если (UWorld* World = GetWorld())
4613     Если (FPhysScene_Chaos* Scene = static_cast<FPhysScene_Chaos*>(World->GetPhysicsScene()))
4615       Если (FPhysicsReplicationQuantization* Quant = Scene->GetPhysicsReplicationQuantization())
4617         Если (bInReplicateMovement)
4619           Вызывает Quant->RegisterActor(this)
4621         Иначе
4623           Вызывает Quant->UnregisterActor(this)
```

<a id="sym-1312024"></a>

## AActor::SetAutonomousProxy

Source/Runtime/Engine/Private/Actor.cpp, строка 4631 · function

```
void AActor::SetAutonomousProxy(const bool bInAutonomousProxy,const bool bAllowForcePropertyCompare)
```

AST · строки 4631–4672

```
4633 Если (bReplicates)
4635   Объявляет — const TEnumAsByte<enum ENetRole> OldRemoteRole = RemoteRole;
4637   Записывает в RemoteRole значение (bInAutonomousProxy ? ROLE_AutonomousProxy : ROLE_SimulatedProxy)
4639   Если (bAllowForcePropertyCompare && RemoteRole != OldRemoteRole)
4646     Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AActor, RemoteRole, this)
4650     Вызывает ForcePropertyCompare()
4653     Если (UReplicationSystem* ReplicationSystem = UE::Net::FReplicationSystemUtil::GetReplicationSystem(this))
4655       Если (const UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridge())
4657         Объявляет — const UE::Net::FNetRefHandle RefHandle = Bridge->GetReplicatedRefHandle(this);
4658         Если (RefHandle.IsValid())
4660           Объявляет — const uint32 OwningNetConnectionId = ReplicationSystem->GetOwningNetConnection(RefHandle);
4661           Объявляет — const bool bEnableAutonomousCondition = RemoteRole == ROLE_AutonomousProxy;
4662           Вызывает ReplicationSystem->SetReplicationConditionConnectionFilter(RefHandle, UE::Net::EReplicationCondition::RoleAutonomous, OwningNetConnectionId, bEnableAutonomousCondition)
4668 Иначе
4670   Вызывает UE_LOGF(LogActor, Warning, "SetAutonomousProxy called on a unreplicated actor '%ls", *GetName())
```

<a id="sym-1312025"></a>

## AActor::CopyRemoteRoleFrom

Source/Runtime/Engine/Private/Actor.cpp, строка 4674 · function

```
void AActor::CopyRemoteRoleFrom(const AActor * CopyFromActor)
```

AST · строки 4674–4684

```
4676 Записывает в RemoteRole значение CopyFromActor->GetRemoteRole()
4677 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AActor, RemoteRole, this)
4679 Если (RemoteRole != ROLE_None)
4681   Вызывает GetWorld()->AddNetworkActor(this)
4682   Вызывает ForcePropertyCompare()
```

<a id="sym-1312026"></a>

## AActor::PostNetInit

Source/Runtime/Engine/Private/Actor.cpp, строка 4686 · function

```
void AActor::PostNetInit()
```

AST · строки 4686–4702

```
4688 Если (RemoteRole != ROLE_Authority)
4690   Вызывает UE_LOGF(LogActor, Warning, "AActor::PostNetInit %ls Remoterole: %d", *GetName(), (int)RemoteRole)
4693 Если (!HasActorBegunPlay())
4695   Объявляет — const UWorld* MyWorld = GetWorld();
4696   Если (MyWorld && MyWorld->HasBegunPlay())
4698     Вызывает SCOPE_CYCLE_COUNTER(STAT_ActorBeginPlay)
4699     Вызывает DispatchBeginPlay()
```

<a id="sym-1312027"></a>

## AActor::ExchangeNetRoles

Source/Runtime/Engine/Private/Actor.cpp, строка 4704 · function

```
void AActor::ExchangeNetRoles(bool bRemoteOwned)
```

AST · строки 4704–4716

```
4706 Вызывает checkf(!HasAnyFlags(RF_ClassDefaultObject), TEXT("ExchangeNetRoles should never be called on a CDO as it causes issues when replicating actors over the network due to mutated transient data!"))
4708 Если (!bExchangedRoles)
4710   Если (bRemoteOwned)
4712     Вызывает Exchange( Role, RemoteRole )
4714   Записывает в bExchangedRoles значение true
```

<a id="sym-1312028"></a>

## AActor::SwapRoles

Source/Runtime/Engine/Private/Actor.cpp, строка 4718 · function

```
void AActor::SwapRoles()
```

AST · строки 4718–4726

```
4720 Вызывает Swap(Role, RemoteRole)
4722 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AActor, RemoteRole, this)
4723 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AActor, Role, this)
4725 Вызывает ForcePropertyCompare()
```

<a id="sym-1312029"></a>

## AActor::GetUpdateOverlapsMethodDuringLevelStreaming

Source/Runtime/Engine/Private/Actor.cpp, строка 4728 · function

```
EActorUpdateOverlapsMethod AActor::GetUpdateOverlapsMethodDuringLevelStreaming() const
```

AST · строки 4728–4736

```
4730 Если (UpdateOverlapsMethodDuringLevelStreaming == EActorUpdateOverlapsMethod::UseConfigDefault)
4733   Возвращает (DefaultUpdateOverlapsMethodDuringLevelStreaming != EActorUpdateOverlapsMethod::UseConfigDefault) ? DefaultUpdateOverlapsMethodDuringLevelStreaming : EActorUpdateOverlapsMethod::AlwaysUpdate
4735 Возвращает UpdateOverlapsMethodDuringLevelStreaming
```

<a id="sym-1312030"></a>

## AActor::DispatchBeginPlay

Source/Runtime/Engine/Private/Actor.cpp, строка 4738 · function

```
void AActor::DispatchBeginPlay(bool bFromLevelStreaming)
```

AST с фрагментами · строки 4738–4806

```
4741 Если (bActorIsPendingPostNetInit)
4743   Если (UE::Net::FReplicationSystemUtil::GetReplicationSystem(this))
4745     Завершает вызов без значения
4749 Объявляет — UWorld* World = (!HasActorBegunPlay() && IsValidChecked(this) ? GetWorld() : nullptr);
4751 Если (World)
4753   Вызывает SCOPE_CYCLE_UOBJECT(BeginPlay, this)
4754   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetPackage(), ELLMTagSet::Assets)
4755   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetClass(), ELLMTagSet::AssetClasses)
4756   Вызывает UE_TRACE_METADATA_SCOPE_ASSET(this, GetClass())
4758   Вызывает ensureMsgf(ActorHasBegunPlay == EActorBeginPlayState::HasNotBegunPlay, TEXT("BeginPlay was called on actor %s which was in state %d"), *GetPathName(), (int32)ActorHasBegunPlay)
4759   Объявляет — const uint32 CurrentCallDepth = BeginPlayCallDepth++;
4761   Записывает в bActorBeginningPlayFromLevelStreaming значение bFromLevelStreaming
4764   Вызывает BuildReplicatedComponentsInfo()
4766   Записывает в ActorHasBegunPlay значение EActorBeginPlayState::BeginningPlay
4768   Вызывает UE::Net::FReplicationSystemUtil::StartReplicatingActor(this)
4770   Ветка препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
4772     Если (bFromLevelStreaming || World->IsActorTickAndUserCallbacksEnabled())
4775       Вызывает BeginPlay()
4777     Ветка препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
4778       Операция — else { ActorHasBegunPlay = EActorBeginPlayState::HasBegunPlay; }
4784     Вызывает ensure(BeginPlayCallDepth - 1 == CurrentCallDepth)
4785     Записывает в BeginPlayCallDepth значение CurrentCallDepth
4787     Если (bActorWantsDestroyDuringBeginPlay)
4791       Вызывает World->DestroyActor(this, true)
4794     Если (IsValidChecked(this) #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE && World->IsActorTickAndUserCallbacksEnabled() #endif )
4801       Вызывает UpdateInitialOverlaps(bFromLevelStreaming)
4804     Записывает в bActorBeginningPlayFromLevelStreaming значение false
```

<a id="sym-1312031"></a>

## AActor::BeginPlay

Source/Runtime/Engine/Private/Actor.cpp, строка 4808 · function

```
void AActor::BeginPlay()
```

AST · строки 4808–4849

```
4810 Вызывает TRACE_OBJECT_LIFETIME_BEGIN(this)
4812 Вызывает ensureMsgf(ActorHasBegunPlay == EActorBeginPlayState::BeginningPlay, TEXT("BeginPlay was called on actor %s which was in state %d"), *GetPathName(), (int32)ActorHasBegunPlay)
4813 Вызывает SetLifeSpan( InitialLifeSpan )
4814 Вызывает RegisterAllActorTickFunctions(true, false)
4816 Объявляет — TInlineComponentArray<UActorComponent*> Components;
4817 Вызывает GetComponents(Components)
4819 Перебор — for (UActorComponent* Component : Components)
4822   Если (Component->IsRegistered() && !Component->HasBegunPlay())
4824     Вызывает Component->RegisterAllComponentTickFunctions(true)
4825     Вызывает Component->BeginPlay()
4826     Вызывает ensureMsgf(Component->HasBegunPlay(), TEXT("Failed to route BeginPlay (%s)"), *Component->GetFullName())
4828   Иначе
4835 Если (GetAutoDestroyWhenFinished())
4837   Если (UWorld* MyWorld = GetWorld())
4839     Если (UAutoDestroySubsystem* AutoDestroySys = MyWorld->GetSubsystem<UAutoDestroySubsystem>())
4841       Вызывает AutoDestroySys->RegisterActor(this)
4846 Вызывает ReceiveBeginPlay()
4848 Записывает в ActorHasBegunPlay значение EActorBeginPlayState::HasBegunPlay
```

<a id="sym-1312032"></a>

## AActor::UpdateInitialOverlaps

Source/Runtime/Engine/Private/Actor.cpp, строка 4851 · function

```
void AActor::UpdateInitialOverlaps(bool bFromLevelStreaming)
```

AST · строки 4851–4891

```
4853 Если (!bFromLevelStreaming)
4855   Вызывает UpdateOverlaps()
4857 Иначе
4861   Если (bGenerateOverlapEventsDuringLevelStreaming)
4863     Вызывает UpdateOverlaps(bGenerateOverlapEventsDuringLevelStreaming)
4865   Иначе
4867     Объявляет — bool bUpdateOverlaps = true;
4868     Объявляет — const EActorUpdateOverlapsMethod UpdateMethod = GetUpdateOverlapsMethodDuringLevelStreaming();
4869     Выбор ветви — switch (UpdateMethod)
4871       Ветка EActorUpdateOverlapsMethod::OnlyUpdateMovable
4872         Записывает в bUpdateOverlaps значение IsRootComponentMovable()
4873         Выходит из ближайшего цикла или switch — break;
4875       Ветка EActorUpdateOverlapsMethod::NeverUpdate
4876         Записывает в bUpdateOverlaps значение false
4877         Выходит из ближайшего цикла или switch — break;
4879       Ветка EActorUpdateOverlapsMethod::AlwaysUpdate
4880       Ветка default
4881         Записывает в bUpdateOverlaps значение true
4882         Выходит из ближайшего цикла или switch — break;
4885     Если (bUpdateOverlaps)
4887       Вызывает UpdateOverlaps(bGenerateOverlapEventsDuringLevelStreaming)
```

<a id="sym-1312033"></a>

## AActor::EnableInput

Source/Runtime/Engine/Private/Actor.cpp, строка 4893 · function

```
void AActor::EnableInput(APlayerController * PlayerController)
```

AST · строки 4893–4915

```
4895 Если (PlayerController)
4898   Если (!InputComponent)
4900     Записывает в InputComponent значение NewObject<UInputComponent>(this, UInputSettings::GetDefaultInputComponentClass())
4901     Вызывает InputComponent->RegisterComponent()
4902     Записывает в InputComponent->bBlockInput значение bBlockInput
4903     Записывает в InputComponent->Priority значение InputPriority
4905     Вызывает UInputDelegateBinding::BindInputDelegatesWithSubojects(this, InputComponent)
4907   Иначе
4910     Вызывает PlayerController->PopInputComponent(InputComponent)
4913   Вызывает PlayerController->PushInputComponent(InputComponent)
```

<a id="sym-1312034"></a>

## AActor::CreateInputComponent

Source/Runtime/Engine/Private/Actor.cpp, строка 4917 · function

```
void AActor::CreateInputComponent(TSubclassOf<UInputComponent> InputComponentToCreate)
```

AST · строки 4917–4928

```
4919 Если (InputComponentToCreate && !InputComponent)
4921   Записывает в InputComponent значение NewObject<UInputComponent>(this, InputComponentToCreate)
4922   Вызывает InputComponent->RegisterComponent()
4923   Записывает в InputComponent->bBlockInput значение bBlockInput
4924   Записывает в InputComponent->Priority значение InputPriority
4926   Вызывает UInputDelegateBinding::BindInputDelegatesWithSubojects(this, InputComponent)
```

<a id="sym-1312035"></a>

## AActor::DisableInput

Source/Runtime/Engine/Private/Actor.cpp, строка 4930 · function

```
void AActor::DisableInput(APlayerController * PlayerController)
```

AST · строки 4930–4949

```
4932 Если (InputComponent)
4934   Если (PlayerController)
4936     Вызывает PlayerController->PopInputComponent(InputComponent)
4938   Иначе
4938     Если (UWorld* World = GetWorld())
4940       Цикл — for (FConstPlayerControllerIterator PCIt = World->GetPlayerControllerIterator(); PCIt; ++PCIt)
4942         Если (APlayerController* PC = PCIt->Get())
4944           Вызывает PC->PopInputComponent(InputComponent)
```

<a id="sym-1312036"></a>

## AActor::GetInputAxisValue

Source/Runtime/Engine/Private/Actor.cpp, строка 4951 · function

```
float AActor::GetInputAxisValue(const FName InputAxisName) const
```

AST · строки 4951–4961

```
4953 Объявляет — float Value = 0.f;
4955 Если (InputComponent)
4957   Записывает в Value значение InputComponent->GetAxisValue(InputAxisName)
4960 Возвращает Value
```

<a id="sym-1312037"></a>

## AActor::GetInputAxisKeyValue

Source/Runtime/Engine/Private/Actor.cpp, строка 4963 · function

```
float AActor::GetInputAxisKeyValue(const FKey InputAxisKey) const
```

AST · строки 4963–4973

```
4965 Объявляет — float Value = 0.f;
4967 Если (InputComponent)
4969   Записывает в Value значение InputComponent->GetAxisKeyValue(InputAxisKey)
4972 Возвращает Value
```

<a id="sym-1312038"></a>

## AActor::GetInputVectorAxisValue

Source/Runtime/Engine/Private/Actor.cpp, строка 4975 · function

```
FVector AActor::GetInputVectorAxisValue(const FKey InputAxisKey) const
```

AST · строки 4975–4985

```
4977 Объявляет — FVector Value = FVector::ZeroVector;
4979 Если (InputComponent)
4981   Записывает в Value значение InputComponent->GetVectorAxisValue(InputAxisKey)
4984 Возвращает Value
```

<a id="sym-1312039"></a>

## AActor::SetActorLocation

Source/Runtime/Engine/Private/Actor.cpp, строка 4987 · function

```
bool AActor::SetActorLocation(const FVector & NewLocation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 4987–5000

```
4989 Если (RootComponent)
4991   Объявляет — const FVector Delta = NewLocation - GetActorLocation();
4992   Возвращает RootComponent->MoveComponent(Delta, GetActorQuat(), bSweep, OutSweepHitResult, MOVECOMP_NoFlags, Teleport)
4994 Иначе
4994   Если (OutSweepHitResult)
4996     Записывает в *OutSweepHitResult значение FHitResult()
4999 Возвращает false
```

<a id="sym-1312040"></a>

## AActor::SetActorRotation

Source/Runtime/Engine/Private/Actor.cpp, строка 5002 · function

```
bool AActor::SetActorRotation(FRotator NewRotation,ETeleportType Teleport)
```

AST · строки 5002–5017

```
5004 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
5005   Если (NewRotation.ContainsNaN())
5007     Вызывает logOrEnsureNanError(TEXT("AActor::SetActorRotation found NaN in FRotator NewRotation"))
5008     Записывает в NewRotation значение FRotator::ZeroRotator
5011 Если (RootComponent)
5013   Возвращает RootComponent->MoveComponent(FVector::ZeroVector, NewRotation, true, nullptr, MOVECOMP_NoFlags, Teleport)
5016 Возвращает false
```

<a id="sym-1312041"></a>

## AActor::SetActorRotation

Source/Runtime/Engine/Private/Actor.cpp, строка 5019 · function

```
bool AActor::SetActorRotation(const FQuat & NewRotation,ETeleportType Teleport)
```

AST · строки 5019–5033

```
5021 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
5022   Если (NewRotation.ContainsNaN())
5024     Вызывает logOrEnsureNanError(TEXT("AActor::SetActorRotation found NaN in FQuat NewRotation"))
5027 Если (RootComponent)
5029   Возвращает RootComponent->MoveComponent(FVector::ZeroVector, NewRotation, true, nullptr, MOVECOMP_NoFlags, Teleport)
5032 Возвращает false
```

<a id="sym-1312042"></a>

## AActor::SetActorLocationAndRotation

Source/Runtime/Engine/Private/Actor.cpp, строка 5035 · function

```
bool AActor::SetActorLocationAndRotation(FVector NewLocation,FRotator NewRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5035–5055

```
5037 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
5038   Если (NewRotation.ContainsNaN())
5040     Вызывает logOrEnsureNanError(TEXT("AActor::SetActorLocationAndRotation found NaN in FRotator NewRotation"))
5041     Записывает в NewRotation значение FRotator::ZeroRotator
5044 Если (RootComponent)
5046   Объявляет — const FVector Delta = NewLocation - GetActorLocation();
5047   Возвращает RootComponent->MoveComponent(Delta, NewRotation, bSweep, OutSweepHitResult, MOVECOMP_NoFlags, Teleport)
5049 Иначе
5049   Если (OutSweepHitResult)
5051     Записывает в *OutSweepHitResult значение FHitResult()
5054 Возвращает false
```

<a id="sym-1312043"></a>

## AActor::SetActorLocationAndRotation

Source/Runtime/Engine/Private/Actor.cpp, строка 5057 · function

```
bool AActor::SetActorLocationAndRotation(FVector NewLocation,const FQuat & NewRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5057–5076

```
5059 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
5060   Если (NewRotation.ContainsNaN())
5062     Вызывает logOrEnsureNanError(TEXT("AActor::SetActorLocationAndRotation found NaN in FQuat NewRotation"))
5065 Если (RootComponent)
5067   Объявляет — const FVector Delta = NewLocation - GetActorLocation();
5068   Возвращает RootComponent->MoveComponent(Delta, NewRotation, bSweep, OutSweepHitResult, MOVECOMP_NoFlags, Teleport)
5070 Иначе
5070   Если (OutSweepHitResult)
5072     Записывает в *OutSweepHitResult значение FHitResult()
5075 Возвращает false
```

<a id="sym-1312044"></a>

## AActor::SetActorScale3D

Source/Runtime/Engine/Private/Actor.cpp, строка 5078 · function

```
void AActor::SetActorScale3D(FVector NewScale3D)
```

AST · строки 5078–5084

```
5080 Если (RootComponent)
5082   Вызывает RootComponent->SetWorldScale3D(NewScale3D)
```

<a id="sym-1312045"></a>

## AActor::GetActorScale3D

Source/Runtime/Engine/Private/Actor.cpp, строка 5087 · function

```
FVector AActor::GetActorScale3D() const
```

AST · строки 5087–5094

```
5089 Если (RootComponent)
5091   Возвращает RootComponent->GetComponentScale()
5093 Возвращает FVector(1,1,1)
```

<a id="sym-1312046"></a>

## AActor::AddActorWorldOffset

Source/Runtime/Engine/Private/Actor.cpp, строка 5096 · function

```
void AActor::AddActorWorldOffset(FVector DeltaLocation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5096–5106

```
5098 Если (RootComponent)
5100   Вызывает RootComponent->AddWorldOffset(DeltaLocation, bSweep, OutSweepHitResult, Teleport)
5102 Иначе
5102   Если (OutSweepHitResult)
5104     Записывает в *OutSweepHitResult значение FHitResult()
```

<a id="sym-1312047"></a>

## AActor::AddActorWorldRotation

Source/Runtime/Engine/Private/Actor.cpp, строка 5108 · function

```
void AActor::AddActorWorldRotation(FRotator DeltaRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5108–5118

```
5110 Если (RootComponent)
5112   Вызывает RootComponent->AddWorldRotation(DeltaRotation, bSweep, OutSweepHitResult, Teleport)
5114 Иначе
5114   Если (OutSweepHitResult)
5116     Записывает в *OutSweepHitResult значение FHitResult()
```

<a id="sym-1312048"></a>

## AActor::AddActorWorldRotation

Source/Runtime/Engine/Private/Actor.cpp, строка 5120 · function

```
void AActor::AddActorWorldRotation(const FQuat & DeltaRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5120–5130

```
5122 Если (RootComponent)
5124   Вызывает RootComponent->AddWorldRotation(DeltaRotation, bSweep, OutSweepHitResult, Teleport)
5126 Иначе
5126   Если (OutSweepHitResult)
5128     Записывает в *OutSweepHitResult значение FHitResult()
```

<a id="sym-1312049"></a>

## AActor::AddActorWorldTransform

Source/Runtime/Engine/Private/Actor.cpp, строка 5132 · function

```
void AActor::AddActorWorldTransform(const FTransform & DeltaTransform,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5132–5142

```
5134 Если (RootComponent)
5136   Вызывает RootComponent->AddWorldTransform(DeltaTransform, bSweep, OutSweepHitResult, Teleport)
5138 Иначе
5138   Если (OutSweepHitResult)
5140     Записывает в *OutSweepHitResult значение FHitResult()
```

<a id="sym-1312050"></a>

## AActor::AddActorWorldTransformKeepScale

Source/Runtime/Engine/Private/Actor.cpp, строка 5144 · function

```
void AActor::AddActorWorldTransformKeepScale(const FTransform & DeltaTransform,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5144–5154

```
5146 Если (RootComponent)
5148   Вызывает RootComponent->AddWorldTransformKeepScale(DeltaTransform, bSweep, OutSweepHitResult, Teleport)
5150 Иначе
5150   Если (OutSweepHitResult)
5152     Записывает в *OutSweepHitResult значение FHitResult()
```

<a id="sym-1312051"></a>

## AActor::SetActorTransform

Source/Runtime/Engine/Private/Actor.cpp, строка 5156 · function

```
bool AActor::SetActorTransform(const FTransform & NewTransform,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5156–5181

```
5160 Если (RootComponent)
5162   Если (ensureMsgf(!NewTransform.ContainsNaN(), TEXT("SetActorTransform: Get NAN Transform data for %s: %s"), *GetNameSafe(this), *NewTransform.ToString()))
5164     Вызывает RootComponent->SetWorldTransform(NewTransform, bSweep, OutSweepHitResult, Teleport)
5166   Иначе
5168     Если (OutSweepHitResult)
5170       Записывает в *OutSweepHitResult значение FHitResult()
5173   Возвращает true
5176 Если (OutSweepHitResult)
5178   Записывает в *OutSweepHitResult значение FHitResult()
5180 Возвращает false
```

<a id="sym-1312052"></a>

## AActor::AddActorLocalOffset

Source/Runtime/Engine/Private/Actor.cpp, строка 5183 · function

```
void AActor::AddActorLocalOffset(FVector DeltaLocation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5183–5193

```
5185 Если (RootComponent)
5187   Вызывает RootComponent->AddLocalOffset(DeltaLocation, bSweep, OutSweepHitResult, Teleport)
5189 Иначе
5189   Если (OutSweepHitResult)
5191     Записывает в *OutSweepHitResult значение FHitResult()
```

<a id="sym-1312053"></a>

## AActor::AddActorLocalRotation

Source/Runtime/Engine/Private/Actor.cpp, строка 5195 · function

```
void AActor::AddActorLocalRotation(FRotator DeltaRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5195–5205

```
5197 Если (RootComponent)
5199   Вызывает RootComponent->AddLocalRotation(DeltaRotation, bSweep, OutSweepHitResult, Teleport)
5201 Иначе
5201   Если (OutSweepHitResult)
5203     Записывает в *OutSweepHitResult значение FHitResult()
```

<a id="sym-1312054"></a>

## AActor::AddActorLocalRotation

Source/Runtime/Engine/Private/Actor.cpp, строка 5207 · function

```
void AActor::AddActorLocalRotation(const FQuat & DeltaRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5207–5217

```
5209 Если (RootComponent)
5211   Вызывает RootComponent->AddLocalRotation(DeltaRotation, bSweep, OutSweepHitResult, Teleport)
5213 Иначе
5213   Если (OutSweepHitResult)
5215     Записывает в *OutSweepHitResult значение FHitResult()
```

<a id="sym-1312055"></a>

## AActor::AddActorLocalTransform

Source/Runtime/Engine/Private/Actor.cpp, строка 5219 · function

```
void AActor::AddActorLocalTransform(const FTransform & NewTransform,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5219–5229

```
5221 Если (RootComponent)
5223   Вызывает RootComponent->AddLocalTransform(NewTransform, bSweep, OutSweepHitResult, Teleport)
5225 Иначе
5225   Если (OutSweepHitResult)
5227     Записывает в *OutSweepHitResult значение FHitResult()
```

<a id="sym-1312056"></a>

## AActor::SetActorRelativeLocation

Source/Runtime/Engine/Private/Actor.cpp, строка 5231 · function

```
void AActor::SetActorRelativeLocation(FVector NewRelativeLocation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5231–5241

```
5233 Если (RootComponent)
5235   Вызывает RootComponent->SetRelativeLocation(NewRelativeLocation, bSweep, OutSweepHitResult, Teleport)
5237 Иначе
5237   Если (OutSweepHitResult)
5239     Записывает в *OutSweepHitResult значение FHitResult()
```

<a id="sym-1312057"></a>

## AActor::SetActorRelativeRotation

Source/Runtime/Engine/Private/Actor.cpp, строка 5243 · function

```
void AActor::SetActorRelativeRotation(FRotator NewRelativeRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5243–5253

```
5245 Если (RootComponent)
5247   Вызывает RootComponent->SetRelativeRotation(NewRelativeRotation, bSweep, OutSweepHitResult, Teleport)
5249 Иначе
5249   Если (OutSweepHitResult)
5251     Записывает в *OutSweepHitResult значение FHitResult()
```

<a id="sym-1312058"></a>

## AActor::SetActorRelativeRotation

Source/Runtime/Engine/Private/Actor.cpp, строка 5255 · function

```
void AActor::SetActorRelativeRotation(const FQuat & NewRelativeRotation,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5255–5265

```
5257 Если (RootComponent)
5259   Вызывает RootComponent->SetRelativeRotation(NewRelativeRotation, bSweep, OutSweepHitResult, Teleport)
5261 Иначе
5261   Если (OutSweepHitResult)
5263     Записывает в *OutSweepHitResult значение FHitResult()
```

<a id="sym-1312059"></a>

## AActor::SetActorRelativeTransform

Source/Runtime/Engine/Private/Actor.cpp, строка 5267 · function

```
void AActor::SetActorRelativeTransform(const FTransform & NewRelativeTransform,bool bSweep,FHitResult * OutSweepHitResult,ETeleportType Teleport)
```

AST · строки 5267–5277

```
5269 Если (RootComponent)
5271   Вызывает RootComponent->SetRelativeTransform(NewRelativeTransform, bSweep, OutSweepHitResult, Teleport)
5273 Иначе
5273   Если (OutSweepHitResult)
5275     Записывает в *OutSweepHitResult значение FHitResult()
```

<a id="sym-1312060"></a>

## AActor::SetActorRelativeScale3D

Source/Runtime/Engine/Private/Actor.cpp, строка 5279 · function

```
void AActor::SetActorRelativeScale3D(FVector NewRelativeScale)
```

AST · строки 5279–5291

```
5281 Если (RootComponent)
5283   Если (NewRelativeScale.ContainsNaN())
5285     Вызывает FMessageLog("Blueprint").Warning(FText::Format(LOCTEXT("InvalidScale", "Scale '{0}' is not valid."), FText::FromString(NewRelativeScale.ToString())))
5286     Завершает вызов без значения
5289   Вызывает RootComponent->SetRelativeScale3D(NewRelativeScale)
```

<a id="sym-1312061"></a>

## AActor::GetActorRelativeScale3D

Source/Runtime/Engine/Private/Actor.cpp, строка 5293 · function

```
FVector AActor::GetActorRelativeScale3D() const
```

AST · строки 5293–5300

```
5295 Если (RootComponent)
5297   Возвращает RootComponent->GetRelativeScale3D()
5299 Возвращает FVector(1,1,1)
```

<a id="sym-1312062"></a>

## AActor::MarkNeedsRecomputeBoundsOnceForGame

Source/Runtime/Engine/Private/Actor.cpp, строка 5302 · function

```
void AActor::MarkNeedsRecomputeBoundsOnceForGame()
```

AST · строки 5302–5311

```
5304 Вызывает ForEachComponent<USceneComponent>(true, [](USceneComponent* SceneComponent) { if (SceneComponent && SceneComponent->bComputeBoundsOnceForGame) { SceneComponent->bComputedBoundsOnceForGame = false; } })
```

<a id="sym-1312063"></a>

## AActor::MarkNeedsRecomputeBoundsOnceForGame::__anon896a7d511002

Source/Runtime/Engine/Private/Actor.cpp, строка 5305 · function

```
AActor::MarkNeedsRecomputeBoundsOnceForGame::__anon896a7d511002(USceneComponent* SceneComponent)
```

Лямбда AST · строки 5305–5310

```
5304 Захват лямбды — []
5306 Если (SceneComponent && SceneComponent->bComputeBoundsOnceForGame)
5308   Записывает в SceneComponent->bComputedBoundsOnceForGame значение false
```

<a id="sym-1312064"></a>

## AActor::SetActorHiddenInGame

Source/Runtime/Engine/Private/Actor.cpp, строка 5313 · function

```
void AActor::SetActorHiddenInGame(bool bNewHidden)
```

AST · строки 5313–5320

```
5315 Если (IsHidden() != bNewHidden)
5317   Вызывает SetHidden(bNewHidden)
5318   Вызывает UpdateComponentVisibility()
```

<a id="sym-1312065"></a>

## AActor::SetActorEnableCollision

Source/Runtime/Engine/Private/Actor.cpp, строка 5322 · function

```
void AActor::SetActorEnableCollision(bool bNewActorEnableCollision)
```

AST · строки 5322–5340

```
5324 Если (bActorEnableCollision != bNewActorEnableCollision)
5326   Записывает в bActorEnableCollision значение bNewActorEnableCollision
5329   Объявляет — TInlineComponentArray<UActorComponent*> Components;
5330   Вызывает GetComponents(Components)
5332   Цикл — for(int32 CompIdx=0; CompIdx<Components.Num(); CompIdx++)
5334     Вызывает Components[CompIdx]->OnActorEnableCollisionChanged()
5338   Вызывает UpdateOverlaps()
```

<a id="sym-1312066"></a>

## AActor::Destroy

Source/Runtime/Engine/Private/Actor.cpp, строка 5343 · function

```
bool AActor::Destroy(bool bNetForce,bool bShouldModifyLevel)
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

AST · строки 5343–5360

```
5346 Если (!IsPendingKillPending())
5348   Объявляет — UWorld* World = GetWorld();
5349   Если (World)
5351     Вызывает World->DestroyActor( this, bNetForce, bShouldModifyLevel )
5353   Иначе
5355     Вызывает UE_LOGF(LogSpawn, Warning, "Destroying %ls, which doesn't have a valid world pointer", *GetPathName())
5359 Возвращает IsPendingKillPending()
```

<a id="sym-1312067"></a>

## AActor::K2_DestroyActor

Source/Runtime/Engine/Private/Actor.cpp, строка 5362 · function

```
void AActor::K2_DestroyActor()
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5362–5365

```
5364 Вызывает Destroy()
```

<a id="sym-1312068"></a>

## AActor::SetRootComponent

Source/Runtime/Engine/Private/Actor.cpp, строка 5367 · function

```
bool AActor::SetRootComponent(class USceneComponent * NewRootComponent)
```

AST · строки 5367–5394

```
5370 Если (ensure(NewRootComponent == nullptr || NewRootComponent->GetOwner() == this))
5372   Если (RootComponent != NewRootComponent)
5374     Вызывает Modify()
5376     Объявляет — USceneComponent* OldRootComponent = RootComponent;
5377     Записывает в RootComponent значение NewRootComponent
5380     Если (NewRootComponent)
5382       Вызывает NewRootComponent->NotifyIsRootComponentChanged(true)
5385     Если (OldRootComponent)
5387       Вызывает OldRootComponent->NotifyIsRootComponentChanged(false)
5390   Возвращает true
5393 Возвращает false
```

<a id="sym-1312069"></a>

## AActor::GetActorBounds

Source/Runtime/Engine/Private/Actor.cpp, строка 5396 · function

```
void AActor::GetActorBounds(bool bOnlyCollidingComponents,FVector & Origin,FVector & BoxExtent,bool bIncludeFromChildActors) const
```

AST · строки 5396–5402

```
5398 Объявляет — const FBox Bounds = GetComponentsBoundingBox(!bOnlyCollidingComponents, bIncludeFromChildActors);
5401 Вызывает Bounds.GetCenterAndExtents(Origin, BoxExtent)
```

<a id="sym-1312070"></a>

## AActor::GetWorldSettings

Source/Runtime/Engine/Private/Actor.cpp, строка 5405 · function

```
AWorldSettings * AActor::GetWorldSettings() const
```

AST · строки 5405–5409

```
5407 Объявляет — UWorld* World = GetWorld();
5408 Возвращает (World ? World->GetWorldSettings() : nullptr)
```

<a id="sym-1312071"></a>

## GetNetDriver_Internal

Source/Runtime/Engine/Private/Actor.cpp, строка 5411 · function

```
UNetDriver * GetNetDriver_Internal(UWorld * World,FName NetDriverName)
```

AST · строки 5411–5419

```
5413 Если (NetDriverName == NAME_GameNetDriver)
5415   Возвращает (World ? World->GetNetDriver() : nullptr)
5418 Возвращает GEngine->FindNamedNetDriver(World, NetDriverName)
```

<a id="sym-1312072"></a>

## AActor::InternalGetNetMode

Source/Runtime/Engine/Private/Actor.cpp, строка 5422 · function

```
ENetMode AActor::InternalGetNetMode() const
```

AST · строки 5422–5438

```
5424 Объявляет — UWorld* World = GetWorld();
5425 Объявляет — UNetDriver* NetDriver = GetNetDriver_Internal(World, NetDriverName);
5426 Если (NetDriver != nullptr)
5428   Возвращает NetDriver->GetNetMode()
5431 Если (World)
5434   Возвращает World->GetNetMode()
5437 Возвращает NM_Standalone
```

<a id="sym-1312073"></a>

## AActor::GetNetDriver

Source/Runtime/Engine/Private/Actor.cpp, строка 5440 · function

```
UNetDriver * AActor::GetNetDriver() const
```

AST · строки 5440–5443

```
5442 Возвращает GetNetDriver_Internal(GetWorld(), NetDriverName)
```

<a id="sym-1312074"></a>

## AActor::SetNetDriverName

Source/Runtime/Engine/Private/Actor.cpp, строка 5445 · function

```
void AActor::SetNetDriverName(FName NewNetDriverName)
```

AST · строки 5445–5462

```
5447 Если (NewNetDriverName != NetDriverName)
5449   Объявляет — UWorld* World = GetWorld();
5450   Если (World)
5452     Вызывает World->RemoveNetworkActor(this)
5455   Записывает в NetDriverName значение NewNetDriverName
5457   Если (World)
5459     Вызывает World->AddNetworkActor(this)
```

<a id="sym-1312075"></a>

## AActor::GetFunctionCallspace

Source/Runtime/Engine/Private/Actor.cpp, строка 5467 · function

```
int32 AActor::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

AST · строки 5467–5666

```
5469 Если (GAllowActorScriptExecutionInEditor)
5472   Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace ScriptExecutionInEditor: %s"), *Function->GetName())
5473   Возвращает FunctionCallspace::Local
5476 Если ((Function->FunctionFlags & FUNC_Static) || (GetWorld() == nullptr))
5479   Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace Static: %s"), *Function->GetName())
5481   Возвращает GEngine->GetGlobalFunctionCallspace(Function, this, Stack)
5484 Объявляет — const ENetRole LocalRole = GetLocalRole();
5487 Объявляет — FunctionCallspace::Type Callspace = (LocalRole < ROLE_Authority) && Function->HasAllFunctionFlags(FUNC_BlueprintAuthorityOnly) ? FunctionCallspace::Absorbed : FunctionCallspace::Local;
5489 Если (!IsValidChecked(this))
5493   Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace: IsPendingKill %s %s"), *Function->GetName(), FunctionCallspace::ToString(Callspace))
5494   Возвращает Callspace
5497 Если (Function->FunctionFlags & FUNC_NetRequest)
5500   Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace NetRequest: %s"), *Function->GetName())
5501   Возвращает FunctionCallspace::Remote
5504 Если (Function->FunctionFlags & FUNC_NetResponse)
5506   Если (Function->RPCId > 0)
5509     Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace NetResponse Local: %s"), *Function->GetName())
5510     Возвращает FunctionCallspace::Local
5514   Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace NetResponse Absorbed: %s"), *Function->GetName())
5515   Возвращает FunctionCallspace::Absorbed
5518 Объявляет — const ENetMode NetMode = GetNetMode();
5520 Если (NetMode == NM_Standalone)
5522   Если (LocalRole < ROLE_Authority && (Function->FunctionFlags & FUNC_NetServer))
5525     Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace No Authority Server Call Absorbed: %s"), *Function->GetName())
5526     Возвращает FunctionCallspace::Absorbed
5530   Возвращает FunctionCallspace::Local
5534 Если (NetMode == NM_DedicatedServer && Function->HasAllFunctionFlags(FUNC_BlueprintCosmetic))
5536   Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace Blueprint Cosmetic Absorbed: %s"), *Function->GetName())
5537   Возвращает FunctionCallspace::Absorbed
5540 Если (!(Function->FunctionFlags & FUNC_Net))
5543   Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace Not Net: %s %s"), *Function->GetName(), FunctionCallspace::ToString(Callspace))
5544   Возвращает Callspace
5547 Объявляет — bool bIsServer = NetMode == NM_ListenServer || NetMode == NM_DedicatedServer;
5550 Цикл с условием — while (Function->GetSuperFunction() != nullptr)
5552   Записывает в Function значение Function->GetSuperFunction()
5555 Если ((Function->FunctionFlags & FUNC_NetMulticast))
5557   Если (bIsServer)
5560     Если (RemoteRole != ROLE_None)
5562       Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace Multicast: %s"), *Function->GetName())
5563       Возвращает (FunctionCallspace::Local | FunctionCallspace::Remote)
5566     Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace Multicast NoRemoteRole: %s"), *Function->GetName())
5567     Возвращает FunctionCallspace::Local
5569   Иначе
5572     Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace Multicast Client: %s %s"), *Function->GetName(), FunctionCallspace::ToString(Callspace))
5573     Возвращает Callspace
5577 Если (Function->FunctionFlags & (FUNC_NetServer | FUNC_NetClient | FUNC_NetMulticast))
5582   Если (bIsServer && !(Function->FunctionFlags & FUNC_NetClient))
5585     Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace Server calling Server function: %s %s"), *Function->GetName(), FunctionCallspace::ToString(Callspace))
5586     Возвращает Callspace
5589   Если (!bIsServer && !(Function->FunctionFlags & FUNC_NetServer))
5592     Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace Client calling Client function: %s %s"), *Function->GetName(), FunctionCallspace::ToString(Callspace))
5593     Возвращает Callspace
5596 Иначе
5596   Если (UE::Net::Private::FCoreNetContext::Get()->GetCurrentRemoteFunctionMode() == UE::Net::Private::ERemoteFunctionMode::Receiving)
5599     Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace Received a Remote function, calling: %s %s"), *Function->GetName(), FunctionCallspace::ToString(Callspace))
5600     Возвращает Callspace
5604 Если (LocalRole == ROLE_Authority)
5606   Объявляет — UNetConnection* NetConnection = GetNetConnection();
5607   Если (NetConnection == nullptr)
5609     Объявляет — UPlayer *ClientPlayer = GetNetOwningPlayer();
5610     Если (ClientPlayer == nullptr)
5613       Если (HasNetOwner())
5616         Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace Client without owner absorbed %s"), *Function->GetName())
5617         Возвращает FunctionCallspace::Absorbed
5620       Если ((Function->FunctionFlags & (FUNC_NetServer | FUNC_NetClient | FUNC_NetMulticast)) == 0)
5623         Вызывает UE_LOGF(LogNet, Error, "GetFunctionCallspace calling a Remote function without owner, absorbing: %ls", *Function->GetName())
5624         Возвращает FunctionCallspace::Absorbed
5628       Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace authority non client owner %s %s"), *Function->GetName(), FunctionCallspace::ToString(Callspace))
5629       Возвращает Callspace
5631     Иначе
5631       Если (Cast<ULocalPlayer>(ClientPlayer) != nullptr)
5634         Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace Client local function: %s %s"), *Function->GetName(), FunctionCallspace::ToString(Callspace))
5635         Возвращает Callspace
5638   Иначе
5638     Если (!NetConnection->Driver || !NetConnection->Driver->World)
5641       Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace NetConnection with no driver or world absorbed: %s %s %s"), *Function->GetName(), NetConnection->Driver ? *NetConnection->Driver->GetName() : TEXT("NoNetDriver"), NetConnection->Driver && NetConnection->Driver->World ? *NetConnection->Driver->World->GetName() : TEXT("NoWorld"))
5645       Возвращает FunctionCallspace::Absorbed
5652 Если (RemoteRole == ROLE_None)
5654   Если (!bIsServer)
5656     Вызывает UE_LOGF(LogNet, Warning, "Client is absorbing remote function %ls on actor %ls because RemoteRole is ROLE_None", *Function->GetName(), *GetName() )
5659   Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace RemoteRole None absorbed %s"), *Function->GetName())
5660   Возвращает FunctionCallspace::Absorbed
5664 Вызывает DEBUG_CALLSPACE(TEXT("GetFunctionCallspace RemoteRole Remote %s"), *Function->GetName())
5665 Возвращает FunctionCallspace::Remote
```

<a id="sym-1312076"></a>

## AActor::CallRemoteFunction

Source/Runtime/Engine/Private/Actor.cpp, строка 5668 · function

```
bool AActor::CallRemoteFunction(UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack)
```

AST · строки 5668–5688

```
5670 Объявляет — bool bProcessed = false;
5672 Если (UWorld* MyWorld = GetWorld())
5674   Если (FWorldContext* const Context = GEngine->GetWorldContextFromWorld(MyWorld))
5676     Перебор — for (FNamedNetDriver& Driver : Context->ActiveNetDrivers)
5678       Если (Driver.NetDriver != nullptr && Driver.NetDriver->ShouldReplicateFunction(this, Function))
5680         Вызывает Driver.NetDriver->ProcessRemoteFunction(this, Function, Parameters, OutParms, Stack, nullptr)
5681         Записывает в bProcessed значение true
5687 Возвращает bProcessed
```

<a id="sym-1312077"></a>

## AActor::DispatchPhysicsCollisionHit

Source/Runtime/Engine/Private/Actor.cpp, строка 5690 · function

```
void AActor::DispatchPhysicsCollisionHit(const FRigidBodyCollisionInfo & MyInfo,const FRigidBodyCollisionInfo & OtherInfo,const FCollisionImpactData & RigidCollisionData)
```

AST · строки 5690–5736

```
5692 Ветка препроцессора — #if 0
5693   Если (true)
5695     Объявляет — FString MyName = MyInfo.Component ? FString(*MyInfo.Component->GetPathName()) : FString();
5696     Объявляет — FString OtherName = OtherInfo.Component ? FString(*OtherInfo.Component->GetPathName()) : FString();
5697     Вызывает UE_LOGF(LogPhysics, Log, "COLLIDE! %ls - %ls", *MyName, *OtherName )
5701 Вызывает checkSlow(RigidCollisionData.ContactInfos.Num() > 0)
5704 Объявляет — const FRigidBodyContactInfo& ContactInfo = RigidCollisionData.ContactInfos[0];
5706 Объявляет — FHitResult Result;
5707 Записывает в Result.Location значение Result.ImpactPoint = ContactInfo.ContactPosition
5708 Записывает в Result.Normal значение Result.ImpactNormal = ContactInfo.ContactNormal
5709 Записывает в Result.PenetrationDepth значение ContactInfo.ContactPenetration
5710 Записывает в Result.PhysMaterial значение ContactInfo.PhysMaterial[1]
5711 Записывает в Result.Component значение OtherInfo.Component
5712 Записывает в Result.MyItem значение MyInfo.BodyIndex
5713 Записывает в Result.Item значение OtherInfo.BodyIndex
5714 Записывает в Result.BoneName значение OtherInfo.BoneName
5715 Записывает в Result.MyBoneName значение MyInfo.BoneName
5716 Записывает в Result.bBlockingHit значение true
5718 Объявляет — AActor* Actor = OtherInfo.Actor.Get();
5719 Объявляет — UPrimitiveComponent* Component = OtherInfo.Component.Get();
5720 Записывает в Result.HitObjectHandle значение FActorInstanceHandle(Actor, Component, OtherInfo.BodyIndex)
5722 Вызывает NotifyHit(MyInfo.Component.Get(), Actor, Component, true, Result.Location, Result.Normal, RigidCollisionData.TotalNormalImpulse, Result)
5726 Если (OnActorHit.IsBound())
5728   Вызывает OnActorHit.Broadcast(this, OtherInfo.Actor.Get(), RigidCollisionData.TotalNormalImpulse, Result)
5731 Объявляет — UPrimitiveComponent* MyInfoComponent = MyInfo.Component.Get();
5732 Если (MyInfoComponent && MyInfoComponent->OnComponentHit.IsBound())
5734   Вызывает MyInfoComponent->OnComponentHit.Broadcast(MyInfoComponent, OtherInfo.Actor.Get(), OtherInfo.Component.Get(), RigidCollisionData.TotalNormalImpulse, Result)
```

<a id="sym-1312078"></a>

## AActor::IsTemporarilyHiddenInEditor

Source/Runtime/Engine/Private/Actor.cpp, строка 5739 · function

```
bool AActor::IsTemporarilyHiddenInEditor(const bool bIncludeParent) const
```

AST · строки 5739–5755

```
5741 Если (bHiddenEdTemporary)
5743   Возвращает true
5746 Если (bIncludeParent)
5748   Если (UChildActorComponent* ParentCAC = ParentComponent.Get())
5750     Возвращает ParentCAC->GetOwner()->IsTemporarilyHiddenInEditor(true)
5754 Возвращает false
```

<a id="sym-1312079"></a>

## AActor::IsSelectionParentOfAttachedActors

Source/Runtime/Engine/Private/Actor.cpp, строка 5758 · function

```
bool AActor::IsSelectionParentOfAttachedActors() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5758–5761

```
5760 Возвращает false
```

<a id="sym-1312080"></a>

## AActor::IsSelectionChild

Source/Runtime/Engine/Private/Actor.cpp, строка 5763 · function

```
bool AActor::IsSelectionChild() const
```

AST · строки 5763–5782

```
5765 Если (IsChildActor())
5767   Возвращает true
5770 Объявляет — const AActor* AttachParent = GetAttachParentActor();
5771 Цикл с условием — while (AttachParent != nullptr)
5773   Если (AttachParent->IsSelectionParentOfAttachedActors())
5775     Возвращает true
5778   Записывает в AttachParent значение AttachParent->GetAttachParentActor()
5781 Возвращает false
```

<a id="sym-1312081"></a>

## AActor::GetSelectionParent

Source/Runtime/Engine/Private/Actor.cpp, строка 5784 · function

```
AActor * AActor::GetSelectionParent() const
```

AST · строки 5784–5803

```
5786 Если (!UChildActorComponent::ExperimentalAllowPerInstanceChildActorProperties() && IsChildActor())
5788   Возвращает GetParentActor()
5791 Объявляет — AActor* AttachParent = GetAttachParentActor();
5792 Цикл с условием — while (AttachParent != nullptr)
5794   Если (AttachParent->IsSelectionParentOfAttachedActors())
5796     Возвращает AttachParent
5799   Записывает в AttachParent значение AttachParent->GetAttachParentActor()
5802 Возвращает nullptr
```

<a id="sym-1312082"></a>

## AActor::SupportsSubRootSelection

Source/Runtime/Engine/Private/Actor.cpp, строка 5805 · function

```
bool AActor::SupportsSubRootSelection() const
```

AST · строки 5805–5815

```
5807 Ветка препроцессора — #if WITH_EDITOR
5808   Если (IsInLevelInstance())
5810     Возвращает UWorld::GetSubsystem<ULevelInstanceSubsystem>(GetWorld())->IsSubSelectionEnabled()
5814 Возвращает false
```

<a id="sym-1312083"></a>

## AActor::GetRootSelectionParent

Source/Runtime/Engine/Private/Actor.cpp, строка 5817 · function

```
AActor * AActor::GetRootSelectionParent() const
```

AST · строки 5817–5825

```
5819 Объявляет — AActor* Parent = GetSelectionParent();
5820 Цикл с условием — while (Parent != nullptr && Parent->IsSelectionChild())
5822   Записывает в Parent значение Parent->GetSelectionParent()
5824 Возвращает Parent
```

<a id="sym-1312084"></a>

## AActor::IsActorOrSelectionParentSelected

Source/Runtime/Engine/Private/Actor.cpp, строка 5827 · function

```
bool AActor::IsActorOrSelectionParentSelected() const
```

AST · строки 5827–5830

```
5829 Возвращает IsSelected() || (GetSelectionParent() && GetSelectionParent()->IsActorOrSelectionParentSelected())
```

<a id="sym-1312085"></a>

## AActor::PushSelectionToProxies

Source/Runtime/Engine/Private/Actor.cpp, строка 5832 · function

```
void AActor::PushSelectionToProxies()
```

AST · строки 5832–5877

```
5834 Объявляет — TInlineComponentArray<UActorComponent*> Components;
5835 Вызывает GetComponents(Components)
5838 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Components.Num(); ComponentIndex++)
5840   Объявляет — UActorComponent* Component = Components[ComponentIndex];
5841   Если (Component->IsRegistered())
5843     Если (UChildActorComponent* ChildActorComponent = Cast<UChildActorComponent>(Component))
5845       Если (AActor* ChildActor = ChildActorComponent->GetChildActor())
5847         Вызывает ChildActor->PushSelectionToProxies()
5851     Если (UPrimitiveComponent* PrimComponent = Cast<UPrimitiveComponent>(Component))
5853       Вызывает PrimComponent->PushSelectionToProxy()
5856     Если (ULightComponent* LightComponent = Cast<ULightComponent>(Component))
5858       Вызывает LightComponent->PushSelectionToProxy()
5863 Если (IsSelectionParentOfAttachedActors())
5865   Объявляет — TFunction<bool(AActor*)> PushAllChildrenToProxies = [&PushAllChildrenToProxies](AActor* AttachedActor) { AttachedActor->PushSelectionToProxies(); if (!AttachedActor->IsSelectionParentOfAttachedActors()) { AttachedActor->ForEachAttachedActors(PushAllChildrenToProxies); } return true; };
5875   Вызывает ForEachAttachedActors(PushAllChildrenToProxies)
```

<a id="sym-1312086"></a>

## AActor::PushSelectionToProxies::__anon896a7d511102

Source/Runtime/Engine/Private/Actor.cpp, строка 5866 · function

```
AActor::PushSelectionToProxies::__anon896a7d511102(AActor* AttachedActor)
```

Лямбда AST · строки 5866–5873

```
5865 Захват лямбды — [&PushAllChildrenToProxies]
5867 Вызывает AttachedActor->PushSelectionToProxies()
5868 Если (!AttachedActor->IsSelectionParentOfAttachedActors())
5870   Вызывает AttachedActor->ForEachAttachedActors(PushAllChildrenToProxies)
5872 Возвращает true
```

<a id="sym-1312087"></a>

## AActor::PushLevelInstanceEditingStateToProxies

Source/Runtime/Engine/Private/Actor.cpp, строка 5880 · function

```
void AActor::PushLevelInstanceEditingStateToProxies(bool bInEditingState)
```

AST · строки 5880–5909

```
5882 Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents;
5883 Вызывает GetComponents(PrimComponents)
5885 Если (bInEditingState)
5887   Вызывает EnumAddFlags(LevelInstanceFlags, ELevelInstanceFlags::IsInEditHierarchy)
5889 Иначе
5891   Вызывает EnumRemoveFlags(LevelInstanceFlags, ELevelInstanceFlags::IsInEditHierarchy)
5894 Перебор — for (const auto& PrimComponent : PrimComponents)
5896   Если (PrimComponent->IsRegistered())
5898     Вызывает PrimComponent->PushLevelInstanceEditingStateToProxy(bInEditingState)
5902 Объявляет — TFunction<bool(AActor*)> PushAllChildrenToProxies = [&PushAllChildrenToProxies, bInEditingState](AActor* AttachedActor) { AttachedActor->PushLevelInstanceEditingStateToProxies(bInEditingState); return true; };
5908 Вызывает ForEachAttachedActors(PushAllChildrenToProxies)
```

<a id="sym-1312088"></a>

## AActor::PushLevelInstanceEditingStateToProxies::__anon896a7d511202

Source/Runtime/Engine/Private/Actor.cpp, строка 5903 · function

```
AActor::PushLevelInstanceEditingStateToProxies::__anon896a7d511202(AActor* AttachedActor)
```

Лямбда AST · строки 5903–5906

```
5902 Захват лямбды — [&PushAllChildrenToProxies, bInEditingState]
5904 Вызывает AttachedActor->PushLevelInstanceEditingStateToProxies(bInEditingState)
5905 Возвращает true
```

<a id="sym-1312089"></a>

## AActor::IsChildActor

Source/Runtime/Engine/Private/Actor.cpp, строка 5912 · function

```
bool AActor::IsChildActor() const
```

Возвращает результат ParentComponent.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5912–5915

```
5914 Возвращает ParentComponent.IsValid()
```

<a id="sym-1312090"></a>

## AActor::GetParentComponent

Source/Runtime/Engine/Private/Actor.cpp, строка 5917 · function

```
UChildActorComponent * AActor::GetParentComponent() const
```

Возвращает результат ParentComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5917–5920

```
5919 Возвращает ParentComponent.Get()
```

<a id="sym-1312091"></a>

## AActor::GetParentActor

Source/Runtime/Engine/Private/Actor.cpp, строка 5922 · function

```
AActor * AActor::GetParentActor() const
```

AST · строки 5922–5931

```
5924 Объявляет — AActor* ParentActor = nullptr;
5925 Если (UChildActorComponent* ParentComponentPtr = GetParentComponent())
5927   Записывает в ParentActor значение ParentComponentPtr->GetOwner()
5930 Возвращает ParentActor
```

<a id="sym-1312092"></a>

## AActor::GetAllChildActors

Source/Runtime/Engine/Private/Actor.cpp, строка 5933 · function

```
void AActor::GetAllChildActors(TArray<AActor * > & ChildActors,bool bIncludeDescendants) const
```

AST · строки 5933–5949

```
5935 Объявляет — TInlineComponentArray<UChildActorComponent*> ChildActorComponents(this);
5937 Вызывает ChildActors.Reserve(ChildActors.Num() + ChildActorComponents.Num())
5938 Перебор — for (UChildActorComponent* CAC : ChildActorComponents)
5940   Если (AActor* ChildActor = CAC->GetChildActor())
5942     Вызывает ChildActors.Add(ChildActor)
5943     Если (bIncludeDescendants)
5945       Вызывает ChildActor->GetAllChildActors(ChildActors, true)
```

<a id="sym-1312093"></a>

## AActor::UnregisterAllComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 5954 · function

```
void AActor::UnregisterAllComponents(const bool bForReregister)
```

AST · строки 5954–5987

```
5958 Если (bHasRegisteredAllComponents)
5960   Если (UWorld* OwningWorld = GetWorld())
5962     Вызывает OwningWorld->NotifyPreUnregisterAllActorComponents(this)
5966 Объявляет — TInlineComponentArray<UActorComponent*> Components;
5967 Вызывает GetComponents(Components)
5969 Перебор — for(UActorComponent* Component : Components)
5971   Если ( Component->IsRegistered() && (!bForReregister || Component->AllowReregistration()))
5973     Вызывает Component->UnregisterComponent()
5977 Если (bHasRegisteredAllComponents || GOptimizeActorRegistration == 0)
5981   Записывает в bHasRegisteredAllComponents значение false
5983   Вызывает PostUnregisterAllComponents()
5986 Записывает в bHasPreRegisteredAllComponents значение false
```

<a id="sym-1312094"></a>

## AActor::PostUnregisterAllComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 5989 · function

```
void AActor::PostUnregisterAllComponents()
```

AST · строки 5989–5994

```
5991 Вызывает ensureMsgf(bHasRegisteredAllComponents == false, TEXT("bHasRegisteredAllComponents must be set to false prior to calling PostUnregisterAllComponents()"))
5993 Вызывает FNavigationSystem::OnActorUnregistered(*this)
```

<a id="sym-1312095"></a>

## AActor::RegisterAllComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 5996 · function

```
void AActor::RegisterAllComponents()
```

AST · строки 5996–6006

```
5998 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AActor_RegisterAllComponents)
6000 Вызывает PreRegisterAllComponents()
6001 Вызывает ensureMsgf(HasPreRegisteredAllComponents(), TEXT("Actor %s PreRegisterAllComponents implementation seems be to missing a call to AActor::PreRegisterAllComponents."), *this->GetFullName())
6004 Объявляет — bool bAllRegistered = IncrementalRegisterComponents(0);
6005 Вызывает ensureMsgf(bAllRegistered, TEXT("Actor %s RegisterAllComponents failed to register some components."), *this->GetFullName())
```

<a id="sym-1312096"></a>

## UE::Private::GetUnregisteredParent

Source/Runtime/Engine/Private/Actor.cpp, строка 6014 · function

```
USceneComponent * UE::Private::GetUnregisteredParent(UActorComponent * Component)
```

AST · строки 6014–6034

```
6016 Объявляет — USceneComponent* ParentComponent = nullptr;
6017 Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(Component);
6019 Цикл с условием — while ( SceneComponent && SceneComponent->GetAttachParent() && SceneComponent->GetAttachParent()->GetOwner() == Component->GetOwner() && !SceneComponent->GetAttachParent()->IsRegistered())
6024   Записывает в SceneComponent значение SceneComponent->GetAttachParent()
6025   Если (SceneComponent->bAutoRegister && IsValidChecked(SceneComponent))
6029     Записывает в ParentComponent значение SceneComponent
6033 Возвращает ParentComponent
```

<a id="sym-1312097"></a>

## UE::Private::GetNonPreRegisteredParent

Source/Runtime/Engine/Private/Actor.cpp, строка 6036 · function

```
USceneComponent * UE::Private::GetNonPreRegisteredParent(UActorComponent * Component)
```

AST · строки 6036–6057

```
6038 Объявляет — USceneComponent* ParentComponent = nullptr;
6039 Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(Component);
6041 Цикл с условием — while (SceneComponent && SceneComponent->GetAttachParent() && SceneComponent->GetAttachParent()->GetOwner() == Component->GetOwner() && !SceneComponent->GetAttachParent()->IsPreRegistering() && !SceneComponent->GetAttachParent()->IsPreRegistered())
6047   Записывает в SceneComponent значение SceneComponent->GetAttachParent()
6048   Если (SceneComponent->bAutoRegister && IsValidChecked(SceneComponent))
6052     Записывает в ParentComponent значение SceneComponent
6056 Возвращает ParentComponent
```

<a id="sym-1312098"></a>

## AActor::SupportsIncrementalPreUnregisterComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 6061 · function

```
bool AActor::SupportsIncrementalPreUnregisterComponents() const
```

AST · строки 6061–6067

```
6066 Возвращает !TimerHandle_LifeSpanExpired.IsValid()
```

<a id="sym-1312099"></a>

## AActor::IncrementalPreUnregisterComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 6069 · function

```
void AActor::IncrementalPreUnregisterComponents()
```

AST · строки 6069–6099

```
6071 Если (!SupportsIncrementalPreUnregisterComponents())
6073   Завершает вызов без значения
6076 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AActor::IncrementalPreUnregisterComponents)
6078 Объявляет — TInlineComponentArray<UActorComponent*> Components;
6079 Перебор — for (UActorComponent* Component : GetComponents())
6081   Если (Component && Component->ShouldIncrementalPreUnregister())
6083     Вызывает Components.Add(Component)
6087 Если (!Components.Num())
6089   Завершает вызов без значения
6093 Вызывает RegisterAllActorTickFunctions(false, true)
6095 Перебор — for (UActorComponent* Component : Components)
6097   Вызывает Component->PreUnregisterComponentFromWorld()
```

<a id="sym-1312100"></a>

## AActor::IncrementalPreRegisterComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 6101 · function

```
void AActor::IncrementalPreRegisterComponents()
```

AST с фрагментами · строки 6101–6184

```
6103 Если (!SupportsIncrementalPreRegisterComponents())
6105   Завершает вызов без значения
6108 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AActor::IncrementalPreRegisterComponents)
6111 Ветка препроцессора — #if WITH_EDITOR
6114   Если (!HasPreRegisteredAllComponents())
6117     Вызывает PreRegisterAllComponents()
6119   Вызывает ensureMsgf(HasPreRegisteredAllComponents(), TEXT("Actor %s PreRegisterAllComponents implementation seems be to missing a call to AActor::PreRegisterAllComponents."), *this->GetFullName())
6121   Объявляет — UWorld* const World = GetWorld();
6122   Объявляет — TInlineComponentArray<UActorComponent*> Components;
6123   Перебор — for (UActorComponent* Component : GetComponents())
6125     Если (Component)
6127       Ветка препроцессора — #if WITH_EDITOR
6129         Если (!Component->IsRegistered())
6129           Операция — 
6132       Если (Component->ShouldIncrementalPreRegister(World))
6134         Вызывает Components.Add(Component)
6141   Если (Components.IsEmpty())
6143     Завершает вызов без значения
6147   Если (RootComponent && RootComponent->bAutoRegister && !RootComponent->IsPreRegistered())
6149     Ветка препроцессора — #if WITH_EDITOR
6151       Если (!RootComponent->IsRegistered())
6151         Операция — 
6154     Вызывает check(!RootComponent->IsPreRegistering())
6155     Вызывает RootComponent->PreRegisterComponentWithWorld(World)
6159   Объявляет — TSet<UActorComponent*> PreRegisteredParents;
6160   Цикл — for (int32 CompIdx = 0; CompIdx < Components.Num(); CompIdx++)
6162     Объявляет — UActorComponent* Component = Components[CompIdx];
6163     Если (!Component->IsPreRegistered() && !Component->IsPreRegistering() && Component->bAutoRegister && IsValidChecked(Component))
6166       Объявляет — USceneComponent* NonPreRegisteredParentComponent = UE::Private::GetNonPreRegisteredParent(Component);
6167       Если (NonPreRegisteredParentComponent)
6169         Объявляет — bool bParentAlreadyHandled = false;
6170         Вызывает PreRegisteredParents.Add(NonPreRegisteredParentComponent, &bParentAlreadyHandled)
6171         Если (bParentAlreadyHandled)
6173           Вызывает UE_LOGF(LogActor, Error, "AActor::IncrementalPreRegisterComponents parent component '%ls' cannot be pre-registered in actor '%ls'", *GetPathNameSafe(NonPreRegisteredParentComponent), *GetPathName())
6174           Выходит из ближайшего цикла или switch — break;
6178         Записывает в Component значение NonPreRegisteredParentComponent
6179         Операция — CompIdx--
6181       Вызывает Component->PreRegisterComponentWithWorld(World)
```

<a id="sym-1312101"></a>

## AActor::IncrementalRegisterComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 6186 · function

```
bool AActor::IncrementalRegisterComponents(int32 NumComponentsToRegister,FRegisterComponentContext * Context)
```

AST · строки 6186–6311

```
6188 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetPackage(), ELLMTagSet::Assets)
6189 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetClass(), ELLMTagSet::AssetClasses)
6190 Вызывает UE_TRACE_METADATA_SCOPE_ASSET(this, GetClass())
6191 Если (NumComponentsToRegister == 0)
6194   Записывает в NumComponentsToRegister значение MAX_int32
6197 Объявляет — UWorld* const World = GetWorld();
6198 Вызывает check(World)
6202 Если (bAllowTickBeforeBeginPlay || !World->IsGameWorld())
6204   Вызывает RegisterAllActorTickFunctions(true, false)
6208 Если (RootComponent != nullptr && !RootComponent->IsRegistered())
6210   Ветка препроцессора — #if PERF_TRACK_DETAILED_ASYNC_STATS
6211     Объявляет — FScopeCycleCounterUObject ContextScope(RootComponent);
6213   Если (RootComponent->bAutoRegister)
6217     Вызывает RootComponent->Modify(false)
6219     Вызывает RootComponent->RegisterComponentWithWorld(World, Context)
6223 Объявляет — int32 NumTotalRegisteredComponents = 0;
6224 Объявляет — int32 NumRegisteredComponentsThisRun = 0;
6225 Объявляет — TInlineComponentArray<UActorComponent*> Components;
6226 Вызывает GetComponents(Components)
6227 Объявляет — const int32 ComponentCount = Components.Num();
6228 Объявляет — TSet<UActorComponent*> RegisteredParents;
6230 Объявляет — const UE::FTimeout* Timeout = Context ? &Context->GetIncrementalUpdateTimeout() : nullptr;
6232 Цикл — for (int32 CompIdx = 0; CompIdx < ComponentCount; CompIdx++)
6234   Объявляет — UActorComponent* Component = Components[CompIdx];
6235   Если (!Component->IsRegistered() && Component->bAutoRegister && IsValidChecked(Component))
6238     Объявляет — USceneComponent* UnregisteredParentComponent = UE::Private::GetUnregisteredParent(Component);
6239     Если (UnregisteredParentComponent)
6241       Объявляет — bool bParentAlreadyHandled = false;
6242       Вызывает RegisteredParents.Add(UnregisteredParentComponent, &bParentAlreadyHandled)
6243       Если (bParentAlreadyHandled)
6245         Вызывает UE_LOGF(LogActor, Error, "AActor::IncrementalRegisterComponents parent component '%ls' cannot be registered in actor '%ls'", *GetPathNameSafe(UnregisteredParentComponent), *GetPathName())
6246         Выходит из ближайшего цикла или switch — break;
6250       Записывает в Component значение UnregisteredParentComponent
6251       Операция — CompIdx--
6252       Операция — NumTotalRegisteredComponents--
6254     Ветка препроцессора — #if PERF_TRACK_DETAILED_ASYNC_STATS
6255       Объявляет — FScopeCycleCounterUObject ContextScope(Component);
6260     Вызывает Component->Modify(false)
6262     Вызывает Component->RegisterComponentWithWorld(World, Context)
6263     Операция — NumRegisteredComponentsThisRun++
6266   Операция — NumTotalRegisteredComponents++
6268   Если ((CompIdx + 1 < ComponentCount) && (NumRegisteredComponentsThisRun >= NumComponentsToRegister))
6270     Записывает в NumRegisteredComponentsThisRun значение 0
6271     Если (Timeout == nullptr)
6274       Выходит из ближайшего цикла или switch — break;
6276     Иначе
6276       Если (Timeout->IsExpired())
6279         Выходит из ближайшего цикла или switch — break;
6285 Если (ComponentCount == NumTotalRegisteredComponents)
6287   Ветка препроцессора — #if PERF_TRACK_DETAILED_ASYNC_STATS
6288     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AActor_IncrementalRegisterComponents_PostRegisterAllComponents)
6292   Объявляет — const bool bCallWorldPostRegister = (!bHasRegisteredAllComponents || GOptimizeActorRegistration == 0);
6295   Записывает в bHasDeferredComponentRegistration значение false
6297   Записывает в bHasRegisteredAllComponents значение true
6299   Вызывает PostRegisterAllComponents()
6301   Если (bCallWorldPostRegister)
6304     Вызывает World->NotifyPostRegisterAllActorComponents(this)
6306   Возвращает true
6310 Возвращает false
```

<a id="sym-1312102"></a>

## AActor::HasValidRootComponent

Source/Runtime/Engine/Private/Actor.cpp, строка 6313 · function

```
bool AActor::HasValidRootComponent() const
```

AST · строки 6313–6316

```
6315 Возвращает (RootComponent != nullptr && RootComponent->IsRegistered())
```

<a id="sym-1312103"></a>

## AActor::MarkComponentsAsGarbage

Source/Runtime/Engine/Private/Actor.cpp, строка 6318 · function

```
void AActor::MarkComponentsAsGarbage(bool bModify)
```

AST · строки 6318–6333

```
6321 Объявляет — TInlineComponentArray<UActorComponent*> Components(this);
6323 Перебор — for (UActorComponent* Component : Components)
6326   Если (bModify && GIsEditor)
6328     Вызывает Component->Modify()
6330   Вызывает Component->OnComponentDestroyed(true)
6331   Вызывает Component->MarkAsGarbage()
```

<a id="sym-1312104"></a>

## AActor::ReregisterAllComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 6335 · function

```
void AActor::ReregisterAllComponents()
```

AST · строки 6335–6339

```
6337 Вызывает UnregisterAllComponents(true)
6338 Вызывает RegisterAllComponents()
```

<a id="sym-1312105"></a>

## AActor::UpdateComponentTransforms

Source/Runtime/Engine/Private/Actor.cpp, строка 6341 · function

```
void AActor::UpdateComponentTransforms()
```

AST · строки 6341–6350

```
6343 Перебор — for (UActorComponent* ActorComp : GetComponents())
6345   Если (ActorComp && ActorComp->IsRegistered())
6347     Вызывает ActorComp->UpdateComponentToWorld()
```

<a id="sym-1312106"></a>

## AActor::UpdateComponentVisibility

Source/Runtime/Engine/Private/Actor.cpp, строка 6352 · function

```
void AActor::UpdateComponentVisibility()
```

AST · строки 6352–6368

```
6354 Перебор — for (UActorComponent* ActorComp : GetComponents())
6356   Если (ActorComp && ActorComp->IsRegistered())
6358     Вызывает ActorComp->OnActorVisibilityChanged()
6359     Если (UChildActorComponent* ChildActorComponent = Cast<UChildActorComponent>(ActorComp))
6361       Если (ChildActorComponent->GetChildActor())
6363         Вызывает ChildActorComponent->GetChildActor()->UpdateComponentVisibility()
```

<a id="sym-1312107"></a>

## AActor::MarkComponentsRenderStateDirty

Source/Runtime/Engine/Private/Actor.cpp, строка 6370 · function

```
void AActor::MarkComponentsRenderStateDirty()
```

AST · строки 6370–6386

```
6372 Перебор — for (UActorComponent* ActorComp : GetComponents())
6374   Если (ActorComp && ActorComp->IsRegistered())
6376     Вызывает ActorComp->MarkRenderStateDirty()
6377     Если (UChildActorComponent* ChildActorComponent = Cast<UChildActorComponent>(ActorComp))
6379       Если (ChildActorComponent->GetChildActor())
6381         Вызывает ChildActorComponent->GetChildActor()->MarkComponentsRenderStateDirty()
```

<a id="sym-1312108"></a>

## AActor::InitializeComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 6388 · function

```
void AActor::InitializeComponents()
```

AST · строки 6388–6411

```
6390 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Actor_InitializeComponents)
6392 Объявляет — TInlineComponentArray<UActorComponent*> Components;
6393 Вызывает GetComponents(Components)
6395 Перебор — for (UActorComponent* ActorComp : Components)
6397   Если (ActorComp->IsRegistered())
6399     Если (ActorComp->bAutoActivate && !ActorComp->IsActive())
6401       Вызывает ActorComp->Activate(true)
6404     Если (ActorComp->bWantsInitializeComponent && !ActorComp->HasBeenInitialized())
6407       Вызывает ActorComp->InitializeComponent()
```

<a id="sym-1312109"></a>

## AActor::UninitializeComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 6413 · function

```
void AActor::UninitializeComponents()
```

AST · строки 6413–6425

```
6415 Объявляет — TInlineComponentArray<UActorComponent*> Components;
6416 Вызывает GetComponents(Components)
6418 Перебор — for (UActorComponent* ActorComp : Components)
6420   Если (ActorComp->HasBeenInitialized())
6422     Вызывает ActorComp->UninitializeComponent()
```

<a id="sym-1312110"></a>

## AActor::HandleRegisterComponentWithWorld

Source/Runtime/Engine/Private/Actor.cpp, строка 6427 · function

```
void AActor::HandleRegisterComponentWithWorld(UActorComponent * Component)
```

AST · строки 6427–6453

```
6429 Объявляет — const bool bOwnerBeginPlayStarted = HasActorBegunPlay() || IsActorBeginningPlay();
6431 Если (!Component->HasBeenInitialized() && Component->bWantsInitializeComponent && IsActorInitialized())
6433   Вызывает Component->InitializeComponent()
6437   Если (bOwnerBeginPlayStarted && Component->GetIsReplicated())
6439     Вызывает AddComponentForReplication(Component)
6443 Если (bOwnerBeginPlayStarted)
6445   Вызывает Component->RegisterAllComponentTickFunctions(true)
6447   Если (!Component->HasBegunPlay())
6449     Вызывает Component->BeginPlay()
6450     Вызывает ensureMsgf(Component->HasBegunPlay(), TEXT("Failed to route BeginPlay (%s)"), *Component->GetFullName())
```

<a id="sym-1312111"></a>

## AActor::DrawDebugComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 6455 · function

```
void AActor::DrawDebugComponents(FColor const & BaseColor) const
```

AST · строки 6455–6481

```
6457 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
6458   Объявляет — UWorld* MyWorld = GetWorld();
6460   Перебор — for (UActorComponent* ActorComp : GetComponents())
6462     Если (USceneComponent const* const Component = Cast<USceneComponent>(ActorComp))
6464       Объявляет — FVector const Loc = Component->GetComponentLocation();
6465       Объявляет — FRotator const Rot = Component->GetComponentRotation();
6468       Вызывает DrawDebugCoordinateSystem(MyWorld, Loc, Rot, 10.f)
6471       Если (Component->GetAttachParent())
6473         Вызывает DrawDebugLine(MyWorld, Component->GetAttachParent()->GetComponentLocation(), Loc, BaseColor)
6477       Вызывает DrawDebugString(MyWorld, Loc+FVector(0,0,32), *Component->GetName())
```

<a id="sym-1312112"></a>

## AActor::InvalidateLightingCacheDetailed

Source/Runtime/Engine/Private/Actor.cpp, строка 6484 · function

```
void AActor::InvalidateLightingCacheDetailed(bool bTranslationOnly)
```

AST · строки 6484–6496

```
6486 Если (GIsEditor && !GIsDemoMode)
6488   Перебор — for (UActorComponent* Component : GetComponents())
6490     Если (Component && Component->IsRegistered())
6492       Вызывает Component->InvalidateLightingCacheDetailed(true, bTranslationOnly)
```

<a id="sym-1312113"></a>

## AActor::ActorLineTraceSingle

Source/Runtime/Engine/Private/Actor.cpp, строка 6500 · function

```
bool AActor::ActorLineTraceSingle(struct FHitResult & OutHit,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params) const
```

AST · строки 6500–6525

```
6502 Записывает в OutHit значение FHitResult(1.f)
6503 Записывает в OutHit.TraceStart значение Start
6504 Записывает в OutHit.TraceEnd значение End
6505 Объявляет — bool bHasHit = false;
6507 Перебор — for (UActorComponent* Component : GetComponents())
6509   Объявляет — FHitResult HitResult;
6510   Объявляет — UPrimitiveComponent* Primitive = Cast<UPrimitiveComponent>(Component);
6511   Если (Primitive && Primitive->IsRegistered() && Primitive->IsCollisionEnabled() && (Primitive->GetCollisionResponseToChannel(TraceChannel) == ECollisionResponse::ECR_Block) && Primitive->LineTraceComponent(HitResult, Start, End, Params) )
6516     Если ( HitResult.Time < OutHit.Time )
6518       Записывает в OutHit значение HitResult
6519       Записывает в bHasHit значение true
6524 Возвращает bHasHit
```

<a id="sym-1312114"></a>

## AActor::ActorGetDistanceToCollision

Source/Runtime/Engine/Private/Actor.cpp, строка 6527 · function

```
float AActor::ActorGetDistanceToCollision(const FVector & Point,ECollisionChannel TraceChannel,FVector & ClosestPointOnCollision,UPrimitiveComponent ** OutPrimitiveComponent) const
```

AST · строки 6527–6569

```
6529 Записывает в ClosestPointOnCollision значение Point
6530 Объявляет — float ClosestPointDistanceSqr = -1.f;
6532 Объявляет — TInlineComponentArray<UPrimitiveComponent*> Components;
6533 Вызывает GetComponents(Components)
6535 Цикл — for (int32 ComponentIndex=0; ComponentIndex<Components.Num(); ComponentIndex++)
6537   Объявляет — UPrimitiveComponent* Primitive = Components[ComponentIndex];
6538   Если ( Primitive->IsRegistered() && Primitive->IsCollisionEnabled() && (Primitive->GetCollisionResponseToChannel(TraceChannel) == ECollisionResponse::ECR_Block) )
6541     Объявляет — FVector ClosestPoint;
6542     Объявляет — float DistanceSqr = -1.f;
6544     Если (!Primitive->GetSquaredDistanceToCollision(Point, DistanceSqr, ClosestPoint))
6547       Переходит к следующей итерации — continue;
6550     Если ( (ClosestPointDistanceSqr < 0.f) || (DistanceSqr < ClosestPointDistanceSqr) )
6552       Записывает в ClosestPointDistanceSqr значение DistanceSqr
6553       Записывает в ClosestPointOnCollision значение ClosestPoint
6554       Если ( OutPrimitiveComponent )
6556         Записывает в *OutPrimitiveComponent значение Primitive
6560       Если ( DistanceSqr <= UE_KINDA_SMALL_NUMBER )
6562         Выходит из ближайшего цикла или switch — break;
6568 Возвращает (ClosestPointDistanceSqr > 0.f ? FMath::Sqrt(ClosestPointDistanceSqr) : ClosestPointDistanceSqr)
```

<a id="sym-1312115"></a>

## AActor::LifeSpanExpired

Source/Runtime/Engine/Private/Actor.cpp, строка 6572 · function

```
void AActor::LifeSpanExpired()
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6572–6575

```
6574 Вызывает Destroy()
```

<a id="sym-1312116"></a>

## AActor::SetLifeSpan

Source/Runtime/Engine/Private/Actor.cpp, строка 6577 · function

```
void AActor::SetLifeSpan(float InLifespan)
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

AST · строки 6577–6604

```
6580 Записывает в InitialLifeSpan значение InLifespan
6582 Если ((GetLocalRole() == ROLE_Authority || GetTearOff()) && IsValidChecked(this) && GetWorld())
6584   Если ( InLifespan > 0.0f)
6590     Если (GetLevel() && GetLevel()->bIsBeingRemoved)
6592       Вызывает UE_LOGF(LogActor, Log, "AActor::SetLifeSpan call on Actor %ls was ignored (level is already being removed).", *GetName())
6594     Иначе
6596       Вызывает GetWorldTimerManager().SetTimer(TimerHandle_LifeSpanExpired, this, &AActor::LifeSpanExpired, InLifespan)
6599   Иначе
6601     Вызывает GetWorldTimerManager().ClearTimer( TimerHandle_LifeSpanExpired )
```

<a id="sym-1312117"></a>

## AActor::GetLifeSpan

Source/Runtime/Engine/Private/Actor.cpp, строка 6606 · function

```
float AActor::GetLifeSpan() const
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

AST · строки 6606–6616

```
6608 Если (UWorld* World = GetWorld())
6611   Объявляет — const float CurrentLifespan = World->GetTimerManager().GetTimerRemaining(TimerHandle_LifeSpanExpired);
6612   Возвращает (CurrentLifespan != -1.0f) ? CurrentLifespan : 0.0f
6615 Возвращает 0.0f
```

<a id="sym-1312118"></a>

## AActor::PostInitializeComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 6618 · function

```
void AActor::PostInitializeComponents()
```

AST · строки 6618–6628

```
6620 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Actor_PostInitComponents)
6622 Если (IsValidChecked(this) )
6624   Записывает в bActorInitialized значение true
6626   Вызывает UpdateAllReplicatedComponents()
```

<a id="sym-1312119"></a>

## AActor::PreInitializeComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 6630 · function

```
void AActor::PreInitializeComponents()
```

AST · строки 6630–6646

```
6632 Если (AutoReceiveInput != EAutoReceiveInput::Disabled)
6634   Объявляет — const int32 PlayerIndex = int32(AutoReceiveInput.GetValue()) - 1;
6636   Объявляет — APlayerController* PC = UGameplayStatics::GetPlayerController(this, PlayerIndex);
6637   Если (PC)
6639     Вызывает EnableInput(PC)
6641   Иначе
6643     Вызывает GetWorld()->PersistentLevel->RegisterActorForAutoReceiveInput(this, PlayerIndex)
```

<a id="sym-1312120"></a>

## AActor::GetActorTimeDilation

Source/Runtime/Engine/Private/Actor.cpp, строка 6648 · function

```
float AActor::GetActorTimeDilation() const
```

AST · строки 6648–6654

```
6653 Возвращает CustomTimeDilation * GetWorldSettings()->GetEffectiveTimeDilation()
```

<a id="sym-1312121"></a>

## AActor::GetActorTimeDilation

Source/Runtime/Engine/Private/Actor.cpp, строка 6656 · function

```
float AActor::GetActorTimeDilation(const UWorld & ActorWorld) const
```

AST · строки 6656–6660

```
6658 Вызывает checkSlow(&ActorWorld == GetWorld())
6659 Возвращает CustomTimeDilation * ActorWorld.GetWorldSettings()->GetEffectiveTimeDilation()
```

<a id="sym-1312122"></a>

## AActor::GetDistanceTo

Source/Runtime/Engine/Private/Actor.cpp, строка 6662 · function

```
float AActor::GetDistanceTo(const AActor * OtherActor) const
```

AST · строки 6662–6665

```
6664 Возвращает OtherActor ? (GetActorLocation() - OtherActor->GetActorLocation()).Size() : 0.f
```

<a id="sym-1312123"></a>

## AActor::GetSquaredDistanceTo

Source/Runtime/Engine/Private/Actor.cpp, строка 6667 · function

```
float AActor::GetSquaredDistanceTo(const AActor * OtherActor) const
```

AST · строки 6667–6670

```
6669 Возвращает OtherActor ? (GetActorLocation() - OtherActor->GetActorLocation()).SizeSquared() : 0.f
```

<a id="sym-1312124"></a>

## AActor::GetHorizontalDistanceTo

Source/Runtime/Engine/Private/Actor.cpp, строка 6672 · function

```
float AActor::GetHorizontalDistanceTo(const AActor * OtherActor) const
```

AST · строки 6672–6675

```
6674 Возвращает OtherActor ? (GetActorLocation() - OtherActor->GetActorLocation()).Size2D() : 0.f
```

<a id="sym-1312125"></a>

## AActor::GetSquaredHorizontalDistanceTo

Source/Runtime/Engine/Private/Actor.cpp, строка 6677 · function

```
float AActor::GetSquaredHorizontalDistanceTo(const AActor * OtherActor) const
```

AST · строки 6677–6680

```
6679 Возвращает OtherActor ? (GetActorLocation() - OtherActor->GetActorLocation()).SizeSquared2D() : 0.f
```

<a id="sym-1312126"></a>

## AActor::GetVerticalDistanceTo

Source/Runtime/Engine/Private/Actor.cpp, строка 6682 · function

```
float AActor::GetVerticalDistanceTo(const AActor * OtherActor) const
```

AST · строки 6682–6685

```
6684 Возвращает OtherActor ? FMath::Abs((GetActorLocation().Z - OtherActor->GetActorLocation().Z)) : 0.f
```

<a id="sym-1312127"></a>

## AActor::GetDotProductTo

Source/Runtime/Engine/Private/Actor.cpp, строка 6687 · function

```
float AActor::GetDotProductTo(const AActor * OtherActor) const
```

AST · строки 6687–6697

```
6689 Если (OtherActor)
6691   Объявляет — FVector Dir = GetActorForwardVector();
6692   Объявляет — FVector Offset = OtherActor->GetActorLocation() - GetActorLocation();
6693   Записывает в Offset значение Offset.GetSafeNormal()
6694   Возвращает FVector::DotProduct(Dir, Offset)
6696 Возвращает -2.0
```

<a id="sym-1312128"></a>

## AActor::GetHorizontalDotProductTo

Source/Runtime/Engine/Private/Actor.cpp, строка 6699 · function

```
float AActor::GetHorizontalDotProductTo(const AActor * OtherActor) const
```

AST · строки 6699–6709

```
6701 Если (OtherActor)
6703   Объявляет — FVector Dir = GetActorForwardVector();
6704   Объявляет — FVector Offset = OtherActor->GetActorLocation() - GetActorLocation();
6705   Записывает в Offset значение Offset.GetSafeNormal2D()
6706   Возвращает FVector::DotProduct(Dir, Offset)
6708 Возвращает -2.0
```

<a id="sym-1312129"></a>

## AActor::GetNumUncachedStaticLightingInteractions

Source/Runtime/Engine/Private/Actor.cpp, строка 6713 · function

```
const int32 AActor::GetNumUncachedStaticLightingInteractions() const
```

AST · строки 6713–6720

```
6715 Если (GetRootComponent())
6717   Возвращает GetRootComponent()->GetNumUncachedStaticLightingInteractions()
6719 Возвращает 0
```

<a id="sym-1312130"></a>

## AActor::K2_SetActorLocation

Source/Runtime/Engine/Private/Actor.cpp, строка 6728 · function

```
bool AActor::K2_SetActorLocation(FVector NewLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 6728–6731

```
6730 Возвращает SetActorLocation(NewLocation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1312131"></a>

## AActor::K2_SetActorRotation

Source/Runtime/Engine/Private/Actor.cpp, строка 6733 · function

```
bool AActor::K2_SetActorRotation(FRotator NewRotation,bool bTeleportPhysics)
```

AST · строки 6733–6736

```
6735 Возвращает SetActorRotation(NewRotation, TeleportFlagToEnum(bTeleportPhysics))
```

<a id="sym-1312132"></a>

## AActor::K2_SetActorLocationAndRotation

Source/Runtime/Engine/Private/Actor.cpp, строка 6738 · function

```
bool AActor::K2_SetActorLocationAndRotation(FVector NewLocation,FRotator NewRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 6738–6741

```
6740 Возвращает SetActorLocationAndRotation(NewLocation, NewRotation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1312133"></a>

## AActor::K2_AddActorWorldOffset

Source/Runtime/Engine/Private/Actor.cpp, строка 6743 · function

```
void AActor::K2_AddActorWorldOffset(FVector DeltaLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 6743–6746

```
6745 Вызывает AddActorWorldOffset(DeltaLocation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1312134"></a>

## AActor::K2_AddActorWorldRotation

Source/Runtime/Engine/Private/Actor.cpp, строка 6748 · function

```
void AActor::K2_AddActorWorldRotation(FRotator DeltaRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 6748–6751

```
6750 Вызывает AddActorWorldRotation(DeltaRotation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1312135"></a>

## AActor::K2_AddActorWorldTransform

Source/Runtime/Engine/Private/Actor.cpp, строка 6753 · function

```
void AActor::K2_AddActorWorldTransform(const FTransform & DeltaTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 6753–6756

```
6755 Вызывает AddActorWorldTransform(DeltaTransform, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1312136"></a>

## AActor::K2_AddActorWorldTransformKeepScale

Source/Runtime/Engine/Private/Actor.cpp, строка 6758 · function

```
void AActor::K2_AddActorWorldTransformKeepScale(const FTransform & DeltaTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 6758–6761

```
6760 Вызывает AddActorWorldTransformKeepScale(DeltaTransform, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1312137"></a>

## AActor::K2_SetActorTransform

Source/Runtime/Engine/Private/Actor.cpp, строка 6763 · function

```
bool AActor::K2_SetActorTransform(const FTransform & NewTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 6763–6766

```
6765 Возвращает SetActorTransform(NewTransform, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1312138"></a>

## AActor::K2_AddActorLocalOffset

Source/Runtime/Engine/Private/Actor.cpp, строка 6768 · function

```
void AActor::K2_AddActorLocalOffset(FVector DeltaLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 6768–6771

```
6770 Вызывает AddActorLocalOffset(DeltaLocation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1312139"></a>

## AActor::K2_AddActorLocalRotation

Source/Runtime/Engine/Private/Actor.cpp, строка 6773 · function

```
void AActor::K2_AddActorLocalRotation(FRotator DeltaRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 6773–6776

```
6775 Вызывает AddActorLocalRotation(DeltaRotation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1312140"></a>

## AActor::K2_AddActorLocalTransform

Source/Runtime/Engine/Private/Actor.cpp, строка 6778 · function

```
void AActor::K2_AddActorLocalTransform(const FTransform & NewTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 6778–6781

```
6780 Вызывает AddActorLocalTransform(NewTransform, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1312141"></a>

## AActor::K2_SetActorRelativeLocation

Source/Runtime/Engine/Private/Actor.cpp, строка 6783 · function

```
void AActor::K2_SetActorRelativeLocation(FVector NewRelativeLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 6783–6786

```
6785 Вызывает SetActorRelativeLocation(NewRelativeLocation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1312142"></a>

## AActor::K2_SetActorRelativeRotation

Source/Runtime/Engine/Private/Actor.cpp, строка 6788 · function

```
void AActor::K2_SetActorRelativeRotation(FRotator NewRelativeRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 6788–6791

```
6790 Вызывает SetActorRelativeRotation(NewRelativeRotation, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1312143"></a>

## AActor::K2_SetActorRelativeTransform

Source/Runtime/Engine/Private/Actor.cpp, строка 6793 · function

```
void AActor::K2_SetActorRelativeTransform(const FTransform & NewRelativeTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

AST · строки 6793–6796

```
6795 Вызывает SetActorRelativeTransform(NewRelativeTransform, bSweep, (bSweep ? &SweepHitResult : nullptr), TeleportFlagToEnum(bTeleport))
```

<a id="sym-1312144"></a>

## AActor::GetGameTimeSinceCreation

Source/Runtime/Engine/Private/Actor.cpp, строка 6798 · function

```
float AActor::GetGameTimeSinceCreation() const
```

AST · строки 6798–6809

```
6800 Если (UWorld* MyWorld = GetWorld())
6802   Возвращает MyWorld->GetTimeSeconds() - CreationTime
6805 Иначе
6807   Возвращает 0.f
```

<a id="sym-1312145"></a>

## AActor::PostRename

Source/Runtime/Engine/Private/Actor.cpp, строка 6811 · function

```
void AActor::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 6811–6828

```
6813 Вызывает Super::PostRename(OldOuter, OldName)
6815 Если (UWorld* MyWorld = GetWorld())
6817   Если (FWorldContext* const Context = GEngine->GetWorldContextFromWorld(MyWorld))
6819     Перебор — for (FNamedNetDriver& Driver : Context->ActiveNetDrivers)
6821       Если (Driver.NetDriver != nullptr && Driver.NetDriver->ShouldReplicateActor(this))
6823         Вызывает Driver.NetDriver->NotifyActorRenamed(this, OldOuter, OldName)
```

<a id="sym-1312146"></a>

## AActor::IsHLODRelevant

Source/Runtime/Engine/Private/Actor.cpp, строка 6830 · function

```
bool AActor::IsHLODRelevant() const
```

AST · строки 6830–6884

```
6832 Если (!IsValidChecked(this))
6834   Возвращает false
6837 Если (HasAnyFlags(RF_Transient))
6839   Ветка препроцессора — #if WITH_EDITOR
6841     Если (!IsInLevelInstance())
6843       Возвращает false
6845     Иначе
6845       Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(GetWorld()))
6847         Если (const ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem->GetOwningLevelInstance(GetLevel()))
6849           Если (!LevelInstance->IsLevelInstanceHLODRelevant())
6851             Возвращает false
6855     Ветка препроцессора — #else
6856       Возвращает false
6860 Если (IsHidden())
6862   Возвращает false
6865 Если (IsEditorOnly())
6867   Возвращает false
6870 Если (!bEnableAutoLODGeneration)
6872   Возвращает false
6875 Ветка препроцессора — #if WITH_EDITOR
6877   Если (UWorld::IsPartitionedWorld(GetWorld()) && !GetIsSpatiallyLoaded())
6879     Возвращает false
6883 Возвращает HasHLODRelevantComponents()
```

<a id="sym-1312147"></a>

## AActor::HasHLODRelevantComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 6886 · function

```
bool AActor::HasHLODRelevantComponents() const
```

AST · строки 6886–6889

```
6888 Возвращает Algo::AnyOf(GetComponents(), [](const UActorComponent* Component) { return Component && Component->IsHLODRelevant(); })
```

<a id="sym-1312148"></a>

## AActor::HasHLODRelevantComponents::__anon896a7d511302

Source/Runtime/Engine/Private/Actor.cpp, строка 6888 · function

```
AActor::HasHLODRelevantComponents::__anon896a7d511302(const UActorComponent* Component)
```

Лямбда AST · строки 6888–6888

```
6888 Захват лямбды — []
6888 Возвращает Component && Component->IsHLODRelevant()
```

<a id="sym-1312149"></a>

## AActor::GetHLODRelevantComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 6891 · function

```
TArray<UActorComponent * > AActor::GetHLODRelevantComponents() const
```

AST · строки 6891–6898

```
6893 Объявляет — TArray<UActorComponent*> HLODRelevantComponents;
6894 Объявляет — auto IsHLODRelevant = [](UActorComponent* Component) { return Component && Component->IsHLODRelevant(); };
6895 Объявляет — auto GetComponent = [](UActorComponent* Component) { return Component; };
6896 Вызывает Algo::TransformIf(GetComponents(), HLODRelevantComponents, IsHLODRelevant, GetComponent)
6897 Возвращает HLODRelevantComponents
```

<a id="sym-1312150"></a>

## AActor::GetHLODRelevantComponents::__anon896a7d511402

Source/Runtime/Engine/Private/Actor.cpp, строка 6894 · function

```
AActor::GetHLODRelevantComponents::__anon896a7d511402(UActorComponent* Component)
```

Лямбда AST · строки 6894–6894

```
6894 Захват лямбды — []
6894 Возвращает Component && Component->IsHLODRelevant()
```

<a id="sym-1312151"></a>

## AActor::GetHLODRelevantComponents::__anon896a7d511502

Source/Runtime/Engine/Private/Actor.cpp, строка 6895 · function

```
AActor::GetHLODRelevantComponents::__anon896a7d511502(UActorComponent* Component)
```

Лямбда AST · строки 6895–6895

```
6895 Захват лямбды — []
6895 Возвращает Component
```

<a id="sym-1312152"></a>

## AActor::SetLODParent

Source/Runtime/Engine/Private/Actor.cpp, строка 6900 · function

```
void AActor::SetLODParent(UPrimitiveComponent * InLODParent,float InParentDrawDistance)
```

AST · строки 6900–6916

```
6902 Если (InLODParent && InLODParent->MinDrawDistance != InParentDrawDistance)
6904   Записывает в InLODParent->MinDrawDistance значение InParentDrawDistance
6905   Вызывает InLODParent->MarkRenderStateDirty()
6908 Перебор — for (UActorComponent* Component : GetComponents())
6910   Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component))
6913     Вызывает PrimitiveComponent->SetLODParentPrimitive(InLODParent)
```

<a id="sym-1312153"></a>

## AActor::SetRayTracingGroupId

Source/Runtime/Engine/Private/Actor.cpp, строка 6918 · function

```
void AActor::SetRayTracingGroupId(int32 InRaytracingGroupId)
```

AST · строки 6918–6926

```
6920 Если (RayTracingGroupId != InRaytracingGroupId)
6922   Вызывает Modify()
6923   Записывает в RayTracingGroupId значение InRaytracingGroupId
6924   Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-1312154"></a>

## AActor::GetRayTracingGroupId

Source/Runtime/Engine/Private/Actor.cpp, строка 6928 · function

```
int32 AActor::GetRayTracingGroupId() const
```

AST · строки 6928–6937

```
6931 Если (RayTracingGroupId == FPrimitiveSceneProxy::InvalidRayTracingGroupId && GetParentActor() != nullptr)
6933   Возвращает GetParentActor()->GetRayTracingGroupId()
6936 Возвращает RayTracingGroupId
```

<a id="sym-1312155"></a>

## AActor::SetHidden

Source/Runtime/Engine/Private/Actor.cpp, строка 6939 · function

```
void AActor::SetHidden(bool bInHidden)
```

AST · строки 6939–6943

```
6941 Записывает в bHidden значение bInHidden
6942 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AActor, bHidden, this)
```

<a id="sym-1312156"></a>

## AActor::SetReplicatingMovement

Source/Runtime/Engine/Private/Actor.cpp, строка 6945 · function

```
void AActor::SetReplicatingMovement(bool bInReplicateMovement)
```

AST · строки 6945–6949

```
6947 Записывает в bReplicateMovement значение bInReplicateMovement
6948 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AActor, bReplicateMovement, this)
```

<a id="sym-1312157"></a>

## AActor::SetCanBeDamaged

Source/Runtime/Engine/Private/Actor.cpp, строка 6951 · function

```
void AActor::SetCanBeDamaged(bool bInCanBeDamaged)
```

AST · строки 6951–6955

```
6953 Записывает в bCanBeDamaged значение bInCanBeDamaged
6954 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AActor, bCanBeDamaged, this)
```

<a id="sym-1312158"></a>

## AActor::SetRole

Source/Runtime/Engine/Private/Actor.cpp, строка 6957 · function

```
void AActor::SetRole(ENetRole InRole)
```

AST · строки 6957–6961

```
6959 Записывает в Role значение InRole
6960 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AActor, Role, this)
```

<a id="sym-1312159"></a>

## AActor::GetReplicatedMovement_Mutable

Source/Runtime/Engine/Private/Actor.cpp, строка 6963 · function

```
FRepMovement & AActor::GetReplicatedMovement_Mutable()
```

Границы Ctags · строки 6963–6967

```
6965 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AActor, ReplicatedMovement, this)
6966 Возвращает ReplicatedMovement
```

<a id="sym-1312160"></a>

## AActor::SetReplicatedMovement

Source/Runtime/Engine/Private/Actor.cpp, строка 6969 · function

```
void AActor::SetReplicatedMovement(const FRepMovement & InReplicatedMovement)
```

AST · строки 6969–6979

```
6971 Объявляет — const bool bRepPhysicsDiffers = (GetReplicatedMovement().bRepPhysics != InReplicatedMovement.bRepPhysics);
6973 Записывает в GetReplicatedMovement_Mutable() значение InReplicatedMovement
6975 Если (bRepPhysicsDiffers)
6977   Вызывает UpdateReplicatePhysicsCondition()
```

<a id="sym-1312161"></a>

## AActor::SetNetUpdateFrequency

Source/Runtime/Engine/Private/Actor.cpp, строка 6981 · function

```
void AActor::SetNetUpdateFrequency(float Frequency)
```

AST · строки 6981–6999

```
6983 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NetUpdateFrequency = Frequency;
6985 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_LOGF(LogNet, Verbose, "AActor::SetNetUpdateFrequency(): %ls Frequency=%f HasActorBegunPlay()=%d", *this->GetFullName(), Frequency, HasActorBegunPlay());
6989 Если (IsActorInitialized())
6991   Вызывает ActorUtils::ForEachNetDriver(GEngine, GetWorld(), [this](UNetDriver* NetDriver) { if (NetDriver) { NetDriver->GetOnNetUpdateFrequencyChanged().Broadcast(this); } })
```

<a id="sym-1312162"></a>

## AActor::SetNetUpdateFrequency::__anon896a7d511602

Source/Runtime/Engine/Private/Actor.cpp, строка 6992 · function

```
AActor::SetNetUpdateFrequency::__anon896a7d511602(UNetDriver* NetDriver)
```

Лямбда AST · строки 6992–6997

```
6991 Захват лямбды — [this]
6993 Если (NetDriver)
6995   Вызывает NetDriver->GetOnNetUpdateFrequencyChanged().Broadcast(this)
```

<a id="sym-1312163"></a>

## AActor::GetNetUpdateFrequency

Source/Runtime/Engine/Private/Actor.cpp, строка 7001 · function

```
float AActor::GetNetUpdateFrequency() const
```

AST с фрагментами · строки 7001–7006

```
7003 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return NetUpdateFrequency;
7005 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1312164"></a>

## AActor::SetMinNetUpdateFrequency

Source/Runtime/Engine/Private/Actor.cpp, строка 7008 · function

```
void AActor::SetMinNetUpdateFrequency(float MinFrequency)
```

AST с фрагментами · строки 7008–7013

```
7010 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MinNetUpdateFrequency = MinFrequency;
7012 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1312165"></a>

## AActor::GetMinNetUpdateFrequency

Source/Runtime/Engine/Private/Actor.cpp, строка 7015 · function

```
float AActor::GetMinNetUpdateFrequency() const
```

AST с фрагментами · строки 7015–7020

```
7017 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MinNetUpdateFrequency;
7019 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1312166"></a>

## AActor::SetNetCullDistanceSquared

Source/Runtime/Engine/Private/Actor.cpp, строка 7022 · function

```
void AActor::SetNetCullDistanceSquared(float DistanceSq)
```

AST с фрагментами · строки 7022–7027

```
7024 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NetCullDistanceSquared = DistanceSq;
7026 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1312167"></a>

## AActor::GetNetCullDistanceSquared

Source/Runtime/Engine/Private/Actor.cpp, строка 7029 · function

```
float AActor::GetNetCullDistanceSquared() const
```

AST с фрагментами · строки 7029–7034

```
7031 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return NetCullDistanceSquared;
7033 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1312168"></a>

## AActor::SetInstigator

Source/Runtime/Engine/Private/Actor.cpp, строка 7036 · function

```
void AActor::SetInstigator(APawn * InInstigator)
```

AST · строки 7036–7040

```
7038 Записывает в Instigator значение InInstigator
7039 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AActor, Instigator, this)
```

<a id="sym-1312169"></a>

## operator <<

Source/Runtime/Engine/Private/Actor.cpp, строка 7046 · function

```
FArchive & operator <<(FArchive & Ar,FActorRootComponentReconstructionData::FAttachedActorInfo & ActorInfo)
```

Границы Ctags · строки 7046–7072

```
7048 Операция — enum class EVersion : uint8 { InitialVersion = 0, // -----<new versions can be added above this line>------------------------------------------------- VersionPlusOne, LatestVersion = VersionPlusOne - 1 }
7056 Объявляет — EVersion Version = EVersion::LatestVersion;
7057 Операция — Ar << Version
7059 Если (Version > EVersion::LatestVersion)
7061   Вызывает Ar.SetError()
7062   Возвращает Ar
7065 Операция — Ar << ActorInfo.Actor
7066 Операция — Ar << ActorInfo.AttachParent
7067 Операция — Ar << ActorInfo.AttachParentName
7068 Операция — Ar << ActorInfo.SocketName
7069 Операция — Ar << ActorInfo.RelativeTransform
7071 Возвращает Ar
```

<a id="sym-1312170"></a>

## operator <<

Source/Runtime/Engine/Private/Actor.cpp, строка 7074 · function

```
FArchive & operator <<(FArchive & Ar,FActorRootComponentReconstructionData & RootComponentData)
```

Границы Ctags · строки 7074–7112

```
7076 Операция — enum class EVersion : uint8 { InitialVersion = 0, // -----<new versions can be added above this line>------------------------------------------------- VersionPlusOne, LatestVersion = VersionPlusOne - 1 }
7084 Объявляет — EVersion Version = EVersion::LatestVersion;
7085 Операция — Ar << Version
7087 Если (Version > EVersion::LatestVersion)
7089   Вызывает Ar.SetError()
7090   Возвращает Ar
7093 Операция — Ar << RootComponentData.Transform
7095 Если (Ar.IsSaving())
7097   Объявляет — FQuat TransformRotationQuat = RootComponentData.TransformRotationCache.GetCachedQuat();
7098   Операция — Ar << TransformRotationQuat
7100 Иначе
7100   Если (Ar.IsLoading())
7102     Объявляет — FQuat TransformRotationQuat;
7103     Операция — Ar << TransformRotationQuat
7104     Вызывает RootComponentData.TransformRotationCache.NormalizedQuatToRotator(TransformRotationQuat)
7107 Операция — Ar << RootComponentData.AttachedParentInfo
7109 Операция — Ar << RootComponentData.AttachedToInfo
7111 Возвращает Ar
```

<a id="sym-1312171"></a>

## operator <<

Source/Runtime/Engine/Private/Actor.cpp, строка 7114 · function

```
FArchive & operator <<(FArchive & Ar,FActorTransactionAnnotationData & ActorTransactionAnnotationData)
```

Границы Ctags · строки 7114–7152

```
7116 Операция — enum class EVersion : uint8 { InitialVersion = 0, WithInstanceCache, // -----<new versions can be added above this line>------------------------------------------------- VersionPlusOne, LatestVersion = VersionPlusOne - 1 }
7125 Объявляет — EVersion Version = EVersion::LatestVersion;
7126 Операция — Ar << Version
7128 Если (Version > EVersion::LatestVersion)
7130   Вызывает Ar.SetError()
7131   Возвращает Ar
7135 Операция — Ar << ActorTransactionAnnotationData.Actor
7136 Операция — Ar << ActorTransactionAnnotationData.bRootComponentDataCached
7137 Если (ActorTransactionAnnotationData.bRootComponentDataCached)
7139   Операция — Ar << ActorTransactionAnnotationData.RootComponentData
7142 Если (Ar.IsLoading())
7144   Записывает в ActorTransactionAnnotationData.ComponentInstanceData значение FComponentInstanceDataCache(ActorTransactionAnnotationData.Actor.Get())
7146 Если (Version >= EVersion::WithInstanceCache)
7148   Вызывает ActorTransactionAnnotationData.ComponentInstanceData.Serialize(Ar)
7151 Возвращает Ar
```

<a id="sym-1312172"></a>

## AActor::GetDataLayerInstances

Source/Runtime/Engine/Private/Actor.cpp, строка 7157 · function

```
TArray<const UDataLayerInstance * > AActor::GetDataLayerInstances() const
```

AST · строки 7157–7161

```
7159 Объявляет — const bool bUseLevelContext = false;
7160 Возвращает GetDataLayerInstancesInternal(bUseLevelContext)
```

<a id="sym-1312173"></a>

## AActor::GetDataLayerInstancesInternal

Source/Runtime/Engine/Private/Actor.cpp, строка 7166 · function

```
TArray<const UDataLayerInstance * > AActor::GetDataLayerInstancesInternal(bool bUseLevelContext,bool bIncludeParentDataLayers) const
```

AST · строки 7166–7198

```
7168 Если (const IWorldPartitionCell* Cell = GetWorldPartitionRuntimeCell())
7170   Возвращает Cell->GetDataLayerInstances()
7173 Ветка препроцессора — #if WITH_EDITOR
7175   Объявляет — TArray<const UDataLayerInstance*> DataLayerInstances;
7176   Если (UDataLayerManager* DataLayerManager = bUseLevelContext ? UDataLayerManager::GetDataLayerManager(this) : UDataLayerManager::GetDataLayerManager(GetWorld()))
7178     Обновляет DataLayerInstances операцией += с DataLayerManager->GetDataLayerInstances(GetDataLayerAssets())
7181   Если (bIncludeParentDataLayers)
7184     Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(GetWorld());
7185     Если (AActor* ParentActor = LevelInstanceSubsystem ? Cast<AActor>(LevelInstanceSubsystem->GetParentLevelInstance(this)) : nullptr)
7187       Перебор — for (const UDataLayerInstance* DataLayerInstance : ParentActor->GetDataLayerInstancesInternal(bUseLevelContext, bIncludeParentDataLayers))
7189         Вызывает DataLayerInstances.AddUnique(DataLayerInstance)
7193   Возвращает DataLayerInstances
7195   Ветка препроцессора — #else
7196     Возвращает TArray<const UDataLayerInstance*>()
```

<a id="sym-1312174"></a>

## AActor::ContainsDataLayer

Source/Runtime/Engine/Private/Actor.cpp, строка 7200 · function

```
bool AActor::ContainsDataLayer(const UDataLayerInstance * DataLayerInstance) const
```

AST · строки 7200–7212

```
7202 Если (const IWorldPartitionCell* Cell = GetWorldPartitionRuntimeCell())
7204   Возвращает Cell->ContainsDataLayer(DataLayerInstance)
7207 Ветка препроцессора — #if WITH_EDITOR
7208   Возвращает GetDataLayerInstances().Contains(DataLayerInstance)
7209   Ветка препроцессора — #else
7210     Возвращает false
```

<a id="sym-1312175"></a>

## AActor::ContainsDataLayer

Source/Runtime/Engine/Private/Actor.cpp, строка 7214 · function

```
bool AActor::ContainsDataLayer(const UDataLayerAsset * DataLayerAsset) const
```

AST · строки 7214–7239

```
7216 Если (!DataLayerAsset)
7218   Возвращает false
7221 Если (const IWorldPartitionCell* Cell = GetWorldPartitionRuntimeCell())
7223   Возвращает Cell->ContainsDataLayer(DataLayerAsset)
7226 Ветка препроцессора — #if WITH_EDITOR
7227   Если (DataLayerAssets.Contains(DataLayerAsset) || (ExternalDataLayerAsset == DataLayerAsset))
7229     Возвращает true
7232   Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(GetWorld());
7233   Если (AActor* ParentActor = LevelInstanceSubsystem ? Cast<AActor>(LevelInstanceSubsystem->GetParentLevelInstance(this)) : nullptr)
7235     Возвращает ParentActor->ContainsDataLayer(DataLayerAsset)
7238 Возвращает false
```

<a id="sym-1312176"></a>

## AActor::GetExternalDataLayerAsset

Source/Runtime/Engine/Private/Actor.cpp, строка 7241 · function

```
const UExternalDataLayerAsset * AActor::GetExternalDataLayerAsset() const
```

AST · строки 7241–7253

```
7243 Если (const IWorldPartitionCell* Cell = GetWorldPartitionRuntimeCell())
7245   Объявляет — const UExternalDataLayerInstance* ExternalDataLayerInstance = Cell->GetExternalDataLayerInstance();
7246   Возвращает ExternalDataLayerInstance ? ExternalDataLayerInstance->GetExternalDataLayerAsset() : nullptr
7248 Ветка препроцессора — #if WITH_EDITOR
7249   Возвращает ExternalDataLayerAsset
7250   Ветка препроцессора — #else
7251     Возвращает nullptr
```

<a id="sym-1312177"></a>

## AActor::HasDataLayers

Source/Runtime/Engine/Private/Actor.cpp, строка 7255 · function

```
bool AActor::HasDataLayers() const
```

AST · строки 7255–7267

```
7257 Если (const IWorldPartitionCell* Cell = GetWorldPartitionRuntimeCell())
7259   Возвращает Cell->GetDataLayers().Num() > 0
7262 Ветка препроцессора — #if WITH_EDITOR
7263   Возвращает (GetDataLayerInstances().Num() > 0)
7264   Ветка препроцессора — #else
7265     Возвращает false
```

<a id="sym-1312178"></a>

## AActor::HasContentBundle

Source/Runtime/Engine/Private/Actor.cpp, строка 7269 · function

```
bool AActor::HasContentBundle() const
```

AST · строки 7269–7281

```
7271 Если (const IWorldPartitionCell* Cell = GetWorldPartitionRuntimeCell())
7273   Возвращает Cell->HasContentBundle()
7276 Ветка препроцессора — #if WITH_EDITOR
7277   Возвращает GetContentBundleGuid().IsValid()
7278   Ветка препроцессора — #else
7279     Возвращает false
```

<a id="sym-1312179"></a>

## AActor::GetWorldPartitionRuntimeCell

Source/Runtime/Engine/Private/Actor.cpp, строка 7283 · function

```
const IWorldPartitionCell * AActor::GetWorldPartitionRuntimeCell() const
```

AST · строки 7283–7290

```
7285 Если (ULevel* Level = GetLevel())
7287   Возвращает Level->GetWorldPartitionRuntimeCell()
7289 Возвращает nullptr
```

<a id="sym-1312180"></a>

## AActor::GetActorClassDefaultComponents

Source/Runtime/Engine/Private/Actor.cpp, строка 7297 · function

```
void AActor::GetActorClassDefaultComponents(const TSubclassOf<AActor> & InActorClass,const TSubclassOf<UActorComponent> & InComponentClass,TArray<const UActorComponent * > & OutComponents)
```

AST · строки 7297–7306

```
7299 Вызывает OutComponents.Reset()
7301 Вызывает ForEachComponentOfActorClassDefault(InActorClass, InComponentClass, [&](const UActorComponent* TemplateComponent) { OutComponents.Add(TemplateComponent); return true; })
```

<a id="sym-1312181"></a>

## AActor::GetActorClassDefaultComponents::__anon896a7d511702

Source/Runtime/Engine/Private/Actor.cpp, строка 7302 · function

```
AActor::GetActorClassDefaultComponents::__anon896a7d511702(const UActorComponent* TemplateComponent)
```

Лямбда AST · строки 7302–7305

```
7301 Захват лямбды — [&]
7303 Вызывает OutComponents.Add(TemplateComponent)
7304 Возвращает true
```

<a id="sym-1312182"></a>

## AActor::GetActorClassDefaultComponentByName

Source/Runtime/Engine/Private/Actor.cpp, строка 7308 · function

```
const UActorComponent * AActor::GetActorClassDefaultComponentByName(const TSubclassOf<AActor> & InActorClass,const TSubclassOf<UActorComponent> & InComponentClass,FName InComponentName)
```

AST · строки 7308–7334

```
7310 Объявляет — const UActorComponent* Result = nullptr;
7312 Вызывает ForEachComponentOfActorClassDefault(InActorClass, InComponentClass, [&Result, InComponentName](const UActorComponent* TemplateComponent) { // Try to strip suffix used to identify template component instances FString StrippedName = TemplateComponent->GetName(); if (StrippedName.RemoveFromEnd(UActorComponent::ComponentTemplateNameSuffix)) { if (StrippedName == InComponentName.ToString()) { Result = TemplateComponent; return false; } } else if (TemplateComponent->GetFName() == InComponentName) { Result = TemplateComponent; return false; } return true; })
7333 Возвращает Result
```

<a id="sym-1312183"></a>

## AActor::GetActorClassDefaultComponentByName::__anon896a7d511802

Source/Runtime/Engine/Private/Actor.cpp, строка 7313 · function

```
AActor::GetActorClassDefaultComponentByName::__anon896a7d511802(const UActorComponent* TemplateComponent)
```

Лямбда AST · строки 7313–7331

```
7312 Захват лямбды — [&Result, InComponentName]
7315 Объявляет — FString StrippedName = TemplateComponent->GetName();
7316 Если (StrippedName.RemoveFromEnd(UActorComponent::ComponentTemplateNameSuffix))
7318   Если (StrippedName == InComponentName.ToString())
7320     Записывает в Result значение TemplateComponent
7321     Возвращает false
7324 Иначе
7324   Если (TemplateComponent->GetFName() == InComponentName)
7326     Записывает в Result значение TemplateComponent
7327     Возвращает false
7330 Возвращает true
```

<a id="sym-1312184"></a>

## AActor::GetActorClassDefaultComponent

Source/Runtime/Engine/Private/Actor.cpp, строка 7336 · function

```
const UActorComponent * AActor::GetActorClassDefaultComponent(const TSubclassOf<AActor> & InActorClass,const TSubclassOf<UActorComponent> & InComponentClass)
```

AST · строки 7336–7347

```
7338 Объявляет — const UActorComponent* Result = nullptr;
7340 Вызывает ForEachComponentOfActorClassDefault(InActorClass, InComponentClass, [&Result](const UActorComponent* TemplateComponent) { Result = TemplateComponent; return false; })
7346 Возвращает Result
```

<a id="sym-1312185"></a>

## AActor::GetActorClassDefaultComponent::__anon896a7d511902

Source/Runtime/Engine/Private/Actor.cpp, строка 7341 · function

```
AActor::GetActorClassDefaultComponent::__anon896a7d511902(const UActorComponent* TemplateComponent)
```

Лямбда AST · строки 7341–7344

```
7340 Захват лямбды — [&Result]
7342 Записывает в Result значение TemplateComponent
7343 Возвращает false
```

<a id="sym-1312186"></a>

## AActor::ForEachComponentOfActorClassDefault

Source/Runtime/Engine/Private/Actor.cpp, строка 7349 · function

```
void AActor::ForEachComponentOfActorClassDefault(const TSubclassOf<AActor> & ActorClass,const TSubclassOf<UActorComponent> & InComponentClass,TFunctionRef<bool (const UActorComponent *)> InFunc)
```

AST · строки 7349–7400

```
7351 Если (!ActorClass.Get())
7353   Завершает вызов без значения
7356 Объявляет — auto FilterFunc = [&](const UActorComponent* TemplateComponent) { if (!TemplateComponent) { return true; } if (!InComponentClass.Get() || TemplateComponent->IsA(InComponentClass)) { return InFunc(TemplateComponent); } return true; };
7372 Объявляет — const AActor* CDO = ActorClass->GetDefaultObject<AActor>();
7373 Перебор — for (const UActorComponent* Component : CDO->GetComponents())
7375   Если (!FilterFunc(Component))
7377     Завершает вызов без значения
7382 Если (UBlueprintGeneratedClass* ActorBlueprintGeneratedClass = Cast<UBlueprintGeneratedClass>(ActorClass))
7384   Вызывает UBlueprintGeneratedClass::ForEachGeneratedClassInHierarchy(ActorClass, [&](const UBlueprintGeneratedClass* CurrentBPGC) { if (const USimpleConstructionScript* const ConstructionScript = CurrentBPGC->SimpleConstructionScript) { // Gets all BP added components for (const USCS_Node* const Node : ConstructionScript->GetAllNodes()) { if (!FilterFunc(Node->GetActualComponentTemplate(ActorBlueprintGeneratedClass))) { return false; } } } return true; })
```

<a id="sym-1312187"></a>

## AActor::ForEachComponentOfActorClassDefault::__anon896a7d511a02

Source/Runtime/Engine/Private/Actor.cpp, строка 7357 · function

```
AActor::ForEachComponentOfActorClassDefault::__anon896a7d511a02(const UActorComponent* TemplateComponent)
```

Лямбда AST · строки 7357–7369

```
7356 Захват лямбды — [&]
7358 Если (!TemplateComponent)
7360   Возвращает true
7363 Если (!InComponentClass.Get() || TemplateComponent->IsA(InComponentClass))
7365   Возвращает InFunc(TemplateComponent)
7368 Возвращает true
```

<a id="sym-1312188"></a>

## AActor::ForEachComponentOfActorClassDefault::__anon896a7d511b02

Source/Runtime/Engine/Private/Actor.cpp, строка 7385 · function

```
AActor::ForEachComponentOfActorClassDefault::__anon896a7d511b02(const UBlueprintGeneratedClass* CurrentBPGC)
```

Лямбда AST · строки 7385–7398

```
7384 Захват лямбды — [&]
7386 Если (const USimpleConstructionScript* const ConstructionScript = CurrentBPGC->SimpleConstructionScript)
7389   Перебор — for (const USCS_Node* const Node : ConstructionScript->GetAllNodes())
7391     Если (!FilterFunc(Node->GetActualComponentTemplate(ActorBlueprintGeneratedClass)))
7393       Возвращает false
7397 Возвращает true
```

<a id="sym-1312189"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(LogBlueprintUserMessages)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1312190"></a>

## AActor::SeedAllRandomStreams

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 37 · function

```
void AActor::SeedAllRandomStreams()
```

AST · строки 37–60

```
39 Объявляет — UScriptStruct* RandomStreamStruct = TBaseStructure<FRandomStream>::Get();
40 Объявляет — UObject* Archetype = GetArchetype();
42 Цикл — for (TFieldIterator<FStructProperty> It(GetClass()); It; ++It)
44   Объявляет — FStructProperty* StructProp = *It;
45   Если (StructProp->Struct == RandomStreamStruct)
47     Объявляет — FRandomStream* ArchetypeStreamPtr = StructProp->ContainerPtrToValuePtr<FRandomStream>(Archetype);
48     Объявляет — FRandomStream* StreamPtr = StructProp->ContainerPtrToValuePtr<FRandomStream>(this);
50     Если (ArchetypeStreamPtr->GetInitialSeed() == 0)
52       Вызывает StreamPtr->GenerateNewSeed()
54     Иначе
56       Вызывает StreamPtr->Reset()
```

<a id="sym-1312191"></a>

## IsBlueprintAddedContainer

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 63 · function

```
bool IsBlueprintAddedContainer(FProperty * Prop)
```

AST · строки 63–71

```
65 Если (Prop->IsA<FArrayProperty>() || Prop->IsA<FSetProperty>() || Prop->IsA<FMapProperty>())
67   Возвращает Prop->GetOwnerUObject()->IsInBlueprint()
70 Возвращает false
```

<a id="sym-1312192"></a>

## AActor::ResetPropertiesForConstruction

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 73 · function

```
void AActor::ResetPropertiesForConstruction()
```

AST · строки 73–115

```
76 Объявляет — AActor* Default = GetClass()->GetDefaultObject<AActor>();
78 Объявляет — const FName RandomStreamName("RandomStream");
81 Объявляет — UWorld* World = GetWorld();
82 Объявляет — const bool bIsLevelScriptActor = IsA<ALevelScriptActor>();
83 Объявляет — const bool bIsPlayInEditor = World && World->IsPlayInEditor();
86 Цикл — for( TFieldIterator<FProperty> It(GetClass()) ; It ; ++It )
88   Объявляет — FProperty* Prop = *It;
89   Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Prop);
90   Объявляет — UClass* PropClass = Prop->GetOwnerChecked<UClass>();
93   Если ( (StructProp != nullptr) && (StructProp->Struct != nullptr) && (StructProp->Struct->GetFName() == RandomStreamName) )
95     Объявляет — FRandomStream* StreamPtr = StructProp->ContainerPtrToValuePtr<FRandomStream>(this);
96     Вызывает StreamPtr->Reset()
99   Иначе
99     Если (!bIsLevelScriptActor && (!Prop->ContainsInstancedObjectProperty() || IsBlueprintAddedContainer(Prop)))
101       Объявляет — const bool bExposedOnSpawn = bIsPlayInEditor && Prop->HasAnyPropertyFlags(CPF_ExposeOnSpawn);
102       Объявляет — const bool bCanEditInstanceValue = !Prop->HasAnyPropertyFlags(CPF_DisableEditOnInstance) && Prop->HasAnyPropertyFlags(CPF_Edit);
103       Объявляет — const bool bCanBeSetInBlueprints = Prop->HasAnyPropertyFlags(CPF_BlueprintVisible) && !Prop->HasAnyPropertyFlags(CPF_BlueprintReadOnly);
105       Если (!bExposedOnSpawn && !bCanEditInstanceValue && bCanBeSetInBlueprints && !Prop->IsA<FDelegateProperty>() && !Prop->IsA<FMulticastDelegateProperty>())
111         Вызывает Prop->CopyCompleteValue_InContainer(this, Default)
```

<a id="sym-1312193"></a>

## CalcComponentAttachDepth

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 117 · function

```
int32 CalcComponentAttachDepth(UActorComponent * InComp,TMap<UActorComponent *,int32> & ComponentDepthMap)
```

AST · строки 117–138

```
119 Объявляет — int32 ComponentDepth = 0;
120 Объявляет — int32* CachedComponentDepth = ComponentDepthMap.Find(InComp);
121 Если (CachedComponentDepth)
123   Записывает в ComponentDepth значение *CachedComponentDepth
125 Иначе
127   Если (USceneComponent* SC = Cast<USceneComponent>(InComp))
129     Если (SC->GetAttachParent() && SC->GetAttachParent()->GetOwner() == InComp->GetOwner())
131       Записывает в ComponentDepth значение CalcComponentAttachDepth(SC->GetAttachParent(), ComponentDepthMap) + 1
134   Вызывает ComponentDepthMap.Add(InComp, ComponentDepth)
137 Возвращает ComponentDepth
```

<a id="sym-1312194"></a>

## AActor::DestroyConstructedComponents

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 141 · function

```
void AActor::DestroyConstructedComponents()
```

AST · строки 141–240

```
144 Объявляет — TInlineComponentArray<UActorComponent*> PreviouslyAttachedComponents;
145 Вызывает GetComponents(PreviouslyAttachedComponents)
147 Объявляет — TMap<UActorComponent*, int32> ComponentDepthMap;
149 Перебор — for (UActorComponent* Component : PreviouslyAttachedComponents)
151   Если (Component)
153     Вызывает CalcComponentAttachDepth(Component, ComponentDepthMap)
157 Вызывает ComponentDepthMap.ValueSort([](const int32& A, const int32& B) { return A > B; })
162 Объявляет — bool bMarkPackageDirty = false;
163 Перебор — for (const TPair<UActorComponent*,int32>& ComponentAndDepth : ComponentDepthMap)
165   Объявляет — UActorComponent* Component = ComponentAndDepth.Key;
166   Если (Component)
168     Объявляет — bool bDestroyComponent = false;
169     Если (Component->IsCreatedByConstructionScript())
171       Записывает в bDestroyComponent значение true
173     Иначе
175       Объявляет — UActorComponent* OuterComponent = Component->GetTypedOuter<UActorComponent>();
176       Цикл с условием — while (OuterComponent)
178         Если (OuterComponent->IsCreatedByConstructionScript())
180           Записывает в bDestroyComponent значение true
181           Выходит из ближайшего цикла или switch — break;
183         Записывает в OuterComponent значение OuterComponent->GetTypedOuter<UActorComponent>()
187     Если (!bDestroyComponent)
190       Если (Component->CreationMethod == EComponentCreationMethod::Native && Component->HasAnyFlags(RF_DefaultSubObject))
192         Объявляет — UObject* ComponentArchetype = Component->GetArchetype();
193         Если (ComponentArchetype == ComponentArchetype->GetClass()->GetDefaultObject(false))
195           Записывает в bDestroyComponent значение true
200     Если (bDestroyComponent)
202       Если (Component == RootComponent)
204         Записывает в RootComponent значение NULL
207       Вызывает Component->DestroyComponent()
210       Объявляет — FName const NewBaseName( *(FString::Printf(TEXT("TRASH_%s"), *Component->GetClass()->GetName())) );
211       Объявляет — FName const NewObjectName = MakeUniqueObjectName(Component->GetOuter(), GetClass(), NewBaseName);
212       Вызывает Component->Rename(*NewObjectName.ToString(), nullptr, REN_DontCreateRedirectors|REN_NonTransactional|REN_DoNotDirty)
216       Записывает в bMarkPackageDirty значение !HasAnyFlags(RF_Transient)
221 Если (bMarkPackageDirty)
223   Вызывает GetPackage()->MarkPackageDirty()
228 Если (PreviouslyAttachedComponents.Num() > OwnedComponents.Num())
230   Объявляет — TSet<TObjectPtr<UActorComponent>> OldComponents = MoveTemp(OwnedComponents);
231   Вызывает OwnedComponents.Reserve(OldComponents.Num())
232   Перебор — for (UActorComponent* Component : PreviouslyAttachedComponents)
234     Если (OldComponents.Contains(Component))
236       Вызывает OwnedComponents.Add(Component)
```

<a id="sym-1312195"></a>

## AActor::DestroyConstructedComponents::__anonbe3a6abc0102

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 158 · function

```
AActor::DestroyConstructedComponents::__anonbe3a6abc0102(const int32& A, const int32& B)
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — []
159 Возвращает A > B
```

<a id="sym-1312196"></a>

## AActor::HasNonTrivialUserConstructionScript

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 243 · function

```
bool AActor::HasNonTrivialUserConstructionScript() const
```

AST · строки 243–251

```
245 Объявляет — UFunction* UCS = GetClass()->FindFunctionByName(FName("UserConstructionScript")/*UEdGraphSchema_K2::FN_UserConstructionScript*/);
246 Если (UCS && UCS->Script.Num())
248   Возвращает true
250 Возвращает false
```

<a id="sym-1312197"></a>

## AActor::RerunConstructionScripts

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 254 · function

```
void AActor::RerunConstructionScripts()
```

AST · строки 254–810

```
256 Если (FScopedSuspendRerunConstructionScripts::IsSuspended())
259   Вызывает FScopedSuspendRerunConstructionScripts::DeferRerun(this)
260   Завершает вызов без значения
263 Вызывает checkf(!HasAnyFlags(RF_ClassDefaultObject), TEXT("RerunConstructionScripts should never be called on a CDO as it can mutate the transient data on the CDO which then propagates to instances!"))
265 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
268 Объявляет — bool bAllowReconstruction = !bActorSeamlessTraveled && IsValidChecked(this) && !HasAnyFlags(RF_BeginDestroyed|RF_FinishDestroyed);
269 Если (bAllowReconstruction)
271   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AActor::RerunConstructionScripts)
272   Если (GIsEditor)
275     Записывает в bAllowReconstruction значение !bActorIsBeingConstructed
276     Если (ensureMsgf(bAllowReconstruction, TEXT("Attempted to rerun construction scripts on an Actor that isn't fully constructed yet (%s)."), *GetFullName()))
279       Объявляет — TArray<UBlueprint*> ParentBPStack;
280       Записывает в bAllowReconstruction значение UBlueprint::GetBlueprintHierarchyFromClass(GetClass(), ParentBPStack)
281       Если (bAllowReconstruction)
283         Цикл — for (int i = ParentBPStack.Num() - 1; i > 0 && bAllowReconstruction; --i)
285           Объявляет — const UBlueprint* ParentBP = ParentBPStack[i];
286           Если (ParentBP && ParentBP->bBeingCompiled)
289             Записывает в bAllowReconstruction значение false
298   Если (IsChildActor())
300     Если (AActor* ParentActor = GetParentComponent()->GetOwner())
302       Вызывает ParentActor->RerunConstructionScripts()
303       Завершает вызов без значения
308   Объявляет — TGuardValue<bool> GuardTemplateNameFlag(GIsReconstructingBlueprintInstances, true);
311   Объявляет — ITransaction* CurrentTransaction = GUndo;
312   Записывает в GUndo значение nullptr
315   Объявляет — TSet<UPackage*> CleanPackageList;
316   Объявляет — auto CheckAndSaveOuterPackageToCleanList = [&CleanPackageList](const UObject* InObject) { check(InObject); UPackage* ObjectPackage = InObject->GetPackage(); if (ObjectPackage && !ObjectPackage->IsDirty() && ObjectPackage != GetTransientPackage()) { CleanPackageList.Add(ObjectPackage); } };
327   Вызывает CheckAndSaveOuterPackageToCleanList(this)
330   Объявляет — FComponentInstanceDataCache* InstanceDataCache;
332   Объявляет — FTransform OldTransform = FTransform::Identity;
333   Объявляет — FRotationConversionCache OldTransformRotationCache;
334   Объявляет — FName SocketName;
335   Объявляет — AActor* Parent = nullptr;
336   Объявляет — USceneComponent* AttachParentComponent = nullptr;
338   Объявляет — bool bUseRootComponentProperties = true;
341   Операция — struct FAttachedActorInfo { AActor* AttachedActor; FName AttachedToSocket; bool bSetRelativeTransform; FTransform RelativeTransform; FName AttachParentName; }
351   Объявляет — TArray<FAttachedActorInfo> AttachedActorInfos;
356   Перебор — for (UActorComponent* Component : InstanceComponents)
358     Если (Component && !Component->IsRegistered())
360       Если (USceneComponent* SceneComp = Cast<USceneComponent>(Component))
362         Если (USceneComponent* AttachParent = SceneComp->GetAttachParent())
364           Если (AttachParent->IsCreatedByConstructionScript())
366             Вызывает SceneComp->AttachToComponent(AttachParent, FAttachmentTransformRules::KeepRelativeTransform, SceneComp->GetAttachSocketName())
375   Объявляет — TArray<const UBlueprintGeneratedClass*> ParentBPClassStack;
376   Вызывает UBlueprintGeneratedClass::GetGeneratedClassesHierarchy(GetClass(), ParentBPClassStack)
377   Перебор — for (const UBlueprintGeneratedClass* BPClass : ParentBPClassStack)
379     Если (BPClass->SimpleConstructionScript)
381       Вызывает BPClass->SimpleConstructionScript->CreateNameToSCSNodeMap()
385   Если (!CurrentTransactionAnnotation.IsValid())
387     Записывает в CurrentTransactionAnnotation значение FActorTransactionAnnotation::Create(this, false)
389   Объявляет — FActorTransactionAnnotation* ActorTransactionAnnotation = CurrentTransactionAnnotation.Get();
390   Записывает в InstanceDataCache значение &ActorTransactionAnnotation->ActorTransactionAnnotationData.ComponentInstanceData
392   Если (ActorTransactionAnnotation->ActorTransactionAnnotationData.bRootComponentDataCached)
394     Записывает в OldTransform значение ActorTransactionAnnotation->ActorTransactionAnnotationData.RootComponentData.Transform
395     Записывает в OldTransformRotationCache значение ActorTransactionAnnotation->ActorTransactionAnnotationData.RootComponentData.TransformRotationCache
396     Записывает в Parent значение ActorTransactionAnnotation->ActorTransactionAnnotationData.RootComponentData.AttachedParentInfo.Actor.Get()
397     Если (Parent)
399       Объявляет — USceneComponent* AttachParent = ActorTransactionAnnotation->ActorTransactionAnnotationData.RootComponentData.AttachedParentInfo.AttachParent.Get();
400       Записывает в AttachParentComponent значение (AttachParent ? AttachParent : FindObjectFast<USceneComponent>(Parent, ActorTransactionAnnotation->ActorTransactionAnnotationData.RootComponentData.AttachedParentInfo.AttachParentName))
401       Записывает в SocketName значение ActorTransactionAnnotation->ActorTransactionAnnotationData.RootComponentData.AttachedParentInfo.SocketName
402       Вызывает DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
405     Перебор — for (const FActorRootComponentReconstructionData::FAttachedActorInfo& CachedAttachInfo : ActorTransactionAnnotation->ActorTransactionAnnotationData.RootComponentData.AttachedToInfo)
407       Объявляет — AActor* AttachedActor = CachedAttachInfo.Actor.Get();
408       Если (AttachedActor)
412         Вызывает CheckAndSaveOuterPackageToCleanList(AttachedActor)
414         Объявляет — FAttachedActorInfo Info;
415         Записывает в Info.AttachedActor значение AttachedActor
416         Записывает в Info.AttachedToSocket значение CachedAttachInfo.SocketName
417         Записывает в Info.bSetRelativeTransform значение true
418         Записывает в Info.RelativeTransform значение CachedAttachInfo.RelativeTransform
419         Вызывает AttachedActorInfos.Add(Info)
421         Вызывает AttachedActor->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
425     Записывает в bUseRootComponentProperties значение false
428   Если (bUseRootComponentProperties)
431     Объявляет — TArray<AActor*> AttachedActors;
432     Вызывает GetAttachedActors(AttachedActors)
434     Перебор — for (AActor* AttachedActor : AttachedActors)
438       Вызывает CheckAndSaveOuterPackageToCleanList(AttachedActor)
441       Если (!AttachedActor->IsChildActor())
443         Объявляет — USceneComponent* EachRoot = AttachedActor->GetRootComponent();
445         Если (EachRoot && EachRoot->GetAttachParent() && EachRoot->GetAttachParent()->IsCreatedByConstructionScript())
448           Объявляет — FAttachedActorInfo Info;
449           Записывает в Info.AttachedActor значение AttachedActor
450           Записывает в Info.AttachedToSocket значение EachRoot->GetAttachSocketName()
451           Записывает в Info.bSetRelativeTransform значение false
452           Если (EachRoot->GetAttachParent() != RootComponent)
454             Записывает в Info.AttachParentName значение EachRoot->GetAttachParent()->GetFName()
456           Вызывает AttachedActorInfos.Add(Info)
459           Вызывает AttachedActor->Modify()
460           Вызывает EachRoot->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
463       Иначе
465         Вызывает check(AttachedActor->ParentComponent->GetOwner() == this)
469     Если (RootComponent != nullptr)
472       Вызывает RootComponent->UpdateComponentToWorld()
475       Если (RootComponent->GetAttachParent() != nullptr && RootComponent->IsCreatedByConstructionScript())
477         Записывает в Parent значение RootComponent->GetAttachParent()->GetOwner()
479         Если (Parent == this)
481           Вызывает UE_LOGF(LogActor, Warning, "RerunConstructionScripts: RootComponent (%ls) attached to another component in this Actor (%ls).", *RootComponent->GetPathName(), *Parent->GetPathName())
482           Записывает в Parent значение nullptr
484         Записывает в AttachParentComponent значение RootComponent->GetAttachParent()
485         Записывает в SocketName значение RootComponent->GetAttachSocketName()
487         Вызывает RootComponent->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
490       Записывает в OldTransform значение RootComponent->GetComponentTransform()
491       Записывает в OldTransformRotationCache значение RootComponent->GetRelativeRotationCache()
497   Объявляет — auto GetComponentAddedByConstructionScript = [](UActorComponent* Component) -> UActorComponent* { while (Component) { if (Component->IsCreatedByConstructionScript()) { return Component; } Component = Component->GetTypedOuter<UActorComponent>(); } return nullptr; };
517   Объявляет — TInlineComponentArray<UActorComponent*> PreviouslyAttachedComponents;
518   Вызывает GetComponents(PreviouslyAttachedComponents)
520   Операция — struct FComponentData { UActorComponent* OldComponent; UActorComponent* OldOuter; UObject* OldArchetype; FName OldName; int32 UCSComponentIndex; }
529   Объявляет — TArray<FComponentData> ComponentMapping;
530   Вызывает ComponentMapping.Reserve(PreviouslyAttachedComponents.Num())
531   Объявляет — int32 IndexOffset = 0;
533   Перебор — for (UActorComponent* Component : PreviouslyAttachedComponents)
538     Если (UActorComponent* CSAddedComponent = GetComponentAddedByConstructionScript(Component))
542       Если (USceneComponent* SceneComp = Cast<USceneComponent>(Component))
544         Объявляет — TInlineComponentArray<USceneComponent*> InstancedChildren;
545         Вызывает Algo::TransformIf(SceneComp->GetAttachChildren(), InstancedChildren, [](USceneComponent* SC) { return SC && SC->CreationMethod == EComponentCreationMethod::Instance; }, [](USceneComponent* SC) { return SC; })
546         Перебор — for (USceneComponent* InstancedChild : InstancedChildren)
548           Вызывает InstancedChild->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
554       Объявляет — const bool bIsInnerComponent = (CSAddedComponent != Component);
558       Объявляет — const int32 Index = ComponentMapping.Num() - IndexOffset;
559       Если (bIsInnerComponent)
561         Объявляет — int32 OuterIndex = ComponentMapping.IndexOfByPredicate([CSAddedComponent](const FComponentData& CD) { return CD.OldComponent == CSAddedComponent; });
562         Если (OuterIndex == INDEX_NONE)
566           Операция — IndexOffset++
571       Объявляет — FComponentData& ComponentData = ComponentMapping.InsertDefaulted_GetRef(Index);
572       Записывает в ComponentData.OldComponent значение Component
573       Записывает в ComponentData.OldOuter значение bIsInnerComponent ? CSAddedComponent : nullptr
574       Записывает в ComponentData.OldArchetype значение Component->GetArchetype()
575       Записывает в ComponentData.OldName значение Component->GetFName()
576       Записывает в ComponentData.UCSComponentIndex значение Component->GetUCSSerializationIndex()
581   Вызывает DestroyConstructedComponents()
584   Вызывает ResetPropertiesForConstruction()
590   Ветка препроцессора — #if WITH_EDITOR
591     Вызывает UBlueprintGeneratedClass::UnbindDynamicDelegates(GetClass(), this)
595   Объявляет — UWorld *OwningWorld = GetWorld();
596   Если (OwningWorld && OwningWorld->IsNetMode(NM_Client))
598     Вызывает ExchangeNetRoles(true)
603   Объявляет — bool bIsDefaultTransform = false;
604   Если (RootComponent != nullptr && bUseRootComponentProperties)
606     Объявляет — const double TransformTolerance = 0.0;
607     Если (OldTransform.Equals(RootComponent->GetComponentTransform(), TransformTolerance))
609       Записывает в bIsDefaultTransform значение true
614   Объявляет — const bool bErrorFree = ExecuteConstruction(OldTransform, &OldTransformRotationCache, InstanceDataCache, bIsDefaultTransform);
616   Если (Parent)
618     Объявляет — USceneComponent* ChildRoot = GetRootComponent();
619     Если (AttachParentComponent == nullptr)
621       Записывает в AttachParentComponent значение Parent->GetRootComponent()
623     Если (ChildRoot != nullptr && AttachParentComponent != nullptr)
625       Вызывает ChildRoot->AttachToComponent(AttachParentComponent, FAttachmentTransformRules::KeepWorldTransform, SocketName)
630   Перебор — for(FAttachedActorInfo& Info : AttachedActorInfos)
633     Если (IsValid(Info.AttachedActor) && Info.AttachedActor->GetAttachParentActor() == nullptr)
635       Объявляет — USceneComponent* ChildRoot = Info.AttachedActor->GetRootComponent();
636       Если (ChildRoot && ChildRoot->GetAttachParent() != RootComponent)
638         Если (Info.AttachParentName != NAME_None)
640           Объявляет — TArray<USceneComponent*> ChildComponents;
641           Вызывает RootComponent->GetChildrenComponents(true, ChildComponents)
642           Перебор — for (USceneComponent* Child : ChildComponents)
644             Если (Child->GetFName() == Info.AttachParentName)
646               Вызывает ChildRoot->AttachToComponent(Child, FAttachmentTransformRules::SnapToTargetIncludingScale, Info.AttachedToSocket)
647               Выходит из ближайшего цикла или switch — break;
651           Если (!ChildRoot->GetAttachParent())
653             Вызывает UE_LOGF(LogBlueprint, Warning, "Couldn't find a component named \'%ls\' when reattaching. Attaching to root component instead.", *Info.AttachParentName.ToString() )
657             Вызывает ChildRoot->AttachToComponent(RootComponent, FAttachmentTransformRules::KeepWorldTransform, Info.AttachedToSocket)
660         Иначе
662           Вызывает ChildRoot->AttachToComponent(RootComponent, FAttachmentTransformRules::KeepWorldTransform, Info.AttachedToSocket)
665         Если (Info.bSetRelativeTransform)
667           Вызывает ChildRoot->SetRelativeTransform(Info.RelativeTransform)
669         Вызывает ChildRoot->UpdateComponentToWorld()
676   Перебор — for (UPackage* PackageToMarkAsClean : CleanPackageList)
678     Вызывает check(PackageToMarkAsClean)
679     Вызывает PackageToMarkAsClean->SetDirtyFlag(false)
682   Вызывает CleanPackageList.Empty()
685   Записывает в GUndo значение CurrentTransaction
688   Объявляет — TInlineComponentArray<UActorComponent*> NewComponents;
689   Вызывает GetComponents(NewComponents)
691   Объявляет — TMap<UObject*, UObject*> OldToNewComponentMapping;
692   Вызывает OldToNewComponentMapping.Reserve(NewComponents.Num())
697   Объявляет — TMultiMap<FName, UActorComponent*> NameToNewComponent;
698   Объявляет — TMap<UActorComponent*, UObject*> ComponentToArchetypeMap;
699   Вызывает NameToNewComponent.Reserve(NewComponents.Num())
700   Вызывает ComponentToArchetypeMap.Reserve(NewComponents.Num())
702   Операция — typedef TArray<UActorComponent*, TInlineAllocator<4>> FComponentsForSerializationIndex;
703   Объявляет — TMap<int32, FComponentsForSerializationIndex> SerializationIndexToNewUCSComponents;
705   Перебор — for (UActorComponent* NewComponent : NewComponents)
707     Если (GetComponentAddedByConstructionScript(NewComponent))
709       Вызывает NameToNewComponent.Add(NewComponent->GetFName(), NewComponent)
710       Вызывает ComponentToArchetypeMap.Add(NewComponent, NewComponent->GetArchetype())
712       Если (NewComponent->CreationMethod == EComponentCreationMethod::UserConstructionScript)
714         Вызывает SerializationIndexToNewUCSComponents.FindOrAdd(NewComponent->GetUCSSerializationIndex()).Add(NewComponent)
720   Перебор — for (const FComponentData& ComponentData : ComponentMapping)
722     Объявляет — UActorComponent* ResolvedNewComponent = nullptr;
724     Если (ComponentData.OldComponent->CreationMethod == EComponentCreationMethod::UserConstructionScript)
726       Если (ComponentData.UCSComponentIndex >= 0)
729         Если (FComponentsForSerializationIndex* NewUCSComponentsToConsider = SerializationIndexToNewUCSComponents.Find(ComponentData.UCSComponentIndex))
731           Цикл — for (int32 Index = 0; Index < NewUCSComponentsToConsider->Num(); ++Index)
733             Объявляет — UActorComponent* NewComponent = (*NewUCSComponentsToConsider)[Index];
734             Если ( ComponentData.OldComponent->GetClass() == NewComponent->GetClass() && ComponentData.OldArchetype == ComponentToArchetypeMap[NewComponent])
737               Записывает в ResolvedNewComponent значение NewComponent
738               Вызывает NewUCSComponentsToConsider->RemoveAtSwap(Index, EAllowShrinking::No)
739               Выходит из ближайшего цикла или switch — break;
745     Иначе
749       Объявляет — TArray<UActorComponent*> MatchedComponents;
750       Вызывает NameToNewComponent.MultiFind(ComponentData.OldName, MatchedComponents)
751       Если (MatchedComponents.Num() > 0)
753         Объявляет — UActorComponent* OuterToMatch = ComponentData.OldOuter;
754         Если (OuterToMatch)
759           Если (UObject** NewOuterToMatch = OldToNewComponentMapping.Find(OuterToMatch))
761             Записывает в OuterToMatch значение Cast<UActorComponent>(*NewOuterToMatch)
763           Иначе
765             Записывает в OuterToMatch значение nullptr
770         Перебор — for (UActorComponent* MatchedComponent : MatchedComponents)
772           Если (!OuterToMatch || GetComponentAddedByConstructionScript(MatchedComponent) == OuterToMatch)
774             Записывает в ResolvedNewComponent значение MatchedComponent
775             Выходит из ближайшего цикла или switch — break;
781     Вызывает OldToNewComponentMapping.Add(ComponentData.OldComponent, ResolvedNewComponent)
784   Если (GEditor && (OldToNewComponentMapping.Num() > 0))
786     Вызывает GEditor->NotifyToolsOfObjectReplacement(OldToNewComponentMapping)
791   Если (OldToNewComponentMapping.Num() > 0)
793     Вызывает OnComponentsReplaced.Broadcast(OldToNewComponentMapping)
796   Если (bErrorFree)
798     Записывает в CurrentTransactionAnnotation значение nullptr
802   Перебор — for (const UBlueprintGeneratedClass* BPClass : ParentBPClassStack)
804     Если (BPClass->SimpleConstructionScript)
806       Вызывает BPClass->SimpleConstructionScript->RemoveNameToSCSNodeMap()
```

<a id="sym-1312198"></a>

## AActor::RerunConstructionScripts::__anonbe3a6abc0202

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 317 · function

```
AActor::RerunConstructionScripts::__anonbe3a6abc0202(const UObject* InObject)
```

Лямбда AST · строки 317–324

```
316 Захват лямбды — [&CleanPackageList]
318 Вызывает check(InObject)
319 Объявляет — UPackage* ObjectPackage = InObject->GetPackage();
320 Если (ObjectPackage && !ObjectPackage->IsDirty() && ObjectPackage != GetTransientPackage())
322   Вызывает CleanPackageList.Add(ObjectPackage)
```

<a id="sym-1312199"></a>

## AActor::RerunConstructionScripts::__anonbe3a6abc0302

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 498 · function

```
UActorComponent * AActor::RerunConstructionScripts::__anonbe3a6abc0302(UActorComponent* Component)
```

Лямбда AST · строки 498–510

```
497 Захват лямбды — []
499 Цикл с условием — while (Component)
501   Если (Component->IsCreatedByConstructionScript())
503     Возвращает Component
506   Записывает в Component значение Component->GetTypedOuter<UActorComponent>()
509 Возвращает nullptr
```

<a id="sym-1312200"></a>

## AActor::RerunConstructionScripts::__anonbe3a6abc0402

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 545 · function

```
AActor::RerunConstructionScripts::__anonbe3a6abc0402(USceneComponent* SC)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1312200)

<a id="sym-1312201"></a>

## AActor::RerunConstructionScripts::__anonbe3a6abc0502

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 545 · function

```
AActor::RerunConstructionScripts::__anonbe3a6abc0502(USceneComponent* SC)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1312201)

<a id="sym-1312202"></a>

## AActor::RerunConstructionScripts::__anonbe3a6abc0602

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 561 · function

```
AActor::RerunConstructionScripts::__anonbe3a6abc0602(const FComponentData& CD)
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — [CSAddedComponent]
561 Возвращает CD.OldComponent == CSAddedComponent
```

<a id="sym-1312203"></a>

## AActor::ExecuteConstruction

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 818 · function

```
bool AActor::ExecuteConstruction(const FTransform & Transform,const FRotationConversionCache * TransformRotationCache,const FComponentInstanceDataCache * InstanceDataCache,bool bIsDefaultTransform,ESpawnActorScaleMethod TransformScaleMethod)
```

AST с фрагментами · строки 818–1010

```
820 Вызывает check(IsValidChecked(this))
821 Вызывает check(!HasAnyFlags(RF_BeginDestroyed|RF_FinishDestroyed))
823 Ветка препроцессора — #if WITH_EDITOR
826   Вызывает checkf(!bActorIsBeingConstructed, TEXT("Actor construction is not reentrant"))
828 Записывает в bActorIsBeingConstructed значение true
829 Операция — ON_SCOPE_EXIT { bActorIsBeingConstructed = false
832 Вызывает UCSBlueprintComponentArchetypeCounts.Remove(this)
```

<a id="sym-1312204"></a>

## AActor::ProcessUserConstructionScript

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 1012 · function

```
void AActor::ProcessUserConstructionScript()
```

AST · строки 1012–1051

```
1014 Ветка препроцессора — #if WITH_EDITOR
1015   Объявляет — TOptional<UE::Cook::FCookRandScope> CookRandScope;
1016   Если (IsRunningCookCommandlet())
1021     Объявляет — int32 Seed = UE::Cook::FCookRand::ConstructSeed(GetPathName());
1022     Вызывает CookRandScope.Emplace(Seed, UE::Cook::ECookRandScope::Overwrite)
1026 Записывает в bRunningUserConstructionScript значение true
1027 Вызывает UserConstructionScript()
1028 Записывает в bRunningUserConstructionScript значение false
1031 Перебор — for (UActorComponent* Component : GetComponents())
1033   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
1036     Если (SceneComponent != RootComponent && SceneComponent->GetAttachParent() != nullptr && SceneComponent->GetAttachParent()->Mobility > SceneComponent->Mobility)
1038       Если (SceneComponent->IsA<UStaticMeshComponent>())
1041         Вызывает SceneComponent->SetMobility(EComponentMobility::Movable)
1043       Иначе
1046         Вызывает SceneComponent->SetMobility(SceneComponent->GetAttachParent()->Mobility)
```

<a id="sym-1312205"></a>

## AActor::FinishAndRegisterComponent

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 1053 · function

```
void AActor::FinishAndRegisterComponent(UActorComponent * Component)
```

AST · строки 1053–1060

```
1055 Если (GetWorld()->bIsWorldInitialized)
1057   Вызывает Component->RegisterComponent()
1059 Вызывает BlueprintCreatedComponents.Add(Component)
```

<a id="sym-1312206"></a>

## FindFirstFreeName

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 1069 · function

```
FName FindFirstFreeName(UObject * Outer,FName BaseName)
```

AST · строки 1069–1110

```
1071 Объявляет — int32 Lower = 0;
1072 Объявляет — FName Ret = FName(BaseName, Lower);
1076 Если (FindObjectFast<UObject>(Outer, FName(BaseName, 100)))
1081   Объявляет — int32 Upper = INT_MAX;
1082   Цикл с условием — while (true)
1084     Объявляет — int32 Next = (Upper - Lower) / 2 + Lower;
1085     Если (FindObjectFast<UObject>(Outer, FName(BaseName, Next)))
1087       Записывает в Lower значение Next + 1
1089     Иначе
1091       Записывает в Upper значение Next
1094     Если (Upper == Lower)
1096       Записывает в Ret значение FName(BaseName, Lower)
1097       Выходит из ближайшего цикла или switch — break;
1101 Иначе
1103   Цикл с условием — while (FindObjectFast<UObject>(Outer, Ret))
1105     Записывает в Ret значение FName(BaseName, ++Lower)
1109 Возвращает Ret
```

<a id="sym-1312207"></a>

## AActor::CreateComponentFromTemplate

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 1112 · function

```
UActorComponent * AActor::CreateComponentFromTemplate(UActorComponent * Template,FName InName)
```

AST · строки 1112–1153

```
1114 Вызывает SCOPE_CYCLE_COUNTER(STAT_InstanceActorComponent)
1115 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(InstanceActorComponent)
1117 Объявляет — UActorComponent* NewActorComp = nullptr;
1118 Если (Template != nullptr)
1120   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1121     Объявляет — const double StartTime = FPlatformTime::Seconds();
1123   Если (InName == NAME_None)
1127     Записывает в InName значение FindFirstFreeName(this, Template->GetFName())
1129   Иначе
1132     Вызывает CheckComponentInstanceName(InName)
1136   Объявляет — FObjectDuplicationParameters DupeActorParameters(Template, this);
1137   Записывает в DupeActorParameters.DestName значение InName
1138   Записывает в DupeActorParameters.FlagMask значение RF_AllFlags & ~(RF_ArchetypeObject | RF_Transactional | RF_WasLoaded | RF_Public | RF_InheritableComponentTemplate)
1139   Записывает в DupeActorParameters.PortFlags значение PPF_DuplicateVerbatim
1140   Записывает в NewActorComp значение (UActorComponent*)StaticDuplicateObjectEx(DupeActorParameters)
1143   Вызывает PostCreateBlueprintComponent(NewActorComp)
1145   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1146     Если (CVarLogBlueprintComponentInstanceCalls.GetValueOnGameThread())
1148       Вызывает UE_LOGF(LogBlueprint, Log, "%ls: CreateComponentFromTemplate() - %ls \'%ls\' completed in %.02g ms", *GetName(), *Template->GetClass()->GetName(), *InName.ToString(), (FPlatformTime::Seconds() - StartTime) * 1000.0)
1152 Возвращает NewActorComp
```

<a id="sym-1312208"></a>

## AActor::CreateComponentFromTemplateData

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 1155 · function

```
UActorComponent * AActor::CreateComponentFromTemplateData(const FBlueprintCookedComponentInstancingData * TemplateData,FName InName)
```

AST · строки 1155–1237

```
1157 Вызывает SCOPE_CYCLE_COUNTER(STAT_InstanceActorComponent)
1158 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(InstanceActorComponent)
1161 Операция — class FBlueprintComponentInstanceDataLoader : public FObjectReader { public: FBlueprintComponentInstanceDataLoader(const TArray<uint8>& InSrcBytes, const FCustomPropertyListNode* InPropertyList) :FObjectReader(const_cast<TArray<uint8>&>(InSrcBytes)) { ArCustomPropertyList = InPropertyList; ArUseCustomPropertyList = true; this->SetWantBinaryPropertySerialization(true); // Set this flag to emulate things that would happen in the SDO case when this flag is set (e.g. - not setting 'bHasBeenCreated'). ArPortFlags |= PPF_Duplicate; // Skip resetting text IDs ArPortFlags |= PPF_DuplicateVerbatim; } }
1179 Объявляет — UActorComponent* NewActorComp = nullptr;
1180 Если (TemplateData != nullptr && TemplateData->ComponentTemplateClass != nullptr)
1182   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1183     Объявляет — const double StartTime = FPlatformTime::Seconds();
1186   Если (InName == NAME_None)
1190     Записывает в InName значение FindFirstFreeName(this, TemplateData->ComponentTemplateName)
1192   Иначе
1195     Вызывает CheckComponentInstanceName(InName)
1199   Записывает в NewActorComp значение NewObject<UActorComponent>( this, TemplateData->ComponentTemplateClass, InName, EObjectFlags(TemplateData->ComponentTemplateFlags) & ~(RF_ArchetypeObject | RF_Transactional | RF_WasLoaded | RF_Public | RF_InheritableComponentTemplate) )
1207   Вызывает NewActorComp->SetFlags(RF_NeedPostLoad | RF_NeedPostLoadSubobjects)
1210   Объявляет — FBlueprintComponentInstanceDataLoader ComponentInstanceDataLoader(TemplateData->GetCachedPropertyData(), TemplateData->GetCachedPropertyList());
1211   Вызывает NewActorComp->Serialize(ComponentInstanceDataLoader)
1214   Если (NewActorComp->GetClass()->HasAnyClassFlags(CLASS_HasInstancedReference))
1216     Вызывает NewActorComp->InstanceSubobjectTemplates()
1220   Вызывает NewActorComp->PostDuplicate(EDuplicateMode::Normal)
1222   Объявляет — TGuardValue<bool> GuardIsRoutingPostLoad(FUObjectThreadContext::Get().IsRoutingPostLoad, true);
1223   Вызывает NewActorComp->ConditionalPostLoad()
1227   Вызывает PostCreateBlueprintComponent(NewActorComp)
1229   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1230     Если (CVarLogBlueprintComponentInstanceCalls.GetValueOnGameThread())
1232       Вызывает UE_LOGF(LogBlueprint, Log, "%ls: CreateComponentFromTemplateData() - %ls \'%ls\' completed in %.02g ms", *GetName(), *TemplateData->ComponentTemplateClass->GetName(), *InName.ToString(), (FPlatformTime::Seconds() - StartTime) * 1000.0)
1236 Возвращает NewActorComp
```

<a id="sym-1312209"></a>

## AActor::CreateComponentFromTemplateData::FBlueprintComponentInstanceDataLoader::FBlueprintComponentInstanceDataLoader

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 1164 · function

```
AActor::CreateComponentFromTemplateData::FBlueprintComponentInstanceDataLoader::FBlueprintComponentInstanceDataLoader(const TArray<uint8> & InSrcBytes,const FCustomPropertyListNode * InPropertyList)
```

AST · строки 1164–1176

```
1165 Инициализирует — :FObjectReader(const_cast<TArray<uint8>&>(InSrcBytes))
1167 Записывает в ArCustomPropertyList значение InPropertyList
1168 Записывает в ArUseCustomPropertyList значение true
1169 Вызывает this->SetWantBinaryPropertySerialization(true)
1172 Обновляет ArPortFlags операцией |= с PPF_Duplicate
1175 Обновляет ArPortFlags операцией |= с PPF_DuplicateVerbatim
```

<a id="sym-1312210"></a>

## AActor::AddComponent

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 1239 · function

```
UActorComponent * AActor::AddComponent(FName TemplateName,bool bManualAttachment,const FTransform & RelativeTransform,const UObject * ComponentTemplateContext,bool bDeferredFinish)
```

AST · строки 1239–1289

```
1241 Если (const UWorld* World = GetWorld())
1243   Если (World->bIsTearingDown)
1245     Вызывает UE_LOGF(LogActor, Warning, "AddComponent failed for actor: [%ls] with param TemplateName: [%ls] because we are in the process of tearing down the world" , *GetName() , *TemplateName.ToString())
1248     Возвращает nullptr
1251 Иначе
1253   Вызывает UE_LOGF(LogActor, Warning, "AddComponent failed for actor: [%ls] with param TemplateName: [%ls] because world == nullptr" , *GetName() , *TemplateName.ToString())
1256   Возвращает nullptr
1259 Объявляет — UActorComponent* Template = nullptr;
1260 Объявляет — FBlueprintCookedComponentInstancingData* TemplateData = nullptr;
1261 Цикл — for (UClass* TemplateOwnerClass = (ComponentTemplateContext != nullptr) ? ComponentTemplateContext->GetClass() : GetClass() ; TemplateOwnerClass && !Template && !TemplateData ; TemplateOwnerClass = TemplateOwnerClass->GetSuperClass())
1265   Если (UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(TemplateOwnerClass))
1268     Если (BPGC->UseFastPathComponentInstancing())
1270       Записывает в TemplateData значение BPGC->CookedComponentInstancingData.Find(TemplateName)
1273     Если (!TemplateData || !TemplateData->bHasValidCookedData || !ensureMsgf(TemplateData->ComponentTemplateClass != nullptr, TEXT("AddComponent fast path (%s.%s): Cooked data is valid, but runtime support data is not initialized. Using the slow path instead."), *BPGC->GetName(), *TemplateName.ToString()))
1276       Записывает в Template значение BPGC->FindComponentTemplateByName(TemplateName)
1281 Объявляет — UActorComponent* NewActorComp = TemplateData ? CreateComponentFromTemplateData(TemplateData) : CreateComponentFromTemplate(Template);
1283 Если (!bDeferredFinish)
1285   Вызывает FinishAddComponent(NewActorComp, bManualAttachment, RelativeTransform)
1288 Возвращает NewActorComp
```

<a id="sym-1312211"></a>

## AActor::AddComponentByClass

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 1291 · function

```
UActorComponent * AActor::AddComponentByClass(TSubclassOf<UActorComponent> Class,bool bManualAttachment,const FTransform & RelativeTransform,bool bDeferredFinish)
```

AST · строки 1291–1325

```
1293 Если (Class == nullptr)
1295   Возвращает nullptr
1298 Если (const UWorld* World = GetWorld())
1300   Если (World->bIsTearingDown)
1302     Вызывает UE_LOGF(LogActor, Warning, "AddComponentByClass failed for actor: [%ls] with param Class: [%ls] because we are in the process of tearing down the world" , *GetName() , *GetNameSafe(Class))
1305     Возвращает nullptr
1308 Иначе
1310   Вызывает UE_LOGF(LogActor, Warning, "AddComponentByClass failed for actor: [%ls] with param Class: [%ls] because world == nullptr" , *GetName() , *GetNameSafe(Class))
1313   Возвращает nullptr
1316 Объявляет — UActorComponent* NewActorComp = NewObject<UActorComponent>(this, *Class);
1317 Вызывает PostCreateBlueprintComponent(NewActorComp)
1319 Если (!bDeferredFinish)
1321   Вызывает FinishAddComponent(NewActorComp, bManualAttachment, RelativeTransform)
1324 Возвращает NewActorComp
```

<a id="sym-1312212"></a>

## AActor::FinishAddComponent

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 1327 · function

```
void AActor::FinishAddComponent(UActorComponent * NewActorComp,bool bManualAttachment,const FTransform & RelativeTransform)
```

AST · строки 1327–1374

```
1329 Если (NewActorComp != nullptr)
1331   Объявляет — bool bIsSceneComponent = false;
1334   Вызывает NewActorComp->OnComponentCreated()
1338   Объявляет — USceneComponent* NewSceneComp = Cast<USceneComponent>(NewActorComp);
1339   Если (NewSceneComp != nullptr)
1341     Если (!bManualAttachment)
1343       Если (RootComponent == nullptr)
1345         Записывает в RootComponent значение NewSceneComp
1347       Иначе
1349         Вызывает NewSceneComp->SetupAttachment(RootComponent)
1353     Вызывает NewSceneComp->SetRelativeTransform(RelativeTransform)
1355     Записывает в bIsSceneComponent значение true
1359   Если (NewActorComp->bAutoRegister)
1361     Вызывает NewActorComp->RegisterComponent()
1364   Объявляет — UWorld* World = GetWorld();
1365   Если (!bRunningUserConstructionScript && World && bIsSceneComponent)
1367     Объявляет — UPrimitiveComponent* NewPrimitiveComponent = Cast<UPrimitiveComponent>(NewActorComp);
1368     Если (NewPrimitiveComponent && ACullDistanceVolume::CanBeAffectedByVolumes(NewPrimitiveComponent))
1370       Вызывает World->UpdateCullDistanceVolumes(this, NewPrimitiveComponent)
```

<a id="sym-1312213"></a>

## AActor::CheckComponentInstanceName

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 1376 · function

```
void AActor::CheckComponentInstanceName(const FName InName)
```

AST · строки 1376–1413

```
1379 Если (!InName.IsNone())
1381   Объявляет — UObject* ConflictingObject = FindObjectFast<UObject>(this, InName);
1382   Если (ConflictingObject && ConflictingObject->IsA<UActorComponent>() && CastChecked<UActorComponent>(ConflictingObject)->CreationMethod == EComponentCreationMethod::Instance)
1385     Объявляет — FString ConflictingObjectName = ConflictingObject->GetName();
1386     Объявляет — int32 CharIndex = ConflictingObjectName.Len() - 1;
1387     Цикл с условием — while (CharIndex >= 0 && FChar::IsDigit(ConflictingObjectName[CharIndex]))
1389       Операция — --CharIndex
1392     Если (CharIndex < 0)
1394       Завершает вызов без значения
1397     Объявляет — int32 Counter = 0;
1398     Если (CharIndex < ConflictingObjectName.Len() - 1)
1400       Записывает в Counter значение FCString::Atoi(*ConflictingObjectName.RightChop(CharIndex + 1))
1401       Вызывает ConflictingObjectName.LeftInline(CharIndex + 1, EAllowShrinking::No)
1403     Объявляет — FString NewObjectName;
1404     Тело цикла — do
1406       Записывает в NewObjectName значение ConflictingObjectName + FString::FromInt(++Counter)
1404     Условие продолжения — (FindObjectFast<UObject>(this, *NewObjectName) != nullptr)
1410     Вызывает ConflictingObject->Rename(*NewObjectName, this)
```

<a id="sym-1312214"></a>

## FSetUCSSerializationIndex::Set

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 1420 · function

```
void FSetUCSSerializationIndex::Set(UActorComponent * Component,int32 SerializationIndex)
```

Выполняет присваивание Component->UCSSerializationIndex из SerializationIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1420–1423

```
1422 Записывает в Component->UCSSerializationIndex значение SerializationIndex
```

<a id="sym-1312215"></a>

## AActor::PostCreateBlueprintComponent

Source/Runtime/Engine/Private/ActorConstruction.cpp, строка 1426 · function

```
void AActor::PostCreateBlueprintComponent(UActorComponent * NewActorComp)
```

AST · строки 1426–1455

```
1428 Если (NewActorComp)
1430   Записывает в NewActorComp->CreationMethod значение EComponentCreationMethod::UserConstructionScript
1433   Вызывает BlueprintCreatedComponents.Add(NewActorComp)
1435   Если (bActorIsBeingConstructed)
1437     Объявляет — TMap<const UObject*, int32>& ComponentArchetypeCounts = UCSBlueprintComponentArchetypeCounts.FindOrAdd(this);
1438     Объявляет — int32& Count = ComponentArchetypeCounts.FindOrAdd(NewActorComp->GetArchetype());
1439     Вызывает FSetUCSSerializationIndex::Set(NewActorComp, Count)
1440     Операция — ++Count
1442     Вызывает NewActorComp->SetNetAddressable()
1448   Если (NewActorComp->GetIsReplicated())
1450     Вызывает ReplicatedComponents.AddUnique(NewActorComp)
1452     Вызывает AddComponentForReplication(NewActorComp)
```

<a id="sym-1312216"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogActorDeferredScriptManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1312217"></a>

## FActorDeferredScriptManager::Get

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 22 · function

```
FActorDeferredScriptManager & FActorDeferredScriptManager::Get()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static FActorDeferredScriptManager Singleton;
25 Возвращает Singleton
```

<a id="sym-1312218"></a>

## FActorDeferredScriptManager::Shutdown

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 28 · function

```
void FActorDeferredScriptManager::Shutdown()
```

AST · строки 28–41

```
30 Если (OnAssetChangeDelegateHandle.IsValid())
32   Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().Remove(OnAssetChangeDelegateHandle)
33   Вызывает OnAssetChangeDelegateHandle.Reset()
36 Если (OnWorldCleanupDelegateHandle.IsValid())
38   Вызывает FWorldDelegates::OnWorldCleanup.Remove(OnWorldCleanupDelegateHandle)
39   Вызывает OnWorldCleanupDelegateHandle.Reset()
```

<a id="sym-1312219"></a>

## FActorDeferredScriptManager::FActorDeferredScriptManager

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 43 · function

```
FActorDeferredScriptManager::FActorDeferredScriptManager()
```

AST · строки 43–47

```
44 Инициализирует — : Notification(MakeUnique<FAsyncCompilationNotification>(GetAssetNameFormat()))
46 Записывает в OnWorldCleanupDelegateHandle значение FWorldDelegates::OnWorldCleanup.AddRaw(this, &FActorDeferredScriptManager::OnWorldCleanup)
```

<a id="sym-1312220"></a>

## FActorDeferredScriptManager::GetStaticAssetTypeName

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 49 · function

```
FName FActorDeferredScriptManager::GetStaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "UE-ActorConstructionScripts". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает TEXT("UE-ActorConstructionScripts")
```

<a id="sym-1312221"></a>

## FActorDeferredScriptManager::OnWorldCleanup

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 54 · function

```
void FActorDeferredScriptManager::OnWorldCleanup(class UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

AST · строки 54–83

```
56 Объявляет — int32 RemovedCount = PendingConstructionScriptActors.RemoveAll( [InWorld](TWeakObjectPtr<AActor>& InActor) { AActor* Actor = InActor.Get(); if (Actor == nullptr) { UE_LOGF(LogActorDeferredScriptManager, VeryVerbose, "Removed an actor from deferred construction script because its not valid anymore"); return true; } else if (Actor->GetWorld() == InWorld) { UE_LOGF(LogActorDeferredScriptManager, VeryVerbose, "Removed %ls from deferred construction script because its world is being cleaned up", *InActor->GetPathName()); return true; } return false; } );
76 Если (RemovedCount > 0)
79   Записывает в NumLeftToProcess значение PendingConstructionScriptActors.Num()
81   Вызывает UpdateCompilationNotification()
```

<a id="sym-1312222"></a>

## FActorDeferredScriptManager::OnWorldCleanup::__anon4d04b4020102

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 59 · function

```
FActorDeferredScriptManager::OnWorldCleanup::__anon4d04b4020102(TWeakObjectPtr<AActor>& InActor)
```

Лямбда AST · строки 59–73

```
58 Захват лямбды — [InWorld]
60 Объявляет — AActor* Actor = InActor.Get();
61 Если (Actor == nullptr)
63   Вызывает UE_LOGF(LogActorDeferredScriptManager, VeryVerbose, "Removed an actor from deferred construction script because its not valid anymore")
64   Возвращает true
66 Иначе
66   Если (Actor->GetWorld() == InWorld)
68     Вызывает UE_LOGF(LogActorDeferredScriptManager, VeryVerbose, "Removed %ls from deferred construction script because its world is being cleaned up", *InActor->GetPathName())
69     Возвращает true
72 Возвращает false
```

<a id="sym-1312223"></a>

## FActorDeferredScriptManager::AddActor

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 85 · function

```
void FActorDeferredScriptManager::AddActor(AActor * InActor)
```

AST · строки 85–95

```
87 Вызывает UE_LOGF(LogActorDeferredScriptManager, VeryVerbose, "Adding actor %ls for deferred construction script", *InActor->GetPathName())
89 Вызывает PendingConstructionScriptActors.Add(InActor)
92 Записывает в NumLeftToProcess значение PendingConstructionScriptActors.Num()
94 Вызывает UpdateCompilationNotification()
```

<a id="sym-1312224"></a>

## FActorDeferredScriptManager::GetAssetTypeName

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 97 · function

```
FName FActorDeferredScriptManager::GetAssetTypeName() const
```

Возвращает результат GetStaticAssetTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает GetStaticAssetTypeName()
```

<a id="sym-1312225"></a>

## FActorDeferredScriptManager::GetAssetNameFormat

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 102 · function

```
FTextFormat FActorDeferredScriptManager::GetAssetNameFormat() const
```

AST · строки 102–105

```
104 Возвращает LOCTEXT("ScriptNameFormat", "{0}|plural(one=Construction Script,other=Construction Scripts)")
```

<a id="sym-1312226"></a>

## FActorDeferredScriptManager::GetDependentTypeNames

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 107 · function

```
TArrayView<FName> FActorDeferredScriptManager::GetDependentTypeNames() const
```

AST · строки 107–115

```
109 Объявляет — static FName DependentTypeNames[] = { // Construction scripts needs to wait until static meshes are done prior to running FStaticMeshCompilingManager::GetStaticAssetTypeName() };
114 Возвращает TArrayView<FName>(DependentTypeNames)
```

<a id="sym-1312227"></a>

## FActorDeferredScriptManager::GetNumRemainingAssets

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 117 · function

```
int32 FActorDeferredScriptManager::GetNumRemainingAssets() const
```

Возвращает результат PendingConstructionScriptActors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает PendingConstructionScriptActors.Num()
```

<a id="sym-1312228"></a>

## FActorDeferredScriptManager::OnAssetPostCompile

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 122 · function

```
void FActorDeferredScriptManager::OnAssetPostCompile(const TArray<FAssetCompileData> & CompiledAssets)
```

AST · строки 122–139

```
124 Если (!PendingConstructionScriptActors.IsEmpty())
126   Перебор — for (const FAssetCompileData& CompileData : CompiledAssets)
128     Если (UObject* Object = CompileData.Asset.Get())
130       Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object))
133         Записывает в NumLeftToProcess значение PendingConstructionScriptActors.Num()
134         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1312229"></a>

## FActorDeferredScriptManager::EnsureEventRegistered

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 141 · function

```
void FActorDeferredScriptManager::EnsureEventRegistered()
```

AST · строки 141–147

```
143 Если (!OnAssetChangeDelegateHandle.IsValid())
145   Записывает в OnAssetChangeDelegateHandle значение FAssetCompilingManager::Get().OnAssetPostCompileEvent().AddRaw(this, &FActorDeferredScriptManager::OnAssetPostCompile)
```

<a id="sym-1312230"></a>

## FActorDeferredScriptManager::ProcessAsyncTasks

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 149 · function

```
void FActorDeferredScriptManager::ProcessAsyncTasks(bool bLimitExecutionTime)
```

AST · строки 149–280

```
151 Если (PendingConstructionScriptActors.IsEmpty())
153   Завершает вызов без значения
156 Вызывает EnsureEventRegistered()
158 Объявляет — const bool bIsStaticMeshesCompiling = FStaticMeshCompilingManager::Get().GetNumRemainingMeshes() > 0;
161 Если (NumLeftToProcess == 0 && !bIsStaticMeshesCompiling)
163   Записывает в NumLeftToProcess значение PendingConstructionScriptActors.Num()
166 Если (NumLeftToProcess > 0)
168   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FActorDeferredScriptManager::ProcessAsyncTasks)
171   Объявляет — TMap<ULevel*, bool> LevelToCompilationLeft;
172   Объявляет — auto DoesLevelHaveCompilationLeft = [&LevelToCompilationLeft](ULevel* Level) { TRACE_CPUPROFILER_EVENT_SCOPE(DoesLevelHaveCompilationLeft); if (bool* bLevelHasCompilationLeft = LevelToCompilationLeft.Find(Level)) { return *bLevelHasCompilationLeft; } bool bLevelHasCompilationLeft = Level->HasStaticMeshCompilationPending(); LevelToCompilationLeft.Add(Level, bLevelHasCompilationLeft); return bLevelHasCompilationLeft; };
187   Объявляет — double TickStartTime = FPlatformTime::Seconds();
188   Объявляет — const double MaxSecondsPerFrame = 0.016;
192   Объявляет — TGuardValueAccessors<bool> IsEditorLoadingPackageGuard(UE::GetIsEditorLoadingPackage, UE::SetIsEditorLoadingPackage, true);
194   Объявляет — int32 CurrentIndex = NextIndexToProcess;
195   Объявляет — UPackage* EnteredPackage = nullptr;
196   Объявляет — FAssetCompilingManager::FPackageScopeEvent& OnPackageScopeEvent = FAssetCompilingManager::Get().OnPackageScopeEvent();
198   Вызывает UE_LOGF(LogActorDeferredScriptManager, VeryVerbose, "Starting to process at index %d", CurrentIndex)
200   Записывает в NextIndexToProcess значение 0
201   Записывает в NumLeftToProcess значение FMath::Min(NumLeftToProcess, PendingConstructionScriptActors.Num())
204   Цикл — for (; NumLeftToProcess > 0; --NumLeftToProcess, ++CurrentIndex)
207     Объявляет — const int32 CircularIndex = CurrentIndex % PendingConstructionScriptActors.Num();
209     Объявляет — const bool bHasTimeLeft = bLimitExecutionTime ? ((FPlatformTime::Seconds() - TickStartTime) < MaxSecondsPerFrame) : true;
210     Если (!bHasTimeLeft)
213       Вызывает UE_LOGF(LogActorDeferredScriptManager, VeryVerbose, "No time left, will continue at index %d", CircularIndex)
214       Записывает в NextIndexToProcess значение CircularIndex
215       Выходит из ближайшего цикла или switch — break;
218     Если (AActor* Actor = PendingConstructionScriptActors[CircularIndex].Get(); Actor && Actor->GetWorld())
220       Вызывает UE_LOGF(LogActorDeferredScriptManager, VeryVerbose, "Processing index %d (%ls)", CircularIndex, *Actor->GetPathName())
223       Если (bIsStaticMeshesCompiling)
225         Если (ULevel* Level = Actor->GetLevel())
227           Если (DoesLevelHaveCompilationLeft(Level))
230             Вызывает UE_LOGF(LogActorDeferredScriptManager, VeryVerbose, "Skipping index %d (%ls) because it's level outer still has static meshes compilation pending", CircularIndex, *Actor->GetPathName())
231             Переходит к следующей итерации — continue;
237       Вызывает UE_LOGF(LogActorDeferredScriptManager, VeryVerbose, "Rerunning construction script for index %d (%ls)", CircularIndex, *Actor->GetPathName())
239       Объявляет — UPackage* Package = Actor->GetPackage();
240       Если (Package != EnteredPackage)
242         Если (EnteredPackage)
244           Вызывает OnPackageScopeEvent.Broadcast(EnteredPackage, false /* bEnter */)
246         Записывает в EnteredPackage значение Package
247         Если (EnteredPackage)
249           Вызывает OnPackageScopeEvent.Broadcast(EnteredPackage, true /* bEnter */)
254       Вызывает FGuardValue_Bitfield(Actor->bActorInitialized, false)
255       Вызывает Actor->RerunConstructionScripts()
257     Иначе
259       Вызывает UE_LOGF(LogActorDeferredScriptManager, VeryVerbose, "Removing index %d because its actor is not valid anymore", CircularIndex)
263     Объявляет — const EAllowShrinking AllowShrinking = (PendingConstructionScriptActors.Num() == 1) ? EAllowShrinking::Yes : EAllowShrinking::No;
264     Вызывает UE_LOGF(LogActorDeferredScriptManager, VeryVerbose, "Removing index %d", CircularIndex)
265     Вызывает PendingConstructionScriptActors.RemoveAtSwap(CircularIndex, 1, AllowShrinking)
266     Операция — CurrentIndex--
268     Если (PendingConstructionScriptActors.IsEmpty())
270       Вызывает UE_LOGF(LogActorDeferredScriptManager, VeryVerbose, "Finished processing construction scripts")
273   Если (EnteredPackage)
275     Вызывает OnPackageScopeEvent.Broadcast(EnteredPackage, false /* bEnter */)
279 Вызывает UpdateCompilationNotification()
```

<a id="sym-1312231"></a>

## FActorDeferredScriptManager::ProcessAsyncTasks::__anon4d04b4020202

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 174 · function

```
FActorDeferredScriptManager::ProcessAsyncTasks::__anon4d04b4020202(ULevel* Level)
```

Лямбда AST · строки 174–185

```
173 Захват лямбды — [&LevelToCompilationLeft]
175 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DoesLevelHaveCompilationLeft)
177 Если (bool* bLevelHasCompilationLeft = LevelToCompilationLeft.Find(Level))
179   Возвращает *bLevelHasCompilationLeft
182 Объявляет — bool bLevelHasCompilationLeft = Level->HasStaticMeshCompilationPending();
183 Вызывает LevelToCompilationLeft.Add(Level, bLevelHasCompilationLeft)
184 Возвращает bLevelHasCompilationLeft
```

<a id="sym-1312232"></a>

## FActorDeferredScriptManager::UpdateCompilationNotification

Source/Runtime/Engine/Private/ActorDeferredScriptManager.cpp, строка 283 · function

```
void FActorDeferredScriptManager::UpdateCompilationNotification()
```

AST · строки 283–287

```
285 Вызывает TRACE_COUNTER_SET(QueuedConstructionScripts, GetNumRemainingAssets())
286 Вызывает Notification->Update(GetNumRemainingAssets())
```

<a id="sym-1312233"></a>

## AActor::PreEditChange

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 59 · function

```
void AActor::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 59–81

```
61 Вызывает Super::PreEditChange(PropertyThatWillChange)
63 Объявляет — FObjectProperty* ObjProp = CastField<FObjectProperty>(PropertyThatWillChange);
64 Объявляет — UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(GetClass());
65 Если ( BPGC != nullptr && ObjProp != nullptr )
67   Вызывает BPGC->UnbindDynamicDelegatesForProperty(this, ObjProp)
71 Если ((GEditor && GEditor->bIsSimulatingInEditor) || ReregisterComponentsWhenModified())
73   Вызывает UnregisterAllComponents()
76 Вызывает PreEditChangeDataLayers.Reset()
77 Если (PropertyThatWillChange != nullptr && PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(AActor, DataLayerAssets))
79   Записывает в PreEditChangeDataLayers значение DataLayerAssets
```

<a id="sym-1312234"></a>

## AActor::CanEditChangeComponent

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 83 · function

```
bool AActor::CanEditChangeComponent(const UActorComponent * Component,const FProperty * InProperty) const
```

AST · строки 83–92

```
86 Если (IsInLevelInstance() && !IsInAnyEditLevelInstance())
88   Возвращает false
91 Возвращает true
```

<a id="sym-1312235"></a>

## AActor::CanEditChange

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 94 · function

```
bool AActor::CanEditChange(const FProperty * PropertyThatWillChange) const
```

AST · строки 94–148

```
96 Если ((PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(AActor, Layers)) || (PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(AActor, ActorGuid)))
99   Возвращает false
102 Объявляет — const bool bIsSpatiallyLoadedProperty = PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(AActor, bIsSpatiallyLoaded);
103 Объявляет — const bool bIsRuntimeGridProperty = PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(AActor, RuntimeGrid);
104 Объявляет — const bool bIsDataLayersProperty = PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(AActor, DataLayerAssets);
105 Объявляет — const bool bIsHLODLayerProperty = PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(AActor, HLODLayer);
107 Если (bIsSpatiallyLoadedProperty || bIsRuntimeGridProperty || bIsDataLayersProperty || bIsHLODLayerProperty)
109   Если (!IsTemplate())
111     Объявляет — UWorld* OwningWorld = GetWorld();
112     Объявляет — UWorld* OuterWorld = GetTypedOuter<UWorld>();
113     Объявляет — UWorldPartition* OwningWorldPartition = OwningWorld ? OwningWorld->GetWorldPartition() : nullptr;
114     Объявляет — UWorldPartition* OuterWorldPartition = OuterWorld ? OuterWorld->GetWorldPartition() : nullptr;
116     Если (!bIsSpatiallyLoadedProperty && (!OwningWorldPartition || !OuterWorldPartition))
118       Возвращает false
121     Если (GetAttachParentActor())
123       Если (bIsSpatiallyLoadedProperty || bIsRuntimeGridProperty)
125         Возвращает false
131 Если (bIsSpatiallyLoadedProperty && !CanChangeIsSpatiallyLoadedFlag())
133   Возвращает false
136 Если (bIsDataLayersProperty && (!SupportsDataLayerType(UDataLayerInstanceWithAsset::StaticClass()) || !IsUserManaged() || GetAttachParentActor()))
138   Возвращает false
142 Если (IsInLevelInstance() && !IsInAnyEditLevelInstance())
144   Возвращает false
147 Возвращает Super::CanEditChange(PropertyThatWillChange)
```

<a id="sym-1312236"></a>

## AActor::PostEditChangeProperty

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 150 · function

```
void AActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 150–265

```
152 Объявляет — static const FName Name_ActorLabel = GET_MEMBER_NAME_CHECKED(AActor, ActorLabel);
153 Объявляет — static const FName Name_RelativeLocation = USceneComponent::GetRelativeLocationPropertyName();
154 Объявляет — static const FName Name_RelativeRotation = USceneComponent::GetRelativeRotationPropertyName();
155 Объявляет — static const FName Name_RelativeScale3D = USceneComponent::GetRelativeScale3DPropertyName();
156 Объявляет — static const FName Name_MigratingAsset = GET_MEMBER_NAME_CHECKED(AActor, bMigratingAsset);
158 Объявляет — FProperty* MemberPropertyThatChanged = PropertyChangedEvent.MemberProperty;
159 Объявляет — const FName MemberPropertyName = MemberPropertyThatChanged != NULL ? MemberPropertyThatChanged->GetFName() : NAME_None;
161 Если (IsPropertyChangedAffectingDataLayers(PropertyChangedEvent))
163   Вызывает FixupDataLayers(/*bRevertChangesOnLockedDataLayer*/true)
166 Объявляет — const bool bTransformationChanged = (MemberPropertyName == Name_RelativeLocation || MemberPropertyName == Name_RelativeRotation || MemberPropertyName == Name_RelativeScale3D);
170 Объявляет — const bool bReregisterComponents = (MemberPropertyName != Name_ActorLabel) && (((GEditor && GEditor->bIsSimulatingInEditor && GetWorld() != nullptr) || ReregisterComponentsWhenModified()));
172 Если (bReregisterComponents)
177   Если (CurrentTransactionAnnotation.IsValid())
179     Вызывает UnregisterAllComponents()
181     Объявляет — TInlineComponentArray<UActorComponent*> Components;
182     Вызывает GetComponents(Components)
184     Вызывает Components.Sort([](UActorComponent& A, UActorComponent& B) { if (&B == B.GetOwner()->GetRootComponent()) { return false; } if (USceneComponent* ASC = Cast<USceneComponent>(&A)) { if (ASC->GetAttachParent() == &B) { return false; } } return true; })
200     Объявляет — bool bRequiresReregister = false;
201     Перебор — for (UActorComponent* Component : Components)
203       Если (Component->CreationMethod == EComponentCreationMethod::Native)
205         Вызывает Component->RegisterComponent()
207       Иначе
207         Если (Component->CreationMethod == EComponentCreationMethod::Instance)
209           Объявляет — USceneComponent* SC = Cast<USceneComponent>(Component);
210           Если (SC == nullptr || SC == RootComponent || (SC->GetAttachParent() && SC->GetAttachParent()->IsRegistered()))
212             Вызывает Component->RegisterComponent()
214           Иначе
216             Записывает в bRequiresReregister значение true
219         Иначе
221           Записывает в bRequiresReregister значение true
225     Вызывает RerunConstructionScripts()
227     Если (bRequiresReregister)
229       Вызывает ReregisterAllComponents()
231     Иначе
233       Записывает в bHasRegisteredAllComponents значение true
234       Вызывает PostRegisterAllComponents()
237   Иначе
239     Вызывает UnregisterAllComponents()
240     Вызывает RerunConstructionScripts()
241     Вызывает ReregisterAllComponents()
246 Если (bTransformationChanged)
248   Вызывает GEngine->BroadcastOnActorMoved( this )
251 Если (MemberPropertyName == Name_MigratingAsset)
253   Если (bMigratingAsset)
255     Вызывает SetFlags(RF_MigratingAsset)
257   Иначе
259     Вызывает ClearFlags(RF_MigratingAsset)
263 Вызывает FEditorSupportDelegates::UpdateUI.Broadcast()
264 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1312237"></a>

## AActor::PostEditChangeProperty::__anon966386980102

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 185 · function

```
AActor::PostEditChangeProperty::__anon966386980102(UActorComponent& A, UActorComponent& B)
```

Лямбда AST · строки 185–198

```
184 Захват лямбды — []
186 Если (&B == B.GetOwner()->GetRootComponent())
188   Возвращает false
190 Если (USceneComponent* ASC = Cast<USceneComponent>(&A))
192   Если (ASC->GetAttachParent() == &B)
194     Возвращает false
197 Возвращает true
```

<a id="sym-1312238"></a>

## AActor::PostEditMove

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 267 · function

```
void AActor::PostEditMove(bool bFinished)
```

AST · строки 267–331

```
269 Если ( ReregisterComponentsWhenModified() && !FLevelUtils::IsMovingLevel())
271   Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(GetClass()->ClassGeneratedBy);
272   Если (bFinished || bRunConstructionScriptOnDrag || (Blueprint && Blueprint->bRunConstructionScriptOnDrag))
278     Объявляет — TInlineComponentArray<UActorComponent*> ActorComponents;
279     Вызывает GetComponents(ActorComponents)
280     Объявляет — FStaticMeshComponentBulkReregisterContext ReregisterContext(GetWorld()->Scene, MakeArrayView(ActorComponents.GetData(), ActorComponents.Num()));
282     Объявляет — TArray<const UBlueprintGeneratedClass*> ParentBPClassStack;
283     Вызывает UBlueprintGeneratedClass::GetGeneratedClassesHierarchy(GetClass(), ParentBPClassStack)
284     Перебор — for (const UBlueprintGeneratedClass* BPClass : ParentBPClassStack)
286       Если (BPClass->SimpleConstructionScript)
288         Объявляет — USimpleConstructionScript* SCS = BPClass->SimpleConstructionScript;
289         Вызывает ReregisterContext.AddSimpleConstructionScript(SCS)
293     Объявляет — FNavigationLockContext NavLock(GetWorld(), ENavigationLockReason::AllowUnregister);
294     Вызывает RerunConstructionScripts()
297     Вызывает ReregisterContext.SanitizeMeshComponents()
301 Если (!FLevelUtils::IsMovingLevel())
303   Вызывает GEngine->BroadcastOnActorMoving(this)
306 Если ( bFinished )
308   Объявляет — UWorld* World = GetWorld();
310   Вызывает World->UpdateCullDistanceVolumes(this)
311   Записывает в World->bAreConstraintsDirty значение true
313   Вызывает FEditorSupportDelegates::RefreshPropertyWindows.Broadcast()
316   Вызывает GEngine->BroadcastOnActorMoved( this )
318   Вызывает FEditorSupportDelegates::UpdateUI.Broadcast()
322 Если (RootComponent != NULL && !RootComponent->IsCreatedByConstructionScript())
324   Вызывает RootComponent->PostEditComponentMove(bFinished)
327 Если (bFinished)
329   Вызывает FNavigationSystem::OnPostEditActorMove(*this)
```

<a id="sym-1312239"></a>

## AActor::ReregisterComponentsWhenModified

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 333 · function

```
bool AActor::ReregisterComponentsWhenModified() const
```

AST · строки 333–342

```
336 Если (const AActor* ParentActor = GetParentActor())
338   Возвращает ParentActor->ReregisterComponentsWhenModified()
341 Возвращает !bActorIsBeingConstructed && !IsTemplate() && !GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor) && GetWorld() != nullptr
```

<a id="sym-1312240"></a>

## AActor::DebugShowComponentHierarchy

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 344 · function

```
void AActor::DebugShowComponentHierarchy(const TCHAR * Info,bool bShowPosition)
```

AST · строки 344–369

```
346 Объявляет — TArray<AActor*> ParentedActors;
347 Вызывает GetAttachedActors( ParentedActors )
348 Если ( Info )
350   Вызывает UE_LOGF( LogActor, Warning, "--%ls--", Info )
352 Иначе
354   Вызывает UE_LOGF( LogActor, Warning, "--------------------------------------------------" )
356 Вызывает UE_LOGF( LogActor, Warning, "--------------------------------------------------" )
357 Вызывает UE_LOGF( LogActor, Warning, "Actor [%p] (%ls)", this, *GetFName().ToString() )
358 Объявляет — USceneComponent* SceneComp = GetRootComponent();
359 Если ( SceneComp )
361   Объявляет — int32 NestLevel = 0;
362   Вызывает DebugShowOneComponentHierarchy( SceneComp, NestLevel, bShowPosition )
364 Иначе
366   Вызывает UE_LOGF( LogActor, Warning, "Actor has no root." )
368 Вызывает UE_LOGF( LogActor, Warning, "--------------------------------------------------" )
```

<a id="sym-1312241"></a>

## AActor::DebugShowOneComponentHierarchy

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 371 · function

```
void AActor::DebugShowOneComponentHierarchy(USceneComponent * SceneComp,int32 & NestLevel,bool bShowPosition)
```

AST · строки 371–429

```
373 Объявляет — FString Nest;
374 Цикл — for (int32 iNest = 0; iNest < NestLevel ; iNest++)
376   Записывает в Nest значение Nest + "---->"
378 Операция — NestLevel++
379 Объявляет — FString PosString;
380 Если ( bShowPosition )
382   Объявляет — FVector Posn = SceneComp->GetComponentTransform().GetLocation();
384   Записывает в PosString значение FString::Printf( TEXT("{R:%f- W:%f}"), SceneComp->GetRelativeLocation().Z, Posn.Z )
386 Иначе
388   Записывает в PosString значение ""
390 Объявляет — AActor* OwnerActor = SceneComp->GetOwner();
391 Если ( OwnerActor )
393   Вызывает UE_LOGF(LogActor, Warning, "%lsSceneComp [%p] (%ls) Owned by %ls %ls", *Nest, SceneComp, *SceneComp->GetFName().ToString(), *OwnerActor->GetFName().ToString(), *PosString )
395 Иначе
397   Вызывает UE_LOGF(LogActor, Warning, "%lsSceneComp [%p] (%ls) No Owner", *Nest, SceneComp, *SceneComp->GetFName().ToString() )
399 Если ( SceneComp->GetAttachParent())
401   Если ( bShowPosition )
403     Объявляет — FVector Posn = SceneComp->GetComponentTransform().GetLocation();
405     Записывает в PosString значение FString::Printf( TEXT("{R:%f- W:%f}"), SceneComp->GetRelativeLocation().Z, Posn.Z )
407   Иначе
409     Записывает в PosString значение ""
411   Вызывает UE_LOGF(LogActor, Warning, "%lsAttachParent [%p] (%ls) %ls", *Nest, SceneComp->GetAttachParent(), *SceneComp->GetAttachParent()->GetFName().ToString(), *PosString )
413 Иначе
415   Вызывает UE_LOGF(LogActor, Warning, "%ls[NO PARENT]", *Nest )
418 Если ( SceneComp->GetAttachChildren().Num() != 0 )
420   Перебор — for (USceneComponent* EachSceneComp : SceneComp->GetAttachChildren())
422     Вызывает DebugShowOneComponentHierarchy(EachSceneComp,NestLevel, bShowPosition )
425 Иначе
427   Вызывает UE_LOGF(LogActor, Warning, "%ls[NO CHILDREN]", *Nest )
```

<a id="sym-1312242"></a>

## FActorTransactionAnnotation::FDiffableComponentInfo::FDiffableComponentInfo

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 431 · function

```
FActorTransactionAnnotation::FDiffableComponentInfo::FDiffableComponentInfo(const UActorComponent * Component)
```

Границы Ctags · строки 431–435

```
434 Пустое тело функции.
```

<a id="sym-1312243"></a>

## FActorTransactionAnnotation::Create

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 437 · function

```
TSharedRef<FActorTransactionAnnotation> FActorTransactionAnnotation::Create()
```

AST · строки 437–440

```
439 Возвращает MakeShareable(new FActorTransactionAnnotation())
```

<a id="sym-1312244"></a>

## FActorTransactionAnnotation::Create

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 442 · function

```
TSharedRef<FActorTransactionAnnotation> FActorTransactionAnnotation::Create(const AActor * InActor,const bool InCacheRootComponentData)
```

AST · строки 442–445

```
444 Возвращает MakeShareable(new FActorTransactionAnnotation(InActor, FComponentInstanceDataCache(InActor), InCacheRootComponentData))
```

<a id="sym-1312245"></a>

## FActorTransactionAnnotation::CreateIfRequired

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 447 · function

```
TSharedPtr<FActorTransactionAnnotation> FActorTransactionAnnotation::CreateIfRequired(const AActor * InActor,const bool InCacheRootComponentData)
```

AST · строки 447–461

```
450 Объявляет — FComponentInstanceDataCache TempComponentInstanceData(InActor);
451 Если (!TempComponentInstanceData.HasInstanceData())
453   Объявляет — USceneComponent* ActorRootComponent = InActor->GetRootComponent();
454   Если (!InCacheRootComponentData || !ActorRootComponent || !ActorRootComponent->IsCreatedByConstructionScript())
456     Возвращает nullptr
460 Возвращает MakeShareable(new FActorTransactionAnnotation(InActor, MoveTemp(TempComponentInstanceData), InCacheRootComponentData))
```

<a id="sym-1312246"></a>

## FActorTransactionAnnotation::FActorTransactionAnnotation

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 463 · function

```
FActorTransactionAnnotation::FActorTransactionAnnotation()
```

Выполняет присваивание ActorTransactionAnnotationData.bRootComponentDataCached из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 463–466

```
465 Записывает в ActorTransactionAnnotationData.bRootComponentDataCached значение false
```

<a id="sym-1312247"></a>

## FActorTransactionAnnotation::FActorTransactionAnnotation

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 468 · function

```
FActorTransactionAnnotation::FActorTransactionAnnotation(const AActor * InActor,FComponentInstanceDataCache && InComponentInstanceData,const bool InCacheRootComponentData)
```

AST · строки 468–525

```
470 Записывает в ActorTransactionAnnotationData.ComponentInstanceData значение MoveTemp(InComponentInstanceData)
471 Записывает в ActorTransactionAnnotationData.Actor значение InActor
473 Объявляет — USceneComponent* ActorRootComponent = InActor->GetRootComponent();
474 Если (InCacheRootComponentData && ActorRootComponent && ActorRootComponent->IsCreatedByConstructionScript())
476   Записывает в ActorTransactionAnnotationData.bRootComponentDataCached значение true
477   Объявляет — FActorRootComponentReconstructionData& RootComponentData = ActorTransactionAnnotationData.RootComponentData;
478   Записывает в RootComponentData.Transform значение ActorRootComponent->GetComponentTransform()
479   Вызывает RootComponentData.Transform.SetTranslation(ActorRootComponent->GetComponentLocation())
480   Записывает в RootComponentData.TransformRotationCache значение ActorRootComponent->GetRelativeRotationCache()
482   Если (ActorRootComponent->GetAttachParent())
484     Записывает в RootComponentData.AttachedParentInfo.Actor значение ActorRootComponent->GetAttachParent()->GetOwner()
485     Записывает в RootComponentData.AttachedParentInfo.AttachParent значение ActorRootComponent->GetAttachParent()
486     Записывает в RootComponentData.AttachedParentInfo.AttachParentName значение ActorRootComponent->GetAttachParent()->GetFName()
487     Записывает в RootComponentData.AttachedParentInfo.SocketName значение ActorRootComponent->GetAttachSocketName()
488     Записывает в RootComponentData.AttachedParentInfo.RelativeTransform значение ActorRootComponent->GetRelativeTransform()
491   Перебор — for (USceneComponent* AttachChild : ActorRootComponent->GetAttachChildren())
493     Объявляет — AActor* ChildOwner = (AttachChild ? AttachChild->GetOwner() : NULL);
494     Если (ChildOwner && ChildOwner != InActor)
497       Объявляет — FActorRootComponentReconstructionData::FAttachedActorInfo Info;
498       Записывает в Info.Actor значение ChildOwner
499       Записывает в Info.SocketName значение AttachChild->GetAttachSocketName()
500       Записывает в Info.RelativeTransform значение AttachChild->GetRelativeTransform()
501       Вызывает RootComponentData.AttachedToInfo.Add(Info)
505 Иначе
507   Записывает в ActorTransactionAnnotationData.bRootComponentDataCached значение false
511 Если (GUndo || GIsTransacting)
513   Объявляет — TInlineComponentArray<UActorComponent*> Components;
514   Вызывает FComponentInstanceDataCache::GetComponentHierarchy(InActor, Components)
516   Объявляет — const bool bIsChildActor = InActor->IsChildActor();
517   Перебор — for (UActorComponent* Component : Components)
519     Если (Component && (bIsChildActor || Component->IsCreatedByConstructionScript()))
521       Вызывает DiffableComponentInfos.Emplace(Component)
```

<a id="sym-1312248"></a>

## FActorTransactionAnnotation::AddReferencedObjects

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 527 · function

```
void FActorTransactionAnnotation::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление ActorTransactionAnnotationData.ComponentInstanceData.AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 527–530

```
529 Вызывает ActorTransactionAnnotationData.ComponentInstanceData.AddReferencedObjects(Collector)
```

<a id="sym-1312249"></a>

## FActorTransactionAnnotation::Serialize

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 532 · function

```
void FActorTransactionAnnotation::Serialize(FArchive & Ar)
```

AST · строки 532–535

```
534 Операция — Ar << ActorTransactionAnnotationData
```

<a id="sym-1312250"></a>

## FActorTransactionAnnotation::ComputeAdditionalObjectChanges

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 537 · function

```
void FActorTransactionAnnotation::ComputeAdditionalObjectChanges(const ITransactionObjectAnnotation * OriginalAnnotation,TMap<UObject *,FTransactionObjectChange> & OutAdditionalObjectChanges)
```

AST · строки 537–685

```
539 Объявляет — const FActorTransactionAnnotation* OriginalActorAnnotation = static_cast<const FActorTransactionAnnotation*>(OriginalAnnotation);
541 Операция — struct FDiffableComponentPair { UActorComponent* CurrentComponent = nullptr; const UE::Transaction::FDiffableObject* OldDiffableComponent = nullptr; const UE::Transaction::FDiffableObject* NewDiffableComponent = nullptr; }
548 Объявляет — TArray<FDiffableComponentPair, TInlineAllocator<NumInlinedActorComponents>> DiffableComponentPairs;
549 Если (const AActor* Actor = ActorTransactionAnnotationData.Actor.Get(/*bEvenIfPendingKill*/true))
551   Объявляет — TInlineComponentArray<UActorComponent*> Components;
552   Вызывает FComponentInstanceDataCache::GetComponentHierarchy(Actor, Components)
554   Если (Components.Num() > 0)
557     Объявляет — TBitArray<> OriginalDiffableComponentInfosToConsider(true, OriginalActorAnnotation ? OriginalActorAnnotation->DiffableComponentInfos.Num() : 0);
558     Объявляет — TBitArray<> DiffableComponentInfosToConsider(true, DiffableComponentInfos.Num());
560     Объявляет — const bool bIsChildActor = Actor->IsChildActor();
561     Вызывает DiffableComponentPairs.Reserve(Components.Num())
562     Перебор — for (UActorComponent* Component : Components)
564       Если (Component && (bIsChildActor || Component->IsCreatedByConstructionScript()))
566         Объявляет — auto FindDiffableComponent = [Component](const TArray<FDiffableComponentInfo>& DiffableComponentInfosToSearch, TBitArray<>& DiffableComponentInfosBitset) -> const UE::Transaction::FDiffableObject* { const UObject* ComponentTemplate = Component->GetArchetype(); for (TConstSetBitIterator<> BitsetIt(DiffableComponentInfosBitset); BitsetIt; ++BitsetIt) { const FDiffableComponentInfo& PotentialDiffableComponentInfo = DiffableComponentInfosToSearch[BitsetIt.GetIndex()]; if (PotentialDiffableComponentInfo.ComponentSourceInfo.MatchesComponent(Component, ComponentTemplate)) { DiffableComponentInfosBitset[BitsetIt.GetIndex()] = false; return &PotentialDiffableComponentInfo.DiffableComponent; } } return nullptr; };
581         Объявляет — FDiffableComponentPair& DiffableComponentPair = DiffableComponentPairs.AddDefaulted_GetRef();
582         Записывает в DiffableComponentPair.CurrentComponent значение Component
583         Записывает в DiffableComponentPair.OldDiffableComponent значение OriginalActorAnnotation ? FindDiffableComponent(OriginalActorAnnotation->DiffableComponentInfos, OriginalDiffableComponentInfosToConsider) : nullptr
584         Записывает в DiffableComponentPair.NewDiffableComponent значение FindDiffableComponent(DiffableComponentInfos, DiffableComponentInfosToConsider)
590 Если (DiffableComponentPairs.Num() > 0)
592   Объявляет — UE::Transaction::DiffUtil::FDiffableObjectArchetypeCache ArchetypeCache;
594   Объявляет — auto ComputeAdditionalObjectChange = [&OutAdditionalObjectChanges, &ArchetypeCache](const UE::Transaction::FDiffableObject& OldDiffableComponent, const UE::Transaction::FDiffableObject& NewDiffableComponent, UActorComponent* CurrentComponent) { UE::Transaction::DiffUtil::FGenerateObjectDiffOptions DiffOptions; DiffOptions.ArchetypeOptions.ObjectSerializationMode = UE::Transaction::DiffUtil::EGetDiffableObjectMode::SerializeProperties; { TSet<const FProperty*> PropertiesToSkip; if (!ActorEditorSettings::bIncludeSCSModifiedPropertiesInDiff) { // Skip properties modified during construction when calculating the diff CurrentComponent->GetUCSModifiedProperties(PropertiesToSkip); // If this is the owning Actor's root scene component, always include relative transform properties as GetUCSModifiedProperties incorrectly considers them modified (due to changing during placement) if (CurrentComponent->IsA<USceneComponent>()) { const AActor* ComponentOwner = CurrentComponent->GetOwner(); if (ComponentOwner && ComponentOwner->GetRootComponent() == CurrentComponent) { PropertiesToSkip.Remove(FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeLocationPropertyName())); PropertiesToSkip.Remove(FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeRotationPropertyName())); PropertiesToSkip.Remove(FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeScale3DPropertyName())); } } } // Always skip the construction information for managed components, as this is managed by the construction script if (CurrentComponent->CreationMethod != EComponentCreationMethod::Instance) { static const FName NAME_CreationMethod = "CreationMethod"; static const FName NAME_UCSSerializationIndex = "UCSSerializationIndex"; PropertiesToSkip.Add(FindFProperty<FProperty>(UActorComponent::StaticClass(), NAME_CreationMethod)); PropertiesToSkip.Add(FindFProperty<FProperty>(UActorComponent::StaticClass(), NAME_UCSSerializationIndex)); } DiffOptions.ShouldSkipProperty = [CurrentComponent, PropertiesToSkip = MoveTemp(PropertiesToSkip)](FName PropertyName) -> bool { if (const FProperty* Property = FindFProperty<FProperty>(CurrentComponent->GetClass(), PropertyName)) { return Property->IsA<FMulticastDelegateProperty>() || PropertiesToSkip.Contains(Property); } return false; }; } FTransactionObjectDeltaChange ComponentDeltaChange = UE::Transaction::DiffUtil::GenerateObjectDiff(OldDiffableComponent, NewDiffableComponent, DiffOptions, &ArchetypeCache); if (ComponentDeltaChange.HasChanged()) { if (FTransactionObjectChange* ExistingComponentChange = OutAdditionalObjectChanges.Find(CurrentComponent)) { ExistingComponentChange->DeltaChange.Merge(ComponentDeltaChange); } else { OutAdditionalObjectChanges.Add(CurrentComponent, FTransactionObjectChange{ OldDiffableComponent.ObjectInfo, OldDiffableComponent.ObjectFlags, MoveTemp(ComponentDeltaChange) }); } } };
654   Перебор — for (const FDiffableComponentPair& DiffableComponentPair : DiffableComponentPairs)
656     Вызывает check(DiffableComponentPair.CurrentComponent)
658     Если (DiffableComponentPair.OldDiffableComponent && DiffableComponentPair.NewDiffableComponent)
661       Вызывает ComputeAdditionalObjectChange(*DiffableComponentPair.OldDiffableComponent, *DiffableComponentPair.NewDiffableComponent, DiffableComponentPair.CurrentComponent)
663     Иначе
663       Если (DiffableComponentPair.OldDiffableComponent && !DiffableComponentPair.NewDiffableComponent)
666         Объявляет — UE::Transaction::FDiffableObject FakeDiffableComponent;
667         Вызывает FakeDiffableComponent.SetObject(DiffableComponentPair.CurrentComponent)
668         Записывает в FakeDiffableComponent.ObjectInfo.bIsPendingKill значение true
670         Вызывает ComputeAdditionalObjectChange(*DiffableComponentPair.OldDiffableComponent, FakeDiffableComponent, DiffableComponentPair.CurrentComponent)
672       Иначе
672         Если (DiffableComponentPair.NewDiffableComponent)
674           Вызывает check(!DiffableComponentPair.OldDiffableComponent)
677           Объявляет — UE::Transaction::FDiffableObject FakeDiffableComponent;
678           Вызывает FakeDiffableComponent.SetObject(DiffableComponentPair.CurrentComponent)
679           Записывает в FakeDiffableComponent.ObjectInfo.bIsPendingKill значение true
681           Вызывает ComputeAdditionalObjectChange(FakeDiffableComponent, *DiffableComponentPair.NewDiffableComponent, DiffableComponentPair.CurrentComponent)
```

<a id="sym-1312251"></a>

## FActorTransactionAnnotation::ComputeAdditionalObjectChanges::__anon966386980202

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 567 · function

```
const UE::Transaction::FDiffableObject * FActorTransactionAnnotation::ComputeAdditionalObjectChanges::__anon966386980202(const TArray<FDiffableComponentInfo>& DiffableComponentInfosToSearch, TBitArray<>& DiffableComponentInfosBitset)
```

Лямбда AST · строки 567–579

```
566 Захват лямбды — [Component]
568 Объявляет — const UObject* ComponentTemplate = Component->GetArchetype();
569 Цикл — for (TConstSetBitIterator<> BitsetIt(DiffableComponentInfosBitset); BitsetIt; ++BitsetIt)
571   Объявляет — const FDiffableComponentInfo& PotentialDiffableComponentInfo = DiffableComponentInfosToSearch[BitsetIt.GetIndex()];
572   Если (PotentialDiffableComponentInfo.ComponentSourceInfo.MatchesComponent(Component, ComponentTemplate))
574     Записывает в DiffableComponentInfosBitset[BitsetIt.GetIndex()] значение false
575     Возвращает &PotentialDiffableComponentInfo.DiffableComponent
578 Возвращает nullptr
```

<a id="sym-1312252"></a>

## FActorTransactionAnnotation::ComputeAdditionalObjectChanges::__anon966386980302

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 595 · function

```
FActorTransactionAnnotation::ComputeAdditionalObjectChanges::__anon966386980302(const UE::Transaction::FDiffableObject& OldDiffableComponent, const UE::Transaction::FDiffableObject& NewDiffableComponent, UActorComponent* CurrentComponent)
```

Лямбда AST · строки 595–652

```
594 Захват лямбды — [&OutAdditionalObjectChanges, &ArchetypeCache]
596 Объявляет — UE::Transaction::DiffUtil::FGenerateObjectDiffOptions DiffOptions;
597 Записывает в DiffOptions.ArchetypeOptions.ObjectSerializationMode значение UE::Transaction::DiffUtil::EGetDiffableObjectMode::SerializeProperties
599 Объявляет — TSet<const FProperty*> PropertiesToSkip;
601 Если (!ActorEditorSettings::bIncludeSCSModifiedPropertiesInDiff)
604   Вызывает CurrentComponent->GetUCSModifiedProperties(PropertiesToSkip)
607   Если (CurrentComponent->IsA<USceneComponent>())
609     Объявляет — const AActor* ComponentOwner = CurrentComponent->GetOwner();
610     Если (ComponentOwner && ComponentOwner->GetRootComponent() == CurrentComponent)
612       Вызывает PropertiesToSkip.Remove(FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeLocationPropertyName()))
613       Вызывает PropertiesToSkip.Remove(FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeRotationPropertyName()))
614       Вызывает PropertiesToSkip.Remove(FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeScale3DPropertyName()))
620 Если (CurrentComponent->CreationMethod != EComponentCreationMethod::Instance)
622   Объявляет — static const FName NAME_CreationMethod = "CreationMethod";
623   Объявляет — static const FName NAME_UCSSerializationIndex = "UCSSerializationIndex";
625   Вызывает PropertiesToSkip.Add(FindFProperty<FProperty>(UActorComponent::StaticClass(), NAME_CreationMethod))
626   Вызывает PropertiesToSkip.Add(FindFProperty<FProperty>(UActorComponent::StaticClass(), NAME_UCSSerializationIndex))
629 Записывает в DiffOptions.ShouldSkipProperty значение [CurrentComponent, PropertiesToSkip = MoveTemp(PropertiesToSkip)](FName PropertyName) -> bool { if (const FProperty* Property = FindFProperty<FProperty>(CurrentComponent->GetClass(), PropertyName)) { return Property->IsA<FMulticastDelegateProperty>() || PropertiesToSkip.Contains(Property); } return false; }
640 Объявляет — FTransactionObjectDeltaChange ComponentDeltaChange = UE::Transaction::DiffUtil::GenerateObjectDiff(OldDiffableComponent, NewDiffableComponent, DiffOptions, &ArchetypeCache);
641 Если (ComponentDeltaChange.HasChanged())
643   Если (FTransactionObjectChange* ExistingComponentChange = OutAdditionalObjectChanges.Find(CurrentComponent))
645     Вызывает ExistingComponentChange->DeltaChange.Merge(ComponentDeltaChange)
647   Иначе
649     Вызывает OutAdditionalObjectChanges.Add(CurrentComponent, FTransactionObjectChange{ OldDiffableComponent.ObjectInfo, OldDiffableComponent.ObjectFlags, MoveTemp(ComponentDeltaChange) })
```

<a id="sym-1312253"></a>

## FActorTransactionAnnotation::ComputeAdditionalObjectChanges::__anon966386980302::__anon966386980402

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 630 · function

```
bool FActorTransactionAnnotation::ComputeAdditionalObjectChanges::__anon966386980302::__anon966386980402(FName PropertyName)
```

Лямбда AST · строки 630–637

```
629 Захват лямбды — [CurrentComponent, PropertiesToSkip = MoveTemp(PropertiesToSkip)]
631 Если (const FProperty* Property = FindFProperty<FProperty>(CurrentComponent->GetClass(), PropertyName))
633   Возвращает Property->IsA<FMulticastDelegateProperty>() || PropertiesToSkip.Contains(Property)
636 Возвращает false
```

<a id="sym-1312254"></a>

## FActorTransactionAnnotation::HasInstanceData

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 687 · function

```
bool FActorTransactionAnnotation::HasInstanceData() const
```

AST · строки 687–690

```
689 Возвращает (ActorTransactionAnnotationData.bRootComponentDataCached || ActorTransactionAnnotationData.ComponentInstanceData.HasInstanceData())
```

<a id="sym-1312255"></a>

## AActor::FactoryTransactionAnnotation

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 692 · function

```
TSharedPtr<ITransactionObjectAnnotation> AActor::FactoryTransactionAnnotation(const ETransactionAnnotationCreationMode InCreationMode) const
```

AST · строки 692–705

```
694 Если (InCreationMode == ETransactionAnnotationCreationMode::DefaultInstance)
696   Возвращает FActorTransactionAnnotation::Create()
699 Если (CurrentTransactionAnnotation.IsValid())
701   Возвращает CurrentTransactionAnnotation
704 Возвращает FActorTransactionAnnotation::CreateIfRequired(this)
```

<a id="sym-1312256"></a>

## AActor::PreEditUndo

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 707 · function

```
void AActor::PreEditUndo()
```

AST · строки 707–735

```
710 Объявляет — UClass* OldClass = GetClass();
711 Объявляет — UClass* NewClass = OldClass->GetAuthoritativeClass();
712 Если (NewClass != OldClass)
715   Вызывает OwnedComponents.Empty()
718 Записывает в IntermediateOwner значение Owner
720 Объявляет — TInlineComponentArray<UChildActorComponent*> ChildActorComponents;
721 Вызывает GetComponents(ChildActorComponents)
723 Перебор — for (UChildActorComponent* ChildActorComponent : ChildActorComponents)
725   Если (ChildActorComponent->IsCreatedByConstructionScript())
727     Вызывает ChildActorComponent->DestroyChildActor()
732 Вызывает FNavigationSystem::RemoveActorData(*this)
734 Вызывает Super::PreEditUndo()
```

<a id="sym-1312257"></a>

## AActor::InternalPostEditUndo

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 737 · function

```
bool AActor::InternalPostEditUndo()
```

AST · строки 737–790

```
739 Если (IntermediateOwner != Owner)
741   Объявляет — AActor* TempOwner = Owner;
742   Записывает в Owner значение IntermediateOwner.Get()
743   Вызывает SetOwner(TempOwner)
745 Записывает в IntermediateOwner значение nullptr
748 Объявляет — UClass* OldClass = GetClass();
749 Если (OldClass->HasAnyClassFlags(CLASS_NewerVersionExists))
751   Объявляет — UClass* NewClass = OldClass->GetAuthoritativeClass();
752   Если (!ensure(NewClass != OldClass))
754     Вызывает UE_LOGF(LogActor, Warning, "WARNING: %ls is out of date and is the same as its AuthoritativeClass during PostEditUndo!", *OldClass->GetName())
755   Операция — ;
758   Возвращает false
762 Если (!IsTemplate())
764   Если (ULevel* Level = GetLevel())
766     Вызывает Level->MarkLevelBoundsDirty()
771 Если (IsValidChecked(this))
773   Вызывает ResetOwnedComponents()
776   Вызывает BlueprintCreatedComponents.Reset()
779   Вызывает FNavigationSystem::UpdateActorAndComponentData(*this)
780   Вызывает UEngineElementsLibrary::RegisterActorElement(this)
782 Иначе
784   Вызывает FNavigationSystem::RemoveActorData(*this)
785   Вызывает UEngineElementsLibrary::UnregisterActorElement(this)
789 Возвращает true
```

<a id="sym-1312258"></a>

## AActor::PostTransacted

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 792 · function

```
void AActor::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 792–799

```
794 Вызывает Super::PostTransacted(TransactionEvent)
795 Если (TransactionEvent.HasOuterChange())
797   Вызывает GEngine->BroadcastLevelActorOuterChanged(this, StaticFindObject(ULevel::StaticClass(), nullptr, *TransactionEvent.GetOriginalObjectOuterPathName().ToString()))
```

<a id="sym-1312259"></a>

## AActor::PostEditUndo

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 801 · function

```
void AActor::PostEditUndo()
```

AST · строки 801–821

```
803 Если (InternalPostEditUndo())
805   Вызывает Super::PostEditUndo()
812 Объявляет — UWorld* World = GetWorld();
813 Если (World && World->Scene && !FActorEditorUtils::IsABrush(this))
815   Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
817   Вызывает ENQUEUE_RENDER_COMMAND(UpdateAllPrimitiveSceneInfosCmd)([Scene = World->Scene](FRHICommandListImmediate& RHICmdList) { Scene->UpdateAllPrimitiveSceneInfos(RHICmdList); })
```

<a id="sym-1312260"></a>

## AActor::PostEditUndo::__anon966386980502

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 817 · function

```
AActor::PostEditUndo::__anon966386980502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 817–819

```
817 Захват лямбды — [Scene = World->Scene]
818 Вызывает Scene->UpdateAllPrimitiveSceneInfos(RHICmdList)
```

<a id="sym-1312261"></a>

## AActor::PostEditUndo

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 823 · function

```
void AActor::PostEditUndo(TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation)
```

AST · строки 823–831

```
825 Записывает в CurrentTransactionAnnotation значение StaticCastSharedPtr<FActorTransactionAnnotation>(TransactionAnnotation)
827 Если (InternalPostEditUndo())
829   Вызывает Super::PostEditUndo(TransactionAnnotation)
```

<a id="sym-1312262"></a>

## AActor::EditorApplyTranslation

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 836 · function

```
void AActor::EditorApplyTranslation(const FVector & DeltaTranslation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

AST · строки 836–848

```
838 Если ( RootComponent != NULL )
840   Объявляет — FTransform NewTransform = GetRootComponent()->GetComponentTransform();
841   Вызывает NewTransform.SetTranslation(NewTransform.GetTranslation() + DeltaTranslation)
842   Вызывает GetRootComponent()->SetWorldTransform(NewTransform)
844 Иначе
846   Вызывает UE_LOGF(LogActor, Warning, "WARNING: EditorApplyTranslation %ls has no root component", *GetName() )
```

<a id="sym-1312263"></a>

## AActor::EditorApplyRotation

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 850 · function

```
void AActor::EditorApplyRotation(const FRotator & DeltaRotation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

AST · строки 850–890

```
852 Если ( RootComponent != NULL )
854   Объявляет — FRotator Rot = RootComponent->GetAttachParent() != NULL ? GetActorRotation() : RootComponent->GetRelativeRotation();
855   Объявляет — FRotator ActorRotWind, ActorRotRem;
856   Вызывает Rot.GetWindingAndRemainder(ActorRotWind, ActorRotRem)
857   Объявляет — const FQuat ActorQ = ActorRotRem.Quaternion();
858   Объявляет — const FQuat DeltaQ = DeltaRotation.Quaternion();
860   Объявляет — FRotator NewActorRotRem;
861   Если (RootComponent->GetAttachParent() != NULL )
864     Объявляет — const FQuat ResultQ = DeltaQ * ActorQ;
865     Записывает в NewActorRotRem значение FRotator(ResultQ)
866     Объявляет — FRotator DeltaRot = NewActorRotRem - ActorRotRem;
867     Объявляет — FRotator NewRotation = Rot + DeltaRot;
868     Объявляет — FQuat NewRelRotation = NewRotation.Quaternion();
869     Записывает в NewRelRotation значение RootComponent->GetRelativeRotationFromWorld(NewRelRotation)
870     Записывает в NewActorRotRem значение FRotator(NewRelRotation)
872     Записывает в Rot значение RootComponent->GetRelativeRotation()
873     Вызывает Rot.GetWindingAndRemainder(ActorRotWind, ActorRotRem)
875   Иначе
877     Объявляет — const FQuat ResultQ = DeltaQ * ActorQ;
878     Записывает в NewActorRotRem значение FRotator(ResultQ)
881   Вызывает ActorRotRem.SetClosestToMe(NewActorRotRem)
882   Объявляет — FRotator DeltaRot = NewActorRotRem - ActorRotRem;
883   Вызывает DeltaRot.Normalize()
884   Вызывает RootComponent->SetRelativeRotationExact( Rot + DeltaRot )
886 Иначе
888   Вызывает UE_LOGF(LogActor, Warning, "WARNING: EditorApplyRotation %ls has no root component", *GetName() )
```

<a id="sym-1312264"></a>

## AActor::EditorApplyScale

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 893 · function

```
void AActor::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

AST · строки 893–934

```
895 Если ( RootComponent != NULL )
897   Объявляет — const FVector CurrentScale = GetRootComponent()->GetRelativeScale3D();
900   Объявляет — FVector ScaleToApply;
902   Если ( AActor::bUsePercentageBasedScaling )
904     Записывает в ScaleToApply значение CurrentScale * (FVector(1.0f) + DeltaScale)
906   Иначе
908     Записывает в ScaleToApply значение CurrentScale + DeltaScale
911   Вызывает GetRootComponent()->SetRelativeScale3D(ScaleToApply)
913   Если (PivotLocation)
915     Объявляет — const FVector CurrentScaleSafe(CurrentScale.X ? CurrentScale.X : 1.0f, CurrentScale.Y ? CurrentScale.Y : 1.0f, CurrentScale.Z ? CurrentScale.Z : 1.0f);
919     Объявляет — const FRotator ActorRotation = GetActorRotation();
920     Объявляет — const FVector WorldDelta = GetActorLocation() - (*PivotLocation);
921     Объявляет — const FVector LocalDelta = (ActorRotation.GetInverse()).RotateVector(WorldDelta);
922     Объявляет — const FVector LocalScaledDelta = LocalDelta * (ScaleToApply / CurrentScaleSafe);
923     Объявляет — const FVector WorldScaledDelta = ActorRotation.RotateVector(LocalScaledDelta);
925     Вызывает GetRootComponent()->SetWorldLocation(WorldScaledDelta + (*PivotLocation))
928 Иначе
930   Вызывает UE_LOGF(LogActor, Warning, "WARNING: EditorApplyTranslation %ls has no root component", *GetName() )
933 Вызывает FEditorSupportDelegates::UpdateUI.Broadcast()
```

<a id="sym-1312265"></a>

## AActor::EditorApplyMirror

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 937 · function

```
void AActor::EditorApplyMirror(const FVector & MirrorScale,const FVector & PivotLocation)
```

AST · строки 937–964

```
939 Объявляет — const FRotationMatrix TempRot( GetActorRotation() );
940 Объявляет — const FVector New0( TempRot.GetScaledAxis( EAxis::X ) * MirrorScale );
941 Объявляет — const FVector New1( TempRot.GetScaledAxis( EAxis::Y ) * MirrorScale );
942 Объявляет — const FVector New2( TempRot.GetScaledAxis( EAxis::Z ) * MirrorScale );
945 Объявляет — const FMatrix NewRot( -New0, New1, New2, FVector::ZeroVector );
947 Если ( RootComponent != NULL )
949   Вызывает GetRootComponent()->SetWorldRotation(NewRot.Rotator())
950   Объявляет — FVector Loc = GetActorLocation();
951   Обновляет Loc операцией -= с PivotLocation
952   Обновляет Loc операцией *= с MirrorScale
953   Обновляет Loc операцией += с PivotLocation
954   Вызывает GetRootComponent()->SetWorldLocation(Loc)
956   Объявляет — FVector Scale3D = GetRootComponent()->GetRelativeScale3D();
957   Записывает в Scale3D.X значение -Scale3D.X
958   Вызывает GetRootComponent()->SetRelativeScale3D(Scale3D)
960 Иначе
962   Вызывает UE_LOGF(LogActor, Warning, "WARNING: EditorApplyMirror %ls has no root component", *GetName() )
```

<a id="sym-1312266"></a>

## AActor::EditorGetUnderlyingActors

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 966 · function

```
void AActor::EditorGetUnderlyingActors(TSet<AActor * > & OutUnderlyingActors) const
```

AST · строки 966–985

```
968 Объявляет — TInlineComponentArray<UChildActorComponent*> ChildActorComponents;
969 Вызывает GetComponents(ChildActorComponents)
971 Вызывает OutUnderlyingActors.Reserve(OutUnderlyingActors.Num() + ChildActorComponents.Num())
973 Перебор — for (UChildActorComponent* ChildActorComponent : ChildActorComponents)
975   Если (AActor* ChildActor = ChildActorComponent->GetChildActor())
977     Объявляет — bool bAlreadySet = false;
978     Вызывает OutUnderlyingActors.Add(ChildActor, &bAlreadySet)
979     Если (!bAlreadySet)
981       Вызывает ChildActor->EditorGetUnderlyingActors(OutUnderlyingActors)
```

<a id="sym-1312267"></a>

## AActor::IsHiddenEd

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 987 · function

```
bool AActor::IsHiddenEd() const
```

AST · строки 987–996

```
990 Если ( bHiddenEdLayer || !bEditable || ( GIsEditor && ( IsTemporarilyHiddenInEditor() || bHiddenEdLevel ) ) )
992   Возвращает true
995 Возвращает false
```

<a id="sym-1312268"></a>

## AActor::SetIsTemporarilyHiddenInEditor

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 998 · function

```
void AActor::SetIsTemporarilyHiddenInEditor(bool bIsHidden)
```

AST · строки 998–1020

```
1000 Если ( bHiddenEdTemporary != bIsHidden )
1002   Записывает в bHiddenEdTemporary значение bIsHidden
1003   Вызывает MarkComponentsRenderStateDirty()
1006   Объявляет — using namespace UE::Editor::DataStorage;
1007   Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
1008   Объявляет — ICompatibilityProvider* StorageCompatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
1010   Если (Storage && StorageCompatibility)
1012     Объявляет — RowHandle ActorRow = StorageCompatibility->FindRowWithCompatibleObject(this);
1014     Если (Storage->IsRowAvailable(ActorRow))
1016       Вызывает Storage->AddColumn<FTypedElementSyncFromWorldTag>(ActorRow)
```

<a id="sym-1312269"></a>

## AActor::SetIsHiddenEdLayer

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1022 · function

```
bool AActor::SetIsHiddenEdLayer(bool bIsHiddenEdLayer)
```

AST · строки 1022–1031

```
1024 Если (bHiddenEdLayer != bIsHiddenEdLayer)
1026   Записывает в bHiddenEdLayer значение bIsHiddenEdLayer
1027   Вызывает MarkComponentsRenderStateDirty()
1028   Возвращает true
1030 Возвращает false
```

<a id="sym-1312270"></a>

## AActor::SupportsLayers

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1033 · function

```
bool AActor::SupportsLayers() const
```

AST · строки 1033–1053

```
1035 Объявляет — const bool bIsHidden = (GetClass()->GetDefaultObject<AActor>()->bHiddenEd == true);
1036 Объявляет — const bool bIsInEditorWorld = (GetWorld()->WorldType == EWorldType::Editor);
1037 Объявляет — const bool bIsPartitionedActor = GetLevel()->bIsPartitioned;
1038 Объявляет — const bool bIsValid = !bIsHidden && bIsInEditorWorld && !bIsPartitionedActor;
1040 Если (bIsValid)
1043   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GetWorld()->GetSubsystem<ULevelInstanceSubsystem>())
1045     Если (ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(this))
1047       Возвращает false
1052 Возвращает bIsValid
```

<a id="sym-1312271"></a>

## AActor::IsForceExternalActorLevelReferenceForPIE

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1055 · function

```
bool AActor::IsForceExternalActorLevelReferenceForPIE() const
```

AST · строки 1055–1063

```
1057 Если (const AActor* ParentActor = GetParentActor())
1059   Возвращает ParentActor->IsForceExternalActorLevelReferenceForPIE()
1062 Возвращает bForceExternalActorLevelReferenceForPIE
```

<a id="sym-1312272"></a>

## AActor::IsEditable

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1065 · function

```
bool AActor::IsEditable() const
```

AST · строки 1065–1068

```
1067 Возвращает bEditable
```

<a id="sym-1312273"></a>

## AActor::IsSelectable

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1070 · function

```
bool AActor::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1070–1073

```
1072 Возвращает true
```

<a id="sym-1312274"></a>

## AActor::IsListedInSceneOutliner

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1075 · function

```
bool AActor::IsListedInSceneOutliner() const
```

AST · строки 1075–1078

```
1077 Возвращает bListedInSceneOutliner
```

<a id="sym-1312275"></a>

## AActor::EditorCanAttachTo

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1080 · function

```
bool AActor::EditorCanAttachTo(const AActor * InParent,FText & OutReason) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1080–1083

```
1082 Возвращает true
```

<a id="sym-1312276"></a>

## AActor::EditorCanAttachFrom

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1085 · function

```
bool AActor::EditorCanAttachFrom(const AActor * InChild,FText & OutReason) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1085–1088

```
1087 Возвращает true
```

<a id="sym-1312277"></a>

## AActor::GetSceneOutlinerParent

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1090 · function

```
AActor * AActor::GetSceneOutlinerParent() const
```

Возвращает результат GetAttachParentActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1090–1093

```
1092 Возвращает GetAttachParentActor()
```

<a id="sym-1312278"></a>

## AActor::GetSceneOutlinerPackage

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1097 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UPackage * AActor::GetSceneOutlinerPackage() const
```

Возвращает результат GetSceneOutlinerItemPackage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1097–1100

```
1099 Возвращает GetSceneOutlinerItemPackage()
```

<a id="sym-1312279"></a>

## AActor::GetSceneOutlinerItemPackage

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1104 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UPackage * AActor::GetSceneOutlinerItemPackage() const
```

Возвращает результат GetExternalPackage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1104–1107

```
1106 Возвращает GetExternalPackage()
```

<a id="sym-1312280"></a>

## AActor::GetSceneOutlinerTopParentPackage

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1109 · function

```
UPackage * AActor::GetSceneOutlinerTopParentPackage() const
```

Возвращает результат GetPackage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1109–1112

```
1111 Возвращает GetPackage()
```

<a id="sym-1312281"></a>

## AActor::GetHLODLayer

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1114 · function

```
class:UHLODLayer * AActor::GetHLODLayer() const
```

AST · строки 1114–1117

```
1116 Возвращает HLODLayer
```

<a id="sym-1312282"></a>

## AActor::SetHLODLayer

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1119 · function

```
void AActor::SetHLODLayer(class UHLODLayer * InHLODLayer)
```

Выполняет присваивание HLODLayer из InHLODLayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1119–1122

```
1121 Записывает в HLODLayer значение InHLODLayer
```

<a id="sym-1312283"></a>

## AActor::IsMainWorldOnly

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1124 · function

```
bool AActor::IsMainWorldOnly() const
```

AST · строки 1124–1139

```
1126 Если (bIsMainWorldOnly)
1128   Возвращает true
1131 Если (HasAnyFlags(RF_ClassDefaultObject))
1133   Возвращает ActorTypeIsMainWorldOnly()
1135 Иначе
1137   Возвращает CastChecked<AActor>(GetClass()->GetDefaultObject())->IsMainWorldOnly()
```

<a id="sym-1312284"></a>

## AActor::SetPackageExternal

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1141 · function

```
void AActor::SetPackageExternal(bool bExternal,bool bShouldDirty,UPackage * ActorExternalPackage)
```

AST · строки 1141–1192

```
1143 Вызывает check(bExternal || !ActorExternalPackage)
1147 Если (bExternal == IsPackageExternal())
1149   Завершает вызов без значения
1153 Вызывает Modify(bShouldDirty)
1155 Если (bExternal)
1157   Объявляет — UPackage* LevelPackage = GetLevel()->GetPackage();
1158   Объявляет — UPackage* ActorPackage = ActorExternalPackage ? ActorExternalPackage : ULevel::CreateActorPackage(LevelPackage, GetLevel()->GetActorPackagingScheme(), GetPathName(), this);
1160   Вызывает UDeletedObjectPlaceholder::RemoveFromPackage(ActorPackage)
1161   Вызывает SetExternalPackage(ActorPackage)
1163 Иначе
1165   Объявляет — const bool bWasMainActorInPackage = IsMainPackageActor();
1166   Объявляет — UPackage* ActorPackage = GetExternalPackage();
1168   Вызывает ResetLinkerExports(ActorPackage)
1169   Вызывает SetExternalPackage(nullptr)
1174   Если (!ActorPackage->HasAnyPackageFlags(PKG_NewlyCreated) && bWasMainActorInPackage && !AActor::FindActorInPackage(ActorPackage))
1176     Вызывает UDeletedObjectPlaceholder::Create(GetLevel(), ActorPackage, this)
1180 Перебор — for (UActorComponent* ActorComponent : GetComponents())
1182   Если (ActorComponent && ActorComponent->IsRegistered())
1184     Вызывает ActorComponent->SetPackageExternal(bExternal, bShouldDirty)
1188 Вызывает OnPackagingModeChanged.Broadcast(this, bExternal)
1191 Вызывает MarkPackageDirty()
```

<a id="sym-1312285"></a>

## AActor::IsLockLocation

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1194 · function

```
bool AActor::IsLockLocation() const
```

AST · строки 1194–1202

```
1196 Если (IsInLevelInstance() && !IsInAnyEditLevelInstance())
1198   Возвращает true
1201 Возвращает bLockLocation
```

<a id="sym-1312286"></a>

## AActor::OnPlayFromHere

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1204 · function

```
void AActor::OnPlayFromHere()
```

Передаёт управление check с аргументами bCanPlayFromHere. Сам вызов записан как отдельная инструкция.

AST · строки 1204–1207

```
1206 Вызывает check(bCanPlayFromHere)
```

<a id="sym-1312287"></a>

## AActor::CreateClassActorDesc

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1209 · function

```
TUniquePtr<FWorldPartitionActorDesc> AActor::CreateClassActorDesc() const
```

AST · строки 1209–1212

```
1211 Возвращает TUniquePtr<FWorldPartitionActorDesc>(new FWorldPartitionActorDesc())
```

<a id="sym-1312288"></a>

## AActor::CreateActorDesc

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1214 · function

```
TUniquePtr<FWorldPartitionActorDesc> AActor::CreateActorDesc() const
```

AST · строки 1214–1221

```
1216 Объявляет — TUniquePtr<FWorldPartitionActorDesc> ActorDesc(CreateClassActorDesc());
1218 Вызывает ActorDesc->Init(this)
1220 Возвращает ActorDesc
```

<a id="sym-1312289"></a>

## AActor::GetActorDescProperties

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1223 · function

```
void AActor::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

AST · строки 1223–1229

```
1225 Вызывает ForEachComponent<UActorComponent>(false, [&PropertyPairsMap](UActorComponent* Component) { Component->GetActorDescProperties(PropertyPairsMap); })
```

<a id="sym-1312290"></a>

## AActor::GetActorDescProperties::__anon966386980602

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1226 · function

```
AActor::GetActorDescProperties::__anon966386980602(UActorComponent* Component)
```

Лямбда AST · строки 1226–1228

```
1225 Захват лямбды — [&PropertyPairsMap]
1227 Вызывает Component->GetActorDescProperties(PropertyPairsMap)
```

<a id="sym-1312291"></a>

## AActor::StaticCreateClassActorDesc

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1231 · function

```
TUniquePtr<class FWorldPartitionActorDesc> AActor::StaticCreateClassActorDesc(const TSubclassOf<AActor> & ActorClass)
```

AST · строки 1231–1234

```
1233 Возвращает CastChecked<AActor>(ActorClass->GetDefaultObject())->CreateClassActorDesc()
```

<a id="sym-1312292"></a>

## AActor::GetDefaultActorLabel

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1236 · function

```
FString AActor::GetDefaultActorLabel() const
```

AST · строки 1236–1249

```
1238 Объявляет — UClass* ActorClass = GetClass();
1240 Объявляет — FString DefaultActorLabel = ActorClass->GetName();
1243 Если (Cast<UBlueprint>(ActorClass->ClassGeneratedBy))
1245   Вызывает DefaultActorLabel.RemoveFromEnd(TEXT("_C"), ESearchCase::CaseSensitive)
1248 Возвращает DefaultActorLabel
```

<a id="sym-1312293"></a>

## AActor::GetActorLabel

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1251 · function

```
const FString & AActor::GetActorLabel(bool bCreateIfNone) const
```

Границы Ctags · строки 1251–1289

```
1263 Если ( ActorLabel.IsEmpty() && bCreateIfNone )
1265   Объявляет — FString DefaultActorLabel = GetDefaultActorLabel();
1271   Если (!FActorSpawnUtils::IsGloballyUniqueName(GetFName()))
1274     Если (const int32 NameNumber = GetFName().GetNumber(); NameNumber != NAME_NO_NUMBER_INTERNAL)
1276       Вызывает DefaultActorLabel.AppendInt(NAME_INTERNAL_TO_EXTERNAL(NameNumber))
1283   Объявляет — AActor* MutableThis = const_cast<AActor*>(this);
1284   Записывает в MutableThis->ActorLabel значение MoveTemp(DefaultActorLabel)
1285   Вызывает FCoreDelegates::OnActorLabelChanged.Broadcast(MutableThis)
1288 Возвращает ActorLabel
```

<a id="sym-1312294"></a>

## AActor::SetActorLabel

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1291 · function

```
void AActor::SetActorLabel(const FString & NewActorLabelDirty,bool bMarkDirty)
```

AST · строки 1291–1316

```
1294 Объявляет — FString NewActorLabel = NewActorLabelDirty.TrimStartAndEnd();
1297 Объявляет — FText OutErrorMessage;
1298 Если (!FActorEditorUtils::ValidateActorName(FText::FromString(NewActorLabel), OutErrorMessage))
1301   Вызывает UE_LOGF(LogActor, Warning, "SetActorLabel failed: %ls", *OutErrorMessage.ToString())
1305 Иначе
1305   Если (FCString::Strcmp(*NewActorLabel, *GetActorLabel(false)) != 0)
1308     Вызывает Modify(bMarkDirty)
1309     Записывает в ActorLabel значение MoveTemp(NewActorLabel)
1311     Объявляет — FPropertyChangedEvent PropertyEvent(FindFProperty<FProperty>(AActor::StaticClass(), "ActorLabel"));
1312     Вызывает PostEditChangeProperty(PropertyEvent)
1314     Вызывает FCoreDelegates::OnActorLabelChanged.Broadcast(this)
```

<a id="sym-1312295"></a>

## AActor::SetInitialActorLabel

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1318 · function

```
void AActor::SetInitialActorLabel(FStringView InitialLabel)
```

AST · строки 1318–1334

```
1320 Если (!ensureMsgf(bHasFinishedSpawning == false, TEXT("It is invalid to call AActor::SetInitialActorLabel after it has finished spawning.")))
1322   Завершает вызов без значения
1325 Объявляет — FText OutErrorMessage;
1326 Если (!FActorEditorUtils::ValidateActorLabel(InitialLabel, OutErrorMessage))
1328   Вызывает UE_LOGF(LogActor, Warning, "SetActorLabel failed: %ls", *OutErrorMessage.ToString())
1330 Иначе
1332   Записывает в ActorLabel значение FString(InitialLabel)
```

<a id="sym-1312296"></a>

## AActor::IsActorLabelEditable

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1336 · function

```
bool AActor::IsActorLabelEditable() const
```

AST · строки 1336–1344

```
1338 Если (IsInLevelInstance() && !IsInEditLevelInstance())
1340   Возвращает false
1343 Возвращает bActorLabelEditable
```

<a id="sym-1312297"></a>

## AActor::ClearActorLabel

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1346 · function

```
void AActor::ClearActorLabel()
```

AST · строки 1346–1353

```
1348 Если (!ActorLabel.IsEmpty())
1350   Вызывает ActorLabel.Reset()
1351   Вызывает FCoreDelegates::OnActorLabelChanged.Broadcast(this)
```

<a id="sym-1312298"></a>

## AActor::GetFolder

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1355 · function

```
FFolder AActor::GetFolder() const
```

AST · строки 1355–1368

```
1360 Если (GetWorld() && GetFolderGuid().IsValid())
1362   Если (UActorFolder* ActorFolder = GetActorFolder())
1364     Возвращает ActorFolder->GetFolder()
1367 Возвращает FFolder(GetFolderRootObject(), GetFolderPath())
```

<a id="sym-1312299"></a>

## AActor::GetFolderRootObject

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1370 · function

```
FFolder::FRootObject AActor::GetFolderRootObject() const
```

AST · строки 1370–1377

```
1372 Если (GetWorld())
1374   Возвращает FFolder::GetOptionalFolderRootObject(GetLevel()).Get(FFolder::GetInvalidRootObject())
1376 Возвращает FFolder::GetInvalidRootObject()
```

<a id="sym-1312300"></a>

## IsUsingActorFolders

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1379 · function

```
bool IsUsingActorFolders(const AActor * InActor)
```

AST · строки 1379–1382

```
1381 Возвращает InActor && InActor->GetLevel() && InActor->GetLevel()->IsUsingActorFolders()
```

<a id="sym-1312301"></a>

## AActor::IsActorFolderValid

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1384 · function

```
bool AActor::IsActorFolderValid() const
```

AST · строки 1384–1387

```
1386 Возвращает !IsUsingActorFolders(this) || (FolderPath.IsNone() && !FolderGuid.IsValid()) || GetActorFolder()
```

<a id="sym-1312302"></a>

## AActor::CreateOrUpdateActorFolder

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1389 · function

```
bool AActor::CreateOrUpdateActorFolder()
```

AST · строки 1389–1431

```
1391 Вызывает check(GetLevel())
1392 Вызывает check(IsUsingActorFolders(this))
1395 Если (FolderPath.IsNone() && !FolderGuid.IsValid())
1398   Возвращает true
1402 Объявляет — UActorFolder* ActorFolder = nullptr;
1403 Если (FolderGuid.IsValid())
1405   Вызывает check(FolderPath.IsNone())
1406   Записывает в ActorFolder значение GetActorFolder(/*bSkipDeleted*/false)
1407   Если (!ActorFolder || ActorFolder->IsMarkedAsDeleted())
1409     Вызывает FixupActorFolder()
1410     Вызывает check(IsActorFolderValid())
1411     Возвращает true
1416 Если (!ActorFolder)
1418   Вызывает check(!FolderPath.IsNone())
1419   Записывает в ActorFolder значение FWorldPersistentFolders::GetActorFolder(FFolder(GetFolderRootObject(), FolderPath), GetWorld(), /*bAllowCreate*/ true)
1423 Если (ensure(ActorFolder))
1425   Вызывает SetFolderGuidInternal(ActorFolder ? ActorFolder->GetGuid() : FGuid())
1428   Вызывает ActorFolder->SetPackageExternal(GetLevel()->IsUsingExternalObjects())
1430 Возвращает IsActorFolderValid()
```

<a id="sym-1312303"></a>

## AActor::GetActorFolder

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1433 · function

```
UActorFolder * AActor::GetActorFolder(bool bSkipDeleted) const
```

AST · строки 1433–1448

```
1435 Объявляет — UActorFolder* ActorFolder = nullptr;
1436 Если (ULevel* Level = GetLevel())
1438   Если (FolderGuid.IsValid())
1440     Записывает в ActorFolder значение Level->GetActorFolder(FolderGuid, bSkipDeleted)
1442   Иначе
1442     Если (!FolderPath.IsNone())
1444       Записывает в ActorFolder значение Level->GetActorFolder(FolderPath)
1447 Возвращает ActorFolder
```

<a id="sym-1312304"></a>

## AActor::FixupActorFolder

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1450 · function

```
void AActor::FixupActorFolder()
```

AST · строки 1450–1495

```
1452 Вызывает check(GetLevel())
1454 Если (!IsUsingActorFolders(this))
1456   Если (FolderGuid.IsValid())
1458     Вызывает UE_LOGF(LogActor, Warning, "Actor folder %ls for actor %ls encountered when not using actor folders", *FolderGuid.ToString(), *GetName())
1459     Записывает в FolderGuid значение FGuid()
1462 Иначе
1465   Объявляет — UActorFolder* ActorFolder = GetActorFolder(/*bSkipDeleted*/ false);
1466   Если (ActorFolder)
1469     Если (ActorFolder->IsMarkedAsDeleted())
1471       Записывает в ActorFolder значение ActorFolder->GetParent()
1472       Вызывает SetFolderGuidInternal(ActorFolder ? ActorFolder->GetGuid() : FGuid(), /*bBroadcastChange*/ false)
1475     Иначе
1475       Если (!FolderPath.IsNone())
1477         Вызывает SetFolderGuidInternal(ActorFolder ? ActorFolder->GetGuid() : FGuid(), /*bBroadcastChange*/ false)
1482   Если (!IsActorFolderValid())
1486     Вызывает SetFolderGuidInternal(FGuid(), /*bBroadcastChange*/ false)
1489   Если (!FolderPath.IsNone())
1491     Вызывает UE_LOGF(LogActor, Warning, "Actor folder path %ls for actor %ls encountered when using actor folders", *FolderPath.ToString(), *GetName())
1492     Записывает в FolderPath значение NAME_None
```

<a id="sym-1312305"></a>

## AActor::GetFolderGuid

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1497 · function

```
FGuid AActor::GetFolderGuid(bool bDirectAccess) const
```

AST · строки 1497–1500

```
1499 Возвращает bDirectAccess || IsUsingActorFolders(this) ? FolderGuid : FGuid()
```

<a id="sym-1312306"></a>

## AActor::GetFolderPath

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1502 · function

```
FName AActor::GetFolderPath() const
```

AST · строки 1502–1519

```
1504 Объявляет — static const FName RootPath = FFolder::GetEmptyPath();
1505 Объявляет — UWorld* World = GetWorld();
1506 Если (World && !FFolder::GetOptionalFolderRootObject(GetLevel()))
1508   Возвращает RootPath
1510 Если (IsUsingActorFolders(this))
1512   Если (UActorFolder* ActorFolder = World ? GetActorFolder() : nullptr)
1514     Возвращает ActorFolder->GetPath()
1516   Возвращает RootPath
1518 Возвращает FolderPath
```

<a id="sym-1312307"></a>

## AActor::SetFolderPath

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1521 · function

```
void AActor::SetFolderPath(const FName & InNewFolderPath)
```

AST · строки 1521–1542

```
1523 Если (IsUsingActorFolders(this))
1525   Объявляет — UActorFolder* ActorFolder = nullptr;
1526   Объявляет — UWorld* World = GetWorld();
1527   Если (!InNewFolderPath.IsNone() && World)
1529     Объявляет — FFolder NewFolder(GetFolderRootObject(), InNewFolderPath);
1530     Записывает в ActorFolder значение FWorldPersistentFolders::GetActorFolder(NewFolder, World)
1531     Если (!ActorFolder)
1533       Записывает в ActorFolder значение FWorldPersistentFolders::GetActorFolder(NewFolder, World, /*bAllowCreate*/ true)
1536   Вызывает SetFolderGuidInternal(ActorFolder ? ActorFolder->GetGuid() : FGuid())
1538 Иначе
1540   Вызывает SetFolderPathInternal(InNewFolderPath)
```

<a id="sym-1312308"></a>

## AActor::SetFolderGuidInternal

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1544 · function

```
void AActor::SetFolderGuidInternal(const FGuid & InFolderGuid,bool bInBroadcastChange)
```

AST · строки 1544–1561

```
1546 Если ((FolderGuid == InFolderGuid) && FolderPath.IsNone())
1548   Завершает вызов без значения
1551 Объявляет — FName OldPath = !FolderPath.IsNone() ? FolderPath : GetFolderPath();
1553 Вызывает Modify()
1554 Записывает в FolderPath значение NAME_None
1555 Записывает в FolderGuid значение InFolderGuid
1557 Если (GEngine && bInBroadcastChange)
1559   Вызывает GEngine->BroadcastLevelActorFolderChanged(this, OldPath)
```

<a id="sym-1312309"></a>

## AActor::SetFolderPathInternal

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1563 · function

```
void AActor::SetFolderPathInternal(const FName & InNewFolderPath,bool bInBroadcastChange)
```

AST · строки 1563–1579

```
1565 Объявляет — FName OldPath = FolderPath;
1566 Если (InNewFolderPath.IsEqual(OldPath, ENameCase::CaseSensitive) && !FolderGuid.IsValid())
1568   Завершает вызов без значения
1571 Вызывает Modify()
1572 Записывает в FolderPath значение InNewFolderPath
1573 Вызывает FolderGuid.Invalidate()
1575 Если (GEngine && bInBroadcastChange)
1577   Вызывает GEngine->BroadcastLevelActorFolderChanged(this, OldPath)
```

<a id="sym-1312310"></a>

## AActor::SetFolderPath_Recursively

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1581 · function

```
void AActor::SetFolderPath_Recursively(const FName & NewFolderPath)
```

AST · строки 1581–1587

```
1583 Вызывает FActorEditorUtils::TraverseActorTree_ParentFirst(this, [&](AActor* InActor){ InActor->SetFolderPath(NewFolderPath); return true; })
```

<a id="sym-1312311"></a>

## AActor::SetFolderPath_Recursively::__anon966386980702

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1583 · function

```
AActor::SetFolderPath_Recursively::__anon966386980702(AActor* InActor)
```

Лямбда AST · строки 1583–1586

```
1583 Захват лямбды — [&]
1584 Вызывает InActor->SetFolderPath(NewFolderPath)
1585 Возвращает true
```

<a id="sym-1312312"></a>

## AActor::EditorReplacedActor

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1591 · function

```
void AActor::EditorReplacedActor(AActor * OldActor)
```

AST · строки 1591–1627

```
1594 Если (!ExternalDataLayerAsset)
1598   Записывает в ContentBundleGuid значение ContentBundlePaths::GetContentBundleGuidFromExternalActorPackagePath(GetPackage()->GetFName().ToString())
1601 Вызывает SetActorLabel(OldActor->GetActorLabel())
1602 Записывает в Tags значение OldActor->Tags
1604 Вызывает SetFolderPath(OldActor->GetFolderPath())
1606 Если (CanChangeIsSpatiallyLoadedFlag())
1608   Вызывает SetIsSpatiallyLoaded(OldActor->bIsSpatiallyLoaded)
1611 Вызывает SetRuntimeGrid(OldActor->RuntimeGrid)
1613 Объявляет — const bool bUseLevelContext = true;
1614 Объявляет — const bool bIncludeParentDataLayers = false;
1615 Объявляет — TArray<const UDataLayerInstance*> ConstDataLayerInstances = OldActor->GetDataLayerInstancesInternal(bUseLevelContext, bIncludeParentDataLayers);
1616 Если (!ConstDataLayerInstances.IsEmpty())
1619   Объявляет — TArray<UDataLayerInstance*> DataLayerInstances;
1620   Вызывает Algo::TransformIf(ConstDataLayerInstances, DataLayerInstances, [](const UDataLayerInstance* ConstDataLayerInstance) { return !ConstDataLayerInstance->IsA<UExternalDataLayerInstance>(); }, [](const UDataLayerInstance* ConstDataLayerInstance) { return const_cast<UDataLayerInstance*>(ConstDataLayerInstance); })
1621   Объявляет — IDataLayerEditorModule& EditorModule = FModuleManager::LoadModuleChecked<IDataLayerEditorModule>("DataLayerEditor");
1622   Вызывает EditorModule.AddActorToDataLayers(this, DataLayerInstances)
1626 Вызывает FEditorDelegates::OnEditorActorReplaced.Broadcast(OldActor, this)
```

<a id="sym-1312313"></a>

## AActor::EditorReplacedActor::__anon966386980802

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1620 · function

```
AActor::EditorReplacedActor::__anon966386980802(const UDataLayerInstance* ConstDataLayerInstance)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1312313)

<a id="sym-1312314"></a>

## AActor::EditorReplacedActor::__anon966386980902

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1620 · function

```
AActor::EditorReplacedActor::__anon966386980902(const UDataLayerInstance* ConstDataLayerInstance)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1312314)

<a id="sym-1312315"></a>

## AActor::CheckForDeprecated

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1629 · function

```
void AActor::CheckForDeprecated()
```

AST · строки 1629–1650

```
1631 Если ( GetClass()->HasAnyClassFlags(CLASS_Deprecated) )
1633   Объявляет — FFormatNamedArguments Arguments;
1634   Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetPathName()))
1635   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT( "MapCheck_Message_ActorIsObselete_Deprecated", "{ActorName} : Obsolete and must be removed! (Class is deprecated)" ), Arguments) )) ->AddToken(FMapErrorToken::Create(FMapErrors::ActorIsObselete))
1641 Если ( !(GetFlags() & RF_ClassDefaultObject) && GetClass()->HasAnyClassFlags(CLASS_Abstract) )
1643   Объявляет — FFormatNamedArguments Arguments;
1644   Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetPathName()))
1645   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT( "MapCheck_Message_ActorIsObselete_Abstract", "{ActorName} : Obsolete and must be removed! (Class is abstract)" ), Arguments) ) ) ->AddToken(FMapErrorToken::Create(FMapErrors::ActorIsObselete))
```

<a id="sym-1312316"></a>

## AActor::CheckForErrors

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1652 · function

```
void AActor::CheckForErrors()
```

AST · строки 1652–1694

```
1654 Объявляет — int32 OldNumWarnings = FMessageLog("MapCheck").NumMessages(EMessageSeverity::Warning);
1655 Вызывает CheckForDeprecated()
1656 Если (OldNumWarnings < FMessageLog("MapCheck").NumMessages(EMessageSeverity::Warning))
1658   Завершает вызов без значения
1661 Объявляет — UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(RootComponent);
1662 Если (PrimComp && (PrimComp->Mobility != EComponentMobility::Movable) && PrimComp->BodyInstance.bSimulatePhysics)
1664   Объявляет — FFormatNamedArguments Arguments;
1665   Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetPathName()))
1666   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT( "MapCheck_Message_StaticPhysNone", "{ActorName} : Static object with bSimulatePhysics set to true" ), Arguments) )) ->AddToken(FMapErrorToken::Create(FMapErrors::StaticPhysNone))
1672 Если (RootComponent)
1674   Объявляет — const FVector LocalRelativeScale3D = RootComponent->GetRelativeScale3D();
1675   Если (FMath::IsNearlyZero(LocalRelativeScale3D.X * LocalRelativeScale3D.Y * LocalRelativeScale3D.Z))
1677     Объявляет — FFormatNamedArguments Arguments;
1678     Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetPathName()))
1679     Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_InvalidDrawscale", "{ActorName} : Invalid DrawScale/DrawScale3D"), Arguments))) ->AddToken(FMapErrorToken::Create(FMapErrors::InvalidDrawscale))
1687 Перебор — for (UActorComponent* ActorComponent : GetComponents())
1689   Если (ActorComponent && ActorComponent->IsRegistered())
1691     Вызывает ActorComponent->CheckForErrors()
```

<a id="sym-1312317"></a>

## AActor::GetReferencedContentObjects

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1696 · function

```
bool AActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 1696–1707

```
1698 Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(GetClass()))
1700   Вызывает Objects.AddUnique(Blueprint)
1702 Иначе
1702   Если (UBlueprintGeneratedClass* BlueprintGeneratedClass = Cast<UBlueprintGeneratedClass>(GetClass()))
1704     Вызывает Objects.AddUnique(BlueprintGeneratedClass)
1706 Возвращает true
```

<a id="sym-1312318"></a>

## AActor::GetSoftReferencedContentObjects

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1709 · function

```
bool AActor::GetSoftReferencedContentObjects(TArray<FSoftObjectPath> & SoftObjects) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1709–1712

```
1711 Возвращает false
```

<a id="sym-1312319"></a>

## AActor::IsDataValid

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1714 · function

```
EDataValidationResult AActor::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 1714–1741

```
1716 Объявляет — bool bSuccess = CheckDefaultSubobjects();
1717 Если (!bSuccess)
1719   Объявляет — FText ErrorMsg = FText::Format(LOCTEXT("IsDataValid_Failed_CheckDefaultSubobjectsInternal", "{0} failed CheckDefaultSubobjectsInternal()"), FText::FromString(GetName()));
1720   Вызывает Context.AddError(ErrorMsg)
1723 Объявляет — EDataValidationResult Result = bSuccess ? EDataValidationResult::Valid : EDataValidationResult::Invalid;
1726 Перебор — for (const UActorComponent* Component : GetComponents())
1728   Если (Component)
1732     Объявляет — EDataValidationResult ComponentResult = Component->IsDataValid(Context);
1733     Если (ComponentResult == EDataValidationResult::Invalid)
1735       Записывает в Result значение EDataValidationResult::Invalid
1740 Возвращает Result
```

<a id="sym-1312320"></a>

## AActor::GetLevelInstanceType

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1743 · function

```
ELevelInstanceType AActor::GetLevelInstanceType() const
```

AST · строки 1743–1752

```
1746 Если (AActor* ParentActor = GetParentActor())
1748   Возвращает ParentActor->GetLevelInstanceType()
1751 Возвращает LevelInstanceType
```

<a id="sym-1312321"></a>

## AActor::GetLevelInstanceFlags

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1754 · function

```
ELevelInstanceFlags AActor::GetLevelInstanceFlags() const
```

AST · строки 1754–1763

```
1757 Если (AActor* ParentActor = GetParentActor())
1759   Возвращает ParentActor->GetLevelInstanceFlags()
1762 Возвращает LevelInstanceFlags
```

<a id="sym-1312322"></a>

## AActor::AddDataLayer

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1768 · function

```
bool AActor::AddDataLayer(const UDataLayerInstance * DataLayerInstance)
```

Возвращает результат DataLayerInstance->AddActor с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1768–1771

```
1770 Возвращает DataLayerInstance->AddActor(this)
```

<a id="sym-1312323"></a>

## AActor::RemoveDataLayer

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1773 · function

```
bool AActor::RemoveDataLayer(const UDataLayerInstance * DataLayerInstance)
```

Возвращает результат DataLayerInstance->RemoveActor с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1773–1776

```
1775 Возвращает DataLayerInstance->RemoveActor(this)
```

<a id="sym-1312324"></a>

## AActor::RemoveAllDataLayers

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1778 · function

```
TArray<const UDataLayerInstance * > AActor::RemoveAllDataLayers()
```

AST · строки 1778–1789

```
1780 Объявляет — TArray<const UDataLayerInstance*> RemovedDataLayerInstances = GetDataLayerInstances();
1781 Если (!RemovedDataLayerInstances.IsEmpty())
1783   Вызывает Modify()
1784   Вызывает RemovedDataLayerInstances.SetNum(Algo::RemoveIf( RemovedDataLayerInstances, [this] (const UDataLayerInstance* DataLayerInstance) { return !DataLayerInstance->RemoveActor(this); }))
1788 Возвращает RemovedDataLayerInstances
```

<a id="sym-1312325"></a>

## AActor::RemoveAllDataLayers::__anon966386980a02

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1785 · function

```
AActor::RemoveAllDataLayers::__anon966386980a02(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 1785–1785

```
1785 Захват лямбды — [this]
1785 Возвращает !DataLayerInstance->RemoveActor(this)
```

<a id="sym-1312326"></a>

## AActor::ResolveDataLayerAssets

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1791 · function

```
TArray<const UDataLayerAsset * > AActor::ResolveDataLayerAssets(const TArray<TSoftObjectPtr<UDataLayerAsset>> & InDataLayerAssets) const
```

AST · строки 1791–1797

```
1793 Объявляет — TArray<const UDataLayerAsset*> ResolvedAssets;
1794 Вызывает ResolvedAssets.Reserve(InDataLayerAssets.Num())
1795 Вызывает Algo::TransformIf(InDataLayerAssets, ResolvedAssets, [](const TSoftObjectPtr<UDataLayerAsset>& DataLayerAsset) { return DataLayerAsset.IsValid(); }, [](const TSoftObjectPtr<UDataLayerAsset>& DataLayerAsset) { return DataLayerAsset.Get(); })
1796 Возвращает ResolvedAssets
```

<a id="sym-1312327"></a>

## AActor::ResolveDataLayerAssets::__anon966386980b02

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1795 · function

```
AActor::ResolveDataLayerAssets::__anon966386980b02(const TSoftObjectPtr<UDataLayerAsset>& DataLayerAsset)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1312327)

<a id="sym-1312328"></a>

## AActor::ResolveDataLayerAssets::__anon966386980c02

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1795 · function

```
AActor::ResolveDataLayerAssets::__anon966386980c02(const TSoftObjectPtr<UDataLayerAsset>& DataLayerAsset)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1312328)

<a id="sym-1312329"></a>

## AActor::ForceLoadDataLayerAssets

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1799 · function

```
void AActor::ForceLoadDataLayerAssets() const
```

AST · строки 1799–1805

```
1801 Перебор — for (const TSoftObjectPtr<UDataLayerAsset>& DataLayerAsset : DataLayerAssets)
1803   Вызывает DataLayerAsset.LoadSynchronous()
```

<a id="sym-1312330"></a>

## AActor::GetDataLayerAssets

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1807 · function

```
TArray<const UDataLayerAsset * > AActor::GetDataLayerAssets(bool bIncludeExternalDataLayerAsset) const
```

AST · строки 1807–1815

```
1809 Объявляет — TArray<const UDataLayerAsset*> ResolveDataLayerAsset = ResolveDataLayerAssets(DataLayerAssets);
1810 Если (bIncludeExternalDataLayerAsset && ExternalDataLayerAsset)
1812   Вызывает ResolveDataLayerAsset.Add(ExternalDataLayerAsset)
1814 Возвращает ResolveDataLayerAsset
```

<a id="sym-1312331"></a>

## AActor::GetDataLayerInstanceNames

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1817 · function

```
TArray<FName> AActor::GetDataLayerInstanceNames() const
```

AST · строки 1817–1827

```
1819 Объявляет — TArray<FName> DataLayerInstanceNames;
1820 Объявляет — TArray<const UDataLayerInstance*> DataLayerInstances = GetDataLayerInstances();
1821 Вызывает DataLayerInstanceNames.Reserve(DataLayerInstances.Num())
1822 Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances)
1824   Вызывает DataLayerInstanceNames.Add(DataLayerInstance->GetFName())
1826 Возвращает DataLayerInstanceNames
```

<a id="sym-1312332"></a>

## AActor::HasExternalContent

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1829 · function

```
bool AActor::HasExternalContent() const
```

AST · строки 1829–1833

```
1831 Вызывает check(!ExternalDataLayerAsset || ExternalDataLayerAsset->GetUID().IsValid())
1832 Возвращает ExternalDataLayerAsset ? true : GetContentBundleGuid().IsValid()
```

<a id="sym-1312333"></a>

## AActor::GetDataLayerInstancesForLevel

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1835 · function

```
TArray<const UDataLayerInstance * > AActor::GetDataLayerInstancesForLevel() const
```

AST · строки 1835–1839

```
1837 Объявляет — const bool bUseLevelContext = true;
1838 Возвращает GetDataLayerInstancesInternal(bUseLevelContext)
```

<a id="sym-1312334"></a>

## AActor::FixupDataLayers

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1841 · function

```
void AActor::FixupDataLayers(bool bRevertChangesOnLockedDataLayer)
```

AST · строки 1841–1973

```
1844 Объявляет — TArray<const UDataLayerAsset*> ResolvedAssets = ResolveDataLayerAssets(DataLayerAssets);
1846 Если (IsTemplate())
1849   Записывает в ExternalDataLayerAsset значение nullptr
1850   Завершает вызов без значения
1853 Если (!SupportsDataLayerType(UDataLayerInstance::StaticClass()))
1855   Вызывает DataLayerAssets.Empty()
1858 Если (ExternalDataLayerAsset && !SupportsDataLayerType(UExternalDataLayerInstance::StaticClass()))
1860   Записывает в ExternalDataLayerAsset значение nullptr
1863 Если (DataLayerAssets.IsEmpty())
1865   Завершает вызов без значения
1869 Если (!GetLevel())
1871   Завершает вызов без значения
1875 Объявляет — UWorld* World = GetWorld();
1876 Если ((GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor)) || (World && (World->IsGameWorld() || (World->WorldType == EWorldType::Inactive))))
1879   Завершает вызов без значения
1884 Объявляет — TSet<TSoftObjectPtr<const UDataLayerAsset>> InvalidDataLayerAssets;
1885 Если (!DataLayerAssets.IsEmpty())
1887   Перебор — for (const UDataLayerInstance* DataLayerInstance : GetDataLayerInstances())
1889     Если (const UExternalDataLayerInstance* RootExternalDataLayerInstance = DataLayerInstance->GetRootExternalDataLayerInstance(); RootExternalDataLayerInstance && (RootExternalDataLayerInstance->GetAsset() != ExternalDataLayerAsset))
1891       Вызывает InvalidDataLayerAssets.Add(DataLayerInstance->GetAsset())
1897 Вызывает DataLayerAssets.SetNum(Algo::RemoveIf(DataLayerAssets, [this, &InvalidDataLayerAssets](const TSoftObjectPtr<UDataLayerAsset>& DataLayerAsset) { return InvalidDataLayerAssets.Contains(DataLayerAsset) || !UDataLayerAsset::CanBeReferencedByActor(DataLayerAsset, this) || // Make sure there are no EDLs in DataLayerAssets (DataLayerAsset.IsValid() && DataLayerAsset->IsA<UExternalDataLayerAsset>()); }))
1906 Объявляет — TSet<TSoftObjectPtr<UDataLayerAsset>> UniqueDataLayerAssets(DataLayerAssets);
1907 Записывает в DataLayerAssets значение UniqueDataLayerAssets.Array()
1910 Объявляет — UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(this);
1911 Если (!DataLayerManager || !DataLayerManager->CanResolveDataLayers())
1913   Завершает вызов без значения
1916 Если (bRevertChangesOnLockedDataLayer)
1918   Объявляет — TArray<const UDataLayerAsset*> ResolvedPreEditChangeAssets = ResolveDataLayerAssets(PreEditChangeDataLayers);
1920   Объявляет — TSet<const UDataLayerAsset*> PreEdit(ResolvedPreEditChangeAssets);
1921   Объявляет — TSet<const UDataLayerAsset*> PostEdit(ResolvedAssets);
1923   Объявляет — auto DifferenceContainsLockedDataLayers = [DataLayerManager](const TSet<const UDataLayerAsset*>& A, const TSet<const UDataLayerAsset*>& B) { TSet<const UDataLayerAsset*> Diff = A.Difference(B); for (const UDataLayerAsset* DataLayerAsset : Diff) { const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstance(DataLayerAsset); if (DataLayerInstance && DataLayerInstance->IsReadOnly()) { return true; } } return false; };
1937   Если (DifferenceContainsLockedDataLayers(PreEdit, PostEdit) || DifferenceContainsLockedDataLayers(PostEdit, PreEdit))
1940     Записывает в DataLayerAssets значение PreEditChangeDataLayers
1944 Объявляет — auto CleanupDataLayers = [this, DataLayerManager](auto& DataLayerArray) { using ArrayType = typename TRemoveReference<decltype(DataLayerArray)>::Type; ArrayType ExistingDataLayer; for (int32 Index = 0; Index < DataLayerArray.Num();) { auto& DataLayer = DataLayerArray[Index]; if (!DataLayerManager->GetDataLayerInstance(DataLayer) || ExistingDataLayer.Contains(DataLayer)) { DataLayerArray.RemoveAtSwap(Index); } else { ExistingDataLayer.Add(DataLayer); ++Index; } } };
1965 Если (IsRunningCookCommandlet())
1968   Объявляет — TArray<const UDataLayerAsset*> CleanedUpDataLayers = ResolveDataLayerAssets(DataLayerAssets);
1969   Вызывает CleanupDataLayers(CleanedUpDataLayers)
1970   Вызывает DataLayerAssets.Empty(CleanedUpDataLayers.Num())
1971   Вызывает Algo::Transform(CleanedUpDataLayers, DataLayerAssets, [](const UDataLayerAsset* DataLayerAsset) { return TSoftObjectPtr<UDataLayerAsset>(const_cast<UDataLayerAsset*>(DataLayerAsset)); })
```

<a id="sym-1312335"></a>

## AActor::FixupDataLayers::__anon966386980d02

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1898 · function

```
AActor::FixupDataLayers::__anon966386980d02(const TSoftObjectPtr<UDataLayerAsset>& DataLayerAsset)
```

Лямбда AST · строки 1898–1903

```
1897 Захват лямбды — [this, &InvalidDataLayerAssets]
1899 Возвращает InvalidDataLayerAssets.Contains(DataLayerAsset) || !UDataLayerAsset::CanBeReferencedByActor(DataLayerAsset, this) || // Make sure there are no EDLs in DataLayerAssets (DataLayerAsset.IsValid() && DataLayerAsset->IsA<UExternalDataLayerAsset>())
```

<a id="sym-1312336"></a>

## AActor::FixupDataLayers::__anon966386980e02

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1924 · function

```
AActor::FixupDataLayers::__anon966386980e02(const TSet<const UDataLayerAsset*>& A, const TSet<const UDataLayerAsset*>& B)
```

Лямбда AST · строки 1924–1935

```
1923 Захват лямбды — [DataLayerManager]
1925 Объявляет — TSet<const UDataLayerAsset*> Diff = A.Difference(B);
1926 Перебор — for (const UDataLayerAsset* DataLayerAsset : Diff)
1928   Объявляет — const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstance(DataLayerAsset);
1929   Если (DataLayerInstance && DataLayerInstance->IsReadOnly())
1931     Возвращает true
1934 Возвращает false
```

<a id="sym-1312337"></a>

## AActor::FixupDataLayers::__anon966386980f02

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1945 · function

```
AActor::FixupDataLayers::__anon966386980f02(auto& DataLayerArray)
```

Лямбда AST · строки 1945–1962

```
1944 Захват лямбды — [this, DataLayerManager]
1946 Операция — using ArrayType = typename TRemoveReference<decltype(DataLayerArray)>::Type;
1948 Объявляет — ArrayType ExistingDataLayer;
1949 Цикл — for (int32 Index = 0; Index < DataLayerArray.Num();)
1951   Объявляет — auto& DataLayer = DataLayerArray[Index];
1952   Если (!DataLayerManager->GetDataLayerInstance(DataLayer) || ExistingDataLayer.Contains(DataLayer))
1954     Вызывает DataLayerArray.RemoveAtSwap(Index)
1956   Иначе
1958     Вызывает ExistingDataLayer.Add(DataLayer)
1959     Операция — ++Index
```

<a id="sym-1312338"></a>

## AActor::FixupDataLayers::__anon966386981002

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1971 · function

```
AActor::FixupDataLayers::__anon966386981002(const UDataLayerAsset* DataLayerAsset)
```

Лямбда AST · строки 1971–1971

```
1971 Захват лямбды — []
1971 Возвращает TSoftObjectPtr<UDataLayerAsset>(const_cast<UDataLayerAsset*>(DataLayerAsset))
```

<a id="sym-1312339"></a>

## AActor::IsPropertyChangedAffectingDataLayers

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1975 · function

```
bool AActor::IsPropertyChangedAffectingDataLayers(FPropertyChangedEvent & PropertyChangedEvent) const
```

AST · строки 1975–1994

```
1977 Если (PropertyChangedEvent.Property != nullptr)
1979   Объявляет — static const FName NAME_DataLayerAssets = GET_MEMBER_NAME_CHECKED(AActor, DataLayerAssets);
1980   Объявляет — static const FName NAME_ExternalDataLayerAsset = GET_MEMBER_NAME_CHECKED(AActor, ExternalDataLayerAsset);
1982   Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
1983   Если (PropertyName == NAME_ExternalDataLayerAsset || (PropertyName == NAME_DataLayerAssets && ((PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet) || (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayClear) || (PropertyChangedEvent.ChangeType == EPropertyChangeType::Duplicate))) )
1990     Возвращает true
1993 Возвращает false
```

<a id="sym-1312340"></a>

## HasComponentForceActorNoDataLayers

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 1996 · function

```
bool HasComponentForceActorNoDataLayers(const AActor * InActor)
```

AST · строки 1996–2004

```
1998 Объявляет — bool bHasComponentForceActorNoDataLayers = false;
1999 Вызывает InActor->ForEachComponent(false, [&bHasComponentForceActorNoDataLayers](const UActorComponent* Component) { bHasComponentForceActorNoDataLayers |= Component->ForceActorNoDataLayers(); })
2003 Возвращает bHasComponentForceActorNoDataLayers
```

<a id="sym-1312341"></a>

## HasComponentForceActorNoDataLayers::__anon966386981102

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 2000 · function

```
HasComponentForceActorNoDataLayers::__anon966386981102(const UActorComponent* Component)
```

Лямбда AST · строки 2000–2002

```
1999 Захват лямбды — [&bHasComponentForceActorNoDataLayers]
2001 Обновляет bHasComponentForceActorNoDataLayers операцией |= с Component->ForceActorNoDataLayers()
```

<a id="sym-1312342"></a>

## AActor::SupportsDataLayerType

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 2006 · function

```
bool AActor::SupportsDataLayerType(TSubclassOf<UDataLayerInstance> InDataLayerType) const
```

AST · строки 2006–2019

```
2008 Объявляет — ULevel* Level = GetLevel();
2009 Объявляет — const bool bIsLevelIsPartitioned = Level ? Level->bIsPartitioned || Level->IsWorldPartitionRuntimeCell() : true;
2010 Объявляет — const bool bHasComponentForceActorNoDataLayers = HasComponentForceActorNoDataLayers(this);
2011 Объявляет — const bool bActorTypeSupportsDataLayerType = InDataLayerType->IsChildOf<UExternalDataLayerInstance>() ? ActorTypeSupportsExternalDataLayer() : ActorTypeSupportsDataLayer();
2013 Возвращает (bIsLevelIsPartitioned && !bHasComponentForceActorNoDataLayers && bActorTypeSupportsDataLayerType && IsPackageExternal() && !FActorEditorUtils::IsABuilderBrush(this) && !GetClass()->GetDefaultObject<AActor>()->bHiddenEd)
```

<a id="sym-1312343"></a>

## AActor::CanAddDataLayer

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 2021 · function

```
bool AActor::CanAddDataLayer(const UDataLayerInstance * InDataLayerInstance,FText * OutReason) const
```

AST · строки 2021–2104

```
2023 Объявляет — auto PassesAssetReferenceFiltering = [](const UObject * InReferencingObject, const UDataLayerAsset * InDataLayerAsset, FText* OutReason) { FAssetReferenceFilterContext AssetReferenceFilterContext; AssetReferenceFilterContext.AddReferencingAsset(FAssetData(InReferencingObject)); TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext); return AssetReferenceFilter.IsValid() ? AssetReferenceFilter->PassesFilter(FAssetData(InDataLayerAsset), OutReason) : true; };
2031 Если (!InDataLayerInstance)
2033   Если (OutReason)
2035     Записывает в *OutReason значение LOCTEXT("CantAddDataLayerInvalidDataLayerInstance", "Invalid data layer instance.")
2037   Возвращает false
2040 Если (!SupportsDataLayerType(InDataLayerInstance->GetClass()))
2042   Если (OutReason)
2044     Записывает в *OutReason значение LOCTEXT("CantAddDataLayerActorDoesntSupportDataLayerType", "Actor doesn't support this data layer type.")
2046   Возвращает false
2049 Если (const UDataLayerAsset* DataLayerAsset = InDataLayerInstance->GetAsset())
2051   Если (!PassesAssetReferenceFiltering(this, DataLayerAsset, OutReason))
2053     Возвращает false
2056   Если (const UExternalDataLayerAsset* InExternalDataLayerAsset = Cast<UExternalDataLayerAsset>(DataLayerAsset))
2058     Если (ContentBundleGuid.IsValid())
2060       Если (OutReason)
2062         Записывает в *OutReason значение LOCTEXT("CantAddDataLayerActorAlreadyAssignedToContentBundle", "Actor is already assigned to a content bundle.")
2064       Возвращает false
2066     Иначе
2066       Если (ExternalDataLayerAsset)
2068         Если (OutReason)
2070           Если (ExternalDataLayerAsset == DataLayerAsset)
2072             Записывает в *OutReason значение LOCTEXT("CantAddDataLayerActorAlreadyAssignedToExternalDataLayer", "Actor is already assigned to this external data layer.")
2074           Иначе
2076             Записывает в *OutReason значение LOCTEXT("CantAddDataLayerActorAlreadyAssignedToAnotherExternalDataLayer", "Actor is already assigned to another external data layer.")
2079         Возвращает false
2082   Иначе
2084     Если (DataLayerAssets.Contains(DataLayerAsset))
2086       Если (OutReason)
2088         Записывает в *OutReason значение LOCTEXT("CantAddDataLayerActorAlreadyAssignedToDataLayer", "Actor is already assigned to this data layer.")
2090       Возвращает false
2094 Иначе
2096   Если (OutReason)
2098     Записывает в *OutReason значение LOCTEXT("CantAddDataLayerInvalidDataLayerAsset", "Invalid data layer asset.")
2100   Возвращает false
2103 Возвращает true
```

<a id="sym-1312344"></a>

## AActor::CanAddDataLayer::__anon966386981202

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 2024 · function

```
AActor::CanAddDataLayer::__anon966386981202(const UObject * InReferencingObject, const UDataLayerAsset * InDataLayerAsset, FText* OutReason)
```

Лямбда AST · строки 2024–2029

```
2023 Захват лямбды — []
2025 Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
2026 Вызывает AssetReferenceFilterContext.AddReferencingAsset(FAssetData(InReferencingObject))
2027 Объявляет — TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext);
2028 Возвращает AssetReferenceFilter.IsValid() ? AssetReferenceFilter->PassesFilter(FAssetData(InDataLayerAsset), OutReason) : true
```

<a id="sym-1312345"></a>

## FAssignActorDataLayer::AddDataLayerAsset

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 2106 · function

```
bool FAssignActorDataLayer::AddDataLayerAsset(AActor * InActor,const UDataLayerAsset * InDataLayerAsset)
```

AST · строки 2106–2130

```
2108 Вызывает check(InDataLayerAsset != nullptr)
2110 Если (const UExternalDataLayerAsset* ExternalDataLayerAsset = Cast<UExternalDataLayerAsset>(InDataLayerAsset))
2112   Если (!InActor->ExternalDataLayerAsset)
2114     Вызывает InActor->Modify()
2115     Записывает в InActor->ExternalDataLayerAsset значение ExternalDataLayerAsset
2116     Возвращает true
2119   Вызывает UE_CLOGF(InActor->ExternalDataLayerAsset != ExternalDataLayerAsset, LogActor, Warning, "Trying to assign external data layer %ls on actor %ls while %ls is already assigned.", *ExternalDataLayerAsset->GetPathName(), *InActor->GetActorNameOrLabel(), *InActor->ExternalDataLayerAsset->GetPathName())
2122 Иначе
2122   Если (!InActor->DataLayerAssets.Contains(InDataLayerAsset))
2124     Вызывает InActor->Modify()
2125     Вызывает InActor->DataLayerAssets.Add(const_cast<UDataLayerAsset*>(InDataLayerAsset))
2126     Возвращает true
2129 Возвращает false
```

<a id="sym-1312346"></a>

## FAssignActorDataLayer::RemoveDataLayerAsset

Source/Runtime/Engine/Private/ActorEditor.cpp, строка 2132 · function

```
bool FAssignActorDataLayer::RemoveDataLayerAsset(AActor * InActor,const UDataLayerAsset * InDataLayerAsset)
```

AST · строки 2132–2150

```
2134 Вызывает check(InDataLayerAsset != nullptr)
2136 Если (InActor->ExternalDataLayerAsset == InDataLayerAsset)
2138   Вызывает InActor->Modify()
2139   Записывает в InActor->ExternalDataLayerAsset значение nullptr
2140   Возвращает true
2142 Иначе
2142   Если (InActor->DataLayerAssets.Contains(InDataLayerAsset))
2144     Вызывает InActor->Modify()
2145     Вызывает InActor->DataLayerAssets.Remove(const_cast<UDataLayerAsset*>(InDataLayerAsset))
2146     Возвращает true
2149 Возвращает false
```

<a id="sym-1312347"></a>

## FScopedActorEditorContextFromActor::FScopedActorEditorContextFromActor

Source/Runtime/Engine/Private/ActorEditorContext/ScopedActorEditorContextFromActor.cpp, строка 8 · function

```
FScopedActorEditorContextFromActor::FScopedActorEditorContextFromActor(AActor * InActor)
```

AST · строки 8–12

```
10 Вызывает UActorEditorContextSubsystem::Get()->PushContext()
11 Вызывает UActorEditorContextSubsystem::Get()->InitializeContextFromActor(InActor)
```

<a id="sym-1312348"></a>

## FScopedActorEditorContextFromActor::~FScopedActorEditorContextFromActor

Source/Runtime/Engine/Private/ActorEditorContext/ScopedActorEditorContextFromActor.cpp, строка 14 · function

```
FScopedActorEditorContextFromActor::~FScopedActorEditorContextFromActor()
```

AST · строки 14–17

```
16 Вызывает UActorEditorContextSubsystem::Get()->PopContext()
```

<a id="sym-1312349"></a>

## FScopedActorEditorContextSetExternalDataLayerAsset::FScopedActorEditorContextSetExternalDataLayerAsset

Source/Runtime/Engine/Private/ActorEditorContext/ScopedActorEditorContextSetExternalDataLayerAsset.cpp, строка 10 · function

```
FScopedActorEditorContextSetExternalDataLayerAsset::FScopedActorEditorContextSetExternalDataLayerAsset(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

AST · строки 10–16

```
12 Объявляет — const bool bDuplicateContext = true;
13 Вызывает UActorEditorContextSubsystem::Get()->PushContext(bDuplicateContext)
14 Объявляет — IDataLayerEditorModule& DataLayerEditorModule = FModuleManager::LoadModuleChecked<IDataLayerEditorModule>("DataLayerEditor");
15 Вызывает DataLayerEditorModule.SetActorEditorContextCurrentExternalDataLayer(InExternalDataLayerAsset)
```

<a id="sym-1312350"></a>

## FScopedActorEditorContextSetExternalDataLayerAsset::~FScopedActorEditorContextSetExternalDataLayerAsset

Source/Runtime/Engine/Private/ActorEditorContext/ScopedActorEditorContextSetExternalDataLayerAsset.cpp, строка 18 · function

```
FScopedActorEditorContextSetExternalDataLayerAsset::~FScopedActorEditorContextSetExternalDataLayerAsset()
```

AST · строки 18–21

```
20 Вызывает UActorEditorContextSubsystem::Get()->PopContext()
```

<a id="sym-1312351"></a>

## FActorEditorUtils::IsABuilderBrush

Source/Runtime/Engine/Private/ActorEditorUtils.cpp, строка 20 · function

```
bool FActorEditorUtils::IsABuilderBrush(const AActor * InActor)
```

AST · строки 20–40

```
22 Объявляет — bool bIsBuilder = false;
23 Ветка препроцессора — #if WITH_EDITOR
24   Если ( InActor && InActor->GetWorld() && !InActor->HasAnyFlags(RF_ClassDefaultObject) )
26     Объявляет — ULevel* ActorLevel = InActor->GetLevel();
27     Если ((ActorLevel != nullptr) && (ActorLevel->Actors.Num() >= 2))
30       Объявляет — ABrush* BuilderBrush = Cast<ABrush>(ActorLevel->Actors[1]);
32       Если ((BuilderBrush != nullptr) && (BuilderBrush->GetBrushComponent() != nullptr) && (BuilderBrush->Brush != nullptr))
34         Записывает в bIsBuilder значение (BuilderBrush == InActor)
39 Возвращает bIsBuilder
```

<a id="sym-1312352"></a>

## FActorEditorUtils::IsABrush

Source/Runtime/Engine/Private/ActorEditorUtils.cpp, строка 42 · function

```
bool FActorEditorUtils::IsABrush(const AActor * InActor)
```

AST · строки 42–45

```
44 Возвращает Cast<ABrush>(InActor) != nullptr
```

<a id="sym-1312353"></a>

## FActorEditorUtils::IsAPreviewOrInactiveActor

Source/Runtime/Engine/Private/ActorEditorUtils.cpp, строка 47 · function

```
bool FActorEditorUtils::IsAPreviewOrInactiveActor(const AActor * InActor)
```

AST · строки 47–51

```
49 Объявляет — UWorld* World = InActor ? InActor->GetWorld() : NULL;
50 Возвращает World && (World->WorldType == EWorldType::EditorPreview || World->WorldType == EWorldType::Inactive)
```

<a id="sym-1312354"></a>

## FActorEditorUtils::GetEditableComponents

Source/Runtime/Engine/Private/ActorEditorUtils.cpp, строка 53 · function

```
void FActorEditorUtils::GetEditableComponents(const AActor * InActor,TArray<UActorComponent * > & OutEditableComponents)
```

AST с фрагментами · строки 53–77

```
55 Перебор — for (UActorComponent* Component : InActor->GetComponents())
57   Если (Component)
59     Ветка препроцессора — #if WITH_EDITOR
60       Если (Component->CreationMethod == EComponentCreationMethod::Native)
63         Если (FComponentEditorUtils::GetPropertyForEditableNativeComponent(Component))
65           Вызывает OutEditableComponents.Add(Component)
68       Иначе
68         Если (Component->CreationMethod == EComponentCreationMethod::Instance)
70           Если (!Component->IsCreatedByConstructionScript())
70             Операция — 
73     Вызывает OutEditableComponents.Add(Component)
```

<a id="sym-1312355"></a>

## FActorEditorUtils::TraverseActorTree_ParentFirst

Source/Runtime/Engine/Private/ActorEditorUtils.cpp, строка 79 · function

```
bool FActorEditorUtils::TraverseActorTree_ParentFirst(AActor * InActor,TFunctionRef<bool (AActor *)> InPredicate,bool bIncludeThisActor)
```

AST · строки 79–104

```
81 Если (!InActor)
83   Возвращает true
86 Если (bIncludeThisActor && !InPredicate(InActor))
88   Возвращает false
91 Если ( InActor->GetRootComponent() )
93   Перебор — for(USceneComponent* ChildComponent : InActor->GetRootComponent()->GetAttachChildren())
95     Объявляет — AActor* ChildActor = ChildComponent ? ChildComponent->GetOwner() : nullptr;
96     Если (ChildActor && ChildActor != InActor && !TraverseActorTree_ParentFirst(ChildActor, InPredicate))
98       Возвращает false
103 Возвращает true
```

<a id="sym-1312356"></a>

## FActorEditorUtils::TraverseActorTree_ChildFirst

Source/Runtime/Engine/Private/ActorEditorUtils.cpp, строка 106 · function

```
bool FActorEditorUtils::TraverseActorTree_ChildFirst(AActor * InActor,TFunctionRef<bool (AActor *)> InPredicate,bool bIncludeThisActor)
```

AST · строки 106–123

```
108 Если (!InActor)
110   Возвращает true
113 Перебор — for (USceneComponent* ChildComponent : InActor->GetRootComponent()->GetAttachChildren())
115   Объявляет — AActor* ChildActor = ChildComponent ? ChildComponent->GetOwner() : nullptr;
116   Если (ChildActor && ChildActor != InActor && !TraverseActorTree_ChildFirst(ChildActor, InPredicate))
118     Возвращает false
122 Возвращает !bIncludeThisActor || InPredicate(InActor)
```

<a id="sym-1312357"></a>

## FActorEditorUtils::ValidateActorName

Source/Runtime/Engine/Private/ActorEditorUtils.cpp, строка 125 · function

```
bool FActorEditorUtils::ValidateActorName(const FText & InName,FText & OutErrorMessage)
```

AST · строки 125–128

```
127 Возвращает ValidateActorLabel(FStringView(InName.ToString()), OutErrorMessage)
```

<a id="sym-1312358"></a>

## FActorEditorUtils::ValidateActorLabel

Source/Runtime/Engine/Private/ActorEditorUtils.cpp, строка 130 · function

```
bool FActorEditorUtils::ValidateActorLabel(FStringView InName,FText & OutErrorMessage)
```

AST · строки 130–153

```
132 Вызывает InName.TrimStartAndEndInline()
134 Если (InName.Len() == 0)
136   Записывает в OutErrorMessage значение LOCTEXT("ValidateActorNameString_Empty", "Actor names cannot be empty")
137   Возвращает false
140 Если (InName.Len() >= NAME_SIZE)
142   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("ValidateActorNameString_TooLong", "Names must be less than {0} characters long."), NAME_SIZE)
143   Возвращает false
146 Если (InName.Compare("None", ESearchCase::IgnoreCase) == 0)
148   Записывает в OutErrorMessage значение LOCTEXT("ValidateActorNameString_ReservedNameNone", "\"None\" is a reserved term and cannot be used for actor names")
149   Возвращает false
152 Возвращает true
```

<a id="sym-1312359"></a>

## FActorEditorUtils::IsActorDisplayable

Source/Runtime/Engine/Private/ActorEditorUtils.cpp, строка 155 · function

```
bool FActorEditorUtils::IsActorDisplayable(const AActor * Actor)
```

AST · строки 155–165

```
157 Возвращает Actor && IsValid(Actor) && // We don't want to show actors that are about to go away
			   Actor->IsEditable() &&									// Only show actors that are allowed to be selected and drawn in editor
			   Actor->IsListedInSceneOutliner() &&
			   !Actor->IsTemplate() &&									// Should never happen, but we never want CDOs displayed
			   !IsABuilderBrush(Actor) &&								// Don't show the builder brush !Actor->IsA(AWorldSettings::StaticClass()) && // Don't show the WorldSettings actor, even though it is technically editable FLevelUtils::IsLevelVisible(Actor->GetLevel())
```

<a id="sym-1312360"></a>

## UActorFolder::Create

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 19 · function

```
UActorFolder * UActorFolder::Create(ULevel * InLevel,const FString & InFolderLabel,UActorFolder * InParent)
```

AST · строки 19–46

```
21 Объявляет — const FGuid NewFolderGuid = FGuid::NewGuid();
24 Объявляет — FString FolderShortName = UActorFolder::StaticClass()->GetName() + TEXT("_UID_") + NewFolderGuid.ToString(EGuidFormats::UniqueObjectGuid);
25 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> GloballyUniqueObjectPath;
26 Обновляет GloballyUniqueObjectPath операцией += с InLevel->GetPathName()
27 Обновляет GloballyUniqueObjectPath операцией += с TEXT(".")
28 Обновляет GloballyUniqueObjectPath операцией += с FolderShortName
30 Объявляет — const bool bIsTransientFolder = (InLevel->IsInstancedLevel() && !InLevel->IsPersistentLevel()) || InLevel->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor);
31 Объявляет — const bool bUseExternalObject = InLevel->IsUsingExternalObjects() && !bIsTransientFolder;
32 Объявляет — const bool bShouldDirtyLevel = !bUseExternalObject;
33 Объявляет — const EObjectFlags Flags = (bIsTransientFolder ? RF_Transient : RF_NoFlags) | RF_Transactional;
35 Объявляет — UPackage* ExternalPackage = bUseExternalObject ? FExternalPackageHelper::CreateExternalPackage(InLevel, *GloballyUniqueObjectPath) : nullptr;
37 Объявляет — UActorFolder* ActorFolder = NewObject<UActorFolder>(InLevel, UActorFolder::StaticClass(), FName(FolderShortName), Flags, nullptr, /*bCopyTransientsFromClassDefaults*/false, /*InstanceGraph*/nullptr, ExternalPackage);
38 Вызывает check(ActorFolder)
39 Записывает в ActorFolder->FolderGuid значение NewFolderGuid
40 Вызывает ActorFolder->SetLabel(InFolderLabel)
41 Вызывает ActorFolder->SetParent(InParent)
42 Вызывает ActorFolder->SetIsInitiallyExpanded(true)
44 Вызывает FLevelActorFoldersHelper::AddActorFolder(InLevel, ActorFolder, bShouldDirtyLevel)
45 Возвращает ActorFolder
```

<a id="sym-1312361"></a>

## UActorFolder::IsAsset

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 48 · function

```
bool UActorFolder::IsAsset() const
```

AST · строки 48–53

```
52 Возвращает IsPackageExternal() && !GetPackage()->HasAnyFlags(RF_Transient) && !HasAnyFlags(RF_Transient | RF_ClassDefaultObject) && !GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor)
```

<a id="sym-1312362"></a>

## UActorFolder::PostLoad

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 55 · function

```
void UActorFolder::PostLoad()
```

AST · строки 55–60

```
57 Вызывает Super::PostLoad()
59 Вызывает FolderLabel.TrimStartAndEndInline()
```

<a id="sym-1312363"></a>

## UActorFolder::GetAssetRegistryTags

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 72 · function

```
void UActorFolder::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 72–82

```
74 Вызывает Super::GetAssetRegistryTags(Context)
76 Вызывает Context.AddTag(FAssetRegistryTag(ActorFolder::NAME_FolderGuid, *FolderGuid.ToString(), FAssetRegistryTag::TT_Hidden))
77 Вызывает Context.AddTag(FAssetRegistryTag(ActorFolder::NAME_ParentFolderGuid, *ParentFolderGuid.ToString(), FAssetRegistryTag::TT_Hidden))
78 Вызывает Context.AddTag(FAssetRegistryTag(ActorFolder::NAME_FolderLabel, *FolderLabel, FAssetRegistryTag::TT_Hidden))
79 Вызывает Context.AddTag(FAssetRegistryTag(ActorFolder::NAME_FolderInitiallyExpanded, bFolderInitiallyExpanded ? TEXT("1") : TEXT("0"), FAssetRegistryTag::TT_Hidden))
80 Вызывает Context.AddTag(FAssetRegistryTag(ActorFolder::NAME_FolderIsDeleted, bIsDeleted ? TEXT("1") : TEXT("0"), FAssetRegistryTag::TT_Hidden))
81 Вызывает Context.AddTag(FAssetRegistryTag(ActorFolder::NAME_OuterPackageName, HasAnyFlags(RF_ClassDefaultObject) ? TEXT("") : *GetOuterULevel()->GetPackage()->GetName(), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1312364"></a>

## UActorFolder::GetAssetRegistryInfoFromPackage

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 84 · function

```
FActorFolderDesc UActorFolder::GetAssetRegistryInfoFromPackage(FName ActorFolderPackageName)
```

AST · строки 84–125

```
86 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
87 Объявляет — FActorFolderDesc ActorFolderDesc;
88 Объявляет — TArray<FAssetData> Assets;
89 Вызывает AssetRegistry.GetAssetsByPackageName(ActorFolderPackageName, Assets, true)
90 Вызывает check(Assets.Num() <= 1)
91 Если (Assets.Num() == 1)
93   Объявляет — const FAssetData& Asset = Assets[0];
94   Объявляет — static const FTopLevelAssetPath NAME_ActorFolder(TEXT("/Script/Engine"), TEXT("ActorFolder"));
95   Вызывает check(Asset.AssetClassPath == NAME_ActorFolder)
97   Объявляет — FString Value;
98   Если (Asset.GetTagValue(ActorFolder::NAME_FolderGuid, Value))
100     Вызывает FGuid::Parse(Value, ActorFolderDesc.FolderGuid)
102   Если (Asset.GetTagValue(ActorFolder::NAME_ParentFolderGuid, Value))
104     Вызывает FGuid::Parse(Value, ActorFolderDesc.ParentFolderGuid)
106   Если (Asset.GetTagValue(ActorFolder::NAME_FolderLabel, Value))
108     Записывает в ActorFolderDesc.FolderLabel значение Value
110   Если (Asset.GetTagValue(ActorFolder::NAME_FolderInitiallyExpanded, Value))
112     Записывает в ActorFolderDesc.bFolderInitiallyExpanded значение (Value == TEXT("1"))
114   Если (Asset.GetTagValue(ActorFolder::NAME_FolderIsDeleted, Value))
116     Записывает в ActorFolderDesc.bFolderIsDeleted значение (Value == TEXT("1"))
118   Если (Asset.GetTagValue(ActorFolder::NAME_OuterPackageName, Value))
120     Записывает в ActorFolderDesc.OuterPackageName значение Value
124 Возвращает ActorFolderDesc
```

<a id="sym-1312365"></a>

## UActorFolder::SetLabel

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 127 · function

```
void UActorFolder::SetLabel(const FString & InFolderLabel)
```

AST · строки 127–138

```
129 Объявляет — FString TrimmedFolderLabel = InFolderLabel.TrimStartAndEnd();
130 Вызывает check(IsValid())
131 Если (!FolderLabel.Equals(TrimmedFolderLabel, ESearchCase::CaseSensitive))
133   Вызывает Modify()
134   Объявляет — FString OldFolderLabel = FolderLabel;
135   Записывает в FolderLabel значение TrimmedFolderLabel
136   Вызывает GetTypedOuter<ULevel>()->OnFolderLabelChanged(this, OldFolderLabel)
```

<a id="sym-1312366"></a>

## UActorFolder::SetIsInitiallyExpanded

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 140 · function

```
void UActorFolder::SetIsInitiallyExpanded(bool bInFolderInitiallyExpanded)
```

AST · строки 140–148

```
142 Вызывает check(IsValid())
143 Если (bFolderInitiallyExpanded != bInFolderInitiallyExpanded)
145   Вызывает Modify()
146   Записывает в bFolderInitiallyExpanded значение bInFolderInitiallyExpanded
```

<a id="sym-1312367"></a>

## UActorFolder::SetParent

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 150 · function

```
void UActorFolder::SetParent(UActorFolder * InParent)
```

AST · строки 150–157

```
152 Если ((this != InParent) && (GetParent() != InParent))
154   Вызывает Modify()
155   Записывает в ParentFolderGuid значение InParent ? InParent->GetGuid() : FGuid()
```

<a id="sym-1312368"></a>

## UActorFolder::GetDisplayName

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 159 · function

```
FString UActorFolder::GetDisplayName() const
```

AST · строки 159–166

```
161 Если (IsMarkedAsDeleted())
163   Возвращает FString::Printf(TEXT("<Deleted> %s"), *GetLabel())
165 Возвращает GetPath().ToString()
```

<a id="sym-1312369"></a>

## UActorFolder::MarkAsDeleted

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 168 · function

```
void UActorFolder::MarkAsDeleted()
```

AST · строки 168–231

```
170 Вызывает Modify()
172 Объявляет — ULevel* Level = GetTypedOuter<ULevel>();
174 Объявляет — auto HasParent = [](UActorFolder* InFolder, UActorFolder* InParent) { UActorFolder* Parent = InFolder->GetParent(/*bSkipDeleted*/false); while (Parent) { if (Parent == InParent) { return true; } Parent = Parent->GetParent(/*bSkipDeleted*/false); } return false; };
188 Объявляет — TArray<UActorFolder*> FoldersToDelete;
189 Объявляет — TMap<UActorFolder*, UActorFolder*> DuplicateFolders;
190 Объявляет — const FName PathToDelete = GetPath();
192 Вызывает Level->ForEachActorFolder([this, Level, PathToDelete, &HasParent, &DuplicateFolders, &FoldersToDelete](UActorFolder* ActorFolder) { if (HasParent(ActorFolder, this)) { // Get child folder new path if parent is deleted FName ChildFolderNewPath = ActorFolder->GetPathInternal(this); if (UActorFolder* ExistingFolder = Level->GetActorFolder(ChildFolderNewPath)) { DuplicateFolders.Add(ActorFolder, ExistingFolder); FoldersToDelete.Add(ActorFolder); } } return true; }, /*bSkipDeleted*/ true)
208 Вызывает FoldersToDelete.Sort([](const UActorFolder& FolderA, const UActorFolder& FolderB) { return FolderB.GetPath().LexicalLess(FolderA.GetPath()); })
213 Перебор — for (UActorFolder* FolderToDelete : FoldersToDelete)
215   Объявляет — UActorFolder* NewParent = DuplicateFolders.FindChecked(FolderToDelete);
217   Объявляет — const FFolder OldFolder = FolderToDelete->GetFolder();
218   Объявляет — const FString NewPath = FString::Printf(TEXT("%s/%s_Duplicate_%s"), *NewParent->GetPath().ToString(), *FolderToDelete->GetLabel(), *FGuid::NewGuid().ToString());
219   Объявляет — const FFolder NewFolder = FFolder(OldFolder.GetRootObject(), FName(NewPath));
220   Вызывает FLevelActorFoldersHelper::RenameFolder(Level, OldFolder, NewFolder)
222   Вызывает FLevelActorFoldersHelper::DeleteFolder(Level, FolderToDelete->GetFolder())
228 Вызывает check(!bIsDeleted)
229 Записывает в bIsDeleted значение true
230 Вызывает Level->OnFolderMarkAsDeleted(this)
```

<a id="sym-1312370"></a>

## UActorFolder::MarkAsDeleted::__anon79950f0d0102

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 175 · function

```
UActorFolder::MarkAsDeleted::__anon79950f0d0102(UActorFolder* InFolder, UActorFolder* InParent)
```

Лямбда AST · строки 175–186

```
174 Захват лямбды — []
176 Объявляет — UActorFolder* Parent = InFolder->GetParent(/*bSkipDeleted*/false);
177 Цикл с условием — while (Parent)
179   Если (Parent == InParent)
181     Возвращает true
183   Записывает в Parent значение Parent->GetParent(/*bSkipDeleted*/false)
185 Возвращает false
```

<a id="sym-1312371"></a>

## UActorFolder::MarkAsDeleted::__anon79950f0d0202

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 193 · function

```
UActorFolder::MarkAsDeleted::__anon79950f0d0202(UActorFolder* ActorFolder)
```

Лямбда AST · строки 193–205

```
192 Захват лямбды — [this, Level, PathToDelete, &HasParent, &DuplicateFolders, &FoldersToDelete]
194 Если (HasParent(ActorFolder, this))
197   Объявляет — FName ChildFolderNewPath = ActorFolder->GetPathInternal(this);
198   Если (UActorFolder* ExistingFolder = Level->GetActorFolder(ChildFolderNewPath))
200     Вызывает DuplicateFolders.Add(ActorFolder, ExistingFolder)
201     Вызывает FoldersToDelete.Add(ActorFolder)
204 Возвращает true
```

<a id="sym-1312372"></a>

## UActorFolder::MarkAsDeleted::__anon79950f0d0302

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 209 · function

```
UActorFolder::MarkAsDeleted::__anon79950f0d0302(const UActorFolder& FolderA, const UActorFolder& FolderB)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — []
210 Возвращает FolderB.GetPath().LexicalLess(FolderA.GetPath())
```

<a id="sym-1312373"></a>

## UActorFolder::GetParent

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 233 · function

```
UActorFolder * UActorFolder::GetParent(bool bSkipDeleted) const
```

AST · строки 233–236

```
235 Возвращает ParentFolderGuid.IsValid() ? GetOuterULevel()->GetActorFolder(ParentFolderGuid, bSkipDeleted) : nullptr
```

<a id="sym-1312374"></a>

## UActorFolder::GetPath

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 238 · function

```
FName UActorFolder::GetPath() const
```

Возвращает результат GetPathInternal с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает GetPathInternal(nullptr)
```

<a id="sym-1312375"></a>

## BuildPath

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 243 · function

```
void BuildPath(TStringBuilder<512> & OutStringBuilder,const UActorFolder * InSkipFolder,const UActorFolder * InCurrentFolder)
```

AST · строки 243–257

```
245 Если (InCurrentFolder)
247   Вызывает BuildPath(OutStringBuilder, InSkipFolder, InCurrentFolder->GetParent())
248   Если (InCurrentFolder != InSkipFolder)
250     Если (OutStringBuilder.Len())
252       Обновляет OutStringBuilder операцией += с TEXT("/")
254     Обновляет OutStringBuilder операцией += с InCurrentFolder->GetLabel()
```

<a id="sym-1312376"></a>

## UActorFolder::GetPathInternal

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 259 · function

```
FName UActorFolder::GetPathInternal(UActorFolder * InSkipFolder) const
```

AST · строки 259–272

```
261 Объявляет — TStringBuilder<512> StringBuilder;
262 Вызывает BuildPath(StringBuilder, InSkipFolder, GetParent())
263 Если (IsValid())
265   Если (StringBuilder.Len())
267     Обновляет StringBuilder операцией += с TEXT("/")
269   Обновляет StringBuilder операцией += с FolderLabel
271 Возвращает FName(*StringBuilder)
```

<a id="sym-1312377"></a>

## UActorFolder::FixupParentFolder

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 274 · function

```
void UActorFolder::FixupParentFolder()
```

AST · строки 274–283

```
276 Если (ParentFolderGuid.IsValid() && !GetOuterULevel()->GetActorFolder(ParentFolderGuid, /*bSkipDeleted*/ false))
280   Вызывает Modify()
281   Вызывает ParentFolderGuid.Invalidate()
```

<a id="sym-1312378"></a>

## UActorFolder::Fixup

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 285 · function

```
void UActorFolder::Fixup()
```

AST · строки 285–297

```
287 Если (!IsMarkedAsDeleted() && ParentFolderGuid.IsValid())
289   Объявляет — UActorFolder* Parent = GetParent();
290   Объявляет — FGuid ValidParentFolderGuid = Parent ? Parent->GetGuid() : FGuid();
291   Если (ParentFolderGuid != ValidParentFolderGuid)
293     Вызывает Modify()
294     Записывает в ParentFolderGuid значение ValidParentFolderGuid
```

<a id="sym-1312379"></a>

## UActorFolder::GetFolder

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 299 · function

```
FFolder UActorFolder::GetFolder() const
```

AST · строки 299–319

```
302 Объявляет — ULevel* OuterLevel = GetOuterULevel();
303 Вызывает check(OuterLevel)
304 Вызывает check(FolderGuid.IsValid())
305 Объявляет — FFolder::FRootObject RootObject = FFolder::GetOptionalFolderRootObject(OuterLevel).Get(FFolder::GetInvalidRootObject());
308 Объявляет — ULevel* RootObjectAssociatedLevel = FFolder::GetRootObjectAssociatedLevel(RootObject);
309 Если (RootObjectAssociatedLevel != OuterLevel)
312   Возвращает FFolder(RootObject, GetPath())
316 Объявляет — FFolder Folder = FFolder(RootObject, FolderGuid);
317 Вызывает check(Folder.GetActorFolder() == this)
318 Возвращает Folder
```

<a id="sym-1312380"></a>

## UActorFolder::SetPackageExternal

Source/Runtime/Engine/Private/ActorFolder.cpp, строка 321 · function

```
void UActorFolder::SetPackageExternal(bool bInExternal,bool bShouldDirty)
```

AST · строки 321–324

```
323 Вызывает FExternalPackageHelper::SetPackagingMode(this, GetOuterULevel(), bInExternal, bShouldDirty)
```

<a id="sym-1312381"></a>

## FActorFolderDesc::FActorFolderDesc

Source/Runtime/Engine/Private/ActorFolderDesc.cpp, строка 13 · function

```
FActorFolderDesc::FActorFolderDesc()
```

AST · строки 13–16

```
14 Инициализирует — : bFolderInitiallyExpanded(true) , bFolderIsDeleted(false)
16 Пустое тело функции.
```

<a id="sym-1312382"></a>

## FActorFolderDesc::GetDisplayName

Source/Runtime/Engine/Private/ActorFolderDesc.cpp, строка 18 · function

```
FString FActorFolderDesc::GetDisplayName() const
```

AST · строки 18–25

```
20 Если (IsFolderDeleted())
22   Возвращает FString::Printf(TEXT("<Deleted> %s"), *GetFolderLabel())
24 Возвращает GetPath()
```

<a id="sym-1312383"></a>

## FActorFolderDesc::GetPath

Source/Runtime/Engine/Private/ActorFolderDesc.cpp, строка 27 · function

```
FString FActorFolderDesc::GetPath() const
```

AST · строки 27–45

```
29 Объявляет — FActorFolderDescsContext Context(*this);
31 Объявляет — TStringBuilder<1024> StringBuilder;
32 Если (!IsFolderDeleted())
34   Обновляет StringBuilder операцией += с GetFolderLabel()
37 Объявляет — const FActorFolderDesc* Parent = Context.GetParentActorFolderDesc(*this);
38 Цикл с условием — while (Parent)
40   Вызывает StringBuilder.Prepend(TEXT("/"))
41   Вызывает StringBuilder.Prepend(Parent->GetFolderLabel())
42   Записывает в Parent значение Context.GetParentActorFolderDesc(*Parent)
44 Возвращает *StringBuilder
```

<a id="sym-1312384"></a>

## FActorFolderDescsContext::FActorFolderDescsContext

Source/Runtime/Engine/Private/ActorFolderDesc.cpp, строка 51 · function

```
FActorFolderDescsContext::FActorFolderDescsContext(const FActorFolderDesc & InActorFolderDesc)
```

AST · строки 51–72

```
53 Объявляет — const FString ActorFoldersRoot = FExternalPackageHelper::GetExternalObjectsPath(InActorFolderDesc.GetOuterPackageName());
54 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
55 Вызывает AssetRegistry.ScanPathsSynchronous({ ActorFoldersRoot }, /*bForceRescan*/false, /*bIgnoreDenyListScanFilters*/false)
56 Объявляет — FARFilter Filter;
57 Записывает в Filter.bRecursivePaths значение true
58 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
59 Вызывает Filter.ClassPaths.Add(UActorFolder::StaticClass()->GetClassPathName())
60 Вызывает Filter.PackagePaths.Add(*ActorFoldersRoot)
61 Объявляет — TArray<FAssetData> Assets;
62 Вызывает AssetRegistry.GetAssets(Filter, Assets)
64 Перебор — for (auto Asset : Assets)
66   Объявляет — FActorFolderDesc ActorFolderDesc = UActorFolder::GetAssetRegistryInfoFromPackage(Asset.PackageName);
67   Если (ActorFolderDesc.GetFolderGuid().IsValid())
69     Вызывает ActorFolders.Add(ActorFolderDesc.GetFolderGuid(), ActorFolderDesc)
```

<a id="sym-1312385"></a>

## FActorFolderDescsContext::GetActorFolderDesc

Source/Runtime/Engine/Private/ActorFolderDesc.cpp, строка 74 · function

```
const FActorFolderDesc * FActorFolderDescsContext::GetActorFolderDesc(const FGuid & InFolderGuid)
```

Возвращает результат ActorFolders.Find с аргументами InFolderGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает ActorFolders.Find(InFolderGuid)
```

<a id="sym-1312386"></a>

## FActorFolderDescsContext::GetParentActorFolderDesc

Source/Runtime/Engine/Private/ActorFolderDesc.cpp, строка 79 · function

```
const FActorFolderDesc * FActorFolderDescsContext::GetParentActorFolderDesc(const FActorFolderDesc & InActorFolderDesc)
```

AST · строки 79–87

```
81 Объявляет — const FActorFolderDesc* Parent = GetActorFolderDesc(InActorFolderDesc.GetParentFolderGuid());
82 Если (Parent && Parent->IsFolderDeleted())
84   Возвращает GetParentActorFolderDesc(*Parent)
86 Возвращает Parent
```

<a id="sym-1312387"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogActorPartitionSubsystem,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1312388"></a>

## FActorPartitionContextHash::Get

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 31 · function

```
uint32 FActorPartitionContextHash::Get(const FGuid & InContentBundleGuid,uint32 InDataLayerEditorContextHash)
```

AST · строки 31–34

```
33 Возвращает InContentBundleGuid.IsValid() ? FCrc::TypeCrc32(InContentBundleGuid, InDataLayerEditorContextHash) : InDataLayerEditorContextHash
```

<a id="sym-1312389"></a>

## FActorPartitionContextHash::Get

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 36 · function

```
uint32 FActorPartitionContextHash::Get(const FGuid & InContentBundleGuid,UWorld * InWorld,const TArray<FName> & InDataLayerInstanceNames)
```

AST · строки 36–40

```
38 Объявляет — FDataLayerEditorContext DataLayerEditorContext(InWorld, InDataLayerInstanceNames);
39 Возвращает Get(InContentBundleGuid, DataLayerEditorContext.GetHash())
```

<a id="sym-1312390"></a>

## FActorPartitionGetParams::FActorPartitionGetParams

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 43 · function

```
FActorPartitionGetParams::FActorPartitionGetParams(const TSubclassOf<APartitionActor> & InActorClass,bool bInCreate,ULevel * InLevelHint,const FVector & InLocationHint,uint32 InGridSize,const FGuid & InGuidHint,bool bInBoundsSearch,TFunctionRef<void (APartitionActor *)> InActorCreated)
```

AST · строки 43–53

```
44 Инициализирует — : ActorClass(InActorClass) , bCreate(bInCreate) , LocationHint(InLocationHint) , LevelHint(InLevelHint) , GuidHint(InGuidHint) , GridSize(InGridSize) , bBoundsSearch(bInBoundsSearch) , ActorCreatedCallback(InActorCreated)
52 Пустое тело функции.
```

<a id="sym-1312391"></a>

## FActorPartitionGridHelper::ForEachIntersectingCell

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 55 · function

```
void FActorPartitionGridHelper::ForEachIntersectingCell(const TSubclassOf<APartitionActor> & InActorClass,const FBox & InBounds,ULevel * InLevel,TFunctionRef<bool (const UActorPartitionSubsystem::FCellCoord &,const FBox &)> InOperation,uint32 InGridSize)
```

AST · строки 55–83

```
57 Объявляет — const uint32 GridSize = InGridSize > 0 ? InGridSize : InActorClass->GetDefaultObject<APartitionActor>()->GetDefaultGridSize(InLevel->GetWorld());
58 Объявляет — const UActorPartitionSubsystem::FCellCoord MinCellCoords = UActorPartitionSubsystem::FCellCoord::GetCellCoord(InBounds.Min, InLevel, GridSize);
59 Объявляет — const UActorPartitionSubsystem::FCellCoord MaxCellCoords = UActorPartitionSubsystem::FCellCoord::GetCellCoord(InBounds.Max, InLevel, GridSize);
61 Цикл — for (int32 z = MinCellCoords.Z; z <= MaxCellCoords.Z; z++)
63   Цикл — for (int32 y = MinCellCoords.Y; y <= MaxCellCoords.Y; y++)
65     Цикл — for (int32 x = MinCellCoords.X; x <= MaxCellCoords.X; x++)
67       Объявляет — UActorPartitionSubsystem::FCellCoord CellCoords(x, y, z, InLevel);
68       Объявляет — const FVector Min = FVector( CellCoords.X * GridSize, CellCoords.Y * GridSize, CellCoords.Z * GridSize );
73       Объявляет — const FVector Max = Min + FVector(GridSize);
74       Объявляет — FBox CellBounds(Min, Max);
76       Если (!InOperation(MoveTemp(CellCoords), MoveTemp(CellBounds)))
78         Завершает вызов без значения
```

<a id="sym-1312392"></a>

## FActorPartitionGridHelper::ForEachIntersectingCell

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 85 · function

```
void FActorPartitionGridHelper::ForEachIntersectingCell(const TSubclassOf<APartitionActor> & InActorClass,const FIntRect & InRect,ULevel * InLevel,TFunctionRef<bool (const UActorPartitionSubsystem::FCellCoord &,const FIntRect &)> InOperation,uint32 InGridSize)
```

AST · строки 85–106

```
87 Объявляет — const uint32 GridSize = InGridSize > 0 ? InGridSize : InActorClass->GetDefaultObject<APartitionActor>()->GetDefaultGridSize(InLevel->GetWorld());
88 Объявляет — const UActorPartitionSubsystem::FCellCoord MinCellCoords = UActorPartitionSubsystem::FCellCoord::GetCellCoord(InRect.Min, InLevel, GridSize);
89 Объявляет — const UActorPartitionSubsystem::FCellCoord MaxCellCoords = UActorPartitionSubsystem::FCellCoord::GetCellCoord(InRect.Max, InLevel, GridSize);
91 Цикл — for (int32 y = MinCellCoords.Y; y <= MaxCellCoords.Y; y++)
93   Цикл — for (int32 x = MinCellCoords.X; x <= MaxCellCoords.X; x++)
95     Объявляет — UActorPartitionSubsystem::FCellCoord CellCoords(x, y, 0, InLevel);
96     Объявляет — const FIntPoint Min = FIntPoint(CellCoords.X * GridSize, CellCoords.Y * GridSize);
97     Объявляет — const FIntPoint Max = Min + FIntPoint(GridSize);
98     Объявляет — FIntRect CellBounds(Min, Max);
100     Если (!InOperation(MoveTemp(CellCoords), MoveTemp(CellBounds)))
102       Завершает вызов без значения
```

<a id="sym-1312393"></a>

## FActorPartitionLevel::FActorPartitionLevel

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 114 · function

```
FActorPartitionLevel::FActorPartitionLevel(UWorld * InWorld)
```

AST · строки 114–118

```
115 Инициализирует — : FBaseActorPartition(InWorld)
117 Записывает в LevelRemovedFromWorldHandle значение FWorldDelegates::LevelRemovedFromWorld.AddRaw(this, &FActorPartitionLevel::OnLevelRemovedFromWorld)
```

<a id="sym-1312394"></a>

## FActorPartitionLevel::~FActorPartitionLevel

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 120 · function

```
FActorPartitionLevel::~FActorPartitionLevel()
```

Передаёт управление FWorldDelegates::LevelRemovedFromWorld.Remove с аргументами LevelRemovedFromWorldHandle. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает FWorldDelegates::LevelRemovedFromWorld.Remove(LevelRemovedFromWorldHandle)
```

<a id="sym-1312395"></a>

## FActorPartitionLevel::GetActorPartitionHash

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 125 · function

```
UActorPartitionSubsystem::FCellCoord FActorPartitionLevel::GetActorPartitionHash(const FActorPartitionGetParams & GetParams) const
```

AST · строки 125–129

```
127 Объявляет — ULevel* SpawnLevel = GetSpawnLevel(GetParams.LevelHint, GetParams.LocationHint);
128 Возвращает UActorPartitionSubsystem::FCellCoord(0, 0, 0, SpawnLevel)
```

<a id="sym-1312396"></a>

## FActorPartitionLevel::GetActor

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 131 · function

```
APartitionActor * FActorPartitionLevel::GetActor(const FActorPartitionIdentifier & InActorPartitionId,bool bInCreate,const UActorPartitionSubsystem::FCellCoord & InCellCoord,uint32 InGridSize,bool bInBoundsSearch,TFunctionRef<void (APartitionActor *)> InActorCreated)
```

AST · строки 131–158

```
133 Вызывает check(InCellCoord.Level)
135 Объявляет — APartitionActor* FoundActor = nullptr;
136 Перебор — for (AActor* Actor : InCellCoord.Level->Actors)
138   Если (APartitionActor* PartitionActor = Cast<APartitionActor>(Actor))
140     Если (PartitionActor->IsA(InActorPartitionId.GetClass()) && (PartitionActor->GetGridGuid() == InActorPartitionId.GetGridGuid()))
142       Записывает в FoundActor значение PartitionActor
143       Выходит из ближайшего цикла или switch — break;
148 Если (!FoundActor && bInCreate)
150   Объявляет — FActorSpawnParameters SpawnParams;
151   Записывает в SpawnParams.OverrideLevel значение InCellCoord.Level
152   Записывает в FoundActor значение CastChecked<APartitionActor>(World->SpawnActor(InActorPartitionId.GetClass(), nullptr, nullptr, SpawnParams))
153   Вызывает InActorCreated(FoundActor)
156 Вызывает check(FoundActor || !bInCreate)
157 Возвращает FoundActor
```

<a id="sym-1312397"></a>

## FActorPartitionLevel::ForEachRelevantActor

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 161 · function

```
void FActorPartitionLevel::ForEachRelevantActor(const TSubclassOf<APartitionActor> & InActorClass,const FBox & IntersectionBounds,TFunctionRef<bool (APartitionActor *)> InOperation) const
```

AST · строки 161–170

```
163 Цикл — for (TActorIterator<APartitionActor> It(World, InActorClass); It; ++It)
165   Если (!InOperation(*It))
167     Завершает вызов без значения
```

<a id="sym-1312398"></a>

## FActorPartitionLevel::OnLevelRemovedFromWorld

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 174 · function

```
void FActorPartitionLevel::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 174–180

```
176 Если (InWorld == World)
178   Вызывает GetOnActorPartitionHashInvalidated().Broadcast(UActorPartitionSubsystem::FCellCoord(0, 0, 0, InLevel))
```

<a id="sym-1312399"></a>

## FActorPartitionLevel::GetSpawnLevel

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 182 · function

```
ULevel * FActorPartitionLevel::GetSpawnLevel(ULevel * InLevelHint,const FVector & InLocationHint) const
```

AST · строки 182–187

```
184 Вызывает check(InLevelHint)
185 Объявляет — ULevel* SpawnLevel = InLevelHint;
186 Возвращает SpawnLevel
```

<a id="sym-1312400"></a>

## FActorPartitionWorldPartition::FActorPartitionWorldPartition

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 198 · function

```
FActorPartitionWorldPartition::FActorPartitionWorldPartition(UWorld * InWorld)
```

AST · строки 198–202

```
199 Инициализирует — : FBaseActorPartition(InWorld)
201 Вызывает check(InWorld->GetWorldPartition())
```

<a id="sym-1312401"></a>

## FActorPartitionWorldPartition::GetActorPartitionHash

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 204 · function

```
UActorPartitionSubsystem::FCellCoord FActorPartitionWorldPartition::GetActorPartitionHash(const FActorPartitionGetParams & GetParams) const
```

AST · строки 204–209

```
206 Объявляет — uint32 GridSize = GetParams.GridSize > 0 ? GetParams.GridSize : GetParams.ActorClass->GetDefaultObject<APartitionActor>()->GetDefaultGridSize(World);
208 Возвращает UActorPartitionSubsystem::FCellCoord::GetCellCoord(GetParams.LocationHint, World->PersistentLevel, GridSize)
```

<a id="sym-1312402"></a>

## FActorPartitionWorldPartition::GetActor

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 211 · function

```
APartitionActor * FActorPartitionWorldPartition::GetActor(const FActorPartitionIdentifier & InActorPartitionId,bool bInCreate,const UActorPartitionSubsystem::FCellCoord & InCellCoord,uint32 InGridSize,bool bInBoundsSearch,TFunctionRef<void (APartitionActor *)> InActorCreated)
```

AST · строки 211–302

```
213 Объявляет — APartitionActor* FoundActor = nullptr;
214 Объявляет — bool bUnloadedActorExists = false;
215 Объявляет — FGuid ContentBundleGuid = UContentBundleEngineSubsystem::Get()->GetEditingContentBundleGuid();
217 Объявляет — auto FindActor = [&FoundActor, &bUnloadedActorExists, &ContentBundleGuid, InCellCoord, InActorPartitionId, InGridSize, ThisWorld = World](const FWorldPartitionActorDescInstance* ActorDescInstance) { const FWorldPartitionActorDesc* ActorDesc = ActorDescInstance->GetActorDesc(); check(ActorDesc->GetActorNativeClass()->IsChildOf(InActorPartitionId.GetClass())); const FPartitionActorDesc* PartitionActorDesc = (const FPartitionActorDesc*)ActorDesc; if ((PartitionActorDesc->GridIndexX == InCellCoord.X) && (PartitionActorDesc->GridIndexY == InCellCoord.Y) && (PartitionActorDesc->GridIndexZ == InCellCoord.Z) && (PartitionActorDesc->GridSize == InGridSize) && (PartitionActorDesc->GridGuid == InActorPartitionId.GetGridGuid()) && (FActorPartitionContextHash::Get(ActorDescInstance->GetContentBundleGuid(), ThisWorld, ActorDescInstance->GetDataLayerInstanceNames().ToArray()) == InActorPartitionId.GetContextHash())) { AActor* DescActor = ActorDescInstance->GetActor(); if (!DescActor) { // Actor exists but is not loaded bUnloadedActorExists = true; return false; } // Skip invalid actors because they will be renamed out of the way later if (IsValidChecked(DescActor)) { FoundActor = CastChecked<APartitionActor>(DescActor); return false; } } return true; };
249 Объявляет — UWorldPartition* WorldPartition = InCellCoord.Level->GetWorldPartition();
250 Вызывает check(WorldPartition)
252 Объявляет — FBox CellBounds = UActorPartitionSubsystem::FCellCoord::GetCellBounds(InCellCoord, InGridSize);
253 Если (bInBoundsSearch)
255   Вызывает FWorldPartitionHelpers::ForEachIntersectingActorDescInstance(WorldPartition, CellBounds, InActorPartitionId.GetClass(), FindActor)
257 Иначе
259   Вызывает FWorldPartitionHelpers::ForEachActorDescInstance(WorldPartition, InActorPartitionId.GetClass(), FindActor)
262 Если (bUnloadedActorExists)
264   Возвращает nullptr
267 Если (!FoundActor && bInCreate)
269   Объявляет — const FString ActorName = APartitionActor::GetActorName(InCellCoord.Level->GetTypedOuter<UWorld>(), InActorPartitionId, InGridSize, InCellCoord.X, InCellCoord.Y, InCellCoord.Z);
271   Объявляет — FActorSpawnParameters SpawnParams;
272   Записывает в SpawnParams.OverrideLevel значение InCellCoord.Level
273   Записывает в SpawnParams.Name значение *ActorName
274   Записывает в SpawnParams.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Required_Fatal
277   Если (UObject* ExistingObject = StaticFindObject(nullptr, InCellCoord.Level, *SpawnParams.Name.ToString()))
279     Объявляет — AActor* ExistingActor = CastChecked<AActor>(ExistingObject);
280     Вызывает check(!IsValidChecked(ExistingActor))
281     Вызывает ExistingActor->Modify()
284     Вызывает ExistingActor->UObject::Rename(nullptr, nullptr, REN_DontCreateRedirectors | REN_DoNotDirty | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
287     Записывает в SpawnParams.OverrideActorGuid значение ExistingActor->GetActorGuid()
290   Объявляет — FVector CellCenter(CellBounds.GetCenter());
291   Записывает в FoundActor значение CastChecked<APartitionActor>(World->SpawnActor(InActorPartitionId.GetClass(), &CellCenter, nullptr, SpawnParams))
292   Вызывает FoundActor->SetGridSize(InGridSize)
293   Вызывает FoundActor->SetLockLocation(true)
295   Вызывает InActorCreated(FoundActor)
297   Вызывает APartitionActor::SetLabelForActor(FoundActor, InActorPartitionId, InGridSize, InCellCoord.X, InCellCoord.Y, InCellCoord.Z)
300 Вызывает check(FoundActor || !bInCreate)
301 Возвращает FoundActor
```

<a id="sym-1312403"></a>

## FActorPartitionWorldPartition::GetActor::__anon7c1bc95c0102

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 218 · function

```
FActorPartitionWorldPartition::GetActor::__anon7c1bc95c0102(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 218–247

```
217 Захват лямбды — [&FoundActor, &bUnloadedActorExists, &ContentBundleGuid, InCellCoord, InActorPartitionId, InGridSize, ThisWorld = World]
219 Объявляет — const FWorldPartitionActorDesc* ActorDesc = ActorDescInstance->GetActorDesc();
220 Вызывает check(ActorDesc->GetActorNativeClass()->IsChildOf(InActorPartitionId.GetClass()))
221 Объявляет — const FPartitionActorDesc* PartitionActorDesc = (const FPartitionActorDesc*)ActorDesc;
223 Если ((PartitionActorDesc->GridIndexX == InCellCoord.X) && (PartitionActorDesc->GridIndexY == InCellCoord.Y) && (PartitionActorDesc->GridIndexZ == InCellCoord.Z) && (PartitionActorDesc->GridSize == InGridSize) && (PartitionActorDesc->GridGuid == InActorPartitionId.GetGridGuid()) && (FActorPartitionContextHash::Get(ActorDescInstance->GetContentBundleGuid(), ThisWorld, ActorDescInstance->GetDataLayerInstanceNames().ToArray()) == InActorPartitionId.GetContextHash()))
230   Объявляет — AActor* DescActor = ActorDescInstance->GetActor();
232   Если (!DescActor)
235     Записывает в bUnloadedActorExists значение true
236     Возвращает false
240   Если (IsValidChecked(DescActor))
242     Записывает в FoundActor значение CastChecked<APartitionActor>(DescActor)
243     Возвращает false
246 Возвращает true
```

<a id="sym-1312404"></a>

## FActorPartitionWorldPartition::ForEachRelevantActor

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 304 · function

```
void FActorPartitionWorldPartition::ForEachRelevantActor(const TSubclassOf<APartitionActor> & InActorClass,const FBox & IntersectionBounds,TFunctionRef<bool (APartitionActor *)> InOperation) const
```

AST · строки 304–319

```
306 Объявляет — UActorPartitionSubsystem* ActorSubsystem = World->GetSubsystem<UActorPartitionSubsystem>();
307 Вызывает FActorPartitionGridHelper::ForEachIntersectingCell(InActorClass, IntersectionBounds, World->PersistentLevel, [&ActorSubsystem, &InActorClass, &IntersectionBounds, &InOperation](const UActorPartitionSubsystem::FCellCoord& InCellCoord, const FBox& InCellBounds) { if (InCellBounds.Intersect(IntersectionBounds)) { const bool bCreate = false; if (auto PartitionActor = ActorSubsystem->GetActor(InActorClass, InCellCoord, bCreate)) { return InOperation(PartitionActor); } } return true; })
```

<a id="sym-1312405"></a>

## FActorPartitionWorldPartition::ForEachRelevantActor::__anon7c1bc95c0202

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 307 · function

```
FActorPartitionWorldPartition::ForEachRelevantActor::__anon7c1bc95c0202(const UActorPartitionSubsystem::FCellCoord& InCellCoord, const FBox& InCellBounds)
```

Лямбда AST · строки 307–318

```
307 Захват лямбды — [&ActorSubsystem, &InActorClass, &IntersectionBounds, &InOperation]
309 Если (InCellBounds.Intersect(IntersectionBounds))
311   Объявляет — const bool bCreate = false;
312   Если (auto PartitionActor = ActorSubsystem->GetActor(InActorClass, InCellCoord, bCreate))
314     Возвращает InOperation(PartitionActor)
317 Возвращает true
```

<a id="sym-1312406"></a>

## UActorPartitionSubsystem::UActorPartitionSubsystem

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 324 · function

```
UActorPartitionSubsystem::UActorPartitionSubsystem()
```

AST · строки 324–325

```
325 Пустое тело функции.
```

<a id="sym-1312407"></a>

## UActorPartitionSubsystem::IsLevelPartition

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 327 · function

```
bool UActorPartitionSubsystem::IsLevelPartition() const
```

AST · строки 327–330

```
329 Возвращает !UWorld::IsPartitionedWorld(GetWorld())
```

<a id="sym-1312408"></a>

## UActorPartitionSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 332 · function

```
bool UActorPartitionSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

AST · строки 332–335

```
334 Возвращает Super::DoesSupportWorldType(WorldType) || WorldType == EWorldType::Inactive || WorldType == EWorldType::EditorPreview
```

<a id="sym-1312409"></a>

## UActorPartitionSubsystem::Initialize

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 338 · function

```
void UActorPartitionSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 338–344

```
340 Вызывает Collection.InitializeDependency<UWorldPartitionSubsystem>()
343 Вызывает InitializeActorPartition()
```

<a id="sym-1312410"></a>

## UActorPartitionSubsystem::Deinitialize

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 347 · function

```
void UActorPartitionSubsystem::Deinitialize()
```

Передаёт управление UninitializeActorPartition без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает UninitializeActorPartition()
```

<a id="sym-1312411"></a>

## UActorPartitionSubsystem::OnWorldPartitionInitialized

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 352 · function

```
void UActorPartitionSubsystem::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

AST · строки 352–359

```
354 Если (InWorldPartition->IsMainWorldPartition())
356   Вызывает UninitializeActorPartition()
357   Вызывает InitializeActorPartition()
```

<a id="sym-1312412"></a>

## UActorPartitionSubsystem::ForEachRelevantActor

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 361 · function

```
void UActorPartitionSubsystem::ForEachRelevantActor(const TSubclassOf<APartitionActor> & InActorClass,const FBox & IntersectionBounds,TFunctionRef<bool (APartitionActor *)> InOperation) const
```

AST · строки 361–367

```
363 Если (ActorPartition)
365   Вызывает ActorPartition->ForEachRelevantActor(InActorClass, IntersectionBounds, InOperation)
```

<a id="sym-1312413"></a>

## UActorPartitionSubsystem::OnActorPartitionHashInvalidated

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 369 · function

```
void UActorPartitionSubsystem::OnActorPartitionHashInvalidated(const FCellCoord & Hash)
```

Передаёт управление PartitionedActors.Remove с аргументами Hash. Сам вызов записан как отдельная инструкция.

AST · строки 369–372

```
371 Вызывает PartitionedActors.Remove(Hash)
```

<a id="sym-1312414"></a>

## UActorPartitionSubsystem::InitializeActorPartition

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 374 · function

```
void UActorPartitionSubsystem::InitializeActorPartition()
```

AST · строки 374–393

```
376 Вызывает check(!ActorPartition)
378 Если (IsLevelPartition())
380   Вызывает ActorPartition.Reset(new FActorPartitionLevel(GetWorld()))
383   Если (GetWorld()->GetPackage()->HasAnyPackageFlags(PKG_NewlyCreated))
385     Вызывает GetWorld()->OnWorldPartitionInitialized().AddUObject(this, &UActorPartitionSubsystem::OnWorldPartitionInitialized)
388 Иначе
390   Вызывает ActorPartition.Reset(new FActorPartitionWorldPartition(GetWorld()))
392 Записывает в ActorPartitionHashInvalidatedHandle значение ActorPartition->GetOnActorPartitionHashInvalidated().AddUObject(this, &UActorPartitionSubsystem::OnActorPartitionHashInvalidated)
```

<a id="sym-1312415"></a>

## UActorPartitionSubsystem::UninitializeActorPartition

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 395 · function

```
void UActorPartitionSubsystem::UninitializeActorPartition()
```

AST · строки 395–405

```
397 Вызывает PartitionedActors.Empty()
398 Если (ActorPartition)
400   Вызывает ActorPartition->GetOnActorPartitionHashInvalidated().Remove(ActorPartitionHashInvalidatedHandle)
403 Записывает в ActorPartition значение nullptr
404 Вызывает GetWorld()->OnWorldPartitionInitialized().RemoveAll(this)
```

<a id="sym-1312416"></a>

## UActorPartitionSubsystem::GetActor

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 407 · function

```
APartitionActor * UActorPartitionSubsystem::GetActor(const FActorPartitionGetParams & GetParams)
```

AST · строки 407–411

```
409 Объявляет — FCellCoord CellCoord = ActorPartition->GetActorPartitionHash(GetParams);
410 Возвращает GetActor(GetParams.ActorClass, CellCoord, GetParams.bCreate, GetParams.GuidHint, GetParams.GridSize, GetParams.bBoundsSearch, GetParams.ActorCreatedCallback)
```

<a id="sym-1312417"></a>

## UActorPartitionSubsystem::GetActor

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 413 · function

```
APartitionActor * UActorPartitionSubsystem::GetActor(const TSubclassOf<APartitionActor> & InActorClass,const FCellCoord & InCellCoords,bool bInCreate,const FGuid & InGuid,uint32 InGridSize,bool bInBoundsSearch,TFunctionRef<void (APartitionActor *)> InActorCreated)
```

AST · строки 413–421

```
415 Объявляет — UWorld* World = GetWorld();
416 Объявляет — FGuid ContentBundleGuid = UContentBundleEngineSubsystem::Get()->GetEditingContentBundleGuid();
417 Объявляет — const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(World);
418 Объявляет — const uint32 DataLayerEditorContextHash = DataLayerManager ? DataLayerManager->GetDataLayerEditorContextHash() : FDataLayerEditorContext::EmptyHash;
419 Объявляет — FActorPartitionIdentifier ActorPartitionId(InActorClass, InGuid, FActorPartitionContextHash::Get(ContentBundleGuid, DataLayerEditorContextHash));
420 Возвращает GetActor(ActorPartitionId, InCellCoords, bInCreate, InGridSize, bInBoundsSearch, InActorCreated)
```

<a id="sym-1312418"></a>

## UActorPartitionSubsystem::GetActor

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 423 · function

```
APartitionActor * UActorPartitionSubsystem::GetActor(const FActorPartitionIdentifier & InActorPartitionId,const FCellCoord & InCellCoords,bool bInCreate,uint32 InGridSize,bool bInBoundsSearch,TFunctionRef<void (APartitionActor *)> InActorCreated)
```

AST · строки 423–462

```
425 Объявляет — UWorld* World = GetWorld();
426 Объявляет — const uint32 GridSize = InGridSize > 0 ? InGridSize : InActorPartitionId.GetClass()->GetDefaultObject<APartitionActor>()->GetDefaultGridSize(World);
427 Объявляет — TMap<FActorPartitionIdentifier, TWeakObjectPtr<APartitionActor>>* ActorsPerId = PartitionedActors.Find(InCellCoords);
428 Объявляет — APartitionActor* FoundActor = nullptr;
429 Если (!ActorsPerId)
431   Записывает в FoundActor значение ActorPartition->GetActor(InActorPartitionId, bInCreate, InCellCoords, GridSize, bInBoundsSearch, InActorCreated)
432   Если (FoundActor)
434     Вызывает PartitionedActors.Add(InCellCoords).Add(InActorPartitionId, FoundActor)
437 Иначе
439   Объявляет — TWeakObjectPtr<APartitionActor>* ActorPtr = ActorsPerId->Find(InActorPartitionId);
440   Если (!ActorPtr || !ActorPtr->IsValid())
442     Записывает в FoundActor значение ActorPartition->GetActor(InActorPartitionId, bInCreate, InCellCoords, GridSize, bInBoundsSearch, InActorCreated)
443     Если (FoundActor)
445       Если (!ActorPtr)
447         Вызывает ActorsPerId->Add(InActorPartitionId, FoundActor)
449       Иначе
451         Записывает в *ActorPtr значение FoundActor
455   Иначе
457     Записывает в FoundActor значение ActorPtr->Get()
461 Возвращает FoundActor
```

<a id="sym-1312419"></a>

## UActorPartitionSubsystem::MoveActorToDataLayers

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 464 · function

```
bool UActorPartitionSubsystem::MoveActorToDataLayers(APartitionActor * InActor,const TArray<UDataLayerInstance * > & InDataLayerInstances)
```

AST · строки 464–616

```
466 Объявляет — auto ChangeActorExternalPackage = [](AActor* InActor, const UPackage* InOldActorPackage, UPackage* InNewActorPackage) { const bool bShouldDirty = true; const bool bLevelPackageWasDirty = InActor->GetLevel()->GetPackage()->IsDirty(); InActor->SetPackageExternal(false, bShouldDirty); // Get all other dependant objects in the old actor package TArray<UObject*> DependantObjects; ForEachObjectWithPackage(InOldActorPackage, [&DependantObjects](UObject* Object) { if (!Cast<UDeletedObjectPlaceholder>(Object) && !Cast<AActor>(Object)) { DependantObjects.Add(Object); } return true; }, EGetObjectsFlags::None, RF_NoFlags, EInternalObjectFlags::Garbage); // Skip garbage objects (like child actors destroyed when de-externalizing the actor) InActor->SetPackageExternal(true, bShouldDirty, InNewActorPackage); check(InNewActorPackage == InActor->GetExternalPackage()); // Move dependant objects into the new actor package for (UObject* DependantObject : DependantObjects) //-V1078 { DependantObject->Rename(nullptr, InNewActorPackage, REN_NonTransactional | REN_DontCreateRedirectors | REN_DoNotDirty); } // Restore level package dirty flag if (!bLevelPackageWasDirty) { InActor->GetLevel()->GetPackage()->SetDirtyFlag(false); } };
500 Если (!InActor->IsPartitionActorNameAffectedByDataLayers())
502   Вызывает UE_LOGF(LogWorldPartition, Warning, "Failed to move actor %ls to Data Layers: Use UDataLayerEditorSubsystem::MoveActorToDataLayers instead.", *InActor->GetName())
503   Возвращает false
506 Объявляет — UWorld* World = InActor->GetWorld();
507 Объявляет — TArray<FName> DataLayerInstanceNames;
508 Вызывает Algo::Transform(InDataLayerInstances, DataLayerInstanceNames, [](UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->GetFName(); })
509 Объявляет — const uint32 DataLayerEditorContextHash = FDataLayerEditorContext(World, DataLayerInstanceNames).GetHash();
510 Объявляет — const FActorPartitionIdentifier ActorPartitionId(InActor->GetClass(), InActor->GetGridGuid(), FActorPartitionContextHash::Get(InActor->GetContentBundleGuid(), DataLayerEditorContextHash));
511 Объявляет — const TUniquePtr<FWorldPartitionActorDesc> ActorDesc = InActor->CreateActorDesc();
512 Объявляет — const FPartitionActorDesc* PartitionActorDesc = (const FPartitionActorDesc*)ActorDesc.Get();
513 Объявляет — const UActorPartitionSubsystem::FCellCoord CellCoord(PartitionActorDesc->GridIndexX, PartitionActorDesc->GridIndexY, PartitionActorDesc->GridIndexZ, InActor->GetLevel());
514 Объявляет — const FString NewActorName = APartitionActor::GetActorName(CellCoord.Level->GetTypedOuter<UWorld>(), ActorPartitionId, InActor->GetGridSize(), CellCoord.X, CellCoord.Y, CellCoord.Z);
515 Объявляет — const FString& OldActorName = InActor->GetName();
518 Если (OldActorName == NewActorName)
520   Возвращает true
524 Объявляет — const UExternalDataLayerAsset* OldExternalDataLayerAsset = InActor->GetExternalDataLayerAsset();
525 Объявляет — const UDataLayerInstance* const* ExternalDataLayerInstance = Algo::FindByPredicate(InDataLayerInstances, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsA<UExternalDataLayerInstance>(); });
526 Объявляет — const UExternalDataLayerInstance* NewExternalDataLayerInstance = ExternalDataLayerInstance ? Cast<UExternalDataLayerInstance>(*ExternalDataLayerInstance) : nullptr;
527 Объявляет — const UExternalDataLayerAsset* NewExternalDataLayerAsset = NewExternalDataLayerInstance ? NewExternalDataLayerInstance->GetExternalDataLayerAsset() : nullptr;
528 Объявляет — constexpr bool bAllowNonUserManaged = true;
529 Объявляет — FMoveToExternalDataLayerParams Params(NewExternalDataLayerInstance, bAllowNonUserManaged);
530 Если ((OldExternalDataLayerAsset != NewExternalDataLayerAsset))
532   Объявляет — FText FailureReason;
533   Если (!FExternalDataLayerHelper::CanMoveActorsToExternalDataLayer({ InActor }, Params, &FailureReason))
535     Вызывает UE_LOGF(LogWorldPartition, Warning, "Can't move actor %ls to External Data Layer. %ls", *InActor->GetName(), *FailureReason.ToString())
536     Возвращает false
541 Объявляет — constexpr bool bCreate = false;
542 Объявляет — constexpr bool bBoundsSearch = false;
543 Если (APartitionActor* ExistingActor = GetActor(ActorPartitionId, CellCoord, bCreate, InActor->GetGridSize(), bBoundsSearch); ExistingActor && (ExistingActor != InActor))
545   Вызывает UE_LOGF(LogEngine, Warning, "Failed to move actor %ls to Data Layers: Another partition actor %ls already exists.", *InActor->GetName(), *ExistingActor->GetName())
546   Возвращает false
550 Объявляет — TMap<FActorPartitionIdentifier, TWeakObjectPtr<APartitionActor>>* ActorsPerId = PartitionedActors.Find(CellCoord);
551 Если (ActorsPerId)
553   Цикл — for (auto It = ActorsPerId->CreateIterator(); It; ++It)
555     Если (It.Value().Get() == InActor)
557       Вызывает It.RemoveCurrent()
558       Выходит из ближайшего цикла или switch — break;
562 Иначе
564   Записывает в ActorsPerId значение &PartitionedActors.Add(CellCoord)
566 Вызывает ActorsPerId->Add(ActorPartitionId, InActor)
569 Если (UObject* ExistingObject = StaticFindObject(nullptr, CellCoord.Level, *NewActorName))
571   Объявляет — AActor* ExistingActor = CastChecked<AActor>(ExistingObject);
572   Вызывает check(!IsValidChecked(ExistingActor))
573   Вызывает ExistingActor->Modify()
576   Вызывает ExistingActor->UObject::Rename(nullptr, nullptr, REN_DontCreateRedirectors | REN_DoNotDirty | REN_NonTransactional)
580 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> NewActorPath;
581 Обновляет NewActorPath операцией += с CellCoord.Level->GetPathName()
582 Обновляет NewActorPath операцией += с TEXT(".")
583 Обновляет NewActorPath операцией += с NewActorName
584 Объявляет — UPackage* NewActorPackage = ULevel::CreateActorPackage(CellCoord.Level->GetPackage(), CellCoord.Level->GetActorPackagingScheme(), *NewActorPath);
587 Объявляет — const UPackage* OldActorPackage = InActor->GetExternalPackage();
588 Вызывает ChangeActorExternalPackage(InActor, OldActorPackage, NewActorPackage)
591 Вызывает InActor->Rename(*NewActorName, nullptr, REN_NonTransactional | REN_DontCreateRedirectors | REN_DoNotDirty)
592 Вызывает APartitionActor::SetLabelForActor(InActor, ActorPartitionId, InActor->GetGridSize(), CellCoord.X, CellCoord.Y, CellCoord.Z)
596 Объявляет — const bool bIncludeExternalDataLayerAsset = false;
597 Перебор — for (const UDataLayerAsset* DataLayerAsset : InActor->GetDataLayerAssets(bIncludeExternalDataLayerAsset))
599   Вызывает FAssignActorDataLayer::RemoveDataLayerAsset(InActor, DataLayerAsset)
602 Если (OldExternalDataLayerAsset != NewExternalDataLayerAsset)
604   Вызывает verify(FExternalDataLayerHelper::MoveActorsToExternalDataLayer({ InActor }, Params))
607 Перебор — for (const UDataLayerInstance* DataLayerInstance : InDataLayerInstances)
609   Если (const UDataLayerAsset* DataLayerAsset = !DataLayerInstance->IsA<UExternalDataLayerInstance>() ? DataLayerInstance->GetAsset() : nullptr)
611     Вызывает FAssignActorDataLayer::AddDataLayerAsset(InActor, DataLayerAsset)
615 Возвращает true
```

<a id="sym-1312420"></a>

## UActorPartitionSubsystem::MoveActorToDataLayers::__anon7c1bc95c0302

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 467 · function

```
UActorPartitionSubsystem::MoveActorToDataLayers::__anon7c1bc95c0302(AActor* InActor, const UPackage* InOldActorPackage, UPackage* InNewActorPackage)
```

Лямбда AST · строки 467–498

```
466 Захват лямбды — []
468 Объявляет — const bool bShouldDirty = true;
469 Объявляет — const bool bLevelPackageWasDirty = InActor->GetLevel()->GetPackage()->IsDirty();
471 Вызывает InActor->SetPackageExternal(false, bShouldDirty)
474 Объявляет — TArray<UObject*> DependantObjects;
475 Вызывает ForEachObjectWithPackage(InOldActorPackage, [&DependantObjects](UObject* Object) { if (!Cast<UDeletedObjectPlaceholder>(Object) && !Cast<AActor>(Object)) { DependantObjects.Add(Object); } return true; }, EGetObjectsFlags::None, RF_NoFlags, EInternalObjectFlags::Garbage)
484 Вызывает InActor->SetPackageExternal(true, bShouldDirty, InNewActorPackage)
485 Вызывает check(InNewActorPackage == InActor->GetExternalPackage())
488 Перебор — for (UObject* DependantObject : DependantObjects) //-V1078
490   Вызывает DependantObject->Rename(nullptr, InNewActorPackage, REN_NonTransactional | REN_DontCreateRedirectors | REN_DoNotDirty)
494 Если (!bLevelPackageWasDirty)
496   Вызывает InActor->GetLevel()->GetPackage()->SetDirtyFlag(false)
```

<a id="sym-1312421"></a>

## UActorPartitionSubsystem::MoveActorToDataLayers::__anon7c1bc95c0302::__anon7c1bc95c0402

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 476 · function

```
UActorPartitionSubsystem::MoveActorToDataLayers::__anon7c1bc95c0302::__anon7c1bc95c0402(UObject* Object)
```

Лямбда AST · строки 476–482

```
475 Захват лямбды — [&DependantObjects]
477 Если (!Cast<UDeletedObjectPlaceholder>(Object) && !Cast<AActor>(Object))
479   Вызывает DependantObjects.Add(Object)
481 Возвращает true
```

<a id="sym-1312422"></a>

## UActorPartitionSubsystem::MoveActorToDataLayers::__anon7c1bc95c0502

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 508 · function

```
UActorPartitionSubsystem::MoveActorToDataLayers::__anon7c1bc95c0502(UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 508–508

```
508 Захват лямбды — []
508 Возвращает DataLayerInstance->GetFName()
```

<a id="sym-1312423"></a>

## UActorPartitionSubsystem::MoveActorToDataLayers::__anon7c1bc95c0602

Source/Runtime/Engine/Private/ActorPartition/ActorPartitionSubsystem.cpp, строка 525 · function

```
UActorPartitionSubsystem::MoveActorToDataLayers::__anon7c1bc95c0602(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 525–525

```
525 Захват лямбды — []
525 Возвращает DataLayerInstance->IsA<UExternalDataLayerInstance>()
```

<a id="sym-1312424"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/ActorPartition/PartitionActor.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPartitionActor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1312425"></a>

## APartitionActor::APartitionActor

Source/Runtime/Engine/Private/ActorPartition/PartitionActor.cpp, строка 20 · function

```
APartitionActor::APartitionActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–29

```
21 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , GridSize(1)
26 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("RootComponent0"));
27 Записывает в RootComponent значение SceneComponent
28 Записывает в RootComponent->Mobility значение EComponentMobility::Static
```

<a id="sym-1312426"></a>

## APartitionActor::CreateClassActorDesc

Source/Runtime/Engine/Private/ActorPartition/PartitionActor.cpp, строка 32 · function

```
TUniquePtr<FWorldPartitionActorDesc> APartitionActor::CreateClassActorDesc() const
```

AST · строки 32–35

```
34 Возвращает TUniquePtr<FWorldPartitionActorDesc>(new FPartitionActorDesc())
```

<a id="sym-1312427"></a>

## APartitionActor::IsUserManaged

Source/Runtime/Engine/Private/ActorPartition/PartitionActor.cpp, строка 37 · function

```
bool APartitionActor::IsUserManaged() const
```

AST · строки 37–51

```
39 Если (!Super::IsUserManaged())
41   Возвращает false
44 Вызывает check(GetLevel())
45 Если (GetLevel()->bIsPartitioned)
47   Возвращает false
50 Возвращает true
```

<a id="sym-1312428"></a>

## APartitionActor::ShouldIncludeGridSizeInName

Source/Runtime/Engine/Private/ActorPartition/PartitionActor.cpp, строка 53 · function

```
bool APartitionActor::ShouldIncludeGridSizeInName(UWorld * InWorld,const FActorPartitionIdentifier & InIdentifier) const
```

AST · строки 53–56

```
55 Возвращает InWorld->GetWorldSettings()->bIncludeGridSizeInNameForPartitionedActors
```

<a id="sym-1312429"></a>

## APartitionActor::GetGridSize

Source/Runtime/Engine/Private/ActorPartition/PartitionActor.cpp, строка 59 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS uint32 APartitionActor::GetGridSize() const
```

AST · строки 59–62

```
61 Возвращает GridSize
```

<a id="sym-1312430"></a>

## APartitionActor::SetGridSize

Source/Runtime/Engine/Private/ActorPartition/PartitionActor.cpp, строка 64 · function

```
void APartitionActor::SetGridSize(uint32 InGridSize)
```

AST · строки 64–72

```
66 Если (InGridSize == 0)
68   Вызывает UE_LOGF(LogPartitionActor, Error, "APartitionActor::SetGridSize() called for actor %ls with grid size == 0. Grid size must be greater than zero.", *GetName())
69   Записывает в InGridSize значение 1
71 Записывает в GridSize значение InGridSize
```

<a id="sym-1312431"></a>

## APartitionActor::GetActorName

Source/Runtime/Engine/Private/ActorPartition/PartitionActor.cpp, строка 75 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FString APartitionActor::GetActorName(UWorld * World,const UClass * Class,const FGuid & GridGuid,const FActorPartitionIdentifier & ActorPartitionId,uint32 GridSize,int32 CellCoordsX,int32 CellCoordsY,int32 CellCoordsZ,uint32 ContextHash)
```

Возвращает результат GetActorName с аргументами World, ActorPartitionId, GridSize, CellCoordsX, CellCoordsY, CellCoordsZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает GetActorName(World, ActorPartitionId, GridSize, CellCoordsX, CellCoordsY, CellCoordsZ)
```

<a id="sym-1312432"></a>

## APartitionActor::GetActorName

Source/Runtime/Engine/Private/ActorPartition/PartitionActor.cpp, строка 80 · function

```
FString APartitionActor::GetActorName(UWorld * World,const FActorPartitionIdentifier & ActorPartitionId,uint32 GridSize,int32 CellCoordsX,int32 CellCoordsY,int32 CellCoordsZ)
```

AST · строки 80–106

```
82 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> ActorNameBuilder;
84 Обновляет ActorNameBuilder операцией += с ActorPartitionId.GetClass()->GetName()
85 Обновляет ActorNameBuilder операцией += с TEXT("_")
87 Если (ActorPartitionId.GetGridGuid().IsValid())
89   Обновляет ActorNameBuilder операцией += с ActorPartitionId.GetGridGuid().ToString(EGuidFormats::Base36Encoded)
90   Обновляет ActorNameBuilder операцией += с TEXT("_")
93 Если (ActorPartitionId.GetClass()->GetDefaultObject<APartitionActor>()->ShouldIncludeGridSizeInName(World, ActorPartitionId))
95   Обновляет ActorNameBuilder операцией += с FString::Printf(TEXT("%d_"), GridSize)
98 Обновляет ActorNameBuilder операцией += с FString::Printf(TEXT("%d_%d_%d"), CellCoordsX, CellCoordsY, CellCoordsZ)
100 Если (ActorPartitionId.GetContextHash() != FActorPartitionIdentifier::EmptyContextHash)
102   Обновляет ActorNameBuilder операцией += с FString::Printf(TEXT("_%X"), ActorPartitionId.GetContextHash())
105 Возвращает ActorNameBuilder.ToString()
```

<a id="sym-1312433"></a>

## APartitionActor::SetLabelForActor

Source/Runtime/Engine/Private/ActorPartition/PartitionActor.cpp, строка 108 · function

```
void APartitionActor::SetLabelForActor(APartitionActor * Actor,const FActorPartitionIdentifier & ActorPartitionId,uint32 GridSize,int32 CellCoordsX,int32 CellCoordsY,int32 CellCoordsZ)
```

AST · строки 108–123

```
111 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> ActorLabelBuilder;
112 Обновляет ActorLabelBuilder операцией += с FString::Printf(TEXT("%s"), *ActorPartitionId.GetClass()->GetName())
113 Если (Actor->ShouldIncludeGridSizeInLabel())
115   Обновляет ActorLabelBuilder операцией += с FString::Printf(TEXT("_%u"), GridSize)
117 Обновляет ActorLabelBuilder операцией += с FString::Printf(TEXT("_%d_%d_%d"), CellCoordsX, CellCoordsY, CellCoordsZ)
118 Если (ActorPartitionId.GetContextHash() != FActorPartitionIdentifier::EmptyContextHash)
120   Обновляет ActorLabelBuilder операцией += с FString::Printf(TEXT("_%X"), ActorPartitionId.GetContextHash())
122 Вызывает Actor->SetActorLabel(*ActorLabelBuilder)
```

<a id="sym-1312434"></a>

## APartitionActor::IsPartitioned

Source/Runtime/Engine/Private/ActorPartition/PartitionActor.cpp, строка 127 · function

```
bool APartitionActor::IsPartitioned(const APartitionActor * Actor)
```

AST · строки 127–174

```
129 Ветка препроцессора — #if WITH_EDITOR
130   Объявляет — int32 NumSeparators = 0;
131   Объявляет — bool bValidClass = false;
132   Объявляет — bool bValidGridSize = !Actor->ShouldIncludeGridSizeInName(Actor->GetWorld(), { Actor->GetClass(), Actor->GetGridGuid(), 0 });
133   Объявляет — bool bValidGridGuid = !Actor->GetGridGuid().IsValid();
134   Объявляет — int32 NumValidCoords = 0;
136   Вызывает UE::String::ParseTokens(Actor->GetName(), TEXT("_"), [&Actor, &NumSeparators, &bValidClass, &bValidGridSize, &bValidGridGuid, &NumValidCoords](FStringView InToken) { switch (NumSeparators) { case 0: bValidClass = Actor->GetClass()->GetName() == InToken; break; case 1: if (!bValidGridGuid) { FGuid Guid; bValidGridGuid = FGuid::ParseExact(InToken, EGuidFormats::Base36Encoded, Guid) && (Guid == Actor->GetGridGuid()); break; } [[fallthrough]]; case 2: if (bValidGridGuid && !bValidGridSize) { bValidGridSize = FCString::Atoi(*FString(InToken)) == Actor->GetGridSize(); break; } [[fallthrough]]; default: NumValidCoords++; break; } NumSeparators++; })
170   Возвращает bValidClass && bValidGridSize && bValidGridGuid && ((NumValidCoords == 3) || (NumValidCoords == 4))
171   Ветка препроцессора — #else
172     Возвращает false
```

<a id="sym-1312435"></a>

## APartitionActor::IsPartitioned::__anonad57e6ad0102

Source/Runtime/Engine/Private/ActorPartition/PartitionActor.cpp, строка 138 · function

```
APartitionActor::IsPartitioned::__anonad57e6ad0102(FStringView InToken)
```

Лямбда AST · строки 138–168

```
137 Захват лямбды — [&Actor, &NumSeparators, &bValidClass, &bValidGridSize, &bValidGridGuid, &NumValidCoords]
139 Выбор ветви — switch (NumSeparators)
141   Ветка 0
142     Записывает в bValidClass значение Actor->GetClass()->GetName() == InToken
143     Выходит из ближайшего цикла или switch — break;
145   Ветка 1
146     Если (!bValidGridGuid)
148       Объявляет — FGuid Guid;
149       Записывает в bValidGridGuid значение FGuid::ParseExact(InToken, EGuidFormats::Base36Encoded, Guid) && (Guid == Actor->GetGridGuid())
150       Выходит из ближайшего цикла или switch — break;
152     Операция — [[fallthrough]];
154   Ветка 2
155     Если (bValidGridGuid && !bValidGridSize)
157       Записывает в bValidGridSize значение FCString::Atoi(*FString(InToken)) == Actor->GetGridSize()
158       Выходит из ближайшего цикла или switch — break;
160     Операция — [[fallthrough]];
162   Ветка default
163     Операция — NumValidCoords++
164     Выходит из ближайшего цикла или switch — break;
167 Операция — NumSeparators++
```

<a id="sym-1312436"></a>

## FActorPrimitiveColorHandler::FActorPrimitiveColorHandler

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 10 · function

```
FActorPrimitiveColorHandler::FActorPrimitiveColorHandler()
```

AST · строки 10–15

```
12 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
13   Вызывает InitActivePrimitiveColorHandler()
```

<a id="sym-1312437"></a>

## FActorPrimitiveColorHandler::InitActivePrimitiveColorHandler

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 17 · function

```
void FActorPrimitiveColorHandler::InitActivePrimitiveColorHandler()
```

AST · строки 17–23

```
19 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
20   Записывает в ActivePrimitiveColorHandlerName значение NAME_None
21   Записывает в ActivePrimitiveColorHandler значение nullptr
```

<a id="sym-1312438"></a>

## FActorPrimitiveColorHandler::Get

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 25 · function

```
FActorPrimitiveColorHandler & FActorPrimitiveColorHandler::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает TLazySingleton<FActorPrimitiveColorHandler>::Get()
```

<a id="sym-1312439"></a>

## FActorPrimitiveColorHandler::RegisterPrimitiveColorHandler

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 30 · function

```
void FActorPrimitiveColorHandler::RegisterPrimitiveColorHandler(FActorPrimitiveColorHandler::FPrimitiveColorHandler & PrimitiveColorHandler)
```

AST · строки 30–36

```
32 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
33   Вызывает check(!Handlers.Contains(PrimitiveColorHandler.HandlerName))
34   Вызывает Handlers.Add(PrimitiveColorHandler.HandlerName, PrimitiveColorHandler)
```

<a id="sym-1312440"></a>

## FActorPrimitiveColorHandler::RegisterPrimitiveColorHandler

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 38 · function

```
void FActorPrimitiveColorHandler::RegisterPrimitiveColorHandler(FName InHandlerName,const FText & InHandlerText,const FGetColorFunc & InHandlerFunc,const FActivateFunc & InActivateFunc,const FText & InHandlerToolTipText)
```

AST · строки 38–42

```
40 Объявляет — FPrimitiveColorHandler Handler{ InHandlerName, InHandlerText, InHandlerToolTipText, true, InHandlerFunc, InActivateFunc };
41 Вызывает RegisterPrimitiveColorHandler(Handler)
```

<a id="sym-1312441"></a>

## FActorPrimitiveColorHandler::RegisterPrimitiveColorHandler

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 44 · function

```
void FActorPrimitiveColorHandler::RegisterPrimitiveColorHandler(FName InHandlerName,const FText & InHandlerText,bool bInAvailalbleInEditor,const FGetColorFunc & InHandlerFunc,const FActivateFunc & InActivateFunc,const FText & InHandlerToolTipText)
```

AST · строки 44–48

```
46 Объявляет — FPrimitiveColorHandler Handler{ InHandlerName, InHandlerText, InHandlerToolTipText, bInAvailalbleInEditor, InHandlerFunc, InActivateFunc };
47 Вызывает RegisterPrimitiveColorHandler(Handler)
```

<a id="sym-1312442"></a>

## FActorPrimitiveColorHandler::UnregisterPrimitiveColorHandler

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 50 · function

```
void FActorPrimitiveColorHandler::UnregisterPrimitiveColorHandler(FName InHandlerName)
```

AST · строки 50–68

```
52 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
53   Вызывает check(!InHandlerName.IsNone())
54   Вызывает check(Handlers.Contains(InHandlerName))
55   Вызывает Handlers.Remove(InHandlerName)
57   Если (InHandlerName == ActivePrimitiveColorHandlerName)
59     Если (ActivePrimitiveColorHandler && ActivePrimitiveColorHandler->DeactivateFunc.IsSet())
61       Вызывает ActivePrimitiveColorHandler->DeactivateFunc()
64     Вызывает InitActivePrimitiveColorHandler()
```

<a id="sym-1312443"></a>

## FActorPrimitiveColorHandler::SetActivePrimitiveColorHandler

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 70 · function

```
bool FActorPrimitiveColorHandler::SetActivePrimitiveColorHandler(FName InHandlerName,UWorld * InWorld)
```

AST · строки 70–95

```
72 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
73   Объявляет — FPrimitiveColorHandler* NewActivePrimitiveColorHandler = Handlers.Find(InHandlerName);
74   Если (NewActivePrimitiveColorHandler != ActivePrimitiveColorHandler)
76     Если (ActivePrimitiveColorHandler && ActivePrimitiveColorHandler->DeactivateFunc.IsSet())
78       Вызывает ActivePrimitiveColorHandler->DeactivateFunc()
81     Записывает в ActivePrimitiveColorHandler значение NewActivePrimitiveColorHandler
82     Записывает в ActivePrimitiveColorHandlerName значение ActivePrimitiveColorHandler ? InHandlerName : NAME_None
84     Если (ActivePrimitiveColorHandler && ActivePrimitiveColorHandler->ActivateFunc.IsSet())
86       Вызывает ActivePrimitiveColorHandler->ActivateFunc()
89     Вызывает RefreshPrimitiveColorHandler(InHandlerName, InWorld)
90     Возвращает true
94 Возвращает false
```

<a id="sym-1312444"></a>

## FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 97 · function

```
void FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler(FName InHandlerName,UWorld * InWorld)
```

AST · строки 97–114

```
99 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
100   Если (ActivePrimitiveColorHandlerName == InHandlerName)
102     Цикл — for (TActorIterator<AActor> It(InWorld); It; ++It)
104       Вызывает It->ForEachComponent<UPrimitiveComponent>(false, [this](UPrimitiveComponent* PrimitiveComponent) { if (PrimitiveComponent->IsRegistered()) { PrimitiveComponent->PushPrimitiveColorToProxy(GetPrimitiveColor(PrimitiveComponent)); } })
```

<a id="sym-1312445"></a>

## FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler::__anon9c034bc70102

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 105 · function

```
FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler::__anon9c034bc70102(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 105–110

```
104 Захват лямбды — [this]
106 Если (PrimitiveComponent->IsRegistered())
108   Вызывает PrimitiveComponent->PushPrimitiveColorToProxy(GetPrimitiveColor(PrimitiveComponent))
```

<a id="sym-1312446"></a>

## FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 116 · function

```
void FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler(FName InHandlerName,const TArray<AActor * > & InActors)
```

AST · строки 116–133

```
118 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
119   Если (ActivePrimitiveColorHandlerName == InHandlerName)
121     Перебор — for (AActor* Actor : InActors)
123       Вызывает Actor->ForEachComponent<UPrimitiveComponent>(false, [this](UPrimitiveComponent* PrimitiveComponent) { if (PrimitiveComponent->IsRegistered()) { PrimitiveComponent->PushPrimitiveColorToProxy(GetPrimitiveColor(PrimitiveComponent)); } })
```

<a id="sym-1312447"></a>

## FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler::__anon9c034bc70202

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 124 · function

```
FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler::__anon9c034bc70202(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 124–129

```
123 Захват лямбды — [this]
125 Если (PrimitiveComponent->IsRegistered())
127   Вызывает PrimitiveComponent->PushPrimitiveColorToProxy(GetPrimitiveColor(PrimitiveComponent))
```

<a id="sym-1312448"></a>

## FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 135 · function

```
void FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler(FName InHandlerName,const TArray<UPrimitiveComponent * > & InPrimitiveComponents)
```

AST · строки 135–149

```
137 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
138   Если (ActivePrimitiveColorHandlerName == InHandlerName)
140     Перебор — for (UPrimitiveComponent* PrimitiveComponent : InPrimitiveComponents)
142       Если (PrimitiveComponent && PrimitiveComponent->IsRegistered())
144         Вызывает PrimitiveComponent->PushPrimitiveColorToProxy(GetPrimitiveColor(PrimitiveComponent))
```

<a id="sym-1312449"></a>

## FActorPrimitiveColorHandler::GetActivePrimitiveColorHandler

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 151 · function

```
FName FActorPrimitiveColorHandler::GetActivePrimitiveColorHandler() const
```

AST · строки 151–158

```
153 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
154   Возвращает ActivePrimitiveColorHandlerName
155   Ветка препроцессора — #else
156     Возвращает NAME_None
```

<a id="sym-1312450"></a>

## FActorPrimitiveColorHandler::GetActivePrimitiveColorHandlerDisplayName

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 160 · function

```
FText FActorPrimitiveColorHandler::GetActivePrimitiveColorHandlerDisplayName() const
```

AST · строки 160–167

```
162 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
163   Возвращает ActivePrimitiveColorHandler != nullptr ? ActivePrimitiveColorHandler->HandlerText : FText()
164   Ветка препроцессора — #else
165     Возвращает FText()
```

<a id="sym-1312451"></a>

## FActorPrimitiveColorHandler::GetRegisteredPrimitiveColorHandlers

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 169 · function

```
void FActorPrimitiveColorHandler::GetRegisteredPrimitiveColorHandlers(TArray<FPrimitiveColorHandler> & OutPrimitiveColorHandlers) const
```

AST · строки 169–174

```
171 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
172   Вызывает Handlers.GenerateValueArray(OutPrimitiveColorHandlers)
```

<a id="sym-1312452"></a>

## FActorPrimitiveColorHandler::GetPrimitiveColor

Source/Runtime/Engine/Private/ActorPrimitiveColorHandler.cpp, строка 176 · function

```
FLinearColor FActorPrimitiveColorHandler::GetPrimitiveColor(const UPrimitiveComponent * InPrimitiveComponent) const
```

AST · строки 176–183

```
178 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
179   Возвращает ActivePrimitiveColorHandler != nullptr ? ActivePrimitiveColorHandler->GetColorFunc(InPrimitiveComponent) : FLinearColor::White
180   Ветка препроцессора — #else
181     Возвращает FLinearColor::White
```

<a id="sym-1312453"></a>

## FArchiveGatherExternalActorRefs::FActorReferenceKeyFuncs::Matches

Source/Runtime/Engine/Private/ActorReferencesUtils.cpp, строка 16 · function

```
bool FArchiveGatherExternalActorRefs::FActorReferenceKeyFuncs::Matches(KeyInitType A,ComparableKey B)
```

Результат определяет оператор == для левого операнда A.Actor и правого операнда B.Actor.

AST · строки 16–19

```
18 Возвращает A.Actor == B.Actor
```

<a id="sym-1312454"></a>

## FArchiveGatherExternalActorRefs::FActorReferenceKeyFuncs::GetKeyHash

Source/Runtime/Engine/Private/ActorReferencesUtils.cpp, строка 21 · function

```
uint32 FArchiveGatherExternalActorRefs::FActorReferenceKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key.Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает GetTypeHash(Key.Actor)
```

<a id="sym-1312455"></a>

## FArchiveGatherExternalActorRefs::FArchiveGatherExternalActorRefs

Source/Runtime/Engine/Private/ActorReferencesUtils.cpp, строка 29 · function

```
FArchiveGatherExternalActorRefs::FArchiveGatherExternalActorRefs(UObject * InRoot,EObjectFlags InRequiredFlags,bool bInRecursive,FActorReferenceSet & InActorReference)
```

AST · строки 29–52

```
30 Инициализирует — : Root(InRoot) , ActorReferences(InActorReference) , EditorOnlyStack(0) , RequiredFlags(InRequiredFlags) , bRecursive(bInRecursive)
37 Вызывает SetIsPersistent(true)
40 Вызывает SetShouldSkipCompilingAssets(true)
43 Вызывает SetIsSaving(true)
45 Записывает в ArIgnoreOuterRef значение true
46 Записывает в ArIsObjectReferenceCollector значение true
47 Записывает в ArShouldSkipBulkData значение true
49 Вызывает SubObjectsState.Add(Root, EReferenceState::Runtime)
51 Вызывает Root->Serialize(*this)
```

<a id="sym-1312456"></a>

## FArchiveGatherExternalActorRefs::operator <<

Source/Runtime/Engine/Private/ActorReferencesUtils.cpp, строка 54 · function

```
FArchive & FArchiveGatherExternalActorRefs::operator <<(UObject * & Obj)
```

Границы Ctags · строки 54–74

```
56 Если (Obj && !Obj->IsTemplate() && !Obj->HasAnyFlags(RF_Transient))
58   Объявляет — EReferenceState& ExistingReferenceState = SubObjectsState.FindOrAdd(Obj, EReferenceState::Unset);
59   Объявляет — const EReferenceState ReferenceState = EditorOnlyStack > 0 ? EReferenceState::EditorOnly : EReferenceState::Runtime;
61   Если (ExistingReferenceState < ReferenceState)
63     Записывает в ExistingReferenceState значение ReferenceState
65     Вызывает HandleObjectReference(Obj)
67     Если (bRecursive || Obj->IsInOuter(Root))
69       Вызывает Obj->Serialize(*this)
73 Возвращает *this
```

<a id="sym-1312457"></a>

## FArchiveGatherExternalActorRefs::operator <<

Source/Runtime/Engine/Private/ActorReferencesUtils.cpp, строка 76 · function

```
FArchive & FArchiveGatherExternalActorRefs::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 76–83

```
78 Если (UObject* Object = Value.Get())
80   Возвращает *this << Object
82 Возвращает *this
```

<a id="sym-1312458"></a>

## FArchiveGatherExternalActorRefs::operator <<

Source/Runtime/Engine/Private/ActorReferencesUtils.cpp, строка 86 · function

```
FArchive & FArchiveGatherExternalActorRefs::operator <<(Verse::VCell * & Cell)
```

Границы Ctags · строки 86–101

```
88 Вызывает AutoRTFM::UnreachableIfClosed()
90 Если (Cell && Cell->GetCppClassInfo()->InstancedCell)
92   Объявляет — bool bIsAlreadyInSet = false;
93   Вызывает VisitedCells.Add(Cell, &bIsAlreadyInSet)
94   Если (!bIsAlreadyInSet)
96     Объявляет — Verse::FAllocationContext Context = Verse::FAllocationContextPromise{};
97     Вызывает Cell->Serialize(Context, *this)
100 Возвращает *this
```

<a id="sym-1312459"></a>

## FArchiveGatherExternalActorRefs::PushSerializedProperty

Source/Runtime/Engine/Private/ActorReferencesUtils.cpp, строка 105 · function

```
void FArchiveGatherExternalActorRefs::PushSerializedProperty(FProperty * InProperty,const bool bIsEditorOnlyProperty)
```

AST · строки 105–109

```
107 Вызывает FArchiveUObject::PushSerializedProperty(InProperty, bIsEditorOnlyProperty)
108 Обновляет EditorOnlyStack операцией += с InProperty->IsEditorOnlyProperty() ? 1 : 0
```

<a id="sym-1312460"></a>

## FArchiveGatherExternalActorRefs::PopSerializedProperty

Source/Runtime/Engine/Private/ActorReferencesUtils.cpp, строка 111 · function

```
void FArchiveGatherExternalActorRefs::PopSerializedProperty(FProperty * InProperty,const bool bIsEditorOnlyProperty)
```

AST · строки 111–116

```
113 Вызывает FArchiveUObject::PopSerializedProperty(InProperty, bIsEditorOnlyProperty)
114 Обновляет EditorOnlyStack операцией -= с InProperty->IsEditorOnlyProperty() ? 1 : 0
115 Вызывает check(EditorOnlyStack >= 0)
```

<a id="sym-1312461"></a>

## FArchiveGatherExternalActorRefs::HandleObjectReference

Source/Runtime/Engine/Private/ActorReferencesUtils.cpp, строка 118 · function

```
void FArchiveGatherExternalActorRefs::HandleObjectReference(UObject * Obj)
```

AST · строки 118–155

```
120 Объявляет — AActor* Actor = Cast<AActor>(Obj);
122 Если (!Actor)
124   Записывает в Actor значение Obj->GetTypedOuter<AActor>()
127 Если (Actor)
129   Объявляет — AActor* TopParentActor = Actor;
130   Цикл с условием — while (TopParentActor->GetParentActor())
132     Записывает в TopParentActor значение TopParentActor->GetParentActor()
135   Вызывает check(TopParentActor)
137   Если (((RequiredFlags == RF_NoFlags) || TopParentActor->HasAnyFlags(RequiredFlags)) && (TopParentActor != Root))
139     Объявляет — bool bWasAlreadyInSetPtr;
140     Объявляет — FActorReference TopParentActorReference;
141     Записывает в TopParentActorReference.Actor значение TopParentActor
142     Объявляет — FActorReference& ActorReference = ActorReferences.FindOrAdd(TopParentActorReference, &bWasAlreadyInSetPtr);
144     Объявляет — const bool bIsEditorOnly = EditorOnlyStack > 0;
145     Если (!bWasAlreadyInSetPtr)
147       Записывает в ActorReference.bIsEditorOnly значение bIsEditorOnly
149     Иначе
151       Обновляет ActorReference.bIsEditorOnly операцией &= с bIsEditorOnly
```

<a id="sym-1312462"></a>

## ActorsReferencesUtils::GetExternalActorReferences

Source/Runtime/Engine/Private/ActorReferencesUtils.cpp, строка 173 · function

```
TArray<AActor * > ActorsReferencesUtils::GetExternalActorReferences(UObject * Root,bool bRecursive)
```

AST с фрагментами · строки 173–178

```
175 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetActorReferences(Root, RF_HasExternalPackage, bRecursive);
177 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1312463"></a>

## ActorsReferencesUtils::GetActorReferences

Source/Runtime/Engine/Private/ActorReferencesUtils.cpp, строка 180 · function

```
TArray<AActor * > ActorsReferencesUtils::GetActorReferences(UObject * Root,EObjectFlags RequiredFlags,bool bRecursive)
```

AST · строки 180–190

```
182 Объявляет — FGetActorReferencesParams Params = FGetActorReferencesParams(Root) .SetRequiredFlags(RequiredFlags) .SetRecursive(bRecursive);
186 Объявляет — TArray<AActor*> Result;
187 Объявляет — const TArray<FActorReference> ActorReferences = GetActorReferences(Params);
188 Вызывает Algo::Transform(ActorReferences, Result, [](const FActorReference& ActorReference) { return ActorReference.Actor; })
189 Возвращает Result
```

<a id="sym-1312464"></a>

## ActorsReferencesUtils::GetActorReferences::__anon3fee86840102

Source/Runtime/Engine/Private/ActorReferencesUtils.cpp, строка 188 · function

```
ActorsReferencesUtils::GetActorReferences::__anon3fee86840102(const FActorReference& ActorReference)
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — []
188 Возвращает ActorReference.Actor
```

<a id="sym-1312465"></a>

## ActorsReferencesUtils::GetActorReferences

Source/Runtime/Engine/Private/ActorReferencesUtils.cpp, строка 192 · function

```
TArray<ActorsReferencesUtils::FActorReference> ActorsReferencesUtils::GetActorReferences(const FGetActorReferencesParams & InParams)
```

AST · строки 192–197

```
194 Объявляет — FArchiveGatherExternalActorRefs::FActorReferenceSet Result;
195 Объявляет — FArchiveGatherExternalActorRefs Ar(InParams.Root, InParams.RequiredFlags, InParams.bRecursive, Result);
196 Возвращает Result.Array()
```

<a id="sym-1312466"></a>

## AActor::GetNetPriority

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 48 · function

```
float AActor::GetNetPriority(const FVector & ViewPos,const FVector & ViewDir,AActor * Viewer,AActor * ViewTarget,UActorChannel * InChannel,float Time,bool bLowBandwidth)
```

AST · строки 48–92

```
50 Если (bNetUseOwnerRelevancy && Owner)
53   Возвращает Owner->GetNetPriority(ViewPos, ViewDir, Viewer, ViewTarget, InChannel, Time, bLowBandwidth)
56 Если (ViewTarget && (this == ViewTarget || GetInstigator() == ViewTarget))
59   Обновляет Time операцией *= с 4.f
61 Иначе
61   Если (!IsHidden() && GetRootComponent() != NULL)
64     Объявляет — FVector Dir = GetActorLocation() - ViewPos;
65     Объявляет — float DistSq = Dir.SizeSquared();
68     Если ((ViewDir | Dir) < 0.f)
70       Если (DistSq > NEARSIGHTTHRESHOLDSQUARED)
72         Обновляет Time операцией *= с 0.2f
74       Иначе
74         Если (DistSq > CLOSEPROXIMITYSQUARED)
76           Обновляет Time операцией *= с 0.4f
79     Иначе
79       Если ((DistSq < FARSIGHTTHRESHOLDSQUARED) && (FMath::Square(ViewDir | Dir) > 0.5f * DistSq))
83         Обновляет Time операцией *= с 2.f
85       Иначе
85         Если (DistSq > MEDSIGHTTHRESHOLDSQUARED)
87           Обновляет Time операцией *= с 0.4f
91 Возвращает NetPriority * Time
```

<a id="sym-1312467"></a>

## AActor::GetReplayPriority

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 94 · function

```
float AActor::GetReplayPriority(const FVector & ViewPos,const FVector & ViewDir,class AActor * Viewer,AActor * ViewTarget,UActorChannel * const InChannel,float Time)
```

AST · строки 94–132

```
96 Если (ViewTarget && (this == ViewTarget || GetInstigator() == ViewTarget))
99   Обновляет Time операцией *= с 10.0f
101 Иначе
101   Если (!IsHidden() && GetRootComponent() != NULL)
104     Объявляет — FVector Dir = GetActorLocation() - ViewPos;
105     Объявляет — float DistSq = Dir.SizeSquared();
108     Если (DistSq < CLOSEPROXIMITYSQUARED)
110       Обновляет Time операцией *= с 4.0f
112     Иначе
112       Если (DistSq < NEARSIGHTTHRESHOLDSQUARED)
114         Обновляет Time операцией *= с 3.0f
116       Иначе
116         Если (DistSq < MEDSIGHTTHRESHOLDSQUARED)
118           Обновляет Time операцией *= с 2.4f
120         Иначе
120           Если (DistSq < FARSIGHTTHRESHOLDSQUARED)
122             Обновляет Time операцией *= с 0.8f
124           Иначе
126             Обновляет Time операцией *= с 0.2f
131 Возвращает NetPriority * Time
```

<a id="sym-1312468"></a>

## AActor::GetNetDormancy

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 134 · function

```
bool AActor::GetNetDormancy(const FVector & ViewPos,const FVector & ViewDir,AActor * Viewer,AActor * ViewTarget,UActorChannel * InChannel,float Time,bool bLowBandwidth)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–138

```
137 Возвращает false
```

<a id="sym-1312469"></a>

## AActor::PreNetReceive

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 140 · function

```
void AActor::PreNetReceive()
```

AST · строки 140–146

```
142 Записывает в ActorReplication::SavedbHidden значение IsHidden()
143 Записывает в ActorReplication::SavedOwner значение Owner
144 Записывает в ActorReplication::SavedbRepPhysics значение GetReplicatedMovement().bRepPhysics
145 Записывает в ActorReplication::SavedRole значение GetLocalRole()
```

<a id="sym-1312470"></a>

## AActor::PostNetReceive

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 148 · function

```
void AActor::PostNetReceive()
```

AST · строки 148–174

```
150 Если (!bNetCheckedInitialPhysicsState)
153   Вызывает SyncReplicatedPhysicsSimulation()
154   Записывает в ActorReplication::SavedbRepPhysics значение GetReplicatedMovement().bRepPhysics
155   Записывает в bNetCheckedInitialPhysicsState значение true
158 Вызывает ExchangeB(bHidden, ActorReplication::SavedbHidden)
159 Вызывает Exchange(Owner, ActorReplication::SavedOwner)
161 Если (IsHidden() != ActorReplication::SavedbHidden)
163   Вызывает SetActorHiddenInGame(ActorReplication::SavedbHidden)
165 Если (Owner != ActorReplication::SavedOwner)
167   Вызывает SetOwner(ActorReplication::SavedOwner)
170 Если (GetLocalRole() != ActorReplication::SavedRole)
172   Вызывает PostNetReceiveRole()
```

<a id="sym-1312471"></a>

## AActor::PostNetReceiveRole

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 176 · function

```
void AActor::PostNetReceiveRole()
```

AST · строки 176–178

```
177 Пустое тело функции.
```

<a id="sym-1312472"></a>

## AActor::OnRep_ReplicatedMovement

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 182 · function

```
void AActor::OnRep_ReplicatedMovement()
```

AST · строки 182–275

```
187 Если (!IsReplicatingMovement())
189   Завершает вызов без значения
192 Объявляет — const FRepMovement& LocalRepMovement = GetReplicatedMovement();
194 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
195   Если (CVarDrawDebugRepMovement->GetInt() > 0)
197     Объявляет — FColor DebugColor = FColor::Green;
198     Если (LocalRepMovement.bRepPhysics)
200       Выбор ветви — switch (GetPhysicsReplicationMode())
202         Ветка EPhysicsReplicationMode::PredictiveInterpolation
203           Записывает в DebugColor значение FColor::Yellow
204           Выходит из ближайшего цикла или switch — break;
205         Ветка EPhysicsReplicationMode::Resimulation
206           Записывает в DebugColor значение FColor::Red
207           Выходит из ближайшего цикла или switch — break;
208         Ветка EPhysicsReplicationMode::Default
209           Записывает в DebugColor значение FColor::Cyan
210           Выходит из ближайшего цикла или switch — break;
211         Ветка EPhysicsReplicationMode::None
212         Ветка default
213           Записывает в DebugColor значение FColor::Black
214           Выходит из ближайшего цикла или switch — break;
217     Вызывает DrawDebugCapsule(GetWorld(), LocalRepMovement.Location, FMath::Max(GetSimpleCollisionHalfHeight(), 25.0f), FMath::Max(GetSimpleCollisionRadius(), 25.0f), LocalRepMovement.Rotation.Quaternion(), DebugColor, false, 1.f)
221 Если (RootComponent)
223   Если (ActorReplication::SavedbRepPhysics != LocalRepMovement.bRepPhysics)
226     Вызывает SyncReplicatedPhysicsSimulation()
233   Вызывает RootComponent->OnReceiveReplicatedState(LocalRepMovement.Location, LocalRepMovement.Rotation.Quaternion(), LocalRepMovement.LinearVelocity, LocalRepMovement.AngularVelocity)
235   Если (LocalRepMovement.bRepPhysics)
238     Ветка препроцессора — #if DO_GUARD_SLOW
239       Если (!RootComponent->IsSimulatingPhysics())
241         Вызывает UE_LOGF(LogNet, Warning, "IsSimulatingPhysics() returned false during physics replication for %ls", *GetName())
245     Объявляет — UPrimitiveComponent* RootPrimComp = Cast<UPrimitiveComponent>(RootComponent);
246     Если (!RootPrimComp || !RootPrimComp->IsWelded())
248       Вызывает PostNetReceivePhysicState()
251   Иначе
254     Если (!RootComponent->GetAttachParent())
256       Если (GetLocalRole() == ROLE_SimulatedProxy)
258         Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
259           Если (LocalRepMovement.Location.ContainsNaN())
261             Вызывает logOrEnsureNanError(TEXT("AActor::OnRep_ReplicatedMovement found NaN in ReplicatedMovement.Location"))
263           Если (LocalRepMovement.Rotation.ContainsNaN())
265             Вызывает logOrEnsureNanError(TEXT("AActor::OnRep_ReplicatedMovement found NaN in ReplicatedMovement.Rotation"))
269         Вызывает PostNetReceiveVelocity(LocalRepMovement.LinearVelocity)
270         Вызывает PostNetReceiveLocationAndRotation()
```

<a id="sym-1312473"></a>

## AActor::PostNetReceiveLocationAndRotation

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 277 · function

```
void AActor::PostNetReceiveLocationAndRotation()
```

AST · строки 277–286

```
279 Объявляет — const FRepMovement& LocalRepMovement = GetReplicatedMovement();
280 Объявляет — FVector NewLocation = FRepMovement::RebaseOntoLocalOrigin(LocalRepMovement.Location, this);
282 Если ( RootComponent && RootComponent->IsRegistered() && (NewLocation != GetActorLocation() || LocalRepMovement.Rotation != GetActorRotation()) )
284   Вызывает SetActorLocationAndRotation(NewLocation, LocalRepMovement.Rotation, /*bSweep=*/ false)
```

<a id="sym-1312474"></a>

## AActor::PostNetReceiveVelocity

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 288 · function

```
void AActor::PostNetReceiveVelocity(const FVector & NewVelocity)
```

AST · строки 288–302

```
290 Объявляет — const FPhysicsPredictionSettings& PhysicsPredictionSettings = UPhysicsSettings::Get()->PhysicsPrediction;
291 Если (PhysicsPredictionSettings.bEnablePhysicsPrediction)
294   Если (RootComponent && RootComponent->IsRegistered() && (NewVelocity != GetVelocity()))
296     Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(RootComponent))
298       Вызывает PrimitiveComponent->SetPhysicsLinearVelocity(NewVelocity)
```

<a id="sym-1312475"></a>

## AActor::PostNetReceivePhysicState

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 304 · function

```
void AActor::PostNetReceivePhysicState()
```

AST · строки 304–314

```
306 Объявляет — UPrimitiveComponent* RootPrimComp = Cast<UPrimitiveComponent>(RootComponent);
307 Если (RootPrimComp)
309   Объявляет — const FRepMovement& ThisReplicatedMovement = GetReplicatedMovement();
310   Объявляет — FRigidBodyState NewState;
311   Вызывает ThisReplicatedMovement.CopyTo(NewState, this)
312   Вызывает RootPrimComp->SetRigidBodyReplicatedTarget(NewState, NAME_None, ThisReplicatedMovement.ServerFrame, ThisReplicatedMovement.ServerPhysicsHandle)
```

<a id="sym-1312476"></a>

## AActor::SetFakeNetPhysicsState

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 316 · function

```
void AActor::SetFakeNetPhysicsState(bool bShouldSleep)
```

AST · строки 316–353

```
318 Если (!IsNetMode(ENetMode::NM_Client))
320   Завершает вызов без значения
323 Если (!IsReplicatingMovement())
325   Завершает вызов без значения
328 Если (GetPhysicsReplicationMode() != EPhysicsReplicationMode::PredictiveInterpolation)
330   Завершает вызов без значения
333 Объявляет — UPrimitiveComponent* RootPrimComp = Cast<UPrimitiveComponent>(RootComponent);
334 Если (RootPrimComp)
336   Объявляет — FRigidBodyState RBState;
337   Вызывает RootPrimComp->GetRigidBodyState(RBState)
339   Обновляет RBState.Flags операцией |= с ERigidBodyFlags::NeedsUpdate
340   Обновляет RBState.Flags операцией |= с ERigidBodyFlags::RepPhysics
342   Если (bShouldSleep)
344     Обновляет RBState.Flags операцией |= с ERigidBodyFlags::Sleeping
347     Записывает в RBState.AngVel значение FVector::ZeroVector
348     Записывает в RBState.LinVel значение FVector::ZeroVector
351   Вызывает RootPrimComp->SetRigidBodyReplicatedTarget(RBState, NAME_None, /*ServerFrame*/ INDEX_NONE, INDEX_NONE)
```

<a id="sym-1312477"></a>

## AActor::SyncReplicatedPhysicsSimulation

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 355 · function

```
void AActor::SyncReplicatedPhysicsSimulation()
```

AST · строки 355–381

```
357 Объявляет — const FRepMovement& LocalRepMovement = GetReplicatedMovement();
359 Если (IsReplicatingMovement() && RootComponent && (RootComponent->IsSimulatingPhysics() != LocalRepMovement.bRepPhysics))
361   Объявляет — UPrimitiveComponent* RootPrimComp = Cast<UPrimitiveComponent>(RootComponent);
362   Если (RootPrimComp)
364     Вызывает RootPrimComp->SetSimulatePhysics(LocalRepMovement.bRepPhysics)
366     Если (!LocalRepMovement.bRepPhysics)
368       Если (UWorld* World = GetWorld())
370         Если (FPhysScene* PhysScene = World->GetPhysicsScene())
372           Если (IPhysicsReplication* PhysicsReplication = PhysScene->GetPhysicsReplication())
374             Вызывает PhysicsReplication->RemoveReplicatedTarget(RootPrimComp)
```

<a id="sym-1312478"></a>

## AActor::IsWithinNetRelevancyDistance

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 383 · function

```
bool AActor::IsWithinNetRelevancyDistance(const FVector & SrcLocation) const
```

AST · строки 383–386

```
385 Возвращает FVector::DistSquared(SrcLocation, GetActorLocation()) < GetNetCullDistanceSquared()
```

<a id="sym-1312479"></a>

## AActor::IsNetRelevantFor

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 388 · function

```
bool AActor::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

AST · строки 388–419

```
390 Если (bAlwaysRelevant || IsOwnedBy(ViewTarget) || IsOwnedBy(RealViewer) || this == ViewTarget || ViewTarget == GetInstigator())
392   Возвращает true
394 Иначе
394   Если (bNetUseOwnerRelevancy && Owner)
396     Возвращает Owner->IsNetRelevantFor(RealViewer, ViewTarget, SrcLocation)
398   Иначе
398     Если (bOnlyRelevantToOwner)
400       Возвращает false
402     Иначе
402       Если (RootComponent && RootComponent->GetAttachParent() && RootComponent->GetAttachParent()->GetOwner() && (Cast<USkeletalMeshComponent>(RootComponent->GetAttachParent()) || (RootComponent->GetAttachParent()->GetOwner() == Owner)))
404         Возвращает RootComponent->GetAttachParent()->GetOwner()->IsNetRelevantFor(RealViewer, ViewTarget, SrcLocation)
406       Иначе
406         Если (IsHidden() && (!RootComponent || !RootComponent->IsCollisionEnabled()))
408           Возвращает false
411 Если (!RootComponent)
413   Вызывает UE_LOGF(LogNet, Warning, "Actor %ls / %ls has no root component in AActor::IsNetRelevantFor. (Make bAlwaysRelevant=true?)", *GetClass()->GetName(), *GetName() )
414   Возвращает false
417 Возвращает !GetDefault<AGameNetworkManager>()->bUseDistanceBasedRelevancy || IsWithinNetRelevancyDistance(SrcLocation)
```

<a id="sym-1312480"></a>

## AActor::IsReplayRelevantFor

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 421 · function

```
bool AActor::IsReplayRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation,const float CullDistanceOverrideSq) const
```

Возвращает результат IsNetRelevantFor с аргументами RealViewer, ViewTarget, SrcLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает IsNetRelevantFor(RealViewer, ViewTarget, SrcLocation)
```

<a id="sym-1312481"></a>

## AActor::GatherCurrentMovement

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 426 · function

```
void AActor::GatherCurrentMovement()
```

AST · строки 426–553

```
428 Если (IsReplicatingMovement() || (RootComponent && RootComponent->GetAttachParent()))
430   Объявляет — bool bWasAttachmentModified = false;
431   Объявляет — bool bWasRepMovementModified = false;
433   Объявляет — AActor* OldAttachParent = AttachmentReplication.AttachParent;
434   Объявляет — USceneComponent* OldAttachComponent = AttachmentReplication.AttachComponent;
436   Записывает в AttachmentReplication.AttachParent значение nullptr
437   Записывает в AttachmentReplication.AttachComponent значение nullptr
439   Объявляет — UPrimitiveComponent* RootPrimComp = Cast<UPrimitiveComponent>(GetRootComponent());
440   Если (RootPrimComp && RootPrimComp->IsSimulatingPhysics())
442     Объявляет — const bool bPrevRepPhysics = ReplicatedMovement.bRepPhysics;
444     Объявляет — const bool bShouldUsePhysicsReplicationCache = GetPhysicsReplicationMode() != EPhysicsReplicationMode::Default;
445     Объявляет — bool bFoundInCache = false;
447     Объявляет — UWorld* World = GetWorld();
448     Объявляет — int ServerFrame = 0;
449     Если (bShouldUsePhysicsReplicationCache && World && !World->IsRecordingClientReplay())
451       Если (FPhysScene_Chaos* Scene = static_cast<FPhysScene_Chaos*>(World->GetPhysicsScene()))
453         Если (const FRigidBodyState* FoundState = Scene->GetStateFromReplicationCache(RootPrimComp, /*OUT*/ServerFrame))
455           Если (ReplicatedMovement.ServerFrame != ServerFrame)
457             Вызывает ReplicatedMovement.FillFrom(*FoundState, this, ServerFrame)
458             Записывает в bWasRepMovementModified значение true
460           Записывает в bFoundInCache значение true
465     Если (!bFoundInCache)
468       Объявляет — FRigidBodyState RBState;
469       Вызывает RootPrimComp->GetRigidBodyState(RBState)
470       Вызывает ReplicatedMovement.FillFrom(RBState, this, ServerFrame)
471       Записывает в bWasRepMovementModified значение true
476     Записывает в ReplicatedMovement.bRepPhysics значение !RootPrimComp->IsWelded()
479     Если (bPrevRepPhysics != ReplicatedMovement.bRepPhysics)
481       Вызывает UpdateReplicatePhysicsCondition()
482       Записывает в bWasRepMovementModified значение true
485     Если (GbSendPhysicsAttachRep)
487       Если (RootComponent->GetAttachParent() != nullptr)
491         Записывает в AttachmentReplication.AttachParent значение RootComponent->GetAttachParentActor()
492         Если (AttachmentReplication.AttachParent != nullptr)
494           Записывает в AttachmentReplication.LocationOffset значение RootComponent->GetRelativeLocation()
495           Записывает в AttachmentReplication.RotationOffset значение RootComponent->GetRelativeRotation()
496           Записывает в AttachmentReplication.RelativeScale3D значение RootComponent->GetRelativeScale3D()
497           Записывает в AttachmentReplication.AttachComponent значение RootComponent->GetAttachParent()
498           Записывает в AttachmentReplication.AttachSocket значение RootComponent->GetAttachSocketName()
501           Записывает в bWasAttachmentModified значение true
506   Иначе
506     Если (RootComponent != nullptr)
509       Если (RootComponent->GetAttachParent() != nullptr)
513         Записывает в AttachmentReplication.AttachParent значение RootComponent->GetAttachParentActor()
514         Если (AttachmentReplication.AttachParent != nullptr)
516           Записывает в AttachmentReplication.LocationOffset значение RootComponent->GetRelativeLocation()
517           Записывает в AttachmentReplication.RotationOffset значение RootComponent->GetRelativeRotation()
518           Записывает в AttachmentReplication.RelativeScale3D значение RootComponent->GetRelativeScale3D()
519           Записывает в AttachmentReplication.AttachComponent значение RootComponent->GetAttachParent()
520           Записывает в AttachmentReplication.AttachSocket значение RootComponent->GetAttachSocketName()
523           Записывает в bWasAttachmentModified значение true
526       Иначе
528         Записывает в ReplicatedMovement.Location значение FRepMovement::RebaseOntoZeroOrigin(RootComponent->GetComponentLocation(), this)
529         Записывает в ReplicatedMovement.Rotation значение RootComponent->GetComponentRotation()
530         Записывает в ReplicatedMovement.LinearVelocity значение GetVelocity()
531         Записывает в ReplicatedMovement.AngularVelocity значение FVector::ZeroVector
534         Записывает в bWasRepMovementModified значение true
537       Записывает в bWasRepMovementModified значение (bWasRepMovementModified || ReplicatedMovement.bRepPhysics)
538       Записывает в ReplicatedMovement.bRepPhysics значение false
541   Если (bWasRepMovementModified)
543     Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AActor, ReplicatedMovement, this)
546   Если (bWasAttachmentModified || OldAttachParent != AttachmentReplication.AttachParent || OldAttachComponent != AttachmentReplication.AttachComponent)
550     Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AActor, AttachmentReplication, this)
```

<a id="sym-1312482"></a>

## AActor::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 555 · function

```
void AActor::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 555–582

```
557 Объявляет — UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(GetClass());
558 Если (BPClass != NULL)
560   Вызывает BPClass->GetLifetimeBlueprintReplicationList(OutLifetimeProps)
563 Объявляет — FDoRepLifetimeParams SharedParams;
564 Записывает в SharedParams.bIsPushBased значение true
566 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AActor, bReplicateMovement, SharedParams)
567 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AActor, Role, SharedParams)
568 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AActor, RemoteRole, SharedParams)
569 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AActor, Owner, SharedParams)
570 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AActor, bHidden, SharedParams)
571 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AActor, bTearOff, SharedParams)
572 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AActor, bCanBeDamaged, SharedParams)
573 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AActor, Instigator, SharedParams)
575 Объявляет — constexpr bool bUsePushModel = true;
577 Объявляет — FDoRepLifetimeParams AttachmentReplicationParams{COND_Custom, REPNOTIFY_Always, bUsePushModel};
578 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AActor, AttachmentReplication, AttachmentReplicationParams)
580 Объявляет — FDoRepLifetimeParams ReplicatedMovementParams{COND_SimulatedOrPhysics, REPNOTIFY_Always, bUsePushModel};
581 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AActor, ReplicatedMovement, ReplicatedMovementParams)
```

<a id="sym-1312483"></a>

## AActor::GetReplicatedCustomConditionState

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 584 · function

```
void AActor::GetReplicatedCustomConditionState(FCustomPropertyConditionState & OutActiveState) const
```

AST · строки 584–590

```
586 Вызывает Super::GetReplicatedCustomConditionState(OutActiveState)
588 Вызывает DOREPCUSTOMCONDITION_ACTIVE_FAST(AActor, AttachmentReplication, RootComponent && !RootComponent->GetIsReplicated())
589 Вызывает DOREPCUSTOMCONDITION_ACTIVE_FAST(AActor, ReplicatedMovement, IsReplicatingMovement())
```

<a id="sym-1312484"></a>

## AActor::ReplicateSubobjects

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 592 · function

```
bool AActor::ReplicateSubobjects(UActorChannel * Channel,FOutBunch * Bunch,FReplicationFlags * RepFlags)
```

AST · строки 592–628

```
594 Вызывает check(Channel)
595 Вызывает check(Bunch)
596 Вызывает check(RepFlags)
598 Объявляет — bool WroteSomething = false;
600 Перебор — for (UActorComponent* ActorComp : ReplicatedComponents)
602   Если (ActorComp && ActorComp->GetReplicationCondition() != COND_Never)
604     Ветка препроцессора — #if SUBOBJECT_TRANSITION_VALIDATION
605       Если (UActorChannel::CanIgnoreDeprecatedReplicateSubObjects() && !ActorComp->IsUsingRegisteredSubObjectList())
608         Переходит к следующей итерации — continue;
612     Вызывает UActorChannel::SetCurrentSubObjectOwner(ActorComp)
613     Обновляет WroteSomething операцией |= с ActorComp->ReplicateSubobjects(Channel, Bunch, RepFlags)
615     Ветка препроцессора — #if SUBOBJECT_TRANSITION_VALIDATION
616       Если (UActorChannel::CanIgnoreDeprecatedReplicateSubObjects())
619         Переходит к следующей итерации — continue;
623     Вызывает UActorChannel::SetCurrentSubObjectOwner(this)
624     Обновляет WroteSomething операцией |= с Channel->ReplicateSubobject(ActorComp, *Bunch, *RepFlags)
627 Возвращает WroteSomething
```

<a id="sym-1312485"></a>

## AActor::AllowActorComponentToReplicate

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 630 · function

```
ELifetimeCondition AActor::AllowActorComponentToReplicate(const UActorComponent * ComponentToReplicate) const
```

Возвращает результат ComponentToReplicate->GetReplicationCondition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–633

```
632 Возвращает ComponentToReplicate->GetReplicationCondition()
```

<a id="sym-1312486"></a>

## AActor::SetReplicatedComponentNetCondition

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 635 · function

```
void AActor::SetReplicatedComponentNetCondition(const UActorComponent * ReplicatedComponent,ELifetimeCondition NetCondition)
```

AST · строки 635–651

```
637 Вызывает checkf(HasActorBegunPlay(), TEXT("Can only set a netcondition after BeginPlay. %s setting for %s"), *GetName(), *ReplicatedComponent->GetName())
639 Если (FReplicatedComponentInfo* ComponentInfo = ReplicatedComponentsInfo.FindByKey(ReplicatedComponent))
641   Если (NetCondition != ComponentInfo->NetCondition)
643     Вызывает UE::Net::FReplicationSystemUtil::SetNetConditionForActorComponent(ReplicatedComponent, NetCondition)
644     Записывает в ComponentInfo->NetCondition значение NetCondition
647 Иначе
649   Вызывает ensureMsgf(false, TEXT("Tried to set a netcondition on a replicated component not part of the list yet, netcondition will be ignored. %s setting for %s"), *GetName(), *ReplicatedComponent->GetName())
```

<a id="sym-1312487"></a>

## AActor::AddComponentForReplication

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 653 · function

```
void AActor::AddComponentForReplication(UActorComponent * Component)
```

Передаёт управление AddComponentForReplication с аргументами Component, EAddComponentForReplicationBehavior::Immediate. Сам вызов записан как отдельная инструкция.

AST · строки 653–656

```
655 Вызывает AddComponentForReplication(Component, EAddComponentForReplicationBehavior::Immediate)
```

<a id="sym-1312488"></a>

## AActor::AddComponentForReplication

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 658 · function

```
void AActor::AddComponentForReplication(UActorComponent * Component,EAddComponentForReplicationBehavior Type)
```

AST · строки 658–709

```
660 Объявляет — constexpr EObjectFlags CDOFlags = RF_ClassDefaultObject | RF_ArchetypeObject;
661 Если (ActorHasBegunPlay == EActorBeginPlayState::HasNotBegunPlay || HasAnyFlags(CDOFlags))
663   Завершает вызов без значения
666 Если (Component->bWantsInitializeComponent && !Component->HasBeenInitialized())
668   Завершает вызов без значения
671 Объявляет — const ELifetimeCondition NetCondition = AllowActorComponentToReplicate(Component);
674 Если (Component->CreationMethod == EComponentCreationMethod::UserConstructionScript && !Component->IsNameStableForNetworking())
676   Вызывает ensureMsgf(Component->GetArchetype() == Component->GetClass()->GetDefaultObject(), TEXT("Replicated component %s::%s was added dynamically outside the construction script. This is not well supported and the component on the client will be initialized using the wrong archetype."), *GetName(), *Component->GetName())
680 Вызывает ensureMsgf(ReplicatedComponents.Find(Component)!=INDEX_NONE, TEXT("AActor::AddComponentForReplication %s::%s but the componenbt was not found in the ReplicatedComponents list."), *GetName(), *Component->GetName())
682 Объявляет — FReplicatedComponentInfo* ComponentInfo = ReplicatedComponentsInfo.FindByKey(Component);
683 Если (!ComponentInfo)
685   Вызывает ReplicatedComponentsInfo.Emplace(FReplicatedComponentInfo(Component, NetCondition))
687 Иначе
690   Записывает в ComponentInfo->NetCondition значение NetCondition
693 Если (!Component->IsReadyForReplication())
695   Вызывает Component->ReadyForReplication()
698 Если (NetCondition != COND_Never)
700   Если (Type == EAddComponentForReplicationBehavior::Immediate)
702     Вызывает UE::Net::FReplicationSystemUtil::StartReplicatingActorComponent(this, Component)
704   Иначе
704     Если (Type == EAddComponentForReplicationBehavior::Deferred)
706       Вызывает UE::Net::FDeferredReplicationSystemCalls::StartReplicatingActorComponentDefer(this, Component)
```

<a id="sym-1312489"></a>

## AActor::RemoveReplicatedComponent

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 711 · function

```
void AActor::RemoveReplicatedComponent(UActorComponent * Component)
```

AST · строки 711–722

```
713 Объявляет — int32 Index = ReplicatedComponentsInfo.IndexOfByKey(Component);
714 Если (Index != INDEX_NONE)
716   Вызывает ReplicatedComponentsInfo.RemoveAtSwap(Index)
717   Если (HasAuthority())
719     Вызывает UE::Net::FReplicationSystemUtil::StopReplicatingActorComponent(Component)
```

<a id="sym-1312490"></a>

## AActor::AddReplicatedSubObject

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 724 · function

```
void AActor::AddReplicatedSubObject(UObject * SubObject,ELifetimeCondition NetCondition)
```

AST · строки 724–753

```
726 Если ( !IsValid(SubObject) )
728   Вызывает ensureMsgf(false, TEXT("Ignoring AddReplicatedSubObject for %s. Invalid pointer received."), *GetNameSafe(this))
729   Завершает вызов без значения
732 Если (SubObject->HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
734   Вызывает ensureMsgf(false, TEXT("AddReplicatedSubObject cannot replicate %s for %s. Archetypes or CDO's cannot be replicated subobject's."), *GetNameSafe(SubObject), *GetNameSafe(this))
735   Завершает вызов без значения
738 Вызывает ensureMsgf(IsUsingRegisteredSubObjectList(), TEXT("%s is registering subobjects but bReplicateUsingRegisteredSubObjectList is false. Without the flag set to true the registered subobjects will not be replicated."), *GetName())
740 Объявляет — FSubObjectRegistry::EResult Result = ReplicatedSubObjects.AddSubObjectUnique(SubObject, NetCondition);
742 Вызывает UE_CLOGF(Result == FSubObjectRegistry::EResult::NewEntry, LogNetSubObject, Verbose, "%ls (0x%p) added replicated subobject %ls (0x%p) [%ls]", *GetName(), this, *SubObject->GetName(), SubObject, *StaticEnum<ELifetimeCondition>()->GetValueAsString(NetCondition))
746 Вызывает ensureMsgf(Result != FSubObjectRegistry::EResult::NetConditionConflict, TEXT("%s(0x%p) Registered subobject %s (0x%p) again with a different net condition. Active [%s] New [%s]. New condition will be ignored"), *GetName(), this, *SubObject->GetName(), SubObject, *StaticEnum<ELifetimeCondition>()->GetValueAsString(ReplicatedSubObjects.GetNetCondition(SubObject)), *StaticEnum<ELifetimeCondition>()->GetValueAsString(NetCondition))
749 Если (GetIsReplicated() && (ActorHasBegunPlay != EActorBeginPlayState::HasNotBegunPlay))
751   Вызывает UE::Net::FReplicationSystemUtil::StartReplicatingActorSubObject(this, SubObject, NetCondition)
```

<a id="sym-1312491"></a>

## AActor::RemoveReplicatedSubObjectFromList

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 755 · function

```
bool AActor::RemoveReplicatedSubObjectFromList(UObject * SubObject)
```

AST · строки 755–762

```
757 Вызывает check(SubObject)
758 Объявляет — const bool bWasRemoved = ReplicatedSubObjects.RemoveSubObject(SubObject);
760 Вызывает UE_CLOGF(bWasRemoved, LogNetSubObject, Verbose, "%ls (0x%p) removed replicated subobject %ls (0x%p)", *GetName(), this, *SubObject->GetName(), SubObject)
761 Возвращает bWasRemoved
```

<a id="sym-1312492"></a>

## AActor::RemoveReplicatedSubObject

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 764 · function

```
void AActor::RemoveReplicatedSubObject(UObject * SubObject)
```

AST · строки 764–771

```
766 Объявляет — const bool bWasRemoved = RemoveReplicatedSubObjectFromList(SubObject);
767 Если (bWasRemoved && HasAuthority())
769   Вызывает UE::Net::FReplicationSystemUtil::StopReplicatingActorSubObject(this, SubObject)
```

<a id="sym-1312493"></a>

## AActor::DestroyReplicatedSubObjectOnRemotePeers

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 773 · function

```
void AActor::DestroyReplicatedSubObjectOnRemotePeers(UObject * SubObject)
```

AST · строки 773–800

```
775 Вызывает check(SubObject)
777 Если (!HasAuthority())
780   Завершает вызов без значения
783 Вызывает UE_LOGF(LogNetSubObject, Verbose, "%ls (0x%p) requested to Delete replicated subobject: %ls (0x%p)", *GetName(), this, *SubObject->GetName(), SubObject)
785 Если (FWorldContext* const Context = GEngine->GetWorldContextFromWorld(GetWorld()))
787   Перебор — for (const FNamedNetDriver& Driver : Context->ActiveNetDrivers)
789     Если (Driver.NetDriver)
791       Вызывает Driver.NetDriver->DeleteSubObjectOnClients(this, SubObject)
796 Если (IsUsingRegisteredSubObjectList())
798   Вызывает RemoveReplicatedSubObjectFromList(SubObject)
```

<a id="sym-1312494"></a>

## AActor::DestroyReplicatedSubObjectOnRemotePeers

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 802 · function

```
void AActor::DestroyReplicatedSubObjectOnRemotePeers(UActorComponent * OwnerComponent,UObject * SubObject)
```

AST · строки 802–829

```
804 Вызывает check(SubObject)
806 Если (!HasAuthority())
809   Завершает вызов без значения
812 Вызывает UE_LOGF(LogNetSubObject, Verbose, "%ls::%ls (0x%p) requested to Delete replicated subobject: %ls (0x%p)", *GetName(), *OwnerComponent->GetName(), OwnerComponent, *SubObject->GetName(), SubObject)
814 Если (FWorldContext* const Context = GEngine->GetWorldContextFromWorld(GetWorld()))
816   Перебор — for (const FNamedNetDriver& Driver : Context->ActiveNetDrivers)
818     Если (Driver.NetDriver)
820       Вызывает Driver.NetDriver->DeleteSubObjectOnClients(this, SubObject)
825 Если (OwnerComponent->IsUsingRegisteredSubObjectList())
827   Вызывает RemoveActorComponentReplicatedSubObjectFromList(OwnerComponent, SubObject)
```

<a id="sym-1312495"></a>

## AActor::TearOffReplicatedSubObjectOnRemotePeers

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 831 · function

```
void AActor::TearOffReplicatedSubObjectOnRemotePeers(UActorComponent * OwnerComponent,UObject * SubObject)
```

AST · строки 831–858

```
833 Вызывает check(SubObject)
835 Если (!HasAuthority())
838   Завершает вызов без значения
841 Вызывает UE_LOGF(LogNetSubObject, Verbose, "%ls::%ls (0x%p) requested to TearOff replicated subobject: %ls (0x%p)", *GetName(), *OwnerComponent->GetName(), this, *SubObject->GetName(), SubObject)
843 Если (FWorldContext* const Context = GEngine->GetWorldContextFromWorld(GetWorld()))
845   Перебор — for (const FNamedNetDriver& Driver : Context->ActiveNetDrivers)
847     Если (Driver.NetDriver)
849       Вызывает Driver.NetDriver->TearOffSubObjectOnClients(this, SubObject)
854 Если (OwnerComponent->IsUsingRegisteredSubObjectList())
856   Вызывает RemoveActorComponentReplicatedSubObjectFromList(OwnerComponent, SubObject)
```

<a id="sym-1312496"></a>

## AActor::TearOffReplicatedSubObjectOnRemotePeers

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 860 · function

```
void AActor::TearOffReplicatedSubObjectOnRemotePeers(UObject * SubObject)
```

AST · строки 860–888

```
862 Вызывает check(SubObject)
864 Если (!HasAuthority())
867   Завершает вызов без значения
870 Вызывает UE_LOGF(LogNetSubObject, Verbose, "%ls (0x%p) requested to TearOff replicated subobject: %ls (0x%p)", *GetName(), this, *SubObject->GetName(), SubObject)
872 Если (FWorldContext* const Context = GEngine->GetWorldContextFromWorld(GetWorld()))
874   Перебор — for (const FNamedNetDriver& Driver : Context->ActiveNetDrivers)
876     Если (Driver.NetDriver)
878       Вызывает Driver.NetDriver->TearOffSubObjectOnClients(this, SubObject)
883 Если (IsUsingRegisteredSubObjectList())
885   Вызывает RemoveReplicatedSubObjectFromList(SubObject)
```

<a id="sym-1312497"></a>

## AActor::AddActorComponentReplicatedSubObject

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 890 · function

```
void AActor::AddActorComponentReplicatedSubObject(UActorComponent * OwnerComponent,UObject * SubObject,ELifetimeCondition NetCondition)
```

AST · строки 890–939

```
892 Вызывает check(IsValid(OwnerComponent))
894 Если (!IsValid(SubObject))
896   Вызывает ensureMsgf(false, TEXT("Ignoring AddReplicatedSubObject for %s::%s. Invalid pointer received."), *GetNameSafe(this), *GetNameSafe(OwnerComponent))
897   Завершает вызов без значения
900 Если (SubObject->HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
902   Вызывает ensureMsgf(false, TEXT("AddReplicatedSubObject cannot replicate %s for %s::%s. Archetypes or CDO's cannot be replicated subobject's."), *GetNameSafe(SubObject), *GetNameSafe(this), *GetNameSafe(OwnerComponent))
903   Завершает вызов без значения
906 Вызывает ensureMsgf(OwnerComponent->GetIsReplicated(), TEXT("Only components with replication enabled can register subobjects. %s::%s has replication disabled."), *GetName(), *SubObject->GetName())
907 Вызывает ensureMsgf(NetCondition != COND_Custom, TEXT("Custom netconditions do not work with SubObjects. %s::%s will not be replicated."), *GetName(), *SubObject->GetName())
909 Объявляет — FReplicatedComponentInfo* ComponentInfo = ReplicatedComponentsInfo.FindByKey(OwnerComponent);
910 Если (ComponentInfo)
913   Объявляет — FSubObjectRegistry::EResult Result = ComponentInfo->SubObjects.AddSubObjectUnique(SubObject, NetCondition);
915   Вызывает UE_CLOGF(Result == FSubObjectRegistry::EResult::NewEntry, LogNetSubObject, Verbose, "%ls::%ls (0x%p) added replicated subobject %ls (0x%p) [%ls]", *GetName(), *OwnerComponent->GetName(), OwnerComponent, *SubObject->GetName(), SubObject, *StaticEnum<ELifetimeCondition>()->GetValueAsString(NetCondition))
919   Вызывает ensureMsgf(Result != FSubObjectRegistry::EResult::NetConditionConflict, TEXT("%s::%s (0x%p) Registered subobject %s (0x%p) again with a different net condition. Active [%s] New [%s]. New condition will be ignored"), *GetName(), *OwnerComponent->GetName(), OwnerComponent, *SubObject->GetName(), SubObject, *StaticEnum<ELifetimeCondition>()->GetValueAsString(ComponentInfo->SubObjects.GetNetCondition(SubObject)), *StaticEnum<ELifetimeCondition>()->GetValueAsString(NetCondition))
922   Если (OwnerComponent->GetIsReplicated() && OwnerComponent->HasBegunPlay())
924     Вызывает UE::Net::FReplicationSystemUtil::StartReplicatingActorComponentSubObject(OwnerComponent, SubObject, NetCondition)
927 Иначе
931   Объявляет — constexpr ELifetimeCondition NeverReplicate = COND_Never;
933   Объявляет — const int32 Index = ReplicatedComponentsInfo.Emplace(FReplicatedComponentInfo(OwnerComponent, NeverReplicate));
934   Вызывает ReplicatedComponentsInfo[Index].SubObjects.AddSubObjectUnique(SubObject, NetCondition)
936   Вызывает UE_LOGF(LogNetSubObject, Verbose, "%ls::%ls (0x%p) added replicated subobject %ls (0x%p) [%ls]", *GetName(), *OwnerComponent->GetName(), OwnerComponent, *SubObject->GetName(), SubObject, *StaticEnum<ELifetimeCondition>()->GetValueAsString(NetCondition))
```

<a id="sym-1312498"></a>

## AActor::RemoveActorComponentReplicatedSubObjectFromList

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 941 · function

```
bool AActor::RemoveActorComponentReplicatedSubObjectFromList(UActorComponent * OwnerComponent,UObject * SubObject)
```

AST · строки 941–956

```
943 Вызывает check(OwnerComponent)
944 Вызывает check(SubObject)
946 Если (FReplicatedComponentInfo* ComponentInfo = ReplicatedComponentsInfo.FindByKey(OwnerComponent))
948   Объявляет — const bool bWasRemoved = ComponentInfo->SubObjects.RemoveSubObject(SubObject);
950   Вызывает UE_CLOGF(bWasRemoved, LogNetSubObject, Verbose, "%ls::%ls (0x%p) removed replicated subobject %ls (0x%p)", *GetName(), *OwnerComponent->GetName(), OwnerComponent, *SubObject->GetName(), SubObject)
952   Возвращает bWasRemoved
955 Возвращает false
```

<a id="sym-1312499"></a>

## AActor::RemoveActorComponentReplicatedSubObject

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 958 · function

```
void AActor::RemoveActorComponentReplicatedSubObject(UActorComponent * OwnerComponent,UObject * SubObject)
```

AST · строки 958–966

```
960 Объявляет — const bool bWasRemoved = RemoveActorComponentReplicatedSubObjectFromList(OwnerComponent, SubObject);
962 Если (bWasRemoved && HasAuthority())
964   Вызывает UE::Net::FReplicationSystemUtil::StopReplicatingActorComponentSubObject(OwnerComponent, SubObject)
```

<a id="sym-1312500"></a>

## AActor::IsReplicatedSubObjectRegistered

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 968 · function

```
bool AActor::IsReplicatedSubObjectRegistered(const UObject * SubObject) const
```

Возвращает результат ReplicatedSubObjects.IsSubObjectInRegistry с аргументами SubObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 968–971

```
970 Возвращает ReplicatedSubObjects.IsSubObjectInRegistry(SubObject)
```

<a id="sym-1312501"></a>

## AActor::IsReplicatedActorComponentRegistered

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 973 · function

```
bool AActor::IsReplicatedActorComponentRegistered(const UActorComponent * ReplicatedComponent) const
```

AST · строки 973–976

```
975 Возвращает ReplicatedComponentsInfo.FindByKey(ReplicatedComponent) != nullptr
```

<a id="sym-1312502"></a>

## AActor::IsActorComponentReplicatedSubObjectRegistered

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 978 · function

```
bool AActor::IsActorComponentReplicatedSubObjectRegistered(const UActorComponent * OwnerComponent,const UObject * SubObject) const
```

AST · строки 978–987

```
980 Вызывает check(OwnerComponent)
982 Если (const FReplicatedComponentInfo* ComponentInfo = ReplicatedComponentsInfo.FindByKey(OwnerComponent))
984   Возвращает ComponentInfo->SubObjects.IsSubObjectInRegistry(SubObject)
986 Возвращает false
```

<a id="sym-1312503"></a>

## AActor::BuildReplicatedComponentsInfo

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 989 · function

```
void AActor::BuildReplicatedComponentsInfo()
```

AST · строки 989–1006

```
991 Вызывает checkf(HasActorBegunPlay() == false, TEXT("BuildReplicatedComponentsInfo can only be called before BeginPlay."))
993 Перебор — for (UActorComponent* ReplicatedComponent : ReplicatedComponents)
996   Объявляет — const ELifetimeCondition NetCondition = AllowActorComponentToReplicate(ReplicatedComponent);
998   Объявляет — const int32 Index = ReplicatedComponentsInfo.AddUnique(UE::Net::FReplicatedComponentInfo(ReplicatedComponent));
999   Записывает в ReplicatedComponentsInfo[Index].NetCondition значение NetCondition
1001   Если (!ReplicatedComponent->IsReadyForReplication())
1003     Вызывает ReplicatedComponent->ReadyForReplication()
```

<a id="sym-1312504"></a>

## AActor::OnSubobjectCreatedFromReplication

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1008 · function

```
void AActor::OnSubobjectCreatedFromReplication(UObject * NewSubobject)
```

AST · строки 1008–1020

```
1010 Вызывает check(NewSubobject)
1011 Если ( UActorComponent * Component = Cast<UActorComponent>(NewSubobject) )
1013   Вызывает Component->OnCreatedFromReplication()
1016 Иначе
1016   Если (IInterface_ActorSubobject* SubojectInterface = Cast<IInterface_ActorSubobject>(NewSubobject))
1018     Вызывает SubojectInterface->OnCreatedFromReplication()
```

<a id="sym-1312505"></a>

## AActor::OnSubobjectDestroyFromReplication

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1023 · function

```
void AActor::OnSubobjectDestroyFromReplication(UObject * Subobject)
```

AST · строки 1023–1035

```
1025 Вызывает check(Subobject)
1026 Если ( UActorComponent * Component = Cast<UActorComponent>(Subobject) )
1028   Вызывает Component->OnDestroyedFromReplication()
1031 Иначе
1031   Если (IInterface_ActorSubobject* SubojectInterface = Cast<IInterface_ActorSubobject>(Subobject))
1033     Вызывает SubojectInterface->OnDestroyedFromReplication()
```

<a id="sym-1312506"></a>

## AActor::SetNetAddressable

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1037 · function

```
void AActor::SetNetAddressable()
```

Выполняет присваивание bForceNetAddressable из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1037–1040

```
1039 Записывает в bForceNetAddressable значение 1
```

<a id="sym-1312507"></a>

## AActor::IsNameStableForNetworking

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1042 · function

```
bool AActor::IsNameStableForNetworking() const
```

AST · строки 1042–1045

```
1044 Возвращает IsNetStartupActor() || HasAnyFlags( RF_ClassDefaultObject | RF_ArchetypeObject ) || bForceNetAddressable != 0
```

<a id="sym-1312508"></a>

## AActor::IsSupportedForNetworking

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1047 · function

```
bool AActor::IsSupportedForNetworking() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1047–1050

```
1049 Возвращает true
```

<a id="sym-1312509"></a>

## AActor::OnRep_Owner

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1052 · function

```
void AActor::OnRep_Owner()
```

AST · строки 1052–1055

```
1053 Пустое тело функции.
```

<a id="sym-1312510"></a>

## AActor::RegisterReplicationFragments

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1057 · function

```
void AActor::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

AST · строки 1057–1081

```
1059 Объявляет — using namespace UE::Net;
1062 Вызывает FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
1065 Перебор — for (UActorComponent* ActorComp : OwnedComponents)
1067   Если (!IsValid(ActorComp))
1069     Переходит к следующей итерации — continue;
1072   Если (ActorComp->HasAnyFlags(RF_DefaultSubObject) || ActorComp->IsDefaultSubobject())
1074     Если (!ActorComp->GetIsReplicated() || ActorComp->GetReplicationCondition() == COND_Never)
1077       Вызывает ActorComp->RegisterReplicationFragments(Context, EFragmentRegistrationFlags::RegisterRPCsOnly)
```

<a id="sym-1312511"></a>

## AActor::FillReplicationParams

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1083 · function

```
void AActor::FillReplicationParams(const FFillReplicationParamsContext & Context,FActorReplicationParams & OutParams)
```

AST · строки 1083–1086

```
1085 Записывает в OutParams значение FActorReplicationParams()
```

<a id="sym-1312512"></a>

## AActor::OnReplicationStartedForIris

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1088 · function

```
void AActor::OnReplicationStartedForIris(const FOnReplicationStartedParams & Params)
```

AST · строки 1088–1096

```
1090 Вызывает UpdateOwningNetConnection()
1092 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1094   Вызывает UE::RemoteObject::Serialization::Network::ProcessRPCQueue(this)
```

<a id="sym-1312513"></a>

## AActor::OnStopReplicationForIris

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1098 · function

```
void AActor::OnStopReplicationForIris(const FOnStopReplicationParams &)
```

AST · строки 1098–1100

```
1099 Пустое тело функции.
```

<a id="sym-1312514"></a>

## AActor::UpdateOwningNetConnection

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1102 · function

```
void AActor::UpdateOwningNetConnection()
```

AST · строки 1102–1162

```
1104 Объявляет — using namespace UE::Net;
1106 Объявляет — UReplicationSystem* ReplicationSystem = FReplicationSystemUtil::GetReplicationSystem(this);
1107 Объявляет — UObjectReplicationBridge* ObjectReplicationBridge = (ReplicationSystem ? ReplicationSystem->GetReplicationBridge() : nullptr);
1108 Если (ObjectReplicationBridge == nullptr)
1110   Завершает вызов без значения
1113 Объявляет — uint32 NewOwningNetConnectionId = 0U;
1114 Если (const UNetConnection* NetConnection = GetNetConnection())
1116   Записывает в NewOwningNetConnectionId значение NetConnection->GetConnectionHandle().GetParentConnectionId()
1120 Объявляет — bool bUpdateSelfAndChildren = !GetIsReplicated();
1121 Если (!bUpdateSelfAndChildren)
1123   Объявляет — const FNetHandle NetHandle = FReplicationSystemUtil::GetNetHandle(this);
1124   Записывает в bUpdateSelfAndChildren значение NetHandle.IsValid()
1127 Если (!bUpdateSelfAndChildren)
1129   Завершает вызов без значения
1132 Объявляет — TArray<AActor*, TInlineAllocator<32>> EveryChildren;
1134 Вызывает EveryChildren.Push(this)
1136 Тело цикла — do
1138   Если (AActor* Actor = EveryChildren.Pop(EAllowShrinking::No))
1140     Перебор — for (TObjectPtr<AActor>& ActorChildPtr : Actor->Children)
1142       Если (ActorChildPtr.GetResidence() != EResidence::Remote)
1144         Объявляет — AActor* ActorChild = ActorChildPtr;
1145         Вызывает EveryChildren.Push(ActorChild)
1149     Если (Actor->GetIsReplicated())
1151       Объявляет — const UE::Net::FNetRefHandle RefHandle = ObjectReplicationBridge->GetReplicatedRefHandle(Actor);
1152       Если (RefHandle.IsValid())
1154         Вызывает ReplicationSystem->SetOwningNetConnection(RefHandle, NewOwningNetConnectionId)
1156         Объявляет — const bool bEnableAutonomousCondition = Actor->GetRemoteRole() == ROLE_AutonomousProxy;
1157         Вызывает ReplicationSystem->SetReplicationConditionConnectionFilter(RefHandle, EReplicationCondition::RoleAutonomous, NewOwningNetConnectionId, bEnableAutonomousCondition)
1136 Условие продолжения — (EveryChildren.Num())
```

<a id="sym-1312515"></a>

## AActor::UpdateReplicatePhysicsCondition

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1165 · function

```
void AActor::UpdateReplicatePhysicsCondition()
```

AST · строки 1165–1174

```
1167 Объявляет — using namespace UE::Net;
1169 Объявляет — const FNetHandle NetHandle = FReplicationSystemUtil::GetNetHandle(this);
1170 Если (NetHandle.IsValid())
1172   Вызывает FReplicationSystemUtil::SetReplicationCondition(NetHandle, EReplicationCondition::ReplicatePhysics, GetReplicatedMovement().bRepPhysics)
```

<a id="sym-1312516"></a>

## AActor::CanTriggerResimulation

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1176 · function

```
bool AActor::CanTriggerResimulation() const
```

Результат определяет оператор == для левого операнда PhysicsReplicationMode и правого операнда EPhysicsReplicationMode::Resimulation.

AST · строки 1176–1179

```
1178 Возвращает PhysicsReplicationMode == EPhysicsReplicationMode::Resimulation
```

<a id="sym-1312517"></a>

## AActor::SetPhysicsReplicationMode

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1181 · function

```
void AActor::SetPhysicsReplicationMode(const EPhysicsReplicationMode ReplicationMode)
```

AST · строки 1181–1199

```
1183 Записывает в PhysicsReplicationMode значение ReplicationMode
1186 Если (UPrimitiveComponent* RootPrimComp = Cast<UPrimitiveComponent>(RootComponent))
1188   Если (UWorld* World = GetWorld())
1190     Если (FPhysScene* PhysScene = World->GetPhysicsScene())
1192       Если (IPhysicsReplication* PhysicsReplication = PhysScene->GetPhysicsReplication())
1194         Вызывает PhysicsReplication->RemoveReplicatedTarget(RootPrimComp)
```

<a id="sym-1312518"></a>

## AActor::GetPhysicsReplicationMode

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1201 · function

```
EPhysicsReplicationMode AActor::GetPhysicsReplicationMode()
```

AST · строки 1201–1204

```
1203 Возвращает PhysicsReplicationMode
```

<a id="sym-1312519"></a>

## AActor::RegisterAsFocalPointInPhysicsReplicationLOD

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1207 · function

```
void AActor::RegisterAsFocalPointInPhysicsReplicationLOD() const
```

AST · строки 1207–1213

```
1209 Если (UPrimitiveComponent* RootPrimComp = Cast<UPrimitiveComponent>(RootComponent))
1211   Вызывает RootPrimComp->RegisterAsFocalPointInPhysicsReplicationLOD()
```

<a id="sym-1312520"></a>

## AActor::UnregisterAsFocalPointInPhysicsReplicationLOD

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1215 · function

```
void AActor::UnregisterAsFocalPointInPhysicsReplicationLOD() const
```

AST · строки 1215–1221

```
1217 Если (UPrimitiveComponent* RootPrimComp = Cast<UPrimitiveComponent>(RootComponent))
1219   Вызывает RootPrimComp->UnregisterAsFocalPointInPhysicsReplicationLOD()
```

<a id="sym-1312521"></a>

## AActor::GetResimulationThreshold

Source/Runtime/Engine/Private/ActorReplication.cpp, строка 1223 · function

```
float AActor::GetResimulationThreshold() const
```

AST · строки 1223–1226

```
1225 Возвращает UPhysicsSettings::Get()->PhysicsPrediction.ResimulationSettings.ResimulationErrorPositionThreshold
```

<a id="sym-1312522"></a>

## FAlphaBlend::FAlphaBlend

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 10 · function

```
FAlphaBlend::FAlphaBlend(float NewBlendTime)
```

AST · строки 10–18

```
11 Инициализирует — : CustomCurve(nullptr) , BlendTime(FMath::Max(NewBlendTime, 0.0f)) , BeginValue(0.0f) , DesiredValue(1.0f) , BlendOption(UE::Anim::DefaultBlendOption)
17 Вызывает Reset()
```

<a id="sym-1312523"></a>

## FAlphaBlend::FAlphaBlend

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 20 · function

```
FAlphaBlend::FAlphaBlend(const FAlphaBlend & Other,float NewBlendTime)
```

AST · строки 20–28

```
21 Инициализирует — : CustomCurve(Other.CustomCurve) , BlendTime(FMath::Max(NewBlendTime, 0.0f)) , BeginValue(Other.BeginValue) , DesiredValue(Other.DesiredValue) , BlendOption(Other.BlendOption)
27 Вызывает Reset()
```

<a id="sym-1312524"></a>

## FAlphaBlendArgs::Serialize

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 31 · function

```
bool FAlphaBlendArgs::Serialize(FArchive & Ar)
```

AST · строки 31–47

```
33 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
34 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
36 Если (Ar.IsLoading() && Ar.IsSerializingDefaults())
38   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
39   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
42     Записывает в BlendOption значение EAlphaBlendOption::Linear
46 Возвращает false
```

<a id="sym-1312525"></a>

## FAlphaBlendArgs::Serialize

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 49 · function

```
bool FAlphaBlendArgs::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 49–65

```
51 Объявляет — FArchive& Ar = Slot.GetUnderlyingArchive();
52 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
53 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
55 Если (Ar.IsLoading() && Ar.IsSerializingDefaults())
57   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
58   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
61     Записывает в BlendOption значение EAlphaBlendOption::Linear
64 Возвращает false
```

<a id="sym-1312526"></a>

## FAlphaBlendArgs::PostSerialize

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 67 · function

```
void FAlphaBlendArgs::PostSerialize(const FArchive & Ar)
```

AST · строки 67–73

```
69 Если (Ar.IsLoading() && Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::AlphaBlendNegativeBlendTimeGuard)
71   Записывает в BlendTime значение FMath::Max(BlendTime, 0.0f)
```

<a id="sym-1312527"></a>

## FAlphaBlend::Serialize

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 75 · function

```
bool FAlphaBlend::Serialize(FArchive & Ar)
```

AST · строки 75–91

```
77 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
78 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
80 Если (Ar.IsLoading() && Ar.IsSerializingDefaults())
82   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
83   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
86     Записывает в BlendOption значение EAlphaBlendOption::Linear
90 Возвращает false
```

<a id="sym-1312528"></a>

## FAlphaBlend::Serialize

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 93 · function

```
bool FAlphaBlend::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 93–109

```
95 Объявляет — FArchive& Ar = Slot.GetUnderlyingArchive();
96 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
97 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
99 Если (Ar.IsLoading() && Ar.IsSerializingDefaults())
101   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
102   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
105     Записывает в BlendOption значение EAlphaBlendOption::Linear
108 Возвращает false
```

<a id="sym-1312529"></a>

## FAlphaBlend::PostSerialize

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 111 · function

```
void FAlphaBlend::PostSerialize(const FArchive & Ar)
```

AST · строки 111–117

```
113 Если (Ar.IsLoading() && Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::AlphaBlendNegativeBlendTimeGuard)
115   Записывает в BlendTime значение FMath::Max(BlendTime, 0.0f)
```

<a id="sym-1312530"></a>

## FAlphaBlend::FAlphaBlend

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 121 · function

```
FAlphaBlend::FAlphaBlend(const FAlphaBlendArgs & InArgs)
```

AST · строки 121–129

```
122 Инициализирует — : CustomCurve(InArgs.CustomCurve) , BlendTime(FMath::Max(InArgs.BlendTime, 0.0f)) , BeginValue(0.0f) , DesiredValue(1.0f) , BlendOption(InArgs.BlendOption)
128 Вызывает Reset()
```

<a id="sym-1312531"></a>

## FAlphaBlend::ResetBlendTime

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 131 · function

```
void FAlphaBlend::ResetBlendTime()
```

AST · строки 131–146

```
134 Если (BlendTime <= 0.f)
136   Записывает в BlendTimeRemaining значение 0.f
137   Вызывает SetAlpha(1.f)
139 Иначе
142   Записывает в BlendTimeRemaining значение BlendTime * FMath::Abs(1.f - AlphaLerp)
145 Записывает в bNeedsToResetBlendTime значение false
```

<a id="sym-1312532"></a>

## FAlphaBlend::ResetAlpha

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 148 · function

```
void FAlphaBlend::ResetAlpha()
```

AST · строки 148–169

```
150 Объявляет — float SmallerValue = FMath::Min(BeginValue, DesiredValue);
151 Объявляет — float BiggerValue = FMath::Max(BeginValue, DesiredValue);
153 Объявляет — float NewBlendedValue = FMath::Clamp(BlendedValue, SmallerValue, BiggerValue);
157 Если (BeginValue == DesiredValue)
159   Вызывает SetAlpha(1.f)
161 Иначе
163   Записывает в AlphaLerp значение (BlendedValue - BeginValue)/(DesiredValue - BeginValue)
164   Вызывает SetAlpha(AlphaLerp)
168 Записывает в bNeedsToResetAlpha значение false
```

<a id="sym-1312533"></a>

## FAlphaBlend::Reset

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 171 · function

```
void FAlphaBlend::Reset()
```

AST · строки 171–190

```
175 Если ( BlendTime <= 0.f )
177   Вызывает SetAlpha(1.f)
178   Записывает в BlendTimeRemaining значение 0.f
180 Иначе
182   Вызывает SetAlpha(0.f)
184   Записывает в BlendTimeRemaining значение BlendTime * FMath::Abs(1.f - AlphaLerp)
187 Записывает в bNeedsToResetCachedDesiredBlendedValue значение true
188 Записывает в bNeedsToResetAlpha значение false
189 Записывает в bNeedsToResetBlendTime значение false
```

<a id="sym-1312534"></a>

## FAlphaBlend::Update

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 192 · function

```
float FAlphaBlend::Update(float InDeltaTime)
```

AST · строки 192–232

```
195 Вызывает check(InDeltaTime >= 0.f)
198 Если (bNeedsToResetAlpha)
200   Вызывает ResetAlpha()
204 Если (bNeedsToResetBlendTime)
206   Вызывает ResetBlendTime()
210 Если ( !IsComplete() )
212   Если ( BlendTimeRemaining > InDeltaTime )
214     Объявляет — const float BlendDelta = 1.f - AlphaLerp;
215     Обновляет AlphaLerp операцией += с (BlendDelta / BlendTimeRemaining) * InDeltaTime
216     Обновляет BlendTimeRemaining операцией -= с InDeltaTime
217     Вызывает SetAlpha(AlphaLerp)
219   Иначе
222     Объявляет — float Overshoot = InDeltaTime - BlendTimeRemaining;
224     Записывает в BlendTimeRemaining значение 0.f
225     Вызывает SetAlpha(1.f)
227     Возвращает Overshoot
231 Возвращает 0.f
```

<a id="sym-1312535"></a>

## FAlphaBlend::AlphaToBlendOption

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 234 · function

```
float FAlphaBlend::AlphaToBlendOption()
```

Возвращает результат AlphaToBlendOption с аргументами AlphaLerp, BlendOption, CustomCurve. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает AlphaToBlendOption(AlphaLerp, BlendOption, CustomCurve)
```

<a id="sym-1312536"></a>

## FAlphaBlend::AlphaToBlendOption

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 239 · function

```
float FAlphaBlend::AlphaToBlendOption(float InAlpha,EAlphaBlendOption InBlendOption,UCurveFloat * InCustomCurve)
```

AST · строки 239–270

```
241 Выбор ветви — switch(InBlendOption)
243   Ветка EAlphaBlendOption::Sinusoidal
243     Возвращает FMath::Clamp<float>((FMath::Sin(InAlpha * UE_PI - UE_HALF_PI) + 1.f) / 2.f, 0.f, 1.f)
244   Ветка EAlphaBlendOption::Cubic
244     Возвращает FMath::Clamp<float>(FMath::CubicInterp<float>(0.f, 0.f, 1.f, 0.f, InAlpha), 0.f, 1.f)
245   Ветка EAlphaBlendOption::QuadraticInOut
245     Возвращает FMath::Clamp<float>(FMath::InterpEaseInOut<float>(0.f, 1.f, InAlpha, 2), 0.f, 1.f)
246   Ветка EAlphaBlendOption::CubicInOut
246     Возвращает FMath::Clamp<float>(FMath::InterpEaseInOut<float>(0.f, 1.f, InAlpha, 3), 0.f, 1.f)
247   Ветка EAlphaBlendOption::HermiteCubic
247     Возвращает FMath::Clamp<float>(FMath::SmoothStep(0.0f, 1.0f, InAlpha), 0.0f, 1.0f)
248   Ветка EAlphaBlendOption::QuarticInOut
248     Возвращает FMath::Clamp<float>(FMath::InterpEaseInOut<float>(0.f, 1.f, InAlpha, 4), 0.f, 1.f)
249   Ветка EAlphaBlendOption::QuinticInOut
249     Возвращает FMath::Clamp<float>(FMath::InterpEaseInOut<float>(0.f, 1.f, InAlpha, 5), 0.f, 1.f)
250   Ветка EAlphaBlendOption::CircularIn
250     Возвращает FMath::Clamp<float>(FMath::InterpCircularIn<float>(0.0f, 1.0f, InAlpha), 0.0f, 1.0f)
251   Ветка EAlphaBlendOption::CircularOut
251     Возвращает FMath::Clamp<float>(FMath::InterpCircularOut<float>(0.0f, 1.0f, InAlpha), 0.0f, 1.0f)
252   Ветка EAlphaBlendOption::CircularInOut
252     Возвращает FMath::Clamp<float>(FMath::InterpCircularInOut<float>(0.0f, 1.0f, InAlpha), 0.0f, 1.0f)
253   Ветка EAlphaBlendOption::ExpIn
253     Возвращает FMath::Clamp<float>(FMath::InterpExpoIn<float>(0.0f, 1.0f, InAlpha), 0.0f, 1.0f)
254   Ветка EAlphaBlendOption::ExpOut
254     Возвращает FMath::Clamp<float>(FMath::InterpExpoOut<float>(0.0f, 1.0f, InAlpha), 0.0f, 1.0f)
255   Ветка EAlphaBlendOption::ExpInOut
255     Возвращает FMath::Clamp<float>(FMath::InterpExpoInOut<float>(0.0f, 1.0f, InAlpha), 0.0f, 1.0f)
256   Ветка EAlphaBlendOption::Custom
258     Если (InCustomCurve)
260       Объявляет — float Min;
261       Объявляет — float Max;
262       Вызывает InCustomCurve->GetTimeRange(Min, Max)
263       Возвращает FMath::Clamp<float>(InCustomCurve->GetFloatValue(Min + (Max - Min) * InAlpha), 0.0f, 1.0f)
269 Возвращает FMath::Clamp<float>(InAlpha, 0.f, 1.f)
```

<a id="sym-1312537"></a>

## FAlphaBlend::SetValueRange

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 272 · function

```
void FAlphaBlend::SetValueRange(float Begin,float Desired)
```

AST · строки 272–279

```
274 Записывает в BeginValue значение Begin
275 Записывает в DesiredValue значение Desired
277 Записывает в bNeedsToResetAlpha значение true
278 Записывает в bNeedsToResetCachedDesiredBlendedValue значение true
```

<a id="sym-1312538"></a>

## FAlphaBlend::SetDesiredValue

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 282 · function

```
void FAlphaBlend::SetDesiredValue(float InDesired)
```

Передаёт управление SetValueRange с аргументами BlendedValue, InDesired. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает SetValueRange(BlendedValue, InDesired)
```

<a id="sym-1312539"></a>

## FAlphaBlend::SetAlpha

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 288 · function

```
void FAlphaBlend::SetAlpha(float InAlpha)
```

AST · строки 288–293

```
290 Записывает в AlphaLerp значение FMath::Clamp(InAlpha, 0.0f, 1.0f)
291 Записывает в AlphaBlend значение AlphaToBlendOption()
292 Записывает в BlendedValue значение BeginValue + (DesiredValue - BeginValue) * AlphaBlend
```

<a id="sym-1312540"></a>

## FAlphaBlend::SetBlendTime

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 295 · function

```
void FAlphaBlend::SetBlendTime(float InBlendTime)
```

AST · строки 295–300

```
297 Записывает в BlendTime значение FMath::Max(InBlendTime, 0.f)
299 Записывает в bNeedsToResetBlendTime значение true
```

<a id="sym-1312541"></a>

## FAlphaBlend::SetBlendOption

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 302 · function

```
void FAlphaBlend::SetBlendOption(EAlphaBlendOption InBlendOption)
```

AST · строки 302–306

```
304 Записывает в BlendOption значение InBlendOption
305 Записывает в bNeedsToResetCachedDesiredBlendedValue значение true
```

<a id="sym-1312542"></a>

## FAlphaBlend::SetCustomCurve

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 308 · function

```
void FAlphaBlend::SetCustomCurve(UCurveFloat * InCustomCurve)
```

AST · строки 308–312

```
310 Записывает в CustomCurve значение InCustomCurve
311 Записывает в bNeedsToResetCachedDesiredBlendedValue значение true
```

<a id="sym-1312543"></a>

## FAlphaBlend::IsComplete

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 314 · function

```
bool FAlphaBlend::IsComplete() const
```

AST · строки 314–323

```
316 Если (bNeedsToResetCachedDesiredBlendedValue)
318   Записывает в CachedDesiredBlendedValue значение BeginValue + (DesiredValue - BeginValue) * AlphaToBlendOption(1.f, BlendOption, CustomCurve)
319   Записывает в bNeedsToResetCachedDesiredBlendedValue значение false
322 Возвращает (CachedDesiredBlendedValue == BlendedValue)
```

<a id="sym-1312544"></a>

## FAlphaBlendArgs::FAlphaBlendArgs

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 325 · function

```
FAlphaBlendArgs::FAlphaBlendArgs()
```

AST · строки 325–331

```
326 Инициализирует — : CustomCurve(nullptr) , BlendTime(0.2f) , BlendOption(UE::Anim::DefaultBlendOption)
329 Пустое тело функции.
```

<a id="sym-1312545"></a>

## FAlphaBlendArgs::FAlphaBlendArgs

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 333 · function

```
FAlphaBlendArgs::FAlphaBlendArgs(float InBlendTime)
```

AST · строки 333–339

```
334 Инициализирует — : CustomCurve(nullptr) , BlendTime(FMath::Max(InBlendTime, 0.f)) , BlendOption(UE::Anim::DefaultBlendOption)
337 Пустое тело функции.
```

<a id="sym-1312546"></a>

## FAlphaBlendArgs::FAlphaBlendArgs

Source/Runtime/Engine/Private/AlphaBlend.cpp, строка 341 · function

```
FAlphaBlendArgs::FAlphaBlendArgs(const struct FAlphaBlend & InAlphaBlend)
```

AST · строки 341–347

```
342 Инициализирует — : CustomCurve(InAlphaBlend.GetCustomCurve()) , BlendTime(FMath::Max(InAlphaBlend.GetBlendTime(), 0.0f)) , BlendOption(InAlphaBlend.GetBlendOption())
345 Пустое тело функции.
```

<a id="sym-1312547"></a>

## AAmbientSound::AAmbientSound

Source/Runtime/Engine/Private/AmbientSound.cpp, строка 22 · function

```
AAmbientSound::AAmbientSound(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–37

```
23 Инициализирует — : Super(ObjectInitializer)
25 Записывает в AudioComponent значение CreateDefaultSubobject<UAudioComponent>(TEXT("AudioComponent0"))
27 Записывает в AudioComponent->bAutoActivate значение true
28 Записывает в AudioComponent->bStopWhenOwnerDestroyed значение true
29 Записывает в AudioComponent->bShouldRemainActiveIfDropped значение true
30 Записывает в AudioComponent->Mobility значение EComponentMobility::Movable
32 Записывает в RootComponent значение AudioComponent
34 Записывает в bReplicates значение false
35 Вызывает SetHidden(true)
36 Вызывает SetCanBeDamaged(false)
```

<a id="sym-1312548"></a>

## AAmbientSound::CheckForErrors

Source/Runtime/Engine/Private/AmbientSound.cpp, строка 40 · function

```
void AAmbientSound::CheckForErrors(void)
```

AST · строки 40–58

```
42 Вызывает Super::CheckForErrors()
44 Если ( !AudioComponent )
46   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT( "MapCheck_Message_AudioComponentNull", "Ambient sound actor has NULL AudioComponent property - please delete"))) ->AddToken(FMapErrorToken::Create(FMapErrors::AudioComponentNull))
51 Иначе
51   Если ( AudioComponent->Sound == NULL )
53     Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT( "MapCheck_Message_SoundCueNull", "Ambient sound actor has NULL Sound Cue property"))) ->AddToken(FMapErrorToken::Create(FMapErrors::SoundCueNull))
```

<a id="sym-1312549"></a>

## AAmbientSound::GetReferencedContentObjects

Source/Runtime/Engine/Private/AmbientSound.cpp, строка 60 · function

```
bool AAmbientSound::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 60–69

```
62 Вызывает Super::GetReferencedContentObjects(Objects)
64 Если (AudioComponent->Sound)
66   Вызывает Objects.Add( AudioComponent->Sound )
68 Возвращает true
```

<a id="sym-1312550"></a>

## AAmbientSound::PostRegisterAllComponents

Source/Runtime/Engine/Private/AmbientSound.cpp, строка 73 · function

```
void AAmbientSound::PostRegisterAllComponents()
```

AST · строки 73–83

```
75 Вызывает Super::PostRegisterAllComponents()
77 Ветка препроцессора — #if WITH_EDITORONLY_DATA
78   Если ( AudioComponent && bHiddenEdLevel )
80     Вызывает AudioComponent->Stop()
```

<a id="sym-1312551"></a>

## AAmbientSound::GetInternalSoundCueName

Source/Runtime/Engine/Private/AmbientSound.cpp, строка 85 · function

```
FString AAmbientSound::GetInternalSoundCueName()
```

AST · строки 85–98

```
87 Объявляет — FString CueName;
88 Ветка препроцессора — #if WITH_EDITOR
89   Записывает в CueName значение GetActorLabel()
91 Если (CueName.Len() == 0)
93   Записывает в CueName значение GetName()
95 Обновляет CueName операцией += с TEXT("_SoundCue")
97 Возвращает CueName
```

<a id="sym-1312552"></a>

## AAmbientSound::FadeIn

Source/Runtime/Engine/Private/AmbientSound.cpp, строка 100 · function

```
void AAmbientSound::FadeIn(float FadeInDuration,float FadeVolumeLevel)
```

AST · строки 100–106

```
102 Если (AudioComponent)
104   Вызывает AudioComponent->FadeIn(FadeInDuration, FadeVolumeLevel)
```

<a id="sym-1312553"></a>

## AAmbientSound::FadeOut

Source/Runtime/Engine/Private/AmbientSound.cpp, строка 108 · function

```
void AAmbientSound::FadeOut(float FadeOutDuration,float FadeVolumeLevel)
```

AST · строки 108–114

```
110 Если (AudioComponent)
112   Вызывает AudioComponent->FadeOut(FadeOutDuration, FadeVolumeLevel)
```

<a id="sym-1312554"></a>

## AAmbientSound::AdjustVolume

Source/Runtime/Engine/Private/AmbientSound.cpp, строка 116 · function

```
void AAmbientSound::AdjustVolume(float AdjustVolumeDuration,float AdjustVolumeLevel)
```

AST · строки 116–122

```
118 Если (AudioComponent)
120   Вызывает AudioComponent->AdjustVolume(AdjustVolumeDuration, AdjustVolumeLevel)
```

<a id="sym-1312555"></a>

## AAmbientSound::Play

Source/Runtime/Engine/Private/AmbientSound.cpp, строка 124 · function

```
void AAmbientSound::Play(float StartTime)
```

AST · строки 124–134

```
126 Если (AudioComponent)
128   Объявляет — static bool bMuteAmbientActors = FParse::Param(FCommandLine::Get(), TEXT("NoAmbientActors"));
129   Если (!bMuteAmbientActors)
131     Вызывает AudioComponent->Play(StartTime)
```

<a id="sym-1312556"></a>

## AAmbientSound::Stop

Source/Runtime/Engine/Private/AmbientSound.cpp, строка 136 · function

```
void AAmbientSound::Stop()
```

AST · строки 136–142

```
138 Если (AudioComponent)
140   Вызывает AudioComponent->Stop()
```

<a id="sym-1312557"></a>

## FEditorAnalyticsSessionSummary::FEditorAnalyticsSessionSummary

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.cpp, строка 60 · function

```
FEditorAnalyticsSessionSummary::FEditorAnalyticsSessionSummary(TSharedPtr<IAnalyticsPropertyStore> Store,uint32 MonitorProcessId)
```

AST · строки 60–109

```
61 Инициализирует — : FEngineAnalyticsSessionSummary(MoveTemp(Store), MonitorProcessId) , LastUserActivityTimeSecs(FPlatformTime::Seconds()) , AccountedUserIdleSecs(0)
65 Вызывает EditorAnalyticsProperties::UserInteractionCount.Set(GetStore(), 0)
66 Вызывает EditorAnalyticsProperties::Idle1Min.Set(GetStore(), 0)
67 Вызывает EditorAnalyticsProperties::Idle5Min.Set(GetStore(), 0)
68 Вызывает EditorAnalyticsProperties::Idle30Min.Set(GetStore(), 0)
69 Вызывает EditorAnalyticsProperties::IsInVRMode.Set(GetStore(), IVREditorModule::Get().GetVRModeBase() != nullptr)
70 Вызывает EditorAnalyticsProperties::IsInPIE.Set(GetStore(), FPlayWorldCommandCallbacks::IsInPIE())
71 Вызывает EditorAnalyticsProperties::IsUnattended.Set(GetStore(), FApp::IsUnattended())
72 Вызывает EditorAnalyticsProperties::DirtyPackageCount.Set(GetStore(), 0)
74 Вызывает EditorAnalyticsProperties::TopStallName.Set(GetStore(), TEXT(""), /*Capacity*/128)
75 Вызывает EditorAnalyticsProperties::TopStallBudgetSeconds.Set(GetStore(), 0.0)
76 Вызывает EditorAnalyticsProperties::TopStallOverageSeconds.Set(GetStore(), 0.0)
77 Вызывает EditorAnalyticsProperties::TopStallTriggerCount.Set(GetStore(), 0)
78 Вызывает EditorAnalyticsProperties::TotalStallCount.Set(GetStore(), 0)
79 Вызывает EditorAnalyticsProperties::TotalStallReported.Set(GetStore(), 0)
80 Вызывает EditorAnalyticsProperties::ProcessDiagnostics.Set(GetStore(), static_cast<uint32>(FPlatformMisc::GetProcessDiagnostics()))
88 Вызывает EditorAnalyticsProperties::SummaryEventVersion.Set(GetStore(), 6)
90 Вызывает EditorAnalyticsProperties::ShadersCompiled.Set(GetStore(), 0)
91 Вызывает EditorAnalyticsProperties::ShaderDDCMisses.Set(GetStore(), 0)
92 Вызывает EditorAnalyticsProperties::ShaderDDCHits.Set(GetStore(), 0)
93 Вызывает EditorAnalyticsProperties::TimeShaderCompilationWasActive.Set(GetStore(), 0.0)
96 Вызывает GetStore()->Flush()
98 Вызывает FEditorDelegates::PreBeginPIE.AddRaw(this, &FEditorAnalyticsSessionSummary::OnEnterPIE)
99 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FEditorAnalyticsSessionSummary::OnExitPIE)
100 Вызывает FSlateApplication::Get().GetOnModalLoopTickEvent().AddRaw(this, &FEditorAnalyticsSessionSummary::Tick)
101 Вызывает FSlateApplication::Get().GetLastUserInteractionTimeUpdateEvent().AddRaw(this, &FEditorAnalyticsSessionSummary::OnSlateUserInteraction)
102 Вызывает UPackage::PackageDirtyStateChangedEvent.AddRaw(this, &FEditorAnalyticsSessionSummary::OnDirtyPackageStateChanged)
104 Если (!EditorAnalyticsCVars::CVarDisableFocusTimes.GetValueOnAnyThread())
107   Вызывает FEditorUsageAnalyticsSummary::Get().Start()
```

<a id="sym-1312558"></a>

## FEditorAnalyticsSessionSummary::ShutdownInternal

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.cpp, строка 111 · function

```
void FEditorAnalyticsSessionSummary::ShutdownInternal()
```

AST · строки 111–123

```
113 Если (!EditorAnalyticsCVars::CVarDisableFocusTimes.GetValueOnAnyThread())
115   Вызывает FEditorUsageAnalyticsSummary::Get().Shutdown()
118 Вызывает FEditorDelegates::PreBeginPIE.RemoveAll(this)
119 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
120 Вызывает FSlateApplication::Get().GetOnModalLoopTickEvent().RemoveAll(this)
121 Вызывает FSlateApplication::Get().GetLastUserInteractionTimeUpdateEvent().RemoveAll(this)
122 Вызывает UPackage::PackageDirtyStateChangedEvent.RemoveAll(this)
```

<a id="sym-1312559"></a>

## FEditorAnalyticsSessionSummary::UpdateSessionProgressInternal

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.cpp, строка 125 · function

```
bool FEditorAnalyticsSessionSummary::UpdateSessionProgressInternal(bool bCrashing)
```

AST · строки 125–162

```
127 Объявляет — bool bShouldPersist = UpdateUserIdleTime(FPlatformTime::Seconds(), /*bReset*/false);
130 Если (bCrashing)
132   Возвращает true
135 Вызывает EditorAnalyticsProperties::IsInVRMode.Set(GetStore(), IVREditorModule::Get().GetVRModeBase() != nullptr)
136 Вызывает EditorAnalyticsProperties::IsInPIE.Set(GetStore(), FPlayWorldCommandCallbacks::IsInPIE())
139 Ветка препроцессора — #if STALL_DETECTOR
140   Объявляет — TArray<UE::FStallDetectorStats::TabulatedResult> StallResults;
141   Вызывает UE::FStallDetectorStats::TabulateStats(StallResults)
142   Если (!StallResults.IsEmpty())
144     Объявляет — UE::FStallDetectorStats::TabulatedResult TopResult(StallResults[0]);
145     Вызывает EditorAnalyticsProperties::TopStallName.Set(GetStore(), TopResult.Name, /*Capacity*/ 128)
146     Вызывает EditorAnalyticsProperties::TopStallBudgetSeconds.Set(GetStore(), TopResult.BudgetSeconds)
147     Вызывает EditorAnalyticsProperties::TopStallOverageSeconds.Set(GetStore(), TopResult.OverageSeconds)
148     Вызывает EditorAnalyticsProperties::TopStallTriggerCount.Set(GetStore(), TopResult.TriggerCount)
151   Вызывает EditorAnalyticsProperties::TotalStallCount.Set(GetStore(), UE::FStallDetectorStats::TotalTriggeredCount.Get())
152   Вызывает EditorAnalyticsProperties::TotalStallReported.Set(GetStore(), UE::FStallDetectorStats::TotalReportedCount.Get())
156 Вызывает EditorAnalyticsProperties::ShadersCompiled.Set(GetStore(), GShaderCompilerStats->GetTotalShadersCompiled())
157 Вызывает EditorAnalyticsProperties::ShaderDDCMisses.Set(GetStore(), GShaderCompilerStats->GetDDCMisses())
158 Вызывает EditorAnalyticsProperties::ShaderDDCHits.Set(GetStore(), GShaderCompilerStats->GetDDCHits())
159 Вызывает EditorAnalyticsProperties::TimeShaderCompilationWasActive.Set(GetStore(), GShaderCompilerStats->GetTimeShaderCompilationWasActive())
161 Возвращает bShouldPersist
```

<a id="sym-1312560"></a>

## FEditorAnalyticsSessionSummary::UpdateUserIdleTime

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.cpp, строка 164 · function

```
bool FEditorAnalyticsSessionSummary::UpdateUserIdleTime(double CurrTimeSecs,bool bReset)
```

AST · строки 164–219

```
166 Объявляет — bool bSessionUpdated = false;
169 Объявляет — double TotalIdleSecs = CurrTimeSecs - LastUserActivityTimeSecs.load();
170 Если (TotalIdleSecs > 60.0)
172   Объявляет — double LastAccountedIdleSecs = AccountedUserIdleSecs.load();
173   Объявляет — double UnaccountedIdleSecs = TotalIdleSecs - LastAccountedIdleSecs;
176   Если (UnaccountedIdleSecs >= 60.0)
178     Объявляет — double AccountedIdleMins = FMath::FloorToDouble(LastAccountedIdleSecs/60);
179     Объявляет — double ToAccountIdleMins = FMath::FloorToDouble(UnaccountedIdleSecs/60);
182     Объявляет — double DeltaIdle1Min = FMath::Max(0.0, AccountedIdleMins + ToAccountIdleMins - 1) - FMath::Max(0.0, AccountedIdleMins - 1);
183     Объявляет — double DeltaIdle5Min = FMath::Max(0.0, AccountedIdleMins + ToAccountIdleMins - 5) - FMath::Max(0.0, AccountedIdleMins - 5);
184     Объявляет — double DeltaIdle30Min = FMath::Max(0.0, AccountedIdleMins + ToAccountIdleMins - 30) - FMath::Max(0.0, AccountedIdleMins - 30);
187     Если (AccountedUserIdleSecs.compare_exchange_strong(LastAccountedIdleSecs, LastAccountedIdleSecs + ToAccountIdleMins * 60.0))
189       Вызывает EditorAnalyticsProperties::Idle1Min.Update(GetStore(), [DeltaIdle1Min](int32& InOutValue) { InOutValue += FMath::RoundToInt(static_cast<float>(DeltaIdle1Min)); return true; })
195       Вызывает EditorAnalyticsProperties::Idle5Min.Update(GetStore(), [DeltaIdle5Min](int32& InOutValue) { InOutValue += FMath::RoundToInt(static_cast<float>(DeltaIdle5Min)); return true; })
201       Вызывает EditorAnalyticsProperties::Idle30Min.Update(GetStore(), [DeltaIdle30Min](int32& InOutValue) { InOutValue += FMath::RoundToInt(static_cast<float>(DeltaIdle30Min)); return true; })
207       Записывает в bSessionUpdated значение true
212 Если (bReset)
214   Вызывает AccountedUserIdleSecs.store(0)
215   Вызывает LastUserActivityTimeSecs.store(CurrTimeSecs)
218 Возвращает bSessionUpdated
```

<a id="sym-1312561"></a>

## FEditorAnalyticsSessionSummary::UpdateUserIdleTime::__anon238b84d00102

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.cpp, строка 190 · function

```
FEditorAnalyticsSessionSummary::UpdateUserIdleTime::__anon238b84d00102(int32& InOutValue)
```

Лямбда AST · строки 190–193

```
189 Захват лямбды — [DeltaIdle1Min]
191 Обновляет InOutValue операцией += с FMath::RoundToInt(static_cast<float>(DeltaIdle1Min))
192 Возвращает true
```

<a id="sym-1312562"></a>

## FEditorAnalyticsSessionSummary::UpdateUserIdleTime::__anon238b84d00202

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.cpp, строка 196 · function

```
FEditorAnalyticsSessionSummary::UpdateUserIdleTime::__anon238b84d00202(int32& InOutValue)
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — [DeltaIdle5Min]
197 Обновляет InOutValue операцией += с FMath::RoundToInt(static_cast<float>(DeltaIdle5Min))
198 Возвращает true
```

<a id="sym-1312563"></a>

## FEditorAnalyticsSessionSummary::UpdateUserIdleTime::__anon238b84d00302

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.cpp, строка 202 · function

```
FEditorAnalyticsSessionSummary::UpdateUserIdleTime::__anon238b84d00302(int32& InOutValue)
```

Лямбда AST · строки 202–205

```
201 Захват лямбды — [DeltaIdle30Min]
203 Обновляет InOutValue операцией += с FMath::RoundToInt(static_cast<float>(DeltaIdle30Min))
204 Возвращает true
```

<a id="sym-1312564"></a>

## FEditorAnalyticsSessionSummary::OnSlateUserInteraction

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.cpp, строка 221 · function

```
void FEditorAnalyticsSessionSummary::OnSlateUserInteraction(double CurrSlateInteractionTime)
```

AST · строки 221–235

```
223 Вызывает EditorAnalyticsProperties::UserInteractionCount.Update(GetStore(), [](uint32& InOutValue) { ++InOutValue; return true; })
230 Объявляет — double CurrTimeSecs = FPlatformTime::Seconds();
231 Если (UpdateUserIdleTime(CurrTimeSecs, /*bReset*/true))
233   Вызывает GetStore()->Flush(/*bAsync*/true, FTimespan::Zero())
```

<a id="sym-1312565"></a>

## FEditorAnalyticsSessionSummary::OnSlateUserInteraction::__anon238b84d00402

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.cpp, строка 224 · function

```
FEditorAnalyticsSessionSummary::OnSlateUserInteraction::__anon238b84d00402(uint32& InOutValue)
```

Лямбда AST · строки 224–227

```
223 Захват лямбды — []
225 Операция — ++InOutValue
226 Возвращает true
```

<a id="sym-1312566"></a>

## FEditorAnalyticsSessionSummary::OnEnterPIE

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.cpp, строка 237 · function

```
void FEditorAnalyticsSessionSummary::OnEnterPIE(const bool)
```

AST · строки 237–241

```
239 Вызывает EditorAnalyticsProperties::IsInPIE.Set(GetStore(), true)
240 Вызывает GetStore()->Flush(/*bAsync*/true, FTimespan::Zero())
```

<a id="sym-1312567"></a>

## FEditorAnalyticsSessionSummary::OnExitPIE

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.cpp, строка 243 · function

```
void FEditorAnalyticsSessionSummary::OnExitPIE(const bool)
```

AST · строки 243–247

```
245 Вызывает EditorAnalyticsProperties::IsInPIE.Set(GetStore(), false)
246 Вызывает GetStore()->Flush(/*bAsync*/true, FTimespan::Zero())
```

<a id="sym-1312568"></a>

## FEditorAnalyticsSessionSummary::OnDirtyPackageStateChanged

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.cpp, строка 249 · function

```
void FEditorAnalyticsSessionSummary::OnDirtyPackageStateChanged(UPackage * InPackage)
```

AST · строки 249–277

```
251 Если (InPackage->HasAnyPackageFlags(PKG_CompiledIn))
253   Завершает вызов без значения
255 Иначе
255   Если (InPackage->IsDirty())
257     Вызывает EditorAnalyticsProperties::DirtyPackageCount.Update(GetStore(), [](uint32& Actual) { ++Actual; return true; })
263   Иначе
265     Вызывает EditorAnalyticsProperties::DirtyPackageCount.Update(GetStore(), [](uint32& Actual) { if (Actual > 0) // In case the callback was register too late and missed some changes. { --Actual; return true; } return false; })
276 Вызывает GetStore()->Flush(/*bAsync*/true, FTimespan::Zero())
```

<a id="sym-1312569"></a>

## FEditorAnalyticsSessionSummary::OnDirtyPackageStateChanged::__anon238b84d00502

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.cpp, строка 258 · function

```
FEditorAnalyticsSessionSummary::OnDirtyPackageStateChanged::__anon238b84d00502(uint32& Actual)
```

Лямбда AST · строки 258–261

```
257 Захват лямбды — []
259 Операция — ++Actual
260 Возвращает true
```

<a id="sym-1312570"></a>

## FEditorAnalyticsSessionSummary::OnDirtyPackageStateChanged::__anon238b84d00602

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.cpp, строка 266 · function

```
FEditorAnalyticsSessionSummary::OnDirtyPackageStateChanged::__anon238b84d00602(uint32& Actual)
```

Лямбда AST · строки 266–273

```
265 Захват лямбды — []
267 Если (Actual > 0)
269   Операция — --Actual
270   Возвращает true
272 Возвращает false
```

<a id="sym-1312571"></a>

## FEditorAnalyticsSessionSummary::FEditorAnalyticsSessionSummary

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.h, строка 18 · prototype

```
FEditorAnalyticsSessionSummary::FEditorAnalyticsSessionSummary(TSharedPtr<IAnalyticsPropertyStore> Store,uint32 MonitorProcessId)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312557)

<a id="sym-1312572"></a>

## FEditorAnalyticsSessionSummary::UpdateSessionProgressInternal

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.h, строка 22 · prototype

```
bool FEditorAnalyticsSessionSummary::UpdateSessionProgressInternal(bool bCrashing)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312559)

Комментарий исходника

```
Invoked by base class FEngineAnalyticsSessionSummary at the configured update period.
```

<a id="sym-1312573"></a>

## FEditorAnalyticsSessionSummary::ShutdownInternal

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.h, строка 25 · prototype

```
void FEditorAnalyticsSessionSummary::ShutdownInternal()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312558)

Комментарий исходника

```
Invoked by base class FEngineAnalyticsSessionSummary on shutdown.
```

<a id="sym-1312574"></a>

## FEditorAnalyticsSessionSummary::UpdateUserIdleTime

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.h, строка 28 · prototype

```
bool FEditorAnalyticsSessionSummary::UpdateUserIdleTime(double CurrTimeSecs,bool bReset)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312560)

<a id="sym-1312575"></a>

## FEditorAnalyticsSessionSummary::OnSlateUserInteraction

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.h, строка 29 · prototype

```
void FEditorAnalyticsSessionSummary::OnSlateUserInteraction(double CurrSlateInteractionTime)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312564)

<a id="sym-1312576"></a>

## FEditorAnalyticsSessionSummary::OnEnterPIE

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.h, строка 30 · prototype

```
void FEditorAnalyticsSessionSummary::OnEnterPIE(const bool)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312566)

<a id="sym-1312577"></a>

## FEditorAnalyticsSessionSummary::OnExitPIE

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.h, строка 31 · prototype

```
void FEditorAnalyticsSessionSummary::OnExitPIE(const bool)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312567)

<a id="sym-1312578"></a>

## FEditorAnalyticsSessionSummary::OnDirtyPackageStateChanged

Source/Runtime/Engine/Private/Analytics/EditorAnalyticsSessionSummary.h, строка 32 · prototype

```
void FEditorAnalyticsSessionSummary::OnDirtyPackageStateChanged(UPackage * package)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312568)

<a id="sym-1312579"></a>

## EngineAnalyticsProperties::FProperties::Get

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 32 · function

```
const FProperties & EngineAnalyticsProperties::FProperties::Get()
```

Границы Ctags · строки 32–32

```
32 Объявляет — static FProperties Instance;
32 Возвращает Instance
```

<a id="sym-1312580"></a>

## EngineAnalyticsProperties::FProperties::FProperties

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 58 · function

```
EngineAnalyticsProperties::FProperties::FProperties()
```

AST · строки 58–81

```
59 Инициализирует — : Timestamp(TEXT("Timestamp")) , LastTickTimestamp(TEXT("LastTickTimestamp")) , SessionDurationSecs(TEXT("SessionDuration")) , EngineTickCount(TEXT("EngineTickCount")) , SessionTickCount(TEXT("SessionTickCount")) , UserActivity(TEXT("CurrentUserActivity")) , MonitorExitCode(TEXT("MonitorExitCode")) , AverageFPS(TEXT("AverageFPS")) , IsTerminating(TEXT("IsTerminating")) , IsHang(TEXT("IsHang")) , WasShutdown(TEXT("WasShutdown")) , IsCrashing(TEXT("IsCrash")) , IsGpuCrash(TEXT("GPUCrash")) , IsDeliberateCrash(TEXT("IsDeliberateCrash")) , IsVanilla(TEXT("IsVanilla")) , IsLowDriveSpace(TEXT("IsLowDriveSpace")) , WasDebuggerIgnored(TEXT("WasDebuggerIgnored")) , WasEverDebugged(TEXT("WasDebugged")) , IsCrcMissing(TEXT("IsCrcMissing")) , RunningOnBattery(TEXT("RunningOnBattery")) , IsUserLoggingOut(FAnalyticsSessionSummaryManager::IsUserLoggingOutProperty) , ShutdownType(FAnalyticsSessionSummaryManager::ShutdownTypeCodeProperty)
81 Пустое тело функции.
```

<a id="sym-1312581"></a>

## EngineAnalyticsProperties::GetAverageFPS

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 86 · function

```
float EngineAnalyticsProperties::GetAverageFPS()
```

AST · строки 86–89

```
88 Возвращает GAverageFPS
```

<a id="sym-1312582"></a>

## EngineAnalyticsProperties::GetEngineTickCount

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 91 · function

```
uint64 EngineAnalyticsProperties::GetEngineTickCount()
```

AST · строки 91–94

```
93 Возвращает GFrameCounter
```

<a id="sym-1312583"></a>

## EngineAnalyticsProperties::IsCrcExecutableMissing

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 96 · function

```
bool EngineAnalyticsProperties::IsCrcExecutableMissing()
```

AST · строки 96–111

```
99 Ветка препроцессора — #if PLATFORM_WINDOWS
100   Объявляет — const FString EngineDir = FPlatformMisc::EngineDir();
103   Объявляет — FString CrcPathRel = EngineDir / TEXT("Binaries") / FPlatformProcess::GetBinariesSubdirectory() / TEXT("CrashReportClientEditor.exe");
104   Объявляет — FString CrcPathDev = EngineDir / TEXT("Binaries") / FPlatformProcess::GetBinariesSubdirectory() / TEXT("CrashReportClientEditor-Win64-Development.exe");
105   Объявляет — FString CrcPathDbg = EngineDir / TEXT("Binaries") / FPlatformProcess::GetBinariesSubdirectory() / TEXT("CrashReportClientEditor-Win64-Debug.exe");
107   Возвращает !IFileManager::Get().FileExists(*CrcPathRel) && !IFileManager::Get().FileExists(*CrcPathDev) && !IFileManager::Get().FileExists(*CrcPathDbg)
108   Ветка препроцессора — #else
109     Возвращает false
```

<a id="sym-1312584"></a>

## EngineAnalyticsProperties::GetProjectName

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 113 · function

```
FString EngineAnalyticsProperties::GetProjectName(const UGeneralProjectSettings & ProjectSettings)
```

AST · строки 113–129

```
115 Объявляет — FString ProjectName = FApp::GetProjectName();
116 Если (ProjectName.Len() && ProjectSettings.ProjectName.Len())
118   Если (ProjectSettings.ProjectName != ProjectName)
120     Записывает в ProjectName значение ProjectName / ProjectSettings.ProjectName
123 Иначе
123   Если (ProjectName.IsEmpty())
125     Записывает в ProjectName значение ProjectSettings.ProjectName
128 Возвращает ProjectName
```

<a id="sym-1312585"></a>

## EngineAnalyticsProperties::GetUserActivityString

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 131 · function

```
FString EngineAnalyticsProperties::GetUserActivityString(const FUserActivity & InUserActivity)
```

AST · строки 131–134

```
133 Возвращает InUserActivity.ActionName.IsEmpty() ? UnknownUserActivity : InUserActivity.ActionName
```

<a id="sym-1312586"></a>

## EngineAnalyticsProperties::ShouldOverwriteShutdownType

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 136 · function

```
bool EngineAnalyticsProperties::ShouldOverwriteShutdownType(const int32 * ActualShutdownType,const int32 & ProposedShutdownType)
```

AST · строки 136–155

```
138 Если (static_cast<EAnalyticsSessionShutdownType>(ProposedShutdownType) == EAnalyticsSessionShutdownType::Crashed)
140   Возвращает true
142 Иначе
142   Если (static_cast<EAnalyticsSessionShutdownType>(*ActualShutdownType) == EAnalyticsSessionShutdownType::Crashed)
144     Возвращает false
146   Иначе
146     Если (static_cast<EAnalyticsSessionShutdownType>(ProposedShutdownType) == EAnalyticsSessionShutdownType::Debugged)
148       Возвращает true
150     Иначе
150       Если (static_cast<EAnalyticsSessionShutdownType>(*ActualShutdownType) == EAnalyticsSessionShutdownType::Debugged)
152         Возвращает false
154 Возвращает true
```

<a id="sym-1312587"></a>

## FEngineAnalyticsSessionSummary::FEngineAnalyticsSessionSummary

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 159 · function

```
FEngineAnalyticsSessionSummary::FEngineAnalyticsSessionSummary(TSharedPtr<IAnalyticsPropertyStore> InStore,uint32 InMonitorProcessId)
```

AST · строки 159–261

```
160 Инициализирует — : Store(MoveTemp(InStore)) , SessionStartTimeUtc(FDateTime::UtcNow()) , SessionStartTimeSecs(FPlatformTime::Seconds()) , CrcProcessId(InMonitorProcessId) , PersistPeriod(FTimespan::FromSeconds(10))
167 Объявляет — TArray<TSharedRef<IPlugin>> Plugins = IPluginManager::Get().GetEnabledPlugins();
168 Объявляет — TArray<FString> PluginNames;
169 Вызывает PluginNames.Reserve(Plugins.Num())
170 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
172   Вызывает PluginNames.Add(Plugin->GetName())
174 Вызывает PluginNames.Sort()
177 Объявляет — FString OSMajor;
178 Объявляет — FString OSMinor;
179 Вызывает FPlatformMisc::GetOSVersions(/*out*/ OSMajor, /*out*/ OSMinor)
181 Объявляет — FTextureMemoryStats TextureMemStats;
182 Вызывает RHIGetTextureMemoryStats(TextureMemStats)
185 Объявляет — const UGeneralProjectSettings& ProjectSettings = *GetDefault<UGeneralProjectSettings>();
188 Вызывает Store->Set(TEXT("Platform"), FString(FPlatformProperties::IniPlatformName()))
189 Ветка препроцессора — #if PLATFORM_MAC
190   Ветка препроцессора — #if PLATFORM_MAC_ARM64
191     Вызывает Store->Set(TEXT("UEBuildArch"), FString("AppleSilicon"))
192     Ветка препроцессора — #else
193       Вызывает Store->Set(TEXT("UEBuildArch"), FString("Intel(Mac)"))
196 Вызывает Store->Set(TEXT("OSMajor"), OSMajor)
197 Вызывает Store->Set(TEXT("OSMinor"), OSMinor)
198 Вызывает Store->Set(TEXT("OSVersion"), FPlatformMisc::GetOSVersion())
199 Вызывает Store->Set(TEXT("Is64BitOS"), true)
200 Вызывает Store->Set(TEXT("TotalPhysicalRAM"), FPlatformMemory::GetStats().TotalPhysical)
201 Вызывает Store->Set(TEXT("CPUPhysicalCores"), FPlatformMisc::NumberOfCores())
202 Вызывает Store->Set(TEXT("CPULogicalCores"), FPlatformMisc::NumberOfCoresIncludingHyperthreads())
203 Вызывает Store->Set(TEXT("CPUVendor"), FPlatformMisc::GetCPUVendor())
204 Вызывает Store->Set(TEXT("CPUBrand"), FPlatformMisc::GetCPUBrand())
205 Вызывает Store->Set(TEXT("CPUInfo"), FPlatformMisc::GetCPUInfo())
206 Вызывает Store->Set(TEXT("DesktopGPUAdapter"), FPlatformMisc::GetPrimaryGPUBrand())
207 Вызывает Store->Set(TEXT("RenderingGPUAdapter"), GRHIAdapterName)
208 Вызывает Store->Set(TEXT("GPUVendorID"), GRHIVendorId)
209 Вызывает Store->Set(TEXT("GPUDeviceID"), GRHIDeviceId)
210 Вызывает Store->Set(TEXT("GRHIDeviceRevision"), GRHIDeviceRevision)
211 Вызывает Store->Set(TEXT("GRHIAdapterInternalDriverVersion"), GRHIAdapterInternalDriverVersion)
212 Вызывает Store->Set(TEXT("GRHIAdapterUserDriverVersion"), GRHIAdapterUserDriverVersion)
213 Вызывает Store->Set(TEXT("GRHIName"), FString(GDynamicRHI ? GDynamicRHI->GetName() : TEXT("")))
214 Вызывает Store->Set(TEXT("GRHIAdapterDriverOnDenyList"), GRHIAdapterDriverOnDenyList)
215 Вызывает Store->Set(TEXT("GRHIAdapterMemory"), static_cast<uint64>(TextureMemStats.DedicatedVideoMemory))
216 Вызывает Store->Set(TEXT("ProjectName"), EngineAnalyticsProperties::GetProjectName(ProjectSettings))
217 Вызывает Store->Set(TEXT("ProjectID"), ProjectSettings.ProjectID.ToString(EGuidFormats::DigitsWithHyphens))
218 Вызывает Store->Set(TEXT("ProjectDescription"), ProjectSettings.Description)
219 Вызывает Store->Set(TEXT("ProjectVersion"), ProjectSettings.ProjectVersion)
220 Вызывает Store->Set(TEXT("EngineVersion"), FEngineVersion::Current().ToString(EVersionComponent::Changelist))
221 Вызывает Store->Set(TEXT("CommandLine"), FString(FCommandLine::GetForLogging()))
222 Вызывает Store->Set(TEXT("MonitorPid"), CrcProcessId)
223 Вызывает Store->Set(TEXT("Plugins"), FString::Join(PluginNames, TEXT(",")))
224 Вызывает Store->Set(TEXT("IsCrcMissing"), CrcProcessId != 0 ? false : EngineAnalyticsProperties::IsCrcExecutableMissing())
225 Вызывает Store->Set(TEXT("IsInEnterprise"), IProjectManager::Get().IsEnterpriseProject())
226 Вызывает Store->Set(TEXT("StartupTimestamp"), SessionStartTimeUtc)
228 Объявляет — FDateTime CurrTimeUtc = FDateTime::UtcNow();
231 Вызывает EngineAnalyticsProperties::FProperties::Get().Timestamp.Set(GetStore(), CurrTimeUtc)
232 Вызывает EngineAnalyticsProperties::FProperties::Get().LastTickTimestamp.Set(GetStore(), CurrTimeUtc)
233 Вызывает EngineAnalyticsProperties::FProperties::Get().SessionDurationSecs.Set(GetStore(), FPlatformTime::Seconds() - SessionStartTimeSecs)
234 Вызывает EngineAnalyticsProperties::FProperties::Get().EngineTickCount.Set(GetStore(), EngineAnalyticsProperties::GetEngineTickCount())
235 Вызывает EngineAnalyticsProperties::FProperties::Get().SessionTickCount.Set(GetStore(), CurrSessionTickCount)
236 Вызывает EngineAnalyticsProperties::FProperties::Get().UserActivity.Set(GetStore(), EngineAnalyticsProperties::GetUserActivityString(FUserActivityTracking::GetUserActivity()))
237 Вызывает EngineAnalyticsProperties::FProperties::Get().AverageFPS.Set(GetStore(), EngineAnalyticsProperties::GetAverageFPS())
238 Вызывает EngineAnalyticsProperties::FProperties::Get().IsTerminating.Set(GetStore(), false)
239 Вызывает EngineAnalyticsProperties::FProperties::Get().IsHang.Set(GetStore(), false)
240 Вызывает EngineAnalyticsProperties::FProperties::Get().WasShutdown.Set(GetStore(), false)
241 Вызывает EngineAnalyticsProperties::FProperties::Get().IsCrashing.Set(GetStore(), false)
242 Вызывает EngineAnalyticsProperties::FProperties::Get().IsGpuCrash.Set(GetStore(), false)
243 Вызывает EngineAnalyticsProperties::FProperties::Get().IsDeliberateCrash.Set(GetStore(), false)
244 Вызывает EngineAnalyticsProperties::FProperties::Get().IsUserLoggingOut.Set(GetStore(), false)
245 Вызывает EngineAnalyticsProperties::FProperties::Get().IsVanilla.Set(GetStore(), GEngine && GEngine->IsVanillaProduct())
246 Вызывает EngineAnalyticsProperties::FProperties::Get().IsLowDriveSpace.Set(GetStore(), false)
247 Вызывает EngineAnalyticsProperties::FProperties::Get().WasDebuggerIgnored.Set(GetStore(), false)
248 Вызывает EngineAnalyticsProperties::FProperties::Get().WasEverDebugged.Set(GetStore(), false)
249 Вызывает EngineAnalyticsProperties::FProperties::Get().ShutdownType.Set(GetStore(), (int32)EAnalyticsSessionShutdownType::Abnormal)
250 Вызывает EngineAnalyticsProperties::FProperties::Get().RunningOnBattery.Set(GetStore(), FPlatformMisc::IsRunningOnBattery())
252 Вызывает Store->Flush()
255 Вызывает FCoreDelegates::OnHandleSystemError.AddRaw(this, &FEngineAnalyticsSessionSummary::OnCrashing)
256 Вызывает FCoreDelegates::OnHandleSystemHang.AddRaw(this, &FEngineAnalyticsSessionSummary::OnHung)
257 Вызывает FCoreDelegates::GetApplicationWillTerminateDelegate().AddRaw(this, &FEngineAnalyticsSessionSummary::OnTerminate)
258 Вызывает FCoreDelegates::IsVanillaProductChanged.AddRaw(this, &FEngineAnalyticsSessionSummary::OnVanillaStateChanged)
259 Вызывает FCoreDelegates::OnUserLoginChangedEvent.AddRaw(this, &FEngineAnalyticsSessionSummary::OnUserLoginChanged)
260 Вызывает FUserActivityTracking::OnActivityChanged.AddRaw(this, &FEngineAnalyticsSessionSummary::OnUserActivity)
```

<a id="sym-1312588"></a>

## FEngineAnalyticsSessionSummary::Shutdown

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 263 · function

```
void FEngineAnalyticsSessionSummary::Shutdown()
```

AST · строки 263–282

```
265 Если (!bShutdown)
268   Вызывает ShutdownInternal()
270   Вызывает FCoreDelegates::OnHandleSystemError.RemoveAll(this)
271   Вызывает FCoreDelegates::OnHandleSystemHang.RemoveAll(this)
272   Вызывает FCoreDelegates::GetApplicationWillTerminateDelegate().RemoveAll(this)
273   Вызывает FCoreDelegates::IsVanillaProductChanged.RemoveAll(this)
274   Вызывает FCoreDelegates::OnUserLoginChangedEvent.RemoveAll(this)
275   Вызывает FUserActivityTracking::OnActivityChanged.RemoveAll(this)
277   Вызывает EngineAnalyticsProperties::FProperties::Get().WasShutdown.Set(GetStore(), true)
278   Вызывает EngineAnalyticsProperties::FProperties::Get().ShutdownType.Set(GetStore(), (int32)EAnalyticsSessionShutdownType::Shutdown, EngineAnalyticsProperties::ShouldOverwriteShutdownType)
279   Вызывает UpdateSessionProgress(/*bFlushAsync*/false, /*FlushTimeout*/FTimespan::MaxValue())
280   Записывает в bShutdown значение true
```

<a id="sym-1312589"></a>

## FEngineAnalyticsSessionSummary::Tick

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 284 · function

```
void FEngineAnalyticsSessionSummary::Tick(float DeltaTime)
```

AST · строки 284–312

```
286 Если (bShutdown)
288   Завершает вызов без значения
292 Вызывает EngineAnalyticsProperties::FProperties::Get().SessionTickCount.Update(GetStore(), [](uint64& Value) { ++Value; return true; })
295 Вызывает EngineAnalyticsProperties::FProperties::Get().AverageFPS.Set(GetStore(), EngineAnalyticsProperties::GetAverageFPS())
298 Вызывает EngineAnalyticsProperties::FProperties::Get().LastTickTimestamp.Set(GetStore(), FDateTime::UtcNow(), [](const FDateTime* Actual, const FDateTime& Proposed){ return Proposed >*Actual; })
301 Объявляет — bool bFlush = UpdateExternalProcessReporterState(/*bQuickCheck*/true);
304 Обновляет bFlush операцией |= с UpdateDebuggerStates()
307 Если (bFlush || FPlatformTime::Seconds() >= NextPersistTimeSeconds)
309   Вызывает UpdateSessionProgress()
310   Записывает в NextPersistTimeSeconds значение FPlatformTime::Seconds() + PersistPeriod.GetTotalSeconds()
```

<a id="sym-1312590"></a>

## FEngineAnalyticsSessionSummary::Tick::__anon6e16e0bf0102

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 292 · function

```
FEngineAnalyticsSessionSummary::Tick::__anon6e16e0bf0102(uint64& Value)
```

Лямбда AST · строки 292–292

```
292 Захват лямбды — []
292 Операция — ++Value
292 Возвращает true
```

<a id="sym-1312591"></a>

## FEngineAnalyticsSessionSummary::Tick::__anon6e16e0bf0202

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 298 · function

```
FEngineAnalyticsSessionSummary::Tick::__anon6e16e0bf0202(const FDateTime* Actual, const FDateTime& Proposed)
```

Лямбда AST · строки 298–298

```
298 Захват лямбды — []
298 Возвращает Proposed >*Actual
```

<a id="sym-1312592"></a>

## FEngineAnalyticsSessionSummary::OnCrashing

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 314 · function

```
void FEngineAnalyticsSessionSummary::OnCrashing()
```

AST · строки 314–324

```
316 Вызывает EngineAnalyticsProperties::FProperties::Get().IsCrashing.Set(GetStore(), true)
317 Вызывает EngineAnalyticsProperties::FProperties::Get().IsGpuCrash.Set(GetStore(), GIsGPUCrashed)
318 Вызывает EngineAnalyticsProperties::FProperties::Get().IsDeliberateCrash.Set(GetStore(), FGenericCrashContext::GetCrashTrigger() == ECrashTrigger::Deliberate)
320 Вызывает EngineAnalyticsProperties::FProperties::Get().ShutdownType.Set(GetStore(), (int32)EAnalyticsSessionShutdownType::Crashed)
323 Вызывает UpdateSessionProgress(/*bFlushAsync*/false, /*FlushTimeout*/FTimespan::FromMilliseconds(100), /*bCrashing*/true)
```

<a id="sym-1312593"></a>

## FEngineAnalyticsSessionSummary::OnHung

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 326 · function

```
void FEngineAnalyticsSessionSummary::OnHung()
```

AST · строки 326–331

```
328 Вызывает EngineAnalyticsProperties::FProperties::Get().IsHang.Set(GetStore(), true)
329 Вызывает EngineAnalyticsProperties::FProperties::Get().ShutdownType.Set(GetStore(), (int32)EAnalyticsSessionShutdownType::Hang, EngineAnalyticsProperties::ShouldOverwriteShutdownType)
330 Вызывает UpdateSessionProgress(/*bFlushAsync*/false, /*FlushTimeout*/FTimespan::FromMilliseconds(100))
```

<a id="sym-1312594"></a>

## FEngineAnalyticsSessionSummary::OnTerminate

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 333 · function

```
void FEngineAnalyticsSessionSummary::OnTerminate()
```

AST · строки 333–338

```
335 Вызывает EngineAnalyticsProperties::FProperties::Get().IsTerminating.Set(GetStore(), true)
336 Вызывает EngineAnalyticsProperties::FProperties::Get().ShutdownType.Set(GetStore(), (int32)EAnalyticsSessionShutdownType::Terminated, EngineAnalyticsProperties::ShouldOverwriteShutdownType)
337 Вызывает UpdateSessionProgress(/*bFlushAsync*/false, /*FlushTimeout*/FTimespan::FromMilliseconds(100))
```

<a id="sym-1312595"></a>

## FEngineAnalyticsSessionSummary::OnUserLoginChanged

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 340 · function

```
void FEngineAnalyticsSessionSummary::OnUserLoginChanged(bool bLoggingIn,int32,int32)
```

AST · строки 340–347

```
342 Если (!bLoggingIn)
344   Вызывает EngineAnalyticsProperties::FProperties::Get().IsUserLoggingOut.Set(GetStore(), true)
345   Вызывает UpdateSessionProgress(/*bFlushAsync*/false, /*FlushTimeout*/FTimespan::FromMilliseconds(100))
```

<a id="sym-1312596"></a>

## FEngineAnalyticsSessionSummary::OnVanillaStateChanged

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 349 · function

```
void FEngineAnalyticsSessionSummary::OnVanillaStateChanged(bool bIsVanilla)
```

AST · строки 349–353

```
351 Вызывает EngineAnalyticsProperties::FProperties::Get().IsVanilla.Set(GetStore(), bIsVanilla)
352 Вызывает UpdateSessionProgress()
```

<a id="sym-1312597"></a>

## FEngineAnalyticsSessionSummary::LowDriveSpaceDetected

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 355 · function

```
void FEngineAnalyticsSessionSummary::LowDriveSpaceDetected()
```

AST · строки 355–359

```
357 Вызывает EngineAnalyticsProperties::FProperties::Get().IsLowDriveSpace.Set(GetStore(), true)
358 Вызывает UpdateSessionProgress()
```

<a id="sym-1312598"></a>

## FEngineAnalyticsSessionSummary::OnUserActivity

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 361 · function

```
void FEngineAnalyticsSessionSummary::OnUserActivity(const FUserActivity & InUserActivity)
```

AST · строки 361–365

```
363 Вызывает EngineAnalyticsProperties::FProperties::Get().UserActivity.Set(GetStore(), EngineAnalyticsProperties::GetUserActivityString(InUserActivity))
364 Вызывает UpdateSessionProgress()
```

<a id="sym-1312599"></a>

## FEngineAnalyticsSessionSummary::UpdateSessionProgress

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 367 · function

```
void FEngineAnalyticsSessionSummary::UpdateSessionProgress(bool bFlushAsync,const FTimespan & FlushTimeout,bool bCrashing)
```

AST · строки 367–386

```
370 Вызывает UpdateSessionProgressInternal(bCrashing)
373 Вызывает EngineAnalyticsProperties::FProperties::Get().SessionDurationSecs.Set(GetStore(), FMath::FloorToInt(static_cast<float>(FPlatformTime::Seconds() - SessionStartTimeSecs)), [](const int32* Actual, const int32& Proposed) { return Proposed > *Actual; })
377 Вызывает EngineAnalyticsProperties::FProperties::Get().Timestamp.Set(GetStore(), FDateTime::UtcNow(), [](const FDateTime* Actual, const FDateTime& Proposed) { return Proposed > *Actual; })
381 Вызывает EngineAnalyticsProperties::FProperties::Get().EngineTickCount.Set(GetStore(), EngineAnalyticsProperties::GetEngineTickCount(), [](const uint64* Actual, const uint64& Proposed) { return Proposed > *Actual; })
385 Вызывает Store->Flush(bFlushAsync, FlushTimeout)
```

<a id="sym-1312600"></a>

## FEngineAnalyticsSessionSummary::UpdateSessionProgress::__anon6e16e0bf0302

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 374 · function

```
FEngineAnalyticsSessionSummary::UpdateSessionProgress::__anon6e16e0bf0302(const int32* Actual, const int32& Proposed)
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — []
374 Возвращает Proposed > *Actual
```

<a id="sym-1312601"></a>

## FEngineAnalyticsSessionSummary::UpdateSessionProgress::__anon6e16e0bf0402

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 378 · function

```
FEngineAnalyticsSessionSummary::UpdateSessionProgress::__anon6e16e0bf0402(const FDateTime* Actual, const FDateTime& Proposed)
```

Лямбда AST · строки 378–378

```
378 Захват лямбды — []
378 Возвращает Proposed > *Actual
```

<a id="sym-1312602"></a>

## FEngineAnalyticsSessionSummary::UpdateSessionProgress::__anon6e16e0bf0502

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 382 · function

```
FEngineAnalyticsSessionSummary::UpdateSessionProgress::__anon6e16e0bf0502(const uint64* Actual, const uint64& Proposed)
```

Лямбда AST · строки 382–382

```
382 Захват лямбды — []
382 Возвращает Proposed > *Actual
```

<a id="sym-1312603"></a>

## FEngineAnalyticsSessionSummary::UpdateExternalProcessReporterState

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 388 · function

```
bool FEngineAnalyticsSessionSummary::UpdateExternalProcessReporterState(bool bQuickCheck)
```

AST · строки 388–419

```
390 Если (CrcProcessId == 0)
392   Возвращает false
394 Иначе
394   Если (CrcExitCode.IsSet() && *CrcExitCode != ECrashExitCodes::OutOfProcessReporterExitedUnexpectedly)
396     Возвращает false
398   Иначе
398     Если (TOptional<int32> ExitCode = FGenericCrashContext::GetOutOfProcessCrashReporterExitCode())
400       Записывает в CrcExitCode значение MoveTemp(ExitCode)
401       Вызывает EngineAnalyticsProperties::FProperties::Get().MonitorExitCode.Set(GetStore(), *CrcExitCode)
402       Вызывает UpdateSessionProgress()
403       Возвращает true
405     Иначе
405       Если (bQuickCheck)
407         Возвращает false
409       Иначе
409         Если (!CrcExitCode.IsSet() && !FPlatformProcess::IsApplicationRunning(CrcProcessId))
412           Вызывает CrcExitCode.Emplace(ECrashExitCodes::OutOfProcessReporterExitedUnexpectedly)
413           Вызывает EngineAnalyticsProperties::FProperties::Get().MonitorExitCode.Set(GetStore(), *CrcExitCode)
414           Вызывает UpdateSessionProgress()
415           Возвращает true
418 Возвращает false
```

<a id="sym-1312604"></a>

## FEngineAnalyticsSessionSummary::UpdateDebuggerStates

Source/Runtime/Engine/Private/Analytics/EngineAnalyticsSessionSummary.cpp, строка 421 · function

```
bool FEngineAnalyticsSessionSummary::UpdateDebuggerStates()
```

AST · строки 421–451

```
423 Объявляет — bool bStateChanged = false;
424 Объявляет — bool bIgnoreDebugger = false;
426 Ветка препроцессора — #if !UE_BUILD_SHIPPING
427   Записывает в bIgnoreDebugger значение GIgnoreDebugger
431 Если (!bDebuggerIgnored && bIgnoreDebugger)
433   Записывает в bStateChanged значение true
434   Записывает в bDebuggerIgnored значение true
435   Записывает в bWasEverDebugged значение true
436   Вызывает EngineAnalyticsProperties::FProperties::Get().WasDebuggerIgnored.Set(GetStore(), true)
437   Вызывает EngineAnalyticsProperties::FProperties::Get().WasEverDebugged.Set(GetStore(), true)
438   Вызывает EngineAnalyticsProperties::FProperties::Get().ShutdownType.Set(GetStore(), (int32)EAnalyticsSessionShutdownType::Debugged, EngineAnalyticsProperties::ShouldOverwriteShutdownType)
442 Если (!bWasEverDebugged && FPlatformMisc::IsDebuggerPresent())
444   Записывает в bStateChanged значение true
445   Записывает в bWasEverDebugged значение true
446   Вызывает EngineAnalyticsProperties::FProperties::Get().WasEverDebugged.Set(GetStore(), true)
447   Вызывает EngineAnalyticsProperties::FProperties::Get().ShutdownType.Set(GetStore(), (int32)EAnalyticsSessionShutdownType::Debugged, EngineAnalyticsProperties::ShouldOverwriteShutdownType)
450 Возвращает bStateChanged
```

<a id="sym-1312605"></a>

## FNetConnAnalyticsVars::FNetConnAnalyticsVars

Source/Runtime/Engine/Private/Analytics/EngineNetAnalytics.cpp, строка 17 · function

```
FNetConnAnalyticsVars::FNetConnAnalyticsVars()
```

AST · строки 17–21

```
18 Инициализирует — : OutAckOnlyCount(0) , OutKeepAliveCount(0)
20 Пустое тело функции.
```

<a id="sym-1312606"></a>

## FNetConnAnalyticsVars::operator ==

Source/Runtime/Engine/Private/Analytics/EngineNetAnalytics.cpp, строка 23 · function

```
bool FNetConnAnalyticsVars::operator ==(const FNetConnAnalyticsVars & A) const
```

AST · строки 23–36

```
25 Возвращает OutAckOnlyCount == A.OutAckOnlyCount && OutKeepAliveCount == A.OutKeepAliveCount && OutOfOrderPacketsLostCount == A.OutOfOrderPacketsLostCount && OutOfOrderPacketsRecoveredCount == A.OutOfOrderPacketsRecoveredCount && OutOfOrderPacketsDuplicateCount == A.OutOfOrderPacketsDuplicateCount && /** Close results can't be shared - if either are set, equality comparison fails */ !CloseReason.IsValid() && !A.CloseReason.IsValid() && ClientCloseReasons == A.ClientCloseReasons && RecoveredFaults.OrderIndependentCompareEqual(A.RecoveredFaults) && FailedPingAddressesICMP == A.FailedPingAddressesICMP && FailedPingAddressesUDP == A.FailedPingAddressesUDP
```

<a id="sym-1312607"></a>

## FNetConnAnalyticsVars::CommitAnalytics

Source/Runtime/Engine/Private/Analytics/EngineNetAnalytics.cpp, строка 38 · function

```
void FNetConnAnalyticsVars::CommitAnalytics(FNetConnAnalyticsVars & AggregatedData)
```

AST · строки 38–63

```
40 Обновляет AggregatedData.OutAckOnlyCount операцией += с OutAckOnlyCount
41 Обновляет AggregatedData.OutKeepAliveCount операцией += с OutKeepAliveCount
42 Обновляет AggregatedData.OutOfOrderPacketsLostCount операцией += с OutOfOrderPacketsLostCount
43 Обновляет AggregatedData.OutOfOrderPacketsRecoveredCount операцией += с OutOfOrderPacketsRecoveredCount
44 Обновляет AggregatedData.OutOfOrderPacketsDuplicateCount операцией += с OutOfOrderPacketsDuplicateCount
46 Цикл — for (TMap<FString, int32>::TConstIterator It(RecoveredFaults); It; ++It)
48   Объявляет — int32& CountValue = AggregatedData.RecoveredFaults.FindOrAdd(It.Key());
50   Обновляет CountValue операцией += с It.Value()
53 Объявляет — FPerNetConnData& CurData = AggregatedData.PerConnectionData.AddDefaulted_GetRef();
55 Если (CloseReason.IsValid())
57   Записывает в CurData.CloseReason значение MoveTemp(CloseReason)
58   Записывает в CurData.ClientCloseReasons значение MoveTemp(ClientCloseReasons)
61 Вызывает AggregatedData.FailedPingAddressesICMP.Append(FailedPingAddressesICMP)
62 Вызывает AggregatedData.FailedPingAddressesUDP.Append(FailedPingAddressesUDP)
```

<a id="sym-1312608"></a>

## FNetConnAnalyticsData::SendAnalytics

Source/Runtime/Engine/Private/Analytics/EngineNetAnalytics.cpp, строка 70 · function

```
void FNetConnAnalyticsData::SendAnalytics()
```

AST · строки 70–562

```
72 Объявляет — using namespace UE::Net;
74 Объявляет — FNetConnAnalyticsVars NullVars;
75 Объявляет — const TSharedPtr<IAnalyticsProvider>& AnalyticsProvider = Aggregator->GetAnalyticsProvider();
77 Если (!(*this == NullVars) && AnalyticsProvider.IsValid())
79   Операция — struct FReasonCounter { FString ReasonStr; int32 Counter = 0; }
85   Объявляет — TArray<FReasonCounter> HeadCloseReasons;
86   Объявляет — TArray<FReasonCounter> FullCloseReasons;
87   Объявляет — TArray<FReasonCounter> HeadClientCloseReasons;
88   Объявляет — TArray<FReasonCounter> FullClientCloseReasons;
90   Объявляет — auto FindOrAddReason = [](TArray<FReasonCounter>& InArray, FString InReasonStr) -> int32& { for (FReasonCounter& CurEntry : InArray) { if (CurEntry.ReasonStr == InReasonStr) { return CurEntry.Counter; } } FReasonCounter& NewReason = InArray.AddDefaulted_GetRef(); NewReason.ReasonStr = InReasonStr; return NewReason.Counter; };
108   Перебор — for (const FPerNetConnData& CurData : PerConnectionData)
110     Если (!CurData.CloseReason.IsValid())
112       Объявляет — int32& CurHeadVal = FindOrAddReason(HeadCloseReasons, LexToString(ENetCloseResult::Unknown));
113       Объявляет — int32& CurFullVal = FindOrAddReason(FullCloseReasons, LexToString(ENetCloseResult::Unknown));
115       Операция — CurHeadVal++
116       Операция — CurFullVal++
118     Иначе
120       Объявляет — int32& CurHeadVal = FindOrAddReason(HeadCloseReasons, CurData.CloseReason->DynamicToString(ENetResultString::ResultEnumOnly));
122       Операция — CurHeadVal++
124       Объявляет — FString CurFullReason;
126       Цикл — for (FNetResult::FConstIterator It(*CurData.CloseReason); It; ++It)
128         Объявляет — FString CurReason = It->DynamicToString(ENetResultString::ResultEnumOnly);
129         Объявляет — TStringBuilder<256> CurFormattedReason;
131         Если (!CurFullReason.IsEmpty())
133           Вызывает CurFormattedReason.AppendChar(TEXT(','))
136         Вызывает CurFormattedReason.Append(ToCStr(CurReason))
138         Обновляет CurFullReason операцией += с CurFormattedReason.ToString()
141       Объявляет — int32& CurFullVal = FindOrAddReason(FullCloseReasons, CurFullReason);
143       Операция — CurFullVal++
146     Если (CurData.ClientCloseReasons.Num() > 0)
148       Объявляет — bool bFirstVal = true;
149       Объявляет — FString CurFullReason;
151       Перебор — for (const FString& CurClientReason : CurData.ClientCloseReasons)
153         Если (bFirstVal)
155           Объявляет — int32& CurHeadClientVal = FindOrAddReason(HeadClientCloseReasons, CurClientReason);
157           Операция — CurHeadClientVal++
160         Записывает в bFirstVal значение false
162         Объявляет — TStringBuilder<256> CurFormattedReason;
164         Если (!CurFullReason.IsEmpty())
166           Вызывает CurFormattedReason.AppendChar(TEXT(','))
169         Вызывает CurFormattedReason.Append(ToCStr(CurClientReason))
171         Обновляет CurFullReason операцией += с CurFormattedReason.ToString()
174       Объявляет — int32& CurFullVal = FindOrAddReason(FullClientCloseReasons, CurFullReason);
176       Операция — CurFullVal++
181   Объявляет — auto CounterSort = [](const FReasonCounter& A, const FReasonCounter& B) -> bool { return A.Counter < B.Counter; };
186   Вызывает HeadCloseReasons.Sort(CounterSort)
187   Вызывает FullCloseReasons.Sort(CounterSort)
188   Вызывает HeadClientCloseReasons.Sort(CounterSort)
189   Вызывает FullClientCloseReasons.Sort(CounterSort)
193   Операция — struct FFailedPingCounter { FString PingAddress; int32 Counter = 0; bool operator == (const FString& A) const { return PingAddress == A; } }
204   Объявляет — TArray<FFailedPingCounter> ProcessedFailedPingAddressesICMP;
205   Объявляет — TArray<FFailedPingCounter> ProcessedFailedPingAddressesUDP;
207   Перебор — for (const FString& CurFailedAddress : FailedPingAddressesICMP)
209     Объявляет — int32 ProcessedIdx = ProcessedFailedPingAddressesICMP.IndexOfByKey(CurFailedAddress);
211     Если (ProcessedIdx == INDEX_NONE)
213       Записывает в ProcessedIdx значение ProcessedFailedPingAddressesICMP.Add({CurFailedAddress, 0})
216     Операция — ProcessedFailedPingAddressesICMP[ProcessedIdx].Counter++
219   Перебор — for (const FString& CurFailedAddress : FailedPingAddressesUDP)
221     Объявляет — int32 ProcessedIdx = ProcessedFailedPingAddressesUDP.IndexOfByKey(CurFailedAddress);
223     Если (ProcessedIdx == INDEX_NONE)
225       Записывает в ProcessedIdx значение ProcessedFailedPingAddressesUDP.Add({CurFailedAddress, 0})
228     Операция — ProcessedFailedPingAddressesUDP[ProcessedIdx].Counter++
232   Объявляет — auto CounterSort = [](const FFailedPingCounter& A, const FFailedPingCounter& B) -> bool { return A.Counter < B.Counter; };
237   Вызывает ProcessedFailedPingAddressesICMP.Sort(CounterSort)
238   Вызывает ProcessedFailedPingAddressesUDP.Sort(CounterSort)
242   Вызывает UE_LOGF(LogNet, Log, "NetConnection Analytics:")
244   Вызывает UE_LOGF(LogNet, Log, " - OutAckOnlyCount: %llu", OutAckOnlyCount)
245   Вызывает UE_LOGF(LogNet, Log, " - OutKeepAliveCount: %llu", OutKeepAliveCount)
246   Вызывает UE_LOGF(LogNet, Log, " - OutOfOrderPacketsLostCount: %llu", OutOfOrderPacketsLostCount)
247   Вызывает UE_LOGF(LogNet, Log, " - OutOfOrderPacketsRecoveredCount: %llu", OutOfOrderPacketsRecoveredCount)
248   Вызывает UE_LOGF(LogNet, Log, " - OutOfOrderPacketsDuplicateCount: %llu", OutOfOrderPacketsDuplicateCount)
251   Если (HeadCloseReasons.Num() > 0)
253     Вызывает UE_LOGF(LogNet, Log, " - CloseReasons:")
255     Перебор — for (const FReasonCounter& CurCounter : HeadCloseReasons)
257       Вызывает UE_LOGF(LogNet, Log, "  - %ls: %i", ToCStr(CurCounter.ReasonStr), CurCounter.Counter)
261   Если (FullCloseReasons.Num() > 0)
263     Вызывает UE_LOGF(LogNet, Log, " - FullCloseReasons:")
265     Перебор — for (const FReasonCounter& CurCounter : FullCloseReasons)
267       Вызывает UE_LOGF(LogNet, Log, "  - %ls: %i", ToCStr(CurCounter.ReasonStr), CurCounter.Counter)
272   Если (HeadClientCloseReasons.Num() > 0)
274     Вызывает UE_LOGF(LogNet, Log, " - ClientCloseReasons:")
276     Перебор — for (const FReasonCounter& CurCounter : HeadClientCloseReasons)
278       Вызывает UE_LOGF(LogNet, Log, "  - %ls: %i", ToCStr(CurCounter.ReasonStr), CurCounter.Counter)
282   Если (FullClientCloseReasons.Num() > 0)
284     Вызывает UE_LOGF(LogNet, Log, " - FullClientCloseReasons:")
286     Перебор — for (const FReasonCounter& CurCounter : FullClientCloseReasons)
288       Вызывает UE_LOGF(LogNet, Log, "  - %ls: %i", ToCStr(CurCounter.ReasonStr), CurCounter.Counter)
292   Если (RecoveredFaults.Num() > 0)
294     Вызывает UE_LOGF(LogNet, Log, " - RecoveredFaults:")
296     Цикл — for (TMap<FString, int32>::TConstIterator It(RecoveredFaults); It; ++It)
298       Вызывает UE_LOGF(LogNet, Log, "  - %ls: %i", ToCStr(It.Key()), It.Value())
302   Если (ProcessedFailedPingAddressesICMP.Num() > 0)
304     Вызывает UE_LOGF(LogNet, Log, " - FailedPingAddressesICMP:")
306     Перебор — for (const FFailedPingCounter& CurCounter : ProcessedFailedPingAddressesICMP)
308       Вызывает UE_LOGF(LogNet, Log, "  - %ls: %i", ToCStr(CurCounter.PingAddress), CurCounter.Counter)
312   Если (ProcessedFailedPingAddressesUDP.Num() > 0)
314     Вызывает UE_LOGF(LogNet, Log, " - FailedPingAddressesUDP:")
316     Перебор — for (const FFailedPingCounter& CurCounter : ProcessedFailedPingAddressesUDP)
318       Вызывает UE_LOGF(LogNet, Log, "  - %ls: %i", ToCStr(CurCounter.PingAddress), CurCounter.Counter)
323   Объявляет — static const FString EZEventName = "Core.ServerNetConn";
324   Объявляет — static const FString EZAttrib_OutAckOnlyCount = "OutAckOnlyCount";
325   Объявляет — static const FString EZAttrib_OutKeepAliveCount = "OutKeepAliveCount";
326   Объявляет — static const FString EZAttrib_OutOfOrderPacketsLostCount = "OutOfOrderPacketsLostCount";
327   Объявляет — static const FString EZAttrib_OutOfOrderPacketsRecoveredCount = "OutOfOrderPacketsRecoveredCount";
328   Объявляет — static const FString EZAttrib_OutOfOrderPacketsDuplicateCount = "OutOfOrderPacketsDuplicateCount";
329   Объявляет — static const FString EZAttrib_CloseReasons = "CloseReasons";
330   Объявляет — static const FString EZAttrib_FullCloseReasons = "FullCloseReasons";
331   Объявляет — static const FString EZAttrib_ClientCloseReasons = "ClientCloseReasons";
332   Объявляет — static const FString EZAttrib_FullClientCloseReasons = "FullClientCloseReasons";
333   Объявляет — static const FString EZAttrib_RecoveredFaults = "RecoveredFaults";
334   Объявляет — static const FString EZAttrib_FailedPingICMP = "FailedPingICMP";
335   Объявляет — static const FString EZAttrib_FailedPingUDP = "FailedPingUDP";
336   Объявляет — static const FString EZAttrib_Reason = "Reason";
337   Объявляет — static const FString EZAttrib_Count = "Count";
338   Объявляет — static const FString EZAttrib_IP = "IP";
342   Операция — typedef TCondensedJsonPrintPolicy<TCHAR> FPrintPolicy;
343   Операция — class FAnalyticsJsonWriter : public TJsonStringWriter<FPrintPolicy> { public: explicit FAnalyticsJsonWriter(FString* Out) : TJsonStringWriter<FPrintPolicy>(Out, 0) { } }
352   Объявляет — FString CloseReasonsJsonStr;
354   Если (HeadCloseReasons.Num() > 0)
356     Объявляет — FAnalyticsJsonWriter CloseReasonsJsonWriter(&CloseReasonsJsonStr);
358     Вызывает CloseReasonsJsonWriter.WriteArrayStart()
360     Перебор — for (const FReasonCounter& CurCounter : HeadCloseReasons)
362       Вызывает CloseReasonsJsonWriter.WriteObjectStart()
364       Вызывает CloseReasonsJsonWriter.WriteValue(EZAttrib_Reason, ToCStr(CurCounter.ReasonStr))
365       Вызывает CloseReasonsJsonWriter.WriteValue(EZAttrib_Count, CurCounter.Counter)
367       Вызывает CloseReasonsJsonWriter.WriteObjectEnd()
370     Вызывает CloseReasonsJsonWriter.WriteArrayEnd()
371     Вызывает CloseReasonsJsonWriter.Close()
374   Объявляет — FString FullCloseReasonsJsonStr;
376   Если (FullCloseReasons.Num() > 0)
378     Объявляет — FAnalyticsJsonWriter FullCloseReasonsJsonWriter(&FullCloseReasonsJsonStr);
380     Вызывает FullCloseReasonsJsonWriter.WriteArrayStart()
382     Перебор — for (const FReasonCounter& CurCounter : FullCloseReasons)
384       Вызывает FullCloseReasonsJsonWriter.WriteObjectStart()
386       Вызывает FullCloseReasonsJsonWriter.WriteValue(EZAttrib_Reason, ToCStr(CurCounter.ReasonStr))
387       Вызывает FullCloseReasonsJsonWriter.WriteValue(EZAttrib_Count, CurCounter.Counter)
389       Вызывает FullCloseReasonsJsonWriter.WriteObjectEnd()
392     Вызывает FullCloseReasonsJsonWriter.WriteArrayEnd()
393     Вызывает FullCloseReasonsJsonWriter.Close()
397   Объявляет — FString ClientCloseReasonsJsonStr;
399   Если (HeadClientCloseReasons.Num() > 0)
401     Объявляет — FAnalyticsJsonWriter ClientCloseReasonsJsonWriter(&ClientCloseReasonsJsonStr);
403     Вызывает ClientCloseReasonsJsonWriter.WriteArrayStart()
405     Перебор — for (const FReasonCounter& CurCounter : HeadClientCloseReasons)
407       Вызывает ClientCloseReasonsJsonWriter.WriteObjectStart()
409       Вызывает ClientCloseReasonsJsonWriter.WriteValue(EZAttrib_Reason, ToCStr(CurCounter.ReasonStr))
410       Вызывает ClientCloseReasonsJsonWriter.WriteValue(EZAttrib_Count, CurCounter.Counter)
412       Вызывает ClientCloseReasonsJsonWriter.WriteObjectEnd()
415     Вызывает ClientCloseReasonsJsonWriter.WriteArrayEnd()
416     Вызывает ClientCloseReasonsJsonWriter.Close()
419   Объявляет — FString FullClientCloseReasonsJsonStr;
421   Если (FullClientCloseReasons.Num() > 0)
423     Объявляет — FAnalyticsJsonWriter FullClientCloseReasonsJsonWriter(&FullClientCloseReasonsJsonStr);
425     Вызывает FullClientCloseReasonsJsonWriter.WriteArrayStart()
427     Перебор — for (const FReasonCounter& CurCounter : FullClientCloseReasons)
429       Вызывает FullClientCloseReasonsJsonWriter.WriteObjectStart()
431       Вызывает FullClientCloseReasonsJsonWriter.WriteValue(EZAttrib_Reason, ToCStr(CurCounter.ReasonStr))
432       Вызывает FullClientCloseReasonsJsonWriter.WriteValue(EZAttrib_Count, CurCounter.Counter)
434       Вызывает FullClientCloseReasonsJsonWriter.WriteObjectEnd()
437     Вызывает FullClientCloseReasonsJsonWriter.WriteArrayEnd()
438     Вызывает FullClientCloseReasonsJsonWriter.Close()
442   Объявляет — FString RecoveredFaultsJsonStr;
444   Если (RecoveredFaults.Num() > 0)
446     Объявляет — FAnalyticsJsonWriter RecoveredFaultsJsonWriter(&RecoveredFaultsJsonStr);
448     Вызывает RecoveredFaultsJsonWriter.WriteArrayStart()
450     Цикл — for (TMap<FString, int32>::TConstIterator It(RecoveredFaults); It; ++It)
452       Вызывает RecoveredFaultsJsonWriter.WriteObjectStart()
454       Вызывает RecoveredFaultsJsonWriter.WriteValue(EZAttrib_Reason, ToCStr(It.Key()))
455       Вызывает RecoveredFaultsJsonWriter.WriteValue(EZAttrib_Count, It.Value())
457       Вызывает RecoveredFaultsJsonWriter.WriteObjectEnd()
460     Вызывает RecoveredFaultsJsonWriter.WriteArrayEnd()
461     Вызывает RecoveredFaultsJsonWriter.Close()
465   Объявляет — FString FailedPingAddressesICMPJsonStr;
467   Если (ProcessedFailedPingAddressesICMP.Num() > 0)
469     Объявляет — FAnalyticsJsonWriter FailedPingAddressesICMPJsonWriter(&FailedPingAddressesICMPJsonStr);
471     Вызывает FailedPingAddressesICMPJsonWriter.WriteArrayStart()
473     Перебор — for (const FFailedPingCounter& CurCounter : ProcessedFailedPingAddressesICMP)
475       Вызывает FailedPingAddressesICMPJsonWriter.WriteObjectStart()
477       Вызывает FailedPingAddressesICMPJsonWriter.WriteValue(EZAttrib_IP, ToCStr(CurCounter.PingAddress))
478       Вызывает FailedPingAddressesICMPJsonWriter.WriteValue(EZAttrib_Count, CurCounter.Counter)
480       Вызывает FailedPingAddressesICMPJsonWriter.WriteObjectEnd()
483     Вызывает FailedPingAddressesICMPJsonWriter.WriteArrayEnd()
484     Вызывает FailedPingAddressesICMPJsonWriter.Close()
487   Объявляет — FString FailedPingAddressesUDPJsonStr;
489   Если (ProcessedFailedPingAddressesUDP.Num() > 0)
491     Объявляет — FAnalyticsJsonWriter FailedPingAddressesUDPJsonWriter(&FailedPingAddressesUDPJsonStr);
493     Вызывает FailedPingAddressesUDPJsonWriter.WriteArrayStart()
495     Перебор — for (const FFailedPingCounter& CurCounter : ProcessedFailedPingAddressesUDP)
497       Вызывает FailedPingAddressesUDPJsonWriter.WriteObjectStart()
499       Вызывает FailedPingAddressesUDPJsonWriter.WriteValue(EZAttrib_IP, ToCStr(CurCounter.PingAddress))
500       Вызывает FailedPingAddressesUDPJsonWriter.WriteValue(EZAttrib_Count, CurCounter.Counter)
502       Вызывает FailedPingAddressesUDPJsonWriter.WriteObjectEnd()
505     Вызывает FailedPingAddressesUDPJsonWriter.WriteArrayEnd()
506     Вызывает FailedPingAddressesUDPJsonWriter.Close()
511   Объявляет — const int32 NumAttribs = 12;
512   Объявляет — TArray<FAnalyticsEventAttribute> Attrs;
514   Вызывает Attrs.Reserve(NumAttribs)
516   Вызывает AppendAnalyticsEventAttributeArray(Attrs, EZAttrib_OutAckOnlyCount, OutAckOnlyCount, EZAttrib_OutKeepAliveCount, OutKeepAliveCount, EZAttrib_OutOfOrderPacketsLostCount, OutOfOrderPacketsLostCount, EZAttrib_OutOfOrderPacketsRecoveredCount, OutOfOrderPacketsRecoveredCount, EZAttrib_OutOfOrderPacketsDuplicateCount, OutOfOrderPacketsDuplicateCount)
523   Если (CloseReasonsJsonStr.Len() > 0)
525     Вызывает AppendAnalyticsEventAttributeArray(Attrs, EZAttrib_CloseReasons, FJsonFragment(MoveTemp(CloseReasonsJsonStr)))
528   Если (FullCloseReasonsJsonStr.Len() > 0)
530     Вызывает AppendAnalyticsEventAttributeArray(Attrs, EZAttrib_FullCloseReasons, FJsonFragment(MoveTemp(FullCloseReasonsJsonStr)))
533   Если (ClientCloseReasonsJsonStr.Len() > 0)
535     Вызывает AppendAnalyticsEventAttributeArray(Attrs, EZAttrib_ClientCloseReasons, FJsonFragment(MoveTemp(ClientCloseReasonsJsonStr)))
538   Если (FullClientCloseReasonsJsonStr.Len() > 0)
540     Вызывает AppendAnalyticsEventAttributeArray(Attrs, EZAttrib_FullClientCloseReasons, FJsonFragment(MoveTemp(FullClientCloseReasonsJsonStr)))
543   Если (RecoveredFaultsJsonStr.Len() > 0)
545     Вызывает AppendAnalyticsEventAttributeArray(Attrs, EZAttrib_RecoveredFaults, FJsonFragment(MoveTemp(RecoveredFaultsJsonStr)))
548   Если (FailedPingAddressesICMPJsonStr.Len() > 0)
550     Вызывает AppendAnalyticsEventAttributeArray(Attrs, EZAttrib_FailedPingICMP, FJsonFragment(MoveTemp(FailedPingAddressesICMPJsonStr)))
553   Если (FailedPingAddressesUDPJsonStr.Len() > 0)
555     Вызывает AppendAnalyticsEventAttributeArray(Attrs, EZAttrib_FailedPingUDP, FJsonFragment(MoveTemp(FailedPingAddressesUDPJsonStr)))
558   Вызывает Aggregator->AppendGameInstanceAttributes(Attrs)
560   Вызывает AnalyticsProvider->RecordEvent(EZEventName, MoveTemp(Attrs))
```

<a id="sym-1312609"></a>

## FNetConnAnalyticsData::SendAnalytics::__anon1c67ba340102

Source/Runtime/Engine/Private/Analytics/EngineNetAnalytics.cpp, строка 92 · function

```
int32 & FNetConnAnalyticsData::SendAnalytics::__anon1c67ba340102(TArray<FReasonCounter>& InArray, FString InReasonStr)
```

Лямбда AST · строки 92–106

```
91 Захват лямбды — []
93 Перебор — for (FReasonCounter& CurEntry : InArray)
95   Если (CurEntry.ReasonStr == InReasonStr)
97     Возвращает CurEntry.Counter
101 Объявляет — FReasonCounter& NewReason = InArray.AddDefaulted_GetRef();
103 Записывает в NewReason.ReasonStr значение InReasonStr
105 Возвращает NewReason.Counter
```

<a id="sym-1312610"></a>

## FNetConnAnalyticsData::SendAnalytics::__anon1c67ba340202

Source/Runtime/Engine/Private/Analytics/EngineNetAnalytics.cpp, строка 182 · function

```
bool FNetConnAnalyticsData::SendAnalytics::__anon1c67ba340202(const FReasonCounter& A, const FReasonCounter& B)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — []
183 Возвращает A.Counter < B.Counter
```

<a id="sym-1312611"></a>

## FNetConnAnalyticsData::SendAnalytics::FFailedPingCounter::operator ==

Source/Runtime/Engine/Private/Analytics/EngineNetAnalytics.cpp, строка 198 · function

```
bool FNetConnAnalyticsData::SendAnalytics::FFailedPingCounter::operator ==(const FString & A) const
```

Результат определяет оператор == для левого операнда PingAddress и правого операнда A.

AST · строки 198–201

```
200 Возвращает PingAddress == A
```

<a id="sym-1312612"></a>

## FNetConnAnalyticsData::SendAnalytics::__anon1c67ba340302

Source/Runtime/Engine/Private/Analytics/EngineNetAnalytics.cpp, строка 233 · function

```
bool FNetConnAnalyticsData::SendAnalytics::__anon1c67ba340302(const FFailedPingCounter& A, const FFailedPingCounter& B)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — []
234 Возвращает A.Counter < B.Counter
```

<a id="sym-1312613"></a>

## FNetConnAnalyticsData::SendAnalytics::FAnalyticsJsonWriter::FAnalyticsJsonWriter

Source/Runtime/Engine/Private/Analytics/EngineNetAnalytics.cpp, строка 346 · function

```
FNetConnAnalyticsData::SendAnalytics::FAnalyticsJsonWriter::FAnalyticsJsonWriter(FString * Out)
```

AST · строки 346–348

```
346 Инициализирует — : TJsonStringWriter<FPrintPolicy>(Out, 0)
347 Пустое тело функции.
```

<a id="sym-1312614"></a>

## UAnimBlueprint::UAnimBlueprint

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 21 · function

```
UAnimBlueprint::UAnimBlueprint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–38

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в bUseMultiThreadedAnimationUpdate значение true
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Записывает в bRefreshExtensions значение true
29 Ветка препроцессора — #if WITH_EDITOR
30   Если (!HasAnyFlags(RF_ClassDefaultObject))
33     Вызывает FModuleManager::Get().LoadModuleChecked("AnimGraph")
36   Записывает в DefaultBindingClass значение FindObject<UClass>(nullptr, TEXT("/Script/AnimGraph.AnimGraphNodeBinding_Base"))
```

<a id="sym-1312615"></a>

## UAnimBlueprint::GetAnimBlueprintGeneratedClass

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 40 · function

```
UAnimBlueprintGeneratedClass * UAnimBlueprint::GetAnimBlueprintGeneratedClass() const
```

AST · строки 40–44

```
42 Объявляет — UAnimBlueprintGeneratedClass* Result = Cast<UAnimBlueprintGeneratedClass>(*GeneratedClass);
43 Возвращает Result
```

<a id="sym-1312616"></a>

## UAnimBlueprint::GetAnimBlueprintSkeletonClass

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 46 · function

```
UAnimBlueprintGeneratedClass * UAnimBlueprint::GetAnimBlueprintSkeletonClass() const
```

AST · строки 46–50

```
48 Объявляет — UAnimBlueprintGeneratedClass* Result = Cast<UAnimBlueprintGeneratedClass>(*SkeletonGeneratedClass);
49 Возвращает Result
```

<a id="sym-1312617"></a>

## UAnimBlueprint::Serialize

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 52 · function

```
void UAnimBlueprint::Serialize(FArchive & Ar)
```

AST · строки 52–61

```
54 Вызывает LLM_SCOPE(ELLMTag::Animation)
56 Вызывает Super::Serialize(Ar)
58 Ветка препроцессора — #if WITH_EDITOR
59   Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
```

<a id="sym-1312618"></a>

## UAnimBlueprint::GetBlueprintClass

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 65 · function

```
UClass * UAnimBlueprint::GetBlueprintClass() const
```

Возвращает результат UAnimBlueprintGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает UAnimBlueprintGeneratedClass::StaticClass()
```

<a id="sym-1312619"></a>

## UAnimBlueprint::FindOrAddGroup

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 70 · function

```
int32 UAnimBlueprint::FindOrAddGroup(FName GroupName)
```

AST · строки 70–94

```
72 Если (GroupName == NAME_None)
74   Возвращает INDEX_NONE
76 Иначе
79   Цикл — for (int32 Index = 0; Index < Groups.Num(); ++Index)
81     Если (Groups[Index].Name == GroupName)
83       Возвращает Index
88   Вызывает MarkPackageDirty()
89   Объявляет — FAnimGroupInfo& NewGroup = *(new (Groups) FAnimGroupInfo());
90   Записывает в NewGroup.Name значение GroupName
92   Возвращает Groups.Num() - 1
```

<a id="sym-1312620"></a>

## UAnimBlueprint::FindRootAnimBlueprint

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 96 · function

```
UAnimBlueprint * UAnimBlueprint::FindRootAnimBlueprint(const UAnimBlueprint * DerivedBlueprint)
```

AST · строки 96–110

```
98 Объявляет — UAnimBlueprint* ParentBP = nullptr;
101 Цикл — for (UClass* ParentClass = DerivedBlueprint->ParentClass; ParentClass && (UObject::StaticClass() != ParentClass); ParentClass = ParentClass->GetSuperClass())
103   Если (UAnimBlueprint* TestBP = Cast<UAnimBlueprint>(ParentClass->ClassGeneratedBy))
105     Записывает в ParentBP значение TestBP
109 Возвращает ParentBP
```

<a id="sym-1312621"></a>

## UAnimBlueprint::GetParentAnimBlueprint

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 112 · function

```
UAnimBlueprint * UAnimBlueprint::GetParentAnimBlueprint(const UAnimBlueprint * DerivedBlueprint)
```

AST · строки 112–123

```
114 Объявляет — UAnimBlueprint* ParentBP = nullptr;
115 Объявляет — UClass* ParentClass = DerivedBlueprint->ParentClass;
117 Если (UAnimBlueprint* TestBP = Cast<UAnimBlueprint>(ParentClass->ClassGeneratedBy))
119   Записывает в ParentBP значение TestBP
122 Возвращает ParentBP
```

<a id="sym-1312622"></a>

## UAnimBlueprint::GetAssetOverrideForNode

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 125 · function

```
FAnimParentNodeAssetOverride * UAnimBlueprint::GetAssetOverrideForNode(FGuid NodeGuid,bool bIgnoreSelf) const
```

AST · строки 125–147

```
127 Объявляет — TArray<UBlueprint*> Hierarchy;
128 Вызывает GetBlueprintHierarchyFromClass(GetAnimBlueprintGeneratedClass(), Hierarchy)
130 Цикл — for (int32 Idx = bIgnoreSelf ? 1 : 0 ; Idx < Hierarchy.Num() ; ++Idx)
132   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Hierarchy[Idx]))
134     Объявляет — FAnimParentNodeAssetOverride* Override = AnimBlueprint->ParentAssetOverrides.FindByPredicate([NodeGuid](const FAnimParentNodeAssetOverride& Other) { return Other.ParentNodeGuid == NodeGuid; });
139     Если (Override)
141       Возвращает Override
146 Возвращает nullptr
```

<a id="sym-1312623"></a>

## UAnimBlueprint::GetAssetOverrideForNode::__anonfbb640520102

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 135 · function

```
UAnimBlueprint::GetAssetOverrideForNode::__anonfbb640520102(const FAnimParentNodeAssetOverride& Other)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [NodeGuid]
136 Возвращает Other.ParentNodeGuid == NodeGuid
```

<a id="sym-1312624"></a>

## UAnimBlueprint::GetAssetOverrides

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 149 · function

```
bool UAnimBlueprint::GetAssetOverrides(TArray<FAnimParentNodeAssetOverride * > & OutOverrides)
```

AST · строки 149–174

```
151 Объявляет — TArray<UBlueprint*> Hierarchy;
152 Вызывает GetBlueprintHierarchyFromClass(GetAnimBlueprintGeneratedClass(), Hierarchy)
154 Перебор — for (UBlueprint* Blueprint : Hierarchy)
156   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Blueprint))
158     Перебор — for (FAnimParentNodeAssetOverride& Override : AnimBlueprint->ParentAssetOverrides)
160       Объявляет — bool OverrideExists = OutOverrides.ContainsByPredicate([Override](const FAnimParentNodeAssetOverride* Other) { return Override.ParentNodeGuid == Other->ParentNodeGuid; });
165       Если (!OverrideExists)
167         Вызывает OutOverrides.Add(&Override)
173 Возвращает OutOverrides.Num() > 0
```

<a id="sym-1312625"></a>

## UAnimBlueprint::GetAssetOverrides::__anonfbb640520202

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 161 · function

```
UAnimBlueprint::GetAssetOverrides::__anonfbb640520202(const FAnimParentNodeAssetOverride* Other)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [Override]
162 Возвращает Override.ParentNodeGuid == Other->ParentNodeGuid
```

<a id="sym-1312626"></a>

## UAnimBlueprint::PostLoad

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 176 · function

```
void UAnimBlueprint::PostLoad()
```

AST · строки 176–199

```
178 Вызывает LLM_SCOPE(ELLMTag::Animation)
180 Вызывает Super::PostLoad()
181 Ветка препроцессора — #if WITH_EDITOR
183   Объявляет — UAnimBlueprintGeneratedClass* AnimBPGeneratedClass = GetAnimBlueprintGeneratedClass();
185   Если (AnimBPGeneratedClass)
188     Вызывает ParentAssetOverrides.RemoveAll([AnimBPGeneratedClass](const FAnimParentNodeAssetOverride& Element) { if (!AnimBPGeneratedClass->GetNodePropertyIndexFromGuid(Element.ParentNodeGuid, EPropertySearchMode::Hierarchy)) { return true; } return false; })
```

<a id="sym-1312627"></a>

## UAnimBlueprint::PostLoad::__anonfbb640520302

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 189 · function

```
UAnimBlueprint::PostLoad::__anonfbb640520302(const FAnimParentNodeAssetOverride& Element)
```

Лямбда AST · строки 189–196

```
188 Захват лямбды — [AnimBPGeneratedClass]
190 Если (!AnimBPGeneratedClass->GetNodePropertyIndexFromGuid(Element.ParentNodeGuid, EPropertySearchMode::Hierarchy))
192   Возвращает true
195 Возвращает false
```

<a id="sym-1312628"></a>

## UAnimBlueprint::CanAlwaysRecompileWhilePlayingInEditor

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 201 · function

```
bool UAnimBlueprint::CanAlwaysRecompileWhilePlayingInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 201–204

```
203 Возвращает true
```

<a id="sym-1312629"></a>

## UAnimBlueprint::FindDiffs

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 206 · function

```
bool UAnimBlueprint::FindDiffs(const UBlueprint * OtherBlueprint,FDiffResults & Results) const
```

AST · строки 206–216

```
208 Объявляет — const UAnimBlueprint* OtherAnimBP = Cast<UAnimBlueprint>(OtherBlueprint);
209 Если (!OtherAnimBP)
211   Возвращает false
215 Возвращает true
```

<a id="sym-1312630"></a>

## UAnimBlueprint::SetObjectBeingDebugged

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 218 · function

```
void UAnimBlueprint::SetObjectBeingDebugged(UObject * NewObject)
```

AST · строки 218–224

```
221 Вызывает AnimationEditorUtils::SetupDebugLinkedAnimInstances(this, NewObject)
223 Вызывает Super::SetObjectBeingDebugged(NewObject)
```

<a id="sym-1312631"></a>

## UAnimBlueprint::SupportsEventGraphs

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 226 · function

```
bool UAnimBlueprint::SupportsEventGraphs() const
```

AST · строки 226–229

```
228 Возвращает GetDefault<UAnimBlueprintSettings>()->bAllowEventGraphs
```

<a id="sym-1312632"></a>

## UAnimBlueprint::SupportsAnimLayers

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 231 · function

```
bool UAnimBlueprint::SupportsAnimLayers() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 231–234

```
233 Возвращает true
```

<a id="sym-1312633"></a>

## UAnimBlueprint::SupportsDelegates

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 236 · function

```
bool UAnimBlueprint::SupportsDelegates() const
```

AST · строки 236–239

```
238 Возвращает GetDefault<UAnimBlueprintSettings>()->bAllowDelegates
```

<a id="sym-1312634"></a>

## UAnimBlueprint::SupportsMacros

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 241 · function

```
bool UAnimBlueprint::SupportsMacros() const
```

AST · строки 241–244

```
243 Возвращает GetDefault<UAnimBlueprintSettings>()->bAllowMacros
```

<a id="sym-1312635"></a>

## UAnimBlueprint::SupportsInputEvents

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 246 · function

```
bool UAnimBlueprint::SupportsInputEvents() const
```

AST · строки 246–259

```
253 Если (GetDefault<UAnimBlueprintSettings>()->bSupportInputEventsForBackwardsCompatibility)
255   Возвращает Super::SupportsInputEvents()
258 Возвращает false
```

<a id="sym-1312636"></a>

## UAnimBlueprint::AllowFunctionOverride

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 261 · function

```
bool UAnimBlueprint::AllowFunctionOverride(const UFunction * const InFunction) const
```

AST · строки 261–279

```
263 Вызывает check(InFunction)
265 Если (!GetDefault<UAnimBlueprintSettings>()->bRestrictBaseFunctionOverrides)
267   Возвращает true
270 Объявляет — UClass* OwnerClass = InFunction->GetOwnerClass();
271 Если (OwnerClass == UAnimInstance::StaticClass())
273   Возвращает GetDefault<UAnimBlueprintSettings>()->BaseFunctionOverrideAllowList.Contains(InFunction->GetFName())
275 Иначе
277   Возвращает true
```

<a id="sym-1312637"></a>

## UAnimBlueprint::PostEditChangeProperty

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 281 · function

```
void UAnimBlueprint::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 281–292

```
283 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
285 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
288 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimBlueprint, bEnableLinkedAnimLayerInstanceSharing))
290   Записывает в bRefreshExtensions значение true
```

<a id="sym-1312638"></a>

## UAnimBlueprint::GetTypeActions

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 294 · function

```
void UAnimBlueprint::GetTypeActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 294–300

```
296 Вызывает Super::GetTypeActions(ActionRegistrar)
298 Объявляет — const IAnimationBlueprintEditorModule& AnimationBlueprintEditorModule = FModuleManager::LoadModuleChecked<IAnimationBlueprintEditorModule>(TEXT("AnimationBlueprintEditor"));
299 Вызывает AnimationBlueprintEditorModule.GetTypeActions(ActionRegistrar)
```

<a id="sym-1312639"></a>

## UAnimBlueprint::GetInstanceActions

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 302 · function

```
void UAnimBlueprint::GetInstanceActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 302–308

```
304 Вызывает Super::GetInstanceActions(ActionRegistrar)
306 Объявляет — const IAnimationBlueprintEditorModule& AnimationBlueprintEditorModule = FModuleManager::LoadModuleChecked<IAnimationBlueprintEditorModule>(TEXT("AnimationBlueprintEditor"));
307 Вызывает AnimationBlueprintEditorModule.GetInstanceActions(this, ActionRegistrar)
```

<a id="sym-1312640"></a>

## UAnimBlueprint::GetPreviewMesh

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 312 · function

```
USkeletalMesh * UAnimBlueprint::GetPreviewMesh(bool bFindIfNotSet)
```

AST · строки 312–323

```
314 Ветка препроцессора — #if WITH_EDITORONLY_DATA
315   Если (!PreviewSkeletalMesh.IsValid())
317     Вызывает PreviewSkeletalMesh.LoadSynchronous()
319   Возвращает PreviewSkeletalMesh.Get()
320   Ветка препроцессора — #else
321     Возвращает nullptr
```

<a id="sym-1312641"></a>

## UAnimBlueprint::GetPreviewMesh

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 325 · function

```
USkeletalMesh * UAnimBlueprint::GetPreviewMesh() const
```

AST · строки 325–336

```
327 Ветка препроцессора — #if WITH_EDITORONLY_DATA
328   Если (!PreviewSkeletalMesh.IsValid())
330     Вызывает PreviewSkeletalMesh.LoadSynchronous()
332   Возвращает PreviewSkeletalMesh.Get()
333   Ветка препроцессора — #else
334     Возвращает nullptr
```

<a id="sym-1312642"></a>

## UAnimBlueprint::SetPreviewMesh

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 338 · function

```
void UAnimBlueprint::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty)
```

AST · строки 338–347

```
340 Ветка препроцессора — #if WITH_EDITORONLY_DATA
341   Если (bMarkAsDirty)
343     Вызывает Modify()
345   Записывает в PreviewSkeletalMesh значение PreviewMesh
```

<a id="sym-1312643"></a>

## UAnimBlueprint::SetPreviewAnimationBlueprint

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 349 · function

```
void UAnimBlueprint::SetPreviewAnimationBlueprint(UAnimBlueprint * InPreviewAnimationBlueprint)
```

AST · строки 349–355

```
351 Ветка препроцессора — #if WITH_EDITORONLY_DATA
352   Вызывает Modify()
353   Записывает в PreviewAnimationBlueprint значение InPreviewAnimationBlueprint
```

<a id="sym-1312644"></a>

## UAnimBlueprint::GetPreviewAnimationBlueprint

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 357 · function

```
UAnimBlueprint * UAnimBlueprint::GetPreviewAnimationBlueprint() const
```

AST · строки 357–368

```
359 Ветка препроцессора — #if WITH_EDITORONLY_DATA
360   Если (!PreviewAnimationBlueprint.IsValid())
362     Вызывает PreviewAnimationBlueprint.LoadSynchronous()
364   Возвращает PreviewAnimationBlueprint.Get()
365   Ветка препроцессора — #else
366     Возвращает nullptr
```

<a id="sym-1312645"></a>

## UAnimBlueprint::SetPreviewAnimationBlueprintApplicationMethod

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 370 · function

```
void UAnimBlueprint::SetPreviewAnimationBlueprintApplicationMethod(EPreviewAnimationBlueprintApplicationMethod InMethod)
```

AST · строки 370–376

```
372 Ветка препроцессора — #if WITH_EDITORONLY_DATA
373   Вызывает Modify()
374   Записывает в PreviewAnimationBlueprintApplicationMethod значение InMethod
```

<a id="sym-1312646"></a>

## UAnimBlueprint::GetPreviewAnimationBlueprintApplicationMethod

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 378 · function

```
EPreviewAnimationBlueprintApplicationMethod UAnimBlueprint::GetPreviewAnimationBlueprintApplicationMethod() const
```

AST · строки 378–385

```
380 Ветка препроцессора — #if WITH_EDITORONLY_DATA
381   Возвращает PreviewAnimationBlueprintApplicationMethod
382   Ветка препроцессора — #else
383     Возвращает EPreviewAnimationBlueprintApplicationMethod::LinkedLayers
```

<a id="sym-1312647"></a>

## UAnimBlueprint::SetPreviewAnimationBlueprintTag

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 387 · function

```
void UAnimBlueprint::SetPreviewAnimationBlueprintTag(FName InTag)
```

AST · строки 387–393

```
389 Ветка препроцессора — #if WITH_EDITORONLY_DATA
390   Вызывает Modify()
391   Записывает в PreviewAnimationBlueprintTag значение InTag
```

<a id="sym-1312648"></a>

## UAnimBlueprint::GetPreviewAnimationBlueprintTag

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 395 · function

```
FName UAnimBlueprint::GetPreviewAnimationBlueprintTag() const
```

AST · строки 395–402

```
397 Ветка препроцессора — #if WITH_EDITORONLY_DATA
398   Возвращает PreviewAnimationBlueprintTag
399   Ветка препроцессора — #else
400     Возвращает NAME_None
```

<a id="sym-1312649"></a>

## UAnimBlueprint::IsObjectBeingDebugged

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 404 · function

```
bool UAnimBlueprint::IsObjectBeingDebugged(const UObject * Object) const
```

AST · строки 404–415

```
406 Ветка препроцессора — #if WITH_EDITOR
408   Объявляет — const UAnimBlueprint* RootBP = UAnimBlueprint::FindRootAnimBlueprint(this);
409   Объявляет — const UAnimBlueprint* DebugBP = RootBP ? RootBP : this;
411   Возвращает DebugBP->GetObjectBeingDebugged() == Object
412   Ветка препроцессора — #else
413     Возвращает false
```

<a id="sym-1312650"></a>

## UAnimBlueprint::GetDebugData

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 417 · function

```
FAnimBlueprintDebugData * UAnimBlueprint::GetDebugData() const
```

AST · строки 417–429

```
419 Ветка препроцессора — #if WITH_EDITORONLY_DATA
421   Объявляет — const UAnimBlueprint* RootBP = UAnimBlueprint::FindRootAnimBlueprint(this);
422   Объявляет — const UAnimBlueprint* DebugBP = RootBP ? RootBP : this;
423   Объявляет — UAnimBlueprintGeneratedClass* AnimClass = DebugBP->GetAnimBlueprintGeneratedClass();
425   Возвращает AnimClass ? &AnimClass->GetAnimBlueprintDebugData() : nullptr
426   Ветка препроцессора — #else
427     Возвращает nullptr
```

<a id="sym-1312651"></a>

## UAnimBlueprint::IsCompatible

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 432 · function

```
bool UAnimBlueprint::IsCompatible(const UAnimBlueprint * InAnimBlueprint) const
```

AST · строки 432–447

```
434 Если (InAnimBlueprint->bIsTemplate)
437   Возвращает true
440 Если (InAnimBlueprint->BlueprintType == BPTYPE_Interface)
443   Возвращает true
446 Возвращает (TargetSkeleton != nullptr && TargetSkeleton->IsCompatibleForEditor(InAnimBlueprint->TargetSkeleton))
```

<a id="sym-1312652"></a>

## UAnimBlueprint::IsCompatibleByAssetString

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 449 · function

```
bool UAnimBlueprint::IsCompatibleByAssetString(const FString & InSkeletonAsset,bool bInIsTemplate,bool bInIsInterface) const
```

AST · строки 449–464

```
451 Если (bInIsTemplate)
454   Возвращает true
457 Если (bInIsInterface)
460   Возвращает true
463 Возвращает (TargetSkeleton != nullptr && TargetSkeleton->IsCompatibleForEditor(InSkeletonAsset))
```

<a id="sym-1312653"></a>

## UAnimBlueprint::NotifyGraphRenamed

Source/Runtime/Engine/Private/AnimBlueprint.cpp, строка 466 · function

```
void UAnimBlueprint::NotifyGraphRenamed(class UEdGraph * Graph,FName OldName,FName NewName)
```

AST · строки 466–469

```
468 Вызывает OnGraphRenamedEvent().Broadcast(Graph, OldName, NewName)
```

<a id="sym-1312654"></a>

## UE::Anim::IMPLEMENT_NOTIFY_CONTEXT_INTERFACE

Source/Runtime/Engine/Private/Animation/ActiveMontageInstanceScope.cpp, строка 8 · function

```
UE::Anim::IMPLEMENT_NOTIFY_CONTEXT_INTERFACE(FAnimNotifyMontageInstanceContext)
```

Границы Ctags · строки 8–13

```
12 Пустое тело функции.
```

<a id="sym-1312655"></a>

## FEncounteredStateMachineStack::FEncounteredStateMachineStack

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 14 · function

```
FEncounteredStateMachineStack::FEncounteredStateMachineStack(const FEncounteredStateMachineStack & ParentStack,int32 InStateMachineIndex,int32 InStateIndex)
```

AST · строки 14–18

```
14 Инициализирует — : StateStack(ParentStack.StateStack)
17 Вызывает StateStack.Emplace(InStateMachineIndex, InStateIndex)
```

<a id="sym-1312656"></a>

## FEncounteredStateMachineStack::FEncounteredStateMachineStack

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 20 · function

```
FEncounteredStateMachineStack::FEncounteredStateMachineStack(int32 InStateMachineIndex,int32 InStateIndex)
```

Передаёт управление StateStack.Emplace с аргументами InStateMachineIndex, InStateIndex. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает StateStack.Emplace(InStateMachineIndex, InStateIndex)
```

<a id="sym-1312657"></a>

## FEncounteredStateMachineStack::InitStack

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 25 · function

```
FEncounteredStateMachineStack FEncounteredStateMachineStack::InitStack(const FEncounteredStateMachineStack & ParentStack,int32 InStateMachineIndex,int32 InStateIndex)
```

Возвращает результат FEncounteredStateMachineStack с аргументами ParentStack, InStateMachineIndex, InStateIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FEncounteredStateMachineStack(ParentStack, InStateMachineIndex, InStateIndex)
```

<a id="sym-1312658"></a>

## FEncounteredStateMachineStack::InitStack

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 30 · function

```
FEncounteredStateMachineStack FEncounteredStateMachineStack::InitStack(int32 InStateMachineIndex,int32 InStateIndex)
```

Возвращает результат FEncounteredStateMachineStack с аргументами InStateMachineIndex, InStateIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FEncounteredStateMachineStack(InStateMachineIndex, InStateIndex)
```

<a id="sym-1312659"></a>

## __anon840d88530111::FFullDepthContextRegistry::Get

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 52 · function

```
FFullDepthContextRegistry & __anon840d88530111::FFullDepthContextRegistry::Get()
```

Границы Ctags · строки 52–57

```
55 Объявляет — static FFullDepthContextRegistry* Registry = new FFullDepthContextRegistry();
56 Возвращает *Registry
```

<a id="sym-1312660"></a>

## __anon840d88530111::FAnimNotifyStateMachineFullDepthContext::FAnimNotifyStateMachineFullDepthContext

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 66 · function

```
__anon840d88530111::FAnimNotifyStateMachineFullDepthContext::FAnimNotifyStateMachineFullDepthContext(const FEncounteredStateMachineStack & InEncounteredStateMachines)
```

AST · строки 66–74

```
67 Инициализирует — : UE::Anim::FAnimNotifyStateMachineContext(InEncounteredStateMachines)
69 Вызывает FullStateStack.Append(InEncounteredStateMachines.StateStack.GetData(), InEncounteredStateMachines.StateStack.Num())
71 Объявляет — FFullDepthContextRegistry& Registry = FFullDepthContextRegistry::Get();
72 Объявляет — UE::TScopeLock RegistryLock(Registry.Mutex);
73 Вызывает Registry.LiveContexts.Add(this)
```

<a id="sym-1312661"></a>

## __anon840d88530111::FAnimNotifyStateMachineFullDepthContext::~FAnimNotifyStateMachineFullDepthContext

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 76 · function

```
__anon840d88530111::FAnimNotifyStateMachineFullDepthContext::~FAnimNotifyStateMachineFullDepthContext()
```

AST · строки 76–81

```
78 Объявляет — FFullDepthContextRegistry& Registry = FFullDepthContextRegistry::Get();
79 Объявляет — UE::TScopeLock RegistryLock(Registry.Mutex);
80 Вызывает Registry.LiveContexts.Remove(this)
```

<a id="sym-1312662"></a>

## UE::Anim::IMPLEMENT_NOTIFY_CONTEXT_INTERFACE

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 89 · function

```
UE::Anim::IMPLEMENT_NOTIFY_CONTEXT_INTERFACE(FAnimNotifyStateMachineContext)
```

Границы Ctags · строки 89–110

```
97 Если (bClampStateMachineContextStack)
99   Объявляет — FEncounteredStateMachineStack ClampedStack;
100   Объявляет — const int32 NumEntriesToKeep = FMath::Min(SourceStack.StateStack.Num(), ClampedStack.StateStack.Max());
101   Цикл — for (int32 EntryIndex = 0; EntryIndex < NumEntriesToKeep; ++EntryIndex)
103     Вызывает ClampedStack.StateStack.Add(SourceStack.StateStack[EntryIndex])
105   Возвращает ClampedStack
109 Возвращает SourceStack
```

<a id="sym-1312663"></a>

## UE::Anim::Private::GetEffectiveStateStack

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 115 · function

```
TConstArrayView<FEncounteredStateMachineStack::FStateMachineEntry> UE::Anim::Private::GetEffectiveStateStack(const FAnimNotifyStateMachineContext & Context)
```

AST · строки 115–128

```
118 Если (bClampStateMachineContextStack && Context.EncounteredStateMachines.StateStack.Num() == FEncounteredStateMachineStack().StateStack.Max())
120   Объявляет — FFullDepthContextRegistry& Registry = FFullDepthContextRegistry::Get();
121   Объявляет — UE::TScopeLock RegistryLock(Registry.Mutex);
122   Если (Registry.LiveContexts.Contains(&Context))
124     Возвращает static_cast<const FAnimNotifyStateMachineFullDepthContext&>(Context).FullStateStack
127 Возвращает Context.EncounteredStateMachines.StateStack
```

<a id="sym-1312664"></a>

## UE::Anim::FAnimNotifyStateMachineContext::FAnimNotifyStateMachineContext

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 132 · function

```
UE::Anim::FAnimNotifyStateMachineContext::FAnimNotifyStateMachineContext(const FEncounteredStateMachineStack & InEncounteredStateMachines)
```

AST · строки 132–135

```
133 Инициализирует — : EncounteredStateMachines(ClampStackToInlineCapacity(InEncounteredStateMachines))
134 Пустое тело функции.
```

<a id="sym-1312665"></a>

## UE::Anim::FAnimNotifyStateMachineContext::IsStateMachineInContext

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 137 · function

```
bool UE::Anim::FAnimNotifyStateMachineContext::IsStateMachineInContext(int32 StateMachineIndex) const
```

AST · строки 137–147

```
139 Перебор — for (const FEncounteredStateMachineStack::FStateMachineEntry& Entry : Private::GetEffectiveStateStack(*this))
141   Если (Entry.StateMachineIndex == StateMachineIndex)
143     Возвращает true
146 Возвращает false
```

<a id="sym-1312666"></a>

## UE::Anim::FAnimNotifyStateMachineContext::IsStateInStateMachineInContext

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 149 · function

```
bool UE::Anim::FAnimNotifyStateMachineContext::IsStateInStateMachineInContext(int32 StateMachineIndex,int32 StateIndex) const
```

AST · строки 149–159

```
151 Перебор — for (const FEncounteredStateMachineStack::FStateMachineEntry& Entry : Private::GetEffectiveStateStack(*this))
153   Если (Entry.StateMachineIndex == StateMachineIndex && Entry.StateIndex == StateIndex)
155     Возвращает true
158 Возвращает false
```

<a id="sym-1312667"></a>

## UE::Anim::IMPLEMENT_ANIMGRAPH_MESSAGE

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 161 · prototype

```
UE::Anim::IMPLEMENT_ANIMGRAPH_MESSAGE(FActiveStateMachineScope)
```

[Одноимённые определения макроса](macros.md#macro-628)

<a id="sym-1312668"></a>

## UE::Anim::__anon840d88530202

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 165 · function

```
UE::Anim::__anon840d88530202()
```

Лямбда AST · строки 165–175

```
164 Захват лямбды — [&InContext, StateMachine, InStateIndex]
166 Объявляет — const int32 StateMachineIndex = GetStateMachineIndex(StateMachine, InContext);
167 Если (FActiveStateMachineScope* ParentStateMachineScope = InContext.GetMessage<FActiveStateMachineScope>())
169   Возвращает FEncounteredStateMachineStack::InitStack(ParentStateMachineScope->ActiveStateMachines, StateMachineIndex, InStateIndex)
171 Иначе
173   Возвращает FEncounteredStateMachineStack::InitStack(StateMachineIndex, InStateIndex)
```

<a id="sym-1312669"></a>

## UE::Anim::FActiveStateMachineScope::FActiveStateMachineScope

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 163 · function

```
UE::Anim::FActiveStateMachineScope::FActiveStateMachineScope(const FAnimationBaseContext & InContext,FAnimNode_StateMachine * StateMachine,int32 InStateIndex)
```

AST · строки 163–177

```
164 Инициализирует — : ActiveStateMachines([&InContext, StateMachine, InStateIndex]() { const int32 StateMachineIndex = GetStateMachineIndex(StateMachine, InContext); if (FActiveStateMachineScope* ParentStateMachineScope = InContext.GetMessage<FActiveStateMachineScope>()) { return FEncounteredStateMachineStack::InitStack(ParentStateMachineScope->ActiveStateMachines, StateMachineIndex, InStateIndex); } else { return FEncounteredStateMachineStack::InitStack(StateMachineIndex, InStateIndex); } }())
176 Пустое тело функции.
```

<a id="sym-1312670"></a>

## UE::Anim::FActiveStateMachineScope::GetStateMachineIndex

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 179 · function

```
int32 UE::Anim::FActiveStateMachineScope::GetStateMachineIndex(FAnimNode_StateMachine * StateMachine,const FAnimationBaseContext & Context)
```

AST · строки 179–188

```
181 Если (Context.AnimInstanceProxy && Context.AnimInstanceProxy->GetAnimClassInterface())
183   Объявляет — const int32 NumProperties = Context.AnimInstanceProxy->GetAnimClassInterface()->GetAnimNodeProperties().Num();
184   Объявляет — const int32 StateMachineIndex = NumProperties - 1 - StateMachine->GetNodeIndex();
185   Возвращает StateMachineIndex
187 Возвращает INDEX_NONE
```

<a id="sym-1312671"></a>

## UE::Anim::FActiveStateMachineScope::MakeUniqueEventContextData

Source/Runtime/Engine/Private/Animation/ActiveStateMachineScope.cpp, строка 190 · function

```
TUniquePtr<const IAnimNotifyEventContextDataInterface> UE::Anim::FActiveStateMachineScope::MakeUniqueEventContextData() const
```

AST · строки 190–202

```
195 Если (bClampStateMachineContextStack && ActiveStateMachines.StateStack.Num() > FEncounteredStateMachineStack().StateStack.Max())
198   Возвращает MakeUnique<const FAnimNotifyStateMachineFullDepthContext>(ActiveStateMachines)
201 Возвращает MakeUnique<const FAnimNotifyStateMachineContext>(ActiveStateMachines)
```

<a id="sym-1312672"></a>

## UAimOffsetBlendSpace::UAimOffsetBlendSpace

Source/Runtime/Engine/Private/Animation/AimOffsetBlendSpace.cpp, строка 11 · function

```
UAimOffsetBlendSpace::UAimOffsetBlendSpace(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1312673"></a>

## UAimOffsetBlendSpace::IsValidAdditiveType

Source/Runtime/Engine/Private/Animation/AimOffsetBlendSpace.cpp, строка 16 · function

```
bool UAimOffsetBlendSpace::IsValidAdditiveType(EAdditiveAnimationType AdditiveType) const
```

AST · строки 16–19

```
18 Возвращает (AdditiveType == AAT_RotationOffsetMeshSpace)
```

<a id="sym-1312674"></a>

## UAimOffsetBlendSpace::IsValidAdditive

Source/Runtime/Engine/Private/Animation/AimOffsetBlendSpace.cpp, строка 21 · function

```
bool UAimOffsetBlendSpace::IsValidAdditive() const
```

Возвращает результат ContainsMatchingSamples с аргументами AAT_RotationOffsetMeshSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает ContainsMatchingSamples(AAT_RotationOffsetMeshSpace)
```

<a id="sym-1312675"></a>

## UAimOffsetBlendSpace1D::UAimOffsetBlendSpace1D

Source/Runtime/Engine/Private/Animation/AimOffsetBlendSpace1D.cpp, строка 11 · function

```
UAimOffsetBlendSpace1D::UAimOffsetBlendSpace1D(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1312676"></a>

## UAimOffsetBlendSpace1D::IsValidAdditiveType

Source/Runtime/Engine/Private/Animation/AimOffsetBlendSpace1D.cpp, строка 16 · function

```
bool UAimOffsetBlendSpace1D::IsValidAdditiveType(EAdditiveAnimationType AdditiveType) const
```

AST · строки 16–19

```
18 Возвращает (AdditiveType == AAT_RotationOffsetMeshSpace)
```

<a id="sym-1312677"></a>

## UAimOffsetBlendSpace1D::IsValidAdditive

Source/Runtime/Engine/Private/Animation/AimOffsetBlendSpace1D.cpp, строка 21 · function

```
bool UAimOffsetBlendSpace1D::IsValidAdditive() const
```

Возвращает результат ContainsMatchingSamples с аргументами AAT_RotationOffsetMeshSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает ContainsMatchingSamples(AAT_RotationOffsetMeshSpace)
```

<a id="sym-1312678"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 49 · prototype

```
DEFINE_LOG_CATEGORY(LogAnimBank)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1312679"></a>

## DecomposeTransform

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 61 · function

```
void DecomposeTransform(const FTransform & Transform,FVector3f & OutTranslation,FQuat4f & OutRotation)
```

AST · строки 61–68

```
64 Записывает в OutTranslation значение (FVector3f)Transform.GetTranslation()
67 Записывает в OutRotation значение (FQuat4f)Transform.GetRotation()
```

<a id="sym-1312680"></a>

## DecomposeTransforms

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 70 · function

```
void DecomposeTransforms(const TArray<FTransform> & Transforms,TArray<FVector3f> & OutTranslations,TArray<FQuat4f> & OutRotations)
```

AST · строки 70–84

```
75 Объявляет — const int32 NumTransforms = Transforms.Num();
76 Цикл — for (int32 Index = 0; Index < NumTransforms; ++Index)
78   Объявляет — FVector3f Translation;
79   Объявляет — FQuat4f Rotation;
80   Вызывает DecomposeTransform(Transforms[Index], Translation, Rotation)
81   Вызывает OutTranslations.Emplace(MoveTemp(Translation))
82   Вызывает OutRotations.Emplace(MoveTemp(Rotation))
```

<a id="sym-1312681"></a>

## BankFlagsFromSequence

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 86 · function

```
uint32 BankFlagsFromSequence(const FAnimBankSequence & BankSequence)
```

AST · строки 86–101

```
88 Объявляет — uint32 Flags = ANIM_BANK_FLAG_NONE;
90 Если (BankSequence.bLooping)
92   Обновляет Flags операцией |= с ANIM_BANK_FLAG_LOOPING
95 Если (BankSequence.bAutoStart)
97   Обновляет Flags операцией |= с ANIM_BANK_FLAG_AUTOSTART
100 Возвращает Flags
```

<a id="sym-1312682"></a>

## FAnimBankAsyncBuildWorker::FAnimBankAsyncBuildWorker

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 109 · function

```
FAnimBankAsyncBuildWorker::FAnimBankAsyncBuildWorker(FAnimBankBuildAsyncCacheTask * InOwner,const FIoHash & InIoHash)
```

AST · строки 109–113

```
110 Инициализирует — : Owner(InOwner) , IoHash(InIoHash)
112 Пустое тело функции.
```

<a id="sym-1312683"></a>

## FAnimBankAsyncBuildWorker::GetStatId

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 115 · function

```
TStatId FAnimBankAsyncBuildWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAnimBankAsyncBuildWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAnimBankAsyncBuildWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1312684"></a>

## FAnimBankAsyncBuildWorker::DoWork

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 120 · prototype

```
void FAnimBankAsyncBuildWorker::DoWork()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312699)

<a id="sym-1312685"></a>

## FAnimBankAsyncBuildTask::FAnimBankAsyncBuildTask

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 125 · function

```
FAnimBankAsyncBuildTask::FAnimBankAsyncBuildTask(FAnimBankBuildAsyncCacheTask * InOwner,const FIoHash & InIoHash)
```

AST · строки 125–128

```
126 Инициализирует — : FAsyncTask<FAnimBankAsyncBuildWorker>(InOwner, InIoHash)
127 Пустое тело функции.
```

<a id="sym-1312686"></a>

## FAnimBankBuildAsyncCacheTask::FAnimBankBuildAsyncCacheTask

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 134 · prototype

```
FAnimBankBuildAsyncCacheTask::FAnimBankBuildAsyncCacheTask(const FIoHash & InKeyHash,FAnimBankData * InData,UAnimBank & InDisplacedMesh,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312701)

<a id="sym-1312687"></a>

## FAnimBankBuildAsyncCacheTask::Wait

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 141 · function

```
void FAnimBankBuildAsyncCacheTask::Wait()
```

AST · строки 141–154

```
143 Если (bIsWaitingOnCompilation)
145   Вызывает WaitForDependenciesAndBeginCache()
148 Если (BuildTask != nullptr)
150   Вызывает BuildTask->EnsureCompletion()
153 Вызывает Owner.Wait()
```

<a id="sym-1312688"></a>

## FAnimBankBuildAsyncCacheTask::WaitWithTimeout

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 156 · function

```
bool FAnimBankBuildAsyncCacheTask::WaitWithTimeout(float TimeLimitSeconds)
```

AST · строки 156–172

```
158 Если (bIsWaitingOnCompilation)
160   Если (!WaitForDependenciesAndBeginCacheWithTimeout(TimeLimitSeconds))
162     Возвращает false
166 Если (BuildTask != nullptr && !BuildTask->WaitCompletionWithTimeout(TimeLimitSeconds))
168   Возвращает false
171 Возвращает Owner.Poll()
```

<a id="sym-1312689"></a>

## FAnimBankBuildAsyncCacheTask::Poll

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 174 · function

```
bool FAnimBankBuildAsyncCacheTask::Poll()
```

AST · строки 174–188

```
176 Если (bIsWaitingOnCompilation)
178   Вызывает BeginCacheIfDependenciesAreFree()
179   Возвращает false
182 Если (BuildTask && !BuildTask->IsDone())
184   Возвращает false
187 Возвращает Owner.Poll()
```

<a id="sym-1312690"></a>

## FAnimBankBuildAsyncCacheTask::Cancel

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 190 · function

```
void FAnimBankBuildAsyncCacheTask::Cancel()
```

AST · строки 190–201

```
193 Записывает в bIsWaitingOnCompilation значение false
195 Если (BuildTask)
197   Вызывает BuildTask->Cancel()
200 Вызывает Owner.Cancel()
```

<a id="sym-1312691"></a>

## FAnimBankBuildAsyncCacheTask::Reschedule

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 203 · prototype

```
void FAnimBankBuildAsyncCacheTask::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312712)

<a id="sym-1312692"></a>

## FAnimBankBuildAsyncCacheTask::ShouldWaitForCompilation

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 206 · prototype

```
bool FAnimBankBuildAsyncCacheTask::ShouldWaitForCompilation() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312702)

<a id="sym-1312693"></a>

## FAnimBankBuildAsyncCacheTask::BeginCacheIfDependenciesAreFree

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 208 · prototype

```
void FAnimBankBuildAsyncCacheTask::BeginCacheIfDependenciesAreFree()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312703)

<a id="sym-1312694"></a>

## FAnimBankBuildAsyncCacheTask::WaitForDependenciesAndBeginCache

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 209 · prototype

```
void FAnimBankBuildAsyncCacheTask::WaitForDependenciesAndBeginCache()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312704)

<a id="sym-1312695"></a>

## FAnimBankBuildAsyncCacheTask::WaitForDependenciesAndBeginCacheWithTimeout

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 210 · prototype

```
bool FAnimBankBuildAsyncCacheTask::WaitForDependenciesAndBeginCacheWithTimeout(float TimeLimitSeconds)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312705)

<a id="sym-1312696"></a>

## FAnimBankBuildAsyncCacheTask::BeginCache

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 212 · prototype

```
void FAnimBankBuildAsyncCacheTask::BeginCache(const FIoHash & KeyHash)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312706)

<a id="sym-1312697"></a>

## FAnimBankBuildAsyncCacheTask::EndCache

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 213 · prototype

```
void FAnimBankBuildAsyncCacheTask::EndCache(UE::DerivedData::FCacheGetValueResponse && Response)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312707)

<a id="sym-1312698"></a>

## FAnimBankBuildAsyncCacheTask::BuildData

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 214 · prototype

```
bool FAnimBankBuildAsyncCacheTask::BuildData(const UE::FSharedString & Name,const UE::DerivedData::FCacheKey & Key)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312711)

<a id="sym-1312699"></a>

## FAnimBankAsyncBuildWorker::DoWork

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 233 · function

```
void FAnimBankAsyncBuildWorker::DoWork()
```

AST · строки 233–250

```
235 Объявляет — using namespace UE::DerivedData;
236 Если (UAnimBank* Bank = Owner->WeakAnimBank.Get())
240   Записывает в Owner->ExecutionResource значение FExecutionResourceContext::Get()
242   Объявляет — static const FCacheBucket Bucket("AnimBank");
243   Вызывает GetCache().GetValue({ {{Bank->GetPathName()}, {Bucket, IoHash}} }, Owner->Owner, [Task = Owner](FCacheGetValueResponse&& Response) { Task->EndCache(MoveTemp(Response)); } )
```

<a id="sym-1312700"></a>

## FAnimBankAsyncBuildWorker::DoWork::__anona84ede080102

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 245 · function

```
FAnimBankAsyncBuildWorker::DoWork::__anona84ede080102(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 245–247

```
244 Захват лямбды — [Task = Owner]
246 Вызывает Task->EndCache(MoveTemp(Response))
```

<a id="sym-1312701"></a>

## FAnimBankBuildAsyncCacheTask::FAnimBankBuildAsyncCacheTask

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 252 · function

```
FAnimBankBuildAsyncCacheTask::FAnimBankBuildAsyncCacheTask(const FIoHash & InKeyHash,FAnimBankData * InData,UAnimBank & InBank,const ITargetPlatform * InTargetPlatform)
```

AST · строки 252–279

```
258 Инициализирует — : Data(InData) , WeakAnimBank(&InBank) , BankItems(InBank.Sequences) , TargetPlatform(InTargetPlatform) // Once we pass the BeginCache throttling gate, we want to finish as fast as possible // to avoid holding on to memory for a long time. We use the high priority since it will go fast, // but also it will avoid starving the critical threads in the subsequent task. , Owner(UE::DerivedData::EPriority::High) , bIsWaitingOnCompilation(ShouldWaitForCompilation()) , KeyHash(InKeyHash)
275 Если (!bIsWaitingOnCompilation)
277   Вызывает BeginCache(InKeyHash)
```

<a id="sym-1312702"></a>

## FAnimBankBuildAsyncCacheTask::ShouldWaitForCompilation

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 281 · function

```
bool FAnimBankBuildAsyncCacheTask::ShouldWaitForCompilation() const
```

AST · строки 281–301

```
283 Если (UAnimBank* Bank = WeakAnimBank.Get())
285   Перебор — for (FAnimBankSequence& BankSequence : Bank->Sequences)
287     Если (!IsValid(BankSequence.Sequence))
289       Переходит к следующей итерации — continue;
293     Если (BankSequence.Sequence->HasAnyFlags(RF_NeedPostLoad) || BankSequence.Sequence->IsCompiling() || !BankSequence.Sequence->CanBeCompressed())
295       Возвращает true
300 Возвращает false
```

<a id="sym-1312703"></a>

## FAnimBankBuildAsyncCacheTask::BeginCacheIfDependenciesAreFree

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 303 · function

```
void FAnimBankBuildAsyncCacheTask::BeginCacheIfDependenciesAreFree()
```

AST · строки 303–317

```
305 Если (UAnimBank* Bank = WeakAnimBank.Get())
307   Если (!ShouldWaitForCompilation())
309     Записывает в bIsWaitingOnCompilation значение false
310     Вызывает BeginCache(KeyHash)
313 Иначе
315   Записывает в bIsWaitingOnCompilation значение false
```

<a id="sym-1312704"></a>

## FAnimBankBuildAsyncCacheTask::WaitForDependenciesAndBeginCache

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 319 · function

```
void FAnimBankBuildAsyncCacheTask::WaitForDependenciesAndBeginCache()
```

AST · строки 319–345

```
321 Если (UAnimBank* Bank = WeakAnimBank.Get())
323   Перебор — for (FAnimBankSequence& BankSequence : Bank->Sequences)
325     Если (!BankSequence.Sequence)
327       Переходит к следующей итерации — continue;
330     Если (BankSequence.Sequence->HasAnyFlags(RF_NeedPostLoad))
332       Вызывает BankSequence.Sequence->ConditionalPostLoad()
335     Вызывает UE::Anim::FAnimSequenceCompilingManager::Get().FinishCompilation({ BankSequence.Sequence.Get() })
338   Записывает в bIsWaitingOnCompilation значение false
339   Вызывает BeginCache(KeyHash)
341 Иначе
343   Записывает в bIsWaitingOnCompilation значение false
```

<a id="sym-1312705"></a>

## FAnimBankBuildAsyncCacheTask::WaitForDependenciesAndBeginCacheWithTimeout

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 347 · function

```
bool FAnimBankBuildAsyncCacheTask::WaitForDependenciesAndBeginCacheWithTimeout(float TimeLimitSeconds)
```

AST · строки 347–369

```
349 Если (UAnimBank* Bank = WeakAnimBank.Get())
351   Перебор — for (FAnimBankSequence& BankSequence : Bank->Sequences)
353     Если (!BankSequence.Sequence || !BankSequence.Sequence->IsCompiling())
355       Переходит к следующей итерации — continue;
358     Если (!BankSequence.Sequence->WaitForAsyncTasks(TimeLimitSeconds))
360       Возвращает false
366 Вызывает WaitForDependenciesAndBeginCache()
368 Возвращает true
```

<a id="sym-1312706"></a>

## FAnimBankBuildAsyncCacheTask::BeginCache

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 371 · function

```
void FAnimBankBuildAsyncCacheTask::BeginCache(const FIoHash & InKeyHash)
```

AST · строки 371–398

```
373 Объявляет — using namespace UE::DerivedData;
375 Если (UAnimBank* Bank = WeakAnimBank.Get())
377   Перебор — for (FAnimBankSequence& BankSequence : Bank->Sequences)
379     Объявляет — UAnimSequence* Sequence = BankSequence.Sequence;
380     Если (!IsValid(Sequence))
382       Переходит к следующей итерации — continue;
385     Вызывает Sequence->BeginCacheDerivedData(TargetPlatform)
389   Объявляет — FQueuedThreadPool* ThreadPool = FAnimBankCompilingManager::Get().GetThreadPool();
390   Объявляет — EQueuedWorkPriority BasePriority = FAnimBankCompilingManager::Get().GetBasePriority(Bank);
392   Объявляет — int64 RequiredMemory = 1024 * 1024 * CVarMemoryForAnimBankAssetCompile.GetValueOnAnyThread();
394   Вызывает check(BuildTask == nullptr)
395   Записывает в BuildTask значение MakeUnique<FAnimBankAsyncBuildTask>(this, InKeyHash)
396   Вызывает BuildTask->StartBackgroundTask(ThreadPool, BasePriority, EQueuedWorkFlags::DoNotRunInsideBusyWait, RequiredMemory, TEXT("AnimBank"))
```

<a id="sym-1312707"></a>

## FAnimBankBuildAsyncCacheTask::EndCache

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 400 · function

```
void FAnimBankBuildAsyncCacheTask::EndCache(UE::DerivedData::FCacheGetValueResponse && Response)
```

AST с фрагментами · строки 400–450

```
402 Объявляет — using namespace UE::DerivedData;
404 Если (Response.Status == EStatus::Ok)
406   Вызывает Owner.LaunchTask(TEXT("AnimBankSerialize"), [this, Value = MoveTemp(Response.Value)] { // Release execution resource as soon as the task is done ON_SCOPE_EXIT { ExecutionResource = nullptr; }; if (UAnimBank* Bank = WeakAnimBank.Get()) { FSharedBuffer RecordData = Value.GetData().Decompress(); FMemoryReaderView Ar(RecordData, /*bIsPersistent*/ true); Ar << *Data; // The initialization of the resources is done by FAnimBankCompilingManager to avoid race conditions } })
421 Иначе
421   Если (Response.Status == EStatus::Error)
423     Вызывает Owner.LaunchTask(TEXT("AnimBankBuild"), [this, Name = Response.Name, Key = Response.Key] { // Release execution resource as soon as the task is done ON_SCOPE_EXIT { ExecutionResource = nullptr; }; if (!BuildData(Name, Key)) { return; } if (UAnimBank* Bank = WeakAnimBank.Get()) { TArray64<uint8> RecordData; FMemoryWriter64 Ar(RecordData, /*bIsPersistent*/ true); Ar << *Data; GetCache().PutValue({ {Name, Key, FValue::Compress(MakeSharedBufferFromArray(MoveTemp(RecordData)))} }, Owner); // The initialization of the resources is done by FAnimBankCompilingManager to avoid race conditions } })
445   Иначе
448     Записывает в ExecutionResource значение nullptr
```

<a id="sym-1312708"></a>

## FAnimBankBuildAsyncCacheTask::EndCache::__anona84ede080202

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 407 · function

```
FAnimBankBuildAsyncCacheTask::EndCache::__anona84ede080202
```

Лямбда AST с фрагментами · строки 407–419

```
406 Захват лямбды — [this, Value = MoveTemp(Response.Value)]
409 Операция — ON_SCOPE_EXIT { ExecutionResource = nullptr; }
411 Если (UAnimBank* Bank = WeakAnimBank.Get())
413   Объявляет — FSharedBuffer RecordData = Value.GetData().Decompress();
414   Объявляет — FMemoryReaderView Ar(RecordData, /*bIsPersistent*/ true);
415   Операция — Ar << *Data
```

<a id="sym-1312709"></a>

## FAnimBankBuildAsyncCacheTask::EndCache::__anona84ede080302

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 424 · function

```
FAnimBankBuildAsyncCacheTask::EndCache::__anona84ede080302
```

Лямбда AST с фрагментами · строки 424–443

```
423 Захват лямбды — [this, Name = Response.Name, Key = Response.Key]
426 Операция — ON_SCOPE_EXIT { ExecutionResource = nullptr; }
428 Если (!BuildData(Name, Key))
430   Завершает вызов без значения
433 Если (UAnimBank* Bank = WeakAnimBank.Get())
435   Объявляет — TArray64<uint8> RecordData;
436   Объявляет — FMemoryWriter64 Ar(RecordData, /*bIsPersistent*/ true);
437   Операция — Ar << *Data
439   Вызывает GetCache().PutValue({ {Name, Key, FValue::Compress(MakeSharedBufferFromArray(MoveTemp(RecordData)))} }, Owner)
```

<a id="sym-1312710"></a>

## GetRefBoneGlobalSpace

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 452 · function

```
void GetRefBoneGlobalSpace(const FReferenceSkeleton & RefSkeleton,TArray<FTransform> & Transforms)
```

AST · строки 452–481

```
454 Вызывает Transforms.Reset()
456 Объявляет — const TArray<FTransform>& BoneSpaceTransforms = RefSkeleton.GetRawRefBonePose();
458 Объявляет — const int32 NumTransforms = BoneSpaceTransforms.Num();
459 Вызывает Transforms.SetNumUninitialized(NumTransforms)
461 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumTransforms; ++BoneIndex)
464   Объявляет — int32 IterBoneIndex = BoneIndex;
465   Объявляет — FTransform ComponentSpaceTransform = BoneSpaceTransforms[BoneIndex];
467   Тело цикла — do
469     Объявляет — const int32 ParentIndex = RefSkeleton.GetRawParentIndex(IterBoneIndex);
470     Если (ParentIndex != INDEX_NONE)
472       Обновляет ComponentSpaceTransform операцией *= с BoneSpaceTransforms[ParentIndex]
475     Записывает в IterBoneIndex значение ParentIndex
467   Условие продолжения — (RefSkeleton.IsValidIndex(IterBoneIndex))
479   Записывает в Transforms[BoneIndex] значение ComponentSpaceTransform
```

<a id="sym-1312711"></a>

## FAnimBankBuildAsyncCacheTask::BuildData

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 483 · function

```
bool FAnimBankBuildAsyncCacheTask::BuildData(const UE::FSharedString & Name,const UE::DerivedData::FCacheKey & Key)
```

AST · строки 483–657

```
485 Объявляет — using namespace UE::DerivedData;
487 Объявляет — UAnimBank* AnimBank = WeakAnimBank.Get();
488 Если (!AnimBank)
490   Возвращает false
493 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimBankBuildAsyncCacheTask::BuildData)
495 Записывает в *Data значение {}
497 Если (!IsValid(AnimBank->Asset))
499   Вызывает UE_LOGF(LogAnimBank, Error, "Cannot find a valid skinned asset to build the animation bank asset.")
500   Возвращает false
503 Вызывает UE::AnimBank::BuildSkinnedAssetMapping(*AnimBank->Asset.Get(), Data->Mapping)
505 Объявляет — const FBoxSphereBounds AssetBounds = AnimBank->Asset->GetBounds();
507 Объявляет — const FReferenceSkeleton& MeshRefSkeleton = AnimBank->Asset->GetRefSkeleton();
508 Объявляет — const TArray<FTransform>& MeshLocalRefPose = MeshRefSkeleton.GetRawRefBonePose();
509 Объявляет — const int32 NumMeshBones = MeshRefSkeleton.GetRawBoneNum();
511 Вызывает Data->Entries.SetNum(AnimBank->Sequences.Num())
512 Цикл — for (int32 ItemIndex = 0; ItemIndex < AnimBank->Sequences.Num(); ++ItemIndex)
514   Если (Owner.IsCanceled())
516     Возвращает false
519   Объявляет — FAnimBankEntry& BankEntry = Data->Entries[ItemIndex];
521   Объявляет — FAnimBankSequence& BankSequence = AnimBank->Sequences[ItemIndex];
522   Объявляет — UAnimSequence* Sequence = BankSequence.Sequence.Get();
523   Если (Sequence == nullptr)
525     Переходит к следующей итерации — continue;
528   Вызывает Sequence->FinishAsyncTasks()
530   Объявляет — UAnimSequence::FScopedCompressedAnimSequence CompressedAnimSequence = Sequence->GetCompressedData(TargetPlatform);
531   Объявляет — const FCompressedAnimSequence& PlatformCompressedData = CompressedAnimSequence.Get();
533   Если (!PlatformCompressedData.IsValid(Sequence) || PlatformCompressedData.BoneCompressionCodec == nullptr)
535     Вызывает UE_LOGF(LogAnimBank, Error, "Animation bank referenced sequence is missing compressed data!")
536     Возвращает false
539   Записывает в BankEntry.FrameCount значение Sequence->GetSamplingFrameRate().AsFrameTime(Sequence->GetPlayLength()).RoundToFrame().Value
540   Вызывает check(BankEntry.FrameCount > 0)
542   Записывает в BankEntry.KeyCount значение BankEntry.FrameCount * NumMeshBones
543   Вызывает check(BankEntry.KeyCount > 0)
545   Записывает в BankEntry.Flags значение BankFlagsFromSequence(BankSequence)
546   Записывает в BankEntry.Position значение BankSequence.Position
547   Записывает в BankEntry.PlayRate значение BankSequence.PlayRate
549   Объявляет — TArray<FTransform> SampledGlobalMeshPose;
550   Вызывает SampledGlobalMeshPose.SetNumUninitialized(NumMeshBones)
552   Вызывает BankEntry.PositionKeys.SetNumUninitialized(BankEntry.KeyCount)
553   Вызывает BankEntry.RotationKeys.SetNumUninitialized(BankEntry.KeyCount)
556   Объявляет — FVector3f AnimatedBoundsMin(AssetBounds.Origin - AssetBounds.BoxExtent);
557   Объявляет — FVector3f AnimatedBoundsMax(AssetBounds.Origin + AssetBounds.BoxExtent);
559   Объявляет — VectorRegister4Float VecAnimatedBoundsMin = VectorLoadFloat3(&AnimatedBoundsMin.X);
560   Объявляет — VectorRegister4Float VecAnimatedBoundsMax = VectorLoadFloat3(&AnimatedBoundsMax.X);
562   Объявляет — TArray<FBoneIndexType> BoneIndices;
563   Вызывает BoneIndices.SetNumUninitialized(NumMeshBones)
564   Цикл — for (int32 Index = 0; Index < NumMeshBones; ++Index)
566     Записывает в BoneIndices[Index] значение (FBoneIndexType)Index
570   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimBankBuildAsyncCacheTask::BuildData)
571   Объявляет — FBoneContainer BoneContainer(BoneIndices, UE::Anim::FCurveFilterSettings(), *AnimBank->Asset);
573   Объявляет — int32 KeyIndex = 0;
575   Цикл — for (uint32 Frame = 0; Frame < BankEntry.FrameCount; ++Frame)
577     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimBankBuildAsyncCacheTask::Frame)
579     Объявляет — FMemMark Mark(FMemStack::Get());
581     Объявляет — const double SeekTime = Sequence->GetSamplingFrameRate().AsSeconds(FFrameTime(int32(Frame)));
583     Объявляет — FCompactPose AnimPose;
584     Вызывает AnimPose.SetBoneContainer(&BoneContainer)
585     Объявляет — FBlendedCurve AnimCurve;
586     Вызывает AnimCurve.InitFrom(BoneContainer)
587     Объявляет — UE::Anim::FStackAttributeContainer AnimAttributes;
589     Объявляет — FAnimExtractContext ExtractionContext(SeekTime);
590     Объявляет — FAnimationPoseData AnimationPoseData(AnimPose, AnimCurve, AnimAttributes);
591     Вызывает Sequence->GetAnimationPose(AnimationPoseData, ExtractionContext)
593     Цикл — for (int32 MeshBoneIndex = 0; MeshBoneIndex < NumMeshBones; ++MeshBoneIndex)
595       Объявляет — const FCompactPoseBoneIndex CompactIndex = BoneContainer.MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshBoneIndex));
596       Объявляет — const int32 ParentIndex = MeshRefSkeleton.GetParentIndex(MeshBoneIndex);
597       Если (SampledGlobalMeshPose.IsValidIndex(ParentIndex) && ParentIndex < MeshBoneIndex)
599         Записывает в SampledGlobalMeshPose[MeshBoneIndex] значение AnimationPoseData.GetPose()[CompactIndex] * SampledGlobalMeshPose[ParentIndex]
601       Иначе
603         Записывает в SampledGlobalMeshPose[MeshBoneIndex] значение MeshLocalRefPose[MeshBoneIndex]
607     Цикл — for (int32 MeshBoneIndex = 0; MeshBoneIndex < NumMeshBones; ++MeshBoneIndex)
609       Записывает в BankEntry.PositionKeys[KeyIndex] значение FVector3f(SampledGlobalMeshPose[MeshBoneIndex].GetTranslation())
610       Записывает в BankEntry.RotationKeys[KeyIndex] значение FQuat4f(SampledGlobalMeshPose[MeshBoneIndex].GetRotation())
614       Объявляет — const VectorRegister4Float VecBonePosition = VectorLoadFloat3(&BankEntry.PositionKeys[KeyIndex].X);
615       Записывает в VecAnimatedBoundsMin значение VectorMin(VecAnimatedBoundsMin, VecBonePosition)
616       Записывает в VecAnimatedBoundsMax значение VectorMax(VecAnimatedBoundsMax, VecBonePosition)
619       Операция — ++KeyIndex
624   Вызывает VectorStoreFloat3(VecAnimatedBoundsMin, &AnimatedBoundsMin)
625   Вызывает VectorStoreFloat3(VecAnimatedBoundsMax, &AnimatedBoundsMax)
629   Записывает в BankEntry.SampledBounds значение FBoxSphereBounds( FBox( FVector(AnimatedBoundsMin), FVector(AnimatedBoundsMax) ) )
637   Обновляет BankEntry.SampledBounds.BoxExtent операцией *= с BankSequence.BoundsScale
638   Обновляет BankEntry.SampledBounds.SphereRadius операцией *= с BankSequence.BoundsScale
640   Если (BankEntry.SampledBounds.ContainsNaN())
642     Вызывает UE_LOGF(LogAnimBank, Error, "BankEntry contains NaN in sampled bounds!")
643     Возвращает false
646   Вызывает check(BankEntry.PositionKeys.Num() > 0)
647   Вызывает check(BankEntry.RotationKeys.Num() > 0)
648   Вызывает check(BankEntry.FrameCount > 0)
651 Если (Owner.IsCanceled())
653   Возвращает false
656 Возвращает true
```

<a id="sym-1312712"></a>

## FAnimBankBuildAsyncCacheTask::Reschedule

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 659 · function

```
void FAnimBankBuildAsyncCacheTask::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

AST · строки 659–665

```
661 Если (BuildTask)
663   Вызывает BuildTask->Reschedule(InThreadPool, InPriority)
```

<a id="sym-1312713"></a>

## UAnimBank::Serialize

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 671 · function

```
void UAnimBank::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 671–699

```
673 Вызывает LLM_SCOPE(ELLMTag::Animation)
675 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
676 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
678 Вызывает Super::Serialize(Ar)
680 Если (Ar.IsFilterEditorOnly() && !Ar.IsObjectReferenceCollector() && !Ar.ShouldSkipBulkData())
682   Ветка препроцессора — #if WITH_EDITOR
683     Если (Ar.IsCooking())
685       Если (IsCompiling())
687         Вызывает FAnimBankCompilingManager::Get().FinishCompilation({this})
690       Объявляет — FAnimBankData& CookedData = CacheDerivedData(Ar.CookingTarget());
691       Операция — Ar << CookedData
693     Фрагмент с неоднозначным синтаксисом — else
696   Операция — Ar << Data
```

<a id="sym-1312714"></a>

## UAnimBank::PostLoad

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 701 · function

```
void UAnimBank::PostLoad()
```

AST · строки 701–723

```
703 Вызывает Super::PostLoad()
705 Если (FApp::CanEverRender())
708   Если (Data.Entries.Num() > 0)
710     Вызывает InitResources()
712   Ветка препроцессора — #if WITH_EDITOR
713     Вложенное определение — else if (ITargetPlatform* RunningPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform())
720 Ветка препроцессора — #if WITH_EDITOR
721   Вызывает OnDependenciesChanged.Broadcast(this)
```

<a id="sym-1312715"></a>

## UAnimBank::PreSave

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 725 · function

```
void UAnimBank::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

Передаёт управление Super::PreSave с аргументами ObjectSaveContext. Сам вызов записан как отдельная инструкция.

AST · строки 725–728

```
727 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-1312716"></a>

## UAnimBank::BeginDestroy

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 730 · function

```
void UAnimBank::BeginDestroy()
```

AST · строки 730–739

```
732 Вызывает ReleaseResources()
734 Ветка препроцессора — #if WITH_EDITOR
735   Вызывает OnDependenciesChanged.Broadcast(this)
738 Вызывает Super::BeginDestroy()
```

<a id="sym-1312717"></a>

## UAnimBank::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 741 · function

```
bool UAnimBank::IsReadyForFinishDestroy()
```

AST · строки 741–756

```
743 Если (!Super::IsReadyForFinishDestroy())
745   Возвращает false
748 Ветка препроцессора — #if WITH_EDITOR
749   Если (!TryCancelAsyncTasks())
751     Возвращает false
755 Возвращает ReleaseResourcesFence.IsFenceComplete()
```

<a id="sym-1312718"></a>

## UAnimBank::NeedsLoadForTargetPlatform

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 758 · function

```
bool UAnimBank::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 758–761

```
760 Возвращает true
```

<a id="sym-1312719"></a>

## UAnimBank::GetResourceSizeEx

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 763 · function

```
void UAnimBank::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 763–778

```
765 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
767 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Data.Mapping.MeshGlobalRefPose.GetAllocatedSize())
768 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Data.Mapping.PositionKeys.GetAllocatedSize())
769 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Data.Mapping.RotationKeys.GetAllocatedSize())
771 Перебор — for (const FAnimBankEntry& Entry : Data.Entries)
773   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(Entry))
774   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Entry.PositionKeys.GetAllocatedSize())
775   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Entry.RotationKeys.GetAllocatedSize())
776   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Entry.ScalingKeys.GetAllocatedSize())
```

<a id="sym-1312720"></a>

## UAnimBank::InitResources

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 780 · function

```
void UAnimBank::InitResources()
```

AST · строки 780–794

```
782 Если (!FApp::CanEverRender())
784   Завершает вызов без значения
787 Если (!bIsInitialized)
793 Записывает в bIsInitialized значение true
```

<a id="sym-1312721"></a>

## UAnimBank::ReleaseResources

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 796 · function

```
void UAnimBank::ReleaseResources()
```

AST · строки 796–812

```
798 Если (!bIsInitialized)
800   Завершает вызов без значения
808 Вызывает ReleaseResourcesFence.BeginFence()
811 Записывает в bIsInitialized значение false
```

<a id="sym-1312722"></a>

## UAnimBank::PostEditChangeProperty

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 816 · function

```
void UAnimBank::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 816–838

```
818 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
820 Если (!IsTemplate() && !FUObjectThreadContext::Get().IsRoutingPostLoad)
822   Вызывает MarkPackageDirty()
825 Если (PropertyChangedEvent.Property)
827   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimBank, Sequences))
833 Вызывает OnDependenciesChanged.Broadcast(this)
836 Объявляет — ITargetPlatform* RunningPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform();
837 Вызывает BeginCacheDerivedData(RunningPlatform)
```

<a id="sym-1312723"></a>

## UAnimBank::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 840 · function

```
void UAnimBank::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 840–844

```
842 Вызывает Super::BeginCacheForCookedPlatformData(TargetPlatform)
843 Вызывает BeginCacheDerivedData(TargetPlatform)
```

<a id="sym-1312724"></a>

## UAnimBank::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 846 · function

```
bool UAnimBank::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 846–861

```
848 Объявляет — const FIoHash KeyHash = CreateDerivedDataKeyHash(TargetPlatform);
849 Если (KeyHash.IsZero())
851   Возвращает true
854 Если (PollCacheDerivedData(KeyHash))
856   Вызывает EndCacheDerivedData(KeyHash)
857   Возвращает true
860 Возвращает false
```

<a id="sym-1312725"></a>

## UAnimBank::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 863 · function

```
void UAnimBank::ClearAllCachedCookedPlatformData()
```

AST · строки 863–880

```
865 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAnimBank::ClearAllCachedCookedPlatformData)
867 Если (!TryCancelAsyncTasks())
869   Вызывает FinishAsyncTasks()
876 Вызывает check(CacheTasksByKeyHash.IsEmpty())
878 Вызывает DataByPlatformKeyHash.Empty()
879 Вызывает Super::ClearAllCachedCookedPlatformData()
```

<a id="sym-1312726"></a>

## UAnimBank::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 882 · function

```
bool UAnimBank::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets,bool bRecursive)
```

AST · строки 882–896

```
884 Вызывает UAnimationAsset::GetAllAnimationSequencesReferred(AnimationAssets, bRecursive)
886 Перебор — for (FAnimBankSequence& BankSequence : Sequences)
888   Объявляет — UAnimSequence* Sequence = BankSequence.Sequence;
889   Если (Sequence && !AnimationAssets.Contains(Sequence))
891     Вызывает Sequence->HandleAnimReferenceCollection(AnimationAssets, bRecursive)
895 Возвращает AnimationAssets.Num() > 0
```

<a id="sym-1312727"></a>

## HandleAnimBankReferenceReplacement

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 899 · function

```
void HandleAnimBankReferenceReplacement(AssetType * & OriginalAsset,const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

AST · строки 899–908

```
901 Объявляет — AssetType* CacheOriginalAsset = OriginalAsset;
902 Записывает в OriginalAsset значение nullptr
904 Если (UAnimationAsset* const* ReplacementAsset = ReplacementMap.Find(CacheOriginalAsset))
906   Записывает в OriginalAsset значение Cast<AssetType>(*ReplacementAsset)
```

<a id="sym-1312728"></a>

## HandleAnimBankReferenceReplacement

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 911 · function

```
void HandleAnimBankReferenceReplacement(TObjectPtr<AssetType> & OriginalAsset,const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

AST · строки 911–914

```
913 Вызывает HandleAnimBankReferenceReplacement(static_cast<AssetType*&>(OriginalAsset), ReplacementMap)
```

<a id="sym-1312729"></a>

## UAnimBank::ReplaceReferredAnimations

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 916 · function

```
void UAnimBank::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

AST · строки 916–924

```
918 Вызывает UAnimationAsset::ReplaceReferredAnimations(ReplacementMap)
920 Перебор — for (FAnimBankSequence& BankSequence : Sequences)
922   Вызывает HandleAnimBankReferenceReplacement(BankSequence.Sequence, ReplacementMap)
```

<a id="sym-1312730"></a>

## UAnimBank::IsCompiling

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 926 · function

```
bool UAnimBank::IsCompiling() const
```

AST · строки 926–929

```
928 Возвращает CacheTasksByKeyHash.Num() > 0
```

<a id="sym-1312731"></a>

## UAnimBank::TryCancelAsyncTasks

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 931 · function

```
bool UAnimBank::TryCancelAsyncTasks()
```

AST · строки 931–960

```
933 Объявляет — bool bHadCachedTaskForRunningPlatform = CacheTasksByKeyHash.Contains(DataKeyHash);
935 Цикл — for (auto It = CacheTasksByKeyHash.CreateIterator(); It; ++It)
937   Если (It->Value->Poll())
939     Вызывает It.RemoveCurrent()
941   Иначе
943     Вызывает It->Value->Cancel()
946     Если (It->Value->Poll())
948       Вызывает It.RemoveCurrent()
953 Если (bHadCachedTaskForRunningPlatform && !CacheTasksByKeyHash.Contains(DataKeyHash))
956   Записывает в DataKeyHash значение FIoHash()
959 Возвращает CacheTasksByKeyHash.IsEmpty()
```

<a id="sym-1312732"></a>

## UAnimBank::IsAsyncTaskComplete

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 962 · function

```
bool UAnimBank::IsAsyncTaskComplete() const
```

AST · строки 962–973

```
964 Перебор — for (auto& Pair : CacheTasksByKeyHash)
966   Если (!Pair.Value->Poll())
968     Возвращает false
972 Возвращает true
```

<a id="sym-1312733"></a>

## UAnimBank::WaitForAsyncTasks

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 975 · function

```
bool UAnimBank::WaitForAsyncTasks(float TimeLimitSeconds)
```

AST · строки 975–989

```
977 Объявляет — double StartTimeSeconds = FPlatformTime::Seconds();
978 Перебор — for (auto& Pair : CacheTasksByKeyHash)
981   Объявляет — const float TimeLimit = FMath::Min(0.0f, TimeLimitSeconds - (FPlatformTime::Seconds() - StartTimeSeconds));
982   Если (!Pair.Value->WaitWithTimeout(TimeLimit))
984     Возвращает false
988 Возвращает true
```

<a id="sym-1312734"></a>

## UAnimBank::FinishAsyncTasks

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 991 · function

```
void UAnimBank::FinishAsyncTasks()
```

AST · строки 991–998

```
993 Цикл — for (auto It = CacheTasksByKeyHash.CreateIterator(); It; ++It)
995   Вызывает It->Value->Wait()
996   Вызывает It.RemoveCurrent()
```

<a id="sym-1312735"></a>

## UAnimBank::Reschedule

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1000 · function

```
void UAnimBank::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

AST · строки 1000–1006

```
1002 Перебор — for (auto& Pair : CacheTasksByKeyHash)
1004   Вызывает Pair.Value->Reschedule(InThreadPool, InPriority)
```

<a id="sym-1312736"></a>

## UAnimBank::CreateDerivedDataKeyHash

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1008 · function

```
FIoHash UAnimBank::CreateDerivedDataKeyHash(const ITargetPlatform * TargetPlatform)
```

AST · строки 1008–1051

```
1010 Объявляет — FMemoryHasherBlake3 Writer;
1011 Объявляет — FGuid AnimBankVersionGuid(0x51842261, 0xDBAF4D8C, 0xB14ABA3D, 0xC9A914B5);
1012 Операция — Writer << AnimBankVersionGuid
1014 Если (IsValid(Asset))
1016   Объявляет — FString AssetHash = Asset->BuildDerivedDataKey(TargetPlatform);
1017   Операция — Writer << AssetHash
1020 Цикл — for (int32 SequenceIndex = 0; SequenceIndex < Sequences.Num(); ++SequenceIndex)
1022   Операция — Writer << SequenceIndex
1024   Объявляет — FAnimBankSequence& BankSequence = Sequences[SequenceIndex];
1025   Если (IsValid(BankSequence.Sequence))
1028     Вызывает FAnimationUtils::EnsureAnimSequenceLoaded(*BankSequence.Sequence)
1030     Объявляет — FIoHash SequenceHash = BankSequence.Sequence->GetDerivedDataKeyHash(TargetPlatform);
1031     Операция — Writer << SequenceHash
1034   Объявляет — uint32 Flags = BankFlagsFromSequence(BankSequence);
1035   Операция — Writer << Flags
1037   Операция — Writer << BankSequence.Position
1038   Операция — Writer << BankSequence.PlayRate
1039   Операция — Writer << BankSequence.BoundsScale
1042 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
1046   Объявляет — FString ArmSuffix("_arm64");
1047   Операция — Writer << ArmSuffix
1050 Возвращает Writer.Finalize()
```

<a id="sym-1312737"></a>

## UAnimBank::BeginCacheDerivedData

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1053 · function

```
FIoHash UAnimBank::BeginCacheDerivedData(const ITargetPlatform * TargetPlatform)
```

AST · строки 1053–1095

```
1055 Объявляет — const FIoHash KeyHash = CreateDerivedDataKeyHash(TargetPlatform);
1057 Если (KeyHash.IsZero() || DataKeyHash == KeyHash || DataByPlatformKeyHash.Contains(KeyHash))
1059   Возвращает KeyHash
1063 Если (CacheTasksByKeyHash.Contains(KeyHash))
1065   Возвращает KeyHash
1069 Вызывает FAnimBankCompilingManager::Get().FinishCompilation({ this })
1072 Вызывает ReleaseResources()
1073 Вызывает ReleaseResourcesFence.Wait()
1074 Записывает в Data значение {}
1076 Вызывает NotifyOnGPUDataChanged()
1078 Объявляет — FAnimBankData* TargetData = nullptr;
1079 Если (TargetPlatform->IsRunningPlatform())
1081   Записывает в DataKeyHash значение KeyHash
1082   Записывает в TargetData значение &Data
1084 Иначе
1086   Записывает в TargetData значение DataByPlatformKeyHash.Emplace(KeyHash, MakeUnique<FAnimBankData>()).Get()
1089 Вызывает CacheTasksByKeyHash.Emplace(KeyHash, MakePimpl<FAnimBankBuildAsyncCacheTask>(KeyHash, TargetData, *this, TargetPlatform))
1092 Вызывает FAnimBankCompilingManager::Get().AddAnimBanks({this})
1094 Возвращает KeyHash
```

<a id="sym-1312738"></a>

## UAnimBank::PollCacheDerivedData

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1097 · function

```
bool UAnimBank::PollCacheDerivedData(const FIoHash & KeyHash) const
```

AST · строки 1097–1110

```
1099 Если (KeyHash.IsZero())
1101   Возвращает true
1104 Если (const TPimplPtr<FAnimBankBuildAsyncCacheTask>* Task = CacheTasksByKeyHash.Find(KeyHash))
1106   Возвращает (*Task)->Poll()
1109 Возвращает true
```

<a id="sym-1312739"></a>

## UAnimBank::EndCacheDerivedData

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1112 · function

```
void UAnimBank::EndCacheDerivedData(const FIoHash & KeyHash)
```

AST · строки 1112–1124

```
1114 Если (KeyHash.IsZero())
1116   Завершает вызов без значения
1119 Объявляет — TPimplPtr<FAnimBankBuildAsyncCacheTask> Task;
1120 Если (CacheTasksByKeyHash.RemoveAndCopyValue(KeyHash, Task))
1122   Вызывает Task->Wait()
```

<a id="sym-1312740"></a>

## UAnimBank::CacheDerivedData

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1126 · function

```
FAnimBankData & UAnimBank::CacheDerivedData(const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 1126–1132

```
1128 Объявляет — const FIoHash KeyHash = BeginCacheDerivedData(TargetPlatform);
1129 Вызывает EndCacheDerivedData(KeyHash)
1130 Объявляет — FAnimBankData& AnimBankData = (DataKeyHash == KeyHash) ? Data : *DataByPlatformKeyHash[KeyHash];
1131 Возвращает AnimBankData
```

<a id="sym-1312741"></a>

## UAnimBank::RegisterOnGPUDataChanged

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1134 · function

```
FDelegateHandle UAnimBank::RegisterOnGPUDataChanged(const FOnRebuild & Delegate)
```

Возвращает результат OnGPUDataChanged.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1134–1137

```
1136 Возвращает OnGPUDataChanged.Add(Delegate)
```

<a id="sym-1312742"></a>

## UAnimBank::UnregisterOnGPUDataChanged

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1139 · function

```
void UAnimBank::UnregisterOnGPUDataChanged(FDelegateUserObject Unregister)
```

Передаёт управление OnGPUDataChanged.RemoveAll с аргументами Unregister. Сам вызов записан как отдельная инструкция.

AST · строки 1139–1142

```
1141 Вызывает OnGPUDataChanged.RemoveAll(Unregister)
```

<a id="sym-1312743"></a>

## UAnimBank::UnregisterOnGPUDataChanged

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1144 · function

```
void UAnimBank::UnregisterOnGPUDataChanged(FDelegateHandle Handle)
```

Передаёт управление OnGPUDataChanged.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 1144–1147

```
1146 Вызывает OnGPUDataChanged.Remove(Handle)
```

<a id="sym-1312744"></a>

## UAnimBank::NotifyOnGPUDataChanged

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1149 · function

```
void UAnimBank::NotifyOnGPUDataChanged()
```

Передаёт управление OnGPUDataChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1149–1152

```
1151 Вызывает OnGPUDataChanged.Broadcast()
```

<a id="sym-1312745"></a>

## UAnimBank::GetSequencePlayLength

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1156 · function

```
float UAnimBank::GetSequencePlayLength(int32 SequenceIndex) const
```

AST с фрагментами · строки 1156–1178

```
1158 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1159   Если (IsCompiling())
1161     Если (Sequences.IsValidIndex(SequenceIndex))
1163       Если (Sequences[SequenceIndex].Sequence)
1165         Возвращает Sequences[SequenceIndex].Sequence->GetPlayLength()
1169   Фрагмент с неоднозначным синтаксисом — else
1171 Если (Data.Entries.IsValidIndex(SequenceIndex))
1173   Объявляет — const float SampleInterval = 1.0f / ANIM_BANK_SAMPLE_RATE;
1174   Возвращает static_cast<float>(Data.Entries[SequenceIndex].FrameCount - 1) * SampleInterval
1177 Возвращает 0.0f
```

<a id="sym-1312746"></a>

## UAnimBank::IsSequenceLooping

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1180 · function

```
bool UAnimBank::IsSequenceLooping(int32 SequenceIndex) const
```

AST с фрагментами · строки 1180–1201

```
1182 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1183   Если (IsCompiling())
1185     Если (Sequences.IsValidIndex(SequenceIndex))
1187       Если (Sequences[SequenceIndex].Sequence)
1189         Возвращает Sequences[SequenceIndex].bLooping
1193   Фрагмент с неоднозначным синтаксисом — else
1195 Если (Data.Entries.IsValidIndex(SequenceIndex))
1197   Возвращает Data.Entries[SequenceIndex].IsLooping()
1200 Возвращает false
```

<a id="sym-1312747"></a>

## GetAnimBankTrackLoopedPosition

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1204 · function

```
float GetAnimBankTrackLoopedPosition(float Position,float TrackLength)
```

AST · строки 1204–1217

```
1206 Если (TrackLength >= 0.0f)
1208   Записывает в Position значение TrackLength == 0.0f ? 0.0f : FMath::Fmod(Position, TrackLength)
1211   Если (Position < 0.0f)
1213     Обновляет Position операцией += с TrackLength
1216 Возвращает Position
```

<a id="sym-1312748"></a>

## FAnimBankTrackPackedData::Update

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1219 · function

```
void FAnimBankTrackPackedData::Update(float SequenceLength,bool bLooping,float DeltaTime)
```

AST · строки 1219–1228

```
1221 Если (bAutoPlay)
1223   Записывает в PreviousPosition значение Position
1224   Обновляет Position операцией += с PlayRate * DeltaTime
1225   Записывает в bHasPreviousPosition значение false
1226   Вызывает Wrap(SequenceLength, bLooping)
```

<a id="sym-1312749"></a>

## FAnimBankTrackPackedData::Wrap

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1230 · function

```
void FAnimBankTrackPackedData::Wrap(float SequenceLength,bool bLooping)
```

AST · строки 1230–1244

```
1232 Объявляет — const EAnimSequenceTrackLoopMode LoopModeEnum = GetLoopMode();
1234 Если (LoopModeEnum == EAnimSequenceTrackLoopMode::Loop)
1236   Записывает в Position значение GetAnimBankTrackLoopedPosition(Position, SequenceLength)
1237   Записывает в PreviousPosition значение GetAnimBankTrackLoopedPosition(PreviousPosition, SequenceLength)
1239 Иначе
1241   Записывает в Position значение FMath::Clamp(Position, 0.0f, SequenceLength)
1242   Записывает в PreviousPosition значение FMath::Clamp(PreviousPosition, 0.0f, SequenceLength)
```

<a id="sym-1312750"></a>

## FAnimBankTrackPackedData::Serialize

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1246 · function

```
void FAnimBankTrackPackedData::Serialize(FArchive & Ar)
```

AST · строки 1246–1303

```
1248 Объявляет — constexpr auto MakeBitMask = [] (uint32 Bits) -> uint32 { return (Bits >= 32) ? 0xffffffffu : ((1u << Bits) - 1u); };
1250 Объявляет — constexpr uint32 ItemIndexBits = 20;
1251 Объявляет — constexpr uint32 ItemIndexMask = MakeBitMask(ItemIndexBits);
1253 Объявляет — constexpr uint32 LoopModeShift = ItemIndexBits;
1254 Объявляет — constexpr uint32 LoopModeBits = 2;
1255 Объявляет — constexpr uint32 LoopModeMask = MakeBitMask(LoopModeBits);
1257 Объявляет — constexpr uint32 AutoPlayShift = LoopModeShift + LoopModeBits;
1258 Объявляет — constexpr uint32 AutoPlayBits = 1;
1259 Объявляет — constexpr uint32 AutoPlayMask = MakeBitMask(AutoPlayBits);
1261 Объявляет — constexpr uint32 HasPreviousPositionShift = AutoPlayShift + AutoPlayBits;
1262 Объявляет — constexpr uint32 HasPreviousPositionBits = 1;
1263 Объявляет — constexpr uint32 HasPreviousPositionMask = MakeBitMask(HasPreviousPositionBits);
1265 Объявляет — uint32 PackedBits;
1266 Если (Ar.IsSaving())
1268   Записывает в PackedBits значение (ItemIndex & ItemIndexMask) | ((LoopMode & LoopModeMask ) << LoopModeShift) | ((bAutoPlay & AutoPlayMask ) << AutoPlayShift) | ((bHasPreviousPosition & HasPreviousPositionMask) << HasPreviousPositionShift)
1273   Операция — Ar << PackedBits
1274   Операция — Ar << Position
1276   Если (bAutoPlay)
1278     Операция — Ar << PlayRate
1280   Иначе
1282     Операция — Ar << PreviousPosition
1285 Иначе
1287   Операция — Ar << PackedBits
1288   Записывает в ItemIndex значение PackedBits & ItemIndexMask
1289   Записывает в LoopMode значение (PackedBits >> LoopModeShift) & LoopModeMask
1290   Записывает в bAutoPlay значение (PackedBits >> AutoPlayShift) & AutoPlayMask
1291   Записывает в bHasPreviousPosition значение (PackedBits >> HasPreviousPositionShift) & HasPreviousPositionMask
1292   Операция — Ar << Position
1294   Если (bAutoPlay)
1296     Операция — Ar << PlayRate
1298   Иначе
1300     Операция — Ar << PreviousPosition
```

<a id="sym-1312751"></a>

## FAnimBankTrackPackedData::Serialize::__anona84ede080402

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1248 · function

```
uint32 FAnimBankTrackPackedData::Serialize::__anona84ede080402(uint32 Bits)
```

Лямбда AST · строки 1248–1248

```
1248 Захват лямбды — []
1248 Возвращает (Bits >= 32) ? 0xffffffffu : ((1u << Bits) - 1u)
```

<a id="sym-1312752"></a>

## FAnimBankRenderData::~FAnimBankRenderData

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1307 · function

```
FAnimBankRenderData::~FAnimBankRenderData()
```

AST · строки 1307–1310

```
1309 Вызывает check(Proxies.Num() == 0)
```

<a id="sym-1312753"></a>

## FAnimBankRenderData::InsertProxy

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1312 · function

```
void FAnimBankRenderData::InsertProxy(FInstancedSkinningSceneExtensionProxy * Proxy)
```

Передаёт управление Proxies.FindOrAdd с аргументами Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 1312–1315

```
1314 Вызывает Proxies.FindOrAdd(Proxy)
```

<a id="sym-1312754"></a>

## FAnimBankRenderData::RemoveProxy

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1317 · function

```
void FAnimBankRenderData::RemoveProxy(FInstancedSkinningSceneExtensionProxy * Proxy)
```

Передаёт управление Proxies.Remove с аргументами Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 1317–1320

```
1319 Вызывает Proxies.Remove(Proxy)
```

<a id="sym-1312755"></a>

## FAnimBankRenderData::Patch

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1322 · function

```
void FAnimBankRenderData::Patch(FAnimBankTrackPool::FPatch && Patch)
```

AST · строки 1322–1336

```
1324 Если (Patch.GetNumTracks() != Tracks.GetNumTracks())
1326   Перебор — for (FInstancedSkinningSceneExtensionProxy* Proxy : Proxies)
1328     Вызывает Proxy->SetUniqueAnimationCount(Patch.GetNumTracks())
1331 Вызывает Tracks.Patch<FAnimBankTrackPackedData>(MoveTemp(Patch), [&](FAnimBankTrackPackedData& Dst, const FAnimBankTrackPackedData& Src, bool bWasActive, int32 Index) { Dst = Src; })
```

<a id="sym-1312756"></a>

## FAnimBankRenderData::Patch::__anona84ede080502

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1333 · function

```
FAnimBankRenderData::Patch::__anona84ede080502(FAnimBankTrackPackedData& Dst, const FAnimBankTrackPackedData& Src, bool bWasActive, int32 Index)
```

Лямбда AST · строки 1333–1335

```
1332 Захват лямбды — [&]
1334 Записывает в Dst значение Src
```

<a id="sym-1312757"></a>

## FAnimBankTransformProviderProxy::FAnimBankTransformProviderProxy

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1340 · function

```
FAnimBankTransformProviderProxy::FAnimBankTransformProviderProxy(TConstArrayView<FAnimBankItem> InAnimBankItems,FInstancedSkinningSceneExtensionProxy * InSceneExtensionProxy)
```

AST · строки 1340–1362

```
1341 Инициализирует — : AnimBankItems(InAnimBankItems) , TrackAllocator(new FAnimBankTrackPool) , Tracks(TrackAllocator.Get()) , SceneExtensionProxy(InSceneExtensionProxy)
1346 Вызывает TrackAllocator->Reserve(AnimBankItems.Num())
1348 Цикл — for (int32 ItemIndex = 0; ItemIndex < AnimBankItems.Num(); ++ItemIndex)
1350   Объявляет — const FAnimBankItem& Item = AnimBankItems[ItemIndex];
1351   Объявляет — const FAnimBankData& BankData = Item.BankAsset->GetData();
1352   Объявляет — const FAnimBankEntry& BankEntry = BankData.Entries[Item.SequenceIndex];
1354   Объявляет — FAnimSequenceTrackAutoPlayData Data;
1355   Записывает в Data.SequenceIndex значение ItemIndex
1356   Записывает в Data.Position значение BankEntry.Position
1357   Записывает в Data.PlayRate значение BankEntry.PlayRate
1358   Записывает в Data.LoopMode значение BankEntry.IsLooping() ? EAnimSequenceTrackLoopMode::Loop : EAnimSequenceTrackLoopMode::Clamp
1360   Вызывает TrackAllocator->AllocateTrack(FAnimBankTrackPackedData::Pack(Data))
```

<a id="sym-1312758"></a>

## FAnimBankTransformProviderProxy::FAnimBankTransformProviderProxy

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1364 · function

```
FAnimBankTransformProviderProxy::FAnimBankTransformProviderProxy(TConstArrayView<FAnimBankItem> InAnimBankItems,FInstancedSkinningSceneExtensionProxy * InSceneExtensionProxy,FAnimBankRenderData & InRenderData)
```

AST · строки 1364–1369

```
1365 Инициализирует — : AnimBankItems(InAnimBankItems) , RenderData(&InRenderData) , Tracks(&InRenderData.Tracks) , SceneExtensionProxy(InSceneExtensionProxy)
1369 Пустое тело функции.
```

<a id="sym-1312759"></a>

## FAnimBankTransformProviderProxy::CreateRenderThreadResources

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1371 · function

```
void FAnimBankTransformProviderProxy::CreateRenderThreadResources(FSceneInterface & Scene,FRHICommandListBase & RHICmdList)
```

AST · строки 1371–1384

```
1373 Если (RenderData)
1375   Вызывает RenderData->InsertProxy(SceneExtensionProxy)
1378 Записывает в AnimBankTransformProvider значение Scene.GetAnimBankTransformProvider()
1380 Если (AnimBankTransformProvider)
1382   Вызывает AnimBankTransformProvider->RegisterAnimBank(this)
```

<a id="sym-1312760"></a>

## FAnimBankTransformProviderProxy::DestroyRenderThreadResources

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1386 · function

```
void FAnimBankTransformProviderProxy::DestroyRenderThreadResources()
```

AST · строки 1386–1398

```
1388 Если (RenderData)
1390   Вызывает RenderData->RemoveProxy(SceneExtensionProxy)
1393 Если (AnimBankTransformProvider)
1395   Вызывает AnimBankTransformProvider->UnregisterAnimBank(this)
1396   Записывает в AnimBankTransformProvider значение nullptr
```

<a id="sym-1312761"></a>

## UAnimBankData::IsEnabled

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1402 · function

```
bool UAnimBankData::IsEnabled() const
```

AST · строки 1402–1425

```
1404 Перебор — for (const FAnimBankItem& BankItem : AnimBankItems)
1406   Если (BankItem.BankAsset == nullptr)
1408     Возвращает false
1411   Если (BankItem.BankAsset->Asset == nullptr)
1413     Возвращает false
1416   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1417     Если (BankItem.SequenceIndex >= BankItem.BankAsset->Sequences.Num())
1419       Возвращает false
1424 Возвращает true
```

<a id="sym-1312762"></a>

## UAnimBankData::GetTransformProviderID

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1427 · function

```
const FGuid & UAnimBankData::GetTransformProviderID() const
```

Границы Ctags · строки 1427–1441

```
1429 Объявляет — static FGuid AnimBankGPUProviderId(ANIM_BANK_GPU_TRANSFORM_PROVIDER_GUID);
1430 Объявляет — static FGuid AnimBankCPUProviderId(ANIM_BANK_CPU_TRANSFORM_PROVIDER_GUID);
1432 Объявляет — static const auto AnimBankGPUVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("r.AnimBank.GPU"));
1433 Если (AnimBankGPUVar && AnimBankGPUVar->GetValueOnAnyThread() == 1)
1435   Возвращает AnimBankGPUProviderId
1437 Иначе
1439   Возвращает AnimBankCPUProviderId
```

<a id="sym-1312763"></a>

## UAnimBankData::GetUniqueAnimationCount

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1443 · function

```
uint32 UAnimBankData::GetUniqueAnimationCount() const
```

Возвращает результат AnimBankItems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1443–1446

```
1445 Возвращает AnimBankItems.Num()
```

<a id="sym-1312764"></a>

## UAnimBankData::UsesSkeletonBatching

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1448 · function

```
bool UAnimBankData::UsesSkeletonBatching() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1448–1451

```
1450 Возвращает false
```

<a id="sym-1312765"></a>

## UAnimBankData::HasAnimationBounds

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1453 · function

```
bool UAnimBankData::HasAnimationBounds() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1453–1456

```
1455 Возвращает true
```

<a id="sym-1312766"></a>

## UAnimBankData::GetAnimationBounds

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1458 · function

```
bool UAnimBankData::GetAnimationBounds(uint32 AnimationIndex,FRenderBounds & OutBounds) const
```

AST · строки 1458–1475

```
1460 Если (AnimationIndex < uint32(AnimBankItems.Num()))
1462   Объявляет — const FAnimBankItem& BankItem = AnimBankItems[AnimationIndex];
1463   Если (BankItem.BankAsset != nullptr)
1465     Объявляет — const FAnimBankData& BankData = BankItem.BankAsset->GetData();
1466     Если (BankItem.SequenceIndex < BankData.Entries.Num())
1468       Записывает в OutBounds значение BankData.Entries[BankItem.SequenceIndex].SampledBounds
1469       Возвращает true
1474 Возвращает false
```

<a id="sym-1312767"></a>

## UAnimBankData::GetSkinningDataOffset

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1477 · function

```
uint32 UAnimBankData::GetSkinningDataOffset(int32 InstanceIndex,const FTransform & ComponentTransform,const FSkinnedMeshInstanceData & InstanceData) const
```

AST · строки 1477–1486

```
1479 Объявляет — const uint32 AnimationIndex = InstanceData.AnimationIndex;
1480 Если (AnimationIndex < uint32(AnimBankItems.Num()))
1482   Возвращает AnimationIndex * 2u
1485 Возвращает 0u
```

<a id="sym-1312768"></a>

## UAnimBankData::IsAnimBankValid

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1488 · function

```
bool UAnimBankData::IsAnimBankValid(FInstancedSkinningSceneExtensionProxy * ExtensionProxy) const
```

AST · строки 1488–1506

```
1490 Перебор — for (const FAnimBankItem& Item : AnimBankItems)
1492   Если (Item.BankAsset == nullptr /* || Item.BankAsset->Asset != ExtensionProxy->GetSkinnedAsset() */)
1494     Возвращает false
1497   Объявляет — const FAnimBankData& BankData = Item.BankAsset->GetData();
1499   Если (Item.SequenceIndex >= BankData.Entries.Num())
1501     Возвращает false
1505 Возвращает true
```

<a id="sym-1312769"></a>

## UAnimBankData::CreateRenderProxy

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1508 · function

```
FTransformProviderRenderProxy * UAnimBankData::CreateRenderProxy(FInstancedSkinningSceneExtensionProxy * SceneExtensionProxy) const
```

AST · строки 1508–1515

```
1510 Если (IsAnimBankValid(SceneExtensionProxy))
1512   Возвращает new FAnimBankTransformProviderProxy(AnimBankItems, SceneExtensionProxy)
1514 Возвращает nullptr
```

<a id="sym-1312770"></a>

## UAnimBankData::IsCompiling

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1517 · function

```
bool UAnimBankData::IsCompiling() const
```

AST · строки 1517–1528

```
1519 Перебор — for (const FAnimBankItem& BankItem : AnimBankItems)
1521   Если (BankItem.BankAsset && BankItem.BankAsset->IsCompiling())
1523     Возвращает true
1527 Возвращает false
```

<a id="sym-1312771"></a>

## UAnimBankData::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1532 · function

```
void UAnimBankData::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 1532–1541

```
1534 Перебор — for (FAnimBankItem& BankItem : AnimBankItems)
1536   Если (BankItem.BankAsset)
1538     Вызывает BankItem.BankAsset->BeginCacheForCookedPlatformData(TargetPlatform)
```

<a id="sym-1312772"></a>

## UAnimBankData::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1543 · function

```
bool UAnimBankData::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 1543–1546

```
1545 Возвращает !IsCompiling()
```

<a id="sym-1312773"></a>

## UAnimBankData::GetSequencePlayLength

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1550 · function

```
float UAnimBankData::GetSequencePlayLength(int32 ItemIndex) const
```

AST · строки 1550–1562

```
1552 Если (AnimBankItems.IsValidIndex(ItemIndex))
1554   Объявляет — const FAnimBankItem& AnimBankItem = AnimBankItems[ItemIndex];
1556   Если (const UAnimBank* BankAsset = AnimBankItem.BankAsset)
1558     Возвращает BankAsset->GetSequencePlayLength(AnimBankItem.SequenceIndex)
1561 Возвращает 0.0f
```

<a id="sym-1312774"></a>

## FAnimBankSequence::ValidatePosition

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1566 · function

```
void FAnimBankSequence::ValidatePosition()
```

AST · строки 1566–1576

```
1568 Объявляет — float Min = 0.0f, Max = 0.0f;
1570 Если (Sequence)
1572   Записывает в Max значение Sequence->GetPlayLength()
1575 Записывает в Position значение FMath::Clamp<float>(Position, Min, Max)
```

<a id="sym-1312775"></a>

## UE::AnimBank::ConvertLocalToGlobalSpaceTransforms

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1583 · function

```
void UE::AnimBank::ConvertLocalToGlobalSpaceTransforms(const FReferenceSkeleton & InRefSkeleton,const TArray<FTransform> & InLocalSpaceTransforms,TArray<FTransform> & OutGlobalSpaceTransforms)
```

AST · строки 1583–1619

```
1589 Вызывает OutGlobalSpaceTransforms.Reset()
1591 Если (!ensure(InRefSkeleton.GetRawBoneNum() == InLocalSpaceTransforms.Num()))
1593   Завершает вызов без значения
1596 Объявляет — const int32 NumTransforms = InLocalSpaceTransforms.Num();
1597 Вызывает OutGlobalSpaceTransforms.SetNumUninitialized(NumTransforms)
1599 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumTransforms; ++BoneIndex)
1602   Объявляет — int32 IterBoneIndex = BoneIndex;
1603   Объявляет — FTransform ComponentSpaceTransform = InLocalSpaceTransforms[BoneIndex];
1605   Тело цикла — do
1607     Объявляет — const int32 ParentIndex = InRefSkeleton.GetRawParentIndex(IterBoneIndex);
1608     Если (ParentIndex != INDEX_NONE)
1610       Обновляет ComponentSpaceTransform операцией *= с InLocalSpaceTransforms[ParentIndex]
1613     Записывает в IterBoneIndex значение ParentIndex
1605   Условие продолжения — (InRefSkeleton.IsValidIndex(IterBoneIndex))
1617   Записывает в OutGlobalSpaceTransforms[BoneIndex] значение ComponentSpaceTransform
```

<a id="sym-1312776"></a>

## UE::AnimBank::BuildSkinnedAssetMapping

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1621 · function

```
void UE::AnimBank::BuildSkinnedAssetMapping(const USkinnedAsset & Asset,FSkinnedAssetMapping & Mapping)
```

AST · строки 1621–1644

```
1623 Объявляет — const FReferenceSkeleton& MeshRefSkeleton = Asset.GetRefSkeleton();
1625 Объявляет — const int32 NumMeshBones = MeshRefSkeleton.GetRawBoneNum();
1628 Записывает в Mapping.BoneCount значение NumMeshBones
1631 Объявляет — const TArray<FTransform>& MeshLocalRefPose = MeshRefSkeleton.GetRawRefBonePose();
1634 Вызывает ConvertLocalToGlobalSpaceTransforms(MeshRefSkeleton, MeshRefSkeleton.GetRawRefBonePose(), Mapping.MeshGlobalRefPose)
1636 Вызывает Mapping.PositionKeys.AddUninitialized(NumMeshBones)
1637 Вызывает Mapping.RotationKeys.AddUninitialized(NumMeshBones)
1638 Цикл — for (int32 MeshBoneIndex = 0; MeshBoneIndex < NumMeshBones; ++MeshBoneIndex)
1640   Объявляет — const FTransform InvMeshGlobalRefPoseXform = Mapping.MeshGlobalRefPose[MeshBoneIndex].Inverse();
1641   Записывает в Mapping.PositionKeys[MeshBoneIndex] значение FVector3f(InvMeshGlobalRefPoseXform.GetTranslation())
1642   Записывает в Mapping.RotationKeys[MeshBoneIndex] значение FQuat4f(InvMeshGlobalRefPoseXform.GetRotation())
```

<a id="sym-1312777"></a>

## FAnimBankItem::FAnimBankItem

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1648 · prototype

```
FAnimBankItem::FAnimBankItem()
```

Явное объявление · строки 1648–1648

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1312778"></a>

## FAnimBankItem::FAnimBankItem

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1650 · function

```
FAnimBankItem::FAnimBankItem(const FAnimBankItem & InBankItem)
```

AST · строки 1650–1654

```
1652 Записывает в BankAsset значение InBankItem.BankAsset
1653 Записывает в SequenceIndex значение InBankItem.SequenceIndex
```

<a id="sym-1312779"></a>

## FAnimBankItem::FAnimBankItem

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1656 · function

```
FAnimBankItem::FAnimBankItem(const FSoftAnimBankItem & InBankItem)
```

AST · строки 1656–1660

```
1658 Записывает в BankAsset значение InBankItem.BankAsset.LoadSynchronous()
1659 Записывает в SequenceIndex значение InBankItem.SequenceIndex
```

<a id="sym-1312780"></a>

## FAnimBankItem::operator !=

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1662 · function

```
bool FAnimBankItem::operator !=(const FAnimBankItem & Other) const
```

AST · строки 1662–1665

```
1664 Возвращает !(*this == Other)
```

<a id="sym-1312781"></a>

## FAnimBankItem::operator ==

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1667 · function

```
bool FAnimBankItem::operator ==(const FAnimBankItem & Other) const
```

AST · строки 1667–1670

```
1669 Возвращает BankAsset == Other.BankAsset && SequenceIndex == Other.SequenceIndex
```

<a id="sym-1312782"></a>

## FSoftAnimBankItem::FSoftAnimBankItem

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1672 · prototype

```
FSoftAnimBankItem::FSoftAnimBankItem()
```

Явное объявление · строки 1672–1672

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1312783"></a>

## FSoftAnimBankItem::FSoftAnimBankItem

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1674 · function

```
FSoftAnimBankItem::FSoftAnimBankItem(const FSoftAnimBankItem & InBankItem)
```

AST · строки 1674–1678

```
1676 Записывает в BankAsset значение InBankItem.BankAsset.Get()
1677 Записывает в SequenceIndex значение InBankItem.SequenceIndex
```

<a id="sym-1312784"></a>

## FSoftAnimBankItem::FSoftAnimBankItem

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1680 · function

```
FSoftAnimBankItem::FSoftAnimBankItem(const FAnimBankItem & InBankItem)
```

AST · строки 1680–1684

```
1682 Записывает в BankAsset значение InBankItem.BankAsset.Get()
1683 Записывает в SequenceIndex значение InBankItem.SequenceIndex
```

<a id="sym-1312785"></a>

## FSoftAnimBankItem::operator !=

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1686 · function

```
bool FSoftAnimBankItem::operator !=(const FSoftAnimBankItem & Other) const
```

AST · строки 1686–1689

```
1688 Возвращает !(*this == Other)
```

<a id="sym-1312786"></a>

## FSoftAnimBankItem::operator ==

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1691 · function

```
bool FSoftAnimBankItem::operator ==(const FSoftAnimBankItem & Other) const
```

AST · строки 1691–1694

```
1693 Возвращает BankAsset == Other.BankAsset && SequenceIndex == Other.SequenceIndex
```

<a id="sym-1312787"></a>

## FSkinnedMeshComponentDescriptorBase::FSkinnedMeshComponentDescriptorBase

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1696 · function

```
FSkinnedMeshComponentDescriptorBase::FSkinnedMeshComponentDescriptorBase()
```

AST · строки 1696–1700

```
1699 Вызывает InitFrom(UInstancedSkinnedMeshComponent::StaticClass()->GetDefaultObject<UInstancedSkinnedMeshComponent>())
```

<a id="sym-1312788"></a>

## FSkinnedMeshComponentDescriptorBase::FSkinnedMeshComponentDescriptorBase

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1702 · function

```
FSkinnedMeshComponentDescriptorBase::FSkinnedMeshComponentDescriptorBase(ENoInit)
```

AST · строки 1702–1702

```
1702 Пустое тело функции.
```

<a id="sym-1312789"></a>

## FSkinnedMeshComponentDescriptorBase::FSkinnedMeshComponentDescriptorBase

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1703 · prototype

```
FSkinnedMeshComponentDescriptorBase::FSkinnedMeshComponentDescriptorBase(const FSkinnedMeshComponentDescriptorBase & InDescriptor)
```

Явное объявление · строки 1703–1703

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1312790"></a>

## FSkinnedMeshComponentDescriptorBase::~FSkinnedMeshComponentDescriptorBase

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1704 · prototype

```
FSkinnedMeshComponentDescriptorBase::~FSkinnedMeshComponentDescriptorBase()
```

Явное объявление · строки 1704–1704

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1312791"></a>

## FSkinnedMeshComponentDescriptorBase::CreateComponent

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1706 · function

```
UInstancedSkinnedMeshComponent * FSkinnedMeshComponentDescriptorBase::CreateComponent(UObject * Outer,FName Name,EObjectFlags ObjectFlags) const
```

AST · строки 1706–1713

```
1708 Объявляет — UInstancedSkinnedMeshComponent* ISKMComponent = NewObject<UInstancedSkinnedMeshComponent>(Outer, ComponentClass, Name, ObjectFlags);
1710 Вызывает InitComponent(ISKMComponent)
1712 Возвращает ISKMComponent
```

<a id="sym-1312792"></a>

## FSkinnedMeshComponentDescriptorBase::InitFrom

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1715 · function

```
void FSkinnedMeshComponentDescriptorBase::InitFrom(const UInstancedSkinnedMeshComponent * Template,bool bInitBodyInstance)
```

AST · строки 1715–1769

```
1717 Вызывает check(Template)
1719 Записывает в Mobility значение Template->Mobility
1720 Записывает в InstanceMinDrawDistance значение Template->InstanceMinDrawDistance
1721 Вызывает Template->GetCullDistances(InstanceStartCullDistance, InstanceEndCullDistance)
1722 Записывает в ComponentClass значение Template->GetClass()
1723 Записывает в bCastShadow значение Template->CastShadow
1724 Записывает в bCastDynamicShadow значение Template->bCastDynamicShadow
1725 Записывает в bCastStaticShadow значение Template->bCastStaticShadow
1726 Записывает в bCastVolumetricTranslucentShadow значение Template->bCastVolumetricTranslucentShadow
1727 Записывает в bCastContactShadow значение Template->bCastContactShadow
1728 Записывает в bSelfShadowOnly значение Template->bSelfShadowOnly
1729 Записывает в bCastFarShadow значение Template->bCastFarShadow
1730 Записывает в bCastInsetShadow значение Template->bCastInsetShadow
1731 Записывает в bCastCinematicShadow значение Template->bCastCinematicShadow
1732 Записывает в bCastHiddenShadow значение Template->bCastHiddenShadow
1733 Записывает в bCastShadowAsTwoSided значение Template->bCastShadowAsTwoSided
1734 Записывает в bVisibleInRayTracing значение Template->bVisibleInRayTracing
1735 Записывает в bVisibleInReflections значение Template->bVisibleInReflections
1736 Записывает в bAffectDynamicIndirectLighting значение Template->bAffectDynamicIndirectLighting
1737 Записывает в bAffectDistanceFieldLighting значение Template->bAffectDistanceFieldLighting
1738 Записывает в bVisible значение Template->GetVisibleFlag()
1739 Записывает в bRenderStatic значение Template->bRenderStatic
1740 Записывает в bEvaluateWorldPositionOffset значение Template->bEvaluateWorldPositionOffset
1741 Записывает в WorldPositionOffsetDisableDistance значение Template->WorldPositionOffsetDisableDistance
1742 Записывает в NanitePixelProgrammableDistance значение Template->NanitePixelProgrammableDistance
1743 Записывает в DetailMode значение Template->DetailMode
1744 Записывает в PrimitiveBoundsOverride значение Template->GetPrimitiveBoundsOverride()
1745 Ветка препроцессора — #if WITH_EDITOR
1746   Записывает в HLODBatchingPolicy значение Template->HLODBatchingPolicy
1747   Записывает в bIncludeInHLOD значение Template->bEnableAutoLODGeneration
1750 Записывает в bIsInstanceDataGPUOnly значение Template->UsesGPUOnlyInstances()
1751 Если (bIsInstanceDataGPUOnly)
1753   Записывает в NumInstancesGPUOnly значение Template->GetInstanceCountGPUOnly()
1754   Записывает в NumCustomDataFloatsGPUOnly значение Template->GetNumCustomDataFloats()
1757 Если (bInitBodyInstance)
1760   Если (Template->BodyInstance.BodySetup.Get() == nullptr)
1762     Вызывает BodyInstance.CopyBodyInstancePropertiesFrom(&Template->BodyInstance)
1764   Иначе
1766     Вызывает BodyInstance.CopyRuntimeBodyInstancePropertiesFrom(&Template->BodyInstance)
```

<a id="sym-1312793"></a>

## FSkinnedMeshComponentDescriptorBase::InitComponent

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1771 · function

```
void FSkinnedMeshComponentDescriptorBase::InitComponent(UInstancedSkinnedMeshComponent * Component) const
```

AST · строки 1771–1810

```
1773 Записывает в Component->Mobility значение Mobility
1774 Записывает в Component->InstanceMinDrawDistance значение InstanceMinDrawDistance
1775 Вызывает Component->SetCullDistances(InstanceStartCullDistance, InstanceEndCullDistance)
1776 Записывает в Component->CastShadow значение bCastShadow
1777 Записывает в Component->bCastDynamicShadow значение bCastDynamicShadow
1778 Записывает в Component->bCastStaticShadow значение bCastStaticShadow
1779 Записывает в Component->bCastVolumetricTranslucentShadow значение bCastVolumetricTranslucentShadow
1780 Записывает в Component->bCastContactShadow значение bCastContactShadow
1781 Записывает в Component->bSelfShadowOnly значение bSelfShadowOnly
1782 Записывает в Component->bCastFarShadow значение bCastFarShadow
1783 Записывает в Component->bCastInsetShadow значение bCastInsetShadow
1784 Записывает в Component->bCastCinematicShadow значение bCastCinematicShadow
1785 Записывает в Component->bCastHiddenShadow значение bCastHiddenShadow
1786 Записывает в Component->bCastShadowAsTwoSided значение bCastShadowAsTwoSided
1787 Записывает в Component->bVisibleInRayTracing значение bVisibleInRayTracing
1788 Записывает в Component->bVisibleInReflections значение bVisibleInReflections
1789 Записывает в Component->bAffectDynamicIndirectLighting значение bAffectDynamicIndirectLighting
1790 Записывает в Component->bAffectDistanceFieldLighting значение bAffectDistanceFieldLighting
1791 Вызывает Component->SetPrimitiveBoundsOverride(PrimitiveBoundsOverride)
1792 Вызывает Component->SetVisibleFlag(bVisible)
1793 Записывает в Component->bRenderStatic значение bRenderStatic
1794 Записывает в Component->bEvaluateWorldPositionOffset значение bEvaluateWorldPositionOffset
1795 Вызывает Component->BodyInstance.CopyBodyInstancePropertiesFrom(&BodyInstance)
1796 Записывает в Component->WorldPositionOffsetDisableDistance значение WorldPositionOffsetDisableDistance
1797 Записывает в Component->NanitePixelProgrammableDistance значение NanitePixelProgrammableDistance
1798 Записывает в Component->DetailMode значение DetailMode
1799 Ветка препроцессора — #if WITH_EDITOR
1800   Записывает в Component->HLODBatchingPolicy значение HLODBatchingPolicy
1801   Записывает в Component->bEnableAutoLODGeneration значение bIncludeInHLOD
1804 Вызывает Component->SetInstanceDataGPUOnly(bIsInstanceDataGPUOnly)
1805 Если (bIsInstanceDataGPUOnly)
1807   Вызывает Component->SetNumGPUInstances(NumInstancesGPUOnly)
1808   Вызывает Component->SetNumCustomDataFloats(NumCustomDataFloatsGPUOnly)
```

<a id="sym-1312794"></a>

## FSkinnedMeshComponentDescriptorBase::operator !=

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1812 · function

```
bool FSkinnedMeshComponentDescriptorBase::operator !=(const FSkinnedMeshComponentDescriptorBase & Other) const
```

AST · строки 1812–1815

```
1814 Возвращает !(*this == Other)
```

<a id="sym-1312795"></a>

## FSkinnedMeshComponentDescriptorBase::operator ==

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1817 · function

```
bool FSkinnedMeshComponentDescriptorBase::operator ==(const FSkinnedMeshComponentDescriptorBase & Other) const
```

AST с фрагментами · строки 1817–1857

```
1819 Возвращает ComponentClass == Other.ComponentClass && Mobility == Other.Mobility && InstanceMinDrawDistance == Other.InstanceMinDrawDistance && InstanceStartCullDistance == Other.InstanceStartCullDistance && InstanceEndCullDistance == Other.InstanceEndCullDistance && #if WITH_EDITOR HLODBatchingPolicy == Other.HLODBatchingPolicy && bIncludeInHLOD == Other.bIncludeInHLOD && #endif bCastShadow == Other.bCastShadow && bAffectDynamicIndirectLighting == Other.bAffectDynamicIndirectLighting && bAffectDistanceFieldLighting == Other.bAffectDistanceFieldLighting && bCastDynamicShadow == Other.bCastDynamicShadow && bCastStaticShadow == Other.bCastStaticShadow && bCastVolumetricTranslucentShadow == Other.bCastVolumetricTranslucentShadow && bCastContactShadow == Other.bCastContactShadow && bSelfShadowOnly == Other.bSelfShadowOnly && bCastFarShadow == Other.bCastFarShadow && bCastInsetShadow == Other.bCastInsetShadow && bCastCinematicShadow == Other.bCastCinematicShadow && bCastHiddenShadow == Other.bCastHiddenShadow && bCastShadowAsTwoSided == Other.bCastShadowAsTwoSided && bIsInstanceDataGPUOnly == Other.bIsInstanceDataGPUOnly && PrimitiveBoundsOverride == Other.PrimitiveBoundsOverride && NumInstancesGPUOnly == Other.NumInstancesGPUOnly && NumCustomDataFloatsGPUOnly == Other.NumCustomDataFloatsGPUOnly && bVisible == Other.bVisible && bVisibleInRayTracing == Other.bVisibleInRayTracing && bVisibleInReflections == Other.bVisibleInReflections && bEvaluateWorldPositionOffset == Other.bEvaluateWorldPositionOffset && WorldPositionOffsetDisableDistance == Other.WorldPositionOffsetDisableDistance && NanitePixelProgrammableDistance == Other.NanitePixelProgrammableDistance && DetailMode == Other.DetailMode && BodyInstance.GetCollisionEnabled() == Other.BodyInstance.GetCollisionEnabled() && BodyInstance.GetCollisionResponse() == Other.BodyInstance.GetCollisionResponse() && BodyInstance.DoesUseCollisionProfile() == Other.BodyInstance.DoesUseCollisionProfile() && (!BodyInstance.DoesUseCollisionProfile() || (BodyInstance.GetCollisionProfileName() == Other.BodyInstance.GetCollisionProfileName()))
```

<a id="sym-1312796"></a>

## FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1859 · function

```
FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor()
```

AST · строки 1859–1864

```
1860 Инициализирует — : FSkinnedMeshComponentDescriptorBase(NoInit)
1863 Вызывает InitFrom(UInstancedSkinnedMeshComponent::StaticClass()->GetDefaultObject<UInstancedSkinnedMeshComponent>())
```

<a id="sym-1312797"></a>

## FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1866 · function

```
FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor(ENoInit)
```

AST · строки 1866–1866

```
1866 Пустое тело функции.
```

<a id="sym-1312798"></a>

## FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1867 · prototype

```
FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor(const FSkinnedMeshComponentDescriptor & InDescriptor)
```

Явное объявление · строки 1867–1867

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1312799"></a>

## FSkinnedMeshComponentDescriptor::~FSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1868 · prototype

```
FSkinnedMeshComponentDescriptor::~FSkinnedMeshComponentDescriptor()
```

Явное объявление · строки 1868–1868

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1312800"></a>

## FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1870 · function

```
FSkinnedMeshComponentDescriptor::FSkinnedMeshComponentDescriptor(const FSoftSkinnedMeshComponentDescriptor & InDescriptor)
```

AST · строки 1870–1879

```
1871 Инициализирует — : FSkinnedMeshComponentDescriptorBase(InDescriptor)
1873 Записывает в SkinnedAsset значение InDescriptor.SkinnedAsset.LoadSynchronous()
1874 Записывает в TransformProvider значение InDescriptor.TransformProvider.LoadSynchronous()
1878 Записывает в Hash значение InDescriptor.Hash
```

<a id="sym-1312801"></a>

## FSkinnedMeshComponentDescriptor::CreateComponent

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1881 · function

```
UInstancedSkinnedMeshComponent * FSkinnedMeshComponentDescriptor::CreateComponent(UObject * Outer,FName Name,EObjectFlags ObjectFlags) const
```

AST · строки 1881–1886

```
1883 Объявляет — UInstancedSkinnedMeshComponent* Component = NewObject<UInstancedSkinnedMeshComponent>(Outer, ComponentClass, Name, ObjectFlags);
1884 Вызывает InitComponent(Component)
1885 Возвращает Component
```

<a id="sym-1312802"></a>

## FSkinnedMeshComponentDescriptor::InitFrom

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1888 · function

```
void FSkinnedMeshComponentDescriptor::InitFrom(const UInstancedSkinnedMeshComponent * Template,bool bInitBodyInstance)
```

AST · строки 1888–1894

```
1890 Вызывает Super::InitFrom(Template, bInitBodyInstance)
1892 Записывает в SkinnedAsset значение Template->GetSkinnedAsset()
1893 Записывает в TransformProvider значение Template->GetTransformProvider()
```

<a id="sym-1312803"></a>

## FSkinnedMeshComponentDescriptor::ComputeHash

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1896 · function

```
uint32 FSkinnedMeshComponentDescriptor::ComputeHash() const
```

AST · строки 1896–1906

```
1898 Объявляет — FSkinnedMeshComponentDescriptor& MutableSelf = *const_cast<FSkinnedMeshComponentDescriptor*>(this);
1899 Записывает в Hash значение 0
1901 Объявляет — FArchiveCrc32 CrcArchive;
1902 Операция — CrcArchive << *this
1903 Записывает в Hash значение CrcArchive.GetCrc()
1905 Возвращает Hash
```

<a id="sym-1312804"></a>

## FSkinnedMeshComponentDescriptor::InitComponent

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1908 · function

```
void FSkinnedMeshComponentDescriptor::InitComponent(UInstancedSkinnedMeshComponent * Component) const
```

AST · строки 1908–1913

```
1910 Вызывает Super::InitComponent(Component)
1911 Вызывает Component->SetSkinnedAsset(SkinnedAsset)
1912 Вызывает Component->SetTransformProvider(TransformProvider)
```

<a id="sym-1312805"></a>

## FSkinnedMeshComponentDescriptor::PostLoadFixup

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1915 · function

```
void FSkinnedMeshComponentDescriptor::PostLoadFixup(UObject * Loader)
```

Передаёт управление check с аргументами Loader. Сам вызов записан как отдельная инструкция.

AST · строки 1915–1918

```
1917 Вызывает check(Loader)
```

<a id="sym-1312806"></a>

## FSkinnedMeshComponentDescriptor::operator !=

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1920 · function

```
bool FSkinnedMeshComponentDescriptor::operator !=(const FSkinnedMeshComponentDescriptor & Other) const
```

AST · строки 1920–1923

```
1922 Возвращает !(*this == Other)
```

<a id="sym-1312807"></a>

## FSkinnedMeshComponentDescriptor::operator ==

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1925 · function

```
bool FSkinnedMeshComponentDescriptor::operator ==(const FSkinnedMeshComponentDescriptor & Other) const
```

AST · строки 1925–1932

```
1927 Возвращает (Hash == 0 || Other.Hash == 0 || Hash == Other.Hash) && // Check hash first, other checks are in case of Hash collision SkinnedAsset == Other.SkinnedAsset && TransformProvider == Other.TransformProvider && Super::operator==(Other)
```

<a id="sym-1312808"></a>

## FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1934 · function

```
FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor()
```

AST · строки 1934–1939

```
1935 Инициализирует — : FSkinnedMeshComponentDescriptorBase(NoInit)
1938 Вызывает InitFrom(UInstancedSkinnedMeshComponent::StaticClass()->GetDefaultObject<UInstancedSkinnedMeshComponent>())
```

<a id="sym-1312809"></a>

## FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1941 · function

```
FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor(ENoInit)
```

AST · строки 1941–1941

```
1941 Пустое тело функции.
```

<a id="sym-1312810"></a>

## FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1942 · prototype

```
FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor(const FSoftSkinnedMeshComponentDescriptor & InDescriptor)
```

Явное объявление · строки 1942–1942

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1312811"></a>

## FSoftSkinnedMeshComponentDescriptor::~FSoftSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1943 · prototype

```
FSoftSkinnedMeshComponentDescriptor::~FSoftSkinnedMeshComponentDescriptor()
```

Явное объявление · строки 1943–1943

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1312812"></a>

## FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1945 · function

```
FSoftSkinnedMeshComponentDescriptor::FSoftSkinnedMeshComponentDescriptor(const FSkinnedMeshComponentDescriptor & InDescriptor)
```

AST · строки 1945–1954

```
1946 Инициализирует — : FSkinnedMeshComponentDescriptorBase(InDescriptor)
1948 Записывает в SkinnedAsset значение InDescriptor.SkinnedAsset
1949 Записывает в TransformProvider значение InDescriptor.TransformProvider
1953 Записывает в Hash значение InDescriptor.Hash
```

<a id="sym-1312813"></a>

## FSoftSkinnedMeshComponentDescriptor::CreateComponent

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1956 · function

```
UInstancedSkinnedMeshComponent * FSoftSkinnedMeshComponentDescriptor::CreateComponent(UObject * Outer,FName Name,EObjectFlags ObjectFlags) const
```

AST · строки 1956–1961

```
1958 Объявляет — UInstancedSkinnedMeshComponent* Component = NewObject<UInstancedSkinnedMeshComponent>(Outer, ComponentClass, Name, ObjectFlags);
1959 Вызывает InitComponent(Component)
1960 Возвращает Component
```

<a id="sym-1312814"></a>

## FSoftSkinnedMeshComponentDescriptor::InitFrom

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1963 · function

```
void FSoftSkinnedMeshComponentDescriptor::InitFrom(const UInstancedSkinnedMeshComponent * Template,bool bInitBodyInstance)
```

AST · строки 1963–1968

```
1965 Вызывает Super::InitFrom(Template, bInitBodyInstance)
1966 Записывает в SkinnedAsset значение Template->GetSkinnedAsset()
1967 Записывает в TransformProvider значение Template->GetTransformProvider()
```

<a id="sym-1312815"></a>

## FSoftSkinnedMeshComponentDescriptor::ComputeHash

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1970 · function

```
uint32 FSoftSkinnedMeshComponentDescriptor::ComputeHash() const
```

AST · строки 1970–1979

```
1972 Записывает в Hash значение 0
1974 Объявляет — FArchiveCrc32 CrcArchive;
1975 Операция — CrcArchive << *this
1976 Записывает в Hash значение CrcArchive.GetCrc()
1978 Возвращает Hash
```

<a id="sym-1312816"></a>

## FSoftSkinnedMeshComponentDescriptor::InitComponent

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1981 · function

```
void FSoftSkinnedMeshComponentDescriptor::InitComponent(UInstancedSkinnedMeshComponent * Component) const
```

AST · строки 1981–1987

```
1983 Вызывает Super::InitComponent(Component)
1985 Вызывает Component->SetSkinnedAsset(SkinnedAsset.LoadSynchronous())
1986 Вызывает Component->SetTransformProvider(TransformProvider.LoadSynchronous())
```

<a id="sym-1312817"></a>

## FSoftSkinnedMeshComponentDescriptor::PostLoadFixup

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1989 · function

```
void FSoftSkinnedMeshComponentDescriptor::PostLoadFixup(UObject * Loader)
```

Передаёт управление check с аргументами Loader. Сам вызов записан как отдельная инструкция.

AST · строки 1989–1992

```
1991 Вызывает check(Loader)
```

<a id="sym-1312818"></a>

## FSoftSkinnedMeshComponentDescriptor::operator !=

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1994 · function

```
bool FSoftSkinnedMeshComponentDescriptor::operator !=(const FSoftSkinnedMeshComponentDescriptor & Other) const
```

AST · строки 1994–1997

```
1996 Возвращает !(*this == Other)
```

<a id="sym-1312819"></a>

## FSoftSkinnedMeshComponentDescriptor::operator ==

Source/Runtime/Engine/Private/Animation/AnimBank.cpp, строка 1999 · function

```
bool FSoftSkinnedMeshComponentDescriptor::operator ==(const FSoftSkinnedMeshComponentDescriptor & Other) const
```

AST · строки 1999–2006

```
2001 Возвращает (Hash == 0 || Other.Hash == 0 || Hash == Other.Hash) && // Check hash first, other checks are in case of Hash collision SkinnedAsset == Other.SkinnedAsset && TransformProvider == Other.TransformProvider && Super::operator==(Other)
```

<a id="sym-1312820"></a>

## __anon30b4aac30102

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 27 · function

```
__anon30b4aac30102()
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — []
28 Вызывает FAnimBankCompilingManager::Get().FinishAllCompilation()
```

<a id="sym-1312821"></a>

## AnimBankCompilingManagerImpl::EnsureInitializedCVars

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 34 · function

```
void AnimBankCompilingManagerImpl::EnsureInitializedCVars()
```

AST · строки 34–47

```
36 Объявляет — static bool bIsInitialized = false;
38 Если (!bIsInitialized)
40   Записывает в bIsInitialized значение true
42   Вызывает AsyncCompilationHelpers::EnsureInitializedCVars( TEXT("AnimBank"), CVarAsyncAnimBankStandard.AsyncCompilation, CVarAsyncAnimBankStandard.AsyncCompilationMaxConcurrency)
```

<a id="sym-1312822"></a>

## FAnimBankCompilingManager::FAnimBankCompilingManager

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 50 · function

```
FAnimBankCompilingManager::FAnimBankCompilingManager()
```

AST · строки 50–55

```
51 Инициализирует — : Notification(MakeUnique<FAsyncCompilationNotification>(GetAssetNameFormat()))
53 Вызывает AnimBankCompilingManagerImpl::EnsureInitializedCVars()
54 Записывает в PostReachabilityAnalysisHandle значение FCoreUObjectDelegates::PostReachabilityAnalysis.AddRaw(this, &FAnimBankCompilingManager::OnPostReachabilityAnalysis)
```

<a id="sym-1312823"></a>

## FAnimBankCompilingManager::OnPostReachabilityAnalysis

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 57 · function

```
void FAnimBankCompilingManager::OnPostReachabilityAnalysis()
```

AST · строки 57–86

```
59 Если (GetNumRemainingAssets())
61   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimBankCompilingManager::CancelUnreachableMeshes)
63   Объявляет — TArray<UAnimBank*> PendingAnimBanks;
64   Вызывает PendingAnimBanks.Reserve(GetNumRemainingAssets())
66   Цикл — for (auto Iterator = RegisteredAnimBanks.CreateIterator(); Iterator; ++Iterator)
68     Объявляет — UAnimBank* AnimBank = Iterator->GetEvenIfUnreachable();
69     Если (AnimBank && AnimBank->IsUnreachable())
71       Вызывает UE_LOGF(LogAnimBank, Verbose, "Cancelling animation bank %ls compilation because it's being garbage collected", *AnimBank->GetName())
73       Если (AnimBank->TryCancelAsyncTasks())
75         Вызывает Iterator.RemoveCurrent()
77       Иначе
79         Вызывает PendingAnimBanks.Add(AnimBank)
84   Вызывает FinishCompilation(PendingAnimBanks)
```

<a id="sym-1312824"></a>

## FAnimBankCompilingManager::GetAssetTypeName

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 88 · function

```
FName FAnimBankCompilingManager::GetAssetTypeName() const
```

Возвращает результат TEXT с аргументами "UE-AnimBank". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает TEXT("UE-AnimBank")
```

<a id="sym-1312825"></a>

## FAnimBankCompilingManager::GetAssetNameFormat

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 93 · function

```
FTextFormat FAnimBankCompilingManager::GetAssetNameFormat() const
```

AST · строки 93–96

```
95 Возвращает LOCTEXT("AnimBankNameFormat", "{0}|plural(one=Animation Bank,other=Animation Banks)")
```

<a id="sym-1312826"></a>

## FAnimBankCompilingManager::GetDependentTypeNames

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 98 · function

```
TArrayView<FName> FAnimBankCompilingManager::GetDependentTypeNames() const
```

AST · строки 98–108

```
100 Объявляет — static FName DependentTypeNames[] = { // AnimBank can wait on AnimSequence to finish their own compilation before compiling itself // so they need to be processed before us. This is especially important when FinishAllCompilation is issued // so that we know once we're called that all anim sequences have finished compiling. UE::Anim::FAnimSequenceCompilingManager::GetStaticAssetTypeName() };
107 Возвращает TArrayView<FName>(DependentTypeNames)
```

<a id="sym-1312827"></a>

## FAnimBankCompilingManager::GetBasePriority

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 110 · function

```
EQueuedWorkPriority FAnimBankCompilingManager::GetBasePriority(UAnimBank * InAnimBank) const
```

AST · строки 110–113

```
112 Возвращает EQueuedWorkPriority::Low
```

<a id="sym-1312828"></a>

## FAnimBankCompilingManager::GetThreadPool

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 115 · function

```
FQueuedThreadPool * FAnimBankCompilingManager::GetThreadPool() const
```

AST · строки 115–132

```
117 Объявляет — static FQueuedThreadPoolDynamicWrapper* GAnimBankThreadPool = nullptr;
118 Если (GAnimBankThreadPool == nullptr && FAssetCompilingManager::Get().GetThreadPool() != nullptr)
121   Записывает в GAnimBankThreadPool значение new FQueuedThreadPoolDynamicWrapper(FAssetCompilingManager::Get().GetThreadPool(), -1, [](EQueuedWorkPriority) { return EQueuedWorkPriority::Low; })
123   Вызывает AsyncCompilationHelpers::BindThreadPoolToCVar( GAnimBankThreadPool, CVarAsyncAnimBankStandard.AsyncCompilation, CVarAsyncAnimBankStandard.AsyncCompilationResume, CVarAsyncAnimBankStandard.AsyncCompilationMaxConcurrency )
131 Возвращает GAnimBankThreadPool
```

<a id="sym-1312829"></a>

## FAnimBankCompilingManager::GetThreadPool::__anon30b4aac30202

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 121 · function

```
FAnimBankCompilingManager::GetThreadPool::__anon30b4aac30202(EQueuedWorkPriority)
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — []
121 Возвращает EQueuedWorkPriority::Low
```

<a id="sym-1312830"></a>

## FAnimBankCompilingManager::Shutdown

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 134 · function

```
void FAnimBankCompilingManager::Shutdown()
```

AST · строки 134–161

```
136 Записывает в bHasShutdown значение true
137 Если (GetNumRemainingAssets())
139   Вызывает check(IsInGameThread())
140   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimBankCompilingManager::Shutdown)
142   Объявляет — TArray<UAnimBank*> PendingAnimBanks;
143   Вызывает PendingAnimBanks.Reserve(GetNumRemainingAssets())
145   Перебор — for (TWeakObjectPtr<UAnimBank>& WeakAnimBank : RegisteredAnimBanks)
147     Если (WeakAnimBank.IsValid())
149       Объявляет — UAnimBank* AnimBank = WeakAnimBank.Get();
150       Если (!AnimBank->TryCancelAsyncTasks())
152         Вызывает PendingAnimBanks.Add(AnimBank)
157   Вызывает FinishCompilation(PendingAnimBanks)
160 Вызывает FCoreUObjectDelegates::PostReachabilityAnalysis.Remove(PostReachabilityAnalysisHandle)
```

<a id="sym-1312831"></a>

## FAnimBankCompilingManager::UpdateCompilationNotification

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 164 · function

```
void FAnimBankCompilingManager::UpdateCompilationNotification()
```

AST · строки 164–168

```
166 Вызывает TRACE_COUNTER_SET(QueuedAnimBankCompilation, GetNumRemainingAssets())
167 Вызывает Notification->Update(GetNumRemainingAssets())
```

<a id="sym-1312832"></a>

## FAnimBankCompilingManager::PostCompilation

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 170 · function

```
void FAnimBankCompilingManager::PostCompilation(TArrayView<UAnimBank * const> InAnimBanks)
```

AST · строки 170–199

```
172 Если (InAnimBanks.Num())
174   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OnAssetPostCompileEvent)
176   Объявляет — TArray<FAssetCompileData> AssetsData;
177   Вызывает AssetsData.Reserve(InAnimBanks.Num())
179   Перебор — for (UAnimBank* AnimBank : InAnimBanks)
182     Если (!AnimBank->IsUnreachable())
184       Вызывает AssetsData.Emplace(AnimBank)
186       Если (FApp::CanEverRender())
188         Вызывает AnimBank->InitResources()
189         Вызывает AnimBank->NotifyOnGPUDataChanged()
194   Если (AssetsData.Num())
196     Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().Broadcast(AssetsData)
```

<a id="sym-1312833"></a>

## ForEachInstancedSkinnedMeshComponent

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 202 · function

```
void ForEachInstancedSkinnedMeshComponent(LambdaType && Lambda,TConstArrayView<UAnimBank * const> AnimBanks)
```

AST · строки 202–235

```
204 Объявляет — FObjectCacheContextScope ObjectCacheScope;
206 Перебор — for (UInstancedSkinnedMeshComponent* Component : ObjectCacheScope.GetContext().GetInstancedSkinnedMeshComponents())
208   Объявляет — UTransformProviderData* ProviderData = Component->GetTransformProvider();
209   Если (UAnimBankData* AnimBankData = Cast<UAnimBankData>(ProviderData))
211     Объявляет — bool bMatched = false;
212     Перебор — for (const FAnimBankItem& BankItem : AnimBankData->AnimBankItems)
214       Перебор — for (const UAnimBank* AnimBank : AnimBanks)
216         Если (BankItem.BankAsset == AnimBank)
218           Записывает в bMatched значение true
219           Выходит из ближайшего цикла или switch — break;
223       Если (bMatched)
225         Выходит из ближайшего цикла или switch — break;
229     Если (bMatched)
231       Вызывает Lambda(Component)
```

<a id="sym-1312834"></a>

## FAnimBankCompilingManager::PostCompilation

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 237 · function

```
void FAnimBankCompilingManager::PostCompilation(UAnimBank * AnimBank)
```

AST · строки 237–275

```
239 Объявляет — using namespace AnimBankCompilingManagerImpl;
242 Если (!IsEngineExitRequested())
244   Вызывает check(IsInGameThread())
245   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PostCompilation)
247   Вызывает AnimBank->FinishAsyncTasks()
250   Если (AnimBank->IsUnreachable())
252     Завершает вызов без значения
255   Вызывает AnimBank->InitResources()
257   Вызывает ForEachInstancedSkinnedMeshComponent([] (UInstancedSkinnedMeshComponent* Component) { Component->PostAssetCompilation(); }, MakeArrayView({ AnimBank }))
267   Если (!GExitPurge && !IsGarbageCollecting())
271     Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
272     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(AnimBank, EmptyPropertyChangedEvent)
```

<a id="sym-1312835"></a>

## FAnimBankCompilingManager::PostCompilation::__anon30b4aac30302

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 258 · function

```
FAnimBankCompilingManager::PostCompilation::__anon30b4aac30302(UInstancedSkinnedMeshComponent* Component)
```

Лямбда AST · строки 258–261

```
257 Захват лямбды — []
259 Вызывает Component->PostAssetCompilation()
```

<a id="sym-1312836"></a>

## FAnimBankCompilingManager::Get

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 277 · function

```
FAnimBankCompilingManager & FAnimBankCompilingManager::Get()
```

Границы Ctags · строки 277–281

```
279 Объявляет — static FAnimBankCompilingManager Singleton;
280 Возвращает Singleton
```

<a id="sym-1312837"></a>

## FAnimBankCompilingManager::GetNumRemainingAssets

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 283 · function

```
int32 FAnimBankCompilingManager::GetNumRemainingAssets() const
```

Возвращает результат RegisteredAnimBanks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает RegisteredAnimBanks.Num()
```

<a id="sym-1312838"></a>

## FAnimBankCompilingManager::AddAnimBanks

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 288 · function

```
void FAnimBankCompilingManager::AddAnimBanks(TArrayView<UAnimBank * const> InAnimBanks)
```

AST · строки 288–305

```
290 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimBankCompilingManager::AddAnimBanks)
291 Вызывает check(IsInGameThread())
293 Перебор — for (UAnimBank* AnimBank : InAnimBanks)
295   Вызывает RegisteredAnimBanks.Emplace(AnimBank)
298 Вызывает ForEachInstancedSkinnedMeshComponent([] (UInstancedSkinnedMeshComponent* Component) { Component->PreAssetCompilation(); }, InAnimBanks)
304 Вызывает TRACE_COUNTER_SET(QueuedAnimBankCompilation, GetNumRemainingAssets())
```

<a id="sym-1312839"></a>

## FAnimBankCompilingManager::AddAnimBanks::__anon30b4aac30402

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 299 · function

```
FAnimBankCompilingManager::AddAnimBanks::__anon30b4aac30402(UInstancedSkinnedMeshComponent* Component)
```

Лямбда AST · строки 299–302

```
298 Захват лямбды — []
300 Вызывает Component->PreAssetCompilation()
```

<a id="sym-1312840"></a>

## FAnimBankCompilingManager::FinishCompilation

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 307 · function

```
void FAnimBankCompilingManager::FinishCompilation(TArrayView<UAnimBank * const> InAnimBanks)
```

AST · строки 307–372

```
309 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimBankCompilingManager::FinishCompilation)
312 Если (Algo::NoneOf(InAnimBanks, &UAnimBank::IsCompiling))
314   Завершает вызов без значения
317 Вызывает check(IsInGameThread())
319 Объявляет — TArray<UAnimBank*> PendingAnimBanks;
320 Вызывает PendingAnimBanks.Reserve(InAnimBanks.Num())
322 Объявляет — int32 AnimBankIndex = 0;
323 Перебор — for (UAnimBank* AnimBank : InAnimBanks)
325   Если (RegisteredAnimBanks.Contains(AnimBank))
327     Вызывает PendingAnimBanks.Emplace(AnimBank)
331 Если (PendingAnimBanks.Num())
333   Операция — class FCompilableAnimBank : public AsyncCompilationHelpers::ICompilable { public: FCompilableAnimBank(UAnimBank* InAnimBank) : AnimBank(InAnimBank) { } void Reschedule(FQueuedThreadPool* InThreadPool, EQueuedWorkPriority InPriority) { AnimBank->Reschedule(InThreadPool, InPriority); } bool WaitCompletionWithTimeout(float TimeLimitSeconds) override { return AnimBank->WaitForAsyncTasks(TimeLimitSeconds); } UAnimBank* AnimBank; FName GetName() override { return AnimBank->GetOutermost()->GetFName(); } }
355   Объявляет — TArray<FCompilableAnimBank> CompilableAnimBanks(PendingAnimBanks);
356   Объявляет — FObjectCacheContextScope ObjectCacheScope;
357   Вызывает AsyncCompilationHelpers::FinishCompilation( [&CompilableAnimBanks](int32 Index) -> AsyncCompilationHelpers::ICompilable& { return CompilableAnimBanks[Index]; }, CompilableAnimBanks.Num(), LOCTEXT("AnimBanks", "Animation Banks"), LogAnimBank, [this](AsyncCompilationHelpers::ICompilable* Object) { UAnimBank* AnimBank = static_cast<FCompilableAnimBank*>(Object)->AnimBank; PostCompilation(AnimBank); RegisteredAnimBanks.Remove(AnimBank); } )
370   Вызывает PostCompilation(PendingAnimBanks)
```

<a id="sym-1312841"></a>

## FAnimBankCompilingManager::FinishCompilation::FCompilableAnimBank::FCompilableAnimBank

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 336 · function

```
FAnimBankCompilingManager::FinishCompilation::FCompilableAnimBank::FCompilableAnimBank(UAnimBank * InAnimBank)
```

AST · строки 336–339

```
337 Инициализирует — : AnimBank(InAnimBank)
338 Пустое тело функции.
```

<a id="sym-1312842"></a>

## FAnimBankCompilingManager::FinishCompilation::FCompilableAnimBank::Reschedule

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 341 · function

```
void FAnimBankCompilingManager::FinishCompilation::FCompilableAnimBank::Reschedule(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

Передаёт управление AnimBank->Reschedule с аргументами InThreadPool, InPriority. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает AnimBank->Reschedule(InThreadPool, InPriority)
```

<a id="sym-1312843"></a>

## FAnimBankCompilingManager::FinishCompilation::FCompilableAnimBank::WaitCompletionWithTimeout

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 346 · function

```
bool FAnimBankCompilingManager::FinishCompilation::FCompilableAnimBank::WaitCompletionWithTimeout(float TimeLimitSeconds)
```

Возвращает результат AnimBank->WaitForAsyncTasks с аргументами TimeLimitSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает AnimBank->WaitForAsyncTasks(TimeLimitSeconds)
```

<a id="sym-1312844"></a>

## FAnimBankCompilingManager::FinishCompilation::FCompilableAnimBank::GetName

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 352 · function

```
FName FAnimBankCompilingManager::FinishCompilation::FCompilableAnimBank::GetName()
```

AST · строки 352–352

```
352 Возвращает AnimBank->GetOutermost()->GetFName()
```

<a id="sym-1312845"></a>

## FAnimBankCompilingManager::FinishCompilation::__anon30b4aac30502

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 358 · function

```
AsyncCompilationHelpers::ICompilable & FAnimBankCompilingManager::FinishCompilation::__anon30b4aac30502(int32 Index)
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — [&CompilableAnimBanks]
358 Возвращает CompilableAnimBanks[Index]
```

<a id="sym-1312846"></a>

## FAnimBankCompilingManager::FinishCompilation::__anon30b4aac30602

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 363 · function

```
FAnimBankCompilingManager::FinishCompilation::__anon30b4aac30602(AsyncCompilationHelpers::ICompilable* Object)
```

Лямбда AST · строки 363–367

```
362 Захват лямбды — [this]
364 Объявляет — UAnimBank* AnimBank = static_cast<FCompilableAnimBank*>(Object)->AnimBank;
365 Вызывает PostCompilation(AnimBank)
366 Вызывает RegisteredAnimBanks.Remove(AnimBank)
```

<a id="sym-1312847"></a>

## FAnimBankCompilingManager::FinishCompilationsForGame

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 374 · function

```
void FAnimBankCompilingManager::FinishCompilationsForGame()
```

AST · строки 374–377

```
375 Пустое тело функции.
```

<a id="sym-1312848"></a>

## FAnimBankCompilingManager::FinishAllCompilation

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 379 · function

```
void FAnimBankCompilingManager::FinishAllCompilation()
```

AST с фрагментами · строки 379–399

```
381 Вызывает check(IsInGameThread())
382 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimBankCompilingManager::FinishAllCompilation)
384 Если (GetNumRemainingAssets())
386   Объявляет — TArray<UAnimBank*> PendingAnimBanks;
387   Вызывает PendingAnimBanks.Reserve(GetNumRemainingAssets())
389   Перебор — for (TWeakObjectPtr<UAnimBank>& AnimBank : RegisteredAnimBanks)
391     Если (AnimBank.IsValid())
393       Вызывает PendingAnimBanks.Add(AnimBank.Get())
397   Вызывает FinishCompilation(PendingAnimBanks)
```

<a id="sym-1312849"></a>

## FAnimBankCompilingManager::Reschedule

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 401 · function

```
void FAnimBankCompilingManager::Reschedule()
```

AST · строки 401–404

```
402 Пустое тело функции.
```

<a id="sym-1312850"></a>

## FAnimBankCompilingManager::ProcessAnimBanks

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 406 · function

```
void FAnimBankCompilingManager::ProcessAnimBanks(bool bLimitExecutionTime,int32 MinBatchSize)
```

AST · строки 406–457

```
408 Объявляет — using namespace AnimBankCompilingManagerImpl;
409 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnimBankCompilingManager::ProcessAnimBanks)
411 Объявляет — const int32 NumRemainingBanks = GetNumRemainingAssets();
414 Объявляет — const int32 MaxBankUpdatesPerFrame = bLimitExecutionTime ? FMath::Max(64, NumRemainingBanks / 10) : INT32_MAX;
416 Объявляет — FObjectCacheContextScope ObjectCacheScope;
417 Если (NumRemainingBanks && NumRemainingBanks >= MinBatchSize)
419   Объявляет — TSet<UAnimBank*> AnimBanksToProcess;
420   Перебор — for (TWeakObjectPtr<UAnimBank>& AnimBank : RegisteredAnimBanks)
422     Если (AnimBank.IsValid())
424       Вызывает AnimBanksToProcess.Add(AnimBank.Get())
429   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessFinishedAnimBanks)
431   Объявляет — const double TickStartTime = FPlatformTime::Seconds();
433   Объявляет — TSet<TWeakObjectPtr<UAnimBank>> AnimBanksToPostpone;
434   Объявляет — TArray<UAnimBank*> ProcessedAnimBanks;
436   Если (AnimBanksToProcess.Num())
438     Перебор — for (UAnimBank* AnimBank : AnimBanksToProcess)
440       Объявляет — const bool bHasBankUpdateLeft = ProcessedAnimBanks.Num() <= MaxBankUpdatesPerFrame;
441       Если (bHasBankUpdateLeft && AnimBank->IsAsyncTaskComplete())
443         Вызывает PostCompilation(AnimBank)
444         Вызывает ProcessedAnimBanks.Add(AnimBank)
446       Иначе
448         Вызывает AnimBanksToPostpone.Emplace(AnimBank)
453   Записывает в RegisteredAnimBanks значение MoveTemp(AnimBanksToPostpone)
454   Вызывает PostCompilation(ProcessedAnimBanks)
```

<a id="sym-1312851"></a>

## FAnimBankCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.cpp, строка 459 · function

```
void FAnimBankCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime)
```

AST · строки 459–466

```
461 Объявляет — FObjectCacheContextScope ObjectCacheScope;
462 Вызывает FinishCompilationsForGame()
463 Вызывает Reschedule()
464 Вызывает ProcessAnimBanks(bLimitExecutionTime)
465 Вызывает UpdateCompilationNotification()
```

<a id="sym-1312852"></a>

## FAnimBankCompilingManager::Get

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 19 · prototype

```
FAnimBankCompilingManager & FAnimBankCompilingManager::Get()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312836)

<a id="sym-1312853"></a>

## FAnimBankCompilingManager::GetNumRemainingAssets

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 24 · prototype

```
int32 FAnimBankCompilingManager::GetNumRemainingAssets() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312837)

Комментарий исходника

```
Returns the number of outstanding compilations.
```

<a id="sym-1312854"></a>

## FAnimBankCompilingManager::AddAnimBanks

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 29 · prototype

```
void FAnimBankCompilingManager::AddAnimBanks(TArrayView<UAnimBank * const> InAnimBanks)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312838)

Комментарий исходника

```
Queue anim banks to be compiled asynchronously so they are monitored.
```

<a id="sym-1312855"></a>

## FAnimBankCompilingManager::FinishCompilation

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 34 · prototype

```
void FAnimBankCompilingManager::FinishCompilation(TArrayView<UAnimBank * const> InAnimBanks)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312840)

Комментарий исходника

```
Blocks until completion of the requested anim banks.
```

<a id="sym-1312856"></a>

## FAnimBankCompilingManager::FinishAllCompilation

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 39 · prototype

```
void FAnimBankCompilingManager::FinishAllCompilation()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312848)

Комментарий исходника

```
Blocks until completion of all async anim bank compilation.
```

<a id="sym-1312857"></a>

## FAnimBankCompilingManager::GetBasePriority

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 44 · prototype

```
EQueuedWorkPriority FAnimBankCompilingManager::GetBasePriority(UAnimBank * InAnimBank) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312827)

Комментарий исходника

```
Returns the priority at which the given anim bank should be scheduled.
```

<a id="sym-1312858"></a>

## FAnimBankCompilingManager::GetThreadPool

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 49 · prototype

```
FQueuedThreadPool * FAnimBankCompilingManager::GetThreadPool() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312828)

Комментарий исходника

```
Returns the thread pool where anim bank compilation should be scheduled.
```

<a id="sym-1312859"></a>

## FAnimBankCompilingManager::Shutdown

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 54 · prototype

```
void FAnimBankCompilingManager::Shutdown()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312830)

Комментарий исходника

```
Cancel any pending work and blocks until it is safe to shut down.
```

<a id="sym-1312860"></a>

## FAnimBankCompilingManager::FAnimBankCompilingManager

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 59 · prototype

```
FAnimBankCompilingManager::FAnimBankCompilingManager()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312822)

<a id="sym-1312861"></a>

## FAnimBankCompilingManager::GetAssetTypeName

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 61 · prototype

```
FName FAnimBankCompilingManager::GetAssetTypeName() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312824)

<a id="sym-1312862"></a>

## FAnimBankCompilingManager::GetAssetNameFormat

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 62 · prototype

```
FTextFormat FAnimBankCompilingManager::GetAssetNameFormat() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312825)

<a id="sym-1312863"></a>

## FAnimBankCompilingManager::GetDependentTypeNames

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 63 · prototype

```
TArrayView<FName> FAnimBankCompilingManager::GetDependentTypeNames() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312826)

<a id="sym-1312864"></a>

## FAnimBankCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 66 · prototype

```
void FAnimBankCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime=false)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312851)

Комментарий исходника

```
Called once per frame, fetches completed tasks and applies them to the scene.
```

<a id="sym-1312865"></a>

## FAnimBankCompilingManager::FinishCompilationsForGame

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 73 · prototype

```
void FAnimBankCompilingManager::FinishCompilationsForGame()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312847)

<a id="sym-1312866"></a>

## FAnimBankCompilingManager::Reschedule

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 74 · prototype

```
void FAnimBankCompilingManager::Reschedule()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312849)

<a id="sym-1312867"></a>

## FAnimBankCompilingManager::ProcessAnimBanks

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 75 · prototype

```
void FAnimBankCompilingManager::ProcessAnimBanks(bool bLimitExecutionTime,int32 MinBatchSize=1)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312850)

<a id="sym-1312868"></a>

## FAnimBankCompilingManager::UpdateCompilationNotification

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 76 · prototype

```
void FAnimBankCompilingManager::UpdateCompilationNotification()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312831)

<a id="sym-1312869"></a>

## FAnimBankCompilingManager::PostCompilation

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 78 · prototype

```
void FAnimBankCompilingManager::PostCompilation(TArrayView<UAnimBank * const> InAnimBanks)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312832)

<a id="sym-1312870"></a>

## FAnimBankCompilingManager::PostCompilation

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 79 · prototype

```
void FAnimBankCompilingManager::PostCompilation(UAnimBank * InAnimBank)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312834)

<a id="sym-1312871"></a>

## FAnimBankCompilingManager::OnPostReachabilityAnalysis

Source/Runtime/Engine/Private/Animation/AnimBankCompiler.h, строка 81 · prototype

```
void FAnimBankCompilingManager::OnPostReachabilityAnalysis()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312823)

<a id="sym-1312872"></a>

## IMPLEMENT_ANIMGRAPH_MESSAGE

Source/Runtime/Engine/Private/Animation/AnimBlendDebugScope.cpp, строка 6 · prototype

```
IMPLEMENT_ANIMGRAPH_MESSAGE(UE::Anim::FAnimBlendDebugScope)
```

[Одноимённые определения макроса](macros.md#macro-628)

<a id="sym-1312873"></a>

## UE::Anim::FAnimBlendDebugScope::FAnimBlendDebugScope

Source/Runtime/Engine/Private/Animation/AnimBlendDebugScope.cpp, строка 11 · function

```
UE::Anim::FAnimBlendDebugScope::FAnimBlendDebugScope(const FAnimationBaseContext & InContext,const int32 & InBlendIndex,const int32 & InNumBlends,const FColor & InDebugColor)
```

AST · строки 11–17

```
12 Инициализирует — : BlendIndex(InBlendIndex) , NumBlends(InNumBlends) , DebugColor(InDebugColor) , NodeId(InContext.GetCurrentNodeId())
16 Пустое тело функции.
```

<a id="sym-1312874"></a>

## FStateMachineDebugData::FindNodeFromStateIndex

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 28 · function

```
UEdGraphNode * FStateMachineDebugData::FindNodeFromStateIndex(int32 StateIndex) const
```

AST · строки 28–35

```
30 Если (const TWeakObjectPtr<UEdGraphNode>* pResult = NodeToStateIndex.FindKey(StateIndex))
32   Возвращает pResult->Get()
34 Возвращает NULL
```

<a id="sym-1312875"></a>

## FStateMachineDebugData::FindNodeFromTransitionIndex

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 37 · function

```
UEdGraphNode * FStateMachineDebugData::FindNodeFromTransitionIndex(int32 TransitionIndex) const
```

AST · строки 37–44

```
39 Если (const TWeakObjectPtr<UEdGraphNode>* pResult = NodeToTransitionIndex.FindKey(TransitionIndex))
41   Возвращает pResult->Get()
43 Возвращает NULL
```

<a id="sym-1312876"></a>

## FAnimBlueprintDebugData::TakeSnapshot

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 51 · function

```
void FAnimBlueprintDebugData::TakeSnapshot(UAnimInstance * Instance)
```

AST · строки 51–61

```
53 Вызывает checkSlow(&(CastChecked<UAnimBlueprintGeneratedClass>((UObject*)(Instance->GetClass()))->GetAnimBlueprintDebugData()) == this)
55 Если (SnapshotBuffer == NULL)
57   Записывает в SnapshotBuffer значение new TSimpleRingBuffer<FAnimationFrameSnapshot>(30*30)
60 Вызывает SnapshotBuffer->WriteNewElementInitialized().InitializeFromInstance(Instance)
```

<a id="sym-1312877"></a>

## FAnimBlueprintDebugData::ResetSnapshotBuffer

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 63 · function

```
void FAnimBlueprintDebugData::ResetSnapshotBuffer()
```

AST · строки 63–70

```
65 Если (SnapshotBuffer != NULL)
67   Операция — delete SnapshotBuffer
68   Записывает в SnapshotBuffer значение NULL
```

<a id="sym-1312878"></a>

## FAnimBlueprintDebugData::GetSnapshotLengthInSeconds

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 72 · function

```
float FAnimBlueprintDebugData::GetSnapshotLengthInSeconds()
```

AST · строки 72–81

```
74 Если (SnapshotBuffer != NULL)
77   Возвращает SnapshotBuffer->Num() * 1.0f / 30.0f
80 Возвращает 0.0f
```

<a id="sym-1312879"></a>

## FAnimBlueprintDebugData::GetSnapshotLengthInFrames

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 83 · function

```
int32 FAnimBlueprintDebugData::GetSnapshotLengthInFrames()
```

AST · строки 83–92

```
85 Если (SnapshotBuffer != NULL)
88   Возвращает SnapshotBuffer->Num()
91 Возвращает 0
```

<a id="sym-1312880"></a>

## FAnimBlueprintDebugData::SetSnapshotIndex

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 94 · function

```
void FAnimBlueprintDebugData::SetSnapshotIndex(UAnimInstance * Instance,int32 NewIndex)
```

AST · строки 94–108

```
96 Если (SnapshotBuffer != NULL)
98   Объявляет — int32 SavedIndex = SnapshotIndex;
99   Объявляет — int32 ClampedIndex = FMath::Clamp<int32>(NewIndex, 0, SnapshotBuffer->Num() - 1);
100   Записывает в SnapshotIndex значение (NewIndex == INDEX_NONE) ? INDEX_NONE : ClampedIndex
103   Если ((SnapshotIndex != SavedIndex) && (SnapshotBuffer->Num() > 0))
105     Вызывает (*SnapshotBuffer)(ClampedIndex).CopyToInstance(Instance)
```

<a id="sym-1312881"></a>

## FAnimBlueprintDebugData::SetSnapshotIndexByTime

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 110 · function

```
void FAnimBlueprintDebugData::SetSnapshotIndexByTime(UAnimInstance * Instance,double TargetTime)
```

AST · строки 110–135

```
112 Объявляет — const int32 SavedIndex = SnapshotIndex;
114 Объявляет — int32 NewIndex = INDEX_NONE;
116 Если ((SnapshotBuffer != NULL) && (SnapshotBuffer->Num() > 0))
118   Если ((TargetTime < (*SnapshotBuffer)(0).TimeStamp) && (TargetTime >= (*SnapshotBuffer)(SnapshotBuffer->Num()-1).TimeStamp))
120     Цикл — for (NewIndex = SnapshotBuffer->Num() - 1; NewIndex > 0; --NewIndex)
122       Если (TargetTime < (*SnapshotBuffer)(NewIndex-1).TimeStamp)
124         Выходит из ближайшего цикла или switch — break;
131 Вызывает SetSnapshotIndex(Instance, NewIndex)
134 Записывает в Instance->CurrentLifeTimerScrubPosition значение TargetTime
```

<a id="sym-1312882"></a>

## FAnimBlueprintDebugData::ResetNodeVisitSites

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 137 · function

```
void FAnimBlueprintDebugData::ResetNodeVisitSites()
```

AST · строки 137–147

```
139 Вызывает UpdatedNodesThisFrame.Empty(UpdatedNodesThisFrame.Num())
140 Вызывает NodeInputAttributesThisFrame.Empty(NodeInputAttributesThisFrame.Num())
141 Вызывает NodeOutputAttributesThisFrame.Empty(NodeOutputAttributesThisFrame.Num())
142 Вызывает NodeSyncsThisFrame.Empty(NodeSyncsThisFrame.Num())
143 Вызывает StateData.Empty(StateData.Num())
144 Вызывает NodeValuesThisFrame.Empty(NodeValuesThisFrame.Num())
145 Вызывает SequencePlayerRecordsThisFrame.Empty(SequencePlayerRecordsThisFrame.Num())
146 Вызывает BlendSpacePlayerRecordsThisFrame.Empty(BlendSpacePlayerRecordsThisFrame.Num())
```

<a id="sym-1312883"></a>

## FAnimBlueprintDebugData::RecordNodeVisit

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 149 · function

```
void FAnimBlueprintDebugData::RecordNodeVisit(int32 TargetNodeIndex,int32 SourceNodeIndex,float BlendWeight)
```

Передаёт управление UpdatedNodesThisFrame.Emplace с аргументами SourceNodeIndex, TargetNodeIndex, BlendWeight. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает UpdatedNodesThisFrame.Emplace(SourceNodeIndex, TargetNodeIndex, BlendWeight)
```

<a id="sym-1312884"></a>

## FAnimBlueprintDebugData::RecordNodeVisitArray

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 154 · function

```
void FAnimBlueprintDebugData::RecordNodeVisitArray(const TArray<FNodeVisit> & Nodes)
```

Передаёт управление UpdatedNodesThisFrame.Append с аргументами Nodes. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает UpdatedNodesThisFrame.Append(Nodes)
```

<a id="sym-1312885"></a>

## FAnimBlueprintDebugData::RecordNodeAttribute

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 159 · function

```
void FAnimBlueprintDebugData::RecordNodeAttribute(int32 TargetNodeIndex,int32 SourceNodeIndex,FName InAttribute)
```

AST · строки 159–172

```
161 Если (TargetNodeIndex != INDEX_NONE)
163   Объявляет — TArray<FAnimBlueprintDebugData::FAttributeRecord>& InputAttributeRecords = NodeInputAttributesThisFrame.FindOrAdd(TargetNodeIndex);
164   Вызывает InputAttributeRecords.Emplace(SourceNodeIndex, InAttribute)
167 Если (SourceNodeIndex != INDEX_NONE)
169   Объявляет — TArray<FAnimBlueprintDebugData::FAttributeRecord>& OutputAttributeRecords = NodeOutputAttributesThisFrame.FindOrAdd(SourceNodeIndex);
170   Вызывает OutputAttributeRecords.Emplace(TargetNodeIndex, InAttribute)
```

<a id="sym-1312886"></a>

## FAnimBlueprintDebugData::RecordNodeAttributeMaps

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 174 · function

```
void FAnimBlueprintDebugData::RecordNodeAttributeMaps(const TMap<int32,TArray<FAttributeRecord>> & InInputAttributes,const TMap<int32,TArray<FAttributeRecord>> & InOutputAttributes)
```

AST · строки 174–193

```
176 Если (NodeInputAttributesThisFrame.Num() == 0)
178   Записывает в NodeInputAttributesThisFrame значение InInputAttributes
180 Иначе
182   Вызывает NodeInputAttributesThisFrame.Append(InInputAttributes)
185 Если (NodeOutputAttributesThisFrame.Num() == 0)
187   Записывает в NodeOutputAttributesThisFrame значение InOutputAttributes
189 Иначе
191   Вызывает NodeOutputAttributesThisFrame.Append(InOutputAttributes)
```

<a id="sym-1312887"></a>

## FAnimBlueprintDebugData::RecordNodeSync

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 195 · function

```
void FAnimBlueprintDebugData::RecordNodeSync(int32 InSourceNodeIndex,FName InSyncGroup)
```

Передаёт управление NodeSyncsThisFrame.FindOrAdd с аргументами InSourceNodeIndex, InSyncGroup. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает NodeSyncsThisFrame.FindOrAdd(InSourceNodeIndex, InSyncGroup)
```

<a id="sym-1312888"></a>

## FAnimBlueprintDebugData::RecordNodeSyncsArray

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 200 · function

```
void FAnimBlueprintDebugData::RecordNodeSyncsArray(const TMap<int32,FName> & InNodeSyncs)
```

AST · строки 200–210

```
202 Если (NodeSyncsThisFrame.Num() == 0)
204   Записывает в NodeSyncsThisFrame значение InNodeSyncs
206 Иначе
208   Вызывает NodeSyncsThisFrame.Append(InNodeSyncs)
```

<a id="sym-1312889"></a>

## FAnimBlueprintDebugData::RecordStateData

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 212 · function

```
void FAnimBlueprintDebugData::RecordStateData(int32 StateMachineIndex,int32 StateIndex,float Weight,float ElapsedTime)
```

Передаёт управление StateData.Emplace с аргументами StateMachineIndex, StateIndex, Weight, ElapsedTime. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает StateData.Emplace(StateMachineIndex, StateIndex, Weight, ElapsedTime)
```

<a id="sym-1312890"></a>

## FAnimBlueprintDebugData::RecordNodeValue

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 217 · function

```
void FAnimBlueprintDebugData::RecordNodeValue(int32 InNodeID,const FString & InText)
```

Передаёт управление NodeValuesThisFrame.Emplace с аргументами InText, InNodeID. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает NodeValuesThisFrame.Emplace(InText, InNodeID)
```

<a id="sym-1312891"></a>

## FAnimBlueprintDebugData::RecordSequencePlayer

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 222 · function

```
void FAnimBlueprintDebugData::RecordSequencePlayer(int32 InNodeID,float InPosition,float InLength,int32 InFrameCount)
```

Передаёт управление SequencePlayerRecordsThisFrame.Emplace с аргументами InNodeID, InPosition, InLength, InFrameCount. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает SequencePlayerRecordsThisFrame.Emplace(InNodeID, InPosition, InLength, InFrameCount)
```

<a id="sym-1312892"></a>

## FAnimBlueprintDebugData::RecordBlendSpacePlayer

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 227 · function

```
void FAnimBlueprintDebugData::RecordBlendSpacePlayer(int32 InNodeID,const UBlendSpace * InBlendSpace,const FVector & InPosition,const FVector & InFilteredPosition)
```

Передаёт управление BlendSpacePlayerRecordsThisFrame.Emplace с аргументами InNodeID, InBlendSpace, InPosition, InFilteredPosition. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает BlendSpacePlayerRecordsThisFrame.Emplace(InNodeID, InBlendSpace, InPosition, InFilteredPosition)
```

<a id="sym-1312893"></a>

## FAnimBlueprintDebugData::AddPoseWatch

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 232 · function

```
void FAnimBlueprintDebugData::AddPoseWatch(int32 NodeID,UPoseWatchPoseElement * const InPoseWatchPoseElement)
```

AST · строки 232–251

```
234 Перебор — for (FAnimNodePoseWatch& PoseWatch : AnimNodePoseWatch)
236   Если (PoseWatch.NodeID == NodeID)
238     Завершает вызов без значения
242 Вызывает check(InPoseWatchPoseElement != nullptr)
245 Вызывает AnimNodePoseWatch.Add(FAnimNodePoseWatch())
246 Объявляет — FAnimNodePoseWatch& NewAnimNodePoseWatch = AnimNodePoseWatch.Last();
247 Записывает в NewAnimNodePoseWatch.NodeID значение NodeID
248 Записывает в NewAnimNodePoseWatch.PoseWatch значение InPoseWatchPoseElement->GetParent()
249 Записывает в NewAnimNodePoseWatch.PoseWatchPoseElement значение InPoseWatchPoseElement
250 Записывает в NewAnimNodePoseWatch.Object значение nullptr
```

<a id="sym-1312894"></a>

## FAnimBlueprintDebugData::RemovePoseWatch

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 253 · function

```
void FAnimBlueprintDebugData::RemovePoseWatch(int32 NodeID)
```

AST · строки 253–263

```
255 Цикл — for (int32 PoseWatchIdx = 0; PoseWatchIdx < AnimNodePoseWatch.Num(); ++PoseWatchIdx)
257   Если (AnimNodePoseWatch[PoseWatchIdx].NodeID == NodeID)
259     Вызывает AnimNodePoseWatch.RemoveAtSwap(PoseWatchIdx)
260     Завершает вызов без значения
```

<a id="sym-1312895"></a>

## FAnimBlueprintDebugData::ForEachActiveVisiblePoseWatchPoseElement

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 265 · function

```
void FAnimBlueprintDebugData::ForEachActiveVisiblePoseWatchPoseElement(const TFunctionRef<void (FAnimNodePoseWatch &)> & InFunction)
```

AST · строки 265–277

```
267 Перебор — for (FAnimNodePoseWatch& PoseWatchNode : AnimNodePoseWatch)
269   Если (const UPoseWatchPoseElement* PoseWatchPoseElement = PoseWatchNode.PoseWatchPoseElement)
271     Если (PoseWatchPoseElement->GetIsEnabled() && PoseWatchPoseElement->GetIsVisible())
273       Вызывает InFunction(PoseWatchNode)
```

<a id="sym-1312896"></a>

## FAnimBlueprintDebugData::DisableAllPoseWatches

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 279 · function

```
void FAnimBlueprintDebugData::DisableAllPoseWatches()
```

AST · строки 279–288

```
281 Перебор — for (FAnimNodePoseWatch& PoseWatchNode : AnimNodePoseWatch)
283   Если (PoseWatchNode.PoseWatch)
285     Вызывает PoseWatchNode.PoseWatch->SetIsNodeEnabled(false)
```

<a id="sym-1312897"></a>

## FAnimBlueprintDebugData::GetNodeAttributes

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 290 · function

```
TArrayView<const FName> FAnimBlueprintDebugData::GetNodeAttributes(TWeakObjectPtr<UAnimGraphNode_Base> InAnimGraphNode) const
```

AST · строки 290–299

```
292 Объявляет — const TArray<FName>* Attributes = NodeAttributes.Find(InAnimGraphNode);
293 Если (Attributes)
295   Возвращает MakeArrayView(*Attributes)
298 Возвращает TArrayView<const FName>()
```

<a id="sym-1312898"></a>

## FBinaryObjectWriter::FBinaryObjectWriter

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 307 · function

```
FBinaryObjectWriter::FBinaryObjectWriter(UObject * Obj,TArray<uint8> & InBytes)
```

AST · строки 307–312

```
308 Инициализирует — : FObjectWriter(InBytes)
310 Вызывает this->SetWantBinaryPropertySerialization(true)
311 Вызывает Obj->Serialize(*this)
```

<a id="sym-1312899"></a>

## FBinaryObjectReader::FBinaryObjectReader

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 321 · function

```
FBinaryObjectReader::FBinaryObjectReader(UObject * Obj,TArray<uint8> & InBytes)
```

AST · строки 321–326

```
322 Инициализирует — : FObjectReader(InBytes)
324 Вызывает this->SetWantBinaryPropertySerialization(true)
325 Вызывает Obj->Serialize(*this)
```

<a id="sym-1312900"></a>

## FAnimationFrameSnapshot::InitializeFromInstance

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 332 · function

```
void FAnimationFrameSnapshot::InitializeFromInstance(UAnimInstance * Instance)
```

AST · строки 332–336

```
334 Объявляет — FBinaryObjectWriter Writer(Instance, SerializedData);
335 Записывает в TimeStamp значение Instance->LifeTimer
```

<a id="sym-1312901"></a>

## FAnimationFrameSnapshot::CopyToInstance

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 338 · function

```
void FAnimationFrameSnapshot::CopyToInstance(UAnimInstance * Instance)
```

AST · строки 338–342

```
340 Объявляет — FBinaryObjectReader Reader(Instance, SerializedData);
341 Записывает в Instance->CurrentLifeTimerScrubPosition значение TimeStamp
```

<a id="sym-1312902"></a>

## UAnimBlueprintGeneratedClass::UAnimBlueprintGeneratedClass

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 349 · function

```
UAnimBlueprintGeneratedClass::UAnimBlueprintGeneratedClass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 349–352

```
350 Инициализирует — : Super(ObjectInitializer)
351 Пустое тело функции.
```

<a id="sym-1312903"></a>

## UAnimBlueprintGeneratedClass::GetConstantNodeValueRaw

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 354 · function

```
const void * UAnimBlueprintGeneratedClass::GetConstantNodeValueRaw(int32 InIndex) const
```

AST · строки 354–361

```
356 Объявляет — const FProperty* Property = ConstantProperties[InIndex];
357 Вызывает checkSlow(Property->GetOwner<UStruct>() && GetSparseClassDataStruct()->IsChildOf(Property->GetOwner<UStruct>()))
358 Объявляет — const void* ConstantData = GetConstantNodeData();
359 Вызывает check(ConstantData)
360 Возвращает Property->ContainerPtrToValuePtr<void>(static_cast<const void*>(ConstantData))
```

<a id="sym-1312904"></a>

## UAnimBlueprintGeneratedClass::GetMutableNodeValueRaw

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 363 · function

```
const void * UAnimBlueprintGeneratedClass::GetMutableNodeValueRaw(int32 InIndex,const UObject * InObject) const
```

AST · строки 363–370

```
365 Объявляет — const FProperty* Property = MutableProperties[InIndex];
366 Вызывает checkSlow(Property->GetOwner<UStruct>() && Property->GetOwner<UStruct>()->IsChildOf(FAnimBlueprintMutableData::StaticStruct()))
367 Объявляет — const FAnimBlueprintMutableData* MutableData = GetMutableNodeData(InObject);
368 Вызывает check(MutableData)
369 Возвращает Property->ContainerPtrToValuePtr<void>(static_cast<const void*>(MutableData))
```

<a id="sym-1312905"></a>

## UAnimBlueprintGeneratedClass::GetMutableNodeData

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 372 · function

```
FAnimBlueprintMutableData * UAnimBlueprintGeneratedClass::GetMutableNodeData(UObject * InObject) const
```

AST · строки 372–382

```
374 Если (MutableNodeDataProperty != nullptr)
376   Вызывает checkSlow(MutableNodeDataProperty->Struct->IsChildOf(FAnimBlueprintMutableData::StaticStruct()))
377   Вызывает checkSlow(MutableNodeDataProperty->GetOwner<UClass>() && InObject->GetClass()->IsChildOf(MutableNodeDataProperty->GetOwner<UClass>()))
378   Возвращает MutableNodeDataProperty->ContainerPtrToValuePtr<FAnimBlueprintMutableData>(InObject)
381 Возвращает nullptr
```

<a id="sym-1312906"></a>

## UAnimBlueprintGeneratedClass::GetMutableNodeData

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 384 · function

```
const FAnimBlueprintMutableData * UAnimBlueprintGeneratedClass::GetMutableNodeData(const UObject * InObject) const
```

AST · строки 384–394

```
386 Если (MutableNodeDataProperty != nullptr)
388   Вызывает checkSlow(MutableNodeDataProperty->Struct->IsChildOf(FAnimBlueprintMutableData::StaticStruct()))
389   Вызывает checkSlow(MutableNodeDataProperty->GetOwner<UClass>() && InObject->GetClass()->IsChildOf(MutableNodeDataProperty->GetOwner<UClass>()))
390   Возвращает MutableNodeDataProperty->ContainerPtrToValuePtr<FAnimBlueprintMutableData>(InObject)
393 Возвращает nullptr
```

<a id="sym-1312907"></a>

## UAnimBlueprintGeneratedClass::GetConstantNodeData

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 396 · function

```
const void * UAnimBlueprintGeneratedClass::GetConstantNodeData() const
```

AST · строки 396–399

```
398 Возвращает SparseClassData
```

<a id="sym-1312908"></a>

## UAnimBlueprintGeneratedClass::ForEachSubsystem

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 401 · function

```
void UAnimBlueprintGeneratedClass::ForEachSubsystem(TFunctionRef<EAnimSubsystemEnumeration (const FAnimSubsystemContext &)> InFunction) const
```

AST · строки 401–414

```
403 Цикл — for(int32 SubsystemIndex = 0; SubsystemIndex < ConstantSubsystemProperties.Num(); ++SubsystemIndex)
405   Объявляет — FStructProperty* ConstantSubsystemProperty = ConstantSubsystemProperties[SubsystemIndex];
406   Вызывает checkSlow(ConstantSubsystemProperty->GetOwner<UStruct>() && GetSparseClassDataStruct()->IsChildOf(ConstantSubsystemProperty->GetOwner<UStruct>()))
407   Объявляет — FAnimSubsystem& Subsystem = *ConstantSubsystemProperty->ContainerPtrToValuePtr<FAnimSubsystem>(const_cast<void*>(GetConstantNodeData()));
409   Если (InFunction(FAnimSubsystemContext(Subsystem, ConstantSubsystemProperty->Struct)) == EAnimSubsystemEnumeration::Stop)
411     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1312909"></a>

## UAnimBlueprintGeneratedClass::ForEachSubsystem

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 416 · function

```
void UAnimBlueprintGeneratedClass::ForEachSubsystem(UObject * InObject,TFunctionRef<EAnimSubsystemEnumeration (const FAnimSubsystemInstanceContext &)> InFunction) const
```

AST · строки 416–437

```
418 Если (ConstantSubsystemProperties.Num() == MutableSubsystemProperties.Num())
420   Цикл — for(int32 SubsystemIndex = 0; SubsystemIndex < ConstantSubsystemProperties.Num(); ++SubsystemIndex)
422     Объявляет — FStructProperty* ConstantSubsystemProperty = ConstantSubsystemProperties[SubsystemIndex];
423     Объявляет — FStructProperty* MutableSubsystemProperty = MutableSubsystemProperties[SubsystemIndex];
425     Вызывает checkSlow(ConstantSubsystemProperty->GetOwner<UStruct>() && GetSparseClassDataStruct()->IsChildOf(ConstantSubsystemProperty->GetOwner<UStruct>()))
426     Объявляет — const FAnimSubsystem& Subsystem = *ConstantSubsystemProperty->ContainerPtrToValuePtr<FAnimSubsystem>(GetConstantNodeData());
428     Вызывает checkSlow(MutableSubsystemProperty->GetOwner<UClass>() && InObject->GetClass()->IsChildOf(MutableSubsystemProperty->GetOwner<UClass>()))
429     Объявляет — FAnimSubsystemInstance& SubsystemInstance = *MutableSubsystemProperty->ContainerPtrToValuePtr<FAnimSubsystemInstance>(InObject);
431     Если (InFunction(FAnimSubsystemInstanceContext(Subsystem, ConstantSubsystemProperty->Struct, SubsystemInstance, MutableSubsystemProperty->Struct)) == EAnimSubsystemEnumeration::Stop)
433       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1312910"></a>

## UAnimBlueprintGeneratedClass::FindSubsystem

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 439 · function

```
const FAnimSubsystem * UAnimBlueprintGeneratedClass::FindSubsystem(UScriptStruct * InSubsystemType) const
```

AST · строки 439–455

```
441 Объявляет — const FAnimSubsystem* FoundSubsystem = nullptr;
443 Вызывает ForEachSubsystem([&FoundSubsystem, InSubsystemType](const FAnimSubsystemContext& InContext) { if(InContext.SubsystemStruct == InSubsystemType) { FoundSubsystem = &InContext.Subsystem; return EAnimSubsystemEnumeration::Stop; } return EAnimSubsystemEnumeration::Continue; })
454 Возвращает FoundSubsystem
```

<a id="sym-1312911"></a>

## UAnimBlueprintGeneratedClass::FindSubsystem::__anon8f41bf060102

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 444 · function

```
UAnimBlueprintGeneratedClass::FindSubsystem::__anon8f41bf060102(const FAnimSubsystemContext& InContext)
```

Лямбда AST · строки 444–452

```
443 Захват лямбды — [&FoundSubsystem, InSubsystemType]
445 Если (InContext.SubsystemStruct == InSubsystemType)
447   Записывает в FoundSubsystem значение &InContext.Subsystem
448   Возвращает EAnimSubsystemEnumeration::Stop
451 Возвращает EAnimSubsystemEnumeration::Continue
```

<a id="sym-1312912"></a>

## UAnimBlueprintGeneratedClass::Serialize

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 457 · function

```
void UAnimBlueprintGeneratedClass::Serialize(FArchive & Ar)
```

AST · строки 457–463

```
459 Вызывает Ar.UsingCustomVersion(FAnimObjectVersion::GUID)
460 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
462 Вызывает Super::Serialize(Ar)
```

<a id="sym-1312913"></a>

## UAnimBlueprintGeneratedClass::Link

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 465 · function

```
void UAnimBlueprintGeneratedClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

AST · строки 465–553

```
467 Ветка препроцессора — #if WITH_EDITOR
470   Если (UScriptStruct* MutablesStruct = FindObject<UScriptStruct>(this, *GetMutablesStructName().ToString()))
472     Вызывает MutablesStruct->Link(Ar, bRelinkExistingProperties)
476 Вызывает Super::Link(Ar, bRelinkExistingProperties)
479 Вызывает AnimNodeProperties.Empty()
480 Вызывает LinkedAnimGraphNodeProperties.Empty()
481 Вызывает LinkedAnimLayerNodeProperties.Empty()
482 Вызывает PreUpdateNodeProperties.Empty()
483 Вызывает DynamicResetNodeProperties.Empty()
484 Вызывает StateMachineNodeProperties.Empty()
485 Вызывает InitializationNodeProperties.Empty()
486 Вызывает MutableProperties.Empty()
487 Вызывает ConstantProperties.Empty()
488 Вызывает MutableSubsystemProperties.Empty()
489 Вызывает ConstantSubsystemProperties.Empty()
490 Записывает в MutableNodeDataProperty значение nullptr
492 Ветка препроцессора — #if WITH_EDITOR
494   Вызывает GenerateAnimationBlueprintFunctions()
498 Цикл — for (TFieldIterator<FProperty> It(this); It; ++It)
500   Если (FStructProperty* StructProp = CastField<FStructProperty>(*It))
502     Если (StructProp->Struct->IsChildOf(FAnimNode_Base::StaticStruct()))
504       Если (StructProp->Struct == FAnimNode_LinkedAnimGraph::StaticStruct())
506         Вызывает LinkedAnimGraphNodeProperties.Add(StructProp)
508       Иначе
508         Если (StructProp->Struct == FAnimNode_LinkedAnimLayer::StaticStruct())
510           Вызывает LinkedAnimLayerNodeProperties.Add(StructProp)
512         Иначе
512           Если (StructProp->Struct->IsChildOf(FAnimNode_StateMachine::StaticStruct()))
514             Вызывает StateMachineNodeProperties.Add(StructProp)
516       Вызывает AnimNodeProperties.Add(StructProp)
518     Иначе
518       Если (StructProp->Struct->IsChildOf(FAnimBlueprintMutableData::StaticStruct()))
520         Записывает в MutableNodeDataProperty значение StructProp
522         Цикл — for(TFieldIterator<FProperty> MutableIt(StructProp->Struct); MutableIt; ++MutableIt)
524           Вызывает MutableProperties.Add(*MutableIt)
527       Иначе
527         Если (StructProp->Struct->IsChildOf(FAnimSubsystemInstance::StaticStruct()))
529           Вызывает MutableSubsystemProperties.Add(StructProp)
534 Ветка препроцессора — #if WITH_EDITORONLY_DATA
537   Если (!GetPackage()->bIsCookedForEditor)
541     Вызывает BuildConstantProperties()
543     Вызывает ForEachSubsystem([this](const FAnimSubsystemContext& InContext) { Subsystems.Add(&InContext.Subsystem); FAnimSubsystemLinkContext Context(InContext, *this); const_cast<FAnimSubsystem&>(InContext.Subsystem).OnLink(Context); return EAnimSubsystemEnumeration::Continue; })
```

<a id="sym-1312914"></a>

## UAnimBlueprintGeneratedClass::Link::__anon8f41bf060202

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 544 · function

```
UAnimBlueprintGeneratedClass::Link::__anon8f41bf060202(const FAnimSubsystemContext& InContext)
```

Лямбда AST · строки 544–550

```
543 Захват лямбды — [this]
545 Вызывает Subsystems.Add(&InContext.Subsystem)
547 Объявляет — FAnimSubsystemLinkContext Context(InContext, *this);
548 Вызывает const_cast<FAnimSubsystem&>(InContext.Subsystem).OnLink(Context)
549 Возвращает EAnimSubsystemEnumeration::Continue
```

<a id="sym-1312915"></a>

## UAnimBlueprintGeneratedClass::PurgeClass

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 555 · function

```
void UAnimBlueprintGeneratedClass::PurgeClass(bool bRecompilingOnLoad)
```

AST · строки 555–566

```
557 Вызывает Super::PurgeClass(bRecompilingOnLoad)
559 Вызывает AnimNotifies.Empty()
560 Записывает в TargetSkeleton значение NULL
561 Ветка препроцессора — #if WITH_EDITORONLY_DATA
562   Записывает в AnimBlueprintDebugData значение FAnimBlueprintDebugData()
565 Вызывает BakedStateMachines.Empty()
```

<a id="sym-1312916"></a>

## UAnimBlueprintGeneratedClass::GetPersistentUberGraphFrame

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 568 · function

```
uint8 * UAnimBlueprintGeneratedClass::GetPersistentUberGraphFrame(UObject * Obj,UFunction * FuncToCheck) const
```

AST · строки 568–577

```
570 Если (!IsInGameThread())
573   Возвращает nullptr
576 Возвращает Super::GetPersistentUberGraphFrame(Obj, FuncToCheck)
```

<a id="sym-1312917"></a>

## UAnimBlueprintGeneratedClass::HandleReinitializeObjectAfterCompile

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 580 · function

```
void UAnimBlueprintGeneratedClass::HandleReinitializeObjectAfterCompile(UObject * Object) const
```

Передаёт управление InitializeAnimNodeData с аргументами Object, true. Сам вызов записан как отдельная инструкция.

AST · строки 580–583

```
582 Вызывает InitializeAnimNodeData(Object, true)
```

<a id="sym-1312918"></a>

## UAnimBlueprintGeneratedClass::PrepareToConformSparseClassData

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 585 · function

```
void UAnimBlueprintGeneratedClass::PrepareToConformSparseClassData(UScriptStruct * SparseClassDataArchetypeStruct)
```

AST · строки 585–588

```
586 Пустое тело функции.
```

<a id="sym-1312919"></a>

## UAnimBlueprintGeneratedClass::ConformSparseClassData

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 590 · function

```
void UAnimBlueprintGeneratedClass::ConformSparseClassData(UObject * Object)
```

AST · строки 590–593

```
591 Пустое тело функции.
```

<a id="sym-1312920"></a>

## UAnimBlueprintGeneratedClass::PostLoadDefaultObject

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 596 · function

```
void UAnimBlueprintGeneratedClass::PostLoadDefaultObject(UObject * Object)
```

AST · строки 596–601

```
598 Вызывает Super::PostLoadDefaultObject(Object)
600 Вызывает OnPostLoadDefaults(Object)
```

<a id="sym-1312921"></a>

## UAnimBlueprintGeneratedClass::OnPostLoadDefaults

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 603 · function

```
void UAnimBlueprintGeneratedClass::OnPostLoadDefaults(UObject * Object)
```

AST · строки 603–625

```
606 Если (AnimBlueprintFunctions.IsEmpty())
608   Вызывает GenerateAnimationBlueprintFunctions()
611 Вызывает BuildConstantProperties()
613 Вызывает LinkFunctionsToDefaultObjectNodes(Object)
615 Вызывает Subsystems.Empty()
617 Вызывает ForEachSubsystem(Object, [this, Object](const FAnimSubsystemInstanceContext& InContext) { Subsystems.Add(&InContext.Subsystem); FAnimSubsystemPostLoadDefaultsContext Context(InContext, Object); const_cast<FAnimSubsystem&>(InContext.Subsystem).OnPostLoadDefaults(Context); return EAnimSubsystemEnumeration::Continue; })
```

<a id="sym-1312922"></a>

## UAnimBlueprintGeneratedClass::OnPostLoadDefaults::__anon8f41bf060302

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 618 · function

```
UAnimBlueprintGeneratedClass::OnPostLoadDefaults::__anon8f41bf060302(const FAnimSubsystemInstanceContext& InContext)
```

Лямбда AST · строки 618–624

```
617 Захват лямбды — [this, Object]
619 Вызывает Subsystems.Add(&InContext.Subsystem)
621 Объявляет — FAnimSubsystemPostLoadDefaultsContext Context(InContext, Object);
622 Вызывает const_cast<FAnimSubsystem&>(InContext.Subsystem).OnPostLoadDefaults(Context)
623 Возвращает EAnimSubsystemEnumeration::Continue
```

<a id="sym-1312923"></a>

## UAnimBlueprintGeneratedClass::PostLoad

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 627 · function

```
void UAnimBlueprintGeneratedClass::PostLoad()
```

AST · строки 627–640

```
629 Вызывает Super::PostLoad()
631 Вызывает BuildConstantProperties()
634 Вызывает ForEachSubsystem([this](const FAnimSubsystemContext& InContext) { FAnimSubsystemPostLoadContext Context(InContext, *this); const_cast<FAnimSubsystem&>(InContext.Subsystem).OnPostLoad(Context); return EAnimSubsystemEnumeration::Continue; })
```

<a id="sym-1312924"></a>

## UAnimBlueprintGeneratedClass::PostLoad::__anon8f41bf060402

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 635 · function

```
UAnimBlueprintGeneratedClass::PostLoad::__anon8f41bf060402(const FAnimSubsystemContext& InContext)
```

Лямбда AST · строки 635–639

```
634 Захват лямбды — [this]
636 Объявляет — FAnimSubsystemPostLoadContext Context(InContext, *this);
637 Вызывает const_cast<FAnimSubsystem&>(InContext.Subsystem).OnPostLoad(Context)
638 Возвращает EAnimSubsystemEnumeration::Continue
```

<a id="sym-1312925"></a>

## UAnimBlueprintGeneratedClass::GenerateAnimationBlueprintFunctions

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 642 · function

```
void UAnimBlueprintGeneratedClass::GenerateAnimationBlueprintFunctions()
```

AST · строки 642–726

```
644 Вызывает AnimBlueprintFunctions.Empty()
646 Объявляет — static const FName DefaultAnimGraphName("AnimGraph");
648 Цикл — for (TFieldIterator<UFunction> It(this); It; ++It)
650   Объявляет — bool bFoundOutput = false;
651   Ветка препроцессора — #if WITH_EDITOR
653     Объявляет — FText CategoryText = FObjectEditorUtils::GetCategoryText(*It);
654     Объявляет — FName Group = CategoryText.IsEmpty() ? NAME_None : FName(*CategoryText.ToString());
656   Объявляет — FStructProperty* OutputPoseNodeProperty = nullptr;
657   Объявляет — TArray<FName> InputPoseNames;
658   Объявляет — TArray<int32> InputPoseNodeIndices;
659   Объявляет — TArray<FStructProperty*> InputPoseNodeProperties;
660   Объявляет — TArray<FAnimBlueprintFunction::FInputPropertyData> InputPropertyData;
663   Цикл — for (TFieldIterator<FProperty> ItParam(*It); ItParam; ++ItParam)
665     Если (FStructProperty* StructProperty = CastField<FStructProperty>(*ItParam))
667       Если (StructProperty->Struct->IsChildOf(FPoseLink::StaticStruct()))
669         Если (StructProperty->GetPropertyFlags() & CPF_OutParm)
671           Если (!bFoundOutput)
673             Записывает в OutputPoseNodeProperty значение StructProperty
674             Записывает в bFoundOutput значение true
676           Иначе
679             Записывает в OutputPoseNodeProperty значение nullptr
682         Иначе
684           Вызывает InputPoseNames.Add(StructProperty->GetFName())
685           Вызывает InputPoseNodeIndices.Add(INDEX_NONE)
686           Вызывает InputPoseNodeProperties.Add(nullptr)
689       Иначе
691         Вызывает InputPropertyData.Add({ ItParam->GetFName(), *ItParam, nullptr })
694     Иначе
696       Вызывает InputPropertyData.Add({ ItParam->GetFName(), *ItParam, nullptr })
700   Если (OutputPoseNodeProperty)
703     Объявляет — FAnimBlueprintFunction* AnimBlueprintFunction = nullptr;
705     Объявляет — FName FunctionName = It->GetFName();
708     Если (FunctionName == DefaultAnimGraphName)
710       Записывает в AnimBlueprintFunction значение &AnimBlueprintFunctions.Insert_GetRef(FAnimBlueprintFunction(FunctionName), 0)
712     Иначе
714       Записывает в AnimBlueprintFunction значение &AnimBlueprintFunctions.Emplace_GetRef(FunctionName)
717     Ветка препроцессора — #if WITH_EDITOR
718       Записывает в AnimBlueprintFunction->Group значение Group
720     Вызывает AnimBlueprintFunction->InputPoseNames.Append(MoveTemp(InputPoseNames))
721     Вызывает AnimBlueprintFunction->InputPoseNodeIndices.Append(MoveTemp(InputPoseNodeIndices))
722     Вызывает AnimBlueprintFunction->InputPoseNodeProperties.Append(MoveTemp(InputPoseNodeProperties))
723     Вызывает AnimBlueprintFunction->InputPropertyData.Append(MoveTemp(InputPropertyData))
```

<a id="sym-1312926"></a>

## UAnimBlueprintGeneratedClass::InitializeAnimNodeData

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 728 · function

```
void UAnimBlueprintGeneratedClass::InitializeAnimNodeData(UObject * DefaultObject,bool bForce) const
```

AST · строки 728–755

```
730 Ветка препроцессора — #if WITH_EDITOR
732   Если (AnimNodeProperties.Num() != AnimNodeData.Num())
734     Завершает вызов без значения
739 Цикл — for(int32 AnimNodeIndex = 0; AnimNodeIndex < AnimNodeProperties.Num() && AnimNodeIndex < AnimNodeData.Num(); ++AnimNodeIndex)
741   Объявляет — FStructProperty* StructProperty = AnimNodeProperties[AnimNodeIndex];
743   Если (StructProperty->Struct->IsChildOf(FAnimNode_Base::StaticStruct()))
745     Объявляет — FAnimNode_Base* Node = StructProperty->ContainerPtrToValuePtr<FAnimNode_Base>(DefaultObject);
749     Если (bForce || Node->NodeData == nullptr || IAnimClassInterface::GetActualAnimClass(&Node->NodeData->GetAnimClassInterface()) != DefaultObject->GetClass())
751       Вызывает Node->SetNodeData(AnimNodeData[AnimNodeIndex])
```

<a id="sym-1312927"></a>

## UAnimBlueprintGeneratedClass::LinkFunctionsToDefaultObjectNodes

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 757 · function

```
void UAnimBlueprintGeneratedClass::LinkFunctionsToDefaultObjectNodes(UObject * DefaultObject)
```

AST · строки 757–871

```
759 Вызывает PreUpdateNodeProperties.Empty()
760 Вызывает DynamicResetNodeProperties.Empty()
761 Вызывает InitializationNodeProperties.Empty()
763 Ветка препроцессора — #if WITH_EDITORONLY_DATA
769   Если (!VerifyNodeDataLayout())
771     Завершает вызов без значения
777 Вызывает InitializeAnimNodeData(DefaultObject, false)
780 Цикл — for(int32 AnimNodeIndex = 0; AnimNodeIndex < AnimNodeProperties.Num(); ++AnimNodeIndex)
782   Объявляет — FStructProperty* StructProperty = AnimNodeProperties[AnimNodeIndex];
784   Если (StructProperty->Struct->IsChildOf(FAnimNode_Base::StaticStruct()))
786     Объявляет — FAnimNode_Base* Node = StructProperty->ContainerPtrToValuePtr<FAnimNode_Base>(DefaultObject);
788     Если (Node->NeedsDynamicReset())
790       Вызывает DynamicResetNodeProperties.Add(StructProperty)
793     Если (Node->HasPreUpdate())
795       Вызывает PreUpdateNodeProperties.Add(StructProperty)
798     Если (Node->NeedsOnInitializeAnimInstance())
800       Вызывает InitializationNodeProperties.Add(StructProperty)
804   Если (StructProperty->Struct->IsChildOf(FAnimNode_Root::StaticStruct()))
806     Объявляет — FAnimNode_Root* RootNode = StructProperty->ContainerPtrToValuePtr<FAnimNode_Root>(DefaultObject);
807     Объявляет — const FName RootNodeName = RootNode->GetName();
808     Если (FAnimBlueprintFunction* FoundFunction = AnimBlueprintFunctions.FindByPredicate([RootNodeName](const FAnimBlueprintFunction& InFunction){ return InFunction.Name == RootNodeName; }))
810       Записывает в FoundFunction->Group значение RootNode->GetGroup()
811       Записывает в FoundFunction->OutputPoseNodeIndex значение AnimNodeIndex
812       Записывает в FoundFunction->OutputPoseNodeProperty значение StructProperty
815   Иначе
815     Если (StructProperty->Struct->IsChildOf(FAnimNode_LinkedInputPose::StaticStruct()))
817       Объявляет — FAnimNode_LinkedInputPose* LinkedInputPoseNode = StructProperty->ContainerPtrToValuePtr<FAnimNode_LinkedInputPose>(DefaultObject);
818       Если (FAnimBlueprintFunction* FoundFunction = AnimBlueprintFunctions.FindByPredicate([LinkedInputPoseNode](const FAnimBlueprintFunction& InFunction){ return InFunction.Name == LinkedInputPoseNode->Graph; }))
820         Цикл — for(int32 InputIndex = 0; InputIndex < FoundFunction->InputPoseNames.Num(); ++InputIndex)
822           Если (FoundFunction->InputPoseNames[InputIndex] == LinkedInputPoseNode->Name)
824             Записывает в FoundFunction->InputPoseNodeIndices[InputIndex] значение AnimNodeIndex
825             Записывает в FoundFunction->InputPoseNodeProperties[InputIndex] значение StructProperty
829         Цикл — for(int32 InputPropertyIndex = 0; InputPropertyIndex < FoundFunction->InputPropertyData.Num(); ++InputPropertyIndex)
831           Записывает в FoundFunction->InputPropertyData[InputPropertyIndex].ClassProperty значение FindPropertyByName(FoundFunction->InputPropertyData[InputPropertyIndex].Name)
838 Перебор — for(FAnimBlueprintFunction& AnimBlueprintFunction : AnimBlueprintFunctions)
840   Если (AnimBlueprintFunction.OutputPoseNodeProperty)
842     Объявляет — FAnimNode_Root* RootNode = AnimBlueprintFunction.OutputPoseNodeProperty->ContainerPtrToValuePtr<FAnimNode_Root>(DefaultObject);
843     Если (RootNode->Result.LinkID != INDEX_NONE)
845       Записывает в AnimBlueprintFunction.bImplemented значение true
850 Ветка препроцессора — #if DO_CHECK
851   Если (!(GetClassFlags() | CLASS_Transient))
854     Перебор — for(const FAnimBlueprintFunction& AnimBlueprintFunction : AnimBlueprintFunctions)
856       Вызывает check(AnimBlueprintFunction.Name != NAME_None)
857       Вызывает check(AnimBlueprintFunction.OutputPoseNodeIndex != INDEX_NONE)
858       Вызывает check(AnimBlueprintFunction.OutputPoseNodeProperty != nullptr)
859       Вызывает check(AnimBlueprintFunction.InputPoseNames.Num() == AnimBlueprintFunction.InputPoseNodeIndices.Num())
860       Вызывает check(AnimBlueprintFunction.InputPoseNames.Num() == AnimBlueprintFunction.InputPoseNodeProperties.Num())
862       Цикл — for(int32 InputIndex = 0; InputIndex < AnimBlueprintFunction.InputPoseNames.Num(); ++InputIndex)
864         Вызывает check(AnimBlueprintFunction.InputPoseNames[InputIndex] != NAME_None)
865         Вызывает check(AnimBlueprintFunction.InputPoseNodeIndices[InputIndex] != INDEX_NONE)
866         Вызывает check(AnimBlueprintFunction.InputPoseNodeProperties[InputIndex] != nullptr)
```

<a id="sym-1312928"></a>

## UAnimBlueprintGeneratedClass::LinkFunctionsToDefaultObjectNodes::__anon8f41bf060502

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 808 · function

```
UAnimBlueprintGeneratedClass::LinkFunctionsToDefaultObjectNodes::__anon8f41bf060502(const FAnimBlueprintFunction& InFunction)
```

Лямбда AST · строки 808–808

```
808 Захват лямбды — [RootNodeName]
808 Возвращает InFunction.Name == RootNodeName
```

<a id="sym-1312929"></a>

## UAnimBlueprintGeneratedClass::LinkFunctionsToDefaultObjectNodes::__anon8f41bf060602

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 818 · function

```
UAnimBlueprintGeneratedClass::LinkFunctionsToDefaultObjectNodes::__anon8f41bf060602(const FAnimBlueprintFunction& InFunction)
```

Лямбда AST · строки 818–818

```
818 Захват лямбды — [LinkedInputPoseNode]
818 Возвращает InFunction.Name == LinkedInputPoseNode->Graph
```

<a id="sym-1312930"></a>

## UAnimBlueprintGeneratedClass::GetNodePropertyIndexFromGuid

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 875 · function

```
const int32 * UAnimBlueprintGeneratedClass::GetNodePropertyIndexFromGuid(FGuid Guid,EPropertySearchMode::Type SearchMode)
```

AST · строки 875–901

```
877 Если (SearchMode == EPropertySearchMode::OnlyThis)
879   Возвращает AnimBlueprintDebugData.NodeGuidToIndexMap.Find(Guid)
881 Иначе
883   Объявляет — TArray<const UBlueprintGeneratedClass*> BlueprintHierarchy;
884   Вызывает GetGeneratedClassesHierarchy(this, BlueprintHierarchy)
886   Перебор — for (const UBlueprintGeneratedClass* Blueprint : BlueprintHierarchy)
888     Если (const UAnimBlueprintGeneratedClass* AnimBlueprintClass = Cast<UAnimBlueprintGeneratedClass>(Blueprint))
890       Объявляет — const int32* NodeIndex = AnimBlueprintClass->AnimBlueprintDebugData.NodeGuidToIndexMap.Find(Guid);
892       Если (NodeIndex)
894         Возвращает NodeIndex
900 Возвращает NULL
```

<a id="sym-1312931"></a>

## UAnimBlueprintGeneratedClass::GetNodeIndexFromGuid

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 903 · function

```
int32 UAnimBlueprintGeneratedClass::GetNodeIndexFromGuid(FGuid Guid,EPropertySearchMode::Type SearchMode)
```

AST · строки 903–911

```
905 Если (const int32* IndexPtr = GetNodePropertyIndexFromGuid(Guid, SearchMode))
907   Возвращает AnimNodeProperties.Num() - 1 - *IndexPtr
910 Возвращает INDEX_NONE
```

<a id="sym-1312932"></a>

## UAnimBlueprintGeneratedClass::GetVisualNodeFromNodePropertyIndex

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 913 · function

```
const UEdGraphNode * UAnimBlueprintGeneratedClass::GetVisualNodeFromNodePropertyIndex(int32 PropertyIndex,EPropertySearchMode::Type SearchMode) const
```

AST · строки 913–940

```
915 Объявляет — const int32 ReversedPropertyIndex = AnimNodeProperties.Num() - PropertyIndex - 1;
916 Если (SearchMode == EPropertySearchMode::OnlyThis)
918   Объявляет — const TWeakObjectPtr<const UEdGraphNode>* Node = AnimBlueprintDebugData.NodePropertyIndexToNodeMap.Find(ReversedPropertyIndex);
919   Возвращает Node ? Node->Get() : nullptr
921 Иначе
923   Объявляет — TArray<const UBlueprintGeneratedClass*> BlueprintHierarchy;
924   Вызывает GetGeneratedClassesHierarchy(this, BlueprintHierarchy)
926   Перебор — for (const UBlueprintGeneratedClass* Blueprint : BlueprintHierarchy)
928     Если (const UAnimBlueprintGeneratedClass* AnimBlueprintClass = Cast<UAnimBlueprintGeneratedClass>(Blueprint))
930       Объявляет — const TWeakObjectPtr<const UEdGraphNode>* Node = AnimBlueprintClass->AnimBlueprintDebugData.NodePropertyIndexToNodeMap.Find(ReversedPropertyIndex);
931       Если (Node)
933         Возвращает Node->Get()
939 Возвращает nullptr
```

<a id="sym-1312933"></a>

## UAnimBlueprintGeneratedClass::BuildConstantProperties

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 944 · function

```
void UAnimBlueprintGeneratedClass::BuildConstantProperties()
```

AST · строки 944–974

```
946 Вызывает ConstantProperties.Empty()
947 Вызывает ConstantSubsystemProperties.Empty()
949 Если (UScriptStruct* ConstantsStruct = GetSparseClassDataStruct())
952   Вызывает GetOrCreateSparseClassData()
955   Цикл — for (TFieldIterator<FProperty> It(ConstantsStruct); It; ++It)
957     Если (FStructProperty* StructProp = CastField<FStructProperty>(*It))
959       Если (StructProp->Struct->IsChildOf(FAnimSubsystem::StaticStruct()))
961         Вызывает ConstantSubsystemProperties.Add(StructProp)
964       Иначе
964         Если (StructProp->Struct == FAnimNodeFunctionRef::StaticStruct())
966           Объявляет — FAnimNodeFunctionRef& AnimNodeFunction = *StructProp->ContainerPtrToValuePtr<FAnimNodeFunctionRef>(SparseClassData);
967           Вызывает AnimNodeFunction.Initialize(this)
971     Вызывает ConstantProperties.Add(*It)
```

<a id="sym-1312934"></a>

## UAnimBlueprintGeneratedClass::GetAnimNodePropertyIndex

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 976 · function

```
int32 UAnimBlueprintGeneratedClass::GetAnimNodePropertyIndex(const UScriptStruct * InNodeType,FName InPropertyName) const
```

AST · строки 976–985

```
978 Объявляет — const FAnimNodeStructData* ScriptStructDataPtr = NodeTypeMap.Find(InNodeType);
979 Если (ScriptStructDataPtr != nullptr)
981   Возвращает ScriptStructDataPtr->GetPropertyIndex(InPropertyName)
984 Возвращает INDEX_NONE
```

<a id="sym-1312935"></a>

## UAnimBlueprintGeneratedClass::GetAnimNodePropertyCount

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 987 · function

```
int32 UAnimBlueprintGeneratedClass::GetAnimNodePropertyCount(const UScriptStruct * InNodeType) const
```

AST · строки 987–996

```
989 Объявляет — const FAnimNodeStructData* ScriptStructDataPtr = NodeTypeMap.Find(InNodeType);
990 Если (ScriptStructDataPtr != nullptr)
992   Возвращает ScriptStructDataPtr->GetNumProperties()
995 Возвращает 0
```

<a id="sym-1312936"></a>

## UAnimBlueprintGeneratedClass::GetConstantsStructName

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 998 · function

```
FName UAnimBlueprintGeneratedClass::GetConstantsStructName()
```

AST · строки 998–1002

```
1000 Объявляет — static const FName Name("AnimBlueprintGeneratedConstantData");
1001 Возвращает Name
```

<a id="sym-1312937"></a>

## UAnimBlueprintGeneratedClass::GetMutablesStructName

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 1004 · function

```
FName UAnimBlueprintGeneratedClass::GetMutablesStructName()
```

AST · строки 1004–1008

```
1006 Объявляет — static const FName Name("AnimBlueprintGeneratedMutableData");
1007 Возвращает Name
```

<a id="sym-1312938"></a>

## UAnimBlueprintGeneratedClass::VerifyNodeDataLayout

Source/Runtime/Engine/Private/Animation/AnimBlueprintGeneratedClass.cpp, строка 1011 · function

```
bool UAnimBlueprintGeneratedClass::VerifyNodeDataLayout()
```

AST · строки 1011–1028

```
1014 Перебор — for(const auto& NodeTypePair : NodeTypeMap)
1016   Объявляет — FAnimNodeStructData CurrentData(NodeTypePair.Key);
1017   Объявляет — const FAnimNodeStructData& CompiledInData = NodeTypePair.Value;
1019   Если (!CurrentData.DoesLayoutMatch(CompiledInData))
1021     Записывает в bDataLayoutValid значение false
1022     Возвращает false
1026 Записывает в bDataLayoutValid значение true
1027 Возвращает true
```

<a id="sym-1312939"></a>

## UAnimBoneCompressionCodec::UAnimBoneCompressionCodec

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionCodec.cpp, строка 11 · function

```
UAnimBoneCompressionCodec::UAnimBoneCompressionCodec(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer) , Description(TEXT("None"))
14 Пустое тело функции.
```

<a id="sym-1312940"></a>

## UAnimBoneCompressionCodec::EstimateCompressionMemoryUsage

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionCodec.cpp, строка 18 · function

```
int64 UAnimBoneCompressionCodec::EstimateCompressionMemoryUsage(const UAnimSequence & AnimSequence) const
```

AST · строки 18–26

```
20 Ветка препроцессора — #if WITH_EDITOR
22   Возвращает 2 * int64(AnimSequence.GetApproxBoneRawSize())
23   Ветка препроцессора — #else
24     Возвращает -1
```

<a id="sym-1312941"></a>

## UAnimBoneCompressionCodec::GetCodec

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionCodec.cpp, строка 29 · function

```
UAnimBoneCompressionCodec * UAnimBoneCompressionCodec::GetCodec(const FString & DDCHandle)
```

AST · строки 29–33

```
31 Объявляет — const FString ThisHandle = GetCodecDDCHandle();
32 Возвращает ThisHandle == DDCHandle ? this : nullptr
```

<a id="sym-1312942"></a>

## UAnimBoneCompressionCodec::GetCodecDDCHandle

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionCodec.cpp, строка 35 · function

```
FString UAnimBoneCompressionCodec::GetCodecDDCHandle() const
```

AST · строки 35–60

```
44 Объявляет — FString Handle;
45 Вызывает Handle.Reserve(128)
47 Вызывает GetFName().AppendString(Handle)
49 Объявляет — const UObject* Obj = GetOuter();
50 Цикл с условием — while (Obj != nullptr && !Obj->IsA<UAnimBoneCompressionSettings>())
52   Обновляет Handle операцией += с TEXT(".")
54   Вызывает Obj->GetFName().AppendString(Handle)
56   Записывает в Obj значение Obj->GetOuter()
59 Возвращает Handle
```

<a id="sym-1312943"></a>

## UAnimBoneCompressionCodec::PopulateDDCKey

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionCodec.cpp, строка 63 · function

```
void UAnimBoneCompressionCodec::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-1312944"></a>

## UAnimBoneCompressionCodec::DecompressPose

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionCodec.cpp, строка 71 · function

```
void UAnimBoneCompressionCodec::DecompressPose(FAnimSequenceDecompressionContext & DecompContext,const UE::Anim::FAnimPoseDecompressionData & DecompressionData) const
```

AST с фрагментами · строки 71–112

```
73 Объявляет — const int32 NumTransforms = DecompressionData.GetOutAtomRotations().Num();
75 Объявляет — FMemMark Mark(FMemStack::Get());
77 Объявляет — TArray<FTransform, TMemStackAllocator<>> OutAtoms;
78 Вызывает OutAtoms.SetNum(NumTransforms)
81 Вызывает check(DecompressionData.GetOutAtomRotations().Num() == DecompressionData.GetOutAtomTranslations().Num() && DecompressionData.GetOutAtomRotations().Num() == DecompressionData.GetOutAtomScales3D().Num())
84 Вызывает ITERATE_NON_OVERLAPPING_ARRAYS_START(FQuat, DecompressionData.GetOutAtomRotations(), FTransform, OutAtoms, NumTransforms) ItSecond->SetRotation(*ItFirst)
86 Вызывает ITERATE_NON_OVERLAPPING_ARRAYS_END()
88 Вызывает ITERATE_NON_OVERLAPPING_ARRAYS_START(FVector, DecompressionData.GetOutAtomTranslations(), FTransform, OutAtoms, NumTransforms) ItSecond->SetTranslation(*ItFirst)
90 Вызывает ITERATE_NON_OVERLAPPING_ARRAYS_END()
92 Вызывает ITERATE_NON_OVERLAPPING_ARRAYS_START(FVector, DecompressionData.GetOutAtomScales3D(), FTransform, OutAtoms, NumTransforms) ItSecond->SetScale3D(*ItFirst)
94 Вызывает ITERATE_NON_OVERLAPPING_ARRAYS_END()
97 Объявляет — TArrayView<FTransform> OutAtomsView = OutAtoms;
98 Вызывает DecompressPose(DecompContext, DecompressionData.GetRotationPairs(), DecompressionData.GetTranslationPairs(), DecompressionData.GetScalePairs(), OutAtomsView)
101 Операция — ITERATE_NON_OVERLAPPING_ARRAYS_START(FTransform, OutAtoms, FQuat, DecompressionData.GetOutAtomRotations(), NumTransforms) *ItSecond = ItFirst->GetRotation()
103 Вызывает ITERATE_NON_OVERLAPPING_ARRAYS_END()
105 Операция — ITERATE_NON_OVERLAPPING_ARRAYS_START(FTransform, OutAtoms, FVector, DecompressionData.GetOutAtomTranslations(), NumTransforms) *ItSecond = ItFirst->GetTranslation()
107 Вызывает ITERATE_NON_OVERLAPPING_ARRAYS_END()
109 Операция — ITERATE_NON_OVERLAPPING_ARRAYS_START(FTransform, OutAtoms, FVector, DecompressionData.GetOutAtomScales3D(), NumTransforms) *ItSecond = ItFirst->GetScale3D()
111 Вызывает ITERATE_NON_OVERLAPPING_ARRAYS_END()
```

<a id="sym-1312945"></a>

## UAnimBoneCompressionSettings::UAnimBoneCompressionSettings

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionSettings.cpp, строка 17 · function

```
UAnimBoneCompressionSettings::UAnimBoneCompressionSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–26

```
18 Инициализирует — : Super(ObjectInitializer)
20 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21   Записывает в ErrorThreshold значение 0.1f
23   Объявляет — UAnimationSettings* AnimSetting = UAnimationSettings::Get();
24   Записывает в bForceBelowThreshold значение AnimSetting->bForceBelowThreshold
```

<a id="sym-1312946"></a>

## UAnimBoneCompressionSettings::GetCodec

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionSettings.cpp, строка 28 · function

```
UAnimBoneCompressionCodec * UAnimBoneCompressionSettings::GetCodec(const FString & DDCHandle)
```

AST · строки 28–47

```
30 Объявляет — UE::TSharedLock<UE::FSharedMutex> ReadLock(CodecsLock);
32 Объявляет — UAnimBoneCompressionCodec* CodecMatch = nullptr;
33 Перебор — for (UAnimBoneCompressionCodec* Codec : Codecs)
35   Если (Codec != nullptr)
37     Записывает в CodecMatch значение Codec->GetCodec(DDCHandle)
39     Если (CodecMatch != nullptr)
41       Выходит из ближайшего цикла или switch — break;
46 Возвращает CodecMatch
```

<a id="sym-1312947"></a>

## UAnimBoneCompressionSettings::PostLoadSubobjects

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionSettings.cpp, строка 49 · function

```
void UAnimBoneCompressionSettings::PostLoadSubobjects(FObjectInstancingGraph * OuterInstanceGraph)
```

AST · строки 49–55

```
53 Объявляет — UE::TUniqueLock<UE::FSharedMutex> WriteLock(CodecsLock);
54 Вызывает Super::PostLoadSubobjects(OuterInstanceGraph)
```

<a id="sym-1312948"></a>

## UAnimBoneCompressionSettings::GetPreloadDependencies

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionSettings.cpp, строка 58 · function

```
void UAnimBoneCompressionSettings::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 58–69

```
60 Вызывает Super::GetPreloadDependencies(OutDeps)
62 Перебор — for (UAnimBoneCompressionCodec* Codec : Codecs)
64   Если (Codec != nullptr)
66     Вызывает OutDeps.Add(Codec)
```

<a id="sym-1312949"></a>

## UAnimBoneCompressionSettings::AreSettingsValid

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionSettings.cpp, строка 71 · function

```
bool UAnimBoneCompressionSettings::AreSettingsValid() const
```

AST · строки 71–90

```
73 Объявляет — int32 NumValidCodecs = 0;
75 Перебор — for (const UAnimBoneCompressionCodec* Codec : Codecs)
77   Если (Codec != nullptr)
80     Если (!Codec->IsCodecValid())
82       Возвращает false
85     Операция — NumValidCodecs++
89 Возвращает NumValidCodecs != 0
```

<a id="sym-1312950"></a>

## UAnimBoneCompressionSettings::IsHighFidelity

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionSettings.cpp, строка 92 · function

```
bool UAnimBoneCompressionSettings::IsHighFidelity(const FCompressibleAnimData & CompressibleAnimData) const
```

AST · строки 92–104

```
94 Перебор — for (const UAnimBoneCompressionCodec* Codec : Codecs)
96   Если (Codec != nullptr && Codec->IsHighFidelity(CompressibleAnimData))
99     Возвращает true
103 Возвращает false
```

<a id="sym-1312951"></a>

## FAnimBoneCompressionContext::FAnimBoneCompressionContext

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionSettings.cpp, строка 118 · function

```
FAnimBoneCompressionContext::FAnimBoneCompressionContext(const FCompressibleAnimData & AnimSeq_,UAnimBoneCompressionCodec * Codec_)
```

AST · строки 118–123

```
119 Инициализирует — : AnimSeq(AnimSeq_) , Codec(Codec_) , Result() , bSuccess(false)
123 Пустое тело функции.
```

<a id="sym-1312952"></a>

## FAnimBoneCompressionContext::GetCompressedSize

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionSettings.cpp, строка 125 · function

```
int32 FAnimBoneCompressionContext::GetCompressedSize() const
```

AST · строки 125–125

```
125 Возвращает Result.AnimData != nullptr ? Result.AnimData->GetApproxCompressedSize() : 0
```

<a id="sym-1312953"></a>

## CompressAnimSequenceImpl

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionSettings.cpp, строка 128 · function

```
void CompressAnimSequenceImpl(FAnimBoneCompressionContext & Context)
```

AST · строки 128–136

```
130 Записывает в Context.bSuccess значение Context.Codec->Compress(Context.AnimSeq, Context.Result)
132 Если (Context.bSuccess && !Context.AnimSeq.IsCancelled())
134   Вызывает FAnimationUtils::ComputeCompressionError(Context.AnimSeq, Context.Result, Context.Result.AnimData->BoneCompressionErrorStats)
```

<a id="sym-1312954"></a>

## UAnimBoneCompressionSettings::Compress

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionSettings.cpp, строка 138 · function

```
bool UAnimBoneCompressionSettings::Compress(const FCompressibleAnimData & AnimSeq,FCompressibleAnimDataResult & OutCompressedData) const
```

AST · строки 138–298

```
140 Если (!AreSettingsValid())
142   Возвращает false
145 Если (AnimSeq.RawAnimationData.Num() == 0)
149   Возвращает true
152 Ветка препроцессора — #if DEBUG_DUMP_ANIM_COMPRESSION_STATS
153   Объявляет — const double CompressionStartTime = FPlatformTime::Seconds();
156 Объявляет — TArray<FAnimBoneCompressionContext*> ContextList;
158 Перебор — for (UAnimBoneCompressionCodec* Codec : Codecs)
160   Если (Codec == nullptr)
162     Переходит к следующей итерации — continue;
165   Объявляет — FAnimBoneCompressionContext* Context = new FAnimBoneCompressionContext(AnimSeq, Codec);
166   Вызывает ContextList.Add(Context)
169 Вызывает ParallelForTemplate(ContextList.Num(), [&ContextList](int32 TaskIndex) { CompressAnimSequenceImpl(*ContextList[TaskIndex]); }, EParallelForFlags::Unbalanced)
174 Объявляет — const int32 NumContextes = ContextList.Num();
175 Если (NumContextes == 0)
177   Возвращает false
180 Объявляет — FAnimBoneCompressionContext* BestContext = nullptr;
181 Объявляет — int32 ComparisonLoopStart = 0;
183 Цикл — for (int32 ContextIndex = 0; ContextIndex < NumContextes; ++ContextIndex)
185   Объявляет — FAnimBoneCompressionContext* Context = ContextList[ContextIndex];
187   Если (Context->bSuccess)
189     Записывает в BestContext значение Context
190     Записывает в ComparisonLoopStart значение ContextIndex + 1
191     Выходит из ближайшего цикла или switch — break;
195 Если (BestContext)
197   Объявляет — const int32 RawSize = AnimSeq.GetApproxRawSize();
200   Объявляет — int32 BestSize = BestContext->GetCompressedSize();
202   Объявляет — AnimationErrorStats BestErrorStats = BestContext->Result.AnimData->BoneCompressionErrorStats;
204   Объявляет — const float ErrorThresholdToUse = ErrorThreshold / AnimSeq.ErrorThresholdScale;
206   Цикл — for (int32 ContextIndex = ComparisonLoopStart; ContextIndex < NumContextes; ++ContextIndex)
208     Объявляет — FAnimBoneCompressionContext* Context = ContextList[ContextIndex];
210     Если (!Context->bSuccess)
213       Переходит к следующей итерации — continue;
216     Объявляет — const FAnimationErrorStats& ErrorStats = Context->Result.AnimData->BoneCompressionErrorStats;
217     Объявляет — const int32 CurrentSize = Context->GetCompressedSize();
218     Объявляет — const int32 MemorySavingsFromPrevious = BestSize - CurrentSize;
220     Объявляет — const bool bLowersError = ErrorStats.MaxError < BestErrorStats.MaxError;
221     Объявляет — const bool bErrorUnderThreshold = ErrorStats.MaxError <= ErrorThresholdToUse;
224     Объявляет — const bool bReducesErrorBelowThreshold = bLowersError && (BestErrorStats.MaxError > ErrorThresholdToUse) && bForceBelowThreshold;
226     Объявляет — bool bKeepNewCompressionMethod = bReducesErrorBelowThreshold;
229     Объявляет — const bool bHasAcceptableErrorAndSavesSpace = bErrorUnderThreshold && (MemorySavingsFromPrevious > 0);
230     Обновляет bKeepNewCompressionMethod операцией |= с bHasAcceptableErrorAndSavesSpace
233     Объявляет — const bool bLowersErrorAndSavesSameOrBetter = bErrorUnderThreshold && bLowersError && (MemorySavingsFromPrevious >= 0);
234     Обновляет bKeepNewCompressionMethod операцией |= с bLowersErrorAndSavesSameOrBetter
236     Если (bKeepNewCompressionMethod)
238       Записывает в BestContext значение Context
239       Записывает в BestSize значение Context->GetCompressedSize()
240       Записывает в BestErrorStats значение ErrorStats
243     Объявляет — const int32 MemorySavingsFromOriginal = RawSize - CurrentSize;
244     Объявляет — const FString CodecLabel = Context->Codec->Description.Len() == 0 ? Context->Codec->GetName() : Context->Codec->Description;
245     Вызывает UE_LOGF(LogAnimationCompression, Verbose, "- %ls - bytes saved(%i) from previous(%i) MaxError(%.2f) bLowersError(%d) %ls", *CodecLabel, MemorySavingsFromOriginal, MemorySavingsFromPrevious, ErrorStats.MaxError, bLowersError, bKeepNewCompressionMethod ? TEXT("(**Best so far**)") : TEXT(""))
248     Вызывает UE_LOGF(LogAnimationCompression, Verbose, "    bReducesErrorBelowThreshold(%d) bHasAcceptableErrorAndSavesSpace(%d) bLowersErrorAndSavesSameOrBetter(%d)", bReducesErrorBelowThreshold, bHasAcceptableErrorAndSavesSpace, bLowersErrorAndSavesSameOrBetter)
251     Вызывает UE_LOGF(LogAnimationCompression, Verbose, "    WinningCompressorError(%f) Settings ErrorThreshold(%f) ErrorThresholdToUse(%f) bForceBelowThreshold(%d) bErrorUnderThreshold(%d)", BestErrorStats.MaxError, ErrorThreshold, ErrorThresholdToUse, bForceBelowThreshold, bErrorUnderThreshold)
256 Объявляет — const bool Success = BestContext != nullptr;
258 Если (Success)
261   Записывает в OutCompressedData значение MoveTemp(BestContext->Result)
265 Перебор — for (FAnimBoneCompressionContext* Context : ContextList)
267   Операция — delete Context
270 Вызывает ContextList.Reset()
272 Ветка препроцессора — #if DEBUG_DUMP_ANIM_COMPRESSION_STATS
273   Объявляет — const double CompressionEndTime = FPlatformTime::Seconds();
274   Объявляет — const double CompressionElapsedTime = CompressionEndTime - CompressionStartTime;
276   Объявляет — static double TotalCompressionTimeSecs = 0.0;
277   Обновляет TotalCompressionTimeSecs операцией += с CompressionElapsedTime
279   Объявляет — static int32 TotalCompressedSize = 0;
280   Обновляет TotalCompressedSize операцией += с OutCompressedData.AnimData->GetApproxCompressedSize()
282   Объявляет — static int32 TotalNumSequencesCompressed = 0;
283   Операция — TotalNumSequencesCompressed++
285   Если (Success)
287     Вызывает UE_LOGF(LogAnimationCompression, Warning, "Compression took %f seconds (total: %f seconds) (error: %f cm)", CompressionElapsedTime, TotalCompressionTimeSecs, OutCompressedData.AnimData->BoneCompressionErrorStats.MaxError)
288     Вызывает UE_LOGF(LogAnimationCompression, Warning, "Compression used codec '%ls' (%.2f MB for %d sequences)", *OutCompressedData.Codec->Description, double(TotalCompressedSize) / (1024.0 * 1024.0), TotalNumSequencesCompressed)
290   Иначе
292     Вызывает UE_LOGF(LogAnimationCompression, Warning, "Compression took %f seconds (total: %f seconds)", CompressionElapsedTime, TotalCompressionTimeSecs)
293     Вызывает UE_LOGF(LogAnimationCompression, Warning, "Compression failed")
297 Возвращает Success
```

<a id="sym-1312955"></a>

## UAnimBoneCompressionSettings::Compress::__anonad253e330102

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionSettings.cpp, строка 170 · function

```
UAnimBoneCompressionSettings::Compress::__anonad253e330102(int32 TaskIndex)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [&ContextList]
171 Вызывает CompressAnimSequenceImpl(*ContextList[TaskIndex])
```

<a id="sym-1312956"></a>

## UAnimBoneCompressionSettings::PopulateDDCKey

Source/Runtime/Engine/Private/Animation/AnimBoneCompressionSettings.cpp, строка 300 · function

```
void UAnimBoneCompressionSettings::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

AST · строки 300–320

```
302 Операция — Ar << ErrorThreshold
303 Операция — Ar << bForceBelowThreshold
305 Объявляет — int32 NumValidCodecs = 0;
306 Перебор — for (UAnimBoneCompressionCodec* Codec : Codecs)
308   Если (Codec != nullptr)
310     Вызывает Codec->PopulateDDCKey(KeyArgs, Ar)
311     Операция — NumValidCodecs++
315 Если (NumValidCodecs == 0)
317   Объявляет — static FString NoCodecString("<Missing Codec>");
318   Операция — Ar << NoCodecString
```

<a id="sym-1312957"></a>

## IAnimClassInterface::GetRootClass

Source/Runtime/Engine/Private/Animation/AnimClassInterface.cpp, строка 8 · function

```
const IAnimClassInterface * IAnimClassInterface::GetRootClass() const
```

AST · строки 8–27

```
10 Объявляет — auto GetSuperClassInterface = [](const IAnimClassInterface* InClass) -> const IAnimClassInterface* { if(const UClass* ActualClass = GetActualAnimClass(InClass)) { return GetFromClass(ActualClass->GetSuperClass()); } return nullptr; };
20 Объявляет — const IAnimClassInterface* RootClass = this;
21 Цикл с условием — while(const IAnimClassInterface* NextClass = GetSuperClassInterface(RootClass))
23   Записывает в RootClass значение NextClass
26 Возвращает RootClass
```

<a id="sym-1312958"></a>

## IAnimClassInterface::GetRootClass::__anon79e0c7330102

Source/Runtime/Engine/Private/Animation/AnimClassInterface.cpp, строка 11 · function

```
const IAnimClassInterface * IAnimClassInterface::GetRootClass::__anon79e0c7330102(const IAnimClassInterface* InClass)
```

Лямбда AST · строки 11–18

```
10 Захват лямбды — []
12 Если (const UClass* ActualClass = GetActualAnimClass(InClass))
14   Возвращает GetFromClass(ActualClass->GetSuperClass())
17 Возвращает nullptr
```

<a id="sym-1312959"></a>

## IAnimClassInterface::GetFromClass

Source/Runtime/Engine/Private/Animation/AnimClassInterface.cpp, строка 29 · function

```
IAnimClassInterface * IAnimClassInterface::GetFromClass(UClass * InClass)
```

AST · строки 29–37

```
31 Если (auto AnimClassInterface = Cast<IAnimClassInterface>(InClass))
33   Возвращает AnimClassInterface
36 Возвращает nullptr
```

<a id="sym-1312960"></a>

## IAnimClassInterface::GetFromClass

Source/Runtime/Engine/Private/Animation/AnimClassInterface.cpp, строка 39 · function

```
const IAnimClassInterface * IAnimClassInterface::GetFromClass(const UClass * InClass)
```

AST · строки 39–47

```
41 Если (auto AnimClassInterface = Cast<const IAnimClassInterface>(InClass))
43   Возвращает AnimClassInterface
46 Возвращает nullptr
```

<a id="sym-1312961"></a>

## IAnimClassInterface::GetActualAnimClass

Source/Runtime/Engine/Private/Animation/AnimClassInterface.cpp, строка 49 · function

```
UClass * IAnimClassInterface::GetActualAnimClass(IAnimClassInterface * AnimClassInterface)
```

AST · строки 49–60

```
51 Если (UClass* ActualAnimClass = Cast<UClass>(AnimClassInterface))
53   Возвращает ActualAnimClass
55 Если (UObject* AsObject = Cast<UObject>(AnimClassInterface))
57   Возвращает Cast<UClass>(AsObject->GetOuter())
59 Возвращает nullptr
```

<a id="sym-1312962"></a>

## IAnimClassInterface::GetActualAnimClass

Source/Runtime/Engine/Private/Animation/AnimClassInterface.cpp, строка 62 · function

```
const UClass * IAnimClassInterface::GetActualAnimClass(const IAnimClassInterface * AnimClassInterface)
```

AST · строки 62–73

```
64 Если (const UClass* ActualAnimClass = Cast<const UClass>(AnimClassInterface))
66   Возвращает ActualAnimClass
68 Если (const UObject* AsObject = Cast<const UObject>(AnimClassInterface))
70   Возвращает Cast<const UClass>(AsObject->GetOuter())
72 Возвращает nullptr
```

<a id="sym-1312963"></a>

## IAnimClassInterface::FindAnimBlueprintFunction

Source/Runtime/Engine/Private/Animation/AnimClassInterface.cpp, строка 75 · function

```
const FAnimBlueprintFunction * IAnimClassInterface::FindAnimBlueprintFunction(IAnimClassInterface * AnimClassInterface,const FName & InFunctionName)
```

AST · строки 75–86

```
77 Перебор — for(const FAnimBlueprintFunction& Function : AnimClassInterface->GetAnimBlueprintFunctions())
79   Если (Function.Name == InFunctionName)
81     Возвращает &Function
85 Возвращает nullptr
```

<a id="sym-1312964"></a>

## IAnimClassInterface::IsAnimBlueprintFunction

Source/Runtime/Engine/Private/Animation/AnimClassInterface.cpp, строка 88 · function

```
bool IAnimClassInterface::IsAnimBlueprintFunction(IAnimClassInterface * InAnimClassInterface,const UFunction * InFunction)
```

AST · строки 88–101

```
90 Если (InFunction->GetOuterUClass() == GetActualAnimClass(InAnimClassInterface))
92   Перебор — for(const FAnimBlueprintFunction& Function : InAnimClassInterface->GetAnimBlueprintFunctions())
94     Если (Function.Name == InFunction->GetFName())
96       Возвращает true
100 Возвращает false
```

<a id="sym-1312965"></a>

## ValuePtrToContainerUObjectPtr

Source/Runtime/Engine/Private/Animation/AnimClassInterface.cpp, строка 105 · function

```
const UObject * ValuePtrToContainerUObjectPtr(FProperty * Property,const void * ValuePtr,int32 ArrayIndex)
```

AST · строки 105–124

```
107 Вызывает check(ArrayIndex < Property->ArrayDim)
108 Вызывает check(ValuePtr)
110 Объявляет — const uint8* ContainerPtr = (const uint8*)ValuePtr - (Property->GetOffset_ForInternal() + Property->GetElementSize() * ArrayIndex);
112 Вызывает check(((const UObject*)ContainerPtr)->IsValidLowLevel())
113 Вызывает check(((const UObject*)ContainerPtr)->GetClass() != NULL)
114 Вызывает check(Property->GetOwner<UClass>())
117 Вызывает checkf(((const UObject*)ContainerPtr)->IsA(Property->GetOwner<UClass>()), TEXT("'%s' is of class '%s' however property '%s' belongs to class '%s'") , *((const UObject*)ContainerPtr)->GetName() , *((const UObject*)ContainerPtr)->GetClass()->GetName() , *Property->GetName() , *(Property->GetOwner<UClass>())->GetName())
123 Возвращает (const UObject*)ContainerPtr
```

<a id="sym-1312966"></a>

## IAnimClassInterface::GetObjectPtrFromAnimNode

Source/Runtime/Engine/Private/Animation/AnimClassInterface.cpp, строка 126 · function

```
const UObject * IAnimClassInterface::GetObjectPtrFromAnimNode(const IAnimClassInterface * InAnimClassInterface,const FAnimNode_Base * InNode)
```

AST · строки 126–131

```
128 Объявляет — const int32 NodeIndex = InNode->GetNodeIndex();
129 Объявляет — FStructProperty* NodeProperty = InAnimClassInterface->GetAnimNodeProperties()[NodeIndex];
130 Возвращает ValuePtrToContainerUObjectPtr(NodeProperty, InNode, 0)
```

<a id="sym-1312967"></a>

## IAnimClassInterface::GetAnimNodeFromObjectPtr

Source/Runtime/Engine/Private/Animation/AnimClassInterface.cpp, строка 133 · function

```
const FAnimNode_Base * IAnimClassInterface::GetAnimNodeFromObjectPtr(const UObject * InObject,int32 InNodeIndex,UScriptStruct * InNodeType)
```

AST · строки 133–146

```
135 Если (IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(InObject->GetClass()))
137   Вызывает check(AnimClassInterface->GetAnimNodeProperties()[InNodeIndex])
138   Объявляет — FStructProperty* NodeProperty = AnimClassInterface->GetAnimNodeProperties()[InNodeIndex];
139   Если (NodeProperty->Struct->IsChildOf(InNodeType))
141     Возвращает NodeProperty->ContainerPtrToValuePtr<const FAnimNode_Base>(InObject)
145 Возвращает nullptr
```

<a id="sym-1312968"></a>

## IAnimClassInterface::HasNodeAnyFlags

Source/Runtime/Engine/Private/Animation/AnimClassInterface.cpp, строка 148 · function

```
bool IAnimClassInterface::HasNodeAnyFlags(IAnimClassInterface * InAnimClassInterface,int32 InNodeIndex,EAnimNodeDataFlags InNodeDataFlags)
```

AST · строки 148–153

```
150 Объявляет — const TArrayView<const FAnimNodeData> AnimNodeData = InAnimClassInterface->GetNodeData();
151 Вызывает check(AnimNodeData.IsValidIndex(InNodeIndex))
152 Возвращает AnimNodeData[InNodeIndex].HasNodeAnyFlags(InNodeDataFlags)
```

<a id="sym-1312969"></a>

## UAnimComposite::UAnimComposite

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 15 · function

```
UAnimComposite::UAnimComposite(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1312970"></a>

## UAnimComposite::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 22 · function

```
bool UAnimComposite::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets,bool bRecursive)
```

Возвращает результат AnimationTrack.GetAllAnimationSequencesReferred с аргументами AnimationAssets, bRecursive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает AnimationTrack.GetAllAnimationSequencesReferred(AnimationAssets, bRecursive)
```

<a id="sym-1312971"></a>

## UAnimComposite::ReplaceReferredAnimations

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 27 · function

```
void UAnimComposite::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

Передаёт управление AnimationTrack.ReplaceReferredAnimations с аргументами ReplacementMap. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает AnimationTrack.ReplaceReferredAnimations(ReplacementMap)
```

<a id="sym-1312972"></a>

## UAnimComposite::PostEditChangeProperty

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 32 · function

```
void UAnimComposite::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 32–36

```
34 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
35 Вызывает UpdateCommonTargetFrameRate()
```

<a id="sym-1312973"></a>

## UAnimComposite::IsNotifyAvailable

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 39 · function

```
bool UAnimComposite::IsNotifyAvailable() const
```

AST · строки 39–42

```
41 Возвращает (GetPlayLength() > 0.f && (Super::IsNotifyAvailable() || AnimationTrack.IsNotifyAvailable()))
```

<a id="sym-1312974"></a>

## UAnimComposite::GetAnimNotifiesFromDeltaPositions

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 44 · function

```
void UAnimComposite::GetAnimNotifiesFromDeltaPositions(const float & PreviousPosition,const float & CurrentPosition,FAnimNotifyContext & NotifyContext) const
```

AST · строки 44–48

```
46 Вызывает Super::GetAnimNotifiesFromDeltaPositions(PreviousPosition, CurrentPosition, NotifyContext)
47 Вызывает AnimationTrack.GetAnimNotifiesFromTrackPositions(PreviousPosition, CurrentPosition, NotifyContext)
```

<a id="sym-1312975"></a>

## UAnimComposite::GetResourceSizeEx

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 50 · function

```
void UAnimComposite::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 50–55

```
52 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
54 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(AnimationTrack.GetTotalBytesUsed())
```

<a id="sym-1312976"></a>

## UAnimComposite::HandleAssetPlayerTickedInternal

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 58 · function

```
void UAnimComposite::HandleAssetPlayerTickedInternal(FAnimAssetTickContext & Context,const float PreviousTime,const float MoveDelta,const FAnimTickRecord & Instance,struct FAnimNotifyQueue & NotifyQueue) const
```

AST · строки 58–63

```
60 Вызывает Super::HandleAssetPlayerTickedInternal(Context, PreviousTime, MoveDelta, Instance, NotifyQueue)
62 Вызывает ExtractRootMotionFromTrack(AnimationTrack, PreviousTime, PreviousTime + MoveDelta, FAnimExtractContext(), Context.RootMotionMovementParams)
```

<a id="sym-1312977"></a>

## UAnimComposite::GetAnimationPose

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 65 · function

```
void UAnimComposite::GetAnimationPose(FAnimationPoseData & OutAnimationPoseData,const FAnimExtractContext & ExtractionContext) const
```

AST · строки 65–77

```
67 Вызывает AnimationTrack.GetAnimationPose(OutAnimationPoseData, ExtractionContext)
69 Объявляет — FBlendedCurve& OutCurve = OutAnimationPoseData.GetCurve();
71 Объявляет — FBlendedCurve CompositeCurve;
72 Вызывает CompositeCurve.InitFrom(OutCurve)
73 Вызывает EvaluateCurveData(CompositeCurve, ExtractionContext)
76 Вызывает OutCurve.Combine(CompositeCurve)
```

<a id="sym-1312978"></a>

## UAnimComposite::GetAdditiveAnimType

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 79 · function

```
EAdditiveAnimationType UAnimComposite::GetAdditiveAnimType() const
```

AST · строки 79–89

```
81 Объявляет — int32 AdditiveType = AnimationTrack.GetTrackAdditiveType();
83 Если (AdditiveType != -1)
85   Возвращает (EAdditiveAnimationType)AdditiveType
88 Возвращает AAT_None
```

<a id="sym-1312979"></a>

## UAnimComposite::EnableRootMotionSettingFromMontage

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 91 · function

```
void UAnimComposite::EnableRootMotionSettingFromMontage(bool bInEnableRootMotion,const ERootMotionRootLock::Type InRootMotionRootLock)
```

Передаёт управление AnimationTrack.EnableRootMotionSettingFromMontage с аргументами bInEnableRootMotion, InRootMotionRootLock. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает AnimationTrack.EnableRootMotionSettingFromMontage(bInEnableRootMotion, InRootMotionRootLock)
```

<a id="sym-1312980"></a>

## UAnimComposite::HasRootMotion

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 96 · function

```
bool UAnimComposite::HasRootMotion() const
```

Возвращает результат AnimationTrack.HasRootMotion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает AnimationTrack.HasRootMotion()
```

<a id="sym-1312981"></a>

## UAnimComposite::ExtractRootMotion

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 101 · function

```
FTransform UAnimComposite::ExtractRootMotion(const FAnimExtractContext & ExtractionContext) const
```

AST · строки 101–104

```
103 Возвращает ExtractRootMotionFromRange(ExtractionContext.CurrentTime, static_cast<double>(ExtractionContext.DeltaTimeRecord.Delta), ExtractionContext)
```

<a id="sym-1312982"></a>

## UAnimComposite::ExtractRootMotionFromRange

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 106 · function

```
FTransform UAnimComposite::ExtractRootMotionFromRange(double StartTime,double EndTime,const FAnimExtractContext & ExtractionContext) const
```

AST · строки 106–111

```
108 Объявляет — FRootMotionMovementParams RootMotion;
109 Вызывает ExtractRootMotionFromTrack(AnimationTrack, StartTime, EndTime, ExtractionContext, RootMotion)
110 Возвращает RootMotion.GetRootMotionTransform()
```

<a id="sym-1312983"></a>

## UAnimComposite::ExtractRootTrackTransform

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 113 · function

```
FTransform UAnimComposite::ExtractRootTrackTransform(const FAnimExtractContext & ExtractionContext,const FBoneContainer * RequiredBones) const
```

AST · строки 113–141

```
115 Если (const FAnimSegment* AnimSegment = AnimationTrack.GetSegmentAtTime(ExtractionContext.CurrentTime))
117   Объявляет — float SegmentTime = 0.0f;
118   Если (const UAnimSequenceBase* SequenceBase = AnimSegment->GetAnimationData(ExtractionContext.CurrentTime, SegmentTime))
120     Объявляет — FAnimExtractContext Context = ExtractionContext;
121     Записывает в Context.CurrentTime значение static_cast<double>(SegmentTime)
122     Возвращает SequenceBase->ExtractRootTrackTransform(Context, RequiredBones)
127 Если (!AnimationTrack.AnimSegments.IsEmpty())
129   Объявляет — const int32 LastSegmentIndex = AnimationTrack.AnimSegments.Num() - 1;
130   Если (ExtractionContext.CurrentTime > AnimationTrack.AnimSegments[LastSegmentIndex].AnimEndTime)
132     Объявляет — const UAnimSequenceBase* SequenceBase = AnimationTrack.AnimSegments[LastSegmentIndex].GetAnimReference().Get();
134     Объявляет — FAnimExtractContext Context = ExtractionContext;
135     Записывает в Context.CurrentTime значение static_cast<double>(SequenceBase->GetPlayLength())
136     Возвращает SequenceBase->ExtractRootTrackTransform(Context, RequiredBones)
140 Возвращает {}
```

<a id="sym-1312984"></a>

## UAnimComposite::GetAdditiveBasePose

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 144 · function

```
class:UAnimSequence * UAnimComposite::GetAdditiveBasePose() const
```

Возвращает результат AnimationTrack.GetAdditiveBasePose без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–148

```
147 Возвращает AnimationTrack.GetAdditiveBasePose()
```

<a id="sym-1312985"></a>

## UAnimComposite::InvalidateRecursiveAsset

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 151 · function

```
void UAnimComposite::InvalidateRecursiveAsset()
```

Передаёт управление AnimationTrack.InvalidateRecursiveAsset с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 151–156

```
155 Вызывает AnimationTrack.InvalidateRecursiveAsset(this)
```

<a id="sym-1312986"></a>

## UAnimComposite::ContainRecursive

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 158 · function

```
bool UAnimComposite::ContainRecursive(TArray<UAnimCompositeBase * > & CurrentAccumulatedList)
```

AST · строки 158–176

```
161 Если (CurrentAccumulatedList.Contains(this))
163   Возвращает true
167 Вызывает CurrentAccumulatedList.Add(this)
170 Если (AnimationTrack.ContainRecursive(CurrentAccumulatedList))
172   Возвращает true
175 Возвращает false
```

<a id="sym-1312987"></a>

## UAnimComposite::SetCompositeLength

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 178 · function

```
void UAnimComposite::SetCompositeLength(float InLength)
```

AST с фрагментами · строки 178–187

```
180 Ветка препроцессора — #if WITH_EDITOR
181   Вызывает Controller->SetNumberOfFrames(DataModelInterface->GetFrameRate().AsFrameNumber(InLength))
182   Ветка препроцессора — #else
183     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SequenceLength = InLength;
185     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1312988"></a>

## UAnimComposite::PostLoad

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 189 · function

```
void UAnimComposite::PostLoad()
```

AST · строки 189–202

```
191 Вызывает Super::PostLoad()
193 Ветка препроцессора — #if WITH_EDITOR
194   Перебор — for (const FAnimSegment& AnimSegment : AnimationTrack.AnimSegments)
196     Если (AnimSegment.IsPlayLengthOutOfDate())
198       Вызывает UE_LOGF(LogAnimation, Warning, "AnimComposite (%ls) contains a Segment for which the playable length %f is out-of-sync with the represented AnimationSequence its length %f (%ls). Please up-date the segment and resave.", *GetFullName(), (AnimSegment.AnimEndTime - AnimSegment.AnimStartTime), AnimSegment.GetAnimReference()->GetPlayLength(), *AnimSegment.GetAnimReference()->GetFullName())
```

<a id="sym-1312989"></a>

## UAnimComposite::UpdateCommonTargetFrameRate

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 205 · function

```
void UAnimComposite::UpdateCommonTargetFrameRate()
```

AST · строки 205–267

```
207 Записывает в CommonTargetFrameRate значение FFrameRate(0,0)
208 Объявляет — FFrameRate TargetRate = UAnimationSettings::Get()->GetDefaultFrameRate();
210 Объявляет — bool bFirst = true;
211 Объявляет — bool bValidFrameRate = AnimationTrack.AnimSegments.Num() != 0;
212 Перебор — for (const FAnimSegment& Segment : AnimationTrack.AnimSegments)
214   Объявляет — const UAnimSequenceBase* Base = Segment.GetAnimReference();
215   Если (Base && Base != this)
217     Объявляет — const FFrameRate BaseFrameRate = Base->GetSamplingFrameRate();
218     Если (bFirst)
220       Записывает в TargetRate значение BaseFrameRate
221       Записывает в bFirst значение false
223     Иначе
225       Если (BaseFrameRate.IsValid())
227         Если (TargetRate.IsMultipleOf(BaseFrameRate))
229           Записывает в TargetRate значение BaseFrameRate
231         Иначе
231           Если (TargetRate != BaseFrameRate && !BaseFrameRate.IsMultipleOf(TargetRate))
233             Объявляет — FString AssetString;
234             Объявляет — TArray<UAnimationAsset*> Assets;
235             Если (GetAllAnimationSequencesReferred(Assets, false))
237               Перебор — for (const UAnimationAsset* AnimAsset : Assets)
239                 Если (const UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(AnimAsset))
241                   Вызывает AssetString.Append(FString::Printf(TEXT("\n\t%s - %s"), *AnimSequenceBase->GetName(), *AnimSequenceBase->GetSamplingFrameRate().ToPrettyText().ToString()))
246             Если (UE::Anim::CVarOutputMontageFrameRateWarning.GetValueOnAnyThread() == true)
248               Вызывает UE_LOGF(LogAnimation, Warning, "Frame rate of animation %ls (%ls) is incompatible with other animations in Animation Composite %ls - underlying frame-rate will be set to %ls:%ls", *Base->GetName(), *BaseFrameRate.ToPrettyText().ToString(), *GetName(), *Super::GetSamplingFrameRate().ToPrettyText().ToString(), *AssetString)
251             Записывает в bValidFrameRate значение false
252             Выходит из ближайшего цикла или switch — break;
255       Иначе
257         Вызывает UE_LOGF(LogAnimation, Warning, "Invalid frame rate %ls for %ls in %ls", *BaseFrameRate.ToPrettyText().ToString(), *Base->GetName(), *GetName())
263 Если (bValidFrameRate)
265   Записывает в CommonTargetFrameRate значение TargetRate
```

<a id="sym-1312990"></a>

## UAnimComposite::GetSamplingFrameRate

Source/Runtime/Engine/Private/Animation/AnimComposite.cpp, строка 270 · function

```
FFrameRate UAnimComposite::GetSamplingFrameRate() const
```

AST · строки 270–278

```
272 Если (CommonTargetFrameRate.IsValid())
274   Возвращает CommonTargetFrameRate
277 Возвращает Super::GetSamplingFrameRate()
```

<a id="sym-1312991"></a>

## FAnimSegment::GetAnimationData

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 37 · function

```
UAnimSequenceBase * FAnimSegment::GetAnimationData(float PositionInTrack,float & PositionInAnim) const
```

AST · строки 37–70

```
39 Если ( bValid && IsInRange(PositionInTrack) )
41   Если (AnimReference)
43     Объявляет — const float ValidPlayRate = GetValidPlayRate();
46     Объявляет — float Delta = (PositionInTrack - StartPos);
49     Если (LoopingCount > 1)
52       Объявляет — float AnimPlayLength = (AnimEndTime - AnimStartTime) / FMath::Abs(ValidPlayRate);
53       Записывает в Delta значение FMath::Fmod(Delta, AnimPlayLength)
56     Если (ValidPlayRate > 0.f)
58       Записывает в PositionInAnim значение AnimStartTime + Delta * ValidPlayRate
60     Иначе
62       Записывает в PositionInAnim значение AnimEndTime + Delta * ValidPlayRate
65     Возвращает AnimReference
69 Возвращает nullptr
```

<a id="sym-1312992"></a>

## FAnimSegment::ConvertTrackPosToAnimPos

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 74 · function

```
float FAnimSegment::ConvertTrackPosToAnimPos(const float & TrackPosition) const
```

AST · строки 74–88

```
76 Объявляет — const float PlayRate = GetValidPlayRate();
77 Объявляет — const float AnimLength = (AnimEndTime - AnimStartTime);
78 Объявляет — const float AnimPositionUnWrapped = (TrackPosition - StartPos) * PlayRate;
81 Объявляет — const float LoopCount = FMath::Min(FMath::FloorToInt(FMath::Abs(AnimPositionUnWrapped) / AnimLength), FMath::Max(LoopingCount-1, 0));
83 Объявляет — const float AnimPoint = (PlayRate >= 0.f) ? AnimStartTime : AnimEndTime;
85 Объявляет — const float AnimPosition = AnimPoint + (AnimPositionUnWrapped - float(LoopCount) * AnimLength);
87 Возвращает AnimPosition
```

<a id="sym-1312993"></a>

## FAnimSegment::GetAnimNotifiesFromTrackPositions

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 90 · function

```
void FAnimSegment::GetAnimNotifiesFromTrackPositions(const float & PreviousTrackPosition,const float & CurrentTrackPosition,FAnimNotifyContext & NotifyContext) const
```

AST · строки 90–154

```
92 Объявляет — const bool bTrackPlayingBackwards = (PreviousTrackPosition > CurrentTrackPosition);
93 Объявляет — const float SegmentStartPos = StartPos;
94 Объявляет — const float SegmentEndPos = StartPos + GetLength();
95 Объявляет — const bool bZeroTrackPositionDelta = CurrentTrackPosition == PreviousTrackPosition;
98 Если ( bTrackPlayingBackwards ? ((CurrentTrackPosition < SegmentEndPos) && (PreviousTrackPosition > SegmentStartPos)) : ((PreviousTrackPosition < SegmentEndPos) && (CurrentTrackPosition > SegmentStartPos)) )
104   Объявляет — UAnimSequenceBase* AnimSequenceBase = AnimReference;
105   Если (AnimSequenceBase)
107     Объявляет — const float ValidPlayRate = GetValidPlayRate();
108     Объявляет — const float AbsValidPlayRate = FMath::Abs(ValidPlayRate);
111     Объявляет — float AnimStartPosition = ConvertTrackPosToAnimPos( bTrackPlayingBackwards ? FMath::Min(PreviousTrackPosition, SegmentEndPos) : FMath::Max(PreviousTrackPosition, SegmentStartPos) );
112     Записывает в AnimStartPosition значение FMath::Clamp(AnimStartPosition, AnimStartTime, AnimEndTime)
116     Объявляет — float TrackTimeToGo = FMath::Abs(FMath::Clamp(CurrentTrackPosition, SegmentStartPos, SegmentEndPos) - FMath::Clamp(PreviousTrackPosition, SegmentStartPos, SegmentEndPos));
120     Объявляет — bool bAnimPlayingBackwards = bTrackPlayingBackwards ^ (ValidPlayRate < 0.f);
121     Объявляет — const float ResetStartPosition = bAnimPlayingBackwards ? AnimEndTime : AnimStartTime;
124     Объявляет — const float AnimEndPoint = bAnimPlayingBackwards ? AnimStartTime : AnimEndTime;
126     Цикл — for(int32 IterationsLeft=FMath::Max(LoopingCount, 1); ((IterationsLeft > 0) && (TrackTimeToGo > 0.f || bZeroTrackPositionDelta)); --IterationsLeft)
129       Объявляет — const float TrackTimeToAnimEndPoint = (AnimEndPoint - AnimStartPosition) / AbsValidPlayRate;
133       Если ( FMath::Abs(TrackTimeToGo) < FMath::Abs(TrackTimeToAnimEndPoint) )
135         Объявляет — const float PlayRate = ValidPlayRate * (bTrackPlayingBackwards ? -1.f : 1.f);
136         Объявляет — const float AnimEndPosition = (TrackTimeToGo * PlayRate) + AnimStartPosition;
137         Вызывает AnimSequenceBase->GetAnimNotifiesFromDeltaPositions(AnimStartPosition, AnimEndPosition, NotifyContext)
138         Выходит из ближайшего цикла или switch — break;
141       Иначе
144         Вызывает AnimSequenceBase->GetAnimNotifiesFromDeltaPositions(AnimStartPosition, AnimEndPoint, NotifyContext)
148         Обновляет TrackTimeToGo операцией -= с TrackTimeToAnimEndPoint
149         Записывает в AnimStartPosition значение ResetStartPosition
```

<a id="sym-1312994"></a>

## FAnimSegment::GetRootMotionExtractionStepsForTrackRange

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 161 · function

```
void FAnimSegment::GetRootMotionExtractionStepsForTrackRange(TArray<FRootMotionExtractionStep> & RootMotionExtractionSteps,const float StartTrackPosition,const float EndTrackPosition) const
```

AST · строки 161–251

```
163 Если ( StartTrackPosition == EndTrackPosition )
165   Завершает вызов без значения
168 Если (!bValid || !AnimReference)
170   Завершает вызов без значения
173 Объявляет — const bool bTrackPlayingBackwards = (StartTrackPosition > EndTrackPosition);
175 Объявляет — const float SegmentStartPos = StartPos;
176 Объявляет — const float SegmentEndPos = StartPos + GetLength();
179 Если (bTrackPlayingBackwards ? ((EndTrackPosition < SegmentEndPos) && (StartTrackPosition > SegmentStartPos)) : ((StartTrackPosition < SegmentEndPos) && (EndTrackPosition > SegmentStartPos)) )
184   Объявляет — const float ValidPlayRate = GetValidPlayRate();
185   Объявляет — const float AbsValidPlayRate = FMath::Abs(ValidPlayRate);
187   Объявляет — const float StartTrackPositionForSegment = bTrackPlayingBackwards ? FMath::Min(StartTrackPosition, SegmentEndPos) : FMath::Max(StartTrackPosition, SegmentStartPos);
188   Объявляет — const float EndTrackPositionForSegment = bTrackPlayingBackwards ? FMath::Max(EndTrackPosition, SegmentStartPos) : FMath::Min(EndTrackPosition, SegmentEndPos);
191   Объявляет — float AnimStartPosition = ConvertTrackPosToAnimPos(StartTrackPositionForSegment);
192   Записывает в AnimStartPosition значение FMath::Clamp(AnimStartPosition, AnimStartTime, AnimEndTime)
194   Объявляет — float TrackTimeToGo = FMath::Abs(EndTrackPositionForSegment - StartTrackPositionForSegment);
198   Объявляет — bool bAnimPlayingBackwards = bTrackPlayingBackwards ^ (ValidPlayRate < 0.f);
199   Объявляет — const float ResetStartPosition = bAnimPlayingBackwards ? AnimEndTime : AnimStartTime;
202   Объявляет — const float AnimEndPoint = bAnimPlayingBackwards ? AnimStartTime : AnimEndTime;
205   Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(AnimReference);
206   Объявляет — UAnimComposite* AnimComposite = Cast<UAnimComposite>(AnimReference);
208   Если (AnimSequence || AnimComposite)
210     Цикл — for(int32 IterationsLeft=FMath::Max(LoopingCount, 1); ((IterationsLeft > 0) && (TrackTimeToGo > 0.f)); --IterationsLeft)
213       Объявляет — const float TrackTimeToAnimEndPoint = (AnimEndPoint - AnimStartPosition) / ValidPlayRate;
216       Если ( FMath::Abs(TrackTimeToGo) < FMath::Abs(TrackTimeToAnimEndPoint) )
218         Объявляет — const float PlayRate = ValidPlayRate * (bTrackPlayingBackwards ? -1.f : 1.f);
219         Объявляет — const float AnimEndPosition = (TrackTimeToGo * PlayRate) + AnimStartPosition;
220         Если (AnimSequence)
222           Вызывает RootMotionExtractionSteps.Add(FRootMotionExtractionStep(AnimSequence, AnimStartPosition, AnimEndPosition))
224         Иначе
224           Если (AnimComposite)
226             Вызывает AnimComposite->AnimationTrack.GetRootMotionExtractionStepsForTrackRange(RootMotionExtractionSteps, AnimStartPosition, AnimEndPosition)
228         Выходит из ближайшего цикла или switch — break;
231       Иначе
234         Если (AnimSequence)
236           Вызывает RootMotionExtractionSteps.Add(FRootMotionExtractionStep(AnimSequence, AnimStartPosition, AnimEndPoint))
238         Иначе
238           Если (AnimComposite)
240             Вызывает AnimComposite->AnimationTrack.GetRootMotionExtractionStepsForTrackRange(RootMotionExtractionSteps, AnimStartPosition, AnimEndPoint)
245         Обновляет TrackTimeToGo операцией -= с TrackTimeToAnimEndPoint
246         Записывает в AnimStartPosition значение ResetStartPosition
```

<a id="sym-1312995"></a>

## FAnimTrack::HasRootMotion

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 256 · function

```
bool FAnimTrack::HasRootMotion() const
```

AST · строки 256–267

```
258 Перебор — for (const FAnimSegment& AnimSegment : AnimSegments)
260   Объявляет — const UAnimSequenceBase* AnimReference = AnimSegment.GetAnimReference();
261   Если (AnimSegment.bValid && AnimReference && AnimReference->HasRootMotion())
263     Возвращает true
266 Возвращает false
```

<a id="sym-1312996"></a>

## FAnimTrack::GetAdditiveBasePose

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 270 · function

```
class:UAnimSequence * FAnimTrack::GetAdditiveBasePose() const
```

AST · строки 270–285

```
272 Если (IsAdditive())
274   Перебор — for (const FAnimSegment& AnimSegment : AnimSegments)
276     Объявляет — UAnimSequenceBase* AnimReference = AnimSegment.GetAnimReference();
277     Объявляет — UAnimSequence* BasePose = AnimReference ? AnimReference->GetAdditiveBasePose() : nullptr;
278     Если (BasePose)
280       Возвращает BasePose
284 Возвращает nullptr
```

<a id="sym-1312997"></a>

## FAnimTrack::GetRootMotionExtractionStepsForTrackRange

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 293 · function

```
void FAnimTrack::GetRootMotionExtractionStepsForTrackRange(TArray<FRootMotionExtractionStep> & RootMotionExtractionSteps,const float StartTrackPosition,const float EndTrackPosition) const
```

AST · строки 293–313

```
296 Объявляет — const bool bPlayingBackwards = (StartTrackPosition > EndTrackPosition);
297 Если ( bPlayingBackwards )
299   Цикл — for(int32 AnimSegmentIndex=AnimSegments.Num()-1; AnimSegmentIndex>=0; AnimSegmentIndex--)
301     Объявляет — const FAnimSegment& AnimSegment = AnimSegments[AnimSegmentIndex];
302     Вызывает AnimSegment.GetRootMotionExtractionStepsForTrackRange(RootMotionExtractionSteps, StartTrackPosition, EndTrackPosition)
305 Иначе
307   Цикл — for(int32 AnimSegmentIndex=0; AnimSegmentIndex<AnimSegments.Num(); AnimSegmentIndex++)
309     Объявляет — const FAnimSegment& AnimSegment = AnimSegments[AnimSegmentIndex];
310     Вызывает AnimSegment.GetRootMotionExtractionStepsForTrackRange(RootMotionExtractionSteps, StartTrackPosition, EndTrackPosition)
```

<a id="sym-1312998"></a>

## FAnimTrack::GetLength

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 315 · function

```
float FAnimTrack::GetLength() const
```

AST · строки 315–331

```
317 Объявляет — float TotalLength = 0.f;
321 Перебор — for (const FAnimSegment& AnimSegment : AnimSegments)
323   Объявляет — const float EndFrame = AnimSegment.StartPos + AnimSegment.GetLength();
324   Если ( EndFrame > TotalLength )
326     Записывает в TotalLength значение EndFrame
330 Возвращает TotalLength
```

<a id="sym-1312999"></a>

## FAnimTrack::IsAdditive

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 333 · function

```
bool FAnimTrack::IsAdditive() const
```

AST · строки 333–349

```
341 Если (AnimSegments.Num() > 0)
343   Объявляет — const FAnimSegment& AnimSegment = AnimSegments[0];
344   Объявляет — const UAnimSequenceBase* AnimReference = AnimSegment.GetAnimReference();
345   Возвращает (AnimReference && AnimSegment.bValid && AnimReference->IsValidAdditive() )
348 Возвращает false
```

<a id="sym-1313000"></a>

## FAnimTrack::IsRotationOffsetAdditive

Source/Runtime/Engine/Private/Animation/AnimCompositeBase.cpp, строка 351 · function

```
bool FAnimTrack::IsRotationOffsetAdditive() const
```

AST · строки 351–370

```
359 Если (AnimSegments.Num() > 0)
361   Объявляет — const FAnimSegment& AnimSegment = AnimSegments[0];
362   Объявляет — const UAnimSequenceBase* AnimReference = AnimSegment.GetAnimReference();
363   Если (AnimReference && AnimReference->IsValidAdditive())
365     Возвращает (AnimReference->GetAdditiveAnimType() == AAT_RotationOffsetMeshSpace)
369 Возвращает false
```

